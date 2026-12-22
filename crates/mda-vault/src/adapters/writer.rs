//! `FsFileWriter`: the one atomic, hash-checked writer (vault, workspace, config): same-directory
//! temp file → fsync → rename / hard link, contained and hash-guarded inside, W-2/§14.A.

use std::ffi::{OsStr, OsString};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use mda_core::hash::ContentHash;
use mda_core::ports::{FileWriter, PathProvisioner, StoreError, normal_only};

use crate::adapters::containment::io_err;
use crate::adapters::{ByteLimits, Containment, FsPathProvisioner, HashGuard};

static TMP_COUNTER: AtomicUsize = AtomicUsize::new(0);

/// Write `bytes` to a hidden same-directory temp file, fsync it, hand it to `publish`, and always
/// remove it afterwards (success or failure). The name never ends in `.md`, so listings skip it.
pub(crate) fn with_temp(
    parent: &Path,
    name: &OsStr,
    bytes: &[u8],
    publish: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<()> {
    // The target name is capped at 64 bytes here: a 255-byte name plus the suffix would exceed the
    // file-system name limit and fail a write whose target name is valid.
    let mut tmp_name = OsString::from(".");
    let mut len = 0;
    let prefix: String = name
        .to_string_lossy()
        .chars()
        .take_while(|c| {
            len += c.len_utf8();
            len <= 64
        })
        .collect();
    tmp_name.push(prefix);
    let n = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    tmp_name.push(format!(".mda-tmp-{}-{n}", std::process::id()));
    let tmp = parent.join(tmp_name);
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)?;
    let res = f
        .write_all(bytes)
        .and_then(|()| f.sync_all())
        .and_then(|()| publish(&tmp));
    drop(f);
    // After a rename the temp is already gone (NotFound, fine); after a hard link or any error it
    // is still there and must not linger.
    let _ = std::fs::remove_file(&tmp);
    res
}

/// Make the rename/link durable. No-op off unix (directories cannot be opened there).
pub(crate) fn sync_dir(parent: &Path) {
    #[cfg(unix)]
    if let Ok(d) = std::fs::File::open(parent) {
        let _ = d.sync_all();
    }
    #[cfg(not(unix))]
    let _ = parent;
}

/// Split a contained target into (parent, file name); a root-level or empty path is refused.
pub(crate) fn split(path: &Path, rel: &Path) -> Result<(PathBuf, OsString), StoreError> {
    match (path.parent(), path.file_name()) {
        (Some(p), Some(n)) => Ok((p.to_path_buf(), n.to_os_string())),
        _ => Err(StoreError::OutsideRoot {
            path: rel.to_path_buf(),
        }),
    }
}

/// Atomic writes (same-dir temp → fsync → rename / hard link) under its root. Pattern: Adapter
/// (port `FileWriter` on the filesystem; a workspace `FileSink` is one at the workspace root).
///
/// # Examples
///
/// ```
/// use mda_core::ports::FileWriter;
/// use mda_vault::{Root, adapters::{Containment, FsFileWriter}};
/// let w = FsFileWriter::new(Containment::new(Root::new(&std::env::temp_dir()).unwrap()));
/// assert!(w.create_new(std::path::Path::new("../x.md"), b"x").is_err());
/// ```
#[derive(Debug, Clone)]
pub struct FsFileWriter {
    at: Containment,
    dirs: FsPathProvisioner,
}

impl FsFileWriter {
    /// Write under `at`'s root.
    pub fn new(at: Containment) -> Self {
        Self {
            dirs: FsPathProvisioner::new(at.clone()),
            at,
        }
    }
}

impl FileWriter for FsFileWriter {
    fn create_new(&self, rel: &Path, bytes: &[u8]) -> Result<(), StoreError> {
        let target = self.at.resolve(rel)?;
        split(&target, rel)?;
        self.dirs
            .ensure_dirs(rel.parent().unwrap_or(Path::new("")))?;
        // Re-contain after creating directories: the canonical parent now exists.
        let target = self.at.resolve(rel)?;
        let (parent, name) = split(&target, rel)?;
        log::debug!("write {}", target.display());
        // hard_link, never rename: it fails with AlreadyExists instead of clobbering a file that
        // appeared since the check.
        match with_temp(&parent, &name, bytes, |t| std::fs::hard_link(t, &target)) {
            Ok(()) => {
                sync_dir(&parent);
                Ok(())
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                Err(StoreError::Exists { path: target })
            }
            Err(e) => Err(io_err(&target, &e)),
        }
    }

    fn replace(
        &self,
        rel: &Path,
        bytes: &[u8],
        expected: &ContentHash,
        max: u64,
    ) -> Result<(), StoreError> {
        let target = self.at.resolve(rel)?;
        let current = ByteLimits.read(&self.at, rel, max)?; // regular file, size-bounded
        HashGuard.check(&target, &current, expected)?;
        let (parent, name) = split(&target, rel)?;
        log::debug!("write {}", target.display());
        // ponytail: hash check → rename TOCTOU; upgrade: lock file or O_EXCL swap
        with_temp(&parent, &name, bytes, |t| std::fs::rename(t, &target))
            .map_err(|e| io_err(&target, &e))?;
        sync_dir(&parent);
        Ok(())
    }

    fn delete(&self, rel: &Path, expected: &ContentHash, max: u64) -> Result<(), StoreError> {
        // `..`/absolute parts would let this lstat probe outside the root before containment runs.
        normal_only(rel)?;
        // ponytail: lstat→contain TOCTOU gap (a swap between them); upgrade: fstat an O_NOFOLLOW handle
        // lstat the UNRESOLVED path first: containment resolves a final symlink, so unlinking its
        // result would act on the link's target.
        let joined = self.at.root().path().join(rel);
        let meta = std::fs::symlink_metadata(&joined).map_err(|e| io_err(&joined, &e))?;
        if meta.file_type().is_symlink() {
            return Err(StoreError::NotRegular { path: joined });
        }
        let target = self.at.resolve(rel)?;
        let current = ByteLimits.read(&self.at, rel, max)?;
        HashGuard.check(&target, &current, expected)?;
        log::debug!("delete {}", target.display());
        std::fs::remove_file(&target).map_err(|e| io_err(&target, &e))?;
        if let Some(p) = target.parent() {
            sync_dir(p);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("mda-wt-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    fn leftovers(d: &Path) -> usize {
        std::fs::read_dir(d)
            .unwrap()
            .filter(|e| {
                e.as_ref()
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .contains(".mda-tmp-")
            })
            .count()
    }

    #[test]
    fn failed_publish_removes_temp() {
        let d = dir("fail");
        let r = with_temp(&d, OsStr::new("a.md"), b"x", |_| Err(io::Error::other("x")));
        assert!(r.is_err());
        assert_eq!(leftovers(&d), 0);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn temp_name_is_hidden_and_not_md() {
        let d = dir("name");
        with_temp(&d, OsStr::new("a.md"), b"x", |t| {
            let n = t.file_name().unwrap().to_string_lossy().into_owned();
            assert!(n.starts_with('.') && !n.ends_with(".md"), "{n}");
            Ok(())
        })
        .unwrap();
        assert_eq!(leftovers(&d), 0);
        let _ = std::fs::remove_dir_all(&d);
    }
}
