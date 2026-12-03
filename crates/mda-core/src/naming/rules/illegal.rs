//! The illegal-character rule (`naming.illegal_char`).

use super::NameRule;
use crate::naming::NameError;

/// Refuses `\ / : * ? " < > |` (`naming.illegal_char`). Pattern: Chain of Responsibility (one link of a [`NameChain`](super::NameChain)).
///
/// # Examples
///
/// ```
/// use mda_core::naming::rules::{IllegalCharRule, NameRule};
/// let _r: &dyn NameRule = &IllegalCharRule;
/// ```
#[derive(Debug, Clone, Copy)]
pub struct IllegalCharRule;

impl NameRule for IllegalCharRule {
    fn name(&self) -> &'static str {
        "illegal_char"
    }

    fn judge(&self, s: &str) -> Result<(), NameError> {
        if s.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']) {
            return Err(NameError::IllegalChar);
        }
        Ok(())
    }
}
