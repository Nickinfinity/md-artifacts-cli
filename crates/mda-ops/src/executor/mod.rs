//! The executor stack: a command runs through an [`OpExecutor`]; the guarded one asks a [`Policy`]
//! first. Built in W1; wired in W2.

use serde_json::Value;

use crate::OpError;
use crate::command::{ExecutionContext, OpCommand};

pub mod direct;
pub mod guarded;
pub mod policy;

/// Pattern: Proxy (subject).
///
/// # Examples
///
/// ```
/// use mda_ops::command::{ExecutionContext, OpCommand};
/// use mda_ops::executor::OpExecutor;
/// struct Refuse;
/// impl OpExecutor for Refuse {
///     fn run(&self, _cx: &ExecutionContext<'_>, _cmd: Box<dyn OpCommand>) -> Result<serde_json::Value, mda_ops::OpError> {
///         Err(mda_ops::OpError::new("op.unknown"))
///     }
/// }
/// let _: &dyn OpExecutor = &Refuse;
/// ```
pub trait OpExecutor {
    /// Run `cmd` (or refuse it) in `cx`.
    fn run(&self, cx: &ExecutionContext<'_>, cmd: Box<dyn OpCommand>) -> Result<Value, OpError>;
}

/// Pattern: Strategy (access decision). Sees the parsed command before it runs.
///
/// # Examples
///
/// ```
/// use mda_ops::command::OpCommand;
/// use mda_ops::executor::{Caller, Policy};
/// struct Open;
/// impl Policy for Open {
///     fn check(&self, _c: &Caller, _cmd: &dyn OpCommand) -> Result<(), mda_ops::OpError> { Ok(()) }
/// }
/// let _: &dyn Policy = &Open;
/// ```
pub trait Policy {
    /// `Ok` lets `cmd` run; an error refuses it before anything executes.
    fn check(&self, caller: &Caller, cmd: &dyn OpCommand) -> Result<(), OpError>;
}

/// Pattern: Value Object (who is calling). stdio has no authentication: the process boundary is the
/// trust boundary.
///
/// # Examples
///
/// ```
/// use mda_ops::executor::{Caller, FrontEnd};
/// let c = Caller { front: FrontEnd::Cli, allow_write: true };
/// assert_eq!(c.front, FrontEnd::Cli);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Caller {
    /// Which front-end started the engine.
    pub front: FrontEnd,
    /// The start-up write switch (`--allow-write` for MCP).
    pub allow_write: bool,
}

/// Pattern: Value Object (front-end kind).
///
/// # Examples
///
/// ```
/// assert_ne!(mda_ops::executor::FrontEnd::Serve, mda_ops::executor::FrontEnd::Mcp);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrontEnd {
    /// `mda <command>`.
    Cli,
    /// `mda serve` (JSON-RPC).
    Serve,
    /// `mda tui`.
    Tui,
    /// `mda mcp`.
    Mcp,
}
