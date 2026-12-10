//! The `Continuation` join technique (spec §4.3): ` \` + LF.

use super::{JoinStrategy, JoinTechnique};

/// The `Continuation` technique, separator `` \` + LF`. Pattern: Strategy (concrete) / Flyweight (one static).
///
/// # Examples
///
/// ```
/// let _ = mda_core::render::ContinuationJoin::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct ContinuationJoin;

impl ContinuationJoin {
    /// The (stateless) technique.
    pub const fn new() -> Self {
        Self
    }
}

/// The one shared instance.
pub(super) static CONTINUATION: ContinuationJoin = ContinuationJoin::new();

impl JoinStrategy for ContinuationJoin {
    fn technique(&self) -> JoinTechnique {
        JoinTechnique::Continuation
    }

    fn separator(&self) -> &'static str {
        " \\\n"
    }
}
