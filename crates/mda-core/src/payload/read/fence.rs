//! Code fences and the vars section (`parser.service.ts:47-48, 210-276, 581-585`).

use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use crate::error::VarsError;
use crate::model::ParsedVar;
use crate::parse::fm_lines::strip;
use crate::parse::text::{compile, js_trim_end};
use crate::payload::DEFAULTS_INFO;
use crate::vks;

// A fence closes on the first ``` even mid-line, and ```c++ never opens one: TS behaviour. The one
// info string with a space is the defaults fence `yaml VKs` (W7d, spec §9): group 1.
static CODE_FENCE_RE: LazyLock<Regex> =
    LazyLock::new(|| compile(r"```(?:(yaml VKs)|([A-Za-z0-9_]*))\r?\n((?s:.)*?)```"));
static VKS_FENCE_RE: LazyLock<Regex> = LazyLock::new(|| compile(r"```yaml VKs\r?\n((?s:.)*?)```"));

/// True when `line` (already trimmed) opens a defaults fence, ```` ```yaml VKs ````.
pub(crate) fn is_defaults_opener(line: &str) -> bool {
    line.strip_prefix("```") == Some(DEFAULTS_INFO)
}

/// JS line terminators, the set `^`/`$` break at under the `m` flag.
pub(crate) fn is_js_terminator(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// The first code fence of `s`: `(code, language)`; code is end-trimmed, an empty info string is
/// `None`. `None` when `s` has no fence.
pub(crate) fn code_block(s: &str) -> Option<(String, Option<String>)> {
    let c = CODE_FENCE_RE.captures(s)?;
    let lang = match c.get(1) {
        Some(_) => Some(DEFAULTS_INFO),
        None => c.get(2).map(|m| m.as_str()).filter(|l| !l.is_empty()),
    };
    let code = c.get(3).map_or("", |m| js_trim_end(m.as_str()));
    Some((code.to_owned(), lang.map(str::to_owned)))
}

/// Byte range of the first fence's code (CODE_FENCE_RE group 2) in `s`: the parser's own span, so
/// a mid-line closing fence ends it exactly where the parser does.
pub(crate) fn code_range(s: &str) -> Option<Range<usize>> {
    CODE_FENCE_RE.captures(s)?.get(3).map(|m| m.range())
}

/// The raw body of the first defaults fence (```` ```yaml VKs ````) in `s`.
pub(crate) fn vks_fence(s: &str) -> Option<&str> {
    VKS_FENCE_RE.captures(s)?.get(1).map(|m| m.as_str())
}

/// Byte range of the first defaults fence's body (group 1) in `s`.
pub(crate) fn vks_range(s: &str) -> Option<Range<usize>> {
    VKS_FENCE_RE.captures(s)?.get(1).map(|m| m.range())
}

/// File-level defaults: the first defaults fence anywhere in the **unstripped** `content`;
/// `Ok([])` when there is none. (The pre-W7e unfenced `vars:` section is not read.)
pub(crate) fn parse_vars(content: &str) -> Result<Vec<ParsedVar>, VarsError> {
    vks_fence(content).map_or(Ok(vec![]), vks::read_fence)
}

/// `body` minus its first `vks` fence and the first `vars:` label line (that line's text only; its
/// terminator stays). Used for an index note, whose body is the member list.
pub(crate) fn strip_vars_section(body: &str) -> String {
    let body = VKS_FENCE_RE.replacen(body, 1, "");
    let mut done = false;
    let mut out = String::with_capacity(body.len());
    for seg in body.split_inclusive(is_js_terminator) {
        let (text, term) = match seg.char_indices().next_back() {
            Some((i, c)) if is_js_terminator(c) => seg.split_at(i),
            _ => (seg, ""),
        };
        if !done && is_vars_label(text) {
            done = true;
            out.push_str(term);
        } else {
            out.push_str(seg);
        }
    }
    out
}

/// `^[ \t]*vars:?[ \t]*$`
pub(crate) fn is_vars_label(line: &str) -> bool {
    let blank = |c: char| c == ' ' || c == '\t';
    let Some(rest) = line.trim_start_matches(blank).strip_prefix("vars") else {
        return false;
    };
    rest.strip_prefix(':')
        .unwrap_or(rest)
        .trim_start_matches(blank)
        .is_empty()
}

/// Absolute byte range of the code of the file's first fence (the single-body payload).
pub(crate) fn top_code_range(content: &str) -> Option<Range<usize>> {
    let body = strip(content);
    let base = content.len() - body.len(); // `strip` returns a suffix of `content`
    let r = code_range(body)?;
    Some(base + r.start..base + r.end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statics_compile() {
        LazyLock::force(&CODE_FENCE_RE);
        LazyLock::force(&VKS_FENCE_RE);
    }

    #[test]
    fn vars_label_blanks_only_the_first_label_line() {
        assert_eq!(
            strip_vars_section("a\n  vars: \r\nvars\nb"),
            "a\n\r\nvars\nb"
        );
        assert_eq!(
            strip_vars_section("x\u{2028}vars:\u{2029}y"),
            "x\u{2028}\u{2029}y"
        );
        assert_eq!(strip_vars_section("vars: x"), "vars: x");
    }
}
