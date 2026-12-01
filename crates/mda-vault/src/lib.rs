//! All filesystem access for MD Artifacts.
//!
//! Every path a client or a vault file names passes through [`contain`] before any I/O, and every
//! read is bounded by [`read_bounded`]. Errors are [`VaultError`]; `mda-ops` maps them to codes.

pub mod adapters;
pub mod config;
mod contain;
pub mod error;
mod listing;
mod location;
mod read;
mod rename;
mod vault;
mod write;

pub use contain::{Root, contain, plain_path};
pub use error::{VaultError, WalkLimit};
pub use listing::{
    DirListing, MAX_WALK_BYTES, MAX_WALK_DEPTH, MAX_WALK_FILES, list_dir, walk_md, walk_md_move,
    walk_md_multi,
};
pub use location::{Location, Where, location, set_location};
pub use read::{file_len, read_bounded};
pub use rename::rename_new;
pub use vault::{DirState, create_type_dir, dir_state, validate_vault};
pub use write::{content_hash, create_new, delete, replace};
