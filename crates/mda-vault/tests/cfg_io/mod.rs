//! Test helpers: the config files through `FsConfigStore` + `parse` / `to_bytes` (the production
//! path in `mda-ops`; the old free read/write fns of `config.rs` are gone).
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)] // each test file uses a subset

use std::path::Path;

use mda_core::hash::ContentHash;
use mda_core::ports::{ConfigScope, ConfigStore};
use mda_vault::adapters::FsConfigStore;
use mda_vault::config::{MACHINE_FILE, MachineConfig, VAULT_FILE, VaultConfig};
use mda_vault::{Root, VaultError};

pub fn read_machine(dir: &Path) -> Result<MachineConfig, VaultError> {
    match FsConfigStore::machine(dir.to_path_buf()).read(ConfigScope::Machine)? {
        None => Ok(MachineConfig::default()),
        Some((bytes, _)) => MachineConfig::parse(&bytes, &dir.join(MACHINE_FILE)),
    }
}

pub fn write_machine(dir: &Path, cfg: &MachineConfig) -> Result<(), VaultError> {
    let text = cfg.to_bytes(&dir.join(MACHINE_FILE))?;
    FsConfigStore::machine(dir.to_path_buf()).write(
        ConfigScope::Machine,
        &text,
        cfg.hash.as_deref().map(ContentHash::from_hex).as_ref(),
    )
}

pub fn read_vault_config(root: &Root) -> Result<VaultConfig, VaultError> {
    match FsConfigStore::vault(root.clone()).read(ConfigScope::Vault)? {
        None => Ok(VaultConfig::default()),
        Some((bytes, _)) => VaultConfig::parse(&bytes, &root.path().join(VAULT_FILE)),
    }
}

pub fn write_vault_config(root: &Root, cfg: &VaultConfig) -> Result<(), VaultError> {
    let text = cfg.to_bytes(&root.path().join(VAULT_FILE))?;
    FsConfigStore::vault(root.clone()).write(
        ConfigScope::Vault,
        &text,
        cfg.hash.as_deref().map(ContentHash::from_hex).as_ref(),
    )
}
