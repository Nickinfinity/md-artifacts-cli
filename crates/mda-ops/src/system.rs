//! The `system.*` ops. Stubs landed by H0.0; T0.2 implements them.

pub mod catalog;
use serde::{Deserialize, Serialize};

use crate::OpError;
use crate::command::catalog::OpCatalog;
use crate::command::{ExecutionContext, OpClass, OpMeta, OpRun, factory, respond};

/// `system.version` takes no params.
///
/// Pattern: DTO (request).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VersionRequest {}

impl OpMeta for VersionRequest {
    const NAME: &'static str = "system.version";
    const CLASS: OpClass = OpClass::Read;
}

impl OpRun for VersionRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<serde_json::Value, OpError> {
        respond(version(cx, *self))
    }
}

/// The engine and protocol versions.
///
/// Pattern: DTO (response).
#[derive(Serialize)]
pub struct VersionResponse {
    pub engine: String,
    pub protocol: String,
}

/// `system.ops` takes no params.
///
/// Pattern: DTO (request).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListOpsRequest {}

impl OpMeta for ListOpsRequest {
    const NAME: &'static str = "system.ops";
    const CLASS: OpClass = OpClass::Read;
}

impl OpRun for ListOpsRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<serde_json::Value, OpError> {
        respond(list_ops(cx, *self))
    }
}

/// Every registered op.
///
/// Pattern: DTO (response).
#[derive(Serialize)]
pub struct ListOpsResponse {
    pub ops: Vec<OpInfo>,
}

/// One op's name, summary and class (what it may touch; protocol 3.0, D-14).
///
/// Pattern: DTO (response row).
#[derive(Serialize)]
pub struct OpInfo {
    pub name: String,
    pub summary: String,
    pub class: OpClass,
}

/// `system.version`: the engine and protocol versions.
///
/// # Examples
///
/// ```
/// let v = mda_ops::testing::Fixture::new(None).with(|cx| mda_ops::system::version(cx, mda_ops::system::VersionRequest {})).unwrap();
/// assert_eq!(v.protocol, mda_ops::PROTOCOL);
/// ```
pub fn version(
    _cx: &ExecutionContext<'_>,
    _req: VersionRequest,
) -> Result<VersionResponse, OpError> {
    Ok(VersionResponse {
        engine: env!("CARGO_PKG_VERSION").to_owned(),
        protocol: crate::PROTOCOL.to_owned(),
    })
}

/// `system.ops`: every registered op, in registry order, read from [`OpCatalog`]: name, summary and
/// class (`read` | `vault_write` | `workspace_write` | `config`).
///
/// # Examples
///
/// ```
/// let r = mda_ops::testing::Fixture::new(None).with(|cx| mda_ops::system::list_ops(cx, mda_ops::system::ListOpsRequest {})).unwrap();
/// assert_eq!(r.ops.len(), mda_ops::ops().len());
/// ```
pub fn list_ops(
    _cx: &ExecutionContext<'_>,
    _req: ListOpsRequest,
) -> Result<ListOpsResponse, OpError> {
    let ops = OpCatalog::new(factory())
        .list()
        .into_iter()
        .map(|o| OpInfo {
            name: o.name.to_owned(),
            summary: o.summary.to_owned(),
            class: o.class,
        })
        .collect();
    Ok(ListOpsResponse { ops })
}
