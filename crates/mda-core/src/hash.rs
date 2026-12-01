//! The content hash (spec §5: SHA-256, lowercase hex) every write is checked against.

use sha2::{Digest, Sha256};

/// A file's SHA-256 content hash, lowercase hex. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// use mda_core::hash::ContentHash;
/// assert_eq!(
///     ContentHash::of(b"").as_str(),
///     "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ContentHash(String);

impl ContentHash {
    /// Hash `bytes`.
    pub fn of(bytes: &[u8]) -> Self {
        use std::fmt::Write;
        let hex = Sha256::digest(bytes)
            .iter()
            .fold(String::with_capacity(64), |mut s, b| {
                let _ = write!(s, "{b:02x}"); // writing to a String cannot fail
                s
            });
        Self(hex)
    }

    /// Wrap a hash a client sent (compared as is; a malformed one simply never matches).
    pub fn from_hex(hex: impl Into<String>) -> Self {
        Self(hex.into())
    }

    /// The hex text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
