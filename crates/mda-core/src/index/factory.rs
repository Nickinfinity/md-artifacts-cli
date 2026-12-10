//! Builds the deliverable for a note.

use super::{Deliverable, WholeFileArtifact};
use crate::delivery::DeliveryRequest;
use crate::kinds::{ArtifactKind, KindRegistry};
use crate::model::{Frontmatter, ParsedArtifact};

/// Picks the leaf or the composite for a note. Pattern: Factory (kind + document →
/// `Box<dyn Deliverable>`).
///
/// # Examples
///
/// ```
/// let _ = mda_core::index::DeliverableFactory::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct DeliverableFactory;

impl DeliverableFactory {
    /// A factory (stateless).
    pub const fn new() -> Self {
        Self
    }

    /// The deliverable for `p` (adapted: carries the request the members plan with).
    pub fn create<'a>(
        &self,
        kind: &dyn ArtifactKind,
        p: &'a ParsedArtifact,
        req: DeliveryRequest<'a>,
    ) -> Box<dyn Deliverable + 'a> {
        Box::new(WholeFileArtifact {
            p,
            delivery: kind.delivery(),
            req,
        })
    }

    /// Whether the note is an index.
    pub fn is_index(&self, fm: &Frontmatter) -> bool {
        fm.index == Some(true) && KindRegistry::of(fm.artifact_type).writes_file()
    }
}
