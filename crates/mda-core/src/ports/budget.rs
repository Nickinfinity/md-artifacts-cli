//! The one walk budget (moved from `mda-vault/src/listing.rs`, D-35): every cap is checked
//! **before** the work it bounds; one budget spans a whole call, vaults included.

use crate::ports::{StoreError, WalkCaps, WalkLimit};

/// Deepest directory level entered below the start (the start is level 0).
pub const MAX_WALK_DEPTH: usize = 32;
/// Work items per walk: every `.md` file met and every directory entered (the start excluded).
pub const MAX_WALK_FILES: usize = 10_000;
/// Bytes read per walk: each file's size is added (and checked) before it is read.
pub const MAX_WALK_BYTES: u64 = 64 << 20;

/// Counters of one walk against its caps. Pattern: Value Object (stateful counter, one owner of
/// the walk limits for the `Fs` walk and the memory fake).
///
/// # Examples
///
/// ```
/// use mda_core::ports::{WalkBudget, WalkCaps};
/// let mut b = WalkBudget::new(WalkCaps { depth: 1, files: 1, bytes: 4 });
/// assert!(b.count().is_ok());
/// assert!(b.count().is_err());
/// assert!(b.depth(2).is_err());
/// assert!(b.check_bytes(5).is_err());
/// ```
#[derive(Debug, Clone)]
pub struct WalkBudget {
    caps: WalkCaps,
    files: usize,
    bytes: u64,
}

impl WalkBudget {
    /// A fresh budget.
    pub fn new(caps: WalkCaps) -> Self {
        Self {
            caps,
            files: 0,
            bytes: 0,
        }
    }

    /// Count one work item; refused once the entry cap is passed.
    pub fn count(&mut self) -> Result<(), StoreError> {
        self.files += 1;
        self.fits(0)
    }

    /// Refuse when `pending` more entries would pass the entry cap (bounds per-dir memory before
    /// sorting).
    pub fn fits(&self, pending: usize) -> Result<(), StoreError> {
        if self.files.saturating_add(pending) > self.caps.files {
            return Err(limit(WalkLimit::Files, self.caps.files as u64));
        }
        Ok(())
    }

    /// Refuse entering `level` past the depth cap.
    pub fn depth(&self, level: usize) -> Result<(), StoreError> {
        if level > self.caps.depth {
            return Err(limit(WalkLimit::Depth, self.caps.depth as u64));
        }
        Ok(())
    }

    /// Refuse before reading a file of `len` bytes that would pass the byte cap.
    pub fn check_bytes(&self, len: u64) -> Result<(), StoreError> {
        if self.bytes.saturating_add(len) > self.caps.bytes {
            return Err(limit(WalkLimit::Bytes, self.caps.bytes));
        }
        Ok(())
    }

    /// Spend `len` bytes actually read; refused when the file grew past the cap since its stat.
    pub fn spend(&mut self, len: u64) -> Result<(), StoreError> {
        self.bytes = self.bytes.saturating_add(len);
        if self.bytes > self.caps.bytes {
            return Err(limit(WalkLimit::Bytes, self.caps.bytes));
        }
        Ok(())
    }

    /// Work items counted so far.
    pub fn files(&self) -> usize {
        self.files
    }
}

fn limit(limit: WalkLimit, max: u64) -> StoreError {
    StoreError::Limit { limit, max }
}
