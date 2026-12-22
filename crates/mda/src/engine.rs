//! The composition root (W4b): the one place that builds the engine's object graph — services,
//! session, client stack — for the CLI and `serve`. Declared by O4b.0; bodies T4.7.

use std::path::PathBuf;

use mda_ops::OpError;
use mda_ops::client::{EngineClient, in_process::InProcessClient, logging::LoggingClient};
use mda_ops::executor::{Caller, policy::AllowAll};
use mda_ops::services::Services;
use mda_ops::session::{Session, resolver::VaultResolver};

/// Builds an [`Engine`]: config dir and `--vault` in, everything wired by constructor injection.
/// Pattern: Builder.
///
/// # Examples
///
/// ```
/// let _b = mda::engine::EngineBuilder::default();
/// ```
#[derive(Debug, Default)]
pub struct EngineBuilder {
    /// The machine config dir (`None`: no machine config; never the OS dir unless passed).
    config_dir: Option<PathBuf>,
    /// `--vault`: one process, never persisted.
    vault: Option<PathBuf>,
}

impl EngineBuilder {
    /// Set the machine config dir (`None`: none).
    pub fn with_config_dir(mut self, dir: Option<PathBuf>) -> Self {
        self.config_dir = dir;
        self
    }

    /// Set `--vault` (absolute; an invalid one makes [`build`](Self::build) fail).
    pub fn with_vault(mut self, vault: PathBuf) -> Self {
        self.vault = Some(vault);
        self
    }

    /// Resolve the session and build the services. An invalid `--vault` is fatal; nothing is written.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_ops::client::EngineClient;
    /// use mda_ops::executor::{Caller, FrontEnd};
    /// let tmp = std::env::temp_dir().join("mda-engine-doctest-cfg");
    /// let vault = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/vault").into();
    /// let engine = mda::engine::EngineBuilder::default()
    ///     .with_config_dir(Some(tmp))
    ///     .with_vault(vault)
    ///     .build()
    ///     .unwrap();
    /// let caller = Caller { front: FrontEnd::Cli, allow_write: false };
    /// assert!(engine.client(caller).call("system.version", serde_json::Value::Null).is_ok());
    /// let _ = std::fs::remove_dir_all(std::env::temp_dir().join("mda-engine-doctest-cfg"));
    /// ```
    pub fn build(self) -> Result<Engine, OpError> {
        let services = Services::fs(self.config_dir.clone());
        let session = VaultResolver::default().resolve(
            self.vault.as_deref(),
            services.machine.as_deref(),
            self.config_dir,
        )?;
        Ok(Engine { session, services })
    }
}

/// The wired engine the front-ends talk to. Pattern: Composition Root (product).
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda::engine::Engine) {}
/// ```
pub struct Engine {
    session: Session,
    services: Services,
}

impl Engine {
    /// The client stack every front-end uses: `LoggingClient(InProcessClient)`.
    pub fn client(&self, caller: Caller) -> Box<dyn EngineClient + '_> {
        Box::new(LoggingClient::new(Box::new(InProcessClient::with_policy(
            &self.session,
            &self.services,
            caller,
            Box::new(AllowAll),
        ))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mda_ops::executor::FrontEnd;
    use serde_json::json;

    const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/vault");
    const CALLER: Caller = Caller {
        front: FrontEnd::Cli,
        allow_write: true,
    };

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("mda-engine-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn builds_a_working_client_on_the_fixture_vault() {
        let cfg = tmp("ok");
        let e = EngineBuilder::default()
            .with_config_dir(Some(cfg.clone()))
            .with_vault(FIXTURE.into())
            .build()
            .unwrap();
        let v = e
            .client(CALLER)
            .call("artifact.tree", json!({"type": "Snippet"}))
            .unwrap();
        assert!(v.to_string().contains("files"), "{v}");
        let _ = std::fs::remove_dir_all(cfg);
    }

    /// A stale stored default never aborts startup: the engine builds, and a vault-needing op
    /// answers `vault.unavailable` (the deferred error), not `vault.not_selected`.
    #[test]
    fn stale_default_defers_to_vault_unavailable() {
        let cfg = tmp("stale");
        let gone = cfg.join("gone").to_string_lossy().replace('\\', "/");
        let body = format!("default = \"{gone}\"\nvaults = [\"{gone}\"]\n");
        std::fs::write(cfg.join("config.toml"), &body).unwrap();
        let e = EngineBuilder::default()
            .with_config_dir(Some(cfg.clone()))
            .build()
            .unwrap();
        let err = e
            .client(CALLER)
            .call("artifact.tree", json!({"type": "Snippet"}))
            .unwrap_err();
        assert_eq!(err.code, "vault.unavailable");
        assert_eq!(
            std::fs::read_to_string(cfg.join("config.toml")).unwrap(),
            body
        );
        let _ = std::fs::remove_dir_all(cfg);
    }

    #[test]
    fn invalid_vault_is_fatal_and_writes_nothing() {
        let cfg = tmp("bad");
        let r = EngineBuilder::default()
            .with_config_dir(Some(cfg.clone()))
            .with_vault(cfg.join("missing"))
            .build();
        assert!(r.is_err());
        assert!(!cfg.join("config.toml").exists());
        let _ = std::fs::remove_dir_all(cfg);
    }
}
