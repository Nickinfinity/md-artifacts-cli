//! The length rule (`naming.too_long`).

use super::NameRule;
use crate::naming::NameError;

/// Refuses a name longer than `max` bytes (`naming.too_long`). Pattern: Chain of Responsibility (one link of a [`NameChain`](super::NameChain)).
///
/// # Examples
///
/// ```
/// use mda_core::naming::rules::{LengthRule, NameRule};
/// let _r: &dyn NameRule = &LengthRule { max: 252 };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct LengthRule {
    /// The longest name, in bytes.
    pub max: usize,
}

impl NameRule for LengthRule {
    fn name(&self) -> &'static str {
        "length"
    }

    fn judge(&self, s: &str) -> Result<(), NameError> {
        if s.len() > self.max {
            return Err(NameError::TooLong);
        }
        Ok(())
    }
}
