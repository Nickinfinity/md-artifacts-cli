//! `naming.check` (ER-4): the vault file-name rule as a pure query, so a client form can show the
//! default name and the refusal a write would return before anything is written (spec §14.1).
//! `naming.output` (ER-5): the output file name `artifact.write_file` would use (spec §5.1, §5.2).

use crate::command::ExecutionContext;
use mda_core::registry::ArtifactType;

use mda_core::naming::policy::output_name;

use crate::OpError;
use crate::artifact::{load_at, locate_generic};
use crate::index::path_error;
use crate::services::delivery::{delivery_error, dest_error};
use mda_core::delivery::{DestinationResolver, WHOLE_FILE_DELIVERY, WorkspaceAnchor};
use mda_core::render::{Values, check_values};

/// `naming.check` params: `fileName` (a stem, without `.md`) is checked as given; absent, the default
/// stem is derived from `title`. `type` is validated and does not change the rule today.
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::naming::CheckRequest = serde_json::from_value(serde_json::json!(
///     {"type": "Snippet", "title": "Button Group"})).unwrap();
/// assert_eq!(r.title.as_deref(), Some("Button Group"));
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CheckRequest {
    #[serde(rename = "type")]
    pub artifact_type: ArtifactType,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub file_name: Option<String>,
}

impl crate::command::OpMeta for CheckRequest {
    const NAME: &'static str = "naming.check";
    const CLASS: crate::command::OpClass = crate::command::OpClass::Read;
}

impl crate::command::OpRun for CheckRequest {
    fn execute(
        self: Box<Self>,
        cx: &crate::command::ExecutionContext<'_>,
    ) -> Result<serde_json::Value, crate::OpError> {
        crate::command::respond(check(cx, *self))
    }
}

/// `naming.check` response: the stem checked, whether a write would accept it, and if not the
/// `{code, params}` it would return.
///
/// Pattern: DTO (response).
///
/// # Examples
///
/// ```
/// let r = mda_ops::naming::CheckResponse { file_name: "a".into(), ok: true, error: None };
/// assert_eq!(serde_json::to_string(&r).unwrap(), r#"{"fileName":"a","ok":true}"#);
/// ```
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckResponse {
    pub file_name: String,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<OpError>,
}

/// `naming.check`: no vault needed, nothing read or written.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, naming::{check, CheckRequest}};
/// let req: CheckRequest = serde_json::from_value(serde_json::json!({"type": "Snippet"})).unwrap();
/// let _ = Fixture::new(None).with(|cx| check(cx, req));
/// ```
pub fn check(_cx: &ExecutionContext<'_>, req: CheckRequest) -> Result<CheckResponse, OpError> {
    let file_name = match req.file_name {
        Some(f) => f,
        None => mda_core::naming::stem::StemTitle::from_typed(req.title.as_deref().unwrap_or(""))
            .as_str()
            .to_owned(),
    };
    let error = mda_core::naming::rules::STEM_RULES
        .judge(&file_name)
        .err()
        .map(OpError::from);
    Ok(CheckResponse {
        ok: error.is_none(),
        file_name,
        error,
    })
}

/// `naming.output` params: a whole-file artifact and the name the user typed, if any.
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::naming::OutputRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Templates/component.md"})).unwrap();
/// assert!(r.file_name.is_none());
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OutputRequest {
    pub path: String,
    #[serde(default)]
    pub file_name: Option<String>,
    /// Values for the tokens in the note's `MDArtifact_SugDir` entries (D-135).
    #[serde(default)]
    pub values: Values,
}

impl crate::command::OpMeta for OutputRequest {
    const NAME: &'static str = "naming.output";
    const CLASS: crate::command::OpClass = crate::command::OpClass::Read;
}

impl crate::command::OpRun for OutputRequest {
    fn execute(
        self: Box<Self>,
        cx: &crate::command::ExecutionContext<'_>,
    ) -> Result<serde_json::Value, crate::OpError> {
        crate::command::respond(output(cx, *self))
    }
}

/// `naming.output` response: the output file name and the destination candidates (the note's
/// SugDir entries, then the anchor `""`; workspace-relative).
///
/// Pattern: DTO (response).
///
/// # Examples
///
/// ```
/// let r = mda_ops::naming::OutputResponse { file_name: "Button.tsx".into(), candidates: vec![String::new()] };
/// assert_eq!(serde_json::to_string(&r).unwrap(), r#"{"fileName":"Button.tsx","candidates":[""]}"#);
/// ```
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputResponse {
    pub file_name: String,
    pub candidates: Vec<String>,
}

/// `naming.output`: read the artifact, nothing written; refuses exactly what `artifact.write_file` refuses
/// for the same name.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, naming::{output, OutputRequest}};
/// let req: OutputRequest = serde_json::from_value(serde_json::json!({"path": "Templates/a.md"})).unwrap();
/// assert!(Fixture::new(None).with(|cx| output(cx, req)).is_err());
/// ```
pub fn output(cx: &ExecutionContext<'_>, req: OutputRequest) -> Result<OutputResponse, OpError> {
    let p = load_at(cx, &locate_generic(cx, &req.path)?)?.artifact;
    WHOLE_FILE_DELIVERY.check(&p).map_err(delivery_error)?;
    let file_name = output_name(&p, req.file_name.as_deref())?;
    check_values(&req.values)?;
    let anchor = WorkspaceAnchor::new("", "").map_err(|e| path_error(e, ""))?;
    let candidates = DestinationResolver::new()
        .candidates(&anchor, "", &p, &req.values)
        .map_err(dest_error)?;
    Ok(OutputResponse {
        file_name,
        candidates,
    })
}
