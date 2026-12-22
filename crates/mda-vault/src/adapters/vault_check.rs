//! `VaultCheck`: is a folder an Obsidian vault (spec §12.1). The one place the check touches the
//! filesystem; `VaultInspector` and the session resolver call it.

use std::fs;
use std::path::Path;

use crate::{Root, VaultError};

/// Validates a path as an Obsidian vault. Pattern: Specification (is-a-vault, the fs-side check).
///
/// # Examples
///
/// ```
/// use mda_vault::{VaultError, adapters::VaultCheck};
/// let e = VaultCheck::validate(std::path::Path::new("/nonexistent-mda-doc")).unwrap_err();
/// assert!(matches!(e, VaultError::NotFound { .. }));
/// ```
pub struct VaultCheck;

impl VaultCheck {
    /// Validate `path` as an Obsidian vault: exists (`NotFound`), is a directory (`NotDir`), holds
    /// a **directory** `.obsidian` (a symlink to one is accepted) else `NotObsidian`.
    pub fn validate(path: &Path) -> Result<Root, VaultError> {
        let root = Root::new(path)?;
        // `metadata` follows symlinks (a linked `.obsidian` is allowed); a file or dangling link is not a dir.
        if fs::metadata(root.path().join(".obsidian")).is_ok_and(|m| m.is_dir()) {
            Ok(root)
        } else {
            Err(VaultError::NotObsidian {
                path: path.to_path_buf(),
            })
        }
    }
}
