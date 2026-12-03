//! The edits of the generic artifact ops: whole model, one field, tags.

use super::vars::on_model;
use super::{DocumentEdit, EditContext, EditError, EditMode, Edited};
use crate::document::{CodeTarget, FmField, Patcher};
use crate::model::ArtifactModel;
use crate::registry::type_for_dir;

/// What a [`PatchField`] changes. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// let t = mda_core::edit::PatchTarget::Code(mda_core::document::CodeTarget::Single);
/// assert!(matches!(t, mda_core::edit::PatchTarget::Code(_)));
/// ```
#[derive(Debug, Clone)]
pub enum PatchTarget {
    Field(FmField),
    Code(CodeTarget),
}

/// Replace the whole model (`artifact.update`). Pattern: Command (a [`DocumentEdit`]).
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::edit::UpdateDocument) {}
/// ```
#[derive(Debug, Clone)]
pub struct UpdateDocument {
    /// The new model.
    pub model: ArtifactModel,
}

impl DocumentEdit for UpdateDocument {
    fn mode(&self) -> EditMode {
        EditMode::Model
    }

    fn apply(&self, cx: &EditContext<'_>) -> Result<Edited, EditError> {
        // The path folder's type must be the model's, as `artifact.update` checks today (the shell
        // maps `WrongType` to `bad_path`); a path with no known folder falls back to the note's.
        let t = type_for_dir(cx.path.split('/').next().unwrap_or_default())
            .unwrap_or(cx.parsed.frontmatter.artifact_type);
        if t != self.model.artifact_type {
            return Err(EditError::WrongType(t));
        }
        Ok(Edited::Model(self.model.clone()))
    }
}

/// Patch one field or one code body in place (`artifact.patch`). Pattern: Command (a [`DocumentEdit`]).
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::edit::PatchField) {}
/// ```
#[derive(Debug, Clone)]
pub struct PatchField {
    /// What to patch.
    pub target: PatchTarget,
    /// The new value.
    pub value: String,
}

impl DocumentEdit for PatchField {
    fn mode(&self) -> EditMode {
        EditMode::Bytes
    }

    fn apply(&self, cx: &EditContext<'_>) -> Result<Edited, EditError> {
        // Bounds the work; the post-check bounds what lands (an inserted key, the code's newline
        // and a restored BOM add bytes this sum cannot see).
        let too_large = |size: usize| (size > cx.max).then_some(EditError::TooLarge { size });
        if let Some(e) = too_large(cx.content.len().saturating_add(self.value.len())) {
            return Err(e);
        }
        let out = match &self.target {
            PatchTarget::Field(f) => Patcher.field(cx.content, cx.path, *f, &self.value),
            PatchTarget::Code(t) => Patcher.code(cx.content, cx.path, t, &self.value),
        }
        .map_err(EditError::Patch)?;
        match too_large(out.len()) {
            Some(e) => Err(e),
            None => Ok(Edited::Bytes(out)),
        }
    }
}

/// Set the tags (`vars.meta.tags`). Pattern: Command (a [`DocumentEdit`]).
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::edit::SetTags) {}
/// ```
#[derive(Debug, Clone)]
pub struct SetTags {
    /// The new tags.
    pub tags: Vec<String>,
}

impl DocumentEdit for SetTags {
    fn mode(&self) -> EditMode {
        EditMode::Model
    }

    fn apply(&self, cx: &EditContext<'_>) -> Result<Edited, EditError> {
        on_model(cx, |m| {
            m.tags.clone_from(&self.tags);
            Ok(())
        })
    }
}
