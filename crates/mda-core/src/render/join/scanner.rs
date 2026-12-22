//! The join refusal scanner (spec §4.3): the line scanner and the multi-line value check.

use crate::model::ParsedVar;
use crate::parse::tokens::detect_vars;
use crate::vks::visit::{SearchTextVisitor, accept};

use super::super::Values;
use super::super::resolve::Table;
use super::{UnjoinReason, Unjoinable};

/// Decides which lines and values cannot be joined safely. Pattern: Service (stateless).
///
/// # Examples
///
/// ```
/// let _ = mda_core::render::JoinRefusalScanner::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct JoinRefusalScanner;

impl JoinRefusalScanner {
    /// The (stateless) scanner.
    pub const fn new() -> Self {
        Self
    }

    /// Why `line` cannot be joined, if it cannot (today's `scan_line`).
    pub fn line(&self, line: &str) -> Option<UnjoinReason> {
        scan_line(line)
    }

    /// Refuse a `join` over a multi-line value (today's `check_join_values`).
    pub fn values(
        &self,
        code: &str,
        vars: &[ParsedVar],
        values: &Values,
    ) -> Result<(), Unjoinable> {
        let table = Table::new(vars, code, values);
        // Used = a root named in `code` (declared-only vars are never rendered); first-appearance order.
        for name in detect_vars(code).into_iter().map(|v| v.name) {
            let Some(root) = table.root(&name) else {
                continue;
            };
            let mut found = SearchTextVisitor::default();
            let Ok(()) = accept(&name, root, 1, &mut found);
            if found.out.iter().any(|s| s.contains('\n')) {
                return Err(Unjoinable {
                    line: 0,
                    reason: UnjoinReason::MultilineValue,
                    name: Some(name),
                });
            }
        }
        Ok(())
    }
}

/// Words that open or close a shell/PowerShell/cmd block (matched case-insensitively).
const BLOCK_WORDS: [&str; 17] = [
    "if", "then", "else", "elif", "fi", "for", "while", "until", "do", "done", "case", "esac",
    "select", "function", "foreach", "try", "catch",
];
const BLOCK_WORDS_2: [&str; 2] = ["finally", "switch"];

/// The first reason `line` (trimmed, non-empty) cannot be joined, in spec order.
// ponytail: a line scanner, not a shell parser; over-refuses pwsh backtick escapes, cmd `'`, `'it''s'`, bash `\"`; cmd quotes are per line (odd `"` count, `^` escape) — parse per shell if a client needs them joined.
fn scan_line(line: &str) -> Option<UnjoinReason> {
    let (heredoc, comment, open) = scan_quotes(line);
    let open = open || cmd_quote_open(line);
    if heredoc || line.ends_with("@'") || line.ends_with("@\"") {
        return Some(UnjoinReason::Heredoc);
    }
    if comment || line.starts_with(':') || rem_at(line) {
        return Some(UnjoinReason::Comment);
    }
    if open {
        return Some(UnjoinReason::OpenQuote);
    }
    if line.ends_with(['\\', '`', '^', '&', '|', ';']) {
        return Some(UnjoinReason::TrailingOperator);
    }
    let run: String = line
        .chars()
        .take_while(char::is_ascii_alphabetic)
        .map(|c| c.to_ascii_lowercase())
        .collect();
    let braces = ['{', '}', '(', ')'];
    let word = BLOCK_WORDS.contains(&run.as_str()) || BLOCK_WORDS_2.contains(&run.as_str());
    (word || line.starts_with(braces) || line.ends_with(braces))
        .then_some(UnjoinReason::BlockKeyword)
}

/// `rem` as a command word: the line's first word, or right after `&`, `&&`, `|`, `||`, `(`.
fn is_rem(s: &str) -> bool {
    let w = s.split_whitespace().next().unwrap_or("");
    // cmd also ends the word at `.`, `/` and `:` (`rem.x`, `rem/x`, `rem:x` are comments).
    w.get(..3).is_some_and(|h| h.eq_ignore_ascii_case("rem"))
        && w.get(3..)
            .is_some_and(|r| r.is_empty() || r.starts_with(['.', '/', ':']))
}

fn rem_at(line: &str) -> bool {
    if is_rem(line) {
        return true;
    }
    line.char_indices()
        .filter(|(_, c)| matches!(c, '&' | '|' | '('))
        .any(|(i, _)| {
            let rest = line.get(i..).unwrap_or("");
            is_rem(rest.trim_start_matches(['&', '|', '(']).trim_start())
        })
}

/// One pass over `line` with POSIX quote rules: `(unquoted <<, unquoted comment, ends in a quote)`.
/// Stops at the first unquoted comment.
fn scan_quotes(line: &str) -> (bool, bool, bool) {
    let mut q: Option<char> = None;
    let mut prev: Option<char> = None;
    let mut it = line.chars().peekable();
    while let Some(c) = it.next() {
        match (q, c) {
            (Some('\''), '\'') | (Some('"'), '"') | (Some('`'), '`') => q = None,
            (Some('\''), _) => {}
            (Some(_), '\\') => {
                it.next();
            }
            (Some(_), _) => {}
            (None, '\\') => {
                it.next();
            }
            (None, '\'' | '"' | '`') => q = Some(c),
            (None, '<') if it.peek() == Some(&'<') => return (true, false, false),
            (None, '#') if prev.is_none_or(|p| p.is_whitespace() || ";&|(){}<>".contains(p)) => {
                return (false, true, false);
            }
            (None, _) => {}
        }
        prev = Some(c);
    }
    (false, false, q.is_some())
}

/// cmd's view of quotes: every `"` toggles, `^` escapes the next char outside a quote, `\` and `'`
/// mean nothing. cmd quotes end at the line, so an odd count would swallow the next joined line.
fn cmd_quote_open(line: &str) -> bool {
    let (mut open, mut it) = (false, line.chars());
    while let Some(c) = it.next() {
        match c {
            '"' => open = !open,
            '^' if !open => {
                it.next();
            }
            _ => {}
        }
    }
    open
}
