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

/// Refuses `# ^ [ ]`, which break Obsidian wikilinks (`naming.illegal_char`). Vault chains only:
/// output names keep [`IllegalCharRule`]'s set. Pattern: Chain of Responsibility (one link of a
/// [`NameChain`](super::NameChain)).
///
/// # Examples
///
/// ```
/// use mda_core::naming::{NameError, rules::{NameRule, WikilinkCharRule}};
/// assert_eq!(WikilinkCharRule.judge("a#b"), Err(NameError::IllegalChar));
/// assert_eq!(WikilinkCharRule.judge("a_b"), Ok(()));
/// ```
#[derive(Debug, Clone, Copy)]
pub struct WikilinkCharRule;

impl NameRule for WikilinkCharRule {
    fn name(&self) -> &'static str {
        "wikilink_char"
    }

    fn judge(&self, s: &str) -> Result<(), NameError> {
        if s.contains(['#', '^', '[', ']']) {
            return Err(NameError::IllegalChar);
        }
        Ok(())
    }
}

/// Refuses any Unicode White_Space inside a name (`naming.illegal_char`); the edges are
/// [`EdgeSpaceRule`](super::EdgeSpaceRule)'s, which runs first. Pattern: Chain of Responsibility
/// (one link of a [`NameChain`](super::NameChain)).
///
/// # Examples
///
/// ```
/// use mda_core::naming::{NameError, rules::{NameRule, WhitespaceRule}};
/// assert_eq!(WhitespaceRule.judge("a b"), Err(NameError::IllegalChar));
/// assert_eq!(WhitespaceRule.judge("a\u{3000}b"), Err(NameError::IllegalChar));
/// assert_eq!(WhitespaceRule.judge("a_b"), Ok(()));
/// ```
#[derive(Debug, Clone, Copy)]
pub struct WhitespaceRule;

impl NameRule for WhitespaceRule {
    fn name(&self) -> &'static str {
        "whitespace"
    }

    fn judge(&self, s: &str) -> Result<(), NameError> {
        if s.contains(char::is_whitespace) {
            return Err(NameError::IllegalChar);
        }
        Ok(())
    }
}
