#![allow(clippy::indexing_slicing, clippy::unwrap_used)] // test-only helpers: scanner cursor is bounds-checked; fs walk panics are test failures
//! Regression guard: the CLI sources hold no artifact type name or type folder literal outside
//! tests (they come from the engine's registry / `mda_ops` re-exports).
//!
//! Pattern: Value Object (source guard). Scans **comment-stripped** source of
//! `src/cli/**/*.rs`: comments, attributes and `#[cfg(test)]` modules are skipped; a literal
//! matches only as a whole quoted string. The scanner below is copied from
//! `crates/mda-core/tests/no_key_literals.rs` (test dirs cannot share code across crates).

const LITERALS: &[&str] = &[
    "Snippet",
    "AIAgentsInstructions",
    "Command",
    "Template",
    "Variables",
    "AIPrompt",
    "LeetCode",
    // `AIAgentsInstructions` is both the type and the folder name (listed once above)
    "Snippets",
    "Commands",
    "Templates",
    "AIPrompts",
];

/// Char-state scanner: one small method per lexical form.
struct Scanner {
    c: Vec<char>,
    i: usize,
    line: usize,
    depth: usize,
    test_pending: bool,
    test_depth: Option<usize>,
    out: Vec<(usize, String)>,
}

impl Scanner {
    fn at(&self, k: usize) -> Option<char> {
        self.c.get(self.i + k).copied()
    }

    /// Advance one char, counting lines.
    fn bump(&mut self) {
        if self.at(0) == Some('\n') {
            self.line += 1;
        }
        self.i += 1;
    }

    fn keep(&mut self, line: usize, s: String) {
        if self.test_depth.is_none() {
            self.out.push((line, s));
        }
    }

    fn skip_line_comment(&mut self) {
        while self.at(0).is_some_and(|x| x != '\n') {
            self.i += 1;
        }
    }

    fn skip_block_comment(&mut self) {
        let mut nest = 0;
        while self.i < self.c.len() {
            match (self.at(0), self.at(1)) {
                (Some('/'), Some('*')) => {
                    nest += 1;
                    self.i += 2;
                }
                (Some('*'), Some('/')) => {
                    nest -= 1;
                    self.i += 2;
                    if nest == 0 {
                        return;
                    }
                }
                _ => self.bump(),
            }
        }
    }

    /// Skip `#[...]` / `#![...]`, bracket-matched, strings inside included (exempt).
    fn skip_attribute(&mut self) {
        let tail: String = self.c[self.i..self.c.len().min(self.i + 12)]
            .iter()
            .collect();
        self.test_pending |= tail == "#[cfg(test)]";
        let mut b = 0;
        while let Some(x) = self.at(0) {
            self.bump();
            match x {
                '[' => b += 1,
                ']' => {
                    b -= 1;
                    if b == 0 {
                        return;
                    }
                }
                _ => {}
            }
        }
    }

    fn brace(&mut self, open: bool) {
        if open {
            self.depth += 1;
            if std::mem::take(&mut self.test_pending) {
                self.test_depth = Some(self.depth);
            }
        } else {
            if self.test_depth == Some(self.depth) {
                self.test_depth = None;
            }
            self.depth = self.depth.saturating_sub(1);
        }
    }

    /// `r"..."` / `r#"..."#` at the cursor; false when it is only an identifier.
    fn raw_string(&mut self) -> bool {
        if self.i > 0 && (self.c[self.i - 1].is_alphanumeric() || self.c[self.i - 1] == '_') {
            return false;
        }
        let mut hashes = 0;
        while self.at(1 + hashes) == Some('#') {
            hashes += 1;
        }
        if self.at(1 + hashes) != Some('"') {
            return false;
        }
        let start = self.line;
        self.i += 2 + hashes;
        let mut s = String::new();
        while let Some(x) = self.at(0) {
            if x == '"' && (1..=hashes).all(|k| self.at(k) == Some('#')) {
                self.i += 1 + hashes;
                break;
            }
            s.push(x);
            self.bump();
        }
        self.keep(start, s);
        true
    }

    fn string(&mut self) {
        let start = self.line;
        let mut s = String::new();
        self.i += 1;
        while let Some(x) = self.at(0) {
            if x == '"' {
                break;
            }
            if x == '\\' {
                s.push(x);
                self.i += 1;
            }
            if let Some(y) = self.at(0) {
                s.push(y);
            }
            self.bump();
        }
        self.i += 1;
        self.keep(start, s);
    }

    /// Char literal (so `'"'` opens no string); a lifetime has no closing quote and is left alone.
    fn skip_char(&mut self) {
        if self.at(1) == Some('\\') && self.at(3) == Some('\'') {
            self.i += 4;
        } else if self.at(2) == Some('\'') {
            self.i += 3;
        } else {
            self.i += 1;
        }
    }

    fn run(mut self) -> Vec<(usize, String)> {
        while let Some(ch) = self.at(0) {
            match (ch, self.at(1)) {
                ('/', Some('/')) => self.skip_line_comment(),
                ('/', Some('*')) => self.skip_block_comment(),
                ('#', Some('[' | '!')) => self.skip_attribute(),
                ('r', Some('"' | '#')) if self.raw_string() => {}
                ('"', _) => self.string(),
                ('\'', _) => self.skip_char(),
                _ => {
                    match ch {
                        '{' => self.brace(true),
                        '}' => self.brace(false),
                        _ => {}
                    }
                    self.bump();
                }
            }
        }
        self.out
    }
}

/// Every string literal in code position, outside attributes and `#[cfg(test)]` modules.
fn code_strings(src: &str) -> Vec<(usize, String)> {
    Scanner {
        c: src.chars().collect(),
        i: 0,
        line: 1,
        depth: 0,
        test_pending: false,
        test_depth: None,
        out: Vec::new(),
    }
    .run()
}

fn rs_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

#[test]
fn scanner_strips_comments_and_test_modules() {
    let src = "// \"Snippet\"\nconst A: &str = \"Command\";\n#[cfg(test)]\nmod t { const B: &str = \"Template\"; }\n";
    let got: Vec<String> = code_strings(src).into_iter().map(|(_, s)| s).collect();
    assert_eq!(got, ["Command"]);
}

#[test]
fn cli_sources_hold_no_type_or_folder_literals() {
    let mut files = Vec::new();
    rs_files(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/cli"),
        &mut files,
    );
    assert!(files.len() > 10, "scan found too few files");
    let mut hits = Vec::new();
    for f in files {
        let src = std::fs::read_to_string(&f).unwrap();
        for (line, s) in code_strings(&src) {
            if LITERALS.contains(&s.as_str()) {
                hits.push(format!("{}:{line} \"{s}\"", f.display()));
            }
        }
    }
    assert!(
        hits.is_empty(),
        "type/folder literals in CLI:\n{}",
        hits.join("\n")
    );
}
