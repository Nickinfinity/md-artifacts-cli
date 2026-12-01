//! `VaultInspector` (W4b, T4.5): what a folder is (vault, type dirs, config) without opening it.

use std::path::Path;

use mda_core::kinds::KindRegistry;
use mda_core::ports::ArtifactReader;
use mda_vault::adapters::VaultCheck;
use mda_vault::adapters::{Containment, FsArtifactStore};
use mda_vault::{DirState, VaultError};

use crate::error::{ErrorTranslator, shown};
use crate::vault::{DirRow, InspectResponse};
use crate::{OpError, Root};

/// Read-only report on a folder: the one body of `vault.inspect` (`vault::inspect` delegates).
/// Pattern: Facade (use-case `vault.inspect`).
///
/// # Examples
///
/// ```
/// let e = mda_ops::session::inspector::VaultInspector
///     .inspect(&std::env::temp_dir().join("mda-nonexistent-doc"))
///     .unwrap_err();
/// assert_eq!(e.code, "path.not_found");
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct VaultInspector;

impl VaultInspector {
    /// Report on `path`: not a vault is a report (`false`), other refusals are errors.
    pub fn inspect(&self, path: &Path) -> Result<InspectResponse, OpError> {
        if !path.is_absolute() {
            return Err(crate::vault::not_absolute());
        }
        let (root, is_vault) = match VaultCheck::validate(path) {
            Ok(r) => (r, true),
            Err(VaultError::NotObsidian { .. }) => (
                Root::new(path).map_err(|e| ErrorTranslator.rootless(e))?,
                false,
            ),
            Err(e) => return Err(ErrorTranslator.rootless(e)),
        };
        // The folder is arbitrary (not yet a session vault), so the filesystem store is the reader.
        let store = FsArtifactStore::new(Containment::new(root.clone()));
        let descriptors: Vec<_> = KindRegistry::descriptors().collect();
        let dirs: Vec<DirRow> = descriptors
            .iter()
            .map(|t| DirRow {
                artifact_type: t.artifact_type,
                dir: t.dir,
                state: store.dir_state(Path::new(t.dir)),
            })
            .collect();
        let missing_defaults = descriptors
            .iter()
            .zip(&dirs)
            .filter(|(t, d)| t.default_enabled && d.state == DirState::Missing)
            .map(|(t, _)| t.artifact_type)
            .collect();
        Ok(InspectResponse {
            path: shown(root.path()),
            is_obsidian_vault: is_vault,
            dirs,
            missing_defaults,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_bare_folder_vault_and_refusals() {
        let base = std::env::temp_dir().join(format!("mda-inspector-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let bare = base.join("bare");
        let v = base.join("v");
        std::fs::create_dir_all(&bare).unwrap();
        std::fs::create_dir_all(v.join(".obsidian")).unwrap();
        std::fs::create_dir_all(v.join("Snippets")).unwrap();
        assert!(!VaultInspector.inspect(&bare).unwrap().is_obsidian_vault);
        let r = VaultInspector.inspect(&v).unwrap();
        assert!(r.is_obsidian_vault);
        assert!(
            r.dirs
                .iter()
                .any(|d| d.dir == "Snippets" && d.state == DirState::Present)
        );
        assert_eq!(
            VaultInspector
                .inspect(&base.join("missing"))
                .unwrap_err()
                .code,
            "path.not_found"
        );
        assert_eq!(
            VaultInspector.inspect(Path::new("rel")).unwrap_err().code,
            "op.bad_request"
        );
        let _ = std::fs::remove_dir_all(&base);
    }
}
