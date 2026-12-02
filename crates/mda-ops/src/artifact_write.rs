//! The write ops: `artifact.create`, `artifact.update`, `artifact.patch`, `artifact.delete`. Every
//! write except create carries the content hash the client last read (`file.conflict` on a
//! mismatch); every write is contained, atomic and re-parsed before it lands (W-8…W-13).

use crate::command::ExecutionContext;
use std::path::Path;

use mda_core::document::{
    CodeTarget, DocumentParser, DocumentWriter, FmField, PatchError, Patcher, SerializeError,
};
use mda_core::error::Refusal;
use mda_core::hash::ContentHash;
use mda_core::model::ArtifactModel;
use mda_core::parse::decode;

use crate::artifact::{
    MAX_ARTIFACT_BYTES, bad_path, check_dirs, locate, locate_generic, mid_dirs, refuse_no_payload,
    segments,
};
use crate::artifact_rewrite::{read_checked_at, rewrite_at};
use crate::write_file::exists_actual;
use crate::{OpError, error};

/// `artifact.create` params: the new file's vault-relative path and its model.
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

/// A successful create/update/patch: the path and the hash of the bytes written.
///
/// # Examples
///
/// ```
/// let r = mda_ops::artifact_write::WriteResponse { path: "Templates/a.md".into(), hash: "h".into() };
/// assert_eq!(serde_json::to_string(&r).unwrap(), r#"{"path":"Templates/a.md","hash":"h"}"#);
/// ```
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct WriteResponse {
    pub path: String,
    pub hash: String,
}

/// A successful delete.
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

/// `file.too_large` when `size` exceeds the read limit: the engine never writes a file its own
/// `read_bounded` would refuse.
pub(crate) fn too_large(path: &str, size: usize) -> Result<(), OpError> {
    if size > max_bytes() {
        return Err(OpError::new(error::FILE_TOO_LARGE)
            .with("path", path)
            .with("size", size.to_string())
            .with("max", MAX_ARTIFACT_BYTES.to_string()));
    }
    Ok(())
}

pub(crate) fn max_bytes() -> usize {
    usize::try_from(MAX_ARTIFACT_BYTES).unwrap_or(usize::MAX)
}

pub(crate) fn map_serialize(e: SerializeError, path: &str) -> OpError {
    match e {
        SerializeError::Vars(v) => OpError {
            code: v.code,
            params: v.params,
        },
        SerializeError::Vks(u) => OpError::new(error::VKS_UNREPRESENTABLE)
            .with("var", u.var)
            .with("reason", u.reason.as_str()),
        SerializeError::Field { field, reason } => OpError::new(error::ARTIFACT_UNREPRESENTABLE)
            .with("field", field)
            .with("reason", reason.as_str()),
        SerializeError::TooLarge { size } => OpError::new(error::FILE_TOO_LARGE)
            .with("path", path)
            .with("size", size.to_string())
            .with("max", MAX_ARTIFACT_BYTES.to_string()),
        SerializeError::Unsupported(t) => {
            OpError::new(error::ARTIFACT_UNSUPPORTED_TYPE).with("type", t.as_str())
        }
    }
}

fn map_patch(e: PatchError) -> OpError {
    match e {
        PatchError::Refused(r) => not_serializable(r),
        PatchError::BlockNotFound(i) => OpError::new(error::ARTIFACT_BLOCK_NOT_FOUND)
            .with("block", i.map_or_else(String::new, |i| i.to_string())),
        PatchError::Unrepresentable(f) => OpError::new(error::ARTIFACT_UNREPRESENTABLE)
            .with("field", f)
            .with("reason", "round_trip"),
        PatchError::Unsupported(t) => {
            OpError::new(error::ARTIFACT_UNSUPPORTED_TYPE).with("type", t.as_str())
        }
    }
}

pub(crate) fn not_serializable(r: Refusal) -> OpError {
    OpError::new(error::ARTIFACT_NOT_SERIALIZABLE).with("reason", r.as_str())
}

pub(crate) fn written(path: String, text: &str) -> WriteResponse {
    WriteResponse {
        hash: ContentHash::of(text.as_bytes()).as_str().to_owned(),
        path,
    }
}

/// `artifact.create`: write a new file from a model; never overwrites (`file.exists`).
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, artifact_write::{create, CreateRequest}};
/// let req: CreateRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Templates/a.md", "model": {"artifactType": "Template"}})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| create(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn create(cx: &ExecutionContext<'_>, req: CreateRequest) -> Result<WriteResponse, OpError> {
    let r = locate_generic(cx, &req.path)?;
    let root = &r.place.root;
    if r.ty != req.model.artifact_type {
        return Err(bad_path(&req.path));
    }
    // D-7/D-8: only the last segment's stem is name-checked, and only on a new name; new
    // directory segments (D-28) are checked first.
    let segs = segments(&req.path).map_err(|()| bad_path(&req.path))?;
    check_dirs(cx, &r.place, mid_dirs(&segs))?;
    let file = req.path.rsplit('/').next().unwrap_or_default();
    mda_core::naming::validate_stem(file.strip_suffix(".md").unwrap_or(file))?;
    let text = DocumentWriter::new()
        .write(&req.model, max_bytes())
        .map_err(|e| map_serialize(e, &req.path))?;
    let rel = Path::new(&r.rel);
    cx.services
        .stores
        .store(root)
        .create_new(rel, text.as_bytes())
        .map_err(|e| exists_actual(cx, root, rel, &req.path, e))?;
    Ok(written(req.path, &text))
}

/// `artifact.update`: rewrite a file from a model, when its hash is `expectedHash`.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, artifact_write::{update, UpdateRequest}};
/// let req: UpdateRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Templates/a.md", "expectedHash": "h", "model": {"artifactType": "Template"}})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| update(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn update(cx: &ExecutionContext<'_>, req: UpdateRequest) -> Result<WriteResponse, OpError> {
    let r = locate_generic(cx, &req.path)?;
    let t = r.ty;
    let UpdateRequest {
        path,
        expected_hash,
        model,
    } = req;
    rewrite_at(cx, &r, &expected_hash, |_| {
        if t == model.artifact_type {
            Ok(model)
        } else {
            Err(bad_path(&path))
        }
    })
}

/// `artifact.patch`: one byte-surgical edit, when the file's hash is `expectedHash`.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, artifact_write::{patch, PatchRequest}};
/// let req: PatchRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Templates/a.md", "expectedHash": "h", "edit": {"field": "title", "value": "T"}})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| patch(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn patch(cx: &ExecutionContext<'_>, req: PatchRequest) -> Result<WriteResponse, OpError> {
    let r = locate_generic(cx, &req.path)?;
    let root = &r.place.root;
    let edit = req.edit;
    let bad = |r: &str| OpError::new(error::OP_BAD_REQUEST).with("reason", r);
    let target = match &edit {
        PatchEdit::Code {
            block: Some(i),
            heading: Some(h),
            ..
        } => Some(CodeTarget::Block {
            index: *i,
            heading: h.clone(),
        }),
        PatchEdit::Code {
            block: Some(_),
            heading: None,
            ..
        } => {
            return Err(bad("heading required with block"));
        }
        PatchEdit::Code {
            block: None,
            heading: Some(_),
            ..
        } => {
            return Err(bad("block required with heading"));
        }
        PatchEdit::Code { .. } => Some(CodeTarget::Single),
        _ => None,
    };
    let bytes = read_checked_at(cx, &r, &req.expected_hash)?;
    // Lossy like `update` and Obsidian's own save: invalid UTF-8 becomes U+FFFD (decision #35).
    let content = decode(&bytes);
    // D-12: a payload-less note is refused by every op that loads it, a surgical patch included.
    refuse_no_payload(
        &DocumentParser::new().parse(&content, &req.path),
        &content,
        &req.path,
    )?;
    let added = match &edit {
        PatchEdit::Title { value } | PatchEdit::Description { value } => value.len(),
        PatchEdit::Code { code, .. } => code.len(),
    };
    // Bounds the work; the post-check below bounds what lands (an inserted key, the code's
    // newline and a restored BOM add bytes this sum cannot see).
    too_large(&req.path, content.len().saturating_add(added))?;
    let patched = match (&edit, target) {
        (PatchEdit::Code { code, .. }, Some(t)) => Patcher.code(&content, &req.path, &t, code),
        (PatchEdit::Title { value }, _) => {
            Patcher.field(&content, &req.path, FmField::Title, value)
        }
        (PatchEdit::Description { value }, _) => {
            Patcher.field(&content, &req.path, FmField::Description, value)
        }
        // Code always yields a target above.
        (PatchEdit::Code { .. }, None) => return Err(bad("code target")),
    }
    .map_err(map_patch)?;
    // Written without a BOM, as `update` and Obsidian write (decision #36).
    let out = patched;
    too_large(&req.path, out.len())?;
    cx.services
        .stores
        .store(root)
        .replace(
            Path::new(&r.rel),
            out.as_bytes(),
            &ContentHash::from_hex(&req.expected_hash),
            MAX_ARTIFACT_BYTES,
        )
        .map_err(|e| cx.services.errors.at_virtual(e, root, &req.path))?;
    Ok(written(req.path, &out))
}

/// `artifact.delete`: remove a file, when its hash is `expectedHash`.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, artifact_write::{delete, DeleteRequest}};
/// let req: DeleteRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Templates/a.md", "expectedHash": "h"})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| delete(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn delete(cx: &ExecutionContext<'_>, req: DeleteRequest) -> Result<DeleteResponse, OpError> {
    let r = locate(cx, &req.path)?;
    let root = &r.place.root;
    cx.services
        .stores
        .store(root)
        .delete(
            Path::new(&r.rel),
            &ContentHash::from_hex(&req.expected_hash),
            MAX_ARTIFACT_BYTES,
        )
        .map_err(|e| cx.services.errors.at_virtual(e, root, &req.path))?;
    Ok(DeleteResponse { path: req.path })
}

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
