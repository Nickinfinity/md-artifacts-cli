//! `artifact.update` and `artifact.patch`.

use mda_core::document::{CodeTarget, FmField};
use mda_core::edit::{PatchField, PatchTarget, RepairTitle, UpdateDocument};
use mda_core::naming::{rules::STEM_RULES, stem::StemTitle};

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
        PatchEdit::Title { value } => {
            return patch_title(cx, &r.virt, &req.expected_hash, &value);
        }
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

/// `artifact.patch{field: title}`: the typed title becomes a stem; the same stem is a plain edit of
/// the H1, another one renames the note with the H1 rewritten in the same publish (spec §1.5, §14.2).
/// Index links are warned, not updated, as in a plain rename.
fn patch_title(
    cx: &ExecutionContext<'_>,
    virt: &str,
    expected: &str,
    typed: &str,
) -> Result<WriteResponse, OpError> {
    let stem = StemTitle::from_typed(typed);
    STEM_RULES.judge(stem.as_str())?;
    let edit = RepairTitle {
        stem: stem.as_str().to_owned(),
    };
    let svc = &cx.services.artifacts;
    if StemTitle::parse(virt) == stem {
        let r = locate_generic(cx, virt)?;
        return svc.rewriter().rewrite(cx, &r, expected, &edit);
    }
    let dir = virt.rsplit_once('/').map_or("", |(d, _)| d);
    let new = format!("{dir}/{}.md", stem.as_str());
    let out = svc
        .renamer()
        .rename_with(cx, virt, &new, expected, false, Some(&edit))?;
    Ok(WriteResponse {
        path: out.path,
        hash: out.hash,
        warnings: out.warnings,
    })
}
