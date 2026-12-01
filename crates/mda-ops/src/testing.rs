//! Test support: a `Session` + `Services` pair built by constructor, so tests and doctests run ops
//! without the `Engine` (which lives in the `mda` crate). The in-process counterpart of
//! `EngineBuilder`: no Service Locator, no global state.

use std::path::{Path, PathBuf};

use mda_core::ports::ConfigStore;
use mda_vault::adapters::FsConfigStore;

use serde_json::Value;

use crate::client::{EngineClient, in_process::InProcessClient, logging::LoggingClient};
use crate::command::ExecutionContext;
use crate::executor::{Caller, FrontEnd, Policy};
use crate::services::Services;
use crate::session::{Session, SessionState, resolver::VaultResolver};
use crate::{OpError, Root, Source};

/// One session over the filesystem services, for tests. Pattern: Facade (test composition root).
/// Test support only: never wire a front-end through it (front-ends use `mda::engine::Engine`).
///
/// # Examples
///
/// ```
/// let fx = mda_ops::testing::Fixture::new(None);
/// assert_eq!(fx.call("nope", serde_json::json!({})).unwrap_err().code, "op.unknown");
/// ```
#[doc(hidden)]
pub struct Fixture {
    session: Session,
    services: Services,
}

impl Fixture {
    /// A fixture whose vault is `root` (`Source::Flag`), or no vault; no machine config.
    pub fn new(root: Option<Root>) -> Self {
        Self::build(Self::state_of(root), None)
    }

    fn state_of(root: Option<Root>) -> SessionState {
        match root {
            Some(root) => SessionState::ActiveVault {
                root,
                source: Source::Flag,
            },
            None => SessionState::NoVault,
        }
    }

    fn build(state: SessionState, config_dir: Option<PathBuf>) -> Self {
        Self {
            services: Services::fs(config_dir.clone()),
            session: Session::new(state, config_dir),
        }
    }

    /// The same fixture with a machine config dir.
    ///
    /// # Examples
    ///
    /// ```
    /// let fx = mda_ops::testing::Fixture::new(None).with_config_dir(std::env::temp_dir());
    /// assert!(fx.session().config_dir().is_some());
    /// ```
    pub fn with_config_dir(self, dir: PathBuf) -> Self {
        let state = self.session.state().clone();
        Self::build(state, Some(dir))
    }

    /// A fixture resolved as startup does: `--vault` `flag` > the machine file's default > none.
    /// An invalid `flag` is the error; a stale default is an `UnavailableVault` session.
    pub fn resolve(flag: Option<&Path>, config_dir: Option<PathBuf>) -> Result<Self, OpError> {
        let store = config_dir.clone().map(FsConfigStore::machine);
        let session = VaultResolver::default().resolve(
            flag,
            store.as_ref().map(|s| s as &dyn ConfigStore),
            config_dir.clone(),
        )?;
        Ok(Self {
            services: Services::fs(config_dir),
            session,
        })
    }

    /// The session.
    pub fn session(&self) -> &Session {
        &self.session
    }

    /// Run `f` with the execution context of this fixture.
    pub fn with<R>(&self, f: impl FnOnce(&ExecutionContext<'_>) -> R) -> R {
        f(&ExecutionContext {
            session: &self.session,
            services: &self.services,
        })
    }

    /// The client stack every front-end uses, for `caller`.
    pub fn client(&self, caller: Caller) -> LoggingClient<'_> {
        LoggingClient::new(Box::new(InProcessClient::new(
            &self.session,
            &self.services,
            caller,
        )))
    }

    /// An in-process client guarded by `policy` (no logging decorator).
    pub fn client_with_policy(
        &self,
        caller: Caller,
        policy: Box<dyn Policy>,
    ) -> InProcessClient<'_> {
        InProcessClient::with_policy(&self.session, &self.services, caller, policy)
    }

    /// The client stack of `mda serve` (writes allowed).
    pub fn serve_client(&self) -> LoggingClient<'_> {
        self.client(Caller {
            front: FrontEnd::Serve,
            allow_write: true,
        })
    }

    /// One op call as the CLI would make it (writes allowed).
    pub fn call(&self, name: &str, params: Value) -> Result<Value, OpError> {
        self.client(Caller {
            front: FrontEnd::Cli,
            allow_write: true,
        })
        .call(name, params)
    }
}
