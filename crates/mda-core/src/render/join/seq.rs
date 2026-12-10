//! The `Seq` join technique (spec §4.3): ` ; `.

use super::{JoinStrategy, JoinTechnique};

/// The `Seq` technique, separator `` ; ``. Pattern: Strategy (concrete) / Flyweight (one static).
///
/// # Examples
///
/// ```
/// let _ = mda_core::render::SeqJoin::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct SeqJoin;

impl SeqJoin {
    /// The (stateless) technique.
    pub const fn new() -> Self {
        Self
    }
}

/// The one shared instance.
pub(super) static SEQ: SeqJoin = SeqJoin::new();

impl JoinStrategy for SeqJoin {
    fn technique(&self) -> JoinTechnique {
        JoinTechnique::Seq
    }

    fn separator(&self) -> &'static str {
        " ; "
    }
}
