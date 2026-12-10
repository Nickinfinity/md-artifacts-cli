//! The storage ports (W4a): small role traits the engine reaches the filesystem through. Declared
//! here (pure, no I/O); implemented by `mda-vault`'s `Fs…` adapters (security inside) and by
//! `MemoryArtifactStore` (test fake). Every path is **relative** to the adapter's own root.

pub mod budget;
#[cfg(any(test, feature = "test-fakes"))]
pub mod contract;
pub mod error;
#[cfg(any(test, feature = "test-fakes"))]
pub mod memory;
pub mod rel;
pub mod types;

use std::path::{Path, PathBuf};

pub use crate::hash::ContentHash;
pub use budget::{MAX_WALK_BYTES, MAX_WALK_DEPTH, MAX_WALK_FILES, WalkBudget};
pub use error::{StoreError, WalkLimit};
pub use rel::normal_only;
pub use types::{ConfigScope, DirListing, DirState, WalkCaps, WalkMode};

/// Read side of a store. Pattern: Port (Interface Segregation: readers never see writes).
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_core::ports::ArtifactReader) {}
/// ```
pub trait ArtifactReader {
    /// Read `rel`, refused before reading when larger than `max`.
    fn read(&self, rel: &Path, max: u64) -> Result<Vec<u8>, StoreError>;
    /// The size of `rel` without reading it.
    fn len(&self, rel: &Path) -> Result<u64, StoreError>;
    /// The sub-directory and `.md` names directly under `rel`, sorted.
    fn list(&self, rel: &Path) -> Result<DirListing, StoreError>;
    /// Whether `rel` is a directory, missing, or blocked.
    fn dir_state(&self, rel: &Path) -> DirState;
    /// The contained absolute path of `rel`, symlinks resolved (the identity the dot rule and the
    /// moved-file skip compare); `OutsideRoot` when it cannot be proven inside.
    fn canonical(&self, rel: &Path) -> Result<PathBuf, StoreError>;
}

/// Atomic, hash-checked writes. Pattern: Port.
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_core::ports::FileWriter) {}
/// ```
pub trait FileWriter {
    /// Create `rel` (missing folders created); never overwrites (`Exists`).
    fn create_new(&self, rel: &Path, bytes: &[u8]) -> Result<(), StoreError>;
    /// Replace `rel` when its current content hashes to `expected` (`Conflict` otherwise).
    fn replace(
        &self,
        rel: &Path,
        bytes: &[u8],
        expected: &ContentHash,
        max: u64,
    ) -> Result<(), StoreError>;
    /// Delete `rel` when its current content hashes to `expected`.
    fn delete(&self, rel: &Path, expected: &ContentHash, max: u64) -> Result<(), StoreError>;
}

/// No-clobber rename. Pattern: Port.
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_core::ports::ArtifactMover) {}
/// ```
pub trait ArtifactMover {
    /// Move `from` to `to` when `from` hashes to `expected`: verbatim when `bytes` is `None`, else
    /// `to` holds `bytes`; never overwrites (`Exists`).
    fn rename_new(
        &self,
        from: &Path,
        to: &Path,
        expected: &ContentHash,
        bytes: Option<&[u8]>,
        max: u64,
    ) -> Result<(), StoreError>;
}

/// Everything a vault store does. Pattern: Port (role union, blanket-implemented).
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_core::ports::ArtifactStore) {}
/// ```
pub trait ArtifactStore: ArtifactReader + FileWriter + ArtifactMover {}

impl<T: ArtifactReader + FileWriter + ArtifactMover + ?Sized> ArtifactStore for T {}

// A shared store (`Rc`) is the same store: one walker and its seeding handles see one tree.
impl<T: ArtifactReader + ?Sized> ArtifactReader for std::rc::Rc<T> {
    fn read(&self, rel: &Path, max: u64) -> Result<Vec<u8>, StoreError> {
        (**self).read(rel, max)
    }
    fn len(&self, rel: &Path) -> Result<u64, StoreError> {
        (**self).len(rel)
    }
    fn list(&self, rel: &Path) -> Result<DirListing, StoreError> {
        (**self).list(rel)
    }
    fn dir_state(&self, rel: &Path) -> DirState {
        (**self).dir_state(rel)
    }
    fn canonical(&self, rel: &Path) -> Result<PathBuf, StoreError> {
        (**self).canonical(rel)
    }
}

impl<T: FileWriter + ?Sized> FileWriter for std::rc::Rc<T> {
    fn create_new(&self, rel: &Path, bytes: &[u8]) -> Result<(), StoreError> {
        (**self).create_new(rel, bytes)
    }
    fn replace(
        &self,
        rel: &Path,
        bytes: &[u8],
        expected: &ContentHash,
        max: u64,
    ) -> Result<(), StoreError> {
        (**self).replace(rel, bytes, expected, max)
    }
    fn delete(&self, rel: &Path, expected: &ContentHash, max: u64) -> Result<(), StoreError> {
        (**self).delete(rel, expected, max)
    }
}

impl<T: ConfigStore + ?Sized> ConfigStore for std::rc::Rc<T> {
    fn read(&self, scope: ConfigScope) -> Result<Option<(Vec<u8>, ContentHash)>, StoreError> {
        (**self).read(scope)
    }
    fn write(
        &self,
        scope: ConfigScope,
        bytes: &[u8],
        expected: Option<&ContentHash>,
    ) -> Result<(), StoreError> {
        (**self).write(scope, bytes, expected)
    }
}

impl<T: ArtifactMover + ?Sized> ArtifactMover for std::rc::Rc<T> {
    fn rename_new(
        &self,
        from: &Path,
        to: &Path,
        expected: &ContentHash,
        bytes: Option<&[u8]>,
        max: u64,
    ) -> Result<(), StoreError> {
        (**self).rename_new(from, to, expected, bytes, max)
    }
}

/// Creates folders, create-only. Pattern: Port (the one owner of folder creation, §4.4).
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_core::ports::PathProvisioner) {}
/// ```
pub trait PathProvisioner {
    /// Create `rel` and its missing ancestors; `Ok(true)` when something was created.
    fn ensure_dir(&self, rel: &Path) -> Result<bool, StoreError>;
    /// Create one level `rel`; `Ok(false)` when it already was a directory, `NotDir` for a file.
    fn create_dir(&self, rel: &Path) -> Result<bool, StoreError>;
    /// Create `rel` and its missing ancestors, one contained level at a time; the newly created
    /// dirs, outermost first. A file segment is a `StoreError` (W10, D-136).
    fn ensure_dirs(&self, rel: &Path) -> Result<Vec<PathBuf>, StoreError>;
}

impl<T: PathProvisioner + ?Sized> PathProvisioner for std::rc::Rc<T> {
    fn ensure_dir(&self, rel: &Path) -> Result<bool, StoreError> {
        (**self).ensure_dir(rel)
    }
    fn create_dir(&self, rel: &Path) -> Result<bool, StoreError> {
        (**self).create_dir(rel)
    }
    fn ensure_dirs(&self, rel: &Path) -> Result<Vec<PathBuf>, StoreError> {
        (**self).ensure_dirs(rel)
    }
}

/// The two configuration files, as bytes (parsing stays with the config model). Pattern: Port.
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_core::ports::ConfigStore) {}
/// ```
pub trait ConfigStore {
    /// The file's bytes and hash, `None` when absent.
    fn read(&self, scope: ConfigScope) -> Result<Option<(Vec<u8>, ContentHash)>, StoreError>;
    /// Write the file; `expected` is the hash last read (`None`: it must not exist).
    fn write(
        &self,
        scope: ConfigScope,
        bytes: &[u8],
        expected: Option<&ContentHash>,
    ) -> Result<(), StoreError>;
}

/// The visitor of one walk: `(start position in starts, root-relative path, bytes or error)`.
pub type WalkVisit<'v> = dyn FnMut(usize, &str, Result<Vec<u8>, StoreError>) + 'v;

/// The bounded walk over several roots under one budget. Pattern: Port.
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_core::ports::VaultWalk) {}
/// ```
pub trait VaultWalk {
    /// Visit every `.md` under each `(root index, rel)` start, in order, depth-first; the visitor
    /// gets the start's **position** in `starts`. Returns what a `Move` walk left behind (0 for
    /// `List`). Caps refuse the whole call.
    fn walk(
        &self,
        starts: &[(usize, &str)],
        max_file: u64,
        mode: WalkMode,
        visit: &mut WalkVisit<'_>,
    ) -> Result<usize, StoreError>;
}
