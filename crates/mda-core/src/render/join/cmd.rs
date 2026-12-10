//! The `Cmd` join technique (spec §4.3): ` & `.

use super::{JoinStrategy, JoinTechnique};

/// The `Cmd` technique, separator `` & ``. Pattern: Strategy (concrete) / Flyweight (one static).
///
/// # Examples
///
/// ```
/// let _ = mda_core::render::CmdJoin::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct CmdJoin;

impl CmdJoin {
    /// The (stateless) technique.
    pub const fn new() -> Self {
        Self
    }
}

/// The one shared instance.
pub(super) static CMD: CmdJoin = CmdJoin::new();

impl JoinStrategy for CmdJoin {
    fn technique(&self) -> JoinTechnique {
        JoinTechnique::Cmd
    }

    fn separator(&self) -> &'static str {
        " & "
    }
}
