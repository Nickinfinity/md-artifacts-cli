//! `types.move.plan` / `types.move.apply`: move a type's `.md` files to a new location —
//! copy, verify, switch the location, delete the sources (spec §15, D-9, D-18, D-19).
//! `plan` writes nothing; `apply` re-walks the source, checks it against the plan, and only then
//! writes. Non-`.md` entries are left behind (warned); a crashed move is not resumed (D-18).

use crate::OpError;
use crate::location::{LocationSpec, LocationView};
use crate::scope::FileRef;
use crate::services::type_move::TypeMove;
use mda_core::registry::ArtifactType;

use crate::command::{ExecutionContext, OpClass, OpMeta, OpRun, PlannedCommand, respond};

impl OpMeta for PlanRequest {
    const NAME: &'static str = "types.move.plan";
    const CLASS: OpClass = OpClass::Read;
}

impl OpRun for PlanRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<serde_json::Value, OpError> {
        respond(plan(cx, *self))
    }
}

impl OpMeta for ApplyRequest {
    const NAME: &'static str = "types.move.apply";
    const CLASS: OpClass = OpClass::VaultWrite;
}

impl OpRun for ApplyRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<serde_json::Value, OpError> {
        respond(apply(cx, *self))
    }
}

pub(crate) mod shared;

/// `types.move.plan` request: the type and where it would go (`{}` = the default location).
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::types_move::PlanRequest =
///     serde_json::from_value(serde_json::json!({"type": "Snippet", "to": {"dir": "Lib"}})).unwrap();
/// assert_eq!(r.to.dir.as_deref(), Some("Lib"));
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanRequest {
    #[serde(rename = "type")]
    pub artifact_type: ArtifactType,
    pub to: LocationSpec,
}

/// `types.move.plan` response: the files a move would copy (virtual path + hash), the targets that
/// already exist or cannot be written (virtual paths), their total size, and the warnings.
///
/// Pattern: DTO (response).
///
/// # Examples
///
/// ```
/// let r = mda_ops::types_move::PlanResponse { files: vec![], conflicts: vec![], bytes: 0, warnings: vec![] };
/// assert_eq!(serde_json::to_string(&r).unwrap(), r#"{"files":[],"conflicts":[],"bytes":0,"warnings":[]}"#);
/// ```
#[derive(Debug, serde::Serialize)]
pub struct PlanResponse {
    pub files: Vec<FileRef>,
    pub conflicts: Vec<String>,
    pub bytes: u64,
    pub warnings: Vec<OpError>,
}

/// `types.move.apply` request: the plan's `files` are the contract; a changed set is refused.
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::types_move::ApplyRequest =
///     serde_json::from_value(serde_json::json!({"type": "Snippet", "to": {}, "files": []})).unwrap();
/// assert!(r.files.is_empty());
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApplyRequest {
    #[serde(rename = "type")]
    pub artifact_type: ArtifactType,
    pub to: LocationSpec,
    pub files: Vec<FileRef>,
}

/// `types.move.apply` response: how many files moved, the new location, the warnings.
///
/// Pattern: DTO (response).
///
/// # Examples
///
/// ```
/// use mda_ops::types_move::ApplyResponse;
/// use mda_ops::location::LocationView;
/// let r = ApplyResponse { moved: 0, location: LocationView { vault: "/v".into(), dir: None, root: Some(true) }, warnings: vec![] };
/// assert_eq!(serde_json::to_value(&r).unwrap()["moved"], 0);
/// ```
#[derive(Debug, serde::Serialize)]
pub struct ApplyResponse {
    pub moved: usize,
    pub location: LocationView,
    pub warnings: Vec<OpError>,
}

/// `types.move.plan`: list the source files and the targets in the way. Writes nothing.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, types_move::{plan, PlanRequest}};
/// let req: PlanRequest = serde_json::from_value(serde_json::json!({"type": "Snippet", "to": {}})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| plan(cx, req)).unwrap_err().code, "config.invalid");
/// ```
pub fn plan(cx: &ExecutionContext<'_>, req: PlanRequest) -> Result<PlanResponse, OpError> {
    TypeMove {
        t: req.artifact_type,
        to: req.to,
    }
    .plan(cx)
}

/// `types.move.apply`: copy → verify → switch → delete (D-9). Every check runs before the first
/// write; a failure before the switch removes only this call's copies; after it nothing is undone.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, types_move::{apply, ApplyRequest}};
/// let req: ApplyRequest = serde_json::from_value(serde_json::json!({"type": "Snippet", "to": {}, "files": []})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| apply(cx, req)).unwrap_err().code, "config.invalid");
/// ```
pub fn apply(cx: &ExecutionContext<'_>, req: ApplyRequest) -> Result<ApplyResponse, OpError> {
    TypeMove {
        t: req.artifact_type,
        to: req.to,
    }
    .apply(cx, req.files)
}
