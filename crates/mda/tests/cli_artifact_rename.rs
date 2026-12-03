//! `mda artifact rename`: human output and the symlink sinks (real binary, temp vault copies).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // reason: tests

mod common;
use common::{copy_tree, run};

const VAULT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/vault");
#[cfg(unix)]
const HELLO: &str = "00198fc3cdefcd56f98520f49628bfc9ee9500045ae0c5bf9b0045a432852523";
const WIDGET: &str = "48191d7cfe68f207c29c59cd3f9ab42b5b6dbe7e8e8e8fa8a7181b26518b0e2a";

fn temp_vault(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("mda-rn-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    copy_tree(std::path::Path::new(VAULT), &d);
    d
}

#[test]
fn human_prints_wrote_and_index_link_warning() {
    let d = temp_vault("human");
    let out = run(
        &[
            "--vault",
            d.to_str().unwrap(),
            "artifact",
            "rename",
            "Templates/sub/widget.md",
            "Templates/sub/w2.md",
            "--hash",
            WIDGET,
        ],
        b"",
    );
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(
        text.contains(&format!("wrote Templates/sub/w2.md  {WIDGET}")),
        "{text}"
    );
    // Warnings go to stderr (`print::warnings`).
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.contains("rename.index_link"), "{err}");
    assert!(err.contains("an index links the old name"), "{err}");
    assert!(d.join("Templates/sub/w2.md").exists());
    assert!(!d.join("Templates/sub/widget.md").exists());
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn human_update_links_prints_updated_rows_and_rewrites() {
    let d = temp_vault("upd");
    let out = run(
        &[
            "--vault",
            d.to_str().unwrap(),
            "artifact",
            "rename",
            "Templates/sub/widget.md",
            "Templates/sub/w2.md",
            "--hash",
            WIDGET,
            "--update-links",
        ],
        b"",
    );
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(
        text.contains("updated Templates/index.md  c065ad53"),
        "{text}"
    );
    assert!(
        text.contains("updated Templates/sub/nested-index.md  66e91666"),
        "{text}"
    );
    assert!(String::from_utf8(out.stderr).unwrap().is_empty());
    let idx = std::fs::read_to_string(d.join("Templates/index.md")).unwrap();
    assert!(idx.contains("[Widget](sub/w2.md)"), "{idx}");
    let _ = std::fs::remove_dir_all(d);
}

// Symlink sinks: Unix only (its callers are gated too).
#[cfg(unix)]
fn rename_through(
    link: &str,
    target: &std::path::Path,
    d: &std::path::Path,
) -> std::process::Output {
    std::os::unix::fs::symlink(target, d.join(link)).unwrap();
    run(
        &[
            "--vault",
            d.to_str().unwrap(),
            "artifact",
            "rename",
            "Snippets/hello.md",
            &format!("{link}/x.md"),
            "--hash",
            HELLO,
        ],
        b"",
    )
}

#[cfg(unix)]
#[test]
fn symlink_out_of_vault_is_refused_and_nothing_lands() {
    let d = temp_vault("out");
    let outside = std::env::temp_dir().join(format!("mda-rn-{}-outside", std::process::id()));
    let _ = std::fs::remove_dir_all(&outside);
    std::fs::create_dir_all(&outside).unwrap();
    let out = rename_through("Snippets/out", &outside, &d);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("path.outside_root"));
    assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 0);
    assert!(d.join("Snippets/hello.md").exists());
    let _ = std::fs::remove_dir_all(d);
    let _ = std::fs::remove_dir_all(outside);
}

#[cfg(unix)]
#[test]
fn symlink_to_other_type_dir_is_bad_path_and_nothing_lands() {
    let d = temp_vault("pin");
    let before = std::fs::read_dir(d.join("Templates")).unwrap().count();
    let out = rename_through("Snippets/link", std::path::Path::new("../Templates"), &d);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("artifact.bad_path"));
    assert!(!d.join("Templates/x.md").exists());
    assert_eq!(
        std::fs::read_dir(d.join("Templates")).unwrap().count(),
        before
    );
    assert!(d.join("Snippets/hello.md").exists());
    let _ = std::fs::remove_dir_all(d);
}
