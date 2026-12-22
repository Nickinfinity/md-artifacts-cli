//! The title edit (F8.4).

use super::{DocumentEdit, EditContext, EditError, EditMode, Edited};
use crate::document::{FmField, Patcher};

/// Make the H1 the stem, surgically (`artifact.repair_title`). Pattern: Command (a [`DocumentEdit`]).
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::edit::RepairTitle) {}
/// ```
#[derive(Debug, Clone)]
pub struct RepairTitle {
    /// The stem to write as the H1.
    pub stem: String,
}

impl DocumentEdit for RepairTitle {
    fn mode(&self) -> EditMode {
        EditMode::Bytes
    }

    fn apply(&self, cx: &EditContext<'_>) -> Result<Edited, EditError> {
        // The patcher replaces the H1 line or inserts one after the frontmatter; the description
        // is untouched, and it refuses a stem the head cannot carry.
        Patcher
            .field(cx.content, cx.path, FmField::Title, &self.stem)
            .map(Edited::Bytes)
            .map_err(EditError::Patch)
    }
}
