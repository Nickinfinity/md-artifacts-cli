//! `leetcode.create` (W6 D-28): the canonical skeleton at a new path, never clobbering. H6.0 stub with
//! the request type; T6.4 implements it.

use mda_core::leetcode::{LeetCodeDifficulty, LeetcodeType, SkeletonInput};
use mda_core::naming::rules::STEM_RULES;
use mda_core::naming::stem::StemTitle;

use crate::OpError;
use crate::artifact::{bad_path, check_dirs, mid_dirs, segments};
use crate::artifact_write::WriteResponse;
use crate::location::Resolved;

use crate::command::{ExecutionContext, OpClass, OpMeta, OpRun, respond};

impl OpMeta for CreateRequest {
    const NAME: &'static str = "leetcode.create";
    const CLASS: OpClass = OpClass::VaultWrite;
}

impl OpRun for CreateRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<serde_json::Value, OpError> {
        respond(create(cx, *self))
    }
}

/// `leetcode.create` params.
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::leetcode_create::CreateRequest = serde_json::from_value(serde_json::json!({
///     "path": "LeetCode/Two_Sum.md", "leetcodeType": "function",
///     "difficulty": "easy"
/// })).unwrap();
/// assert!(r.tags.is_none());
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct CreateRequest {
    pub path: String,
    pub leetcode_type: LeetcodeType,
    pub difficulty: LeetCodeDifficulty,
    #[serde(default)]
    pub algorithm: Option<String>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    /// The optional `## Rules` section text.
    #[serde(default)]
    pub rules: Option<String>,
}

impl From<CreateRequest> for SkeletonInput {
    /// The title is the stem of `path` (D-155): H1 = file name.
    fn from(r: CreateRequest) -> Self {
        SkeletonInput {
            title: StemTitle::parse(&r.path).as_str().to_owned(),
            leetcode_type: r.leetcode_type,
            difficulty: r.difficulty,
            algorithm: r.algorithm,
            tags: r.tags.unwrap_or_default(),
        }
    }
}

/// The create-side path rule shared with `leetcode.write`: segments, mid directories, file stem.
pub(crate) fn check_new_path(
    cx: &ExecutionContext<'_>,
    r: &Resolved,
    path: &str,
) -> Result<(), OpError> {
    let segs = segments(path).map_err(|()| bad_path(path))?;
    check_dirs(cx, &r.place, r.ty.info().dir, mid_dirs(&segs))?;
    let file = path.rsplit('/').next().unwrap_or_default();
    STEM_RULES.judge(file.strip_suffix(".md").unwrap_or(file))?;
    Ok(())
}

/// `leetcode.create` (D-28): a shell over `LeetCodeService::create`.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, leetcode_create};
/// let req: leetcode_create::CreateRequest = serde_json::from_value(serde_json::json!({
///     "path": "LeetCode/x.md", "leetcodeType": "function", "difficulty": "easy"
/// })).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| leetcode_create::create(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn create(cx: &ExecutionContext<'_>, req: CreateRequest) -> Result<WriteResponse, OpError> {
    cx.services.leetcode.create(cx, req)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::artifact::MAX_ARTIFACT_BYTES;
    use crate::testing::Fixture;
    use std::path::Path;

    /// Q-49: rules/tags are unbounded, so the skeleton size is the only bound; refused before any I/O.
    #[test]
    fn oversize_rules_are_refused_and_nothing_is_created() {
        let dir = std::env::temp_dir().join(format!("mda-lc-create-big-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".obsidian")).unwrap();
        std::fs::create_dir_all(dir.join("LeetCode")).unwrap();
        let ctx =
            Fixture::new(Some(crate::Root::new(&dir).unwrap())).with_config_dir(dir.join("cfg"));
        let req = CreateRequest {
            path: "LeetCode/big/x.md".into(),
            leetcode_type: LeetcodeType::Function,
            difficulty: LeetCodeDifficulty::Easy,
            algorithm: None,
            tags: None,
            rules: Some("r".repeat(MAX_ARTIFACT_BYTES as usize + 1)),
        };
        let err = ctx.with(|cx| create(cx, req)).unwrap_err();
        let (file, dir_made) = (
            dir.join("LeetCode/big/x.md").exists(),
            dir.join("LeetCode/big").exists(),
        );
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(err.code, "file.too_large");
        assert_eq!(err.params["path"], "LeetCode/big/x.md");
        assert_eq!(err.params["max"], MAX_ARTIFACT_BYTES.to_string());
        assert!(err.params["size"].parse::<u64>().unwrap() > MAX_ARTIFACT_BYTES);
        assert!(!file && !dir_made);
    }

    /// W4c1: create lands in the injected store, not on disk (the session root is an empty vault).
    #[test]
    fn create_writes_through_the_store() {
        use mda_core::ports::ArtifactReader;
        crate::services::memory::run("lc-create", |cx, store| {
            let req = CreateRequest {
                path: "LeetCode/two-sum.md".into(),
                leetcode_type: LeetcodeType::Function,
                difficulty: LeetCodeDifficulty::Easy,
                algorithm: None,
                tags: None,
                rules: None,
            };
            let r = create(cx, req).unwrap();
            let bytes = store
                .read(Path::new("LeetCode/two-sum.md"), 1 << 20)
                .unwrap();
            assert_eq!(r.hash, mda_core::hash::ContentHash::of(&bytes).as_str());
        });
    }

    /// D-155: the H1 is the stem of `path`; a stem the vault rule refuses writes nothing.
    #[test]
    fn title_is_the_stem_and_a_bad_stem_is_refused() {
        use mda_core::ports::ArtifactReader;
        crate::services::memory::run("lc-create-stem", |cx, store| {
            let mk = |p: &str| CreateRequest {
                path: p.into(),
                leetcode_type: LeetcodeType::Function,
                difficulty: LeetCodeDifficulty::Easy,
                algorithm: None,
                tags: None,
                rules: Some("- one".into()),
            };
            create(cx, mk("LeetCode/Two_Sum.md")).unwrap();
            let b = store
                .read(Path::new("LeetCode/Two_Sum.md"), 1 << 20)
                .unwrap();
            let t = String::from_utf8(b).unwrap();
            assert!(t.contains("---\n# Two_Sum\n") && t.contains("## Rules\n\n- one"));
            for bad in ["LeetCode/a#b.md", "LeetCode/a[b].md", "LeetCode/_a.md"] {
                assert!(create(cx, mk(bad)).is_err(), "{bad}");
                let name = bad.trim_start_matches("LeetCode/");
                assert!(store.read(Path::new(bad), 1 << 20).is_err(), "{name}");
            }
        });
    }
}
