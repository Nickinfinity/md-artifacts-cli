//! `vault.inspect` / `vault.select` / `vault.list` / `vault.use`, `config.get`, and the session
//! resolver every front-end starts from (spec §12.1, plan §3.7 V-2…V-4, V-9, V-10). Ports
//! `vault.service.ts` (validate, detect dirs) and the settings panel's folder selection.

use std::path::{Path, PathBuf};

use mda_core::hash::ContentHash;
use mda_core::ports::{ConfigScope, ConfigStore, DirState};
use mda_core::registry::TYPES;
use mda_vault::adapters::FsConfigStore;
use mda_vault::adapters::VaultCheck;
use mda_vault::config::{MACHINE_FILE, MAX_VAULTS, MachineConfig};

use crate::error::shown;
use crate::location::resolver::LocationResolver;
use crate::{Ctx, OpError, Root, Source, error};

use crate::command::{ExecutionContext, OpClass, OpMeta, OpRun, respond};
use crate::session::SessionState;
use crate::session::inspector::VaultInspector;

impl OpMeta for ConfigGetRequest {
    const NAME: &'static str = "config.get";
    const CLASS: OpClass = OpClass::Read;
}

impl OpRun for ConfigGetRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<serde_json::Value, OpError> {
        respond(get(cx, *self))
    }
}

impl OpMeta for InspectRequest {
    const NAME: &'static str = "vault.inspect";
    const CLASS: OpClass = OpClass::Read;
}

impl OpRun for InspectRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<serde_json::Value, OpError> {
        respond(inspect(cx, *self))
    }
}

impl OpMeta for ListRequest {
    const NAME: &'static str = "vault.list";
    const CLASS: OpClass = OpClass::Read;
}

impl OpRun for ListRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<serde_json::Value, OpError> {
        respond(list(cx, *self))
    }
}

impl OpMeta for SelectRequest {
    const NAME: &'static str = "vault.select";
    const CLASS: OpClass = OpClass::Config;
}

impl OpRun for SelectRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<serde_json::Value, OpError> {
        respond(select(cx, *self))
    }
}

impl OpMeta for UseRequest {
    const NAME: &'static str = "vault.use";
    const CLASS: OpClass = OpClass::Config;
}

impl OpRun for UseRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<serde_json::Value, OpError> {
        respond(use_vault(cx, *self))
    }
}

pub use mda_vault::config::config_dir;

mod messages;
pub use messages::*;

/// Build the session context: `--vault` (fatal if invalid; machine file not read) > a valid stored
/// default > none. A stale or corrupt default never fails: it becomes `default_error` (V-3).
/// `config_dir` is always kept.
///
/// # Examples
///
/// ```
/// let ctx = mda_ops::vault::resolve(None, None).unwrap();
/// assert!(ctx.root.borrow().is_none());
/// ```
pub fn resolve(flag: Option<&Path>, config_dir: Option<PathBuf>) -> Result<Ctx, OpError> {
    let ctx = Ctx::new(flag.map(open_vault).transpose()?);
    let ctx = match config_dir {
        Some(d) => ctx.with_config_dir(d),
        None => ctx,
    };
    if flag.is_none() {
        load_default(&ctx);
    }
    Ok(ctx)
}

/// Adopt the stored default, or record why not (V-3): never fails the process, never writes.
fn load_default(ctx: &Ctx) {
    let Some(dir) = &ctx.config_dir else { return };
    let cfg = match read_plain(dir) {
        Ok(c) => c,
        Err(e) => {
            ctx.default_error.replace(Some(e));
            return;
        }
    };
    let Some(d) = cfg.default else { return };
    match open_vault(Path::new(&d)) {
        Ok(root) => switch(ctx, root),
        Err(_) => {
            ctx.default_error
                .replace(Some(OpError::new(error::VAULT_UNAVAILABLE).with("path", d)));
        }
    }
}

pub(crate) fn not_absolute() -> OpError {
    OpError::new(error::OP_BAD_REQUEST).with("reason", "path must be absolute")
}

fn canon(r: &Root) -> String {
    // ponytail: lossy on non-UTF-8 paths (a mangled stored path then fails to open as
    // `path.not_found`); refuse such vaults with `op.bad_request` if one ever appears.
    shown(r.path())
}

/// The machine file with every stored path in plain form (D-33), duplicates dropped: an old
/// `\\?\C:\v` entry then equals `canon()`, and no `\\?\` reaches a client. The hash is the file's,
/// so the next write (which stores the plain form) is still conflict-checked.
pub(crate) fn read_plain(dir: &Path) -> Result<MachineConfig, OpError> {
    read_via(&FsConfigStore::machine(dir.to_path_buf()), dir)
}

/// The machine file via the one reader (`LocationResolver::read_machine`), then plain form.
fn read_via(store: &dyn ConfigStore, dir: &Path) -> Result<MachineConfig, OpError> {
    Ok(plainify(LocationResolver::read_machine(
        Some(store),
        Some(dir),
    )?))
}

/// `read_plain`'s pure part: plain form on `default` and `vaults`, first occurrence wins.
fn plainify(mut cfg: MachineConfig) -> MachineConfig {
    let plain = |s: &str| shown(Path::new(s));
    cfg.default = cfg.default.as_deref().map(plain);
    let mut seen = std::collections::HashSet::new();
    cfg.vaults = cfg
        .vaults
        .iter()
        .map(|v| plain(v))
        .filter(|v| seen.insert(v.clone()))
        .collect();
    cfg
}

/// The machine config dir and its parsed file; no dir at all is `config.invalid` with `path: ""`.
pub(crate) fn machine(cx: &ExecutionContext<'_>) -> Result<(PathBuf, MachineConfig), OpError> {
    let no_dir = || OpError::new(error::CONFIG_INVALID).with("path", "");
    let dir = cx.session.config_dir().ok_or_else(no_dir)?.to_path_buf();
    let store = cx.services.machine.as_deref().ok_or_else(no_dir)?;
    let cfg = read_via(store, &dir)?;
    Ok((dir, cfg))
}

/// Make `canon` the default (adding it when new) and write the machine file.
fn persist_default(
    cx: &ExecutionContext<'_>,
    dir: &Path,
    mut cfg: MachineConfig,
    canon: String,
) -> Result<(), OpError> {
    if !cfg.vaults.contains(&canon) {
        cfg.vaults.push(canon.clone());
    }
    cfg.default = Some(canon);
    write_machine_file(cx, dir, &cfg)
}

/// THE machine-file write of the ops (`vault.select|use`, `types.set_location`, `types.move.apply`):
/// the serialized config through the services' `ConfigStore`, hash-checked with the hash `cfg` was
/// read with (`file.conflict` on a race; a corrupt file never got here, `machine` refused it).
pub(crate) fn write_machine_file(
    cx: &ExecutionContext<'_>,
    dir: &Path,
    cfg: &MachineConfig,
) -> Result<(), OpError> {
    let errors = &cx.services.errors;
    let store = cx
        .services
        .machine
        .as_deref()
        .ok_or_else(|| OpError::new(error::CONFIG_INVALID).with("path", ""))?;
    let bytes = cfg
        .to_bytes(&dir.join(MACHINE_FILE))
        .map_err(|e| errors.rootless(e))?;
    store
        .write(
            ConfigScope::Machine,
            &bytes,
            cfg.hash.as_deref().map(ContentHash::from_hex).as_ref(),
        )
        .map_err(|e| errors.rootless(e))
}

/// Switch the session to `root`. The old root is swapped out in one statement: no `borrow()` is
/// alive here (a double borrow would panic the second time a session selects).
fn switch(ctx: &Ctx, root: Root) {
    ctx.root.replace(Some(root));
    ctx.source.set(Source::Default);
    ctx.default_error.take();
}

/// Switch the session to `root` (the D-36 bridge writes it back to `Ctx`, clearing a deferred
/// default error as `switch` does).
fn switch_session(cx: &ExecutionContext<'_>, root: Root) {
    cx.session.set(SessionState::ActiveVault {
        root,
        source: Source::Default,
    });
}

/// Create every default-enabled type dir that is not already a directory (a blocked one errors).
fn create_defaults(cx: &ExecutionContext<'_>, root: &Root) -> Result<Vec<String>, OpError> {
    let store = cx.services.stores.store(root);
    let mut created = Vec::new();
    for t in TYPES.iter().filter(|t| t.default_enabled) {
        if store.dir_state(Path::new(t.dir)) != DirState::Present
            && crate::types::create_type_dir(cx, root, t.dir)?
        {
            created.push(t.dir.to_owned());
        }
    }
    Ok(created)
}

/// Open a vault the client named: absolute (`op.bad_request`), then spec §12.1 validation.
///
/// # Examples
///
/// ```
/// let missing = std::env::temp_dir().join("mda-nonexistent-doc"); // absolute on every OS
/// let e = mda_ops::vault::open_vault(&missing).unwrap_err();
/// assert_eq!(e.code, "path.not_found");
/// ```
pub fn open_vault(path: &Path) -> Result<Root, OpError> {
    if !path.is_absolute() {
        return Err(not_absolute());
    }
    Ok(VaultCheck::validate(path)?)
}

/// `vault.inspect`: read-only report on a folder.
///
/// # Examples
///
/// ```
/// use mda_ops::{Ctx, vault::{inspect, InspectRequest}};
/// let r = mda_ops::command::with_ctx(&Ctx::new(None), |cx| inspect(cx, InspectRequest { path: "/nonexistent-mda-doc".into() }));
/// assert!(r.is_err());
/// ```
pub fn inspect(
    _cx: &ExecutionContext<'_>,
    req: InspectRequest,
) -> Result<InspectResponse, OpError> {
    VaultInspector.inspect(Path::new(&req.path))
}

/// `vault.select`: validate, create default dirs, remember, make default, switch the session.
///
/// # Examples
///
/// ```
/// use mda_ops::{Ctx, vault::{select, SelectRequest}};
/// let r = mda_ops::command::with_ctx(&Ctx::new(None), |cx| select(cx, SelectRequest { path: "/nonexistent-mda-doc".into(), create_defaults: true }));
/// assert!(r.is_err());
/// ```
pub fn select(cx: &ExecutionContext<'_>, req: SelectRequest) -> Result<SelectResponse, OpError> {
    let root = open_vault(Path::new(&req.path))?;
    let (dir, cfg) = machine(cx)?;
    let path = canon(&root);
    // Refuse before any dir is created: a full or corrupt machine file must leave the vault alone.
    if cfg.vaults.len() >= MAX_VAULTS && !cfg.vaults.contains(&path) {
        return Err(
            OpError::new(error::CONFIG_INVALID).with("path", shown(&dir.join(MACHINE_FILE)))
        );
    }
    let created = if req.create_defaults {
        create_defaults(cx, &root)?
    } else {
        Vec::new()
    };
    persist_default(cx, &dir, cfg, path.clone())?;
    switch_session(cx, root);
    Ok(SelectResponse { path, created })
}

/// `vault.list`: known vaults and the default.
///
/// # Examples
///
/// ```
/// use mda_ops::{Ctx, vault::{list, ListRequest}};
/// let r = mda_ops::command::with_ctx(&Ctx::new(None), |cx| list(cx, ListRequest {}));
/// assert!(r.is_err());
/// ```
pub fn list(cx: &ExecutionContext<'_>, _req: ListRequest) -> Result<ListResponse, OpError> {
    let (_, cfg) = machine(cx)?;
    let vaults = cfg
        .vaults
        .into_iter()
        .map(|path| KnownVault {
            available: VaultCheck::validate(Path::new(&path)).is_ok(),
            path,
        })
        .collect();
    Ok(ListResponse {
        default: cfg.default,
        vaults,
    })
}

/// `vault.use`: make a known vault the default and switch the session.
///
/// # Examples
///
/// ```
/// use mda_ops::{Ctx, vault::{use_vault, UseRequest}};
/// let r = mda_ops::command::with_ctx(&Ctx::new(None), |cx| use_vault(cx, UseRequest { path: "/nonexistent-mda-doc".into() }));
/// assert!(r.is_err());
/// ```
pub fn use_vault(cx: &ExecutionContext<'_>, req: UseRequest) -> Result<UseResponse, OpError> {
    let root = open_vault(Path::new(&req.path))?;
    let (dir, cfg) = machine(cx)?;
    let path = canon(&root);
    if !cfg.vaults.contains(&path) {
        return Err(OpError::new(error::VAULT_UNKNOWN).with("path", req.path));
    }
    persist_default(cx, &dir, cfg, path.clone())?;
    switch_session(cx, root);
    Ok(UseResponse { path })
}

/// `config.get`: the session vault, its source, the config dir, the deferred default error.
///
/// # Examples
///
/// ```
/// use mda_ops::{Ctx, vault::{get, ConfigGetRequest}};
/// let _ = mda_ops::command::with_ctx(&Ctx::new(None), |cx| get(cx, ConfigGetRequest {}));
/// ```
pub fn get(cx: &ExecutionContext<'_>, req: ConfigGetRequest) -> Result<ConfigGetResponse, OpError> {
    let ConfigGetRequest {} = req;
    let (vault, source, default_error) = match &*cx.session.state() {
        SessionState::ActiveVault { root, source } => (Some(canon(root)), *source, None),
        SessionState::UnavailableVault(e) => (None, Source::None, Some(e.clone())),
        SessionState::NoVault => (None, Source::None, None),
    };
    Ok(ConfigGetResponse {
        vault,
        source,
        config_dir: cx.session.config_dir().map(shown),
        default_error,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ArtifactType;

    #[test]
    fn stored_verbatim_paths_become_plain_and_dedupe() {
        let cfg = MachineConfig {
            default: Some(r"\\?\C:\v".into()),
            vaults: vec![r"\\?\C:\v".into(), r"C:\v".into(), r"\\?\C:\v.".into()],
            ..Default::default()
        };
        let p = plainify(cfg);
        assert_eq!(p.default.as_deref(), Some(r"C:\v"));
        // the verbatim-only name keeps its prefix (stripping would name a different directory)
        assert_eq!(p.vaults, vec![r"C:\v".to_owned(), r"\\?\C:\v.".to_owned()]);
    }

    #[test]
    fn machine_reads_the_services_config_store_not_the_disk() {
        use std::rc::Rc;

        use mda_core::ports::memory::MemoryConfigStore;
        use mda_core::ports::{ConfigScope, ConfigStore};

        use crate::services::{Services, memory::MemoryStoreFactory};
        use crate::session::{Session, SessionState};

        let cfg = Rc::new(MemoryConfigStore::default());
        cfg.write(ConfigScope::Machine, b"vaults = [\"/x\"]\n", None)
            .unwrap();
        let dir = PathBuf::from("/mda-no-such-config-dir");
        let services = Services::new(
            Box::new(MemoryStoreFactory::default()),
            Box::new(MemoryStoreFactory::default()),
            Some(Box::new(cfg)),
        );
        let session = Session::new(SessionState::NoVault, Some(dir.clone()));
        let ctx = Ctx::new(None);
        let cx = ExecutionContext {
            ctx: &ctx,
            session: &session,
            services: &services,
        };
        let (d, c) = machine(&cx).unwrap();
        assert_eq!((d, c.vaults), (dir, vec!["/x".to_owned()]));
    }

    /// A corrupt machine file is refused by `vault.select` and `types.set_location` and keeps its
    /// bytes (sink: the machine `ConfigStore`).
    #[test]
    fn corrupt_machine_file_is_never_overwritten() {
        use std::rc::Rc;

        use mda_core::ports::memory::MemoryConfigStore;
        use mda_core::ports::{ConfigScope, ConfigStore};

        use crate::services::{Services, memory::MemoryStoreFactory};
        use crate::session::{Session, SessionState};
        use crate::types::{SetLocationRequest, set_location};

        let base = std::env::temp_dir().join(format!("mda-corrupt-cfg-{}", std::process::id()));
        std::fs::create_dir_all(base.join(".obsidian")).unwrap();
        let cfg = Rc::new(MemoryConfigStore::default());
        cfg.write(ConfigScope::Machine, b"vaults = 1\n", None)
            .unwrap();
        let services = Services::new(
            Box::new(MemoryStoreFactory::default()),
            Box::new(MemoryStoreFactory::default()),
            Some(Box::new(Rc::clone(&cfg))),
        );
        let session = Session::new(
            SessionState::NoVault,
            Some(PathBuf::from("/mda-no-cfg-dir")),
        );
        let ctx = Ctx::new(None);
        let cx = ExecutionContext {
            ctx: &ctx,
            session: &session,
            services: &services,
        };
        let sel = SelectRequest {
            path: base.to_string_lossy().into_owned(),
            create_defaults: true,
        };
        assert_eq!(select(&cx, sel).unwrap_err().code, "config.invalid");
        let loc = SetLocationRequest {
            artifact_type: ArtifactType::Snippet,
            vault: None,
            dir: None,
            root: None,
        };
        assert_eq!(set_location(&cx, loc).unwrap_err().code, "config.invalid");
        let _ = std::fs::remove_dir_all(base);
        let (bytes, _) = cfg.read(ConfigScope::Machine).unwrap().unwrap();
        assert_eq!(bytes, b"vaults = 1\n");
        assert!(session.active_root().is_none());
    }
}
