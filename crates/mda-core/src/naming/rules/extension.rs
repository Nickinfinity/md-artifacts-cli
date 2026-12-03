//! The `.md` ending rule (`naming.md_extension`).

use super::NameRule;
use crate::naming::NameError;

/// Refuses a stem ending `.md`, any case (`naming.md_extension`). Pattern: Chain of Responsibility (one link of a [`NameChain`](super::NameChain)).
///
/// # Examples
///
/// ```
/// use mda_core::naming::rules::{MdExtensionRule, NameRule};
/// let _r: &dyn NameRule = &MdExtensionRule;
/// ```
#[derive(Debug, Clone, Copy)]
pub struct MdExtensionRule;

impl NameRule for MdExtensionRule {
    fn name(&self) -> &'static str {
        "md_extension"
    }

    fn judge(&self, s: &str) -> Result<(), NameError> {
        if s.to_ascii_lowercase().ends_with(".md") {
            return Err(NameError::MdExtension);
        }
        Ok(())
    }
}
