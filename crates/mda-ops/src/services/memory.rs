//! `MemoryStoreFactory`: the in-memory stores for op tests (W4b), one shared store per root.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::rc::Rc;

use mda_core::ports::memory::{MemoryArtifactStore, MemoryConfigStore, MemoryVaultWalk};
use mda_core::ports::{ArtifactStore, ConfigStore, FileWriter, VaultWalk, WalkCaps};

use crate::Root;
use crate::services::{FileSinkFactory, StoreFactory};

/// Hands out one `MemoryArtifactStore` per root (the same one every time), so a test seeds a root
/// and the op reads it. Pattern: Abstract Factory (test double).
///
/// # Examples
///
/// ```
/// use mda_core::ports::FileWriter;
/// use mda_ops::services::{StoreFactory, memory::MemoryStoreFactory};
/// let f = MemoryStoreFactory::default();
/// let root = mda_ops::Root::new(&std::env::temp_dir()).unwrap();
/// f.seed(&root).create_new("a.md".as_ref(), b"x").unwrap();
/// assert_eq!(f.store(&root).read("a.md".as_ref(), 8).unwrap(), b"x");
/// ```
#[derive(Default)]
pub struct MemoryStoreFactory {
    stores: RefCell<BTreeMap<PathBuf, Rc<MemoryArtifactStore>>>,
    configs: RefCell<BTreeMap<PathBuf, Rc<MemoryConfigStore>>>,
}

impl MemoryStoreFactory {
    /// The shared store of `root` (created empty on first use).
    pub fn seed(&self, root: &Root) -> Rc<MemoryArtifactStore> {
        Rc::clone(
            self.stores
                .borrow_mut()
                .entry(root.path().to_path_buf())
                .or_default(),
        )
    }
}

impl StoreFactory for MemoryStoreFactory {
    fn store(&self, root: &Root) -> Box<dyn ArtifactStore> {
        Box::new(self.seed(root))
    }

    fn walker(&self, roots: &[Root]) -> Box<dyn VaultWalk> {
        let stores = roots.iter().map(|r| self.seed(r)).collect();
        Box::new(MemoryVaultWalk::new(stores, WalkCaps::default()))
    }

    fn config(&self, root: &Root) -> Box<dyn ConfigStore> {
        let c = Rc::clone(
            self.configs
                .borrow_mut()
                .entry(root.path().to_path_buf())
                .or_default(),
        );
        Box::new(c)
    }
}

impl FileSinkFactory for MemoryStoreFactory {
    fn sink(&self, workspace: &Root) -> Box<dyn FileWriter> {
        Box::new(self.seed(workspace))
    }
}
