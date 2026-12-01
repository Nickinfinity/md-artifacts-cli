//! The one refusal of `..`, absolute and prefix parts in a port path (moved from
//! `mda-vault/src/rename.rs`, D-35), before any I/O can probe outside a root.

use std::path::{Component, Path};

use crate::ports::StoreError;

/// `Ok` when every component of `rel` is a normal name; else `OutsideRoot`.
///
/// # Examples
///
/// ```
/// use std::path::Path;
/// use mda_core::ports::normal_only;
/// assert!(normal_only(Path::new("a/b.md")).is_ok());
/// assert!(normal_only(Path::new("../b.md")).is_err());
/// ```
pub fn normal_only(rel: &Path) -> Result<(), StoreError> {
    if rel.components().all(|c| matches!(c, Component::Normal(_))) {
        Ok(())
    } else {
        Err(StoreError::OutsideRoot {
            path: rel.to_path_buf(),
        })
    }
}
