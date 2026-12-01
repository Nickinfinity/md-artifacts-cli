//! The client port: how every front-end reaches the engine. Built in W1; wired in W2.

use serde_json::Value;

use crate::OpError;

pub mod in_process;
pub mod logging;

/// Pattern: Port (client side). How every front-end reaches the engine; the logging decorator wraps
/// it (D-9).
///
/// # Examples
///
/// ```
/// use mda_ops::client::EngineClient;
/// struct Echo;
/// impl EngineClient for Echo {
///     fn call(&self, _name: &str, params: serde_json::Value) -> Result<serde_json::Value, mda_ops::OpError> {
///         Ok(params)
///     }
/// }
/// assert_eq!(Echo.call("t.echo", serde_json::json!(1)).unwrap(), 1);
/// ```
pub trait EngineClient {
    /// Run the op `name` with JSON `params`.
    fn call(&self, name: &str, params: Value) -> Result<Value, OpError>;
}
