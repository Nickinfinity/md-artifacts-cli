//! The session context and the op facades (`ops`, `dispatch`). The registration list itself is
//! `ops_list.rs` (a `CommandFactory`, orchestrator-owned).

use std::cell::{Cell, RefCell};
use std::path::PathBuf;

use serde_json::Value;

use crate::client::EngineClient;
use crate::client::in_process::InProcessClient;
use crate::client::logging::LoggingClient;
use crate::command::catalog::{OpCatalog, OpInfo};
use crate::command::factory;
use crate::executor::{Caller, FrontEnd};
use crate::{OpError, Root};

/// Where the session vault came from (`config.get`).
///
/// # Examples
///
/// ```
/// assert_eq!(serde_json::to_value(mda_ops::Source::Flag).unwrap(), "flag");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// `--vault` (or a client's explicit root): one process, never persisted.
    Flag,
    /// The machine file's default, or a `vault.select`/`vault.use` in this session.
    Default,
    /// No vault.
    None,
}

/// What every op receives from its front-end: the session vault (switched by `vault.select` /
/// `vault.use`), the machine config dir, where the vault came from, and the deferred error of a
/// stale or corrupt default (V-3). `serve` is single-threaded, so `RefCell`/`Cell` suffice. Never
/// hold a `borrow()` across a call that may `borrow_mut()`.
///
/// # Examples
///
/// ```
/// let ctx = mda_ops::Ctx::new(None);
/// assert!(ctx.root.borrow().is_none());
/// assert_eq!(ctx.source.get(), mda_ops::Source::None);
/// ```
pub struct Ctx {
    pub root: RefCell<Option<Root>>,
    pub config_dir: Option<PathBuf>,
    pub source: Cell<Source>,
    pub default_error: RefCell<Option<OpError>>,
}

impl Ctx {
    /// A context for one process or session: `source` is `Flag` when `root` is given, else `None`;
    /// no machine config.
    pub fn new(root: Option<Root>) -> Self {
        let source = if root.is_some() {
            Source::Flag
        } else {
            Source::None
        };
        Self {
            root: RefCell::new(root),
            config_dir: None,
            source: Cell::new(source),
            default_error: RefCell::new(None),
        }
    }

    /// The same context with a machine config dir (the resolver; in-process tests pass a temp dir).
    ///
    /// # Examples
    ///
    /// ```
    /// let ctx = mda_ops::Ctx::new(None).with_config_dir(std::env::temp_dir().join("mda-doc-cfg"));
    /// assert!(ctx.config_dir.is_some());
    /// ```
    pub fn with_config_dir(mut self, dir: PathBuf) -> Self {
        self.config_dir = Some(dir);
        self
    }
}

/// The single list of registered operations, as catalog rows (name, summary, class).
///
/// # Examples
///
/// ```
/// assert!(mda_ops::ops().iter().any(|o| o.name == "system.ops"));
/// ```
pub fn ops() -> Vec<OpInfo> {
    OpCatalog::new(factory()).list()
}

/// Run the op registered as `name` with JSON `params`: one facade over
/// `LoggingClient(InProcessClient)`, the stack every front-end uses.
///
/// # Examples
///
/// ```
/// let ctx = mda_ops::Ctx::new(None);
/// let e = mda_ops::dispatch(&ctx, "nope", serde_json::json!({})).unwrap_err();
/// assert_eq!(e.code, "op.unknown");
/// ```
pub fn dispatch(ctx: &Ctx, name: &str, params: Value) -> Result<Value, OpError> {
    let caller = Caller {
        front: FrontEnd::Cli,
        allow_write: true,
    };
    LoggingClient::new(Box::new(InProcessClient::new(ctx, caller))).call(name, params)
}
