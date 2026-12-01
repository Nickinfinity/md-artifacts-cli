//! Value types the storage ports exchange (moved from `mda-vault`, D-35): no I/O.

use crate::ports::budget::{MAX_WALK_BYTES, MAX_WALK_DEPTH, MAX_WALK_FILES};

/// The names directly under one directory. Pattern: DTO.
///
/// # Examples
///
/// ```
/// let l = mda_core::ports::DirListing::default();
/// assert!(l.dirs.is_empty() && l.files.is_empty());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DirListing {
    pub dirs: Vec<String>,
    pub files: Vec<String>,
}

/// The state of one type directory inside a vault. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// use mda_core::ports::DirState;
/// assert_ne!(DirState::Present, DirState::Blocked);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DirState {
    /// A directory (a symlink to a directory inside the vault counts).
    Present,
    /// Nothing at that name.
    Missing,
    /// Something else: a file, a FIFO, a symlink escaping the vault or dangling.
    Blocked,
}

/// Which configuration file a `ConfigStore` call addresses (spec §12). Pattern: Value Object.
///
/// # Examples
///
/// ```
/// use mda_core::ports::ConfigScope;
/// assert_ne!(ConfigScope::Machine, ConfigScope::Vault);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigScope {
    /// `<config dir>/config.toml`.
    Machine,
    /// `<vault>/.mda/config.toml`.
    Vault,
}

/// How a `VaultWalk` treats entries it does not visit. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// use mda_core::ports::WalkMode;
/// assert_ne!(WalkMode::List, WalkMode::Move);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalkMode {
    /// Visit every `.md`; other entries cost nothing.
    List,
    /// `types.move`: a symlinked `.md` and every non-dir, non-`.md` entry is counted, not visited.
    Move,
}

/// The three caps of one walk (spec §13.2); `Default` is the engine's caps. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// let c = mda_core::ports::WalkCaps::default();
/// assert_eq!(c.files, mda_core::ports::MAX_WALK_FILES);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WalkCaps {
    /// Deepest directory level entered below a start (the start is level 0).
    pub depth: usize,
    /// Work items: every `.md` met and every directory entered.
    pub files: usize,
    /// Bytes read, each file's size checked before it is read.
    pub bytes: u64,
}

impl Default for WalkCaps {
    fn default() -> Self {
        Self {
            depth: MAX_WALK_DEPTH,
            files: MAX_WALK_FILES,
            bytes: MAX_WALK_BYTES,
        }
    }
}
