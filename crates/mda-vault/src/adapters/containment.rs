//! `Containment`: the one containment rule, held by every `Fs…` adapter: canonicalize (symlinks
//! resolved), then compare path **components**. Ported from the extension's `isPathWithin`;
//! checked immediately before the I/O it protects.

use std::io;
use std::path::{Component, Path, PathBuf};

use crate::contain::MAX_PATH_BYTES;
use crate::{Root, VaultError};

/// Proves a relative path stays inside its root (canonicalize + component compare), right before
/// the I/O it protects. Pattern: Proxy guard (collaborator inside the adapters).
///
/// # Examples
///
/// ```
/// use mda_vault::{Root, adapters::Containment};
/// let at = Containment::new(Root::new(&std::env::temp_dir()).unwrap());
/// assert!(at.resolve(std::path::Path::new("../x")).is_err());
/// ```
#[derive(Debug, Clone)]
pub struct Containment {
    root: Root,
}

impl Containment {
    /// Guard paths under `root`.
    pub fn new(root: Root) -> Self {
        Self { root }
    }

    /// The canonical root.
    pub fn root(&self) -> &Root {
        &self.root
    }

    /// The absolute, contained path of `rel` (relative to the root, or absolute); `OutsideRoot`
    /// when it cannot be proven inside.
    pub fn resolve(&self, rel: &Path) -> Result<PathBuf, VaultError> {
        let outside = || VaultError::OutsideRoot {
            path: rel.to_path_buf(),
        };
        let joined = self.root.path().join(rel);
        // Limit before work: no legitimate vault path is this long.
        if joined.as_os_str().len() > MAX_PATH_BYTES {
            return Err(outside());
        }
        // Nearest existing ancestor. `symlink_metadata` (not `exists`) so a dangling link counts as
        // existing and is then refused by `canonicalize` below.
        let anchor = joined
            .ancestors()
            .find(|a| std::fs::symlink_metadata(a).is_ok())
            .ok_or_else(outside)?;
        // A dangling symlink cannot be proven contained: reject.
        let mut resolved = anchor.canonicalize().map_err(|_| outside())?;
        for c in joined
            .strip_prefix(anchor)
            .map_err(|_| outside())?
            .components()
        {
            match c {
                Component::Normal(n) => resolved.push(n),
                _ => return Err(outside()),
            }
        }
        if resolved.starts_with(self.root.path()) {
            Ok(resolved)
        } else {
            Err(outside())
        }
    }
}

/// Map an I/O failure on `path` to the vault error shape.
pub(crate) fn io_err(path: &Path, e: &io::Error) -> VaultError {
    if e.kind() == io::ErrorKind::NotFound {
        VaultError::NotFound {
            path: path.to_path_buf(),
        }
    } else {
        VaultError::Io {
            path: path.to_path_buf(),
            kind: e.kind(),
        }
    }
}
