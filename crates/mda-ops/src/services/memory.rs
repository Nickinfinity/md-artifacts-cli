//! `MemoryStoreFactory`: the in-memory stores for op tests (W4b), one shared store per root.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::rc::Rc;

use mda_core::ports::memory::{MemoryArtifactStore, MemoryConfigStore, MemoryVaultWalk};
use mda_core::ports::{
    ArtifactStore, ConfigStore, FileWriter, PathProvisioner, StoreError, VaultWalk, WalkCaps,
};

use crate::Root;
use crate::services::{FileSinkFactory, StoreFactory};
#[cfg(test)]
use crate::{Ctx, command::ExecutionContext, services::Services, session::Session};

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

    fn provisioner(&self, root: &Root) -> Box<dyn PathProvisioner> {
        Box::new(SharedDirs(self.seed(root)))
    }
}

/// The shared memory store as a `PathProvisioner` (`Rc` has no blanket impl for it: orphan rule).
struct SharedDirs(Rc<MemoryArtifactStore>);

impl PathProvisioner for SharedDirs {
    fn ensure_dir(&self, rel: &std::path::Path) -> Result<bool, StoreError> {
        self.0.ensure_dir(rel)
    }
    fn create_dir(&self, rel: &std::path::Path) -> Result<bool, StoreError> {
        self.0.create_dir(rel)
    }
}

impl FileSinkFactory for MemoryStoreFactory {
    fn sink(&self, workspace: &Root) -> Box<dyn FileWriter> {
        Box::new(self.seed(workspace))
    }
}

/// Test support: an `ExecutionContext` whose stores are in memory (W4c0), so a hub that still read
/// the filesystem through `Ctx` answers `NotFound`.
/// Run `f` with a vault R (a real empty temp dir) whose store is the seeded memory store.
#[cfg(test)]
pub(crate) fn run<T>(
    name: &str,
    f: impl FnOnce(&ExecutionContext<'_>, &Rc<MemoryArtifactStore>) -> T,
) -> T {
    let dir = std::env::temp_dir().join(format!("mda-mem-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let root = Root::new(&dir).unwrap();
    let factory = MemoryStoreFactory::default();
    let store = factory.seed(&root);
    let sinks = MemoryStoreFactory::default();
    let services = Services::new(Box::new(factory), Box::new(sinks), None);
    let ctx = Ctx::new(Some(root));
    let session = Session::from_ctx(&ctx);
    let out = f(
        &ExecutionContext {
            ctx: &ctx,
            session: &session,
            services: &services,
        },
        &store,
    );
    let _ = std::fs::remove_dir_all(dir);
    out
}
