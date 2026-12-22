//! The `And` join technique (spec §4.3): ` && `.

use super::{JoinStrategy, JoinTechnique};

/// The `And` technique, separator `` && ``. Pattern: Strategy (concrete) / Flyweight (one static).
///
/// # Examples
///
/// ```
/// let _ = mda_core::render::AndJoin::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct AndJoin;

impl AndJoin {
    /// The (stateless) technique.
    pub const fn new() -> Self {
        Self
    }
}

/// The one shared instance.
pub(super) static AND: AndJoin = AndJoin::new();

impl JoinStrategy for AndJoin {
    fn technique(&self) -> JoinTechnique {
        JoinTechnique::And
    }

    fn separator(&self) -> &'static str {
        " && "
    }
}
