//! The block edits (format commit, F8.7).

use super::{DocumentEdit, EditContext, EditError, EditMode, Edited};

/// Add a block to a multi-block note (`artifact.block.add`). Pattern: Command (a [`DocumentEdit`]).
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::edit::AddBlock) {}
/// ```
#[derive(Debug, Clone)]
pub struct AddBlock {
    /// The block heading.
    pub heading: String,
    /// The block code.
    pub code: String,
}

impl DocumentEdit for AddBlock {
    fn mode(&self) -> EditMode {
        EditMode::Model
    }

    fn apply(&self, _cx: &EditContext<'_>) -> Result<Edited, EditError> {
        todo!("W8")
    }
}

/// Delete a block (`artifact.block.delete`). Pattern: Command (a [`DocumentEdit`]).
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::edit::DeleteBlock) {}
/// ```
#[derive(Debug, Clone)]
pub struct DeleteBlock {
    /// The block index.
    pub index: usize,
}

impl DocumentEdit for DeleteBlock {
    fn mode(&self) -> EditMode {
        EditMode::Model
    }

    fn apply(&self, _cx: &EditContext<'_>) -> Result<Edited, EditError> {
        todo!("W8")
    }
}
