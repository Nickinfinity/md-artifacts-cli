//! `LoggingClient`: the decorator that logs every call.

use std::time::Instant;

use serde_json::Value;

use super::EngineClient;
use crate::OpError;

/// Pattern: Decorator (logging over [`EngineClient`]). Sees the name, the raw params, unknown-name
/// and `op.bad_request` failures and the result, which an executor cannot (D-9). `debug` logs the
/// name, duration (`<n>µs`) and `ok` or the error code only, never params (`reason` can echo
/// values); `trace` adds params and response.
///
/// # Examples
///
/// ```
/// use mda_ops::client::{EngineClient, logging::LoggingClient};
/// struct Echo;
/// impl EngineClient for Echo {
///     fn call(&self, _n: &str, p: serde_json::Value) -> Result<serde_json::Value, mda_ops::OpError> { Ok(p) }
/// }
/// let c = LoggingClient::new(Box::new(Echo));
/// assert_eq!(c.call("t.echo", serde_json::json!(1)).unwrap(), 1);
/// ```
pub struct LoggingClient<'a> {
    inner: Box<dyn EngineClient + 'a>,
}

impl<'a> LoggingClient<'a> {
    /// Decorate `inner`.
    pub fn new(inner: Box<dyn EngineClient + 'a>) -> Self {
        Self { inner }
    }
}

impl EngineClient for LoggingClient<'_> {
    fn call(&self, name: &str, params: Value) -> Result<Value, OpError> {
        log::trace!("op {name:?} params {params}");
        let start = Instant::now();
        let res = self.inner.call(name, params);
        let us = start.elapsed().as_micros();
        match &res {
            Ok(v) => {
                log::debug!("op {name:?} {us}µs ok");
                log::trace!("op {name:?} response {v}");
            }
            Err(e) => log::debug!("op {name:?} {us}µs {}", e.code),
        }
        res
    }
}
