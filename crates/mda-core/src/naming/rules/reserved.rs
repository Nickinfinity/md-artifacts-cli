//! The reserved-name rule (`naming.reserved`).

use super::NameRule;
use crate::naming::NameError;
use crate::naming::reserved::is_reserved;

/// Refuses Windows device names (`naming.reserved`). Pattern: Chain of Responsibility (one link of a [`NameChain`](super::NameChain)).
///
/// # Examples
///
/// ```
/// use mda_core::naming::rules::{ReservedRule, NameRule};
/// let _r: &dyn NameRule = &ReservedRule;
/// ```
#[derive(Debug, Clone, Copy)]
pub struct ReservedRule;

impl NameRule for ReservedRule {
    fn name(&self) -> &'static str {
        "reserved"
    }

    fn judge(&self, s: &str) -> Result<(), NameError> {
        if is_reserved(s) {
            return Err(NameError::Reserved);
        }
        Ok(())
    }
}
