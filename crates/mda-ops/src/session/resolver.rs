//! The vault resolver (W4b): `--vault` > a valid stored default > none, as a chain of steps.

use std::path::{Path, PathBuf};

use mda_core::ports::{ConfigScope, ConfigStore};
use mda_vault::config::{MACHINE_FILE, MachineConfig};

use crate::error::shown;
use crate::session::{Session, SessionState};
use crate::vault::open_vault;
use crate::{OpError, Source, error};

/// One link of the resolution chain: `Some` decides, `None` passes on. Pattern: Chain of
/// Responsibility (handler).
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_ops::session::resolver::ResolveStep) {}
/// ```
pub trait ResolveStep {
    /// Decide the session from the `--vault` flag and the machine config (`config_dir` names its
    /// file in errors), or pass.
    fn step(
        &self,
        flag: Option<&Path>,
        cfg: Option<&dyn ConfigStore>,
        config_dir: Option<&Path>,
    ) -> Option<Result<SessionState, OpError>>;
}

/// `--vault`: one process, never persisted; invalid is fatal. Pattern: Chain of Responsibility
/// (concrete handler).
///
/// # Examples
///
/// ```
/// let _s = mda_ops::session::resolver::FlagStep;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct FlagStep;

/// The machine file's default; stale or corrupt defers the error. Pattern: Chain of Responsibility
/// (concrete handler).
///
/// # Examples
///
/// ```
/// let _s = mda_ops::session::resolver::DefaultStep;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct DefaultStep;

impl ResolveStep for FlagStep {
    fn step(
        &self,
        flag: Option<&Path>,
        _cfg: Option<&dyn ConfigStore>,
        _config_dir: Option<&Path>,
    ) -> Option<Result<SessionState, OpError>> {
        let path = flag?;
        Some(open_vault(path).map(|root| SessionState::ActiveVault {
            root,
            source: Source::Flag,
        }))
    }
}

impl ResolveStep for DefaultStep {
    fn step(
        &self,
        flag: Option<&Path>,
        cfg: Option<&dyn ConfigStore>,
        config_dir: Option<&Path>,
    ) -> Option<Result<SessionState, OpError>> {
        if flag.is_some() {
            return None; // `--vault` never reads the machine file
        }
        let (cfg, dir) = (cfg?, config_dir?);
        // A broken machine file is deferred, never fatal and never rewritten (V-3).
        let deferred = |e: OpError| Some(Ok(SessionState::UnavailableVault(e)));
        let bytes = match cfg.read(ConfigScope::Machine) {
            Ok(Some((b, _))) => b,
            Ok(None) => return None,
            Err(e) => return deferred(e.into()),
        };
        let parsed = match MachineConfig::parse(&bytes, &dir.join(MACHINE_FILE)) {
            Ok(c) => c,
            Err(e) => return deferred(e.into()),
        };
        // Plain form (D-33): the same `shown` the old reader applied to `default`.
        let d = shown(Path::new(&parsed.default?));
        Some(Ok(match open_vault(Path::new(&d)) {
            Ok(root) => SessionState::ActiveVault {
                root,
                source: Source::Default,
            },
            Err(_) => SessionState::UnavailableVault(
                OpError::new(error::VAULT_UNAVAILABLE).with("path", d),
            ),
        }))
    }
}

/// Runs the steps in order; the first that decides wins, none is `NoVault`. Pattern: Chain of
/// Responsibility (client).
///
/// # Examples
///
/// ```
/// use mda_ops::session::{SessionState, resolver::VaultResolver};
/// let s = VaultResolver::default().resolve(None, None, None).unwrap();
/// assert!(matches!(*s.state(), SessionState::NoVault));
/// ```
pub struct VaultResolver {
    steps: Vec<Box<dyn ResolveStep>>,
}

impl VaultResolver {
    /// A chain of `steps`, tried in order.
    pub fn new(steps: Vec<Box<dyn ResolveStep>>) -> Self {
        Self { steps }
    }

    /// Resolve the session: an invalid `--vault` is `Err` (fatal); a stale or corrupt default is
    /// an `UnavailableVault` state, never an error. `config_dir` is always kept.
    pub fn resolve(
        &self,
        flag: Option<&Path>,
        cfg: Option<&dyn ConfigStore>,
        config_dir: Option<PathBuf>,
    ) -> Result<Session, OpError> {
        let mut state = SessionState::NoVault;
        for step in &self.steps {
            if let Some(decided) = step.step(flag, cfg, config_dir.as_deref()) {
                state = decided?;
                break;
            }
        }
        Ok(Session::new(state, config_dir))
    }
}

impl Default for VaultResolver {
    fn default() -> Self {
        Self::new(vec![Box::new(FlagStep), Box::new(DefaultStep)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Ctx, vault};
    use mda_vault::adapters::FsConfigStore;

    struct Dirs {
        base: PathBuf,
        cfg: PathBuf,
        vault: PathBuf,
    }

    impl Drop for Dirs {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.base);
        }
    }

    fn dirs() -> Dirs {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let base = std::env::temp_dir().join(format!("mda-resolver-{}-{n}", std::process::id()));
        let (cfg, vault) = (base.join("cfg"), base.join("v"));
        std::fs::create_dir_all(vault.join(".obsidian")).unwrap();
        std::fs::create_dir_all(&cfg).unwrap();
        Dirs { base, cfg, vault }
    }

    fn seed(d: &Dirs, toml: &str) {
        std::fs::write(d.cfg.join("config.toml"), toml).unwrap();
    }

    fn new_state(d: &Dirs, flag: Option<&Path>) -> Result<String, String> {
        let store = FsConfigStore::machine(d.cfg.clone());
        let s = VaultResolver::default().resolve(flag, Some(&store), Some(d.cfg.clone()));
        s.map(|s| format!("{:?}", s.state()))
            .map_err(|e| format!("{e:?}"))
    }

    fn old_state(d: &Dirs, flag: Option<&Path>) -> Result<String, String> {
        vault::resolve(flag, Some(d.cfg.clone()))
            .map(|c: Ctx| format!("{:?}", Session::from_ctx(&c).state()))
            .map_err(|e| format!("{e:?}"))
    }

    #[test]
    fn stale_default_is_unavailable_with_ctx_error() {
        let d = dirs();
        let gone = d.cfg.join("deleted");
        seed(
            &d,
            &format!(
                "default = {:?}\nvaults = [{:?}]\n",
                gone.display().to_string(),
                gone.display().to_string()
            ),
        );
        let store = FsConfigStore::machine(d.cfg.clone());
        let s = VaultResolver::default()
            .resolve(None, Some(&store), Some(d.cfg.clone()))
            .unwrap();
        let ctx = vault::resolve(None, Some(d.cfg.clone())).unwrap();
        let want = ctx.default_error.borrow().clone().unwrap();
        match &*s.state() {
            SessionState::UnavailableVault(e) => {
                assert_eq!(e.code, want.code);
                assert_eq!(e.params, want.params);
            }
            other => panic!("expected UnavailableVault, got {other:?}"),
        }
    }

    #[test]
    fn valid_flag_is_active_flag() {
        let d = dirs();
        let s = VaultResolver::default()
            .resolve(Some(&d.vault), None, None)
            .unwrap();
        assert!(matches!(
            &*s.state(),
            SessionState::ActiveVault {
                source: Source::Flag,
                ..
            }
        ));
    }

    #[test]
    fn equivalent_to_ctx_resolve() {
        let d = dirs();
        let bad = d.cfg.join("nope");
        let v = d.vault.display().to_string();
        let cases: Vec<(&str, Option<&Path>, Option<String>)> = vec![
            ("flag valid", Some(&d.vault), None),
            ("flag invalid", Some(&bad), None),
            (
                "default valid",
                None,
                Some(format!("default = {v:?}\nvaults = [{v:?}]\n")),
            ),
            (
                "default stale",
                None,
                Some(format!("default = {:?}\n", bad.display().to_string())),
            ),
            ("config corrupt", None, Some("vaults = [".into())),
            ("nothing", None, None),
        ];
        for (name, flag, toml) in cases {
            let _ = std::fs::remove_file(d.cfg.join("config.toml"));
            if let Some(t) = toml {
                seed(&d, &t);
            }
            assert_eq!(new_state(&d, flag), old_state(&d, flag), "{name}");
        }
    }

    #[test]
    fn corrupt_machine_file_keeps_bytes_and_resolves_ok() {
        let d = dirs();
        seed(&d, "vaults = [");
        let r = new_state(&d, None);
        assert!(r.unwrap().contains("UnavailableVault"));
        assert_eq!(
            std::fs::read(d.cfg.join("config.toml")).unwrap(),
            b"vaults = ["
        );
    }
}
