//! The control-character rule (`naming.control_char`).

use super::NameRule;
use crate::naming::{NameError, is_format_char};

/// Refuses control characters, and with `format` the invisible format characters (`naming.control_char`). Pattern: Chain of Responsibility (one link of a [`NameChain`](super::NameChain)).
///
/// # Examples
///
/// ```
/// use mda_core::naming::rules::{ControlRule, NameRule};
/// let _r: &dyn NameRule = &ControlRule { format: true };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct ControlRule {
    /// Also refuse the invisible format characters (vault names).
    pub format: bool,
}

impl NameRule for ControlRule {
    fn name(&self) -> &'static str {
        "control_char"
    }

    fn judge(&self, s: &str) -> Result<(), NameError> {
        let vault = self.format;
        if s.chars()
            .any(|c| c.is_control() || (vault && is_format_char(c)))
        {
            return Err(NameError::ControlChar);
        }
        Ok(())
    }
}
