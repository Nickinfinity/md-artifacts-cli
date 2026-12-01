//! THE command list for MD Artifacts. Every operation any client can perform is registered once
//! here and reached through an [`EngineClient`]: by the CLI, by `mda serve`, and later by the TUI and MCP.

pub mod artifact;
pub mod artifact_rename;
mod artifact_rewrite;
pub mod artifact_write;
pub mod client;
pub mod command;
pub mod error;
pub mod executor;
pub mod index;
pub mod index_create;
pub mod leetcode;
pub mod leetcode_create;
pub mod leetcode_put;
pub mod leetcode_write;
pub mod location;
pub mod naming;
mod ops_list;
pub mod prefill;
pub mod registry;
mod rename_links;
pub mod render;
pub mod scope;
pub mod services;
pub mod session;
pub mod system;
pub mod testing;
pub mod types;
pub mod types_move;
pub mod validate;
pub mod vars;
pub mod varsets;
pub mod vault;
pub mod write_file;

pub use client::EngineClient;
pub use command::catalog::OpCatalog;
pub use command::factory::CommandFactory;
pub use error::OpError;
pub use mda_core::kinds::{ArtifactKind, DeliveryKind, KindDescriptor, KindRegistry};
pub use mda_core::registry::{ArtifactType, Format};
pub use mda_vault::{Root, adapters::Containment};
pub use registry::{Source, ops};

/// The protocol version this engine speaks. Single owner for `system.version` and `initialize`.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_ops::PROTOCOL, "3.0");
/// ```
pub const PROTOCOL: &str = "3.0";
