//! The in-memory multi-root walk.

use std::path::Path;
use std::rc::Rc;

use super::store::{MemoryArtifactStore, Tree, child_prefix, key, sorted};
use crate::ports::{StoreError, VaultWalk, WalkBudget, WalkCaps, WalkMode, WalkVisit};

/// The bounded walk over several in-memory roots under one budget. Pattern: Fake / Test Double
/// (stands in for `FsVaultWalk`; the caps come from the shared `WalkBudget`).
///
/// # Examples
///
/// ```
/// use std::rc::Rc;
/// use mda_core::ports::{VaultWalk, WalkCaps, WalkMode, memory::{MemoryArtifactStore, MemoryVaultWalk}};
/// let w = MemoryVaultWalk::new(vec![Rc::new(MemoryArtifactStore::new())], WalkCaps::default());
/// let n = w.walk(&[(0, "none")], 10, WalkMode::List, &mut |_, _, _| {}).unwrap();
/// assert_eq!(n, 0);
/// ```
pub struct MemoryVaultWalk {
    roots: Vec<Rc<MemoryArtifactStore>>,
    caps: WalkCaps,
}

impl MemoryVaultWalk {
    /// A walker over `roots` (shared with the tests that seed them) with `caps` per call.
    pub fn new(roots: Vec<Rc<MemoryArtifactStore>>, caps: WalkCaps) -> Self {
        Self { roots, caps }
    }
}

struct WalkRun<'a, 'v> {
    tree: &'a Tree,
    max_file: u64,
    skip_dot: bool,
    move_mode: bool,
    left: usize,
    budget: &'a mut WalkBudget,
    visit: &'a mut WalkVisit<'v>,
    at: usize,
}

fn join(dir: &str, name: &str) -> String {
    format!("{}{name}", child_prefix(dir))
}

impl WalkRun<'_, '_> {
    fn dir(&mut self, rel: &str, level: usize) -> Result<(), StoreError> {
        let (dirs, all) = self.tree.children(rel);
        let mut files = Vec::new();
        for n in all {
            if self.skip_dot && n.starts_with('.') {
                continue;
            }
            if n.ends_with(".md") {
                files.push(n);
            } else {
                self.left += usize::from(self.move_mode);
            }
        }
        let dirs: Vec<_> = dirs
            .into_iter()
            .filter(|n| !(self.skip_dot && n.starts_with('.')))
            .collect();
        self.budget.fits(files.len() + dirs.len())?;
        for n in sorted(files) {
            self.budget.count()?;
            self.file(&join(rel, &n))?;
        }
        for n in sorted(dirs) {
            self.budget.count()?;
            self.budget.depth(level + 1)?;
            self.dir(&join(rel, &n), level + 1)?;
        }
        Ok(())
    }

    fn file(&mut self, rel: &str) -> Result<(), StoreError> {
        let b = self.tree.files.get(rel).cloned().unwrap_or_default();
        let len = b.len() as u64;
        if len > self.max_file {
            let e = StoreError::TooLarge {
                path: rel.into(),
                size: len,
                max: self.max_file,
            };
            (self.visit)(self.at, rel, Err(e));
            return Ok(());
        }
        self.budget.check_bytes(len)?;
        self.budget.spend(len)?;
        (self.visit)(self.at, rel, Ok(b));
        Ok(())
    }
}

impl VaultWalk for MemoryVaultWalk {
    fn walk(
        &self,
        starts: &[(usize, &str)],
        max_file: u64,
        mode: WalkMode,
        visit: &mut WalkVisit<'_>,
    ) -> Result<usize, StoreError> {
        let mut budget = WalkBudget::new(self.caps);
        let mut left = 0;
        for (at, (root, start)) in starts.iter().enumerate() {
            let k = key(Path::new(start))?;
            let store = self
                .roots
                .get(*root)
                .ok_or_else(|| StoreError::NotFound { path: start.into() })?;
            let tree = store.tree.borrow();
            if !tree.is_dir(&k) {
                continue; // a missing start is an empty walk
            }
            let mut run = WalkRun {
                tree: &tree,
                max_file,
                skip_dot: start.is_empty(),
                move_mode: mode == WalkMode::Move,
                left: 0,
                budget: &mut budget,
                visit: &mut *visit,
                at,
            };
            run.dir(&k, 0)?;
            left += run.left;
        }
        Ok(left)
    }
}
