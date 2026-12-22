//! The case-collision rule (D-111): two names that differ only in case are one name.

use std::path::Path;

use mda_core::hash::ContentHash;
use mda_core::naming::case_fold;
use mda_core::ports::{ArtifactReader, DirListing};

use crate::artifact::MAX_ARTIFACT_BYTES;
use crate::{OpError, error};

/// Refuses a new file or folder name that another entry of the folder equals under NFC + lower case, on
/// every OS (spec §14.1b). Pattern: Specification (needs a folder listing, so not a `NameRule`).
///
/// # Examples
///
/// ```
/// use mda_core::ports::{FileWriter, ArtifactReader};
/// use mda_ops::{Root, services::{StoreFactory, memory::MemoryStoreFactory, artifact::CaseCollisionRule}};
/// let root = Root::new(&std::env::temp_dir()).unwrap();
/// let f = MemoryStoreFactory::default();
/// f.seed(&root).create_new("Snippets/hello.md".as_ref(), b"x").unwrap();
/// let store = f.store(&root);
/// let e = CaseCollisionRule.judge(&*store, "Snippets", "Hello.md", None).unwrap_err();
/// assert_eq!((e.code, e.params["path"].as_str()), ("file.exists", "Snippets/hello.md"));
/// assert!(CaseCollisionRule.judge(&*store, "Snippets", "Hello.md", Some("hello.md")).is_ok());
/// // a new folder `SNIPPETS` beside `Snippets` collides; the existing folder itself is used
/// let e = CaseCollisionRule.judge_dir(&*store, "", "SNIPPETS").unwrap_err();
/// assert_eq!(e.params["path"], "Snippets");
/// assert!(CaseCollisionRule.judge_dir(&*store, "", "Snippets").is_ok());
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct CaseCollisionRule;

impl CaseCollisionRule {
    /// `Ok` when no entry of `dir` (a store-relative folder, `""` for the root) other than `same`
    /// folds to `name`. The error is `file.exists{path, actual}` naming the entry in the way, the
    /// params of the create-time `file.exists`; `path` is `dir/entry` as given (`actual` only for a
    /// file: a folder has no hash).
    pub fn judge(
        &self,
        reader: &dyn ArtifactReader,
        dir: &str,
        name: &str,
        same: Option<&str>,
    ) -> Result<(), OpError> {
        // An unlistable folder (missing, blocked) has no collision; the create's own error follows.
        let Ok(listing) = reader.list(Path::new(dir)) else {
            return Ok(());
        };
        Self::refuse(reader, dir, Self::hit(&listing, name, same))
    }

    /// [`Self::judge`] for a directory segment `name` of `dir` (W13, D-186): a folder that exists
    /// under exactly this name is used, never judged (a vault may already hold `a/` and `A/`); a
    /// new one is refused when another entry folds equal. Exact names, not the file system's
    /// lookup, so the answer is the same on a case-insensitive OS.
    pub fn judge_dir(
        &self,
        reader: &dyn ArtifactReader,
        dir: &str,
        name: &str,
    ) -> Result<(), OpError> {
        let Ok(listing) = reader.list(Path::new(dir)) else {
            return Ok(());
        };
        if listing.dirs.iter().any(|d| d == name) {
            return Ok(());
        }
        Self::refuse(reader, dir, Self::hit(&listing, name, None))
    }

    /// The first entry (folder or file) of `listing` other than `same` that folds to `name`.
    fn hit<'a>(listing: &'a DirListing, name: &str, same: Option<&str>) -> Option<&'a String> {
        let want = case_fold(name);
        listing
            .dirs
            .iter()
            .chain(&listing.files)
            .find(|f| Some(f.as_str()) != same && case_fold(f) == want)
    }

    /// `file.exists{path, actual?}` for the entry `hit` of `dir`, else `Ok`.
    fn refuse(reader: &dyn ArtifactReader, dir: &str, hit: Option<&String>) -> Result<(), OpError> {
        let Some(hit) = hit else {
            return Ok(());
        };
        let rel = if dir.is_empty() {
            hit.clone()
        } else {
            format!("{dir}/{hit}")
        };
        let mut e = OpError::new(error::FILE_EXISTS).with("path", &rel);
        if let Ok(b) = reader.read(Path::new(&rel), MAX_ARTIFACT_BYTES) {
            e = e.with("actual", ContentHash::of(&b).as_str());
        }
        Err(e)
    }

    /// [`Self::judge`] for the store path `rel` of a file whose virtual path is `virt`: the folder
    /// is `rel`'s, the error names the entry by its virtual folder (D-1).
    pub fn judge_at(
        &self,
        reader: &dyn ArtifactReader,
        rel: &str,
        virt: &str,
        same: Option<&str>,
    ) -> Result<(), OpError> {
        let (dir, name) = rel.rsplit_once('/').unwrap_or(("", rel));
        Self::virtual_path(self.judge(reader, dir, name, same), virt)
    }

    /// [`Self::judge_dir`] for the store path `rel` of a directory whose virtual path is `virt`.
    pub fn judge_dir_at(
        &self,
        reader: &dyn ArtifactReader,
        rel: &str,
        virt: &str,
    ) -> Result<(), OpError> {
        let (dir, name) = rel.rsplit_once('/').unwrap_or(("", rel));
        Self::virtual_path(self.judge_dir(reader, dir, name), virt)
    }

    /// Re-roots a refusal's `path` on `virt`'s folder: the entry keeps its name.
    fn virtual_path(r: Result<(), OpError>, virt: &str) -> Result<(), OpError> {
        r.map_err(|mut e| {
            let entry = e
                .params
                .get("path")
                .map(|p| p.rsplit('/').next().unwrap_or(p));
            if let (Some(entry), Some((vdir, _))) = (entry, virt.rsplit_once('/')) {
                let p = format!("{vdir}/{entry}");
                e.params.insert("path".into(), p);
            }
            e
        })
    }
}
