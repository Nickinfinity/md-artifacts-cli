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
