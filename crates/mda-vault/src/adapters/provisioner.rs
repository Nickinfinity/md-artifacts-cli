//! `FsPathProvisioner`: the one owner of folder creation (§4.4): the writer, the mover and the
//! type directories all create folders here, create-only, contained before the I/O.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use mda_core::ports::{PathProvisioner, StoreError, normal_only};

use crate::VaultError;
use crate::adapters::Containment;
use crate::adapters::containment::io_err;

/// Creates folders under its root, create-only, contained before the I/O. Pattern: Adapter (port
/// `PathProvisioner` on the filesystem).
///
/// # Examples
///
/// ```
/// use mda_core::ports::PathProvisioner;
/// use mda_vault::{Root, adapters::{Containment, FsPathProvisioner}};
/// let p = FsPathProvisioner::new(Containment::new(Root::new(&std::env::temp_dir()).unwrap()));
/// assert!(p.ensure_dirs(std::path::Path::new("../x")).is_err());
/// ```
#[derive(Debug, Clone)]
pub struct FsPathProvisioner {
    at: Containment,
}

impl FsPathProvisioner {
    /// Create folders under `at`'s root.
    pub fn new(at: Containment) -> Self {
        Self { at }
    }
}

impl PathProvisioner for FsPathProvisioner {
    fn ensure_dirs(&self, rel: &Path) -> Result<Vec<PathBuf>, StoreError> {
        // Only normal names: `a/../b` is never created under a different spelling, and a `..` is
        // refused before any prefix is probed.
        normal_only(rel)?;
        // One contained `create_dir` per segment (never `create_dir_all`): each prefix is resolved
        // right before its own create, so a link out of the root stops the walk there.
        // shortcut: a failure part-way leaves unreported folders; report them if a client needs to clean up
        let mut prefix = PathBuf::new();
        let mut made = Vec::new();
        for c in rel.components() {
            prefix.push(c);
            if self.create_dir(&prefix)? {
                made.push(prefix.clone());
            }
        }
        // Re-contain once the chain exists: a component swapped for a link after its create is caught now.
        self.at.resolve(rel)?;
        Ok(made)
    }

    fn create_dir(&self, rel: &Path) -> Result<bool, StoreError> {
        // One level, contained right before the I/O; create-only, nothing here removes a path.
        let full = self.at.resolve(rel)?;
        log::debug!("mkdir {}", full.display());
        match fs::create_dir(&full) {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                if fs::metadata(&full).is_ok_and(|m| m.is_dir()) {
                    Ok(false)
                } else {
                    Err(VaultError::NotDir { path: full })
                }
            }
            Err(e) => Err(io_err(&full, &e)),
        }
    }
}
