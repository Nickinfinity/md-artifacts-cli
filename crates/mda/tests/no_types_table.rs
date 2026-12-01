//! Source-grep guard: no `TYPES` / `TypeInfo` identifier outside `mda-core/src/kinds/`; the
//! `KindRegistry` is the one table of artifact types.
//!
//! Pattern: Value Object (source guard). It scans **comment-stripped** source (`//`, `/* */`,
//! so `///` docs and their doctests are removed) over `crates/*/src/**/*.rs` and
//! `crates/*/tests/**/*.rs`; string literals (raw strings included) and char literals are blanked too.
//! A hit is a whole-word identifier, reported as `path:line`. Exempt: `leetcode/skeleton.rs`
//! (its own test-local `const TYPES`) and this file.

use std::path::{Path, PathBuf};

const EXEMPT: [&str; 3] = [
    "crates/mda-core/src/kinds/",
    "crates/mda-core/src/leetcode/skeleton.rs",
    "crates/mda/tests/no_types_table.rs",
];

// `code_text` is the char-state scanner of crates/mda-core/tests/no_key_literals.rs, condensed
// (test crates cannot share code).

/// Source with comments, strings and chars blanked (newlines kept for line numbers).
fn code_text(src: &str) -> String {
    let c: Vec<char> = src.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let at = |k: usize| c.get(k).copied();
    while let Some(ch) = at(i) {
        match (ch, at(i + 1)) {
            ('/', Some('/')) => {
                while at(i).is_some_and(|x| x != '\n') {
                    i += 1;
                }
            }
            ('/', Some('*')) => {
                let mut nest = 0;
                while let Some(x) = at(i) {
                    match (x, at(i + 1)) {
                        ('/', Some('*')) => {
                            nest += 1;
                            i += 2;
                        }
                        ('*', Some('/')) => {
                            nest -= 1;
                            i += 2;
                            if nest == 0 {
                                break;
                            }
                        }
                        _ => {
                            if x == '\n' {
                                out.push('\n');
                            }
                            i += 1;
                        }
                    }
                }
            }
            ('r', Some('#' | '"'))
                if !i
                    .checked_sub(1)
                    .and_then(at)
                    .is_some_and(|p| p.is_alphanumeric() || p == '_') =>
            {
                // raw string `r#"…"#`: skip to `"` followed by the same number of `#`.
                let mut j = i + 1;
                let mut hashes = 0;
                while at(j) == Some('#') {
                    hashes += 1;
                    j += 1;
                }
                if at(j) != Some('"') {
                    out.push(ch);
                    i += 1;
                    continue;
                }
                j += 1;
                while let Some(x) = at(j) {
                    if x == '"' && (1..=hashes).all(|k| at(j + k) == Some('#')) {
                        j += 1 + hashes;
                        break;
                    }
                    if x == '\n' {
                        out.push('\n');
                    }
                    j += 1;
                }
                i = j;
            }
            ('"', _) => {
                i += 1;
                while let Some(x) = at(i) {
                    if x == '"' {
                        break;
                    }
                    if x == '\\' {
                        i += 1;
                    }
                    if at(i) == Some('\n') {
                        out.push('\n');
                    }
                    i += 1;
                }
                i += 1;
            }
            ('\'', _) => {
                if at(i + 1) == Some('\\') && at(i + 3) == Some('\'') {
                    i += 4;
                } else if at(i + 2) == Some('\'') {
                    i += 3;
                } else {
                    i += 1;
                }
            }
            _ => {
                out.push(ch);
                i += 1;
            }
        }
    }
    out
}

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

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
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
