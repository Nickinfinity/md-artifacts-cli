//! The Unicode-normalisation rule (`naming.not_nfc`).

use super::NameRule;
use crate::naming::NameError;
use unicode_normalization::is_nfc;

/// Refuses a name that is not NFC (`naming.not_nfc`; vault names only). Pattern: Chain of Responsibility (one link of a [`NameChain`](super::NameChain)).
///
/// # Examples
///
/// ```
/// use mda_core::naming::rules::{NfcRule, NameRule};
/// let _r: &dyn NameRule = &NfcRule;
/// ```
#[derive(Debug, Clone, Copy)]
pub struct NfcRule;

impl NameRule for NfcRule {
    fn name(&self) -> &'static str {
        "not_nfc"
    }

    fn judge(&self, s: &str) -> Result<(), NameError> {
        if !is_nfc(s) {
            return Err(NameError::NotNfc);
        }
        Ok(())
    }
}
