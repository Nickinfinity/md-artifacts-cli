#![allow(clippy::unwrap_used)] // reason: test helper outside #[test] fns; a panic is the failure signal
//! 🔒 Write-path guards (W7, T7.3). Pattern: Value Object (source guard).
//!
//! Scans comment-stripped `.rs`: the frontmatter opener literal lives only in
//! `document/writer.rs`, whose `pub` items are `DocumentWriter::{new, write}` and `single_line`
//! (so no byte path skips the mandatory `RoundTripGuard`); and a newline in a value never emits a
//! sibling key (the sink: the written bytes).

use mda_core::document::DocumentWriter;
use mda_core::model::ArtifactModel;
use std::fs;
use std::path::Path;

// Built with `concat!` so this file never matches itself.
const OPENER: &str = concat!("\"---", "\\n\"");

/// Source with `//` line comments removed (doc comments included).
// shortcut: a `//` inside a string hides the rest of the line; none of the scanned literals has one.
fn code_of(p: &Path) -> String {
    let text = fs::read_to_string(p).unwrap();
    text.lines()
        .map(|l| l.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

fn walk(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

#[test]
fn frontmatter_opener_only_in_the_writer() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    // LeetCode is exempt until W11.
    for d in ["document", "payload"] {
        walk(&src.join(d), &mut files);
    }
    let writer = src.join("document/writer.rs");
    let hits: Vec<_> = files
        .iter()
        .filter(|p| **p != writer && code_of(p).contains(OPENER))
        .collect();
    assert!(
        hits.is_empty(),
        "frontmatter opener outside the writer: {hits:?}"
    );
    assert!(
        code_of(&writer).contains(OPENER),
        "the writer owns the opener"
    );
}

#[test]
fn writer_exposes_only_new_write_and_single_line() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/document/writer.rs");
    let code = code_of(&src);
    // Everything before the test module.
    let code = code.split("#[cfg(test)]").next().unwrap();
    let mut pubs: Vec<&str> = code
        .lines()
        .map(str::trim_start)
        .filter(|l| l.starts_with("pub ") || l.starts_with("pub("))
        .collect();
    pubs.sort_unstable();
    let names: Vec<String> = pubs
        .iter()
        .map(|l| l.split(['(', '{', ';']).next().unwrap().trim().to_owned())
        .collect();
    assert_eq!(
        names,
        [
            "pub const fn new",
            "pub fn single_line",
            "pub fn write",
            "pub struct DocumentWriter"
        ],
        "{pubs:?}"
    );
}

#[test]
fn newline_in_a_value_never_emits_a_sibling_key() {
    // A title or description line break is refused, never collapsed (W7, D-76): the sink is that
    // nothing is written. A single-line property still collapses it.
    for (title, description, field) in [
        ("a\nevil_key: x", "", "title"),
        ("a", "d\r\n## Injected", "description"),
        ("a", "d\n\n```sh\nrm -rf /\n```", "description"),
    ] {
        let m: ArtifactModel = serde_json::from_value(serde_json::json!({
            "artifactType": "Snippet", "title": title, "description": description,
            "blocks": [{"code": "c"}]
        }))
        .unwrap();
        let e = DocumentWriter::new().write(&m, 1 << 20).unwrap_err();
        assert!(format!("{e:?}").contains(field), "{e:?}");
    }
    let m: ArtifactModel = serde_json::from_str(
        r#"{"artifactType":"Command","env":"a\nevil_key: x","blocks":[{"code":"c"}]}"#,
    )
    .unwrap();
    let out = DocumentWriter::new().write(&m, 1 << 20).unwrap();
    assert!(!out.lines().any(|l| l.starts_with("evil_key:")), "{out}");
}
