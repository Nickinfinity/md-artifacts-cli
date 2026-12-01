//! `HashGuard`: the optimistic-concurrency check every replace / delete / rename passes.

use std::path::Path;

use mda_core::hash::ContentHash;

use crate::VaultError;

/// Refuses a write when the file's current bytes do not hash to the one the client last read
/// (`Conflict`). Pattern: Guard (collaborator inside the adapters).
///
/// # Examples
///
/// ```
/// use mda_core::hash::ContentHash;
/// use mda_vault::adapters::HashGuard;
/// let p = std::path::Path::new("a.md");
/// assert!(HashGuard.check(p, b"x", &ContentHash::of(b"x")).is_ok());
/// assert!(HashGuard.check(p, b"x", &ContentHash::of(b"y")).is_err());
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct HashGuard;

impl HashGuard {
    /// `Ok` when `current` hashes to `expected`.
    pub fn check(
        &self,
        path: &Path,
        current: &[u8],
        expected: &ContentHash,
    ) -> Result<(), VaultError> {
        let actual = ContentHash::of(current);
        if &actual == expected {
            return Ok(());
        }
        Err(VaultError::Conflict {
            path: path.to_path_buf(),
            expected: expected.as_str().to_owned(),
            actual: actual.as_str().to_owned(),
        })
    }
}
