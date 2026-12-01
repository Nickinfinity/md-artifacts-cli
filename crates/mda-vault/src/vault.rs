//! Vault validation and the type directories: is a folder an Obsidian vault, which type dirs exist,
//! create one (create-only — no code path deletes a directory, V-11). Ports `vault.service.ts`
//! (`validateObsidianVault`, `detectVaultDirs`, `createVaultDirectory`); spec §12.1.

use std::fs;
use std::path::Path;

use mda_core::ports::{ArtifactReader, PathProvisioner};

use crate::adapters::{Containment, FsArtifactStore, FsPathProvisioner};
use crate::{Root, VaultError};

pub use mda_core::ports::DirState;

/// Validate `path` as an Obsidian vault (spec §12.1): exists (`NotFound`), is a directory
/// (`NotDir`), holds a **directory** `.obsidian` (a symlink to one is accepted) else `NotObsidian`.
///
/// # Examples
///
/// ```
/// let e = mda_vault::validate_vault(std::path::Path::new("/nonexistent-mda-doc")).unwrap_err();
/// assert!(matches!(e, mda_vault::VaultError::NotFound { .. }));
/// ```
pub fn validate_vault(path: &Path) -> Result<Root, VaultError> {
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

/// The state of the vault-relative directory `dir` inside `root`, at any depth (`contain` anchors on the nearest
/// existing ancestor, so a dir under a missing parent is `Missing`).
///
/// # Examples
///
/// ```
/// use mda_vault::{Root, DirState, dir_state};
/// let root = Root::new(&std::env::temp_dir()).unwrap();
/// let _state: DirState = dir_state(&root, "Snippets");
/// ```
pub fn dir_state(root: &Root, dir: &str) -> DirState {
    FsArtifactStore::new(Containment::new(root.clone())).dir_state(Path::new(dir))
}

/// Create type directory `dir` (one level, contained); `Ok(true)` when created, `Ok(false)` when
/// it already was a directory. A file in its place is `NotDir`; an escaping symlink `OutsideRoot`.
///
/// # Examples
///
/// ```no_run
/// use mda_vault::{Root, create_type_dir};
/// let root = Root::new(std::path::Path::new("/vault")).unwrap();
/// let created = create_type_dir(&root, "Commands").unwrap();
/// # let _ = created;
/// ```
pub fn create_type_dir(root: &Root, dir: &str) -> Result<bool, VaultError> {
    FsPathProvisioner::new(Containment::new(root.clone())).create_dir(Path::new(dir))
}
