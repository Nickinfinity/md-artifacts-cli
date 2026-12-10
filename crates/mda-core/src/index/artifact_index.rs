//! The index as a composite.

use super::WholeFileArtifact;

/// An index note: its members, each a whole-file deliverable. Pattern: Composite.
///
/// # Examples
///
/// ```
/// let i = mda_core::index::ArtifactIndex { members: vec![] };
/// assert!(i.members.is_empty());
/// ```
#[derive(Clone)]
pub struct ArtifactIndex<'a> {
    pub members: Vec<WholeFileArtifact<'a>>,
}
