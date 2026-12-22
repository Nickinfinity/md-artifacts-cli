//! The patch role of every payload format (W7, T7.4p): the [`PayloadPatcher`] impls. Each locates
//! the bytes an edit replaces; `patch.rs` splices and re-parses.

use std::ops::Range;

use super::{
    FlaggedMarkdownPayload, IndexListPayload, LeetCodeSectionsPayload, MultiFencePayload,
    PayloadPatcher, SingleFencePayload, VariableSetsPayload,
};
use crate::document::head::Head;
use crate::document::{CodeTarget, PatchError};
use crate::error::Refusal;
use crate::parse::fm_lines::frontmatter_end;
use crate::payload::DEFAULTS_INFO;
use crate::payload::read::fence::top_code_range;
use crate::payload::read::sections::block_code_ranges;

/// True when the fence whose code starts at `r.start` is a defaults fence (variables, not code):
/// its opener ends ```` ```yaml VKs ```` (fences may open mid-line, like the parser's).
fn is_vks_fence(content: &str, r: &Range<usize>) -> bool {
    content.get(..r.start).is_some_and(|h| {
        h.trim_end_matches(['\r', '\n'])
            .ends_with(&format!("```{DEFAULTS_INFO}"))
    })
}

/// The code range of the fence `target` names, never a defaults fence.
fn fence_code_span(content: &str, target: &CodeTarget) -> Result<Range<usize>, PatchError> {
    let range = match target {
        CodeTarget::Single => top_code_range(content),
        CodeTarget::Block { index, heading } => {
            let hit = block_code_ranges(content).into_iter().nth(*index);
            let hit = hit.filter(|(h, _)| h == heading);
            Some(hit.ok_or(PatchError::BlockNotFound(Some(*index)))?.1)
        }
    };
    range
        .filter(|r| !is_vks_fence(content, r))
        .ok_or(PatchError::Refused(Refusal::NoFence))
}

/// The trimmed fence span: the code text only, not the line terminator.
fn fence_body_span(content: &str, code: &str) -> Result<Range<usize>, PatchError> {
    let r = top_code_range(content)
        .filter(|r| !is_vks_fence(content, r))
        .ok_or(PatchError::Refused(Refusal::NoFence))?;
    Ok(r.start..r.start + code.len())
}

// ponytail: needs the code text verbatim exactly once after the frontmatter; a mid-body
// `vars:` line or a multi-line flagged CRLF region (normalised by the parser) is refused —
// a span-tracking parser would lift this.
/// The one span of `code` after the frontmatter and the note head.
fn match_body_span(content: &str, code: &str) -> Result<Range<usize>, PatchError> {
    let bad = PatchError::Unrepresentable("code");
    // After the head too: the title and description lines are not payload (W7 format).
    let start = frontmatter_end(content);
    let head = Head::scan(content.get(start..).ok_or(bad.clone())?);
    let base = start + head.end;
    let tail = content.get(base..).ok_or(bad.clone())?;
    let mut hits = tail.match_indices(code);
    let (i, _) = hits
        .next()
        .filter(|_| !code.is_empty())
        .ok_or(bad.clone())?;
    if hits.next().is_some() {
        return Err(bad);
    }
    Ok(base + i..base + i + code.len())
}

/// Pattern: Strategy (patch role of the one-fence format).
impl PayloadPatcher for SingleFencePayload {
    fn code_span(&self, content: &str, target: &CodeTarget) -> Result<Range<usize>, PatchError> {
        fence_code_span(content, target)
    }

    fn body_span(&self, content: &str, code: &str) -> Result<Range<usize>, PatchError> {
        fence_body_span(content, code)
    }
}

/// Pattern: Strategy (patch role of the `##` blocks format).
impl PayloadPatcher for MultiFencePayload {
    fn code_span(&self, content: &str, target: &CodeTarget) -> Result<Range<usize>, PatchError> {
        fence_code_span(content, target)
    }

    fn body_span(&self, content: &str, code: &str) -> Result<Range<usize>, PatchError> {
        fence_body_span(content, code)
    }
}

/// Pattern: Strategy (patch role of the flags format; a code patch is refused).
impl PayloadPatcher for FlaggedMarkdownPayload {
    fn code_span(&self, _content: &str, _target: &CodeTarget) -> Result<Range<usize>, PatchError> {
        Err(PatchError::Refused(Refusal::Flagged))
    }

    fn body_span(&self, content: &str, code: &str) -> Result<Range<usize>, PatchError> {
        match_body_span(content, code)
    }
}

/// Pattern: Strategy (patch role of the variable sets; a code patch is refused).
impl PayloadPatcher for VariableSetsPayload {
    fn code_span(&self, _content: &str, _target: &CodeTarget) -> Result<Range<usize>, PatchError> {
        Err(PatchError::Refused(Refusal::Variables))
    }

    fn body_span(&self, content: &str, code: &str) -> Result<Range<usize>, PatchError> {
        fence_body_span(content, code)
    }
}

/// Pattern: Strategy (patch role of the index member list).
impl PayloadPatcher for IndexListPayload {
    fn code_span(&self, content: &str, target: &CodeTarget) -> Result<Range<usize>, PatchError> {
        fence_code_span(content, target)
    }

    fn body_span(&self, content: &str, code: &str) -> Result<Range<usize>, PatchError> {
        match_body_span(content, code)
    }
}

// The generic patch spans do not apply to an exercise (its sections are patched by
// `LeetCodeSectionsPayload::record`), so every generic patch is refused (D-151).
impl PayloadPatcher for LeetCodeSectionsPayload {
    fn code_span(&self, _content: &str, _target: &CodeTarget) -> Result<Range<usize>, PatchError> {
        Err(PatchError::Unsupported(
            crate::registry::ArtifactType::LeetCode,
        ))
    }

    fn body_span(&self, _content: &str, _code: &str) -> Result<Range<usize>, PatchError> {
        Err(PatchError::Unsupported(
            crate::registry::ArtifactType::LeetCode,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::payload::{FLAGGED, INDEX_LIST, MULTI_FENCE, SINGLE_FENCE, VARIABLE_SETS};

    const A: &str = "---\nMDArtifact_Type: Snippet\n---\n# a\n```js\nx\n```\n";
    const B: &str =
        "---\nMDArtifact_Type: Snippet\n---\n# a\n## One\n```js\nx\n```\n## Two\n```js\ny\n```\n";
    const C: &str = "---\nMDArtifact_Type: Snippet\n---\n# a\n\n[[a]]\n[[b]]\n";

    fn blk(i: usize, h: &str) -> CodeTarget {
        CodeTarget::Block {
            index: i,
            heading: h.into(),
        }
    }

    #[test]
    fn code_spans_are_literals() {
        assert_eq!(SINGLE_FENCE.code_span(A, &CodeTarget::Single), Ok(43..45));
        assert_eq!(MULTI_FENCE.code_span(B, &blk(0, "One")), Ok(50..52));
        assert_eq!(MULTI_FENCE.code_span(B, &blk(1, "Two")), Ok(69..71));
        assert_eq!(
            MULTI_FENCE.code_span(B, &blk(1, "One")),
            Err(PatchError::BlockNotFound(Some(1)))
        );
        assert_eq!(
            FLAGGED.code_span(A, &CodeTarget::Single),
            Err(PatchError::Refused(Refusal::Flagged))
        );
        assert_eq!(
            VARIABLE_SETS.code_span(A, &CodeTarget::Single),
            Err(PatchError::Refused(Refusal::Variables))
        );
        assert_eq!(
            INDEX_LIST.code_span(C, &CodeTarget::Single),
            Err(PatchError::Refused(Refusal::NoFence))
        );
    }

    #[test]
    fn body_spans_are_literals() {
        assert_eq!(SINGLE_FENCE.body_span(A, "x"), Ok(43..44));
        assert_eq!(INDEX_LIST.body_span(C, "[[a]]\n[[b]]"), Ok(38..49));
        assert_eq!(FLAGGED.body_span(C, "[[a]]"), Ok(38..43));
    }
}
