//! Code fences and the vars section (`parser.service.ts:47-48, 210-276, 581-585`).

use std::ops::Range;

use crate::error::VarsError;
use crate::model::ParsedVar;
use crate::parse::fm_lines::strip;
use crate::parse::text::js_trim_end;
use crate::payload::DEFAULTS_INFO;
use crate::vks;

/// The opener of a backtick fence on `line` (no terminator): up to three leading spaces, a run of
/// at least three backticks, then an info string free of backticks. `(run length, info)`. The one
/// opener rule of every payload scan (D-80); `~~~` is plain text.
///
/// # Examples
///
/// ```
/// use mda_core::payload::read::fence::opener;
/// assert_eq!(opener("````md"), Some((4, "md")));
/// assert_eq!(opener("    ```"), None);
/// assert_eq!(opener("~~~"), None);
/// assert_eq!(opener("```a```"), None);
/// ```
pub fn opener(line: &str) -> Option<(usize, &str)> {
    let t = line.strip_suffix('\r').unwrap_or(line);
    let rest = t.trim_start_matches(' ');
    let run = rest.bytes().take_while(|&b| b == b'`').count();
    let info = rest.get(run..).unwrap_or("");
    (t.len() - rest.len() <= 3 && run >= 3 && !info.contains('`')).then_some((run, info))
}

/// Whether `line` closes a fence opened with a run of `len` backticks: up to three leading spaces,
/// a run of at least `len`, then only spaces / tabs. A run in mid-line never closes.
///
/// # Examples
///
/// ```
/// use mda_core::payload::read::fence::closes;
/// assert!(closes(4, "`````  "));
/// assert!(!closes(4, "```"));
/// assert!(!closes(3, "``` x"));
/// ```
pub fn closes(len: usize, line: &str) -> bool {
    let t = line.strip_suffix('\r').unwrap_or(line);
    let rest = t.trim_start_matches(' ');
    let run = rest.bytes().take_while(|&b| b == b'`').count();
    let tail = rest.get(run..).unwrap_or("x");
    t.len() - rest.len() <= 3 && run >= len && tail.bytes().all(|b| b == b' ' || b == b'\t')
}

/// The backtick run length a code fence needs so that `code` cannot close it: one more than the
/// longest run inside, at least three (the writer's rule, D-80).
///
/// # Examples
///
/// ```
/// use mda_core::payload::read::fence::fence_len;
/// assert_eq!((fence_len("x"), fence_len("a ``` b")), (3, 4));
/// ```
pub fn fence_len(code: &str) -> usize {
    let (mut best, mut run) = (0, 0);
    for b in code.bytes() {
        run = if b == b'`' { run + 1 } else { 0 };
        best = best.max(run);
    }
    (best + 1).max(3)
}

/// The backtick runs of the opener and the closer of the fence whose code is `code` in `s`: what
/// a patch lengthens when the new code holds a longer run (D-80).
pub(crate) fn fence_runs(s: &str, code: &Range<usize>) -> Option<(Range<usize>, Range<usize>)> {
    let run = |from: usize| {
        let rest = s.get(from..)?;
        let lead = rest.len() - rest.trim_start_matches(' ').len();
        let n = rest.get(lead..)?.bytes().take_while(|&b| b == b'`').count();
        Some(from + lead..from + lead + n)
    };
    let head = s.get(..code.start)?.strip_suffix('\n')?;
    Some((run(head.rfind('\n').map_or(0, |i| i + 1))?, run(code.end)?))
}

/// One closed fence of a text. Pattern: Value Object (byte ranges into the scanned text).
///
/// # Examples
///
/// ```
/// use mda_core::payload::read::fence::fences;
/// let f = fences("```js\nx\n```\n").next().unwrap();
/// assert_eq!((f.info, f.len, f.code), ("js", 3, 6..8));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fence<'a> {
    /// The info string after the opener's run.
    pub info: &'a str,
    /// The opener's run length (`PayloadScan::Fence(len)`).
    pub len: usize,
    /// Where the opener line starts.
    pub open: usize,
    /// The code: from the line after the opener to the start of the closer line.
    pub code: Range<usize>,
    /// Where the closer line's text ends (its terminator excluded).
    pub end: usize,
}

/// The closed fences of a text, in order; an opener with no closer runs to EOF and ends the scan.
/// Pattern: Iterator (the line scanner behind every fence read).
///
/// # Examples
///
/// ```
/// use mda_core::payload::read::fence::fences;
/// assert_eq!(fences("````\n```\n````\n").count(), 1);
/// assert_eq!(fences("```js\nopen forever").count(), 0);
/// ```
pub fn fences(s: &str) -> Fences<'_> {
    Fences { s, pos: 0 }
}

/// The iterator [`fences`] returns. Pattern: Iterator.
#[derive(Debug, Clone)]
pub struct Fences<'a> {
    s: &'a str,
    pos: usize,
}

impl<'a> Iterator for Fences<'a> {
    type Item = Fence<'a>;

    fn next(&mut self) -> Option<Fence<'a>> {
        let mut off = self.pos;
        let mut lines = self.s.get(off..)?.split_inclusive('\n');
        while let Some(raw) = lines.next() {
            let start = off;
            off += raw.len();
            let Some((len, info)) = opener(raw.strip_suffix('\n').unwrap_or(raw)) else {
                continue;
            };
            let code_start = off;
            for close in lines.by_ref() {
                let text = close.strip_suffix('\n').unwrap_or(close);
                if closes(len, text) {
                    self.pos = off + close.len();
                    return Some(Fence {
                        info,
                        len,
                        open: start,
                        code: code_start..off,
                        end: off + text.len(),
                    });
                }
                off += close.len();
            }
            break;
        }
        self.pos = self.s.len();
        None
    }
}

/// The info strings a payload fence may carry: none, a word, or the defaults info `yaml VKs`.
fn payload_info(info: &str) -> bool {
    info == DEFAULTS_INFO || info.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// The first fence of `s` when its info is a payload info (`` ```c++ `` is not, and ends the search).
pub(crate) fn first_fence(s: &str) -> Option<Fence<'_>> {
    fences(s).next().filter(|f| payload_info(f.info))
}

/// JS line terminators, the set `^`/`$` break at under the `m` flag.
pub(crate) fn is_js_terminator(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// The first code fence of `s`: `(code, language)`; code is end-trimmed, an empty info string is
/// `None`. `None` when `s` has no fence.
pub(crate) fn code_block(s: &str) -> Option<(String, Option<String>)> {
    let f = first_fence(s)?;
    let code = js_trim_end(s.get(f.code)?);
    Some((
        code.to_owned(),
        Some(f.info.to_owned()).filter(|l| !l.is_empty()),
    ))
}

/// Byte range of the first fence's code in `s`: the scanner's own span, so a patch ends exactly
/// where the parser does.
pub(crate) fn code_range(s: &str) -> Option<Range<usize>> {
    first_fence(s).map(|f| f.code)
}

/// The first defaults fence (```` ```yaml VKs ````) of `s`.
fn defaults_fence(s: &str) -> Option<Fence<'_>> {
    fences(s).find(|f| f.info == DEFAULTS_INFO)
}

/// The raw body of the first defaults fence in `s`.
pub(crate) fn vks_fence(s: &str) -> Option<&str> {
    s.get(defaults_fence(s)?.code)
}

/// Byte range of the first defaults fence's body in `s`.
pub(crate) fn vks_range(s: &str) -> Option<Range<usize>> {
    defaults_fence(s).map(|f| f.code)
}

/// File-level defaults: the first defaults fence anywhere in the **unstripped** `content`;
/// `Ok([])` when there is none. (The pre-W7e unfenced `vars:` section is not read.)
pub(crate) fn parse_vars(content: &str) -> Result<Vec<ParsedVar>, VarsError> {
    vks_fence(content).map_or(Ok(vec![]), vks::read_fence)
}

/// `body` minus its first `vks` fence and the first `vars:` label line (that line's text only; its
/// terminator stays). Used for an index note, whose body is the member list.
pub(crate) fn strip_vars_section(body: &str) -> String {
    let body = defaults_fence(body).map_or_else(
        || body.to_owned(),
        |f| {
            format!(
                "{}{}",
                body.get(..f.open).unwrap_or(""),
                body.get(f.end..).unwrap_or("")
            )
        },
    );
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
    fn a_mid_line_run_never_closes_and_a_longer_fence_holds_shorter_runs() {
        let s = "```bash\necho ```x\nmore\n```\n";
        assert_eq!(
            code_block(s),
            Some(("echo ```x\nmore".into(), Some("bash".into())))
        );
        let s = "````md\n```\nx\n```\n````\nafter\n";
        assert_eq!(code_block(s).unwrap().0, "```\nx\n```");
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
