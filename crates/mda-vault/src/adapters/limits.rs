//! `ByteLimits`: bounded reads, the type and size checked on metadata before the file is opened.

use std::io::Read;
use std::path::Path;

use crate::VaultError;
use crate::adapters::Containment;
use crate::adapters::containment::io_err;

/// Reads a contained file, refused before reading when larger than the limit (and capped while
/// reading). Pattern: Policy object (collaborator inside the adapters).
///
/// # Examples
///
/// ```
/// use mda_vault::{Root, adapters::{ByteLimits, Containment}};
/// let at = Containment::new(Root::new(&std::env::temp_dir()).unwrap());
/// assert!(ByteLimits.read(&at, std::path::Path::new("mda-no-such-file"), 8).is_err());
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct ByteLimits;

impl ByteLimits {
    /// Read `rel` under `at`, at most `max` bytes.
    pub fn read(&self, at: &Containment, rel: &Path, max: u64) -> Result<Vec<u8>, VaultError> {
        let path = at.resolve(rel)?;
        log::debug!("read {}", path.display());
        // ponytail: TOCTOU contain→open; upgrade: open O_NOFOLLOW|O_NONBLOCK + fstat the handle
        let meta = std::fs::metadata(&path).map_err(|e| io_err(&path, &e))?;
        // Before open: opening a FIFO blocks forever.
        if !meta.is_file() {
            return Err(VaultError::NotRegular { path });
        }
        if meta.len() > max {
            return Err(VaultError::TooLarge {
                path,
                size: meta.len(),
                max,
            });
        }
        let file = std::fs::File::open(&path).map_err(|e| io_err(&path, &e))?;
        let mut buf = Vec::new();
        // Metadata can lie (growing file): cap the read itself at one byte over.
        file.take(max.saturating_add(1))
            .read_to_end(&mut buf)
            .map_err(|e| io_err(&path, &e))?;
        let size = buf.len() as u64;
        if size > max {
            return Err(VaultError::TooLarge { path, size, max });
        }
        Ok(buf)
    }

    /// Size of a contained regular file from metadata, without opening it. Contained first, so an
    /// outside target's size never leaks.
    pub fn len(&self, at: &Containment, rel: &Path) -> Result<u64, VaultError> {
        let path = at.resolve(rel)?;
        let meta = std::fs::metadata(&path).map_err(|e| io_err(&path, &e))?;
        if !meta.is_file() {
            return Err(VaultError::NotRegular { path });
        }
        Ok(meta.len())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // reason: tests
    use super::*;
    use crate::Root;
    use std::path::PathBuf;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("mda-filelen-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("vault/Snippets")).unwrap();
        std::fs::create_dir_all(d.join("outside")).unwrap();
        d.canonicalize().unwrap()
    }

    fn len(root: &Root, rel: &str) -> Result<u64, VaultError> {
        ByteLimits.len(&Containment::new(root.clone()), Path::new(rel))
    }

    #[test]
    fn regular_len_and_missing() {
        let d = tmp("reg");
        std::fs::write(d.join("vault/Snippets/a.md"), b"hello").unwrap();
        let root = Root::new(&d.join("vault")).unwrap();
        assert_eq!(len(&root, "Snippets/a.md").unwrap(), 5);
        assert!(matches!(
            len(&root, "Snippets/none.md"),
            Err(VaultError::NotFound { .. })
        ));
    }

    #[test]
    fn dir_is_not_regular() {
        let d = tmp("dir");
        let root = Root::new(&d.join("vault")).unwrap();
        assert!(matches!(
            len(&root, "Snippets"),
            Err(VaultError::NotRegular { .. })
        ));
    }

    #[cfg(unix)]
    #[test]
    fn fifo_is_not_regular_and_never_opened() {
        let d = tmp("fifo");
        let p = d.join("vault/Snippets/f.md");
        assert!(
            std::process::Command::new("mkfifo")
                .arg(&p)
                .status()
                .unwrap()
                .success()
        );
        let root = Root::new(&d.join("vault")).unwrap();
        let h = std::thread::spawn(move || len(&root, "Snippets/f.md"));
        let t = std::time::Instant::now();
        while !h.is_finished() {
            assert!(t.elapsed().as_secs() < 5, "len blocked on a FIFO");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(matches!(
            h.join().unwrap(),
            Err(VaultError::NotRegular { .. })
        ));
    }

    #[cfg(unix)]
    #[test]
    fn link_out_never_reports_outside_size() {
        let d = tmp("link");
        std::fs::write(d.join("outside/big.md"), vec![b'x'; 2 << 20]).unwrap();
        std::os::unix::fs::symlink(d.join("outside/big.md"), d.join("vault/Snippets/l.md"))
            .unwrap();
        let root = Root::new(&d.join("vault")).unwrap();
        assert!(matches!(
            len(&root, "Snippets/l.md"),
            Err(VaultError::OutsideRoot { .. })
        ));
    }
}
