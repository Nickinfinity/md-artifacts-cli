//! `artifact.read` and `artifact.tree`: parse one artifact file (with its content hash); list one
//! level of a type directory. Split by role (W4c1): the DTOs, the pure path rules, the load hubs
//! and the tree listing; every public path stays `mda_ops::artifact::X`.

mod load;
mod paths;
mod tree;
mod types;

#[cfg(test)]
mod tests;

pub use load::read;
pub(crate) use load::{load_at, locate, locate_generic, read_at, refuse_no_payload};
pub(crate) use paths::{
    artifact_path, bad_path, canonical, check_dirs, check_dirs_at, generic_path, generic_type,
    leetcode_path, mid_dirs, no_dot_below_root, segments,
};
pub use tree::tree;
pub use types::{
    LeetCodeTree, ReadRequest, ReadResponse, TreeError, TreeFile, TreeRequest, TreeResponse,
};

/// Largest artifact file read (checked by the store before reading).
pub const MAX_ARTIFACT_BYTES: u64 = 1 << 20;
