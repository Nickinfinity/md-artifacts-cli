//! `##` block splitting and per-block payloads (`parser.service.ts:360-460`).

use std::ops::Range;

use super::fence::{self, is_js_terminator};
use super::overlay;
use crate::error::VarsError;
use crate::model::{ParsedBlock, ParsedVar};
use crate::parse::fm_lines::strip;
use crate::parse::text::js_trim;
use crate::parse::tokens;
use crate::payload::scope::{Binding, ScopeUnit, VarScope};
use crate::vks;

/// Every `## ` section of `content` (frontmatter stripped) that has a heading and a code fence,
/// with the defaults `scope` bound over them (`Binding::file` is the file-level fence).
pub(crate) fn parse_blocks(content: &str, scope: &dyn VarScope) -> (Vec<ParsedBlock>, Binding) {
    let secs: Vec<Section<'_>> = sections(strip(content))
        .filter_map(|(_, s)| Section::of(s))
        .collect();
    let units: Vec<ScopeUnit<'_>> = secs
        .iter()
        .map(|s| ScopeUnit {
            code: &s.code,
            gap: Some(s.gap),
        })
        .collect();
    let binding = scope.bind(content, &units);
    let blocks = secs
        .into_iter()
        .zip(binding.units.iter())
        .map(|(s, defaults)| s.into_block(defaults.clone()))
        .collect();
    (blocks, binding)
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

    /// A leading `vks` fence is a pure sub-set (an error empties it, never the scope's business);
    /// otherwise the bound `defaults` overlay the tokens detected in the code.
    fn into_block(self, defaults: Result<Vec<ParsedVar>, VarsError>) -> ParsedBlock {
        let (vars, vars_error) =
            if self.fence_lang.as_deref() == Some(crate::payload::DEFAULTS_INFO) {
                vks::read_fence(&self.code).map_or_else(|e| (vec![], Some(e)), |v| (v, None))
            } else {
                overlay(tokens::detect_vars(&self.code), defaults)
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
