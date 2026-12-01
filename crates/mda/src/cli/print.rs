//! Human rendering entry points (the printers live in `output/human.rs`, the English error table in `english.rs`).

use mda_ops::OpError;
use serde_json::Value;

use super::output::{OutputFormatter, human::HumanFormatter};

pub use super::english::english;

/// `<code>: <English>` plus params, Debug-escaped (see [`HumanFormatter`]).
pub fn error_line(e: &OpError) -> String {
    HumanFormatter.error_line(e)
}

/// A refusal of a successful response the human CLI will not print (R-2: rendered output holding
/// a terminal control, `containsEscape`); `None` to print it.
///
/// # Examples
///
/// ```
/// let _ = mda::cli::print::refuse("system.ops", &serde_json::json!({}));
/// ```
pub fn refuse(op: &str, v: &Value) -> Option<OpError> {
    HumanFormatter.refuse(op, v)
}

/// One stderr line per render warning in a response (Debug-escaped params).
///
/// # Examples
///
/// ```
/// let _ = mda::cli::print::warnings(&serde_json::json!({}));
/// ```
pub fn warnings(v: &Value) -> Vec<String> {
    HumanFormatter.warnings(v)
}

/// `coded_line` over a JSON `params` object.
pub(super) fn coded_value(code: &str, params: &Value) -> String {
    let params: std::collections::BTreeMap<String, String> = params
        .as_object()
        .into_iter()
        .flatten()
        .map(|(k, x)| (k.clone(), x.as_str().unwrap_or("").to_owned()))
        .collect();
    super::output::human::coded_line(code, params.iter())
}

/// Human text for a successful response of `op`; pretty JSON when no printer exists.
pub fn success(op: &str, v: &Value) -> String {
    HumanFormatter.success(op, v)
}

/// Escape every control character (vault text is untrusted; a raw ESC would drive the terminal).
/// `multiline` keeps `\n` and `\t` for code bodies.
pub(super) fn clean(s: &str, multiline: bool) -> String {
    s.chars()
        .map(|c| match c {
            '\n' | '\t' if multiline => c.to_string(),
            c if c.is_control() => c.escape_default().to_string(),
            c => c.to_string(),
        })
        .collect()
}

pub(super) fn s(v: &Value, k: &str) -> String {
    clean(v[k].as_str().unwrap_or(""), false)
}
