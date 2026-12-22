//! The in-memory configuration files.

use std::cell::RefCell;
use std::path::PathBuf;

use crate::ports::{ConfigScope, ConfigStore, ContentHash, StoreError};

/// Both configuration files in memory. Pattern: Fake / Test Double (stands in for `FsConfigStore`).
///
/// # Examples
///
/// ```
/// use mda_core::ports::{ConfigScope, ConfigStore, memory::MemoryConfigStore};
/// let c = MemoryConfigStore::new();
/// assert!(c.read(ConfigScope::Vault).unwrap().is_none());
/// c.write(ConfigScope::Vault, b"a = 1", None).unwrap();
/// assert!(c.read(ConfigScope::Vault).unwrap().is_some());
/// ```
#[derive(Default)]
pub struct MemoryConfigStore {
    files: RefCell<[Option<Vec<u8>>; 2]>,
}

impl MemoryConfigStore {
    /// Both files absent.
    pub fn new() -> Self {
        Self::default()
    }
}

fn slot(s: ConfigScope) -> usize {
    match s {
        ConfigScope::Machine => 0,
        ConfigScope::Vault => 1,
    }
}

impl ConfigStore for MemoryConfigStore {
    fn read(&self, scope: ConfigScope) -> Result<Option<(Vec<u8>, ContentHash)>, StoreError> {
        let f = self.files.borrow();
        Ok(f.get(slot(scope))
            .and_then(Option::as_ref)
            .map(|b| (b.clone(), ContentHash::of(b))))
    }

    fn write(
        &self,
        scope: ConfigScope,
        bytes: &[u8],
        expected: Option<&ContentHash>,
    ) -> Result<(), StoreError> {
        let path = PathBuf::from("config.toml");
        let mut f = self.files.borrow_mut();
        let Some(cell) = f.get_mut(slot(scope)) else {
            return Ok(());
        };
        match (cell.as_deref(), expected) {
            (Some(cur), None) => {
                let actual = ContentHash::of(cur).as_str().to_owned();
                return Err(StoreError::Conflict {
                    path,
                    expected: String::new(),
                    actual,
                });
            }
            (Some(cur), Some(e)) if ContentHash::of(cur) != *e => {
                let actual = ContentHash::of(cur).as_str().to_owned();
                return Err(StoreError::Conflict {
                    path,
                    expected: e.as_str().to_owned(),
                    actual,
                });
            }
            (None, Some(_)) => return Err(StoreError::NotFound { path }),
            _ => {}
        }
        *cell = Some(bytes.to_vec());
        Ok(())
    }
}
