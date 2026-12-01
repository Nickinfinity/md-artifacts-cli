//! `vault.inspect` / `vault.select` / `vault.list` / `vault.use`, `config.get`, and the session
//! resolver every front-end starts from (spec §12.1, plan §3.7 V-2…V-4, V-9, V-10). Ports
//! `vault.service.ts` (validate, detect dirs) and the settings panel's folder selection.

use std::path::{Path, PathBuf};

use mda_core::ports::ConfigStore;
use mda_core::registry::TYPES;
use mda_vault::adapters::FsConfigStore;
use mda_vault::config::{MACHINE_FILE, MAX_VAULTS, MachineConfig, write_machine};
use mda_vault::{DirState, create_type_dir, dir_state, validate_vault};

use crate::error::{shown, vault_error};
use crate::location::resolver::LocationResolver;
use crate::{ArtifactType, Ctx, OpError, Root, Source, error};

use crate::command::{ExecutionContext, OpClass, OpMeta, OpRun, respond};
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

/// `vault.inspect` request: an absolute folder path.
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct InspectRequest {
    pub path: String,
}

/// One type directory of an inspected folder.
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirRow {
    #[serde(rename = "type")]
    pub artifact_type: ArtifactType,
    pub dir: &'static str,
    pub state: DirState,
}

/// `vault.inspect` response: the canonical path, whether it is a vault, every type dir's state,
/// and the default-enabled types whose dir is missing.
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InspectResponse {
    pub path: String,
    pub is_obsidian_vault: bool,
    pub dirs: Vec<DirRow>,
    pub missing_defaults: Vec<ArtifactType>,
}

fn yes() -> bool {
    true
}

/// `vault.select` request: `createDefaults` (default `true`) creates missing default type dirs.
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SelectRequest {
    pub path: String,
    #[serde(default = "yes")]
    pub create_defaults: bool,
}

/// `vault.select` response: the canonical vault path and the type dirs created.
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectResponse {
    pub path: String,
    pub created: Vec<String>,
}

/// `vault.list` request (no fields).
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ListRequest {}

/// One known vault and whether it still validates.
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KnownVault {
    pub path: String,
    pub available: bool,
}

/// `vault.list` response.
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    pub vaults: Vec<KnownVault>,
}

/// `vault.use` request: a known vault's path.
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct UseRequest {
    pub path: String,
}

/// `vault.use` response: the canonical path now in use.
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UseResponse {
    pub path: String,
}

/// `config.get` request (no fields).
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ConfigGetRequest {}

/// `config.get` response: session state only (no I/O).
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigGetResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vault: Option<String>,
    pub source: Source,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config_dir: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_error: Option<OpError>,
}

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

/// Make `canon` the default (adding it when new) and write the machine file: the only config
/// write in this module, hash-checked by `write_machine`.
fn persist_default(dir: &Path, mut cfg: MachineConfig, canon: String) -> Result<(), OpError> {
    if !cfg.vaults.contains(&canon) {
        cfg.vaults.push(canon.clone());
    }
    cfg.default = Some(canon);
    Ok(write_machine(dir, &cfg)?)
}

/// Switch the session to `root`. The old root is swapped out in one statement: no `borrow()` is
/// alive here (a double borrow would panic the second time a session selects).
fn switch(ctx: &Ctx, root: Root) {
    ctx.root.replace(Some(root));
    ctx.source.set(Source::Default);
    ctx.default_error.take();
}

/// Create every default-enabled type dir that is not already a directory (a blocked one errors).
fn create_defaults(root: &Root) -> Result<Vec<String>, OpError> {
    let mut created = Vec::new();
    for t in TYPES.iter().filter(|t| t.default_enabled) {
        if dir_state(root, t.dir) != DirState::Present
            && create_type_dir(root, t.dir).map_err(|e| vault_error(e, root))?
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
    Ok(validate_vault(path)?)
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
    let ctx = cx.ctx;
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
        create_defaults(&root)?
    } else {
        Vec::new()
    };
    persist_default(&dir, cfg, path.clone())?;
    switch(ctx, root);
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
            available: validate_vault(Path::new(&path)).is_ok(),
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
    let ctx = cx.ctx;
    let root = open_vault(Path::new(&req.path))?;
    let (dir, cfg) = machine(cx)?;
    let path = canon(&root);
    if !cfg.vaults.contains(&path) {
        return Err(OpError::new(error::VAULT_UNKNOWN).with("path", req.path));
    }
    persist_default(&dir, cfg, path.clone())?;
    switch(ctx, root);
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
    let ctx = cx.ctx;
    let _ = req;
    Ok(ConfigGetResponse {
        vault: ctx.root.borrow().as_ref().map(canon),
        source: ctx.source.get(),
        config_dir: ctx.config_dir.as_ref().map(|d| shown(d)),
        default_error: ctx.default_error.borrow().clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
