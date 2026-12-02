//! Frontmatter block and line helpers shared by the frontmatter readers: the block regexes
//! (`strip`, `body_range`, `frontmatter_end`), the line rule (`key_of`, `split_kv`), `lines`, `unquote`.

use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use super::text::{compile, js_trim};

// `---x` closes too (no line-end anchor after the closing dashes) and `---\n---` is not a block:
// both are TS behaviour, pinned by tests.
static BLOCK_RE: LazyLock<Regex> = LazyLock::new(|| compile(r"\A---\r?\n((?s:.)*?)\r?\n---"));
static STRIP_RE: LazyLock<Regex> = LazyLock::new(|| compile(r"\A---\r?\n(?s:.)*?\r?\n---\r?\n?"));

/// `content` without its leading frontmatter block (itself when there is none).
pub(crate) fn strip(content: &str) -> &str {
    match STRIP_RE.find(content) {
        Some(m) => content.get(m.end()..).unwrap_or(""),
        None => content,
    }
}

/// Byte offset where the file's body starts (just after the frontmatter block; `0` when there is none).
pub(crate) fn frontmatter_end(content: &str) -> usize {
    content.len() - strip(content).len() // `strip` returns a suffix of `content`
}

/// Byte range of the frontmatter text between the dashes (BLOCK_RE group 1); `None` without a block.
pub(crate) fn body_range(content: &str) -> Option<Range<usize>> {
    BLOCK_RE.captures(content)?.get(1).map(|m| m.range())
}

/// `key: raw` split at the first `:`, both sides `js_trim`med: the parser's line rule.
pub(crate) fn split_kv(line: &str) -> Option<(&str, &str)> {
    line.split_once(':').map(|(k, r)| (js_trim(k), js_trim(r)))
}

/// The key a frontmatter `line` sets, by the parser's own rule (the patcher finds lines with it).
pub(crate) fn key_of(line: &str) -> Option<&str> {
    split_kv(line).map(|(k, _)| k)
}

/// `(absolute offset, text without `\n` and one trailing `\r`)` per line of `span` (TS `linesWithOffsets`).
pub(crate) fn lines(content: &str, span: Range<usize>) -> Vec<(usize, &str)> {
    let Some(block) = content.get(span.clone()) else {
        return vec![];
    };
    let mut off = span.start;
    block
        .split_inclusive('\n')
        .map(|l| {
            let at = off;
            off += l.len();
            let l = l.strip_suffix('\n').unwrap_or(l);
            (at, l.strip_suffix('\r').unwrap_or(l))
        })
        .collect()
}

/// TS `/^['"]|['"]$/g`: one quote off each end, independently.
pub(crate) fn unquote(raw: &str) -> &str {
    let r = raw.strip_prefix(['\'', '"']).unwrap_or(raw);
    r.strip_suffix(['\'', '"']).unwrap_or(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statics_compile() {
        LazyLock::force(&BLOCK_RE);
        LazyLock::force(&STRIP_RE);
    }

    #[test]
    fn lines_keep_absolute_offsets_and_drop_eols() {
        assert_eq!(
            lines("a\r\nbc\nd", 0..7),
            vec![(0, "a"), (3, "bc"), (6, "d")]
        );
        assert_eq!(lines("xa\nb", 1..4), vec![(1, "a"), (3, "b")]);
        assert!(lines("abc", 2..9).is_empty());
    }

    #[test]
    fn unquote_strips_one_quote_per_end_independently() {
        assert_eq!(unquote("\"a\""), "a");
        assert_eq!(unquote("'a"), "a");
        assert_eq!(unquote("a\""), "a");
        assert_eq!(unquote("\"\"a\"\""), "\"a\"");
    }
}
