#![allow(clippy::unwrap_used, clippy::expect_used)] // tests: failure is the signal

use std::sync::Mutex;

use log::{Level, LevelFilter, Log, Metadata, Record};
use mda_ops::OpError;
use mda_ops::client::{EngineClient, logging::LoggingClient};
use serde_json::{Value, json};

static LINES: Mutex<Vec<String>> = Mutex::new(Vec::new());
struct Cap;
impl Log for Cap {
    fn enabled(&self, _: &Metadata) -> bool {
        true
    }
    fn log(&self, r: &Record) {
        LINES
            .lock()
            .unwrap()
            .push(format!("{} {}", r.level(), r.args()));
    }
    fn flush(&self) {}
}

/// Fake inner client: `t.log` succeeds unless the params hold a `secret` key (a bad request).
struct Fake;
impl EngineClient for Fake {
    fn call(&self, name: &str, params: Value) -> Result<Value, OpError> {
        match (name, params.get("secret")) {
            ("t.log", None) => Ok(json!("ok-resp")),
            ("t.log", Some(_)) => Err(OpError::new("op.bad_request").with("reason", "secret")),
            _ => Err(OpError::new("op.unknown").with("name", name)),
        }
    }
}

// One test: the global logger can be installed once per process.
#[test]
fn debug_hides_params_trace_shows_them() {
    log::set_logger(&Cap).unwrap();
    log::set_max_level(LevelFilter::Debug);
    let c = LoggingClient::new(Box::new(Fake));
    c.call("t.log", json!({"s": "secret"})).unwrap();
    c.call("t.log", json!({"secret": 1})).unwrap_err();
    {
        let l = LINES.lock().unwrap();
        assert!(
            l.iter()
                .any(|s| s.contains("t.log") && s.contains("µs") && s.contains("ok"))
        );
        assert!(l.iter().any(|s| s.contains("op.bad_request")));
        assert!(l.iter().all(|s| !s.contains("secret")), "{l:?}");
        assert!(l.iter().all(|s| s.starts_with("DEBUG")), "{l:?}");
    }
    LINES.lock().unwrap().clear();
    c.call("x\ny\x1bz", json!({})).unwrap_err();
    {
        let l = LINES.lock().unwrap();
        assert!(!l.is_empty());
        assert!(
            l.iter().all(|s| !s.contains('\n') && !s.contains('\x1b')),
            "{l:?}"
        );
    }
    LINES.lock().unwrap().clear();
    log::set_max_level(LevelFilter::Trace);
    c.call("t.log", json!({"s": "secret"})).unwrap();
    let l = LINES.lock().unwrap();
    assert!(
        l.iter()
            .any(|s| s.starts_with(&Level::Trace.to_string()) && s.contains("secret"))
    );
    assert!(l.iter().any(|s| s.contains("ok-resp")));
}
