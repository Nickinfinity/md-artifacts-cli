//! The services an op runs with (W4b): constructor-injected port factories, built once by the
//! composition root. Stores are made per root because the active vault switches (`vault.use`) and
//! a type's place can be another vault (D-31).

pub mod artifact;
pub mod delivery;
pub mod leetcode;
#[cfg(any(test, feature = "test-fakes"))]
pub mod memory;
pub mod prefill;
pub mod tree;
pub mod type_move;
pub mod variables;

use std::path::PathBuf;

use mda_core::ports::{ArtifactStore, ConfigStore, FileWriter, PathProvisioner, VaultWalk};
use mda_vault::adapters::{
    Containment, FsArtifactStore, FsConfigStore, FsFileWriter, FsPathProvisioner, FsVaultWalk,
};

use crate::Root;
use crate::error::ErrorTranslator;
use crate::events::EventPublisher;
use crate::services::artifact::ArtifactService;
use crate::services::delivery::DeliveryService;
use crate::services::leetcode::LeetCodeService;
use crate::services::variables::VariablesEditor;

/// Makes the vault-side adapters for a root. Pattern: Abstract Factory.
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_ops::services::StoreFactory) {}
/// ```
pub trait StoreFactory {
    /// The artifact store contained to `root`.
    fn store(&self, root: &Root) -> Box<dyn ArtifactStore>;
    /// A walker over `roots` (one budget per walk).
    fn walker(&self, roots: &[Root]) -> Box<dyn VaultWalk>;
    /// The vault-scope config store of `root` (follows `vault.use` / `select`).
    fn config(&self, root: &Root) -> Box<dyn ConfigStore>;
    /// The create-only folder maker contained to `root` (type dirs).
    fn provisioner(&self, root: &Root) -> Box<dyn PathProvisioner>;
}

/// Makes the writer for a client's workspace root, per request. Pattern: Factory Method.
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_ops::services::FileSinkFactory) {}
/// ```
pub trait FileSinkFactory {
    /// A writer contained to `workspace`.
    fn sink(&self, workspace: &Root) -> Box<dyn FileWriter>;
}

/// The filesystem stores. Pattern: Abstract Factory (concrete factory).
///
/// # Examples
///
/// ```
/// use mda_ops::services::{FsStoreFactory, StoreFactory};
/// let root = mda_ops::Root::new(&std::env::temp_dir()).unwrap();
/// let _store = FsStoreFactory.store(&root);
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct FsStoreFactory;

impl StoreFactory for FsStoreFactory {
    fn store(&self, root: &Root) -> Box<dyn ArtifactStore> {
        Box::new(FsArtifactStore::new(Containment::new(root.clone())))
    }

    fn walker(&self, roots: &[Root]) -> Box<dyn VaultWalk> {
        Box::new(FsVaultWalk::new(roots.to_vec()))
    }

    fn config(&self, root: &Root) -> Box<dyn ConfigStore> {
        Box::new(FsConfigStore::vault(root.clone()))
    }

    fn provisioner(&self, root: &Root) -> Box<dyn PathProvisioner> {
        Box::new(FsPathProvisioner::new(Containment::new(root.clone())))
    }
}

/// The filesystem workspace writer. Pattern: Factory Method (concrete creator).
///
/// # Examples
///
/// ```
/// use mda_ops::services::{FileSinkFactory, FsFileSinkFactory};
/// let ws = mda_ops::Root::new(&std::env::temp_dir()).unwrap();
/// let _sink = FsFileSinkFactory.sink(&ws);
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct FsFileSinkFactory;

impl FileSinkFactory for FsFileSinkFactory {
    fn sink(&self, workspace: &Root) -> Box<dyn FileWriter> {
        Box::new(FsFileWriter::new(Containment::new(workspace.clone())))
    }
}

/// Everything an op may call besides the session: port factories, the machine config store and
/// the error mapping. Pattern: Service Aggregate (constructor-injected; no Service Locator — the
/// set is fixed, built once by the composition root).
///
/// # Examples
///
/// ```
/// let sv = mda_ops::services::Services::fs(None);
/// assert!(sv.machine.is_none());
/// ```
pub struct Services {
    pub stores: Box<dyn StoreFactory>,
    pub sinks: Box<dyn FileSinkFactory>,
    /// The machine config file; `None` when the process has no config dir.
    pub machine: Option<Box<dyn ConfigStore>>,
    pub errors: ErrorTranslator,
    /// Domain events: who hears about writes (W8).
    pub events: EventPublisher,
    /// The artifact use-cases (W8).
    pub artifacts: ArtifactService,
    /// The Variables-file use-case (W9).
    pub variables: VariablesEditor,
    /// The file-delivery use-case (W10).
    pub delivery: DeliveryService,
    /// The LeetCode use-cases (W11).
    pub leetcode: LeetCodeService,
}

impl Services {
    /// Wire the services from their parts (the composition root's call).
    pub fn new(
        stores: Box<dyn StoreFactory>,
        sinks: Box<dyn FileSinkFactory>,
        machine: Option<Box<dyn ConfigStore>>,
        events: EventPublisher,
    ) -> Self {
        Self {
            stores,
            sinks,
            machine,
            errors: ErrorTranslator,
            events,
            artifacts: ArtifactService::new(),
            variables: VariablesEditor::new(),
            delivery: DeliveryService::new(),
            leetcode: LeetCodeService::new(),
        }
    }

    /// The filesystem services for a machine config dir.
    pub fn fs(config_dir: Option<PathBuf>) -> Self {
        let machine =
            config_dir.map(|d| Box::new(FsConfigStore::machine(d)) as Box<dyn ConfigStore>);
        Self::new(
            Box::new(FsStoreFactory),
            Box::new(FsFileSinkFactory),
            machine,
            EventPublisher::standard(),
        )
    }
}
