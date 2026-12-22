//! One check of `vault.validate`.

use super::{Finding, Subject, ValidationSpec};

/// A check: where it applies and what it finds.
///
/// Pattern: Strategy (one per check; run by [`super::RuleSet`]).
///
/// # Examples
///
/// ```
/// use mda_core::validate::ValidationRule;
/// fn takes(_: &dyn ValidationRule) {}
/// ```
pub trait ValidationRule {
    /// The subjects this rule checks.
    fn applies(&self) -> &dyn ValidationSpec;
    /// The findings on one subject the spec admits, in report order.
    fn check(&self, s: &Subject<'_>) -> Vec<Finding>;
}
