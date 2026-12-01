//! `Source` and the catalog facade `ops`. The registration list itself is `ops_list.rs` (a
//! `CommandFactory`, orchestrator-owned).

use crate::command::catalog::{OpCatalog, OpInfo};
use crate::command::factory;

/// Where the session vault came from (`config.get`).
///
/// # Examples
///
/// ```
/// assert_eq!(serde_json::to_value(mda_ops::Source::Flag).unwrap(), "flag");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// `--vault` (or a client's explicit root): one process, never persisted.
    Flag,
    /// The machine file's default, or a `vault.select`/`vault.use` in this session.
    Default,
    /// No vault.
    None,
}

/// The single list of registered operations, as catalog rows (name, summary, class).
///
/// # Examples
///
/// ```
/// assert!(mda_ops::ops().iter().any(|o| o.name == "system.ops"));
/// ```
pub fn ops() -> Vec<OpInfo> {
    OpCatalog::new(factory()).list()
}
