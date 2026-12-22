//! The wire shapes of the vault and config ops (requests and responses; plain data).

use mda_core::ports::DirState;

use crate::{ArtifactType, OpError, Source};

/// `vault.inspect` request: an absolute folder path.
///
/// Pattern: DTO (request).
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct InspectRequest {
    pub path: String,
}

/// One type directory of an inspected folder.
///
/// Pattern: DTO (response row).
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
///
/// Pattern: DTO (response).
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
///
/// Pattern: DTO (request).
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SelectRequest {
    pub path: String,
    #[serde(default = "yes")]
    pub create_defaults: bool,
}

/// `vault.select` response: the canonical vault path and the type dirs created.
///
/// Pattern: DTO (response).
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectResponse {
    pub path: String,
    pub created: Vec<String>,
}

/// `vault.list` request (no fields).
///
/// Pattern: DTO (request).
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ListRequest {}

/// One known vault and whether it still validates.
///
/// Pattern: DTO (response row).
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KnownVault {
    pub path: String,
    pub available: bool,
}

/// `vault.list` response.
///
/// Pattern: DTO (response).
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    pub vaults: Vec<KnownVault>,
}

/// `vault.use` request: a known vault's path.
///
/// Pattern: DTO (request).
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct UseRequest {
    pub path: String,
}

/// `vault.use` response: the canonical path now in use.
///
/// Pattern: DTO (response).
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UseResponse {
    pub path: String,
}

/// `config.get` request (no fields).
///
/// Pattern: DTO (request).
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ConfigGetRequest {}

/// `config.get` response: session state only (no I/O).
///
/// Pattern: DTO (response).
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
