//! `##` block splitting and per-block payloads (`parser.service.ts:360-460`).

use std::ops::Range;

use super::fence::{self, is_js_terminator};
use super::overlay;
use crate::error::VarsError;
use crate::model::{ParsedBlock, ParsedVar};
use crate::parse::fm_lines::strip;
use crate::parse::text::js_trim;
use crate::parse::tokens;
use crate::payload::DEFAULTS_INFO;
use crate::payload::scope::{Binding, ScopeText, ScopeUnit};
use crate::vks;

/// A note's fenced payload split into its units (W9): the `##` sections, or the single code
/// fence of a note without sections. Pattern: Value Object.
pub(crate) struct Split<'a> {
    secs: Vec<Section<'a>>,
    lead: &'a str,
    single: Option<ScopeUnit<'a>>,
}

/// Split `body` (frontmatter stripped) into the units a scope binds over.
pub(crate) fn split(body: &str) -> Split<'_> {
    let secs: Vec<(usize, Section<'_>)> = sections(body)
        .filter_map(|(off, s)| Some((off, Section::of(s)?)))
        .collect();
    if let Some(&(off, _)) = secs.first() {
        let lead = body.get(..off).unwrap_or("");
        let secs = secs.into_iter().map(|(_, s)| s).collect();
        return Split {
            secs,
            lead,
            single: None,
        };
    }
    let first = fence::first_fence(body);
    let single = first.as_ref().map(|f| ScopeUnit {
        gap: body.get(f.end..).unwrap_or(""),
        own_defaults: f.info == DEFAULTS_INFO,
        section: false,
    });
    let lead = first.map_or(body, |f| body.get(..f.open).unwrap_or(""));
    Split {
        secs: vec![],
        lead,
        single,
    }
}

impl<'a> Split<'a> {
    /// The units, for [`VarScope`].
    pub(crate) fn text(&self) -> ScopeText<'_> {
        let units = if self.secs.is_empty() {
            self.single.iter().copied().collect()
        } else {
            self.secs.iter().map(Section::unit).collect()
        };
        ScopeText {
            lead: self.lead,
            units,
        }
    }

    /// The `##` blocks, with the defaults `bound` to each section.
    pub(crate) fn blocks(self, bound: &Binding, own: bool) -> Vec<ParsedBlock> {
        self.secs
            .into_iter()
            .zip(&bound.units)
            .map(|(s, defaults)| s.into_block(defaults.clone(), own))
            .collect()
    }
}

/// `(heading, absolute byte range of the code)` of every block `parse_blocks` yields, in order:
/// the same sections, the same filter, spans taken from the parser's fence regex.
pub(crate) fn block_code_ranges(content: &str) -> Vec<(String, Range<usize>)> {
    let body = strip(content);
    let base = content.len() - body.len(); // `strip` returns a suffix of `content`
    sections(body)
        .filter_map(|(off, sec)| {
            let heading = js_trim(heading_raw(sec)?).to_owned();
            let r = fence::code_range(sec)?;
            Some((heading, base + off + r.start..base + off + r.end))
        })
        .collect()
}

/// Index (into the parsed blocks) of the block whose `vks` body is the file-level one — the first
/// `vks` fence of the unstripped content (`fence.rs` `parse_vars`). Its `varsError` is the file's,
/// so a report shows it once (spec §11.3). `None` when no block reads that fence.
pub(crate) fn file_fence_block(content: &str) -> Option<usize> {
    let file = fence::vks_range(content)?;
    let body = strip(content);
    let base = content.len() - body.len();
    sections(body)
        .filter(|(_, sec)| heading_raw(sec).is_some() && fence::code_range(sec).is_some())
        .position(|(off, sec)| {
            fence::vks_range(sec).is_some_and(|r| {
                base + off + r.start == file.start && base + off + r.end == file.end
            })
        })
}

/// Slices starting at each `## ` that sits at a JS line start (offset 0 or after `\n \r U+2028
/// U+2029`; a `(?m)` regex breaks only at `\n`) outside every fence: a fenced `## ` line is code.
/// Text before the first one is dropped.
fn sections(body: &str) -> impl Iterator<Item = (usize, &str)> {
    let fenced: Vec<Range<usize>> = fence::fences(body).map(|f| f.open..f.end).collect();
    let in_fence = |&i: &usize| fenced.iter().any(|r| r.contains(&i));
    let at_line_start = |&i: &usize| {
        i == 0
            || body
                .get(..i)
                .and_then(|p| p.chars().next_back())
                .is_some_and(is_js_terminator)
    };
    let starts: Vec<usize> = body
        .match_indices("## ")
        .map(|(i, _)| i)
        .filter(at_line_start)
        .filter(|i| !in_fence(i))
        .collect();
    let ends: Vec<usize> = starts
        .iter()
        .skip(1)
        .copied()
        .chain(std::iter::once(body.len()))
        .collect();
    starts
        .into_iter()
        .zip(ends)
        .filter_map(move |(a, b)| body.get(a..b).map(|s| (a, s)))
}

/// The heading line after `## `, untrimmed. `.+` must be non-empty before the trim: `## \n` is
/// dropped, `##  \n` is a heading of "".
fn heading_raw(section: &str) -> Option<&str> {
    let raw = section
        .strip_prefix("## ")?
        .split(is_js_terminator)
        .next()?;
    (!raw.is_empty()).then_some(raw)
}

/// A `##` section split before its defaults are bound.
struct Section<'a> {
    heading: &'a str,
    description: String,
    code: String,
    fence_lang: Option<String>,
    /// The text after the code fence: where the section's own defaults fence lives.
    gap: &'a str,
}

impl<'a> Section<'a> {
    fn of(section: &'a str) -> Option<Self> {
        let heading = heading_raw(section)?;
        let (code, fence_lang) = fence::code_block(section)?;
        let first = fence::first_fence(section)?;
        // JS `slice(b < a)` is ""; `get` is `None` there.
        let start = section.find('\n').map_or(0, |i| i + 1);
        let description = section
            .get(start..first.open)
            .map_or("", js_trim)
            .to_owned();
        Some(Self {
            heading,
            description,
            code,
            fence_lang,
            gap: section.get(first.end..).unwrap_or(""),
        })
    }

    fn unit(&self) -> ScopeUnit<'_> {
        ScopeUnit {
            gap: self.gap,
            own_defaults: self.fence_lang.as_deref() == Some(DEFAULTS_INFO),
            section: true,
        }
    }

    /// A leading `vks` fence is a pure sub-set (an error empties it, never the scope's business);
    /// otherwise the bound `defaults` overlay the tokens detected in the code. A file-level fence
    /// error is the artifact's, not each block's (`own` is false then).
    fn into_block(self, defaults: Result<Vec<ParsedVar>, VarsError>, own: bool) -> ParsedBlock {
        let (vars, vars_error) = if self.fence_lang.as_deref() == Some(DEFAULTS_INFO) {
            vks::read_fence(&self.code).map_or_else(|e| (vec![], Some(e)), |v| (v, None))
        } else {
            let (v, e) = overlay(tokens::detect_vars(&self.code), defaults);
            (v, e.filter(|_| own))
        };
        ParsedBlock {
            heading: js_trim(self.heading).to_owned(),
            description: self.description,
            code: self.code,
            fence_lang: self.fence_lang,
            vars,
            vars_error,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::document::DocumentParser;

    #[test]
    fn file_fence_block_is_positional() {
        // Block 0 holds the file-level fence; a later identical block is a different fence.
        let sets = "## A\n```yaml VKs\nVK-a: x\n```\n## B\n```yaml VKs\nVK-a: x\n```\n";
        assert_eq!(DocumentParser::new().file_fence_block(sets), Some(0));
        // A leading untitled fence is the file-level one: no block reads it.
        let mixed = "```yaml VKs\nVK-t: 1\n```\n## A\n```yaml VKs\nVK-a: 1\n```\n";
        assert_eq!(DocumentParser::new().file_fence_block(mixed), None);
        // Block 0 has no vks fence: the file-level fence is block 1's.
        let later = "## A\n```sh\nx\n```\n## B\n```yaml VKs\nVK-b: 2\n```\n";
        assert_eq!(DocumentParser::new().file_fence_block(later), Some(1));
    }
}
