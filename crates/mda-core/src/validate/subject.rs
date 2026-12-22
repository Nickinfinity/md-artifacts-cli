//! The file a rule checks.

use crate::model::ParsedArtifact;

/// One file under validation: its virtual path, its decoded text and, unless it is a LeetCode
/// exercise, its parse.
///
/// Pattern: Value Object.
///
/// # Examples
///
/// ```
/// use mda_core::validate::Subject;
/// let s = Subject { path: "Snippets/a.md", content: "", parsed: None };
/// assert_eq!(s.path, "Snippets/a.md");
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Subject<'a> {
    /// The virtual path (`<TypeDir>/<rel>`).
    pub path: &'a str,
    /// The decoded file text.
    pub content: &'a str,
    /// The parse (`None` for a LeetCode exercise: the shell does not parse those).
    pub parsed: Option<&'a ParsedArtifact>,
}
