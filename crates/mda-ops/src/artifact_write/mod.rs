//! The write ops: `artifact.create`, `artifact.update`, `artifact.patch`, `artifact.delete`. Every
//! write except create carries the content hash the client last read (`file.conflict` on a
//! mismatch); every write is contained, atomic and re-parsed before it lands (W-8…W-13).

use mda_core::model::ArtifactModel;

/// `artifact.create` params: the new file's vault-relative path and its model.
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::artifact_write::CreateRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Templates/a.md", "model": {"artifactType": "Template"}})).unwrap();
/// assert_eq!(r.path, "Templates/a.md");
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateRequest {
    pub path: String,
    pub model: ArtifactModel,
}

impl crate::command::OpMeta for CreateRequest {
    const NAME: &'static str = "artifact.create";
    const CLASS: crate::command::OpClass = crate::command::OpClass::VaultWrite;
}

impl crate::command::OpRun for CreateRequest {
    fn execute(
        self: Box<Self>,
        cx: &crate::command::ExecutionContext<'_>,
    ) -> Result<serde_json::Value, crate::OpError> {
        crate::command::respond(create(cx, *self))
    }
}

/// `artifact.update` params: rewrite the file at `path` from `model`.
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::artifact_write::UpdateRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Templates/a.md", "expectedHash": "h", "model": {"artifactType": "Template"}})).unwrap();
/// assert_eq!(r.expected_hash, "h");
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateRequest {
    pub path: String,
    pub expected_hash: String,
    pub model: ArtifactModel,
}

impl crate::command::OpMeta for UpdateRequest {
    const NAME: &'static str = "artifact.update";
    const CLASS: crate::command::OpClass = crate::command::OpClass::VaultWrite;
}

impl crate::command::OpRun for UpdateRequest {
    fn execute(
        self: Box<Self>,
        cx: &crate::command::ExecutionContext<'_>,
    ) -> Result<serde_json::Value, crate::OpError> {
        crate::command::respond(update(cx, *self))
    }
}

/// `artifact.patch` params: one in-place edit of the file at `path`.
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::artifact_write::PatchRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Templates/a.md", "expectedHash": "h", "edit": {"field": "title", "value": "T"}})).unwrap();
/// assert!(matches!(r.edit, mda_ops::artifact_write::PatchEdit::Title { .. }));
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PatchRequest {
    pub path: String,
    pub expected_hash: String,
    pub edit: PatchEdit,
}

impl crate::command::OpMeta for PatchRequest {
    const NAME: &'static str = "artifact.patch";
    const CLASS: crate::command::OpClass = crate::command::OpClass::VaultWrite;
}

impl crate::command::OpRun for PatchRequest {
    fn execute(
        self: Box<Self>,
        cx: &crate::command::ExecutionContext<'_>,
    ) -> Result<serde_json::Value, crate::OpError> {
        crate::command::respond(patch(cx, *self))
    }
}

/// The edit a patch makes, tagged by `field`. `code` with no `block` targets the single body;
/// with `block`, `heading` must name that block (W-5).
///
/// # Examples
///
/// ```
/// use mda_ops::artifact_write::PatchEdit;
/// let e: PatchEdit = serde_json::from_value(serde_json::json!(
///     {"field": "code", "block": 1, "heading": "Two", "code": "x"})).unwrap();
/// assert!(matches!(e, PatchEdit::Code { block: Some(1), .. }));
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(tag = "field", rename_all = "camelCase", deny_unknown_fields)]
pub enum PatchEdit {
    Title {
        value: String,
    },
    Description {
        value: String,
    },
    Code {
        #[serde(default)]
        block: Option<usize>,
        #[serde(default)]
        heading: Option<String>,
        code: String,
    },
}

/// `artifact.delete` params.
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::artifact_write::DeleteRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Templates/a.md", "expectedHash": "h"})).unwrap();
/// assert_eq!(r.path, "Templates/a.md");
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeleteRequest {
    pub path: String,
    pub expected_hash: String,
}

impl crate::command::OpMeta for DeleteRequest {
    const NAME: &'static str = "artifact.delete";
    const CLASS: crate::command::OpClass = crate::command::OpClass::VaultWrite;
}

impl crate::command::OpRun for DeleteRequest {
    fn execute(
        self: Box<Self>,
        cx: &crate::command::ExecutionContext<'_>,
    ) -> Result<serde_json::Value, crate::OpError> {
        crate::command::respond(delete(cx, *self))
    }
}

/// A successful create/update/patch: the path (the new one after a title patch renamed the note)
/// and the hash of the bytes written, plus the warnings of a rename (omitted when empty).
///
/// Pattern: DTO (response).
///
/// # Examples
///
/// ```
/// let r = mda_ops::artifact_write::WriteResponse { path: "Templates/a.md".into(), hash: "h".into(), warnings: vec![] };
/// assert_eq!(serde_json::to_string(&r).unwrap(), r#"{"path":"Templates/a.md","hash":"h"}"#);
/// ```
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct WriteResponse {
    pub path: String,
    pub hash: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<crate::OpError>,
}

/// A successful delete.
///
/// Pattern: DTO (response).
///
/// # Examples
///
/// ```
/// let r = mda_ops::artifact_write::DeleteResponse { path: "Templates/a.md".into() };
/// assert_eq!(serde_json::to_string(&r).unwrap(), r#"{"path":"Templates/a.md"}"#);
/// ```
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct DeleteResponse {
    pub path: String,
}

mod block;
mod create;
mod delete;
mod map;
mod repair;
mod update;

pub use block::{BlockAddRequest, BlockDeleteRequest, block_add, block_delete};
pub use create::create;
pub use delete::delete;
pub(crate) use map::{map_patch, map_serialize, max_bytes, not_serializable, too_large, written};
pub use repair::{RepairTitleRequest, repair_title};
pub use update::{patch, update};

#[cfg(test)]
mod tests {
    use super::*;

    // Pins deny_unknown_fields under the internal `field` tag (B-RISK 15).
    #[test]
    fn patch_edit_rejects_unknown_field() {
        let r = serde_json::from_value::<PatchEdit>(
            serde_json::json!({"field": "title", "value": "x", "x": 1}),
        );
        assert!(r.is_err());
    }
}
