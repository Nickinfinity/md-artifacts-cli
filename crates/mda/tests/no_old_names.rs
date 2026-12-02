#![allow(clippy::unwrap_used)] // reason: test-only fs walk; a panic is a test failure
//! Regression guard (D-46, D-50): the FT-01 names are the only names. The parser's folder-type
//! fallback makes a missed rename silent, so this scan is the check.
//!
//! Pattern: Value Object (source guard). It scans **raw** text, comments and strings included
//! (clap help and the English table live in strings), for the old type / folder tokens
//! `AIAgentsConfig` / `AIAgentsConf` (whole words) and the old disk key `artifactType:` at a line
//! start (a real newline or a `\n` escape), in `crates/*/{src,tests}/**/*.rs` and the data files
//! (fixtures, op cases, `conformance/` read as bytes, `spec/*.md`, `AGENTS.md`). The wire
//! field `"artifactType"` (D-41) never matches: it is quoted. Exempt: this file and the PROTOCOL
//! §7 changelog (history).

use std::path::{Path, PathBuf};

const OLD_TOKENS: [&str; 2] = ["AIAgentsConfig", "AIAgentsConf"];
const OLD_KEY: &str = "artifactType:";

fn word_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Whole-word hits of `tok` in `text` (byte offsets).
fn words(text: &[u8], tok: &str) -> Vec<usize> {
    let t = tok.as_bytes();
    (0..text.len().saturating_sub(t.len() - 1))
        .filter(|&i| text.get(i..i + t.len()) == Some(t))
        .filter(|&i| i == 0 || !text.get(i - 1).copied().is_some_and(word_char))
        .filter(|&i| !text.get(i + t.len()).copied().is_some_and(word_char))
        .collect()
}

/// `artifactType:` at a line start: after a real newline, a `\n` escape, or the file start.
fn old_keys(text: &[u8]) -> Vec<usize> {
    let k = OLD_KEY.as_bytes();
    (0..text.len().saturating_sub(k.len() - 1))
        .filter(|&i| text.get(i..i + k.len()) == Some(k))
        .filter(|&i| {
            i == 0
                || text.get(i - 1) == Some(&b'\n')
                || text.get(i.saturating_sub(2)..i) == Some(b"\\n")
        })
        .collect()
}

fn line_of(text: &[u8], at: usize) -> usize {
    text.iter().take(at).filter(|&&b| b == b'\n').count() + 1
}

fn files(dir: &Path, ext: Option<&str>, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            files(&p, ext, out);
        } else if ext.is_none_or(|x| p.extension().is_some_and(|y| y == x)) {
            out.push(p);
        }
    }
}

/// PROTOCOL.md without its §7 changelog (from `## 7.` to `## 8.`).
fn protocol_without_changelog(text: &[u8]) -> Vec<u8> {
    let s = String::from_utf8_lossy(text);
    match (s.find("\n## 7."), s.find("\n## 8.")) {
        (Some(a), Some(b)) if a < b => {
            let kept_lines = "\n".repeat(s[a..b].matches('\n').count());
            format!("{}{kept_lines}{}", &s[..a], &s[b..]).into_bytes()
        }
        _ => text.to_vec(),
    }
}

#[test]
fn scanner_matches_words_and_line_start_keys() {
    let src = b"AIAgentsConf/x AIAgentsConfigX x_AIAgentsConf \"artifactType\": a\nartifactType: b\\nartifactType: c";
    assert_eq!(words(src, "AIAgentsConf"), [0]);
    assert_eq!(old_keys(src).len(), 2);
}

#[test]
fn no_old_names_anywhere() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut code = Vec::new();
    for e in std::fs::read_dir(root.join("crates")).unwrap().flatten() {
        for sub in ["src", "tests"] {
            files(&e.path().join(sub), Some("rs"), &mut code);
        }
    }
    let mut data = Vec::new();
    for d in [
        "crates/mda/tests/fixtures",
        "crates/mda/tests/op_cases",
        "conformance",
    ] {
        files(&root.join(d), None, &mut data);
    }
    files(&root.join("spec"), Some("md"), &mut data);
    data.push(root.join("AGENTS.md"));

    let mut report = Vec::new();
    let rel = |p: &Path| {
        p.strip_prefix(&root)
            .unwrap_or(p)
            .to_string_lossy()
            .replace('\\', "/")
    };
    for f in code.iter().chain(&data) {
        let r = rel(f);
        if r == "crates/mda/tests/no_old_names.rs" {
            continue;
        }
        let mut text = std::fs::read(f).unwrap();
        if r == "spec/PROTOCOL.md" {
            text = protocol_without_changelog(&text);
        }
        let mut hits: Vec<usize> = OLD_TOKENS.iter().flat_map(|t| words(&text, t)).collect();
        hits.extend(old_keys(&text));
        report.extend(
            hits.into_iter()
                .map(|at| format!("{r}:{}", line_of(&text, at))),
        );
    }
    assert!(report.is_empty(), "old FT-01 names:\n{}", report.join("\n"));
}
