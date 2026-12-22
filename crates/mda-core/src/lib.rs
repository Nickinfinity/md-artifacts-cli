//! Pure domain logic for MD Artifacts: the artifact model, parsing, serialization and rendering.
//!
//! This crate performs no I/O: no filesystem, no process, no clock, no environment, no stdout.
//! Every client reaches it through `mda-ops`.

pub mod delivery;
pub mod document;
pub mod edit;
pub mod error;
pub mod hash;
pub mod index;
pub mod kinds;
pub mod language;
pub mod leetcode;
pub mod model;
pub mod names;
pub mod naming;
pub mod parse;
pub mod payload;
pub mod ports;
pub mod properties;
pub mod registry;
pub mod render;
pub mod validate;
pub mod variables;
pub mod varset;
pub mod vks;
