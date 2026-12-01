//! `CommandFactory`: the op registry that builds commands from a name and JSON params.

use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use super::{OpClass, OpCommand, OpMeta, OpRun};
use crate::{OpError, error};

/// One registered op: name and class read from the command type, a summary, and a builder
/// monomorphised per type.
///
/// Pattern: Value Object (registry row), const-constructible so a `static` factory compiles.
///
/// # Examples
///
/// ```
/// use mda_ops::command::{OpClass, OpMeta, OpRun, ExecutionContext, respond};
/// use mda_ops::command::factory::entry;
/// #[derive(serde::Deserialize)] struct Ping {}
/// impl OpMeta for Ping { const NAME: &'static str = "t.ping"; const CLASS: OpClass = OpClass::Read; }
/// impl OpRun for Ping {
///     fn execute(self: Box<Self>, _cx: &ExecutionContext<'_>) -> Result<serde_json::Value, mda_ops::OpError> { respond(Ok(1)) }
/// }
/// let e = entry::<Ping>("ping");
/// assert_eq!((e.name, e.class), ("t.ping", OpClass::Read));
/// ```
pub struct FactoryEntry {
    /// Dotted op name (`C::NAME`).
    pub name: &'static str,
    /// One-line summary.
    pub summary: &'static str,
    /// What the op may touch (`C::CLASS`).
    pub class: OpClass,
    build: fn(Value) -> Result<Box<dyn OpCommand>, OpError>,
}

/// Build the [`FactoryEntry`] of command type `C`.
///
/// # Examples
///
/// ```
/// use mda_ops::command::{OpClass, OpMeta, OpRun, ExecutionContext, respond};
/// use mda_ops::command::factory::{CommandFactory, entry};
/// #[derive(serde::Deserialize)] struct Ping {}
/// impl OpMeta for Ping { const NAME: &'static str = "t.ping"; const CLASS: OpClass = OpClass::Read; }
/// impl OpRun for Ping {
///     fn execute(self: Box<Self>, _cx: &ExecutionContext<'_>) -> Result<serde_json::Value, mda_ops::OpError> { respond(Ok(1)) }
/// }
/// static FACTORY: CommandFactory = CommandFactory::new(&[entry::<Ping>("ping")]);
/// assert!(FACTORY.build("t.ping", serde_json::Value::Null).is_ok());
/// ```
pub const fn entry<C: OpMeta + OpRun + DeserializeOwned + 'static>(
    summary: &'static str,
) -> FactoryEntry {
    FactoryEntry {
        name: C::NAME,
        summary,
        class: C::CLASS,
        build: build_one::<C>,
    }
}

fn build_one<C: OpMeta + OpRun + DeserializeOwned + 'static>(
    params: Value,
) -> Result<Box<dyn OpCommand>, OpError> {
    let params = if params.is_null() { json!({}) } else { params };
    if !params.is_object() {
        // Fixed literal: never format the value (could be 16 MiB, or a secret) into the reply.
        return Err(OpError::new(error::OP_BAD_REQUEST).with("reason", "params must be an object"));
    }
    let cmd: C = serde_json::from_value(params)
        .map_err(|e| OpError::new(error::OP_BAD_REQUEST).with("reason", e.to_string()))?;
    Ok(Box::new(cmd))
}

/// Builds the command registered under a name from JSON params.
///
/// Pattern: Registry + Factory (name to command).
///
/// # Examples
///
/// ```
/// use mda_ops::command::factory::CommandFactory;
/// let f = CommandFactory::new(&[]);
/// assert_eq!(f.build("nope", serde_json::json!({})).err().unwrap().code, "op.unknown");
/// ```
pub struct CommandFactory {
    entries: &'static [FactoryEntry],
}

impl CommandFactory {
    /// A factory over `entries` (must be unique and sorted by name; see [`check_names`]).
    pub const fn new(entries: &'static [FactoryEntry]) -> Self {
        Self { entries }
    }

    /// The registered rows.
    pub fn entries(&self) -> &'static [FactoryEntry] {
        self.entries
    }

    /// Parse `params` into the command registered as `name`.
    pub fn build(&self, name: &str, params: Value) -> Result<Box<dyn OpCommand>, OpError> {
        match self.entries.iter().find(|e| e.name == name) {
            Some(e) => (e.build)(params),
            None => Err(OpError::new(error::OP_UNKNOWN).with("name", name)),
        }
    }

    /// [`check_names`] over this factory's rows.
    pub fn check(&self) -> Result<(), String> {
        check_names(self.entries.iter().map(|e| e.name))
    }
}

/// Check that op names are unique and sorted (so the list is binary-searchable and diffable).
///
/// # Examples
///
/// ```
/// use mda_ops::command::factory::check_names;
/// assert!(check_names(["a", "b"]).is_ok());
/// assert!(check_names(["b", "a"]).is_err());
/// ```
pub fn check_names<'a>(names: impl IntoIterator<Item = &'a str>) -> Result<(), String> {
    let mut prev: Option<&str> = None;
    for b in names {
        if let Some(a) = prev {
            if a == b {
                return Err(format!("duplicate op name: {a}"));
            }
            if a > b {
                return Err(format!("ops not sorted: {a} before {b}"));
            }
        }
        prev = Some(b);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Ctx;
    use crate::command::{ExecutionContext, respond};

    #[derive(serde::Deserialize)]
    struct Echo {
        #[serde(default)]
        x: String,
    }
    impl OpMeta for Echo {
        const NAME: &'static str = "t.echo";
        const CLASS: OpClass = OpClass::Read;
    }
    impl OpRun for Echo {
        fn execute(self: Box<Self>, _cx: &ExecutionContext<'_>) -> Result<Value, OpError> {
            respond(Ok(self.x))
        }
    }

    static F: CommandFactory = CommandFactory::new(&[entry::<Echo>("echo")]);

    #[test]
    fn builds_and_executes() {
        let cmd = F.build("t.echo", json!({"x": "1"})).unwrap();
        assert_eq!((cmd.name(), cmd.class()), ("t.echo", OpClass::Read));
        let ctx = Ctx::new(None);
        let (s, sv) = (
            crate::session::Session::from_ctx(&ctx),
            crate::services::Services::for_ctx(&ctx),
        );
        assert_eq!(
            cmd.execute(&ExecutionContext {
                ctx: &ctx,
                session: &s,
                services: &sv
            })
            .unwrap(),
            "1"
        );
        assert!(F.build("t.echo", Value::Null).is_ok());
    }

    #[test]
    fn non_object_refused_with_fixed_literal() {
        let e = F.build("t.echo", json!("str")).err().unwrap();
        assert_eq!(e.code, "op.bad_request");
        assert_eq!(e.params["reason"], "params must be an object");
    }

    #[test]
    fn serde_error_and_unknown() {
        let e = F.build("t.echo", json!({"x": 1})).err().unwrap();
        assert_eq!(e.code, "op.bad_request");
        assert!(e.params.contains_key("reason"));
        let e = F.build("zzz", json!({})).err().unwrap();
        assert_eq!((e.code, e.params["name"].as_str()), ("op.unknown", "zzz"));
    }

    #[test]
    fn names_unique_and_sorted() {
        assert!(F.check().is_ok());
        assert!(check_names(["a", "a"]).unwrap_err().contains("duplicate"));
        assert!(check_names(["b", "a"]).unwrap_err().contains("not sorted"));
    }
}
