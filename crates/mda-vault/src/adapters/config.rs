//! `FsConfigStore`: the two configuration files as bytes (T4.2b). The toml model and its shape
//! rules stay in `config.rs`; this adapter owns the I/O: the 64 KiB cap before parsing, containment
//! (a machine `config.toml` symlinked out of its dir is refused), and hash-checked writes through
//! `FsFileWriter`. A corrupt file is never overwritten: the caller parses what `read` returns and
//! a parse failure stops before any `write`.

use std::path::{Path, PathBuf};

use mda_core::hash::ContentHash;
use mda_core::ports::{ConfigScope, ConfigStore, FileWriter, StoreError};

use crate::adapters::{ByteLimits, Containment, FsFileWriter};
use crate::config::{MACHINE_FILE, MAX_CONFIG_BYTES, VAULT_FILE};
use crate::{Root, contain};

/// Reads and writes `<config dir>/config.toml` and `<vault>/.mda/config.toml`. Pattern: Adapter
/// (port `ConfigStore` on the filesystem). A scope with no location configured is `NotFound`.
///
/// # Examples
///
/// ```
/// use mda_core::ports::{ConfigScope, ConfigStore};
/// use mda_vault::adapters::FsConfigStore;
/// let s = FsConfigStore::machine("/nonexistent-mda-doc".into());
/// assert!(s.read(ConfigScope::Machine).unwrap().is_none());
/// ```
#[derive(Debug, Clone, Default)]
pub struct FsConfigStore {
    machine_dir: Option<PathBuf>,
    vault: Option<Root>,
}

impl FsConfigStore {
    /// A store for the machine file only.
    pub fn machine(dir: PathBuf) -> Self {
        Self {
            machine_dir: Some(dir),
            vault: None,
        }
    }

    /// A store for the vault file only.
    pub fn vault(root: Root) -> Self {
        Self {
            machine_dir: None,
            vault: Some(root),
        }
    }

    /// A store for both scopes.
    pub fn new(machine_dir: PathBuf, vault: Root) -> Self {
        Self {
            machine_dir: Some(machine_dir),
            vault: Some(vault),
        }
    }

    /// The root and file name of `scope`, creating the machine dir when `create`. `None` root = no
    /// machine dir yet (read side only).
    fn target(
        &self,
        scope: ConfigScope,
        create: bool,
    ) -> Result<Option<(Containment, &'static str)>, StoreError> {
        match scope {
            ConfigScope::Machine => {
                let dir = self
                    .machine_dir
                    .as_deref()
                    .ok_or_else(|| unset(MACHINE_FILE))?;
                if create {
                    // D-38: `dir` comes from env / the OS (`config_dir`), never from vault content,
                    // so it is created outside any vault root; it must exist to become a Root.
                    std::fs::create_dir_all(dir).map_err(|e| crate::contain::io_err(dir, &e))?;
                }
                match Root::new(dir) {
                    Ok(r) => Ok(Some((Containment::new(r), MACHINE_FILE))),
                    Err(StoreError::NotFound { .. }) => Ok(None),
                    Err(e) => Err(e),
                }
            }
            ConfigScope::Vault => {
                let root = self.vault.as_ref().ok_or_else(|| unset(VAULT_FILE))?;
                Ok(Some((Containment::new(root.clone()), VAULT_FILE)))
            }
        }
    }
}

fn unset(file: &str) -> StoreError {
    StoreError::NotFound { path: file.into() }
}

impl ConfigStore for FsConfigStore {
    fn read(&self, scope: ConfigScope) -> Result<Option<(Vec<u8>, ContentHash)>, StoreError> {
        let Some((at, file)) = self.target(scope, false)? else {
            return Ok(None);
        };
        if scope == ConfigScope::Vault && !mda_dir_exists(&at)? {
            return Ok(None);
        }
        let path = at.root().path().join(file);
        match ByteLimits.read(&at, Path::new(file), MAX_CONFIG_BYTES) {
            Ok(b) => {
                let h = ContentHash::of(&b);
                Ok(Some((b, h)))
            }
            Err(StoreError::NotFound { .. }) => Ok(None),
            Err(StoreError::TooLarge { .. }) => Err(StoreError::ConfigInvalid { path }),
            Err(e) => Err(e),
        }
    }

    fn write(
        &self,
        scope: ConfigScope,
        bytes: &[u8],
        expected: Option<&ContentHash>,
    ) -> Result<(), StoreError> {
        let Some((at, file)) = self.target(scope, true)? else {
            return Err(unset(MACHINE_FILE));
        };
        if scope == ConfigScope::Vault {
            mda_dir_exists(&at)?; // `.mda` a file / escaping link is refused before any write
        }
        let rel = Path::new(file);
        let writer = FsFileWriter::new(at.clone());
        match expected {
            Some(h) => writer.replace(rel, bytes, h, MAX_CONFIG_BYTES),
            None => writer.create_new(rel, bytes).map_err(|e| match e {
                // A lost create race (or a file where none was read) is a conflict, never an overwrite.
                StoreError::Exists { path } => {
                    let actual = ByteLimits
                        .read(&at, rel, MAX_CONFIG_BYTES)
                        .map(|b| ContentHash::of(&b).as_str().to_owned())
                        .unwrap_or_default();
                    StoreError::Conflict {
                        path,
                        expected: String::new(),
                        actual,
                    }
                }
                other => other,
            }),
        }
    }
}

/// Does `<root>/.mda` exist as a directory? Missing → false; a file → `NotDir`; an escaping
/// symlink → `OutsideRoot`. Checked before any vault-file I/O.
fn mda_dir_exists(at: &Containment) -> Result<bool, StoreError> {
    let dir = contain(at.root(), Path::new(".mda"))?;
    match std::fs::metadata(&dir) {
        Ok(m) if m.is_dir() => Ok(true),
        Ok(_) => Err(StoreError::NotDir { path: dir }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(crate::contain::io_err(&dir, &e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("mda-fscfg-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d.canonicalize().unwrap()
    }

    #[cfg(unix)]
    #[test]
    fn machine_config_symlinked_out_is_refused_and_target_keeps_bytes() {
        let d = tmp("link");
        fs::create_dir_all(d.join("cfg")).unwrap();
        fs::write(d.join("outside.toml"), "secret = 1\n").unwrap();
        std::os::unix::fs::symlink(d.join("outside.toml"), d.join("cfg/config.toml")).unwrap();
        let s = FsConfigStore::machine(d.join("cfg"));
        assert!(matches!(
            s.read(ConfigScope::Machine),
            Err(StoreError::OutsideRoot { .. })
        ));
        let h = ContentHash::of(b"secret = 1\n");
        assert!(s.write(ConfigScope::Machine, b"x = 1\n", Some(&h)).is_err());
        assert!(s.write(ConfigScope::Machine, b"x = 1\n", None).is_err());
        assert_eq!(fs::read(d.join("outside.toml")).unwrap(), b"secret = 1\n");
    }

    #[test]
    fn oversize_config_is_invalid_and_stale_hash_never_overwrites() {
        let d = tmp("cap");
        fs::write(d.join("config.toml"), vec![b'#'; 70_000]).unwrap();
        let s = FsConfigStore::machine(d.clone());
        assert!(matches!(
            s.read(ConfigScope::Machine),
            Err(StoreError::ConfigInvalid { .. })
        ));
        // A wrong hash (the file was never read successfully) is refused.
        let r = s.write(
            ConfigScope::Machine,
            b"a = 1\n",
            Some(&ContentHash::of(b"")),
        );
        assert!(r.is_err());
        let r = s.write(ConfigScope::Machine, b"a = 1\n", None);
        assert!(matches!(r, Err(StoreError::Conflict { .. })));
        assert_eq!(fs::read(d.join("config.toml")).unwrap().len(), 70_000);
    }

    #[test]
    fn unconfigured_scope_is_not_found() {
        let s = FsConfigStore::default();
        assert!(matches!(
            s.read(ConfigScope::Vault),
            Err(StoreError::NotFound { .. })
        ));
    }
}
