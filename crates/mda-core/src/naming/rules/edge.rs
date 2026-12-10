//! The edge rules: spaces and dots at the ends of a name.

use super::NameRule;
use crate::naming::NameError;

/// Refuses white space at either end (`naming.edge_space`): an ASCII space, or with `unicode` any
/// Unicode White_Space (TAB included; vault chains). Pattern: Chain of Responsibility (one link of
/// a [`NameChain`](super::NameChain)).
///
/// # Examples
///
/// ```
/// use mda_core::naming::rules::{EdgeSpaceRule, NameRule};
/// let _r: &dyn NameRule = &EdgeSpaceRule { unicode: true };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct EdgeSpaceRule {
    /// Widen from ASCII space to Unicode White_Space.
    pub unicode: bool,
}

impl NameRule for EdgeSpaceRule {
    fn name(&self) -> &'static str {
        "edge_space"
    }

    fn judge(&self, s: &str) -> Result<(), NameError> {
        let edge = |c: char| {
            if self.unicode {
                c.is_whitespace()
            } else {
                c == ' '
            }
        };
        if s.starts_with(edge) || s.ends_with(edge) {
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

/// Refuses a leading or trailing `_` (`naming.edge_underscore`): `_` is the typed-title space, so an
/// edge one could only come from an edge space. Vault chains only. Pattern: Chain of
/// Responsibility (one link of a [`NameChain`](super::NameChain)).
///
/// # Examples
///
/// ```
/// use mda_core::naming::{NameError, rules::{EdgeUnderscoreRule, NameRule}};
/// assert_eq!(EdgeUnderscoreRule.judge("_x"), Err(NameError::EdgeUnderscore));
/// assert_eq!(EdgeUnderscoreRule.judge("a_b"), Ok(()));
/// ```
#[derive(Debug, Clone, Copy)]
pub struct EdgeUnderscoreRule;

impl NameRule for EdgeUnderscoreRule {
    fn name(&self) -> &'static str {
        "edge_underscore"
    }

    fn judge(&self, s: &str) -> Result<(), NameError> {
        if s.starts_with('_') || s.ends_with('_') {
            return Err(NameError::EdgeUnderscore);
        }
        Ok(())
    }
}
