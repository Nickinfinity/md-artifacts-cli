//! Write commands through the real binary: input paths (`-`, files), usage errors, exit codes.
#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)] // reason: tests fail loudly

mod common;
use common::{copy_tree, run};

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/vault");
const MODEL: &str = r#"{"artifactType":"Template","title":"n","blocks":[{"language":"ts","code":"export const x = 1;"}]}"#;

/// A fresh vault copy; the caller removes it.
fn vault(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("mda-cw-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    copy_tree(std::path::Path::new(FIXTURE), &d);
    d
}

/// The content hash `artifact show --json` reports for `rel`.
fn hash_of(v: &str, rel: &str) -> String {
    let out = run(&["--vault", v, "artifact", "show", rel, "--json"], b"");
    let j: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    j.get("hash").and_then(|h| h.as_str()).unwrap().to_owned()
}

#[test]
fn model_from_stdin_creates_file() {
    let d = vault("stdin");
    let v = d.to_str().unwrap();
    let out = run(
        &[
            "--vault",
            v,
            "artifact",
            "new",
            "Templates/n.md",
            "--model",
            "-",
        ],
        MODEL.as_bytes(),
    );
    assert_eq!(out.status.code(), Some(0), "{:?}", out.stderr);
    assert!(d.join("Templates/n.md").is_file());
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn block_without_code_file_is_a_usage_error() {
    let d = vault("usage");
    let v = d.to_str().unwrap();
    let before = std::fs::read(d.join("Templates/edit.md")).unwrap();
    let out = run(
        &[
            "--vault",
            v,
            "artifact",
            "patch",
            "Templates/edit.md",
            "--hash",
            "h",
            "--block",
            "0",
            "--heading",
            "x",
        ],
        b"",
    );
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(std::fs::read(d.join("Templates/edit.md")).unwrap(), before);
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn missing_model_file_is_bad_request() {
    let d = vault("nomodel");
    let v = d.to_str().unwrap();
    let out = run(
        &[
            "--vault",
            v,
            "artifact",
            "new",
            "Templates/n.md",
            "--model",
            "/no/such/model.json",
        ],
        b"",
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stderr).starts_with("op.bad_request:"),
        "{:?}",
        out.stderr
    );
    assert!(!d.join("Templates/n.md").exists());
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn patch_code_from_stdin() {
    let d = vault("patch");
    let v = d.to_str().unwrap();
    let h = hash_of(v, "Templates/edit.md");
    let out = run(
        &[
            "--vault",
            v,
            "artifact",
            "patch",
            "Templates/edit.md",
            "--hash",
            &h,
            "--code-file",
            "-",
        ],
        b"export const <VK-name> = 2;",
    );
    assert_eq!(out.status.code(), Some(0), "{:?}", out.stderr);
    let text = std::fs::read_to_string(d.join("Templates/edit.md")).unwrap();
    assert!(text.contains("= 2;"), "{text}");
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn rm_with_wrong_hash_conflicts_and_keeps_file() {
    let d = vault("rm");
    let v = d.to_str().unwrap();
    let out = run(
        &[
            "--vault",
            v,
            "artifact",
            "rm",
            "Templates/edit.md",
            "--hash",
            "deadbeef",
        ],
        b"",
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stderr).starts_with("file.conflict:"),
        "{:?}",
        out.stderr
    );
    assert!(d.join("Templates/edit.md").is_file());
    std::fs::remove_dir_all(d).unwrap();
}

/// `artifact repair-title` sets the H1 to the stem, prints the wrote line, and keeps the description.
#[test]
fn repair_title_sets_the_h1_to_the_stem() {
    let d = std::env::temp_dir().join(format!("mda-cw-{}-repair", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let titles = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/vault_titles");
    copy_tree(std::path::Path::new(titles), &d);
    let v = d.to_str().unwrap();
    let h = hash_of(v, "Snippets/Shout.md");
    let out = run(
        &[
            "--vault",
            v,
            "artifact",
            "repair-title",
            "Snippets/Shout.md",
            "--expected-hash",
            &h,
        ],
        b"",
    );
    assert_eq!(out.status.code(), Some(0), "{:?}", out.stderr);
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.starts_with("wrote Snippets/Shout.md  "), "{text}");
    let now = std::fs::read_to_string(d.join("Snippets/Shout.md")).unwrap();
    assert!(now.contains("---\n# Shout\nWrong case title\n"), "{now}");
    std::fs::remove_dir_all(d).unwrap();
}

/// `artifact block add` / `delete` print the wrote line; deleting down to one block renames the note.
#[test]
fn block_add_and_delete_promote_through_the_cli() {
    let d = std::env::temp_dir().join(format!("mda-cw-{}-block", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let blocks = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/vault_blocks");
    copy_tree(std::path::Path::new(blocks), &d);
    let v = d.to_str().unwrap();
    let h = hash_of(v, "Snippets/solo.md");
    let out = run(
        &[
            "--vault",
            v,
            "artifact",
            "block",
            "add",
            "Snippets/solo.md",
            "--hash",
            &h,
            "--heading",
            "Extra",
            "--code-file",
            "-",
        ],
        b"pwd",
    );
    assert_eq!(out.status.code(), Some(0), "{:?}", out.stderr);
    assert!(
        String::from_utf8(out.stdout)
            .unwrap()
            .starts_with("wrote Snippets/solo.md  ")
    );
    let h = hash_of(v, "Snippets/solo.md");
    let out = run(
        &[
            "--vault",
            v,
            "artifact",
            "block",
            "delete",
            "Snippets/solo.md",
            "--hash",
            &h,
            "--index",
            "0",
        ],
        b"",
    );
    assert_eq!(out.status.code(), Some(0), "{:?}", out.stderr);
    assert!(
        String::from_utf8(out.stdout)
            .unwrap()
            .starts_with("wrote Snippets/Extra.md  ")
    );
    assert!(!d.join("Snippets/solo.md").exists());
    std::fs::remove_dir_all(d).unwrap();
}
