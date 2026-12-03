//! The title edit (format commit, F8.4).

use super::{DocumentEdit, EditContext, EditError, EditMode, Edited};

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

    fn apply(&self, _cx: &EditContext<'_>) -> Result<Edited, EditError> {
        todo!("W8")
    }
}
