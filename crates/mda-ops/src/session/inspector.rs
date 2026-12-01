//! `VaultInspector` (W4b, T4.5): what a folder is (vault, type dirs, config) without opening it.

use std::path::Path;

use mda_core::registry::TYPES;
use mda_vault::{DirState, VaultError, dir_state, validate_vault};

use crate::error::shown;
use crate::vault::{DirRow, InspectResponse};
use crate::{OpError, Root};

/// Read-only report on a folder; mirrors `vault::inspect` (a test pins equality until W4c moves
/// callers). Pattern: Facade (use-case `vault.inspect`).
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
            return Err(
                OpError::new(crate::error::OP_BAD_REQUEST).with("reason", "path must be absolute")
            );
        }
        let (root, is_vault) = match validate_vault(path) {
            Ok(r) => (r, true),
            Err(VaultError::NotObsidian { .. }) => (Root::new(path)?, false),
            Err(e) => return Err(e.into()),
        };
        let dirs: Vec<DirRow> = TYPES
            .iter()
            .map(|t| DirRow {
                artifact_type: t.artifact_type,
                dir: t.dir,
                state: dir_state(&root, t.dir),
            })
            .collect();
        let missing_defaults = TYPES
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
    use crate::Ctx;
    use crate::vault::{InspectRequest, inspect};

    #[test]
    fn equals_vault_inspect() {
        let base = std::env::temp_dir().join(format!("mda-inspector-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let bare = base.join("bare");
        let v = base.join("v");
        std::fs::create_dir_all(&bare).unwrap();
        std::fs::create_dir_all(v.join(".obsidian")).unwrap();
        std::fs::create_dir_all(v.join("Snippets")).unwrap();
        let missing = base.join("missing");
        for p in [bare, v, missing, "rel".into()] {
            let old = inspect(
                &Ctx::new(None),
                InspectRequest {
                    path: p.display().to_string(),
                },
            );
            let new = VaultInspector.inspect(&p);
            assert_eq!(
                old.map(|r| serde_json::to_string(&r).unwrap())
                    .map_err(|e| format!("{e:?}")),
                new.map(|r| serde_json::to_string(&r).unwrap())
                    .map_err(|e| format!("{e:?}")),
                "{p:?}"
            );
        }
        let _ = std::fs::remove_dir_all(&base);
    }
}
