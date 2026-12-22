//! The vault crate's error type: the storage ports' `StoreError`, moved into `mda-core` (W4a, D-29)
//! and re-exported here under its historical name, so `mda_vault::VaultError` paths and patterns
//! keep compiling.

pub use mda_core::ports::{StoreError as VaultError, WalkLimit};
