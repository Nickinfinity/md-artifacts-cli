#![allow(dead_code)] // shared by several test crates; each uses only part of it
#![allow(clippy::indexing_slicing)] // scanner cursor is bounds-checked by `at`/`len` (test-only helper)
#![allow(clippy::unwrap_used)] // test-only helpers: an fs walk failure is a test failure
//! Shared source scanner for the source-grep guards (D-170): `no_key_literals` (core + CLI),
//! `no_types_table`, `architecture`. Included with `mod source_scan;` (a subdirectory, so Cargo
//! builds no binary for it) and, from `mda-core/tests`, with `#[path]`.
//!
//! Pattern: Value Object (source guard). std only, no `syn`: a char-state scanner that knows
//! comments, string, raw-string and char literals and `#[cfg(test)]` modules.

use std::path::{Path, PathBuf};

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
pub fn code_strings(src: &str) -> Vec<(usize, String)> {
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

/// Every `.rs` file under `dir`, recursively (a missing dir yields nothing).
pub fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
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

/// Source with comments, strings and chars blanked (newlines kept for line numbers).
pub fn code_text(src: &str) -> String {
    mask(src, false)
}

/// Like `code_text`, but `///` doc lines stay verbatim (the doc-pairing scan reads them).
pub fn code_text_docs(src: &str) -> String {
    mask(src, true)
}

fn mask(src: &str, keep_docs: bool) -> String {
    let c: Vec<char> = src.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let at = |k: usize| c.get(k).copied();
    while let Some(ch) = at(i) {
        match (ch, at(i + 1)) {
            ('/', Some('/')) => {
                let doc = keep_docs && at(i + 2) == Some('/') && at(i + 3) != Some('/');
                while let Some(x) = at(i).filter(|&x| x != '\n') {
                    if doc {
                        out.push(x);
                    }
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

fn delta(t: &str, open: char, close: char) -> i32 {
    t.matches(open).count() as i32 - t.matches(close).count() as i32
}

/// Marks a skipped `#[cfg(test)]` item in `live_lines` (resets doc pairing).
const SKIPPED: &str = "<skipped>";

/// Trimmed comment-stripped lines (`///` kept) outside `#[cfg(test)]` items, module or not.
fn live_lines(src: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let (mut depth, mut pending) = (0i32, false);
    let mut skip: Option<(i32, bool)> = None;
    for (n, raw) in code_text_docs(src).lines().enumerate() {
        let mut t = raw.trim();
        let braces = delta(t, '{', '}');
        if let Some((base, opened)) = skip {
            depth += braces;
            let opened = opened || depth > base;
            skip = if (opened && depth <= base) || (!opened && t.contains(';')) {
                None
            } else {
                Some((base, opened))
            };
            continue;
        }
        if let Some(rest) = t.strip_prefix("#[cfg(test)]") {
            pending = true;
            t = rest.trim();
        }
        if pending && (t.is_empty() || t.starts_with("#[") || t.starts_with("///")) {
            continue;
        }
        if pending {
            pending = false;
            depth += braces;
            let done = (t.contains('{') && braces == 0) || (braces <= 0 && t.contains(';'));
            if !done {
                skip = Some((depth - braces, braces > 0));
            }
            out.push((n + 1, SKIPPED.to_string()));
            continue;
        }
        depth += braces;
        out.push((n + 1, t.to_string()));
    }
    out
}

fn ident(s: &str) -> String {
    s.chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect()
}

/// `pub struct` / `pub trait` outside tests whose `///` doc has no `Pattern:` line: `(line, name)`.
pub fn undocumented_items(src: &str) -> Vec<(usize, String)> {
    let (mut docs, mut attr, mut out) = (Vec::<String>::new(), 0i32, Vec::new());
    for (n, t) in live_lines(src) {
        if attr > 0 {
            attr += delta(&t, '[', ']');
        } else if t.starts_with("///") {
            docs.push(t);
        } else if t.starts_with("#[") || t.starts_with("#![") {
            attr = delta(&t, '[', ']').max(0);
        } else if !t.is_empty() {
            let name = t
                .strip_prefix("pub struct ")
                .or_else(|| t.strip_prefix("pub trait "));
            if let Some(name) = name.map(ident).filter(|x| !x.is_empty())
                && !docs.iter().any(|d| d.contains("Pattern:"))
            {
                out.push((n, name));
            }
            docs.clear();
        }
    }
    out
}

const DENIED: [&str; 4] = ["Mutex", "RwLock", "Cell", "RefCell"];

/// Denied statics outside tests (D-173): `(line, name, why)`.
pub fn bad_statics(src: &str) -> Vec<(usize, String, String)> {
    let live = live_lines(src);
    let mut out = Vec::new();
    for (k, (n, t)) in live.iter().enumerate() {
        if t.starts_with("thread_local!") {
            out.push((*n, "thread_local".into(), "thread_local".into()));
        }
        let t: &str = t;
        let t = t
            .strip_prefix("pub")
            .map_or(t, |r| match r.strip_prefix('(') {
                Some(v) => v.split_once(')').map_or(t, |(_, after)| after.trim_start()),
                None => r.trim_start(),
            });
        let Some(rest) = t.strip_prefix("static ") else {
            continue;
        };
        let (is_mut, rest) = rest
            .strip_prefix("mut ")
            .map_or((false, rest), |r| (true, r));
        let name = ident(rest);
        if is_mut {
            out.push((*n, name.clone(), "static mut".into()));
        }
        // the type: from `:` to `=` / `;`, possibly over several lines
        let mut ty = rest
            .split_once(':')
            .map_or(String::new(), |(_, r)| r.to_string());
        for (_, more) in live.iter().skip(k + 1).take(5) {
            if ty.contains('=') || ty.contains(';') {
                break;
            }
            ty.push_str(more);
        }
        let ty = ty.split(['=', ';']).next().unwrap_or("");
        let word = ty
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .find(|w| w.starts_with("Atomic") || DENIED.contains(w));
        if let Some(w) = word {
            out.push((*n, name, w.to_string()));
        }
    }
    out
}

/// Lines where `word` appears as a whole identifier in code position.
pub fn names_word(src: &str, word: &str) -> Vec<usize> {
    code_text(src)
        .lines()
        .enumerate()
        .filter(|(_, l)| {
            l.split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .any(|w| w == word)
        })
        .map(|(n, _)| n + 1)
        .collect()
}
