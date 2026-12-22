//! `artifact.repair_title`: set a note's H1 to its file stem (spec §1.5).

use mda_core::edit::RepairTitle;
use mda_core::naming::stem::StemTitle;

use super::WriteResponse;
use crate::OpError;
use crate::artifact::locate_generic;
use crate::command::{ExecutionContext, OpClass, OpMeta, OpRun, respond};

/// `artifact.repair_title` params: the note and the hash last read. Pattern: Command (the request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::artifact_write::RepairTitleRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Snippets/a.md", "expectedHash": "h"})).unwrap();
/// assert_eq!(r.path, "Snippets/a.md");
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RepairTitleRequest {
    pub path: String,
    pub expected_hash: String,
}

impl OpMeta for RepairTitleRequest {
    const NAME: &'static str = "artifact.repair_title";
    const CLASS: OpClass = OpClass::VaultWrite;
}

impl OpRun for RepairTitleRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<serde_json::Value, OpError> {
        respond(repair_title(cx, *self))
    }
}

/// `artifact.repair_title`: replace the H1 with the stem of `path` (inserted when missing), the
/// description kept, when the file's hash is `expectedHash`. Names are not checked: an update.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, artifact_write::{repair_title, RepairTitleRequest}};
/// let req: RepairTitleRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Snippets/a.md", "expectedHash": "h"})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| repair_title(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn repair_title(
    cx: &ExecutionContext<'_>,
    req: RepairTitleRequest,
) -> Result<WriteResponse, OpError> {
    let r = locate_generic(cx, &req.path)?;
    let edit = RepairTitle {
        stem: StemTitle::parse(&r.virt).as_str().to_owned(),
    };
    cx.services
        .artifacts
        .rewriter()
        .rewrite(cx, &r, &req.expected_hash, &edit)
}
