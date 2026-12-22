#![allow(clippy::unwrap_used)] // reason: test helper outside #[test] fns; a panic is the failure signal
//! Source-grep guard: the old key-order constant is gone; each kind's `PropertySchema` owns the order (W6).
//!
//! Pattern: Value Object (source guard). Scans comment-stripped `.rs` under `src/` and `tests/`;
//! the symbol is built with `concat!` so this file never matches itself.

use std::fs;
use std::path::Path;

const SYMBOL: &str = concat!("FRONTMATTER_", "KEY_ORDER");

fn walk(dir: &Path, hits: &mut Vec<String>) {
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            walk(&p, hits);
        } else if p.extension().is_some_and(|x| x == "rs") {
            let text = fs::read_to_string(&p).unwrap();
            for (n, line) in text.lines().enumerate() {
                // shortcut: line comments only, a `//` inside a string hides a hit; no such use of the symbol.
                let code = line.split("//").next().unwrap_or("");
                if code.contains(SYMBOL) {
                    hits.push(format!("{}:{}", p.display(), n + 1));
                }
            }
        }
    }
}

#[test]
fn no_old_key_order_const() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut hits = Vec::new();
    walk(&root.join("src"), &mut hits);
    walk(&root.join("tests"), &mut hits);
    assert!(hits.is_empty(), "old key-order symbol still used: {hits:?}");
}
