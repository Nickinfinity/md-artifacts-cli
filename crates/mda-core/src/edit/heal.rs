//! The link-healing edit (F10.6).

use super::{DocumentEdit, EditContext, EditError, EditMode, Edited};

/// Rewrite or drop an index's broken member links. Pattern: Command (a [`DocumentEdit`]; declared
/// at the seam, built in F10.6).
///
/// # Examples
///
/// ```
/// let h = mda_core::edit::HealLinks { relocations: vec![], remove_missing: false };
/// assert!(!h.remove_missing);
/// ```
#[derive(Debug, Clone)]
pub struct HealLinks {
    /// `(old target, new target)` pairs.
    pub relocations: Vec<(String, String)>,
    /// Drop the members that resolve nowhere.
    pub remove_missing: bool,
}

impl DocumentEdit for HealLinks {
    fn mode(&self) -> EditMode {
        EditMode::Bytes
    }

    fn apply(&self, cx: &EditContext<'_>) -> Result<Edited, EditError> {
        let _ = cx;
        todo!("F10.6")
    }
}
