//! The note head (W7 format): the H1 title and the description lines right under the frontmatter
//! (D-55, D-76). One owner of the stop rules, shared by the parser, the writer and the patcher.
//! Pattern: Value Object (`Head`) with the rule predicates beside it.

use crate::names;
use crate::parse::fm_lines::frontmatter_end;
use crate::parse::text::js_trim;
use crate::payload::read::fence::opener;
use crate::payload::read::flags::is_flag_line;
use crate::registry::ArtifactType;
use std::borrow::Cow;

/// Whether a kind keeps title and description in the body (every kind but LeetCode, whose
/// frontmatter keeps `title` until W11).
pub(crate) fn in_body(t: ArtifactType) -> bool {
    crate::kinds::KindRegistry::of(t)
        .props()
        .find(names::KEY_TITLE)
        .is_none()
}

/// The line without its `\n` and one trailing `\r`.
fn text_of(line: &str) -> &str {
    let l = line.strip_suffix('\n').unwrap_or(line);
    l.strip_suffix('\r').unwrap_or(l)
}

/// Whether a line ends the description (or cannot be part of one): blank, a flag, a fence opener,
/// or a line starting `#`, `>` or `-` (this includes `##` and `---`).
pub(crate) fn ends_description(line: &str) -> bool {
    let t = text_of(line);
    js_trim(t).is_empty()
        || is_flag_line(t)
        || opener(t).is_some()
        || t.starts_with(['#', '>', '-'])
}

/// Whether `title` can be written as an H1 that reads back as itself: no control character at all
/// (line breaks and TAB included).
pub(crate) fn title_ok(title: &str) -> bool {
    !title.chars().any(char::is_control)
}

/// Whether `description` (non-empty) reads back as itself: every line non-ending and free of `\r`.
pub(crate) fn description_ok(description: &str) -> bool {
    description
        .split('\n')
        .all(|l| !l.contains('\r') && !ends_description(l))
}

/// What the head of a body holds. Offsets are relative to the body passed to [`Head::scan`].
/// Pattern: Value Object.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Head {
    /// The H1 text, verbatim.
    pub title: Option<String>,
    /// The description lines joined by `\n` (`None` when there are none).
    pub description: Option<String>,
    /// Where the H1 line (terminator included) ends; `0` without a title.
    pub title_end: usize,
    /// Where the description lines (terminators included) end; `0` without a title.
    pub end: usize,
}

impl Head {
    /// `content` as the payload readers see it: without the H1 and description lines that follow
    /// the frontmatter (borrowed when there are none).
    pub(crate) fn payload_view<'a>(&self, content: &'a str) -> Cow<'a, str> {
        if self.end == 0 {
            return Cow::Borrowed(content);
        }
        let at = frontmatter_end(content);
        Cow::Owned(format!(
            "{}{}",
            content.get(..at).unwrap_or(""),
            content.get(at + self.end..).unwrap_or("")
        ))
    }

    /// The head of `content`'s body (after the frontmatter) when `t` keeps it there.
    pub(crate) fn of(content: &str, t: ArtifactType) -> Self {
        if in_body(t) {
            Self::scan(content.get(frontmatter_end(content)..).unwrap_or(""))
        } else {
            Self::default()
        }
    }

    /// Scans `body`: a first line `# <text>` is the title; the lines after it up to the first
    /// [`ends_description`] line are the description. No H1 first: an empty head (D-76).
    pub(crate) fn scan(body: &str) -> Self {
        let mut lines = body.split_inclusive('\n');
        let Some(first) = lines.next() else {
            return Self::default();
        };
        let Some(title) = text_of(first).strip_prefix("# ").filter(|t| !t.is_empty()) else {
            return Self::default();
        };
        let (title_end, mut end) = (first.len(), first.len());
        let mut desc = Vec::new();
        for l in lines {
            if ends_description(l) {
                break;
            }
            desc.push(text_of(l));
            end += l.len();
        }
        Self {
            title: Some(title.to_owned()),
            description: (!desc.is_empty()).then(|| desc.join("\n")),
            title_end,
            end,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::payload::read::flags::{END_FLAG, start_flag};

    fn scan(s: &str) -> (Option<String>, Option<String>, usize) {
        let h = Head::scan(s);
        (h.title, h.description, h.end)
    }

    #[test]
    fn title_and_multi_line_description() {
        let (t, d, end) = scan("# T\nl1\nl2\n\n```sh\n");
        assert_eq!((t.as_deref(), d.as_deref()), (Some("T"), Some("l1\nl2")));
        assert_eq!(end, "# T\nl1\nl2\n".len());
    }

    #[test]
    fn no_h1_first_means_no_head() {
        assert_eq!(scan("\n# T\n").0, None);
        assert_eq!(scan("#T\n").0, None);
        assert_eq!(scan("# \n").0, None);
        assert_eq!(scan("## T\n").0, None);
        assert_eq!(scan("").0, None);
    }

    #[test]
    fn title_is_verbatim_and_crlf_is_one_eol() {
        let (t, d, _) = scan("#  a b \r\nx\r\n");
        assert_eq!((t.as_deref(), d.as_deref()), (Some(" a b "), Some("x")));
    }

    #[test]
    fn each_stop_rule_ends_the_description() {
        for stop in [
            "",
            "  ",
            "## B",
            "# H",
            ">q",
            "- i",
            "---",
            "```sh",
            "  ```",
            &start_flag(""),
            END_FLAG,
        ] {
            let (_, d, _) = scan(&format!("# T\nkeep\n{stop}\nafter\n"));
            assert_eq!(d.as_deref(), Some("keep"), "stop {stop:?}");
        }
    }

    #[test]
    fn description_stops_at_end_of_input_and_may_be_absent() {
        assert_eq!(scan("# T").1, None);
        assert_eq!(scan("# T\n").1, None);
        assert_eq!(scan("# T\nd").1.as_deref(), Some("d"));
    }

    #[test]
    fn writer_predicates() {
        assert!(title_ok("a b"));
        for bad in ["a\nb", "a\rb", "a\tb", "a\u{7f}", "a\u{85}"] {
            assert!(!title_ok(bad), "{bad:?}");
        }
        assert!(description_ok("a\nb c"));
        for bad in [
            "a\n\nb",
            "a\n",
            "#x",
            "a\n> q",
            "a\n- i",
            "a\r\nb",
            "```",
            &format!("a\n{END_FLAG}"),
        ] {
            assert!(!description_ok(bad), "{bad:?}");
        }
    }
}
