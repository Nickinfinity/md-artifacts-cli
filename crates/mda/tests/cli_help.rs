//! `--help` text that a client needs to write a request without reading the engine (W13 CLI trials).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // reason: tests

mod common;
use common::run;

fn help(args: &[&str]) -> String {
    let out = run(args, b"");
    assert_eq!(out.status.code(), Some(0), "{:?}", out.stderr);
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn model_help_lists_every_model_field() {
    let fields = [
        "artifactType",
        "title",
        "description",
        "tags",
        "blocks",
        "heading",
        "language",
        "code",
        "vars",
        "value",
        "layout",
        "payload",
        "regions",
        "notes",
        "rule",
        "index",
        "sugDir",
        "extension",
        "outputFileName",
        "provider",
        "model",
        "version",
        "target",
        "env",
    ];
    for cmd in [
        ["artifact", "new"],
        ["artifact", "update"],
        ["artifact", "rename"],
    ] {
        let h = help(&[cmd[0], cmd[1], "--help"]);
        for f in fields {
            assert!(
                h.contains(&format!("`{f}`")),
                "{cmd:?} --help lacks `{f}`:\n{h}"
            );
        }
    }
}

#[test]
fn leetcode_write_help_points_at_the_exercise_and_layout_shape() {
    let h = help(&["leetcode", "write", "--help"]);
    assert!(
        h.contains("§10") && h.contains("leetcode read --layout"),
        "{h}"
    );
}

#[test]
fn prefill_file_source_needs_a_file_name() {
    let out = run(
        &[
            "artifact",
            "prefill",
            "--source",
            "file",
            "--type",
            "Snippet",
            "--text-file",
            "-",
        ],
        b"x",
    );
    assert_eq!(out.status.code(), Some(2), "{:?}", out);
    assert!(String::from_utf8_lossy(&out.stderr).contains("--file-name"));
}
