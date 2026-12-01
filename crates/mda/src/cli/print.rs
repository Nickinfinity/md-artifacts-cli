//! Human rendering entry points (the printers live in `output/human.rs`, the English error table in `english.rs`).

use serde_json::Value;

pub use super::english::english;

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
