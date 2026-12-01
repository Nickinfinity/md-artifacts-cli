//! `CoreExecutor`: the real subject that runs a command.

use serde_json::Value;

use super::OpExecutor;
use crate::OpError;
use crate::command::{ExecutionContext, OpCommand};

/// Pattern: Proxy (real subject). Runs the command; makes no access decision.
///
/// # Examples
///
/// ```
/// use mda_ops::command::{ExecutionContext, OpClass, OpCommand, OpMeta, OpRun, respond};
/// use mda_ops::executor::{OpExecutor, direct::CoreExecutor};
/// struct Ping;
/// impl OpMeta for Ping { const NAME: &'static str = "t.ping"; const CLASS: OpClass = OpClass::Read; }
/// impl OpRun for Ping {
///     fn execute(self: Box<Self>, _cx: &ExecutionContext<'_>) -> Result<serde_json::Value, mda_ops::OpError> {
///         respond(Ok("pong"))
///     }
/// }
/// let ctx = mda_ops::Ctx::new(None);
/// let (s, sv) = (mda_ops::session::Session::from_ctx(&ctx), mda_ops::services::Services::for_ctx(&ctx));
/// let v = CoreExecutor.run(&ExecutionContext { ctx: &ctx, session: &s, services: &sv }, Box::new(Ping)).unwrap();
/// assert_eq!(v, "pong");
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreExecutor;

impl OpExecutor for CoreExecutor {
    fn run(&self, cx: &ExecutionContext<'_>, cmd: Box<dyn OpCommand>) -> Result<Value, OpError> {
        cmd.execute(cx)
    }
}
