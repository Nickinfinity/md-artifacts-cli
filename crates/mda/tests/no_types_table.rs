//! Source-grep guard: no `TYPES` / `TypeInfo` identifier outside `mda-core/src/kinds/`; the
//! `KindRegistry` is the one table of artifact types.
//!
//! Pattern: Value Object (source guard). It scans **comment-stripped** source (`//`, `/* */`,
//! so `///` docs and their doctests are removed) over `crates/*/src/**/*.rs` and
//! `crates/*/tests/**/*.rs`; string literals (raw strings included) and char literals are blanked too.
//! A hit is a whole-word identifier, reported as `path:line`. Exempt: `leetcode/skeleton.rs`
//! (its own test-local `const TYPES`) and this file.

use source_scan::rs_files;
use std::path::Path;

const EXEMPT: [&str; 3] = [
    "crates/mda-core/src/kinds/",
    "crates/mda-core/src/leetcode/skeleton.rs",
    "crates/mda/tests/no_types_table.rs",
];

mod source_scan;
use source_scan::code_text;

/// The line numbers of every whole-word `TYPES` / `TypeInfo` in code position.
fn hits(src: &str) -> Vec<usize> {
    let mut found = Vec::new();
    for (n, line) in code_text(src).lines().enumerate() {
        let words = line.split(|ch: char| !(ch.is_alphanumeric() || ch == '_'));
        if words.into_iter().any(|w| w == "TYPES" || w == "TypeInfo") {
            found.push(n + 1);
        }
    }
    found
}

#[test]
fn scanner_sees_code_not_comments_or_strings() {
    let src = "// TYPES\n/// TypeInfo\nlet a = \"TYPES\";\nlet b = TYPES;\nlet c = MY_TYPES;\nlet d: TypeInfo;\nlet e = r#\"\" TYPES \"#;\nlet f = 1;\nlet g = TYPES;\n";
    assert_eq!(hits(src), [4, 6, 9]);
}

#[test]
fn no_types_table_outside_kinds() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for sub in ["src", "tests"] {
        if let Ok(rd) = std::fs::read_dir(root.join("crates")) {
            for e in rd.flatten() {
                rs_files(&e.path().join(sub), &mut files);
            }
        }
    }
    files.sort();
    let mut report = Vec::new();
    for f in files {
        let rel = f
            .strip_prefix(&root)
            .unwrap_or(&f)
            .to_string_lossy()
            .replace('\\', "/");
        if EXEMPT.iter().any(|x| rel.starts_with(x)) {
            continue;
        }
        let src = std::fs::read_to_string(&f).unwrap_or_default();
        report.extend(hits(&src).into_iter().map(|l| format!("{rel}:{l}")));
    }
    assert!(
        report.is_empty(),
        "TYPES / TypeInfo outside kinds/:\n{}",
        report.join("\n")
    );
}
