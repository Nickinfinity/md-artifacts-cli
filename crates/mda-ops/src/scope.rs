//! The shared vault walk over every type directory (`scope`), the file reference and the apply cap.

use crate::command::ExecutionContext;
use mda_core::kinds::KindRegistry;

use crate::OpError;
use crate::vars::walk_types;

/// Most entries one apply takes.
pub const MAX_APPLY_FILES: usize = 10_000;

/// One file to act on: its vault-relative path and the hash the plan read.
///
/// Pattern: DTO (file reference).
///
/// # Examples
///
/// ```
/// let f: mda_ops::scope::FileRef = serde_json::from_value(serde_json::json!({"path": "Snippets/a.md", "hash": "h"})).unwrap();
/// assert_eq!(f.path, "Snippets/a.md");
/// ```
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct FileRef {
    pub path: String,
    pub hash: String,
}

/// Walk every type's location (spec §11, D-10) with one shared budget; visits carry virtual paths,
/// per-file failures reach `visit`, caps refuse the call (`walk.limit`).
pub(crate) fn scope(
    cx: &ExecutionContext<'_>,
    visit: impl FnMut(&str, Result<Vec<u8>, OpError>),
) -> Result<(), OpError> {
    walk_types(
        cx,
        &KindRegistry::all()
            .iter()
            .map(|k| k.descriptor().artifact_type)
            .collect::<Vec<_>>(),
        visit,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Fixture;

    #[test]
    fn scope_visits_every_fixture_file() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../mda/tests/fixtures/vault");
        let ctx = Fixture::new(Some(
            mda_vault::Root::new(std::path::Path::new(root)).unwrap(),
        ));
        let mut n = 0;
        ctx.with(|cx| scope(cx, |_, _| n += 1)).unwrap();
        assert_eq!(n, 26);
    }

    #[test]
    fn scope_walks_the_memory_stores_not_the_disk() {
        use mda_core::ports::FileWriter;
        crate::services::memory::run("scope", |cx, store| {
            for p in ["Snippets/a.md", "Commands/b.md"] {
                store.create_new(p.as_ref(), b"x").unwrap();
            }
            let mut seen = Vec::new();
            scope(cx, |p, r| seen.push((p.to_owned(), r.unwrap()))).unwrap();
            seen.sort();
            assert_eq!(
                seen,
                [
                    ("Commands/b.md".to_owned(), b"x".to_vec()),
                    ("Snippets/a.md".to_owned(), b"x".to_vec())
                ]
            );
        });
    }
}
