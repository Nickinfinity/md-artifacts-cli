//! The H1-equals-stem rule (D-90, D-91): detection lives here, never in the parser.

use mda_core::naming::stem::StemTitle;

use crate::{OpError, error};

/// Compares a note's H1 with the stem of its path. Pattern: Specification (one owner of
/// `artifact.title_mismatch`: the reader warns, every writer refuses).
///
/// # Examples
///
/// ```
/// use mda_ops::services::artifact::TitleCheck;
/// assert!(TitleCheck::refuse("Snippets/a.md", Some("a")).is_ok());
/// let e = TitleCheck::refuse("Snippets/a.md", Some("b")).unwrap_err();
/// assert_eq!(e.code, "artifact.title_mismatch");
/// assert_eq!(TitleCheck::warning("Snippets/a.md", None).unwrap().params["h1"], "");
/// ```
#[derive(Debug, Clone, Copy)]
pub struct TitleCheck;

impl TitleCheck {
    /// The mismatch as an error, `None` when the H1 is the stem of `virt` (`h1` `None`: absent).
    pub fn warning(virt: &str, h1: Option<&str>) -> Option<OpError> {
        let stem = StemTitle::parse(virt);
        (!stem.matches(h1)).then(|| {
            OpError::new(error::ARTIFACT_TITLE_MISMATCH)
                .with("h1", h1.unwrap_or_default())
                .with("stem", stem.as_str())
        })
    }

    /// Refuse an outgoing H1 that is not the stem of its target path.
    pub fn refuse(virt: &str, h1: Option<&str>) -> Result<(), OpError> {
        Self::warning(virt, h1).map_or(Ok(()), Err)
    }
}
