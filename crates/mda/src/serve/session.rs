//! `RpcSession`: the JSON-RPC session state machine. One frame in, at most one value out, in the
//! check order the protocol froze: object, id, notification, method, params, then the state.

use mda_ops::client::EngineClient;
use mda_ops::error::{
    OP_BAD_REQUEST, OP_INTERNAL, OP_UNKNOWN, PROTOCOL_ALREADY_INITIALIZED,
    PROTOCOL_INVALID_REQUEST, PROTOCOL_LINE_TOO_LONG, PROTOCOL_NOT_INITIALIZED,
    PROTOCOL_PARSE_ERROR, PROTOCOL_VERSION_MISMATCH,
};
use mda_ops::system::catalog::TypeCatalog;
use mda_ops::{OpError, PROTOCOL};
use serde_json::{Value, json};

use super::MAX_LINE_BYTES;

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const OP_ERROR: i64 = -32000;
const NOT_INITIALIZED: i64 = -32002;

/// Pattern: State (session state; answers one valid request and may name the next state).
///
/// # Examples
///
/// ```
/// use mda::serve::session::{AwaitingInit, SessionState};
/// let _s: &dyn SessionState = &AwaitingInit;
/// ```
pub trait SessionState {
    /// Answer request `method` (id already validated); `Some` is the state to switch to.
    fn on_request(
        &self,
        client: &dyn EngineClient,
        method: &str,
        params: Value,
    ) -> (Option<Box<dyn SessionState>>, Result<Value, Reply>);
}

/// Pattern: Value Object (state refusal): a transport error, or the op result path.
///
/// # Examples
///
/// ```
/// use mda::serve::session::Reply;
/// let r = Reply::Transport(-32600, "protocol.invalid_request");
/// assert!(matches!(r, Reply::Transport(-32600, _)));
/// ```
#[derive(Debug)]
pub enum Reply {
    /// A `protocol.*` error with its JSON-RPC code.
    Transport(i64, &'static str),
    /// An engine error.
    Op(OpError),
}

/// Pattern: State (before `initialize`: only `initialize` is served).
///
/// # Examples
///
/// ```
/// use mda::serve::session::{AwaitingInit, Reply, SessionState};
/// struct Never;
/// impl mda_ops::client::EngineClient for Never {
///     fn call(&self, _: &str, _: serde_json::Value) -> Result<serde_json::Value, mda_ops::OpError> {
///         unreachable!()
///     }
/// }
/// let (next, r) = AwaitingInit.on_request(&Never, "system.version", serde_json::Value::Null);
/// assert!(next.is_none() && matches!(r, Err(Reply::Transport(-32002, _))));
/// ```
#[derive(Debug, Clone, Copy)]
pub struct AwaitingInit;

/// Pattern: State (after a successful `initialize`: every method reaches the client).
///
/// # Examples
///
/// ```
/// use mda::serve::session::{Ready, SessionState};
/// struct Echo;
/// impl mda_ops::client::EngineClient for Echo {
///     fn call(&self, _: &str, p: serde_json::Value) -> Result<serde_json::Value, mda_ops::OpError> {
///         Ok(p)
///     }
/// }
/// let (_, r) = Ready.on_request(&Echo, "t.echo", serde_json::json!(1));
/// assert_eq!(r.unwrap(), 1);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Ready;

impl SessionState for AwaitingInit {
    fn on_request(
        &self,
        _client: &dyn EngineClient,
        method: &str,
        params: Value,
    ) -> (Option<Box<dyn SessionState>>, Result<Value, Reply>) {
        if method != "initialize" {
            return (
                None,
                Err(Reply::Transport(NOT_INITIALIZED, PROTOCOL_NOT_INITIALIZED)),
            );
        }
        match initialize(&params) {
            Ok(v) => (Some(Box::new(Ready)), Ok(v)),
            Err(e) => (None, Err(Reply::Op(e))),
        }
    }
}

impl SessionState for Ready {
    fn on_request(
        &self,
        client: &dyn EngineClient,
        method: &str,
        params: Value,
    ) -> (Option<Box<dyn SessionState>>, Result<Value, Reply>) {
        if method == "initialize" {
            return (
                None,
                Err(Reply::Transport(
                    INVALID_REQUEST,
                    PROTOCOL_ALREADY_INITIALIZED,
                )),
            );
        }
        (None, client.call(method, params).map_err(Reply::Op))
    }
}

/// Pattern: State (context; owns the current state, delegates every valid request to it).
///
/// # Examples
///
/// ```
/// use mda::serve::session::RpcSession;
/// struct Never;
/// impl mda_ops::client::EngineClient for Never {
///     fn call(&self, _: &str, _: serde_json::Value) -> Result<serde_json::Value, mda_ops::OpError> {
///         unreachable!()
///     }
/// }
/// let mut s = RpcSession::new(&Never);
/// let r = s.handle(br#"{"id":1,"method":"system.version"}"#).unwrap();
/// assert_eq!(r["error"]["message"], "protocol.not_initialized");
/// ```
pub struct RpcSession<'a> {
    client: &'a dyn EngineClient,
    state: Box<dyn SessionState>,
}

impl<'a> RpcSession<'a> {
    /// A session awaiting `initialize`, dispatching through `client`.
    pub fn new(client: &'a dyn EngineClient) -> Self {
        Self {
            client,
            state: Box::new(AwaitingInit),
        }
    }

    /// The reply for an over-long frame (id unknown, so null).
    pub fn too_long(&self) -> Value {
        let e = OpError::new(PROTOCOL_LINE_TOO_LONG).with("max", MAX_LINE_BYTES.to_string());
        rpc_error(&Value::Null, INVALID_REQUEST, &e)
    }

    /// One frame to at most one response. `None` for client notifications (no `id`, string `method`).
    pub fn handle(&mut self, line: &[u8]) -> Option<Value> {
        let Ok(msg) = serde_json::from_slice::<Value>(line) else {
            return Some(transport(&Value::Null, PARSE_ERROR, PROTOCOL_PARSE_ERROR));
        };
        let invalid = |id: &Value| Some(transport(id, INVALID_REQUEST, PROTOCOL_INVALID_REQUEST));
        let Value::Object(mut obj) = msg else {
            return invalid(&Value::Null);
        };
        let method = obj.remove("method");
        let id = match obj.remove("id") {
            None if matches!(method, Some(Value::String(_))) => return None,
            None => return invalid(&Value::Null),
            // An invalid id is never echoed: a hostile one could be megabytes.
            Some(id) if !valid_id(&id) => return invalid(&Value::Null),
            Some(id) => id,
        };
        let Some(Value::String(method)) = method else {
            return invalid(&id);
        };
        // Moved, not cloned: a hostile params tree is already large.
        let params = obj.remove("params").unwrap_or(Value::Null);
        let (next, result) = self.state.on_request(self.client, &method, params);
        if let Some(n) = next {
            self.state = n;
        }
        Some(match result {
            Err(Reply::Transport(rpc, code)) => transport(&id, rpc, code),
            other => respond(
                &id,
                other.map_err(|r| match r {
                    Reply::Op(e) => e,
                    Reply::Transport(..) => OpError::new(OP_INTERNAL),
                }),
            ),
        })
    }
}

/// A JSON string, or an integer in i64/u64 range: anything else would not echo byte-exact.
fn valid_id(v: &Value) -> bool {
    match v {
        Value::String(_) => true,
        Value::Number(n) => n.is_i64() || n.is_u64(),
        _ => false,
    }
}

// Built from constants, never through the client: no op log line.
fn initialize(params: &Value) -> Result<Value, OpError> {
    let client = params
        .get("protocol")
        .and_then(Value::as_str)
        .ok_or_else(|| OpError::new(OP_BAD_REQUEST))?;
    let major = |v: &str| v.split('.').next().map(str::to_owned);
    if major(client) != major(PROTOCOL) {
        return Err(OpError::new(PROTOCOL_VERSION_MISMATCH)
            .with("client", client)
            .with("server", PROTOCOL));
    }
    let types = serde_json::to_value(TypeCatalog::new(mda_ops::KindRegistry::all()))
        .map_err(|_| OpError::new(OP_INTERNAL))?;
    Ok(json!({ "protocol": PROTOCOL, "engine": env!("CARGO_PKG_VERSION"), "types": types }))
}

fn respond(id: &Value, result: Result<Value, OpError>) -> Value {
    match result {
        Ok(v) => json!({ "jsonrpc": "2.0", "id": id, "result": v }),
        Err(e) => {
            let rpc = if e.code == OP_UNKNOWN {
                METHOD_NOT_FOUND
            } else {
                OP_ERROR
            };
            rpc_error(id, rpc, &e)
        }
    }
}

/// A transport-level error (`protocol.*`) with no params.
fn transport(id: &Value, rpc: i64, code: &'static str) -> Value {
    rpc_error(id, rpc, &OpError::new(code))
}

/// The one error shape: `message` = `data.code`, `data` = the serialized `OpError`.
fn rpc_error(id: &Value, rpc: i64, e: &OpError) -> Value {
    // OpError serializes infallibly (string map); fall back to the bare code regardless.
    let data = serde_json::to_value(e).unwrap_or_else(|_| json!({ "code": OP_INTERNAL }));
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": rpc, "message": e.code, "data": data } })
}

#[cfg(test)]
#[path = "session_tests.rs"]
mod tests;
