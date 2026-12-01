//! Vault writes: thin delegations to `FsFileWriter` (the owner, `adapters/writer.rs`): atomic,
//! contained, guarded by the SHA-256 content hash the client last read (P-7).

use std::path::Path;

use mda_core::hash::ContentHash;
use mda_core::ports::FileWriter;

use crate::adapters::{Containment, FsFileWriter};
use crate::{Root, VaultError};

fn writer(root: &Root) -> FsFileWriter {
    FsFileWriter::new(Containment::new(root.clone()))
}

/// SHA-256 of `bytes`, lower-case hex: the content hash every write is checked against.
///
/// # Examples
///
/// ```
/// assert_eq!(
///     mda_vault::content_hash(b""),
///     "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
/// );
/// ```
pub fn content_hash(bytes: &[u8]) -> String {
    // One owner: `ContentHash` (W4a); this free fn delegates until the W4c close.
    ContentHash::of(bytes).as_str().to_owned()
}

/// Create `rel` with `bytes`, creating missing directories; never overwrites (`Exists`).
///
/// # Examples
///
/// ```no_run
/// use mda_vault::{Root, create_new};
/// let root = Root::new(std::path::Path::new("/vault")).unwrap();
/// create_new(&root, std::path::Path::new("Templates/a.md"), b"x").unwrap();
/// ```
pub fn create_new(root: &Root, rel: &Path, bytes: &[u8]) -> Result<(), VaultError> {
    writer(root).create_new(rel, bytes)
}

/// Replace `rel` with `bytes` when its current content hashes to `expected` (`Conflict`
/// otherwise); the current file is read bounded by `max_bytes`.
///
/// # Examples
///
/// ```no_run
/// use mda_vault::{Root, replace};
/// let root = Root::new(std::path::Path::new("/vault")).unwrap();
/// replace(&root, std::path::Path::new("Templates/a.md"), b"y", "e3b0…", 1 << 20).unwrap();
/// ```
pub fn replace(
    root: &Root,
    rel: &Path,
    bytes: &[u8],
    expected: &str,
    max_bytes: u64,
) -> Result<(), VaultError> {
    writer(root).replace(rel, bytes, &ContentHash::from_hex(expected), max_bytes)
}

/// Delete `rel` when its content hashes to `expected`; a symlink is refused (`NotRegular`) and its
/// target never touched (W-1).
///
/// # Examples
///
/// ```no_run
/// use mda_vault::{Root, delete};
/// let root = Root::new(std::path::Path::new("/vault")).unwrap();
/// delete(&root, std::path::Path::new("Templates/a.md"), "e3b0…", 1 << 20).unwrap();
/// ```
pub fn delete(root: &Root, rel: &Path, expected: &str, max_bytes: u64) -> Result<(), VaultError> {
    writer(root).delete(rel, &ContentHash::from_hex(expected), max_bytes)
}
