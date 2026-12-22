//! `Root` and the path cap. The containment rule itself is `adapters::Containment`.

use std::path::{Path, PathBuf};

use crate::VaultError;

/// Longest joined path `contain` will look at; checked before any filesystem work.
pub const MAX_PATH_BYTES: usize = 4096;

/// A canonicalized directory that writes and reads are contained to.
///
/// Pattern: Value Object.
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

pub(crate) use crate::adapters::containment::io_err;
