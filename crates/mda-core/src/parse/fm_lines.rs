//! Frontmatter line helpers shared by the frontmatter readers (`lines`, `unquote`).

use std::ops::Range;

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
