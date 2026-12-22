//! W7d (spec §9): the defaults fence is ```` ```yaml VKs ```` only. A pre-W7d ```` ```vks ```` fence or an
//! untagged ```` ```yaml ```` fence holding `VK-` keys is not read as defaults; a real YAML code
//! snippet is not read as defaults either.
#![allow(clippy::unwrap_used)] // reason: setup helpers outside #[test] fns

use std::fs;
use std::path::PathBuf;

use mda_ops::artifact::{ReadRequest, read};
use mda_ops::{Root, testing::Fixture};

fn vault(files: &[(&str, &str)]) -> (PathBuf, Fixture) {
    let d = std::env::temp_dir().join(format!("mda-defaults-fence-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join(".obsidian")).unwrap();
    for (rel, text) in files {
        let p = d.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
    }
    let d = d.canonicalize().unwrap();
    let ctx = Fixture::new(Some(Root::new(&d).unwrap()));
    (d, ctx)
}

const OLD: &str =
    "---\nMDArtifact_Type: Snippet\n---\n\n```js\nf(<VK-a>)\n```\n\nvars:\n```vks\nVK-a: x\n```\n";
const UNTAGGED: &str =
    "---\nMDArtifact_Type: Snippet\n---\n\n```js\nf(<VK-a>)\n```\n\nvars:\n```yaml\nVK-a: x\n```\n";
const TAGGED: &str = "---\nMDArtifact_Type: Snippet\n---\n\n```js\nf(<VK-a>)\n```\n\nvars:\n```yaml VKs\nVK-a: x\n```\n";
const COMPOSE: &str = "---\nMDArtifact_Type: Snippet\n---\n\n```yaml\nservices:\n  app:\n    image: <VK-image>\n```\n";

#[test]
fn only_yaml_vks_supplies_defaults() {
    let (d, ctx) = vault(&[
        ("Snippets/old.md", OLD),
        ("Snippets/untagged.md", UNTAGGED),
        ("Snippets/tagged.md", TAGGED),
        ("Snippets/compose.md", COMPOSE),
    ]);
    let vars = |p: &str| {
        let r = ctx
            .with(|cx| read(cx, ReadRequest { path: p.into() }))
            .unwrap();
        serde_json::to_value(&r.artifact.vars).unwrap()
    };
    let x = serde_json::json!([{"name": "VK-a", "defaultValue": "x"}]);
    // A fenced file's top-level vars are its declared defaults only (R-25(1)): none here.
    let empty = serde_json::json!([]);
    assert_eq!(vars("Snippets/tagged.md"), x);
    assert_eq!(vars("Snippets/old.md"), empty);
    assert_eq!(vars("Snippets/untagged.md"), empty);
    let compose = ctx
        .with(|cx| {
            read(
                cx,
                ReadRequest {
                    path: "Snippets/compose.md".into(),
                },
            )
        })
        .unwrap();
    assert!(compose.artifact.code.starts_with("services:"));

    let _ = fs::remove_dir_all(d);
}
