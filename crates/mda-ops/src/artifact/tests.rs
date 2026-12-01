use super::*;
use crate::Ctx;
use crate::error;
use mda_core::registry::ArtifactType;

/// 🔒 W5 A2 #8: a never-closing frontmatter at exactly the cap is a bounded row, one byte
/// more is `file.too_large`; neither row carries body text. (Generated here: fixtures are
/// orchestrator-owned and the op-case harness cannot synthesize files.)
#[test]
fn leetcode_tree_hostile_size_pair() {
    let dir = std::env::temp_dir().join(format!("mda-tree-hostile-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join(".obsidian")).unwrap();
    std::fs::create_dir_all(dir.join("LeetCode")).unwrap();
    let head = "---\nartifactType: LeetCode\nSECRET: ";
    let pad = |n: usize| format!("{head}{}", "x".repeat(n - head.len()));
    std::fs::write(dir.join("LeetCode/at.md"), pad(MAX_ARTIFACT_BYTES as usize)).unwrap();
    std::fs::write(
        dir.join("LeetCode/over.md"),
        pad(MAX_ARTIFACT_BYTES as usize + 1),
    )
    .unwrap();
    let ctx = Ctx::new(Some(crate::Root::new(&dir).unwrap())).with_config_dir(dir.join("cfg"));
    let req = TreeRequest {
        artifact_type: ArtifactType::LeetCode,
        dir: None,
    };
    let t = crate::command::with_ctx(&ctx, |cx| tree(cx, req)).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let json = serde_json::to_string(&t).unwrap();
    assert!(!json.contains("SECRET") && !json.contains("xxxx"));
    assert_eq!(
        t.files[0].error.as_ref().unwrap().code,
        "leetcode.not_exercise"
    );
    assert_eq!(t.files[1].error.as_ref().unwrap().code, "file.too_large");
}

/// W4c1 test first: `artifact.tree` lists the seeded memory store while the `Ctx` root is an
/// empty vault on disk (red while the op still lists through `mda_vault::list_dir`).
#[test]
fn tree_lists_the_seeded_store() {
    use mda_core::ports::FileWriter;
    let t = crate::services::memory::run("tree-seed", |cx, store| {
        let md = "---\nartifactType: Snippet\ntitle: Seeded\n---\n\n```ts\nx\n```\n";
        store
            .create_new("Snippets/a.md".as_ref(), md.as_bytes())
            .unwrap();
        let req = TreeRequest {
            artifact_type: ArtifactType::Snippet,
            dir: None,
        };
        tree(cx, req).unwrap()
    });
    assert_eq!(t.files.len(), 1);
    assert_eq!(t.files[0].path, "Snippets/a.md");
    assert_eq!(t.files[0].title.as_deref(), Some("Seeded"));
}

#[test]
fn leetcode_path_accepts_only_the_leetcode_type() {
    assert_eq!(
        leetcode_path("LeetCode/ex.md").unwrap(),
        ArtifactType::LeetCode
    );
    assert_eq!(
        leetcode_path("LeetCode/a/b.md").unwrap(),
        ArtifactType::LeetCode
    );
    for p in [
        "Snippets/a.md",
        "LeetCode/ex.txt",
        "LeetCode/../x.md",
        "LeetCode",
        "x.md",
    ] {
        let e = leetcode_path(p).unwrap_err();
        assert_eq!(e.code, error::ARTIFACT_BAD_PATH, "{p}");
        assert_eq!(e.params.get("path").map(String::as_str), Some(p));
    }
}
