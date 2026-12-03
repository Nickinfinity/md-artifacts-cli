//! The empty-name rule (`naming.empty`).

use super::NameRule;
use crate::naming::NameError;
use crate::parse::text::js_trim;

/// Refuses a name that is empty after a JS trim (`naming.empty`). Pattern: Chain of Responsibility (one link of a [`NameChain`](super::NameChain)).
///
/// # Examples
///
/// ```
/// use mda_core::naming::rules::{EmptyRule, NameRule};
/// let _r: &dyn NameRule = &EmptyRule;
/// ```
#[derive(Debug, Clone, Copy)]
pub struct EmptyRule;

impl NameRule for EmptyRule {
    fn name(&self) -> &'static str {
        "empty"
    }

    fn judge(&self, s: &str) -> Result<(), NameError> {
        if js_trim(s).is_empty() {
            return Err(NameError::Empty);
        }
        Ok(())
    }
}
