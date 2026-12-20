//! The document edits (W8): every change to a note is one [`DocumentEdit`] the rewriter applies
//! (D-97). Core is pure: an edit sees the parsed note and its bytes and returns a model or new bytes.

mod artifact;
mod blocks;
mod heal;
mod leetcode;
#[cfg(test)]
mod tests;
mod title;
mod vars;

pub use artifact::{PatchField, PatchTarget, SetTags, UpdateDocument};
pub use blocks::{AddBlock, DeleteBlock, holds_blocks};
pub use heal::HealLinks;
pub use leetcode::{RecordOutcome, ReplaceExercise};
pub use title::RepairTitle;
pub use vars::{
    AddSubset, AddVar, DeleteSubset, DeleteVar, DescribeSubset, RenameSubset, RenameVar, SetVar,
};

use crate::document::PatchError;
use crate::model::{ArtifactModel, ParsedArtifact};
use crate::registry::ArtifactType;

/// Why an edit was refused. Codes live in `mda-ops` (`From<EditError> for OpError`; the rewriter
/// maps `Patch`, `WrongType` and `TooLarge` with the path, D-112). Pattern: Value Object.
///
/// # Examples
///
/// ```
/// use mda_core::edit::EditError;
/// assert_ne!(EditError::BlockNotFound(None), EditError::BlockNotFound(Some(0)));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditError {
    /// Not a token-referenceable name (`VK-` + identifier, no dots).
    BadName(String),
    /// The name already exists in that sub-set.
    VarExists(String),
    /// No var of that exact name in that sub-set.
    VarNotFound(String),
    /// Another block already has that (trimmed) heading.
    SubsetExists(String),
    /// The heading is empty after trimming.
    EmptyHeading,
    /// A description on the untitled block.
    UntitledDescription,
    /// The sub-set reference matches no block (`None` = no sub-set given where one is needed).
    BlockNotFound(Option<usize>),
    /// A top untitled fence plus `##` sections: an edit would drop the top vars (RISK 3).
    Mixed,
    /// The surgical patcher refused.
    Patch(PatchError),
    /// The edit does not apply to a note of this type.
    WrongType(ArtifactType),
    /// A block edit on a kind that holds one block (or on a Variables file).
    NotMultiBlock(ArtifactType),
    /// A block edit that makes no sense (`reason`: `block_index`, `last_block`).
    BadBlock(&'static str),
    /// The note outgrew the byte bound (`size`) while editing.
    TooLarge { size: usize },
    /// A LeetCode write the engine cannot serialize faithfully (W11).
    LeetCode(crate::error::Refused),
}

/// What an edit yields: a model to serialize (guarded) or the new bytes themselves. Pattern:
/// Value Object.
///
/// # Examples
///
/// ```
/// let e = mda_core::edit::Edited::Bytes(String::new());
/// assert!(matches!(e, mda_core::edit::Edited::Bytes(_)));
/// ```
#[derive(Debug, Clone, PartialEq)]
// The paragraph fixes `Model(ArtifactModel)`; one value per edit, so the size is not hot.
#[allow(clippy::large_enum_variant)]
pub enum Edited {
    Model(ArtifactModel),
    Bytes(String),
    /// The edit changes nothing: the rewriter writes nothing (W11).
    Unchanged,
}

/// Which result an edit produces (D-108): the rewriter runs the model pre-refusals for `Model`
/// edits only. Pattern: Value Object (wire-free enum).
///
/// # Examples
///
/// ```
/// assert_ne!(mda_core::edit::EditMode::Model, mda_core::edit::EditMode::Bytes);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditMode {
    Model,
    Bytes,
}

/// What an edit may look at. Pattern: Value Object (read-only context, DTO).
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::edit::EditContext<'_>) {}
/// ```
#[derive(Debug, Clone, Copy)]
pub struct EditContext<'a> {
    /// The note, parsed.
    pub parsed: &'a ParsedArtifact,
    /// The note's decoded bytes.
    pub content: &'a str,
    /// The note's virtual path.
    pub path: &'a str,
    /// The byte bound a result must stay under (D-109).
    pub max: usize,
}

/// One change to a note. Pattern: Command (the edit; the rewriter is the invoker).
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_core::edit::DocumentEdit) {}
/// ```
pub trait DocumentEdit {
    /// Whether `apply` yields a model or bytes (D-108).
    fn mode(&self) -> EditMode;

    /// Apply the edit to the note in `cx`.
    fn apply(&self, cx: &EditContext<'_>) -> Result<Edited, EditError>;
}
