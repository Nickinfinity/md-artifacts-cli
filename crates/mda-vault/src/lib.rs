//! All filesystem access for MD Artifacts.
//!
//! Every path a client or a vault file names passes through the `Containment` adapter before any
//! I/O, and every read is bounded by `ByteLimits`; both live inside the `Fs…` adapters. Errors are
//! [`VaultError`]; `mda-ops` maps them to codes (`ErrorTranslator`).

pub mod adapters;
pub mod config;
mod contain;
pub mod error;
mod location;

pub use contain::Root;
pub use error::{VaultError, WalkLimit};
pub use location::{Location, Where, location, set_location};
pub use mda_core::ports::{DirListing, DirState, MAX_WALK_BYTES, MAX_WALK_DEPTH, MAX_WALK_FILES};
