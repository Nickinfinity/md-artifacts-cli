//! The edge rules: spaces and dots at the ends of a name.

use super::NameRule;
use crate::naming::NameError;

/// Refuses an ASCII space at either end (`naming.edge_space`). Pattern: Chain of Responsibility
/// (one link of a [`NameChain`](super::NameChain)).
///
/// # Examples
///
/// ```
/// use mda_core::naming::rules::{EdgeSpaceRule, NameRule};
/// let _r: &dyn NameRule = &EdgeSpaceRule;
/// ```
#[derive(Debug, Clone, Copy)]
pub struct EdgeSpaceRule;

impl NameRule for EdgeSpaceRule {
    fn name(&self) -> &'static str {
        "edge_space"
    }

    fn judge(&self, s: &str) -> Result<(), NameError> {
        if s.starts_with(' ') || s.ends_with(' ') {
            return Err(NameError::EdgeSpace);
        }
        Ok(())
    }
}

/// Refuses a trailing dot, and with `leading` a leading dot too (`naming.edge_dot`). Pattern:
/// Chain of Responsibility (one link of a [`NameChain`](super::NameChain)).
///
/// # Examples
///
/// ```
/// use mda_core::naming::rules::{EdgeDotRule, NameRule};
/// let _r: &dyn NameRule = &EdgeDotRule { leading: true };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct EdgeDotRule {
    /// Also refuse a leading dot (stems; a hidden file).
    pub leading: bool,
}

impl NameRule for EdgeDotRule {
    fn name(&self) -> &'static str {
        "edge_dot"
    }

    fn judge(&self, s: &str) -> Result<(), NameError> {
        if s.ends_with('.') || (self.leading && s.starts_with('.')) {
            return Err(NameError::EdgeDot);
        }
        Ok(())
    }
}
