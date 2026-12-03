//! `artifact.update` and `artifact.patch`.

use mda_core::document::{CodeTarget, FmField};
use mda_core::edit::{PatchField, PatchTarget, UpdateDocument};

use super::{PatchEdit, PatchRequest, UpdateRequest, WriteResponse};
use crate::artifact::locate_generic;
use crate::command::ExecutionContext;
use crate::{OpError, error};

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
    let edit = UpdateDocument { model: req.model };
    cx.services
        .artifacts
        .rewriter()
        .rewrite(cx, &r, &req.expected_hash, &edit)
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
    let bad = |r: &str| OpError::new(error::OP_BAD_REQUEST).with("reason", r);
    // The target checks run before the hash read, as before.
    let (target, value) = match req.edit {
        PatchEdit::Title { value } => (PatchTarget::Field(FmField::Title), value),
        PatchEdit::Description { value } => (PatchTarget::Field(FmField::Description), value),
        PatchEdit::Code {
            code,
            block,
            heading,
        } => {
            let t = match (block, heading) {
                (Some(index), Some(heading)) => CodeTarget::Block { index, heading },
                (Some(_), None) => return Err(bad("heading required with block")),
                (None, Some(_)) => return Err(bad("block required with heading")),
                (None, None) => CodeTarget::Single,
            };
            (PatchTarget::Code(t), code)
        }
    };
    let edit = PatchField { target, value };
    cx.services
        .artifacts
        .rewriter()
        .rewrite(cx, &r, &req.expected_hash, &edit)
}
