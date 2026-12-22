//! CLI output formatters: how a response, a warning and an error reach the terminal.

use mda_ops::OpError;
use serde_json::Value;

pub mod human;
pub mod json;

/// Pattern: Strategy (output format). One format of everything the CLI prints for an op result;
/// the caller picks `HumanFormatter` or `JsonFormatter` once and never branches on the format again.
///
/// # Examples
///
/// ```
/// use mda::cli::output::{OutputFormatter, human::HumanFormatter};
/// let f = HumanFormatter;
/// assert_eq!(f.success("artifact.delete", &serde_json::json!({"path": "T/n.md"})), "deleted T/n.md");
/// ```
pub trait OutputFormatter {
    /// The text for a successful response of `op` (stdout).
    fn success(&self, op: &str, v: &Value) -> String;
    /// One stderr line per warning in a response.
    fn warnings(&self, v: &Value) -> Vec<String>;
    /// A refusal of a response this format will not print; `None` to print it.
    fn refuse(&self, op: &str, v: &Value) -> Option<OpError>;
    /// The text for an op error.
    fn error_line(&self, e: &OpError) -> String;
}
