#![allow(clippy::unwrap_used)] // reason: test-only fs walk; a panic is a test failure
//! Regression guard (D-46, D-50): the FT-01 names are the only names. The parser's folder-type
//! fallback makes a missed rename silent, so this scan is the check.
//!
//! Pattern: Value Object (source guard). It scans **raw** text, comments and strings included
//! (clap help and the English table live in strings), for the old type / folder tokens
//! `AIAgentsConfig` / `AIAgentsConf` (whole words) and the old disk key `artifactType:` at a line
//! start (a real newline or a `\n` escape), in `crates/*/{src,tests}/**/*.rs` and the data files
//! (fixtures, op cases, `conformance/` read as bytes, `spec/*.md`, `AGENTS.md`). The wire
//! field `"artifactType"` (D-41) never matches: it is quoted. W6 adds the old unprefixed disk keys
//! (`extension`, `provider`, `model`, `version`, `env`, `target`, `index`, `language`) at a line
//! start **inside frontmatter blocks** only (`---` to `---`, real or `\n`-escaped newlines), since
//! `version:` / `index:` are ordinary text in fences and TOML; `title` / `description` (W7),
//! and the LeetCode keys (W11) are not old yet. W7 adds `title:` and `description:`
//! (the body holds them now: an H1 and plain lines) the same way. W11 adds the old LeetCode keys
//! `leetcodeType:`, `difficulty:`, `status:`, `algorithm:` the same way and drops the `leetcode`
//! path exemption of `title:` (the exercise's title is its H1 too). W10 adds `paths:` the same way (no
//! exemption: it was never a LeetCode key). W7 also bans the old flag spelling
//! `%%oa:` everywhere (the flags are `%%MD:` now); `.rs` files are scanned comment-stripped (a
//! `//` to the end of the line goes, so a doc comment may name the old spelling). `spec/**` and
//! `AGENTS.md` are scanned for **every** frontmatter block, the fenced examples included (other
//! `.md` files only for their leading block). Exempt: this file and the PROTOCOL §7 changelog
//! (history).

use std::path::{Path, PathBuf};

const OLD_TOKENS: [&str; 2] = ["AIAgentsConfig", "AIAgentsConf"];
const OLD_KEY: &str = "artifactType:";
const OLD_W6_KEYS: [&str; 8] = [
    "extension:",
    "provider:",
    "model:",
    "version:",
    "env:",
    "target:",
    "index:",
    "language:",
];

const OLD_W7_KEYS: [&str; 2] = ["title:", "description:"];
/// W11 (D-155): the LeetCode frontmatter keys are `LeetCode_*` now.
const OLD_W11_KEYS: [&str; 4] = ["leetcodeType:", "difficulty:", "status:", "algorithm:"];
/// W10 (D-55, D-134): `paths:` left the frontmatter; a member's `MDArtifact_SugDir` replaces it.
const OLD_W10_KEYS: [&str; 1] = ["paths:"];
const OLD_FLAG: &str = "%%oa:";

/// `text` with every `//` comment (to the end of its line) blanked, newlines kept so line numbers
/// hold. Naive on purpose: a `//` inside a string hides the rest of that line (a sound guard
/// needs the hit to come first on its line).
fn without_line_comments(text: &[u8]) -> Vec<u8> {
    text.split(|&b| b == b'\n')
        .map(|l| find(l, b"//").map_or(l, |c| l.get(..c).unwrap_or(l)))
        .collect::<Vec<_>>()
        .join(&b'\n')
}

/// Hits of the old flag spelling (raw substring).
fn old_flags(text: &[u8]) -> Vec<usize> {
    let k = OLD_FLAG.as_bytes();
    (0..text.len().saturating_sub(k.len() - 1))
        .filter(|&i| text.get(i..i + k.len()) == Some(k))
        .collect()
}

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

/// Byte ranges of frontmatter blocks: `---` + newline (real or `\n`) at the text start or after a
/// quote / newline, up to the next newline + `---`.
fn fm_blocks(text: &[u8]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(off) = find(text.get(i..).unwrap_or_default(), b"---") {
        let at = i + off;
        let opens = at == 0
            || matches!(text.get(at - 1), Some(b'"' | b'\n'))
            || (at >= 2 && text.get(at - 2..at) == Some(b"\\n"));
        let body = at + 3;
        let nl = if text.get(body) == Some(&b'\n') {
            1
        } else if matches!(text.get(body..body + 2), Some(b"\r\n" | b"\\n")) {
            2
        } else {
            0
        };
        if !opens || nl == 0 {
            i = at + 3;
            continue;
        }
        let start = body + nl;
        let close = [&b"\n---"[..], &b"\\n---"[..]]
            .iter()
            .filter_map(|c| find(text.get(start..).unwrap_or_default(), c))
            .min();
        let end = close.map_or(text.len(), |c| start + c);
        out.push((start, end));
        i = (end + 4).min(text.len());
    }
    out
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

/// The old `keys` at a line start inside a frontmatter block.
fn old_fm_keys(text: &[u8], blocks: &[(usize, usize)], keys: &[&str]) -> Vec<usize> {
    let mut hits = Vec::new();
    for &(s, e) in blocks {
        for k in keys {
            let k = k.as_bytes();
            hits.extend((s..e.saturating_sub(k.len() - 1)).filter(|&i| {
                text.get(i..i + k.len()) == Some(k)
                    && (i == s
                        || text.get(i - 1) == Some(&b'\n')
                        || text.get(i.saturating_sub(2)..i) == Some(b"\\n"))
            }));
        }
    }
    hits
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
fn old_flags_are_found_outside_comments_only() {
    let src = b"let a = 1; // %%oa:start%%\nlet s = \"%%oa:end%%\";\n";
    assert!(old_flags(src).len() == 2);
    assert_eq!(old_flags(&without_line_comments(src)).len(), 1);
}

#[test]
fn w6_keys_only_inside_frontmatter_blocks() {
    let src = b"x = \"---\\nindex: true\\nMDArtifact_Index: true\\n---\\n```\\nversion: 1\\n```\"\n---\nenv: a\n---\nmodel: b\n";
    let hits = old_fm_keys(src, &fm_blocks(src), &OLD_W6_KEYS);
    assert_eq!(hits.len(), 2, "{hits:?}");
}

#[test]
fn w7_keys_only_inside_frontmatter_blocks() {
    let src = b"x = \"---\\ntitle: a\\nMDArtifact_Type: Snippet\\n---\\n# title: b\\n```\\ndescription: 1\\n```\"\n---\ndescription: d\n---\n";
    let hits = old_fm_keys(src, &fm_blocks(src), &OLD_W7_KEYS);
    assert_eq!(hits.len(), 2, "{hits:?}");
}

#[test]
fn w10_paths_only_inside_frontmatter_blocks() {
    let src = b"x = \"---\\npaths: [a]\\nMDArtifact_Type: Template\\n---\\n```\\npaths: b\\n```\"\n---\npaths:\n  - c\n---\nnot paths: here\n";
    let hits = old_fm_keys(src, &fm_blocks(src), &OLD_W10_KEYS);
    assert_eq!(hits.len(), 2, "{hits:?}");
}

#[test]
fn w11_old_leetcode_keys_only_inside_frontmatter_blocks() {
    let src = b"x = \"---\\nMDArtifact_Type: LeetCode\\ndifficulty: easy\\n---\\n```\\nstatus: x\\n```\"\n---\ntitle: T\nleetcodeType: function\n---\nnot status: here\nalgorithm: x\n";
    let blocks = fm_blocks(src);
    assert_eq!(old_fm_keys(src, &blocks, &OLD_W11_KEYS).len(), 2);
    assert_eq!(old_fm_keys(src, &blocks, &OLD_W7_KEYS).len(), 1);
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
        hits.extend(old_flags(&if r.ends_with(".rs") {
            without_line_comments(&text)
        } else {
            text.clone()
        }));
        let every_block = r.starts_with("spec/") || r == "AGENTS.md";
        let blocks = if r.ends_with(".md") && !every_block {
            fm_blocks(&text)
                .into_iter()
                .take(1)
                .filter(|b| b.0 <= 5)
                .collect()
        } else {
            fm_blocks(&text)
        };
        hits.extend(old_fm_keys(&text, &blocks, &OLD_W6_KEYS));
        hits.extend(old_fm_keys(&text, &blocks, &OLD_W7_KEYS));
        hits.extend(old_fm_keys(&text, &blocks, &OLD_W11_KEYS));
        hits.extend(old_fm_keys(&text, &blocks, &OLD_W10_KEYS));
        report.extend(
            hits.into_iter()
                .map(|at| format!("{r}:{}", line_of(&text, at))),
        );
    }
    assert!(report.is_empty(), "old FT-01 names:\n{}", report.join("\n"));
}

/// W8 (D-93, D-106): `default_stem` is gone from `crates/*/src` and `slugify` is called only by
/// `naming.rs` / `naming/` (its owner) and `index/builder.rs` (`IndexBuilder::slug_link`, the index link paths; W10).
/// Scans `.rs` comment-stripped, whole words.
fn w8_name_hits(rel: &str, text: &[u8]) -> Vec<usize> {
    let code = without_line_comments(text);
    let mut hits = words(&code, "default_stem");
    let slug_ok = rel.starts_with("crates/mda-core/src/naming/")
        || rel == "crates/mda-core/src/naming.rs"
        || rel == "crates/mda-core/src/index/builder.rs";
    if !slug_ok {
        hits.extend(words(&code, "slugify"));
    }
    hits
}

#[test]
fn w8_scanner_flags_old_stem_and_stray_slugify() {
    let src = b"let a = default_stem(t); // default_stem\nlet b = slugify(t);\nlet c = default_stem_rule;";
    assert_eq!(w8_name_hits("crates/mda-ops/src/x.rs", src).len(), 2);
    assert_eq!(
        w8_name_hits("crates/mda-core/src/index/builder.rs", src).len(),
        1
    );
}

#[test]
fn no_default_stem_and_no_stray_slugify() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut src = Vec::new();
    for e in std::fs::read_dir(root.join("crates")).unwrap().flatten() {
        files(&e.path().join("src"), Some("rs"), &mut src);
    }
    let mut report = Vec::new();
    for f in &src {
        let r = f
            .strip_prefix(&root)
            .unwrap_or(f)
            .to_string_lossy()
            .replace('\\', "/");
        let text = std::fs::read(f).unwrap();
        report.extend(
            w8_name_hits(&r, &text)
                .into_iter()
                .map(|at| format!("{r}:{}", line_of(&text, at))),
        );
    }
    assert!(report.is_empty(), "W8 name guard:\n{}", report.join("\n"));
}
