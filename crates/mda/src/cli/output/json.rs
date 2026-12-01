//! `--json`: the response verbatim, exactly what `serve` would return.

use mda_ops::OpError;
use serde_json::Value;

use super::OutputFormatter;

/// Pattern: Strategy (concrete). Prints the response and the error as compact JSON; never
/// refuses and adds no warning lines (they are inside the response).
///
/// # Examples
///
/// ```
/// use mda::cli::output::{OutputFormatter, json::JsonFormatter};
/// assert_eq!(JsonFormatter.success("x", &serde_json::json!({"a": 1})), r#"{"a":1}"#);
/// ```
pub struct JsonFormatter;

impl OutputFormatter for JsonFormatter {
    fn success(&self, _op: &str, v: &Value) -> String {
        v.to_string()
    }
    fn warnings(&self, _v: &Value) -> Vec<String> {
        Vec::new()
    }
    fn refuse(&self, _op: &str, _v: &Value) -> Option<OpError> {
        None
    }
    fn error_line(&self, e: &OpError) -> String {
        serde_json::to_string(e).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn verbatim() {
        let f = JsonFormatter;
        assert_eq!(f.success("a", &json!({"k": "v"})), r#"{"k":"v"}"#);
        assert!(
            f.refuse("artifact.render", &json!({"containsEscape": true}))
                .is_none()
        );
        assert!(f.warnings(&json!({"warnings": [{"code": "c"}]})).is_empty());
        assert_eq!(
            f.error_line(&OpError::new("io.failed")),
            r#"{"code":"io.failed","params":{}}"#
        );
    }
}
