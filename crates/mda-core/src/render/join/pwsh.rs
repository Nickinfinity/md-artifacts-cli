//! The `Pwsh` join technique (spec §4.3): ` ; `.

use super::{JoinStrategy, JoinTechnique};

/// The `Pwsh` technique, separator `` ; ``. Pattern: Strategy (concrete) / Flyweight (one static).
///
/// # Examples
///
/// ```
/// let _ = mda_core::render::PwshJoin::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct PwshJoin;

impl PwshJoin {
    /// The (stateless) technique.
    pub const fn new() -> Self {
        Self
    }
}

/// The one shared instance.
pub(super) static PWSH: PwshJoin = PwshJoin::new();

impl JoinStrategy for PwshJoin {
    fn technique(&self) -> JoinTechnique {
        JoinTechnique::Pwsh
    }

    fn separator(&self) -> &'static str {
        " ; "
    }
}
