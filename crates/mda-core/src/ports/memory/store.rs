//! The in-memory vault root and its tree.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

use crate::ports::{
    ArtifactMover, ArtifactReader, ContentHash, DirListing, DirState, FileWriter, PathProvisioner,
    StoreError, normal_only,
};

#[derive(Default)]
pub(super) struct Tree {
    pub(super) files: BTreeMap<String, Vec<u8>>,
    /// Explicit directories (every ancestor of a file is registered); the root `""` is implicit.
    pub(super) dirs: BTreeSet<String>,
}

/// An in-memory vault root. Pattern: Fake / Test Double (stands in for the `Fs…` adapters over
/// one root; same contracts, security rule `normal_only` included).
///
/// # Examples
///
/// ```
/// use std::path::Path;
/// use mda_core::ports::{ArtifactReader, FileWriter, memory::MemoryArtifactStore};
/// let s = MemoryArtifactStore::new();
/// s.create_new(Path::new("a/b.md"), b"x").unwrap();
/// assert_eq!(s.read(Path::new("a/b.md"), 10).unwrap(), b"x");
/// ```
#[derive(Default)]
pub struct MemoryArtifactStore {
    pub(super) tree: RefCell<Tree>,
}

pub(super) fn key(rel: &Path) -> Result<String, StoreError> {
    normal_only(rel)?;
    let parts: Vec<_> = rel
        .components()
        .filter_map(|c| match c {
            Component::Normal(n) => Some(n.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    Ok(parts.join("/"))
}

fn err_at(rel: &Path, f: impl FnOnce(PathBuf) -> StoreError) -> StoreError {
    f(rel.to_path_buf())
}

pub(super) fn child_prefix(dir: &str) -> String {
    if dir.is_empty() {
        String::new()
    } else {
        format!("{dir}/")
    }
}

/// The ancestors of `k` (excluding the root and `k`), shallowest first.
fn ancestors(k: &str) -> Vec<String> {
    k.match_indices('/')
        .map(|(i, _)| k[..i].to_owned())
        .collect()
}

impl Tree {
    pub(super) fn is_dir(&self, k: &str) -> bool {
        k.is_empty() || self.dirs.contains(k)
    }

    /// Register `k`'s missing ancestors (and `k` itself when `with_self`); `NotDir` when one is a file.
    fn mkdirs(&mut self, rel: &Path, k: &str, with_self: bool) -> Result<bool, StoreError> {
        let mut all = ancestors(k);
        if with_self && !k.is_empty() {
            all.push(k.to_owned());
        }
        let mut made = false;
        for d in all {
            if self.files.contains_key(&d) {
                return Err(err_at(rel, |path| StoreError::NotDir { path }));
            }
            made |= self.dirs.insert(d);
        }
        Ok(made)
    }

    /// `(dirs, files)` directly under `dir`, unsorted; files are every name, `.md` or not.
    pub(super) fn children(&self, dir: &str) -> (Vec<String>, Vec<String>) {
        let p = child_prefix(dir);
        let direct = |k: &String| {
            k.strip_prefix(&p)
                .filter(|r| !r.is_empty() && !r.contains('/'))
                .map(str::to_owned)
        };
        (
            self.dirs.iter().filter_map(direct).collect(),
            self.files.keys().filter_map(direct).collect(),
        )
    }

    fn file(&self, rel: &Path, k: &str) -> Result<&Vec<u8>, StoreError> {
        match self.files.get(k) {
            Some(b) => Ok(b),
            None if self.is_dir(k) => Err(err_at(rel, |path| StoreError::NotRegular { path })),
            None => Err(err_at(rel, |path| StoreError::NotFound { path })),
        }
    }

    /// The file's bytes when they hash to `expected` and fit `max`.
    fn checked(
        &self,
        rel: &Path,
        k: &str,
        expected: &ContentHash,
        max: u64,
    ) -> Result<Vec<u8>, StoreError> {
        let cur = self.file(rel, k)?;
        if cur.len() as u64 > max {
            return Err(err_at(rel, |path| StoreError::TooLarge {
                path,
                size: cur.len() as u64,
                max,
            }));
        }
        let actual = ContentHash::of(cur);
        if actual != *expected {
            return Err(err_at(rel, |path| StoreError::Conflict {
                path,
                expected: expected.as_str().to_owned(),
                actual: actual.as_str().to_owned(),
            }));
        }
        Ok(cur.clone())
    }
}

impl MemoryArtifactStore {
    /// An empty root.
    pub fn new() -> Self {
        Self::default()
    }
}

/// Case-insensitive order with the exact name as tiebreak (same as `list_dir`).
pub(super) fn sorted(mut v: Vec<String>) -> Vec<String> {
    v.sort_by_cached_key(|n| (n.to_lowercase(), n.clone()));
    v
}

impl ArtifactReader for MemoryArtifactStore {
    fn canonical(&self, rel: &Path) -> Result<PathBuf, StoreError> {
        Ok(Path::new("/memory").join(key(rel)?))
    }

    fn read(&self, rel: &Path, max: u64) -> Result<Vec<u8>, StoreError> {
        let k = key(rel)?;
        let t = self.tree.borrow();
        let b = t.file(rel, &k)?;
        if b.len() as u64 > max {
            return Err(err_at(rel, |path| StoreError::TooLarge {
                path,
                size: b.len() as u64,
                max,
            }));
        }
        Ok(b.clone())
    }

    fn len(&self, rel: &Path) -> Result<u64, StoreError> {
        let k = key(rel)?;
        Ok(self.tree.borrow().file(rel, &k)?.len() as u64)
    }

    fn list(&self, rel: &Path) -> Result<DirListing, StoreError> {
        let k = key(rel)?;
        let t = self.tree.borrow();
        if !t.is_dir(&k) {
            return Err(err_at(rel, |path| StoreError::NotFound { path }));
        }
        let (dirs, files) = t.children(&k);
        let files = files.into_iter().filter(|n| n.ends_with(".md")).collect();
        Ok(DirListing {
            dirs: sorted(dirs),
            files: sorted(files),
        })
    }

    fn dir_state(&self, rel: &Path) -> DirState {
        let Ok(k) = key(rel) else {
            return DirState::Blocked;
        };
        let t = self.tree.borrow();
        if t.is_dir(&k) {
            DirState::Present
        } else if t.files.contains_key(&k) {
            DirState::Blocked
        } else {
            DirState::Missing
        }
    }
}

impl FileWriter for MemoryArtifactStore {
    fn create_new(&self, rel: &Path, bytes: &[u8]) -> Result<(), StoreError> {
        let k = key(rel)?;
        let mut t = self.tree.borrow_mut();
        if k.is_empty() || t.files.contains_key(&k) || t.is_dir(&k) {
            return Err(err_at(rel, |path| StoreError::Exists { path }));
        }
        t.mkdirs(rel, &k, false)?;
        t.files.insert(k, bytes.to_vec());
        Ok(())
    }

    fn replace(
        &self,
        rel: &Path,
        bytes: &[u8],
        expected: &ContentHash,
        max: u64,
    ) -> Result<(), StoreError> {
        let k = key(rel)?;
        let mut t = self.tree.borrow_mut();
        t.checked(rel, &k, expected, max)?;
        t.files.insert(k, bytes.to_vec());
        Ok(())
    }

    fn delete(&self, rel: &Path, expected: &ContentHash, max: u64) -> Result<(), StoreError> {
        let k = key(rel)?;
        let mut t = self.tree.borrow_mut();
        t.checked(rel, &k, expected, max)?;
        t.files.remove(&k);
        Ok(())
    }
}

impl ArtifactMover for MemoryArtifactStore {
    fn rename_new(
        &self,
        from: &Path,
        to: &Path,
        expected: &ContentHash,
        bytes: Option<&[u8]>,
        max: u64,
    ) -> Result<(), StoreError> {
        let (fk, tk) = (key(from)?, key(to)?);
        let mut t = self.tree.borrow_mut();
        let current = t.checked(from, &fk, expected, max)?;
        if tk.is_empty() || t.files.contains_key(&tk) || t.is_dir(&tk) {
            return Err(err_at(to, |path| StoreError::Exists { path }));
        }
        t.mkdirs(to, &tk, false)?;
        t.files.remove(&fk);
        t.files.insert(tk, bytes.map_or(current, <[u8]>::to_vec));
        Ok(())
    }
}

impl PathProvisioner for MemoryArtifactStore {
    fn ensure_dir(&self, rel: &Path) -> Result<bool, StoreError> {
        let k = key(rel)?;
        self.tree.borrow_mut().mkdirs(rel, &k, true)
    }

    fn ensure_dirs(&self, rel: &Path) -> Result<Vec<PathBuf>, StoreError> {
        let k = key(rel)?;
        let mut t = self.tree.borrow_mut();
        let mut all = ancestors(&k);
        if !k.is_empty() {
            all.push(k);
        }
        let mut made = Vec::new();
        for d in all {
            if t.files.contains_key(&d) {
                return Err(err_at(rel, |path| StoreError::NotDir { path }));
            }
            if t.dirs.insert(d.clone()) {
                made.push(PathBuf::from(d));
            }
        }
        Ok(made)
    }

    fn create_dir(&self, rel: &Path) -> Result<bool, StoreError> {
        let k = key(rel)?;
        let mut t = self.tree.borrow_mut();
        if t.files.contains_key(&k) {
            return Err(err_at(rel, |path| StoreError::NotDir { path }));
        }
        if t.is_dir(&k) {
            return Ok(false);
        }
        let parent = k.rsplit_once('/').map_or("", |(p, _)| p);
        if !t.is_dir(parent) {
            return Err(err_at(rel, |path| StoreError::NotFound { path }));
        }
        t.dirs.insert(k);
        Ok(true)
    }
}
