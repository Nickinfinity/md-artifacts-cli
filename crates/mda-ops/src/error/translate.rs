//! `ErrorTranslator`: the one mapping from the storage ports' `StoreError` to the wire `OpError`
//! (W4a, §4.4 "error mapping"). Bodies: T4.4.

use std::path::Path;

use mda_core::hash::ContentHash;
use mda_core::ports::{ArtifactReader, StoreError};
use mda_vault::Root;

use super::{
    CONFIG_INVALID, CONFIG_LOCATION_INVALID, FILE_CONFLICT, FILE_EXISTS, FILE_NOT_REGULAR,
    FILE_TOO_LARGE, IO_FAILED, OpError, PATH_NOT_DIR, PATH_NOT_FOUND, PATH_OUTSIDE_ROOT,
    VAULT_NOT_OBSIDIAN, WALK_LIMIT, shown,
};

/// Maps every `StoreError` variant to its protocol code and params, vault-relative. Pattern:
/// Adapter (storage errors → wire errors).
///
/// # Examples
///
/// ```
/// use mda_ops::{Root, error::ErrorTranslator};
/// use mda_vault::VaultError;
/// let root = Root::new(&std::env::temp_dir()).unwrap();
/// let e = ErrorTranslator.at_root(VaultError::NotFound { path: root.path().join("Snippets/x.md") }, &root);
/// assert_eq!(e.params["path"], "Snippets/x.md");
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct ErrorTranslator;

impl ErrorTranslator {
    /// Map an error from an op that holds `root`: every `path` param becomes vault-relative POSIX;
    /// a path not under the root (an `OutsideRoot` candidate is client text) is echoed as given.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_ops::{Root, error::ErrorTranslator};
    /// use mda_vault::VaultError;
    /// let root = Root::new(&std::env::temp_dir()).unwrap();
    /// let e = ErrorTranslator.at_root(VaultError::OutsideRoot { path: "../etc/passwd".into() }, &root);
    /// assert_eq!(e.params["path"], "../etc/passwd");
    /// ```
    pub fn at_root(&self, mut e: StoreError, root: &Root) -> OpError {
        // `Limit` carries no path (the whole walk is refused); every other variant is relativized.
        if let StoreError::OutsideRoot { path }
        | StoreError::NotFound { path }
        | StoreError::TooLarge { path, .. }
        | StoreError::NotRegular { path }
        | StoreError::Conflict { path, .. }
        | StoreError::Exists { path }
        | StoreError::NotDir { path }
        | StoreError::NotObsidian { path }
        | StoreError::ConfigInvalid { path }
        | StoreError::Io { path, .. } = &mut e
            && let Ok(rel) = path.strip_prefix(root.path())
        {
            let posix: Vec<_> = rel
                .components()
                .map(|c| c.as_os_str().to_string_lossy())
                .collect();
            *path = posix.join("/").into();
        }
        self.rootless(e)
    }

    /// [`Self::at_root`] for a file named by a **virtual** path (spec §15): the `path` param
    /// becomes `virt`, so no physical or location-dependent name reaches a client.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_ops::{Root, error::ErrorTranslator};
    /// use mda_vault::VaultError;
    /// let root = Root::new(&std::env::temp_dir()).unwrap();
    /// let e = ErrorTranslator.at_virtual(VaultError::NotFound { path: root.path().join("Lib/x.md") }, &root, "Snippets/x.md");
    /// assert_eq!(e.params["path"], "Snippets/x.md");
    /// ```
    pub fn at_virtual(&self, e: StoreError, root: &Root, virt: &str) -> OpError {
        let mut o = self.at_root(e, root);
        if let Some(p) = o.params.get_mut("path") {
            virt.clone_into(p);
        }
        o
    }

    /// Map a create-time error: `file.exists` also carries `actual`, the hash of the file in the way
    /// (read through `reader`, bounded), so a client can retry as a replace. `path` names `virt` (D-1).
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_core::ports::FileWriter;
    /// use mda_ops::{Root, error::ErrorTranslator, services::{StoreFactory, memory::MemoryStoreFactory}};
    /// use mda_vault::VaultError;
    /// let root = Root::new(&std::env::temp_dir()).unwrap();
    /// let f = MemoryStoreFactory::default();
    /// f.seed(&root).create_new("a.md".as_ref(), b"x").unwrap();
    /// let e = VaultError::Exists { path: root.path().join("a.md") };
    /// let o = ErrorTranslator.exists_actual(&*f.store(&root), &root, "a.md".as_ref(), "Snippets/a.md", e);
    /// assert_eq!((o.code, o.params["path"].as_str()), ("file.exists", "Snippets/a.md"));
    /// assert_eq!(o.params["actual"].len(), 64);
    /// ```
    pub fn exists_actual(
        &self,
        reader: &dyn ArtifactReader,
        root: &Root,
        rel: &Path,
        virt: &str,
        e: StoreError,
    ) -> OpError {
        let exists = matches!(e, StoreError::Exists { .. });
        let op = self.at_virtual(e, root, virt);
        if !exists {
            return op;
        }
        match reader.read(rel, crate::artifact::MAX_ARTIFACT_BYTES) {
            Ok(b) => op.with("actual", ContentHash::of(&b).as_str()),
            Err(_) => op,
        }
    }

    /// A `rename_new` error with virtual paths (D-1): `Exists` names the target (`new_virt`, plus
    /// `actual`); any other error names the target when it carries the target's physical path
    /// `new_rel`, else the source `src_virt`.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_ops::{Root, error::ErrorTranslator, services::{StoreFactory, memory::MemoryStoreFactory}};
    /// use mda_vault::VaultError;
    /// let root = Root::new(&std::env::temp_dir()).unwrap();
    /// let f = MemoryStoreFactory::default();
    /// let e = VaultError::NotFound { path: root.path().join("Lib/b.md") };
    /// let o = ErrorTranslator.renamed(&*f.store(&root), &root, "Snippets/a.md", "Lib/b.md", "Snippets/b.md", e);
    /// assert_eq!(o.params["path"], "Snippets/b.md");
    /// ```
    pub fn renamed(
        &self,
        reader: &dyn ArtifactReader,
        root: &Root,
        src_virt: &str,
        new_rel: &str,
        new_virt: &str,
        e: StoreError,
    ) -> OpError {
        if matches!(e, StoreError::Exists { .. }) {
            return self.exists_actual(reader, root, Path::new(new_rel), new_virt, e);
        }
        let mut op = self.at_root(e, root);
        let virt = if op.params.get("path").is_some_and(|p| p == new_rel) {
            new_virt
        } else {
            src_virt
        };
        if let Some(p) = op.params.get_mut("path") {
            virt.clone_into(p);
        }
        op
    }

    /// For root-less errors only (`Root::new` on the user's own `--vault`): the path is the user's.
    // ponytail: paths become params via display(), lossy on non-UTF-8 names; carry raw bytes if a
    // client ever needs to round-trip such a name.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_ops::error::ErrorTranslator;
    /// use mda_vault::VaultError;
    /// let e = ErrorTranslator.rootless(VaultError::Exists { path: "/v/a.md".into() });
    /// assert_eq!(e.code, "file.exists");
    /// ```
    pub fn rootless(&self, e: StoreError) -> OpError {
        match e {
            StoreError::OutsideRoot { path } => {
                OpError::new(PATH_OUTSIDE_ROOT).with("path", shown(&path))
            }
            StoreError::NotFound { path } => {
                OpError::new(PATH_NOT_FOUND).with("path", shown(&path))
            }
            StoreError::TooLarge { path, size, max } => OpError::new(FILE_TOO_LARGE)
                .with("path", shown(&path))
                .with("size", size.to_string())
                .with("max", max.to_string()),
            StoreError::NotRegular { path } => {
                OpError::new(FILE_NOT_REGULAR).with("path", shown(&path))
            }
            StoreError::Conflict {
                path,
                expected,
                actual,
            } => OpError::new(FILE_CONFLICT)
                .with("path", shown(&path))
                .with("expected", expected)
                .with("actual", actual),
            StoreError::Exists { path } => OpError::new(FILE_EXISTS).with("path", shown(&path)),
            StoreError::NotDir { path } => OpError::new(PATH_NOT_DIR).with("path", shown(&path)),
            StoreError::NotObsidian { path } => {
                OpError::new(VAULT_NOT_OBSIDIAN).with("path", shown(&path))
            }
            StoreError::ConfigInvalid { path } => {
                OpError::new(CONFIG_INVALID).with("path", shown(&path))
            }
            StoreError::LocationInvalid { ty, reason } => OpError::new(CONFIG_LOCATION_INVALID)
                .with("type", ty)
                .with("reason", reason),
            StoreError::Limit { limit, max } => OpError::new(WALK_LIMIT)
                .with("limit", limit.as_str())
                .with("max", max.to_string()),
            StoreError::Io { path, kind } => OpError::new(IO_FAILED)
                .with("path", shown(&path))
                .with("kind", kind.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mda_vault::VaultError;

    fn root() -> Root {
        Root::new(&std::env::temp_dir()).unwrap()
    }

    #[test]
    fn outside_candidate_echoed() {
        let e = ErrorTranslator.at_root(
            VaultError::OutsideRoot {
                path: "../etc/passwd".into(),
            },
            &root(),
        );
        assert_eq!(
            serde_json::to_value(&e).unwrap(),
            serde_json::json!({"code": "path.outside_root", "params": {"path": "../etc/passwd"}})
        );
    }

    #[test]
    fn virtual_path_replaces_path() {
        let r = root();
        let e = ErrorTranslator.at_virtual(
            VaultError::NotFound {
                path: r.path().join("Lib/x.md"),
            },
            &r,
            "Snippets/x.md",
        );
        assert_eq!(
            serde_json::to_value(&e).unwrap(),
            serde_json::json!({"code": "path.not_found", "params": {"path": "Snippets/x.md"}})
        );
    }

    #[test]
    fn every_variant_has_its_pinned_json() {
        // Exact wire shape per variant (code + every param key), not a comparison with
        // `vault_error*`: those delegate here since W4a.
        use serde_json::json;
        let a = || std::path::PathBuf::from("/q/a");
        let cases: Vec<(VaultError, serde_json::Value)> = vec![
            (
                VaultError::OutsideRoot {
                    path: "../x".into(),
                },
                json!({"code": "path.outside_root", "params": {"path": "../x"}}),
            ),
            (
                VaultError::NotFound { path: a() },
                json!({"code": "path.not_found", "params": {"path": "/q/a"}}),
            ),
            (
                VaultError::TooLarge {
                    path: a(),
                    size: 2,
                    max: 1,
                },
                json!({"code": "file.too_large", "params": {"path": "/q/a", "size": "2", "max": "1"}}),
            ),
            (
                VaultError::NotRegular { path: a() },
                json!({"code": "file.not_regular", "params": {"path": "/q/a"}}),
            ),
            (
                VaultError::Conflict {
                    path: a(),
                    expected: "e".into(),
                    actual: "b".into(),
                },
                json!({"code": "file.conflict", "params": {"path": "/q/a", "expected": "e", "actual": "b"}}),
            ),
            (
                VaultError::Exists { path: a() },
                json!({"code": "file.exists", "params": {"path": "/q/a"}}),
            ),
            (
                VaultError::NotDir { path: a() },
                json!({"code": "path.not_dir", "params": {"path": "/q/a"}}),
            ),
            (
                VaultError::NotObsidian { path: a() },
                json!({"code": "vault.not_obsidian", "params": {"path": "/q/a"}}),
            ),
            (
                VaultError::ConfigInvalid { path: a() },
                json!({"code": "config.invalid", "params": {"path": "/q/a"}}),
            ),
            (
                VaultError::LocationInvalid {
                    ty: "T".into(),
                    reason: "r",
                },
                json!({"code": "config.location_invalid", "params": {"type": "T", "reason": "r"}}),
            ),
            (
                VaultError::Limit {
                    limit: mda_vault::WalkLimit::Depth,
                    max: 3,
                },
                json!({"code": "walk.limit", "params": {"limit": "depth", "max": "3"}}),
            ),
            (
                VaultError::Io {
                    path: a(),
                    kind: std::io::ErrorKind::Other,
                },
                json!({"code": "io.failed", "params": {"path": "/q/a", "kind": std::io::ErrorKind::Other.to_string()}}),
            ),
        ];
        for (e, want) in cases {
            assert_eq!(
                serde_json::to_value(ErrorTranslator.rootless(e)).unwrap(),
                want
            );
        }
        let r = root();
        let rel = VaultError::NotFound {
            path: r.path().join("Snippets/x.md"),
        };
        assert_eq!(
            ErrorTranslator.at_root(rel, &r).params["path"],
            "Snippets/x.md"
        );
    }
}
