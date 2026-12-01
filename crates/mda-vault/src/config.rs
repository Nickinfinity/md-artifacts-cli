//! THE engine configuration files (spec §12): the machine file `<config dir>/config.toml` (known
//! vaults, the default) and the vault file `<vault>/.mda/config.toml` (enabled types). Both are
//! untrusted: size-capped before parsing, corrupt files refused and never overwritten, unknown keys
//! preserved on write, writes through `write.rs` with a hash check.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use mda_core::registry::ArtifactType;

use mda_core::hash::ContentHash;
use mda_core::ports::{ConfigScope, ConfigStore};

use crate::adapters::FsConfigStore;
use crate::contain::MAX_PATH_BYTES;
use crate::{Root, VaultError};

/// Largest config file read; checked on metadata before reading.
pub const MAX_CONFIG_BYTES: u64 = 65_536;
/// Most known vaults in the machine file.
pub const MAX_VAULTS: usize = 64;
/// The machine file's name inside the config dir.
pub const MACHINE_FILE: &str = "config.toml";
/// The vault file, vault-relative.
pub const VAULT_FILE: &str = ".mda/config.toml";

/// The machine file: `default`, `vaults`, every other key kept in `rest`, and the hash of the bytes
/// read (`None` when there was no file).
///
/// # Examples
///
/// ```
/// let c = mda_vault::config::MachineConfig::default();
/// assert!(c.default.is_none() && c.vaults.is_empty() && c.hash.is_none());
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MachineConfig {
    pub default: Option<String>,
    pub vaults: Vec<String>,
    pub rest: toml::Table,
    pub hash: Option<String>,
}

/// The vault file: the whole table (unknown keys kept) and the hash of the bytes read.
///
/// # Examples
///
/// ```
/// let c = mda_vault::config::VaultConfig::default();
/// assert!(c.table.is_empty() && c.hash.is_none());
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VaultConfig {
    pub table: toml::Table,
    pub hash: Option<String>,
}

impl VaultConfig {
    /// `types.<T>.enabled`, if set.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_vault::config::VaultConfig;
    /// let c = VaultConfig::default();
    /// let _ = c.enabled(mda_core::registry::ArtifactType::Snippet);
    /// ```
    pub fn enabled(&self, t: ArtifactType) -> Option<bool> {
        self.table
            .get("types")?
            .get(t.as_str())?
            .get("enabled")?
            .as_bool()
    }

    /// Set `types.<T>.enabled`, creating the tables as needed and keeping sibling keys.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_vault::config::VaultConfig;
    /// let mut c = VaultConfig::default();
    /// c.set_enabled(mda_core::registry::ArtifactType::Command, true);
    /// ```
    pub fn set_enabled(&mut self, t: ArtifactType, on: bool) {
        // Shape was checked on read; a hand-built table that breaks it is replaced.
        let mut types = match self.table.remove("types") {
            Some(toml::Value::Table(x)) => x,
            _ => toml::Table::new(),
        };
        let mut entry = match types.remove(t.as_str()) {
            Some(toml::Value::Table(x)) => x,
            _ => toml::Table::new(),
        };
        entry.insert("enabled".into(), on.into());
        types.insert(t.as_str().into(), entry.into());
        self.table.insert("types".into(), types.into());
    }
}

/// The machine config dir: absolute `MDA_CONFIG_DIR` (relative → `None`, never falls through),
/// else per `os` (`std::env::consts::OS`): macOS `$HOME/Library/Application Support/mda`, Windows
/// `%APPDATA%\mda`, otherwise absolute `$XDG_CONFIG_HOME/mda` or `$HOME/.config/mda`. Empty values
/// count as unset; relative ones are skipped. `env` is the lookup (tests pass a map).
///
/// # Examples
///
/// ```
/// use mda_vault::config::config_dir;
/// let cfg = std::env::temp_dir(); // absolute on every OS
/// let d = config_dir("linux", |k| (k == "MDA_CONFIG_DIR").then(|| cfg.clone().into_os_string()));
/// assert_eq!(d, Some(cfg));
/// ```
pub fn config_dir(os: &str, env: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let get = |k: &str| env(k).filter(|v| !v.is_empty());
    if let Some(v) = get("MDA_CONFIG_DIR") {
        // A relative override is a mistake to surface, never to paper over with the OS dir.
        return Some(PathBuf::from(v)).filter(|p| p.is_absolute());
    }
    let abs = |k: &str| get(k).map(PathBuf::from).filter(|p| p.is_absolute());
    match os {
        "macos" => abs("HOME").map(|h| h.join("Library/Application Support/mda")),
        "windows" => abs("APPDATA").map(|a| a.join("mda")),
        _ => abs("XDG_CONFIG_HOME")
            .map(|x| x.join("mda"))
            .or_else(|| abs("HOME").map(|h| h.join(".config/mda"))),
    }
}

/// Read the machine file in `dir`: missing dir or file → empty config, `hash: None`.
///
/// # Examples
///
/// ```
/// let c = mda_vault::config::read_machine(std::path::Path::new("/nonexistent-mda-doc")).unwrap();
/// assert!(c.vaults.is_empty());
/// ```
pub fn read_machine(dir: &Path) -> Result<MachineConfig, VaultError> {
    let store = FsConfigStore::machine(dir.to_path_buf());
    match store.read(ConfigScope::Machine)? {
        None => Ok(MachineConfig::default()),
        Some((bytes, _)) => MachineConfig::parse(&bytes, &dir.join(MACHINE_FILE)),
    }
}

/// Write the machine file in `dir` (created if missing): `create_new` when `cfg.hash` is `None`,
/// else a hash-checked `replace`; a lost race is `Conflict`.
///
/// # Examples
///
/// ```no_run
/// use mda_vault::config::{MachineConfig, write_machine};
/// write_machine(std::path::Path::new("/tmp/mda-cfg"), &MachineConfig::default()).unwrap();
/// ```
pub fn write_machine(dir: &Path, cfg: &MachineConfig) -> Result<(), VaultError> {
    let text = cfg.to_bytes(&dir.join(MACHINE_FILE))?;
    FsConfigStore::machine(dir.to_path_buf()).write(
        ConfigScope::Machine,
        &text,
        cfg.hash.as_deref().map(ContentHash::from_hex).as_ref(),
    )
}

/// Read `<root>/.mda/config.toml`: missing `.mda` or file → empty config.
///
/// # Examples
///
/// ```no_run
/// use mda_vault::{Root, config::read_vault_config};
/// let root = Root::new(std::path::Path::new("/vault")).unwrap();
/// let c = read_vault_config(&root).unwrap();
/// # let _ = c;
/// ```
pub fn read_vault_config(root: &Root) -> Result<VaultConfig, VaultError> {
    let store = FsConfigStore::vault(root.clone());
    match store.read(ConfigScope::Vault)? {
        None => Ok(VaultConfig::default()),
        Some((bytes, _)) => VaultConfig::parse(&bytes, &root.path().join(VAULT_FILE)),
    }
}

/// Write `<root>/.mda/config.toml` (`.mda/` created on first write), hash-checked like the machine
/// file.
///
/// # Examples
///
/// ```no_run
/// use mda_vault::{Root, config::{VaultConfig, write_vault_config}};
/// let root = Root::new(std::path::Path::new("/vault")).unwrap();
/// write_vault_config(&root, &VaultConfig::default()).unwrap();
/// ```
pub fn write_vault_config(root: &Root, cfg: &VaultConfig) -> Result<(), VaultError> {
    let text = cfg.to_bytes(&root.path().join(VAULT_FILE))?;
    FsConfigStore::vault(root.clone()).write(
        ConfigScope::Vault,
        &text,
        cfg.hash.as_deref().map(ContentHash::from_hex).as_ref(),
    )
}

/// Serialize a table; `err_path` names the file in `ConfigInvalid`.
fn serialize(table: &toml::Table, err_path: &Path) -> Result<String, VaultError> {
    toml::to_string(table).map_err(|_| VaultError::ConfigInvalid {
        path: err_path.to_path_buf(),
    })
}

/// UTF-8 decode and toml-parse config bytes; the hash is of the bytes parsed.
fn parse_table(bytes: &[u8], path: &Path) -> Result<(toml::Table, ContentHash), VaultError> {
    let invalid = || VaultError::ConfigInvalid {
        path: path.to_path_buf(),
    };
    let text = std::str::from_utf8(bytes).map_err(|_| invalid())?;
    let table = text.parse::<toml::Table>().map_err(|_| invalid())?;
    Ok((table, ContentHash::of(bytes)))
}

impl MachineConfig {
    /// The file's bytes (`default`, `vaults`, every other key kept); `path` names the file in
    /// `ConfigInvalid`. A caller writes them through `ConfigStore::write` with `hash`.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_vault::config::MachineConfig;
    /// let b = MachineConfig::default().to_bytes(std::path::Path::new("/c/config.toml")).unwrap();
    /// assert_eq!(b, b"vaults = []\n");
    /// ```
    pub fn to_bytes(&self, path: &Path) -> Result<Vec<u8>, VaultError> {
        let mut table = self.rest.clone();
        if let Some(d) = &self.default {
            table.insert("default".into(), d.clone().into());
        }
        table.insert("vaults".into(), self.vaults.clone().into());
        Ok(serialize(&table, path)?.into_bytes())
    }
    /// Parse and validate machine-file bytes (spec §12.1); `path` names the file in
    /// `ConfigInvalid`. `hash` is the hash of `bytes`.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_vault::config::MachineConfig;
    /// let p = std::path::Path::new("/c/config.toml");
    /// let c = MachineConfig::parse(b"vaults = []\n", p).unwrap();
    /// assert!(c.vaults.is_empty() && c.hash.is_some());
    /// assert!(MachineConfig::parse(b"vaults = 1", p).is_err());
    /// ```
    pub fn parse(bytes: &[u8], path: &Path) -> Result<MachineConfig, VaultError> {
        let (t, hash) = parse_table(bytes, path)?;
        machine_from(t, hash.as_str().to_owned(), path)
    }
}

impl VaultConfig {
    /// The file's bytes (the whole table, unknown keys kept); `path` names the file in
    /// `ConfigInvalid`.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_vault::config::VaultConfig;
    /// let b = VaultConfig::default().to_bytes(std::path::Path::new("/v/.mda/config.toml")).unwrap();
    /// assert!(b.is_empty());
    /// ```
    pub fn to_bytes(&self, path: &Path) -> Result<Vec<u8>, VaultError> {
        Ok(serialize(&self.table, path)?.into_bytes())
    }

    /// Parse and validate vault-file bytes (`types` a table of tables whose `enabled` is a bool);
    /// `path` names the file in `ConfigInvalid`. `hash` is the hash of `bytes`.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_vault::config::VaultConfig;
    /// let p = std::path::Path::new("/v/.mda/config.toml");
    /// assert!(VaultConfig::parse(b"[types.Snippet]\nenabled = true\n", p).is_ok());
    /// assert!(VaultConfig::parse(b"types = 1", p).is_err());
    /// ```
    pub fn parse(bytes: &[u8], path: &Path) -> Result<VaultConfig, VaultError> {
        let (table, hash) = parse_table(bytes, path)?;
        check_types(&table, path)?;
        Ok(VaultConfig {
            table,
            hash: Some(hash.as_str().to_owned()),
        })
    }
}

/// Validate the machine file's shape (spec §12.1).
fn machine_from(
    mut t: toml::Table,
    hash: String,
    path: &Path,
) -> Result<MachineConfig, VaultError> {
    let invalid = || VaultError::ConfigInvalid {
        path: path.to_path_buf(),
    };
    let default = match t.remove("default") {
        None => None,
        Some(toml::Value::String(s)) => Some(s),
        Some(_) => return Err(invalid()),
    };
    let vaults = match t.remove("vaults") {
        None => Vec::new(),
        Some(toml::Value::Array(a)) => a
            .into_iter()
            .map(|v| match v {
                toml::Value::String(s) => Ok(s),
                _ => Err(invalid()),
            })
            .collect::<Result<Vec<_>, _>>()?,
        Some(_) => return Err(invalid()),
    };
    let entries_ok = vaults
        .iter()
        .all(|v| v.len() <= MAX_PATH_BYTES && Path::new(v).is_absolute());
    let default_ok = default.as_ref().is_none_or(|d| vaults.contains(d));
    if vaults.len() > MAX_VAULTS || !entries_ok || !default_ok {
        return Err(invalid());
    }
    Ok(MachineConfig {
        default,
        vaults,
        rest: t,
        hash: Some(hash),
    })
}

/// Validate the vault file's shape: `types` a table of tables whose `enabled` is a bool.
fn check_types(t: &toml::Table, path: &Path) -> Result<(), VaultError> {
    let invalid = || VaultError::ConfigInvalid {
        path: path.to_path_buf(),
    };
    let Some(types) = t.get("types") else {
        return Ok(());
    };
    let types = types.as_table().ok_or_else(invalid)?;
    for entry in types.values() {
        let entry = entry.as_table().ok_or_else(invalid)?;
        if entry.get("enabled").is_some_and(|e| !e.is_bool()) {
            return Err(invalid());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corrupt_machine_file_is_refused_and_never_overwritten() {
        let d = std::env::temp_dir().join(format!("mda-cfg-corrupt-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("config.toml"), "vaults = [").unwrap();
        assert!(matches!(
            read_machine(&d),
            Err(VaultError::ConfigInvalid { .. })
        ));
        // A caller that never got a hash cannot clobber it.
        assert!(write_machine(&d, &MachineConfig::default()).is_err());
        assert_eq!(std::fs::read(d.join("config.toml")).unwrap(), b"vaults = [");
    }
}
