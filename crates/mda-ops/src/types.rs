//! `types.list` / `types.set_enabled`: the artifact types of the session vault, enabled per
//! `<vault>/.mda/config.toml` else by directory existence (V-12). Enabling creates the directory;
//! disabling never deletes it (V-11). Ports the settings panel's type toggles minus the delete.

use mda_core::kinds::KindDescriptor;
use std::path::Path;

use mda_core::hash::ContentHash;
use mda_core::ports::{ConfigScope, DirState};
use mda_vault::Root;
use mda_vault::config::{VAULT_FILE, VaultConfig};

use crate::artifact::TreeError;
use crate::error::{ARTIFACT_BAD_PATH, CONFIG_LOCATION_CONFLICT, CONFIG_LOCATION_INVALID};
use crate::location::{
    LocationSpec, LocationView, check_location, persist_location, place_for, resolve,
};
use crate::vault::machine;
use crate::{ArtifactType, Format, KindRegistry, OpError};

use crate::command::{ExecutionContext, OpClass, OpMeta, OpRun, respond};

impl OpMeta for ListTypesRequest {
    const NAME: &'static str = "types.list";
    const CLASS: OpClass = OpClass::Read;
}

impl OpRun for ListTypesRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<serde_json::Value, OpError> {
        respond(list(cx, *self))
    }
}

impl OpMeta for SetEnabledRequest {
    const NAME: &'static str = "types.set_enabled";
    const CLASS: OpClass = OpClass::Config;
}

impl OpRun for SetEnabledRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<serde_json::Value, OpError> {
        respond(set_enabled(cx, *self))
    }
}

impl OpMeta for SetLocationRequest {
    const NAME: &'static str = "types.set_location";
    const CLASS: OpClass = OpClass::Config;
}

impl OpRun for SetLocationRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<serde_json::Value, OpError> {
        respond(set_location(cx, *self))
    }
}

/// `types.list` request (no fields).
///
/// Pattern: DTO (request).
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ListTypesRequest {}

/// One type in the session vault.
///
/// Pattern: DTO (response row).
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TypeRow {
    #[serde(rename = "type")]
    pub artifact_type: ArtifactType,
    pub dir: &'static str,
    /// `leetcode` for the exercise type; absent for the generic format (D-34).
    #[serde(skip_serializing_if = "Format::is_default")]
    pub format: Format,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dir_exists: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationView>,
    /// Set instead of the three fields above when this type's own location is unusable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<TreeError>,
}

/// `types.set_enabled` request: the exact type spelling and the new state.
///
/// Pattern: DTO (request).
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SetEnabledRequest {
    #[serde(rename = "type")]
    pub artifact_type: ArtifactType,
    pub enabled: bool,
}

/// `types.set_enabled` response: `created` when enabling made the directory.
///
/// Pattern: DTO (response).
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetEnabledResponse {
    #[serde(rename = "type")]
    pub artifact_type: ArtifactType,
    pub enabled: bool,
    pub created: bool,
}

/// `types.list`: every type in registry order.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, types::{list, ListTypesRequest}};
/// let e = Fixture::new(None).with(|cx| list(cx, ListTypesRequest {})).unwrap_err();
/// assert_eq!(e.code, "vault.not_selected");
/// ```
pub fn list(cx: &ExecutionContext<'_>, req: ListTypesRequest) -> Result<Vec<TypeRow>, OpError> {
    let ListTypesRequest {} = req;
    KindRegistry::all()
        .iter()
        .map(|k| row(cx, k.descriptor()))
        .collect()
}

/// `enabled` is the type's own vault file's say (D-6), else whether its directory exists (V-12);
/// a root location always exists. One `resolve` per type.
fn row(cx: &ExecutionContext<'_>, t: &KindDescriptor) -> Result<TypeRow, OpError> {
    // A broken location of one type is that row's error; everything else is op-level.
    let place = match resolve(cx, t.artifact_type) {
        Ok(p) => p,
        Err(e)
            if [
                CONFIG_LOCATION_CONFLICT,
                CONFIG_LOCATION_INVALID,
                ARTIFACT_BAD_PATH,
            ]
            .contains(&e.code) =>
        {
            return Ok(TypeRow {
                artifact_type: t.artifact_type,
                dir: t.dir,
                format: t.format,
                enabled: None,
                dir_exists: None,
                location: None,
                error: Some(TreeError { code: e.code }),
            });
        }
        Err(e) => return Err(e),
    };
    let root = &place.root;
    let cfg = read_vault_config(cx, root)?;
    let dir_exists = place.base.as_deref().is_none_or(|b| {
        cx.services.stores.store(root).dir_state(Path::new(b)) == DirState::Present
    });
    Ok(TypeRow {
        artifact_type: t.artifact_type,
        dir: t.dir,
        format: t.format,
        enabled: Some(cfg.enabled(t.artifact_type).unwrap_or(dir_exists)),
        dir_exists: Some(dir_exists),
        location: Some(LocationView::of(&place)),
        error: None,
    })
}

/// `types.set_enabled`: write the vault file; enable creates the directory first.
///
/// # Examples
///
/// ```
/// use mda_ops::{ArtifactType, testing::Fixture, types::{set_enabled, SetEnabledRequest}};
/// let req = SetEnabledRequest { artifact_type: ArtifactType::Command, enabled: true };
/// let e = Fixture::new(None).with(|cx| set_enabled(cx, req)).unwrap_err();
/// assert_eq!(e.code, "vault.not_selected");
/// ```
pub fn set_enabled(
    cx: &ExecutionContext<'_>,
    req: SetEnabledRequest,
) -> Result<SetEnabledResponse, OpError> {
    let place = resolve(cx, req.artifact_type)?;
    let root = &place.root;
    let err = |e| cx.services.errors.at_root(e, root);
    // Read first: a corrupt file refuses before any directory is made.
    let mut cfg = read_vault_config(cx, root)?;
    // Create before writing: a refused mkdir must not leave an enabled type with no directory.
    // Disable is a config write only; nothing here removes a path (V-11).
    let created = match (&place.base, req.enabled) {
        (Some(b), true) => create_type_dir(cx, root, b)?,
        _ => false,
    };
    cfg.set_enabled(req.artifact_type, req.enabled);
    write_vault_config(cx, root, &cfg).map_err(err)?;
    Ok(SetEnabledResponse {
        artifact_type: req.artifact_type,
        enabled: req.enabled,
        created,
    })
}

/// `types.set_location` request: the type and the fields of a `LocationSpec` (spelled out: serde
/// cannot combine `flatten` with `deny_unknown_fields`). No location field resets to the default.
///
/// Pattern: DTO (request).
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetLocationRequest {
    #[serde(rename = "type")]
    pub artifact_type: ArtifactType,
    pub vault: Option<String>,
    pub dir: Option<String>,
    pub root: Option<bool>,
}

/// `types.set_location` response: where the type now lives.
///
/// Pattern: DTO (response).
#[derive(Debug, serde::Serialize)]
pub struct SetLocationResponse {
    pub location: LocationView,
}

/// `types.set_location`: store (or reset) a type's location without moving files. Order: shape,
/// D-3 and vault checks, dir pin, create-only dir (only when the target vault enables the type,
/// D-17), then the one machine-file write; any refusal leaves the file untouched.
///
/// # Examples
///
/// ```
/// use mda_ops::{ArtifactType, testing::Fixture, types::{set_location, SetLocationRequest}};
/// let req = SetLocationRequest { artifact_type: ArtifactType::Snippet, vault: None, dir: None, root: None };
/// assert_eq!(Fixture::new(None).with(|cx| set_location(cx, req)).unwrap_err().code, "config.invalid");
/// ```
pub fn set_location(
    cx: &ExecutionContext<'_>,
    req: SetLocationRequest,
) -> Result<SetLocationResponse, OpError> {
    let t = req.artifact_type;
    let spec = LocationSpec {
        vault: req.vault,
        dir: req.dir,
        root: req.root,
    };
    let loc = spec.to_location(t)?;
    let (dir, cfg) = machine(cx)?;
    check_location(cx, &cfg, t, loc.as_ref())?;
    let place = place_for(cx, t, loc.as_ref())?;
    if let Some(b) = &place.base {
        let root = &place.root;
        if read_vault_config(cx, root)?.enabled(t) == Some(true) {
            create_type_dir(cx, root, b)?;
        }
    }
    persist_location(cx, &dir, cfg, t, loc)?;
    Ok(SetLocationResponse {
        location: LocationView::of(&place),
    })
}

/// The vault file of `root` through the services' `ConfigStore` (missing = empty), parsed and
/// validated by the config model; every failure is `at_root`.
pub(crate) fn read_vault_config(
    cx: &ExecutionContext<'_>,
    root: &Root,
) -> Result<VaultConfig, OpError> {
    let errors = &cx.services.errors;
    match cx.services.stores.config(root).read(ConfigScope::Vault) {
        Ok(None) => Ok(VaultConfig::default()),
        Ok(Some((bytes, _))) => VaultConfig::parse(&bytes, &root.path().join(VAULT_FILE))
            .map_err(|e| errors.at_root(e, root)),
        Err(e) => Err(errors.at_root(e, root)),
    }
}

/// Write the vault file through the `ConfigStore` (hash-checked with `cfg.hash`).
fn write_vault_config(
    cx: &ExecutionContext<'_>,
    root: &Root,
    cfg: &VaultConfig,
) -> Result<(), mda_core::ports::StoreError> {
    let bytes = cfg.to_bytes(&root.path().join(VAULT_FILE))?;
    cx.services.stores.config(root).write(
        ConfigScope::Vault,
        &bytes,
        cfg.hash.as_deref().map(ContentHash::from_hex).as_ref(),
    )
}

/// Create the type dir `dir` (one level, create-only) through the `PathProvisioner`; `true` when
/// it was created.
pub(crate) fn create_type_dir(
    cx: &ExecutionContext<'_>,
    root: &Root,
    dir: &str,
) -> Result<bool, OpError> {
    cx.services
        .stores
        .provisioner(root)
        .create_dir(Path::new(dir))
        .map_err(|e| cx.services.errors.at_root(e, root))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Root;
    use crate::services::{Services, StoreFactory, memory::MemoryStoreFactory};
    use crate::session::{Session, SessionState};
    use mda_core::ports::ConfigScope;

    /// `types.list` reads the vault file through the services' `ConfigStore`, not the disk.
    #[test]
    fn list_reads_the_services_vault_config() {
        let dir = std::env::temp_dir().join(format!("mda-types-unit-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let root = Root::new(&dir).unwrap();
        let factory = MemoryStoreFactory::default();
        factory
            .config(&root)
            .write(
                ConfigScope::Vault,
                b"[types.Snippet]\nenabled = true\n",
                None,
            )
            .unwrap();
        let services = Services::new(
            Box::new(factory),
            Box::new(MemoryStoreFactory::default()),
            None,
            crate::events::EventPublisher::standard(),
        );
        let session = Session::new(
            SessionState::ActiveVault {
                root,
                source: crate::Source::Flag,
            },
            None,
        );
        let cx = ExecutionContext {
            session: &session,
            services: &services,
        };
        let rows = list(&cx, ListTypesRequest {}).unwrap();
        let _ = std::fs::remove_dir_all(dir);
        // the dir `Snippets/` does not exist anywhere: only the config says enabled
        assert_eq!(rows[0].enabled, Some(true));
        assert_eq!(rows[0].dir_exists, Some(false));
    }
}
