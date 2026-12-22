//! What a rule reports.

use std::collections::BTreeMap;

/// How bad an issue is: errors make `mda vault validate` exit 1.
///
/// Pattern: Value Object (moved from `mda-ops` `validate`, re-exported there; wire unchanged).
///
/// # Examples
///
/// ```
/// assert_eq!(serde_json::to_value(mda_core::validate::Severity::Warning).unwrap(), "warning");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
}

/// One finding of one rule in one file (the file is the [`super::Subject`]'s).
///
/// Pattern: Value Object.
///
/// # Examples
///
/// ```
/// use mda_core::validate::{Finding, Severity};
/// let f = Finding { code: "vars.mixed_file", severity: Severity::Warning, params: Default::default() };
/// assert_eq!(f.severity, Severity::Warning);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// The protocol code.
    pub code: &'static str,
    /// Error or warning.
    pub severity: Severity,
    /// The code's params.
    pub params: BTreeMap<String, String>,
}
