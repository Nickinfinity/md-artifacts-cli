//! THE containment rule: canonicalize (symlinks resolved), then compare path **components**.
//! Ported from the extension's `isPathWithin`; checked immediately before the I/O it protects.

use std::path::{Path, PathBuf};

use crate::VaultError;
use crate::adapters::Containment;

/// Longest joined path `contain` will look at; checked before any filesystem work.
pub const MAX_PATH_BYTES: usize = 4096;

/// A canonicalized directory that writes and reads are contained to.
///
/// # Examples
///
/// ```
/// use mda_vault::Root;
/// let root = Root::new(&std::env::temp_dir()).unwrap();
/// assert!(!root.path().as_os_str().is_empty());
/// ```
#[derive(Debug, Clone)]
pub struct Root(PathBuf);

impl Root {
    /// Canonicalize `path` into a root; a missing directory is `NotFound`, a non-directory `NotDir`.
    pub fn new(path: &Path) -> Result<Self, VaultError> {
        let canon = path.canonicalize().map_err(|e| io_err(path, &e))?;
        if !std::fs::metadata(&canon).is_ok_and(|m| m.is_dir()) {
            return Err(VaultError::NotDir {
                path: path.to_path_buf(),
            });
        }
        Ok(Self(canon))
    }

    /// The canonical root path.
    pub fn path(&self) -> &Path {
        &self.0
    }
}

/// Resolve `candidate` (relative to the root, or absolute) and prove it stays inside.
///
/// # Examples
///
/// ```
/// use mda_vault::{Root, contain};
/// let root = Root::new(&std::env::temp_dir()).unwrap();
/// assert!(contain(&root, std::path::Path::new("a.md")).is_ok());
/// ```
pub fn contain(root: &Root, candidate: &Path) -> Result<PathBuf, VaultError> {
    // One owner: `Containment` (W4a); this free fn delegates until the W4c close.
    Containment::new(root.clone()).resolve(candidate)
}

pub(crate) use crate::adapters::containment::io_err;
