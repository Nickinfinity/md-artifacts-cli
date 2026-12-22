//! `FsArtifactStore`: the vault store (reader + writer + mover) on the filesystem, composing
//! `FsFileWriter`, `FsPathProvisioner`, `Containment`, `ByteLimits`, `HashGuard`. Spec §14.2: every
//! rename refusal comes before any directory is created, the target is published by hard link, the
//! source removed only afterwards.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use mda_core::hash::ContentHash;
use mda_core::ports::{
    ArtifactMover, ArtifactReader, DirListing, DirState, FileWriter, PathProvisioner, StoreError,
    normal_only,
};

use crate::adapters::containment::io_err;
use crate::adapters::writer::{split, sync_dir, with_temp};
use crate::adapters::{ByteLimits, Containment, FsFileWriter, FsPathProvisioner, HashGuard};

/// The vault store on the filesystem: one root, security collaborators inside. Pattern: Facade
/// (reader + writer + mover over composed collaborators) and Adapter (ports `ArtifactReader`,
/// `FileWriter`, `ArtifactMover`).
///
/// # Examples
///
/// ```
/// use mda_core::ports::FileWriter;
/// use mda_vault::{Root, adapters::{Containment, FsArtifactStore}};
/// let s = FsArtifactStore::new(Containment::new(Root::new(&std::env::temp_dir()).unwrap()));
/// assert!(s.create_new(std::path::Path::new("../x.md"), b"x").is_err());
/// ```
#[derive(Debug, Clone)]
pub struct FsArtifactStore {
    at: Containment,
    writer: FsFileWriter,
    dirs: FsPathProvisioner,
}

impl FsArtifactStore {
    /// A store under `at`'s root.
    pub fn new(at: Containment) -> Self {
        Self {
            writer: FsFileWriter::new(at.clone()),
            dirs: FsPathProvisioner::new(at.clone()),
            at,
        }
    }
}

impl ArtifactReader for FsArtifactStore {
    fn canonical(&self, rel: &Path) -> Result<PathBuf, StoreError> {
        self.at.resolve(rel)
    }

    fn read(&self, rel: &Path, max: u64) -> Result<Vec<u8>, StoreError> {
        ByteLimits.read(&self.at, rel, max)
    }

    fn len(&self, rel: &Path) -> Result<u64, StoreError> {
        ByteLimits.len(&self.at, rel)
    }

    fn list(&self, rel: &Path) -> Result<DirListing, StoreError> {
        let abs = self.at.resolve(rel)?;
        log::debug!("list {}", abs.display());
        let meta = fs::metadata(&abs).map_err(|e| io_err(&abs, &e))?;
        if !meta.is_dir() {
            return Err(StoreError::NotFound { path: abs });
        }
        let mut out = DirListing::default();
        for entry in fs::read_dir(&abs).map_err(|e| io_err(&abs, &e))? {
            let entry = entry.map_err(|e| io_err(&abs, &e))?;
            // ponytail: names travel as strings; non-UTF-8 skipped — carry bytes if a client needs them
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            // Error (dangling link) counts as not-a-dir, so a `.md` link still lists as a file.
            if fs::metadata(entry.path()).is_ok_and(|m| m.is_dir()) {
                out.dirs.push(name);
            } else if name.ends_with(".md") {
                out.files.push(name);
            }
        }
        sort_names(&mut out.dirs, |n| n);
        sort_names(&mut out.files, |n| n);
        Ok(out)
    }

    /// The state of the directory `rel` at any depth: `Containment` anchors on the nearest
    /// existing ancestor, so a dir under a missing parent is `Missing`.
    fn dir_state(&self, rel: &Path) -> DirState {
        let Ok(full) = self.at.resolve(rel) else {
            return DirState::Blocked;
        };
        // `metadata` stats only: a FIFO is classified, never opened.
        match fs::metadata(full) {
            Ok(m) if m.is_dir() => DirState::Present,
            Err(e) if e.kind() == io::ErrorKind::NotFound => DirState::Missing,
            _ => DirState::Blocked,
        }
    }
}

/// Case-insensitive order with the exact name as tiebreak (Q-F).
pub(crate) fn sort_names<T>(v: &mut [T], name: impl Fn(&T) -> &str) {
    v.sort_by_cached_key(|t| (name(t).to_lowercase(), name(t).to_owned()));
}

impl FileWriter for FsArtifactStore {
    fn create_new(&self, rel: &Path, bytes: &[u8]) -> Result<(), StoreError> {
        self.writer.create_new(rel, bytes)
    }

    fn replace(
        &self,
        rel: &Path,
        bytes: &[u8],
        expected: &ContentHash,
        max: u64,
    ) -> Result<(), StoreError> {
        self.writer.replace(rel, bytes, expected, max)
    }

    fn delete(&self, rel: &Path, expected: &ContentHash, max: u64) -> Result<(), StoreError> {
        self.writer.delete(rel, expected, max)
    }
}

impl ArtifactMover for FsArtifactStore {
    fn rename_new(
        &self,
        from: &Path,
        to: &Path,
        expected: &ContentHash,
        bytes: Option<&[u8]>,
        max: u64,
    ) -> Result<(), StoreError> {
        normal_only(from)?;
        normal_only(to)?;
        // ponytail: lstat→contain TOCTOU (as `delete`); upgrade: O_NOFOLLOW handles
        // lstat the UNRESOLVED `from`: containment resolves a final symlink, so acting on its
        // result would move the link's target.
        let from_joined = self.at.root().path().join(from);
        let meta = fs::symlink_metadata(&from_joined).map_err(|e| io_err(&from_joined, &e))?;
        if meta.file_type().is_symlink() {
            return Err(StoreError::NotRegular { path: from_joined });
        }
        let src = self.at.resolve(from)?;
        let current = ByteLimits.read(&self.at, from, max)?;
        HashGuard.check(&src, &current, expected)?;
        // `to`: a final symlink is refused (never published over); containment checks the nearest
        // existing ancestor, so a symlinked dir leading out is `OutsideRoot` before anything is created.
        let to_joined = self.at.root().path().join(to);
        let to_exists = match fs::symlink_metadata(&to_joined) {
            Ok(m) if m.file_type().is_symlink() => {
                return Err(StoreError::NotRegular { path: to_joined });
            }
            Ok(_) => true,
            Err(e) if e.kind() == io::ErrorKind::NotFound => false,
            Err(e) => return Err(io_err(&to_joined, &e)),
        };
        let dst = self.at.resolve(to)?;
        // Alias check BEFORE the exists check: on a case-folding FS the old name lstat-succeeds as
        // `to`. Canonical paths, never inodes: two hard-linked names would make `rename` a no-op.
        if dst == src {
            return self.case_alias(&src, to, &current, bytes, max);
        }
        if to_exists {
            return Err(StoreError::Exists { path: dst });
        }
        split(&dst, to)?;
        self.dirs
            .ensure_dirs(to.parent().unwrap_or(Path::new("")))?;
        // Re-contain both right before the link/unlink: directories now exist, the canonical form is final.
        let dst = self.at.resolve(to)?;
        let src = self.at.resolve(from)?;
        let (parent, name) = split(&dst, to)?;
        log::debug!("rename {} -> {}", src.display(), dst.display());
        // hard_link, never rename: fails with AlreadyExists instead of clobbering a racing file,
        // and `from` stays until `to` is complete.
        let linked = match bytes {
            None => fs::hard_link(&src, &dst),
            Some(b) => with_temp(&parent, &name, b, |t| fs::hard_link(t, &dst)),
        };
        match linked {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                return Err(StoreError::Exists { path: dst });
            }
            Err(e) => return Err(io_err(&dst, &e)),
        }
        if let Err(e) = fs::remove_file(&src) {
            // Unlink can fail (Windows: file held open). `src` still holds the old bytes, so undo
            // the publish (best effort) rather than leave two files and an `Exists` on retry.
            let _ = fs::remove_file(&dst);
            return Err(io_err(&src, &e));
        }
        sync_dir(&parent);
        if let Some(p) = src.parent() {
            sync_dir(p);
        }
        Ok(())
    }
}

impl FsArtifactStore {
    /// `to` is `from` under another case/normalization: `fs::rename` changes the name in place
    /// (each step atomic, nothing unlinked), then `replace` swaps in the new bytes.
    fn case_alias(
        &self,
        src: &Path,
        to: &Path,
        current: &[u8],
        bytes: Option<&[u8]>,
        max: u64,
    ) -> Result<(), StoreError> {
        // ponytail: only the file name changes; a directory-only case change (`Snippets/sub/a.md` →
        // `Snippets/SUB/a.md`) is a silent Ok no-op (D-7, directories are not renamed) — add a dir rename if asked.
        let (parent, _) = split(src, to)?;
        let name = to.file_name().ok_or_else(|| StoreError::OutsideRoot {
            path: to.to_path_buf(),
        })?;
        let target = parent.join(name);
        fs::rename(src, &target).map_err(|e| io_err(&target, &e))?;
        sync_dir(&parent);
        if let Some(b) = bytes {
            self.writer.replace(to, b, &ContentHash::of(current), max)?;
        }
        Ok(())
    }
}

#[cfg(all(test, unix))]
mod hostile {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // reason: tests
    use super::*;
    use std::os::unix::fs::symlink;
    use std::path::PathBuf;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("mda-store-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("vault/Snippets")).unwrap();
        fs::create_dir_all(d.join("outside")).unwrap();
        d.canonicalize().unwrap()
    }

    fn store(d: &Path) -> FsArtifactStore {
        FsArtifactStore::new(Containment::new(
            crate::Root::new(&d.join("vault")).unwrap(),
        ))
    }

    #[test]
    fn replace_through_file_link_out_leaves_outside_file() {
        let d = tmp("flink");
        fs::write(d.join("outside/o.md"), b"keep").unwrap();
        symlink(d.join("outside/o.md"), d.join("vault/Snippets/l.md")).unwrap();
        let r = store(&d).replace(
            Path::new("Snippets/l.md"),
            b"pwn",
            &ContentHash::of(b"keep"),
            1 << 20,
        );
        assert!(matches!(r, Err(StoreError::OutsideRoot { .. })));
        assert_eq!(fs::read(d.join("outside/o.md")).unwrap(), b"keep");
    }

    #[test]
    fn replace_through_dir_link_out_leaves_outside_file() {
        let d = tmp("dlink");
        fs::write(d.join("outside/o.md"), b"keep").unwrap();
        symlink(d.join("outside"), d.join("vault/Snippets/out")).unwrap();
        let r = store(&d).replace(
            Path::new("Snippets/out/o.md"),
            b"pwn",
            &ContentHash::of(b"keep"),
            1 << 20,
        );
        assert!(matches!(r, Err(StoreError::OutsideRoot { .. })));
        assert_eq!(fs::read(d.join("outside/o.md")).unwrap(), b"keep");
    }

    #[test]
    fn create_new_dotdot_writes_nothing_outside() {
        let d = tmp("dotdot");
        let r = store(&d).create_new(Path::new("../outside/x.md"), b"pwn");
        assert!(matches!(r, Err(StoreError::OutsideRoot { .. })));
        assert!(!d.join("outside/x.md").exists());
        assert_eq!(fs::read_dir(d.join("outside")).unwrap().count(), 0);
    }
}

#[cfg(test)]
mod tests {
    use super::sort_names;

    #[test]
    fn sort_is_lowercase_then_exact() {
        let mut v = vec!["b".to_string(), "a".into(), "A".into(), "B".into()];
        sort_names(&mut v, |n| n);
        assert_eq!(v, ["A", "a", "B", "b"]);
    }
}
