//! Commands: every op is a request struct that knows its name and class ([`OpMeta`]) and how to run
//! ([`OpRun`]); executors and policies see it as an [`OpCommand`]. Built in W1 beside today's
//! `registry.rs` path; wired in W2.

use serde_json::Value;

use crate::services::Services;
use crate::session::Session;
use crate::{Ctx, OpError, error};

pub mod catalog;
pub mod factory;

/// THE op registry (`ops_list.rs`), for every front-end and the catalog.
///
/// # Examples
///
/// ```
/// assert!(mda_ops::command::factory().check().is_ok());
/// assert!(mda_ops::command::factory().build("system.version", serde_json::Value::Null).is_ok());
/// ```
pub fn factory() -> &'static factory::CommandFactory {
    &crate::ops_list::FACTORY
}

/// Pattern: Command (static metadata). Not object safe on purpose: the registry reads it without an
/// instance.
///
/// # Examples
///
/// ```
/// use mda_ops::command::{OpClass, OpMeta};
/// struct Ping;
/// impl OpMeta for Ping { const NAME: &'static str = "t.ping"; const CLASS: OpClass = OpClass::Read; }
/// assert_eq!(Ping::NAME, "t.ping");
/// ```
pub trait OpMeta {
    /// The registered dotted name.
    const NAME: &'static str;
    /// What the op may touch.
    const CLASS: OpClass;
}

/// Pattern: Command (execution). Takes ownership: op fns consume their request (decision D-10).
///
/// # Examples
///
/// ```
/// use mda_ops::command::{ExecutionContext, OpRun, respond};
/// struct Ping;
/// impl OpRun for Ping {
///     fn execute(self: Box<Self>, _cx: &ExecutionContext<'_>) -> Result<serde_json::Value, mda_ops::OpError> {
///         respond(Ok("pong"))
///     }
/// }
/// let ctx = mda_ops::Ctx::new(None);
/// let (s, sv) = (mda_ops::session::Session::from_ctx(&ctx), mda_ops::services::Services::for_ctx(&ctx));
/// let v = Box::new(Ping).execute(&ExecutionContext { ctx: &ctx, session: &s, services: &sv }).unwrap();
/// assert_eq!(v, "pong");
/// ```
pub trait OpRun {
    /// Run the op against the session.
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<Value, OpError>;
}

/// Pattern: Command (the object every executor and policy sees). Blanket-implemented: name and class
/// have one source.
///
/// # Examples
///
/// ```
/// use mda_ops::command::{ExecutionContext, OpClass, OpCommand, OpMeta, OpRun, respond};
/// struct Ping;
/// impl OpMeta for Ping { const NAME: &'static str = "t.ping"; const CLASS: OpClass = OpClass::Read; }
/// impl OpRun for Ping {
///     fn execute(self: Box<Self>, _cx: &ExecutionContext<'_>) -> Result<serde_json::Value, mda_ops::OpError> {
///         respond(Ok(1))
///     }
/// }
/// let cmd: Box<dyn OpCommand> = Box::new(Ping);
/// assert_eq!((cmd.name(), cmd.class()), ("t.ping", OpClass::Read));
/// let ctx = mda_ops::Ctx::new(None);
/// let (s, sv) = (mda_ops::session::Session::from_ctx(&ctx), mda_ops::services::Services::for_ctx(&ctx));
/// assert_eq!(cmd.execute(&ExecutionContext { ctx: &ctx, session: &s, services: &sv }).unwrap(), 1);
/// ```
pub trait OpCommand {
    /// The registered dotted name.
    fn name(&self) -> &'static str;
    /// What the op may touch.
    fn class(&self) -> OpClass;
    /// Run the op against the session.
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<Value, OpError>;
}

impl<T: OpMeta + OpRun> OpCommand for T {
    fn name(&self) -> &'static str {
        T::NAME
    }
    fn class(&self) -> OpClass {
        T::CLASS
    }
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<Value, OpError> {
        OpRun::execute(self, cx)
    }
}

/// Pattern: Value Object (metadata). Internal until the W3b format commit (D-14); snake_case on the
/// wire (D-15).
///
/// # Examples
///
/// ```
/// use mda_ops::command::OpClass;
/// assert_eq!(serde_json::to_value(OpClass::VaultWrite).unwrap(), "vault_write");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OpClass {
    /// Reads only.
    Read,
    /// Writes inside the vault.
    VaultWrite,
    /// Writes under a client-given workspace root.
    WorkspaceWrite,
    /// Changes engine configuration or the session vault.
    Config,
}

/// Maps an op's typed response to JSON (`op.internal` on failure) so no `execute` repeats it.
///
/// # Examples
///
/// ```
/// let v = mda_ops::command::respond::<u8>(Ok(7)).unwrap();
/// assert_eq!(v, 7);
/// ```
pub fn respond<R: serde::Serialize>(r: Result<R, OpError>) -> Result<Value, OpError> {
    serde_json::to_value(r?).map_err(|_| OpError::new(error::OP_INTERNAL))
}

/// Pattern: Value Object (execution context): what a command runs with. W4b adds the session and
/// the services beside today's `Ctx` (single-threaded; never hold a `borrow()` across a call);
/// `ctx` goes at the W4c close.
///
/// # Examples
///
/// ```
/// let ctx = mda_ops::Ctx::new(None);
/// let (s, sv) = (mda_ops::session::Session::from_ctx(&ctx), mda_ops::services::Services::for_ctx(&ctx));
/// let cx = mda_ops::command::ExecutionContext { ctx: &ctx, session: &s, services: &sv };
/// assert!(cx.session.active_root().is_none());
/// ```
pub struct ExecutionContext<'a> {
    /// Today's session context (deleted at the W4c close).
    pub ctx: &'a Ctx,
    /// The session's vault state.
    pub session: &'a Session,
    /// The injected port factories and error mapping.
    pub services: &'a Services,
}

/// D-36 bridge (deleted at the W4c close) for callers that hold only a `Ctx` (the `dispatch`
/// facade, tests): runs `f` with a session and services built from `ctx`, then writes a changed
/// session back.
///
/// # Examples
///
/// ```
/// let ctx = mda_ops::Ctx::new(None);
/// let none = mda_ops::command::with_ctx(&ctx, |cx| cx.session.active_root().is_none());
/// assert!(none);
/// ```
pub fn with_ctx<R>(ctx: &Ctx, f: impl FnOnce(&ExecutionContext<'_>) -> R) -> R {
    let session = Session::from_ctx(ctx);
    let services = Services::for_ctx(ctx);
    let out = f(&ExecutionContext {
        ctx,
        session: &session,
        services: &services,
    });
    session.write_back(ctx);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unserializable_response_is_internal_error() {
        // A map with non-string keys cannot become JSON.
        let r: Result<std::collections::BTreeMap<(u8, u8), u8>, OpError> = Ok([((1, 2), 3)].into());
        let e = respond(r).unwrap_err();
        assert_eq!(e.code, error::OP_INTERNAL);
        assert!(e.params.is_empty());
    }
}
