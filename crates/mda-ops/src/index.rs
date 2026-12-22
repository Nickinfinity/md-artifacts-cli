//! `index.plan` and `index.run` (spec §8): plan an index's steps and destination candidates, then write
//! every linked whole-file artifact into the client's workspace in one non-interactive batch.

use std::collections::BTreeMap;

use mda_core::index::Heal;
use mda_core::index::wiki_link::RelPathError;
use mda_core::render::Values;
use serde_json::Value;

use crate::command::PlannedCommand;
use crate::write_file::WriteFileResponse;
use crate::{OpError, error};

mod delivery;
mod heal;
pub use delivery::IndexDelivery;
pub use heal::{Ambiguous, HealRequest, HealResponse, Relocated, heal};

/// Most links one index may hold (`index.plan`), checked before any linked read.
pub const MAX_LINKS: usize = 1_000;
/// Most steps one `index.run` (or paths one `index.create`) may carry, checked before any read.
pub const MAX_STEPS: usize = 1_000;

/// `index.plan` params: the index path and the folder the run starts from (`""` = workspace root).
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::index::PlanRequest = serde_json::from_value(serde_json::json!({"path": "Templates/i.md"})).unwrap();
/// assert!(r.mirror_from.is_empty());
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlanRequest {
    pub path: String,
    #[serde(default)]
    pub mirror_from: String,
    /// Values for the tokens in members' `MDArtifact_SugDir` entries (D-135).
    #[serde(default)]
    pub values: Values,
}

/// One planned step: the raw link, its normalised path and dir, the offered destinations, why it
/// would be skipped (if it would), where a missing member went (`heal`), and the
/// `index.output_conflict` its default destination hits (if it does).
///
/// Pattern: DTO (response row).
///
/// # Examples
///
/// ```
/// let s = mda_ops::index::PlanStep { raw: "a".into(), rel_path: "a.md".into(), rel_dir: String::new(), candidates: vec![], skip: None, heal: None, conflict: None };
/// assert!(serde_json::to_string(&s).unwrap().contains(r#""relPath":"a.md""#));
/// ```
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanStep {
    pub raw: String,
    pub rel_path: String,
    pub rel_dir: String,
    pub candidates: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip: Option<OpError>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heal: Option<Heal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conflict: Option<OpError>,
}

/// A link target `safe_rel_path` rejected, with its `path.*` code.
///
/// Pattern: Value Object.
///
/// # Examples
///
/// ```
/// let r = mda_ops::index::Rejected { raw: "../x".into(), code: "path.parent_segment" };
/// assert!(serde_json::to_string(&r).unwrap().contains("parent_segment"));
/// ```
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct Rejected {
    pub raw: String,
    pub code: &'static str,
}

/// `index.plan` response.
///
/// Pattern: DTO (response).
///
/// # Examples
///
/// ```
/// let r = mda_ops::index::PlanResponse { steps: vec![], rejected: vec![] };
/// assert_eq!(serde_json::to_string(&r).unwrap(), r#"{"steps":[],"rejected":[]}"#);
/// ```
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct PlanResponse {
    pub steps: Vec<PlanStep>,
    pub rejected: Vec<Rejected>,
}

/// One `index.run` step: the linked path (as planned), the workspace-relative destination folder, and an
/// optional output file name.
///
/// Pattern: DTO (response row).
///
/// # Examples
///
/// ```
/// let s: mda_ops::index::RunStep = serde_json::from_value(serde_json::json!({"relPath": "a.md", "destDir": ""})).unwrap();
/// assert!(s.file_name.is_none());
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RunStep {
    pub rel_path: String,
    pub dest_dir: String,
    #[serde(default)]
    pub file_name: Option<String>,
}

/// `index.run` params: the index, the client's workspace root (absolute), the steps and one values map.
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::index::RunRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Templates/i.md", "workspaceRoot": "/w", "steps": []})).unwrap();
/// assert!(r.values.is_empty());
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RunRequest {
    pub path: String,
    pub workspace_root: String,
    pub steps: Vec<RunStep>,
    #[serde(default)]
    pub values: Values,
}

/// One result of a batch (`index.run`, `index.create`): written, or skipped with a code.
///
/// # Examples
///
/// ```
/// let s = mda_ops::index::StepResult::skipped("a".into(), mda_ops::OpError::new("file.exists"));
/// assert!(serde_json::to_string(&s).unwrap().contains(r#""status":"skipped""#));
/// ```
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(
    tag = "status",
    rename_all = "lowercase",
    rename_all_fields = "camelCase"
)]
pub enum StepResult {
    Written {
        rel_path: String,
        path: String,
        hash: String,
        /// The step's warnings as the child command returned them (D-142).
        warnings: Value,
        contains_escape: bool,
        /// The workspace-relative folders this step created, outermost first (absent when none).
        #[serde(skip_serializing_if = "Vec::is_empty")]
        created_dirs: Vec<String>,
    },
    Skipped {
        rel_path: String,
        code: &'static str,
        params: BTreeMap<String, String>,
        /// Folders created before the step failed (absent when none).
        #[serde(skip_serializing_if = "Vec::is_empty")]
        created_dirs: Vec<String>,
    },
}

impl StepResult {
    /// A written step, from `artifact.write_file`'s response.
    pub fn written(rel_path: String, w: WriteFileResponse) -> Self {
        Self::Written {
            rel_path,
            path: w.path,
            hash: w.hash,
            warnings: serde_json::to_value(&w.warnings).unwrap_or(Value::Null),
            contains_escape: w.contains_escape,
            created_dirs: w.created_dirs,
        }
    }

    /// A skipped step: the error's code and params.
    pub fn skipped(rel_path: String, e: OpError) -> Self {
        Self::skipped_after(rel_path, e, Vec::new())
    }

    /// A skipped step that had already created `created_dirs` (they stay; the run never undoes).
    pub fn skipped_after(rel_path: String, e: OpError, created_dirs: Vec<String>) -> Self {
        Self::Skipped {
            rel_path,
            code: e.code,
            params: e.params,
            created_dirs,
        }
    }
}

/// A batch response: every step's result in order, plus the two counts.
///
/// Pattern: DTO (response).
///
/// # Examples
///
/// ```
/// use mda_ops::{OpError, index::{BatchResponse, StepResult}};
/// let b = BatchResponse::new(vec![StepResult::skipped("a".into(), OpError::new("file.exists"))]);
/// assert_eq!((b.written, b.skipped), (0, 1));
/// ```
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct BatchResponse {
    pub results: Vec<StepResult>,
    pub written: usize,
    pub skipped: usize,
}

impl BatchResponse {
    /// Wrap results, counting each status.
    pub fn new(results: Vec<StepResult>) -> Self {
        let written = results
            .iter()
            .filter(|r| matches!(r, StepResult::Written { .. }))
            .count();
        let skipped = results.len() - written;
        Self {
            results,
            written,
            skipped,
        }
    }
}

/// A `safe_rel_path` rejection as an op error: its `path.*` code with the raw string as `path`.
///
/// # Examples
///
/// ```
/// use mda_core::index::wiki_link::RelPathError;
/// let e = mda_ops::index::path_error(RelPathError::Absolute, "/etc");
/// assert_eq!((e.code, e.params["path"].as_str()), ("path.absolute", "/etc"));
/// ```
pub fn path_error(e: RelPathError, raw: &str) -> OpError {
    OpError::new(e.code()).with("path", raw)
}

/// `index.limit{limit, max}`.
///
/// # Examples
///
/// ```
/// let e = mda_ops::index::limit_error("links", 1000);
/// assert_eq!((e.params["limit"].as_str(), e.params["max"].as_str()), ("links", "1000"));
/// ```
pub fn limit_error(limit: &str, max: usize) -> OpError {
    OpError::new(error::INDEX_LIMIT)
        .with("limit", limit)
        .with("max", max.to_string())
}

/// `index.output_conflict{path, members}`: `members` are the steps' `relPath`s, one per line (a
/// link target never holds a line break).
///
/// # Examples
///
/// ```
/// let e = mda_ops::index::conflict_error("a.txt", ["a.md", "b.md"]);
/// assert_eq!(e.params["members"], "a.md\nb.md");
/// ```
pub fn conflict_error<'a>(path: &str, members: impl IntoIterator<Item = &'a str>) -> OpError {
    OpError::new(error::INDEX_OUTPUT_CONFLICT)
        .with("path", path)
        .with(
            "members",
            members.into_iter().collect::<Vec<_>>().join("\n"),
        )
}

/// `index.plan`: an index's steps, destination candidates, skips and rejected links.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, index};
/// let req = index::PlanRequest { path: "Templates/i.md".into(), mirror_from: String::new(), values: Default::default() };
/// assert_eq!(Fixture::new(None).with(|cx| index::plan(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn plan(cx: &ExecutionContext<'_>, req: PlanRequest) -> Result<PlanResponse, OpError> {
    IndexDelivery::new(req.path, req.mirror_from, req.values).plan(cx)
}

/// What `index.run` needs beyond the plan (D-144): the workspace root, the steps and the values.
///
/// Pattern: Value Object.
///
/// # Examples
///
/// ```
/// let c = mda_ops::index::RunConfirm { workspace_root: "/w".into(), steps: vec![], values: Default::default() };
/// assert!(c.steps.is_empty());
/// ```
#[derive(Debug)]
pub struct RunConfirm {
    pub workspace_root: String,
    pub steps: Vec<RunStep>,
    pub values: Values,
}

/// `index.run`: write every step's linked artifact into the workspace; never aborts after step 1.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, index};
/// let req: index::RunRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Templates/i.md", "workspaceRoot": "/w", "steps": []})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| index::run(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn run(cx: &ExecutionContext<'_>, req: RunRequest) -> Result<BatchResponse, OpError> {
    let confirm = RunConfirm {
        workspace_root: req.workspace_root,
        steps: req.steps,
        values: req.values,
    };
    IndexDelivery::new(req.path, String::new(), Values::new()).apply(cx, confirm)
}

use crate::command::{ExecutionContext, OpClass, OpMeta, OpRun, respond};

/// Pattern: Command (metadata): `index.plan`.
impl OpMeta for PlanRequest {
    const NAME: &'static str = "index.plan";
    const CLASS: OpClass = OpClass::Read;
}

/// Pattern: Command (execution): `index.plan` runs its handler unchanged.
impl OpRun for PlanRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<Value, crate::OpError> {
        respond(plan(cx, *self))
    }
}

/// Pattern: Command (metadata): `index.run`.
impl OpMeta for RunRequest {
    const NAME: &'static str = "index.run";
    const CLASS: OpClass = OpClass::WorkspaceWrite;
}

/// Pattern: Command (execution): `index.run` runs its handler unchanged.
impl OpRun for RunRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<Value, crate::OpError> {
        respond(run(cx, *self))
    }
}

#[cfg(test)]
mod tests;
