//! `artifact.rename` (ER-6): move an artifact file to a new name in its type directory — bytes
//! verbatim, or rewritten from a model in the same op — never overwriting, and report the template
//! indexes that link the old path (spec §14.2, §14.3).

use mda_core::model::ArtifactModel;

use crate::OpError;
use crate::command::ExecutionContext;

/// `artifact.rename` params: the file at `path` (hash `expectedHash`) moves to `newPath` in the same
/// type directory; with `model`, the moved file's content is that model, serialized as `artifact.update`
/// would.
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::artifact_rename::RenameRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Snippets/a.md", "expectedHash": "h", "newPath": "Snippets/b.md"})).unwrap();
/// assert!(r.model.is_none());
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RenameRequest {
    pub path: String,
    pub expected_hash: String,
    pub new_path: String,
    #[serde(default)]
    pub model: Option<ArtifactModel>,
    #[serde(default)]
    pub update_links: bool,
}

impl crate::command::OpMeta for RenameRequest {
    const NAME: &'static str = "artifact.rename";
    const CLASS: crate::command::OpClass = crate::command::OpClass::VaultWrite;
}

impl crate::command::OpRun for RenameRequest {
    fn execute(
        self: Box<Self>,
        cx: &crate::command::ExecutionContext<'_>,
    ) -> Result<serde_json::Value, crate::OpError> {
        crate::command::respond(rename(cx, *self))
    }
}

/// One index rewritten by `updateLinks`: its vault path and the hash of its new bytes.
///
/// Pattern: DTO (response row).
///
/// # Examples
///
/// ```
/// let r = mda_ops::artifact_rename::UpdatedIndex { path: "Templates/i.md".into(), hash: "h".into() };
/// assert_eq!(serde_json::to_string(&r).unwrap(), r#"{"path":"Templates/i.md","hash":"h"}"#);
/// ```
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatedIndex {
    pub path: String,
    pub hash: String,
}

/// `artifact.rename` response: the new path, the hash of its bytes, the `rename.*` warnings, and with
/// `updateLinks` the indexes rewritten.
///
/// Pattern: DTO (response).
///
/// # Examples
///
/// ```
/// let r = mda_ops::artifact_rename::RenameResponse {
///     path: "Snippets/b.md".into(), hash: "h".into(), warnings: vec![], updated_indexes: None };
/// assert_eq!(serde_json::to_string(&r).unwrap(), r#"{"path":"Snippets/b.md","hash":"h","warnings":[]}"#);
/// ```
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameResponse {
    pub path: String,
    pub hash: String,
    pub warnings: Vec<OpError>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_indexes: Option<Vec<UpdatedIndex>>,
}

/// `artifact.rename`: refuse before any write, then move without clobbering.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, artifact_rename::{rename, RenameRequest}};
/// let req: RenameRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Snippets/a.md", "expectedHash": "h", "newPath": "Snippets/b.md"})).unwrap();
/// assert!(Fixture::new(None).with(|cx| rename(cx, req)).is_err());
/// ```
pub fn rename(cx: &ExecutionContext<'_>, req: RenameRequest) -> Result<RenameResponse, OpError> {
    cx.services.artifacts.renamer().rename(cx, req)
}
