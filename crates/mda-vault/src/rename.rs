//! Rename a vault file without clobbering (spec §14.2): a thin delegation to `FsArtifactStore`
//! (the owner, `adapters/store.rs`).

use std::path::Path;

use mda_core::hash::ContentHash;
use mda_core::ports::ArtifactMover;

use crate::adapters::{Containment, FsArtifactStore};
use crate::{Root, VaultError};

/// Move `from` to `to` (both vault-relative) when `from`'s content hash is `expected`: verbatim when
/// `bytes` is `None`, else `to` holds `bytes`. Never overwrites (`Exists`); a crash leaves `from`, or
/// both, never neither.
///
/// # Examples
///
/// ```no_run
/// let root = mda_vault::Root::new(std::path::Path::new("/vault")).unwrap();
/// let r = mda_vault::rename_new(&root, "a.md".as_ref(), "b.md".as_ref(), "h", None, 1 << 20);
/// assert!(r.is_err());
/// ```
pub fn rename_new(
    root: &Root,
    from: &Path,
    to: &Path,
    expected: &str,
    bytes: Option<&[u8]>,
    max_bytes: u64,
) -> Result<(), VaultError> {
    FsArtifactStore::new(Containment::new(root.clone())).rename_new(
        from,
        to,
        &ContentHash::from_hex(expected),
        bytes,
        max_bytes,
    )
}
