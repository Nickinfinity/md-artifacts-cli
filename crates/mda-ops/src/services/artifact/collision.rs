//! The case-collision rule (D-111): two names that differ only in case are one name.

use std::path::Path;

use mda_core::hash::ContentHash;
use mda_core::naming::case_fold;
use mda_core::ports::ArtifactReader;

use crate::artifact::MAX_ARTIFACT_BYTES;
use crate::{OpError, error};

/// Refuses a new file name that another entry of the folder equals under NFC + lower case, on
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
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct CaseCollisionRule;

impl CaseCollisionRule {
    /// `Ok` when no entry of `dir` (a store-relative folder, `""` for the root) other than `same`
    /// folds to `name`. The error is `file.exists{path, actual}` naming the entry in the way, the
    /// params of the create-time `file.exists`; `path` is `dir/entry` as given.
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
        let want = case_fold(name);
        let Some(hit) = listing
            .files
            .iter()
            .find(|f| Some(f.as_str()) != same && case_fold(f) == want)
        else {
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
        self.judge(reader, dir, name, same).map_err(|mut e| {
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
