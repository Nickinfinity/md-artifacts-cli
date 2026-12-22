#![allow(clippy::unwrap_used)] // reason: test helper outside #[test] fns; a panic is the failure signal
//! Source-grep guard (D-104): the old `Mode` name check and its `check(name, max)` helper are gone
//! from `src/naming/` and `src/naming.rs`; the rule chains judge names (W8).
//!
//! Pattern: Value Object (source guard). Scans comment-stripped source; the symbols are built with
//! `concat!` so this file never matches itself.

use std::fs;
use std::path::Path;

const SYMBOLS: [&str; 2] = [
    concat!("Mo", "de::"),
    concat!("fn che", "ck(name: &str, max: usize"),
];

fn walk(path: &Path, hits: &mut Vec<String>) {
    if path.is_dir() {
        for e in fs::read_dir(path).unwrap() {
            walk(&e.unwrap().path(), hits);
        }
    } else if path.extension().is_some_and(|x| x == "rs") {
        for (n, line) in fs::read_to_string(path).unwrap().lines().enumerate() {
            // shortcut: line comments only, a `//` inside a string hides a hit; none uses these symbols.
            let code = line.split("//").next().unwrap_or("");
            if SYMBOLS.iter().any(|s| code.contains(s)) {
                hits.push(format!("{}:{}", path.display(), n + 1));
            }
        }
    }
}

#[test]
fn no_mode_name_check_in_naming() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut hits = Vec::new();
    walk(&src.join("naming"), &mut hits);
    walk(&src.join("naming.rs"), &mut hits);
    assert!(
        hits.is_empty(),
        "old name-check symbol still used: {hits:?}"
    );
}
