//! [`Patcher`] (W7, T7.6): surgical in-place edits of a note. Every other byte is left as it is;
//! each result is re-parsed and checked before it is returned.

use std::ops::Range;

use crate::document::DocumentParser;
use crate::document::head::{self, Head};
use crate::error::Refusal;
use crate::kinds::KindRegistry;
use crate::names;
use crate::parse::fm_lines::frontmatter_end;
use crate::parse::text::js_trim_end;
use crate::payload::read::fence::{fence_len, fence_runs};
use crate::payload::{FLAGGED, PayloadPatcher};

/// The head fields a patch may set (the H1 title or the description lines). Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::document::FmField::Title.as_str(), "title");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FmField {
    Title,
    Description,
}

impl FmField {
    /// The wire field name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Title => names::KEY_TITLE,
            Self::Description => names::KEY_DESCRIPTION,
        }
    }
}

/// Which code a [`Patcher::code`] replaces: the single body, or block `index` whose heading must match.
/// Pattern: Value Object.
///
/// # Examples
///
/// ```
/// use mda_core::document::CodeTarget;
/// let t = CodeTarget::Block { index: 1, heading: "Two".into() };
/// assert_ne!(t, CodeTarget::Single);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodeTarget {
    Single,
    Block { index: usize, heading: String },
}

/// Why a patch was refused. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// use mda_core::{error::Refusal, document::PatchError};
/// assert_eq!(PatchError::Refused(Refusal::Flagged), PatchError::Refused(Refusal::Flagged));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatchError {
    /// The file's shape forbids this edit (`artifact.not_serializable`).
    Refused(Refusal),
    /// No block at that index with that heading (`None`: a single-body edit on a multi-block file).
    BlockNotFound(Option<usize>),
    /// The edited file would not re-parse as intended (`artifact.unrepresentable`); the field name.
    Unrepresentable(&'static str),
    /// The type's payload format cannot be patched by the generic pipeline (`artifact.unsupported_type`).
    Unsupported(crate::registry::ArtifactType),
}

/// Edits a note's bytes in place: the title or description, a block's code, an index body. The bytes
/// are located through the kind's `PayloadPatcher` (`kind.payload(layout)`).
/// Pattern: Facade (over the payload patch role).
///
/// # Examples
///
/// ```
/// use mda_core::{document::Patcher, document::FmField};
/// let out = Patcher.field("---\nMDArtifact_Type: Snippet\n---\n# a\n", "Snippets/a.md", FmField::Title, "b").unwrap();
/// assert_eq!(out, "---\nMDArtifact_Type: Snippet\n---\n# b\n");
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct Patcher;

impl Patcher {
    /// Set (or, with `""`, remove) the title or the description: body edits of the H1 line and
    /// the description lines (D-55, D-76); `path` is vault-relative. Removing the title while a
    /// description exists, a description without a title and a value the head cannot carry are
    /// refused; the result is re-parsed and only the field may differ.
    pub fn field(
        &self,
        content: &str,
        path: &str,
        field: FmField,
        value: &str,
    ) -> Result<String, PatchError> {
        let bad = PatchError::Unrepresentable(field.as_str());
        let mut want = DocumentParser::new().parse(content, path);
        if !head::in_body(want.frontmatter.artifact_type) {
            return Err(bad);
        }
        let at = frontmatter_end(content);
        let body = content.get(at..).ok_or(bad.clone())?;
        let h = Head::scan(body);
        let eol = if content.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let (range, with) = match field {
            FmField::Title => {
                let ok = head::title_ok(value) && (!value.is_empty() || h.description.is_none());
                if !ok {
                    return Err(match value.is_empty() {
                        true => PatchError::Unrepresentable(FmField::Description.as_str()),
                        false => bad,
                    });
                }
                let mut with = if value.is_empty() {
                    String::new()
                } else {
                    format!("# {value}{eol}")
                };
                // An inserted H1 would turn the first body lines into its description (§1.5); a blank
                // line after it keeps them as they were.
                if h.title.is_none()
                    && !value.is_empty()
                    && Head::scan(&format!("{with}{body}")).description.is_some()
                {
                    with.push_str(eol);
                }
                // The old line keeps its own terminator, so a last line without one stays so.
                let end = if h.title.is_some() { h.title_end } else { 0 };
                (at..at + end, with)
            }
            FmField::Description => {
                if h.title.is_none() && !value.is_empty() {
                    return Err(bad);
                }
                if !value.is_empty() && !head::description_ok(value) {
                    return Err(bad);
                }
                let with = if value.is_empty() {
                    String::new()
                } else {
                    format!("{}{eol}", value.split('\n').collect::<Vec<_>>().join(eol))
                };
                (at + h.title_end..at + h.end, with)
            }
        };
        // A title line that ended the file without a terminator needs one before the description.
        let prefix = if field == FmField::Description
            && !value.is_empty()
            && !body.get(..h.title_end).unwrap_or("").ends_with('\n')
        {
            eol
        } else {
            ""
        };
        let out = splice(content, &range, &format!("{prefix}{with}")).ok_or(bad.clone())?;
        let slot = match field {
            FmField::Title => &mut want.frontmatter.title,
            FmField::Description => &mut want.frontmatter.description,
        };
        *slot = (!value.is_empty()).then(|| value.to_owned());
        if DocumentParser::new().parse(&out, path) == want {
            Ok(out)
        } else {
            Err(bad)
        }
    }

    /// Replace the code `target` names; `path` is vault-relative.
    pub fn code(
        &self,
        content: &str,
        path: &str,
        target: &CodeTarget,
        code: &str,
    ) -> Result<String, PatchError> {
        // Flags are refused before the type's own format speaks (a flagged Variables note says Flagged).
        if DocumentParser::new().is_flagged(content) {
            FLAGGED.code_span(content, target)?;
        }
        let before = DocumentParser::new().parse(content, path);
        let kind = KindRegistry::of(before.frontmatter.artifact_type);
        let bad = PatchError::Unrepresentable("code");
        let span = kind
            .payload(before.layout.payload)
            .code_span(content, target);
        // The format's own refusals (variable sets, unsupported) come before the shape checks.
        if let Err(e @ (PatchError::Unsupported(_) | PatchError::Refused(Refusal::Variables))) =
            &span
        {
            return Err(e.clone());
        }
        let index = match target {
            CodeTarget::Single => {
                if !before.blocks.is_empty() {
                    return Err(PatchError::BlockNotFound(None));
                }
                None
            }
            CodeTarget::Block { index, .. } => Some(*index),
        };
        let range = span?;
        let new_code = js_trim_end(code);
        let out = splice_code(content, &range, new_code).ok_or(bad.clone())?;

        let after = DocumentParser::new().parse(&out, path);
        let ok = match index {
            None => {
                let mut want = before;
                want.code = new_code.to_owned();
                after == want
            }
            Some(i) => block_guard(&before, &after, i, new_code),
        };
        if ok { Ok(out) } else { Err(bad) }
    }

    /// Replace an index note's body, whatever its layout (fence, index or flagged); only the body's
    /// span changes.
    pub fn index_body(
        &self,
        content: &str,
        path: &str,
        new_code: &str,
    ) -> Result<String, PatchError> {
        let bad = PatchError::Unrepresentable("code");
        let before = DocumentParser::new().parse(content, path);
        let kind = KindRegistry::of(before.frontmatter.artifact_type);
        let range = kind
            .payload(before.layout.payload)
            .body_span(content, &before.code)?;
        let out = splice(content, &range, new_code).ok_or(bad.clone())?;
        // Guard: code, frontmatter, layout and block count; `vars` follow `code` and are not compared.
        let after = DocumentParser::new().parse(&out, path);
        let ok = after.code == new_code
            && after.frontmatter == before.frontmatter
            && after.layout == before.layout
            && after.blocks.len() == before.blocks.len();
        if ok { Ok(out) } else { Err(bad) }
    }
}

/// `content` with `r` replaced by `with`; `None` when `r` is not on char boundaries.
fn splice(content: &str, r: &Range<usize>, with: &str) -> Option<String> {
    Some(format!(
        "{}{with}{}",
        content.get(..r.start)?,
        content.get(r.end..)?
    ))
}

/// `content` with the fence code `r` replaced by `code`; the fence grows when `code` holds a run
/// that would close it (D-80), so any code is written inside a fence that holds it.
fn splice_code(content: &str, r: &Range<usize>, code: &str) -> Option<String> {
    let (open, close) = fence_runs(content, r)?;
    let want = fence_len(code);
    if open.len() >= want {
        return splice(content, r, &format!("{code}\n"));
    }
    let ticks = "`".repeat(want);
    Some(format!(
        "{}{ticks}{}{code}\n{}{ticks}{}",
        content.get(..open.start)?,
        content.get(open.end..r.start)?,
        content.get(r.end..close.start)?,
        content.get(close.end..)?
    ))
}

/// Block patch guard: frontmatter, file-level vars and every other block unchanged; the target keeps
/// its heading, description and fence language and gets exactly the new code (its detected vars
/// legitimately follow the code).
fn block_guard(
    before: &crate::model::ParsedArtifact,
    after: &crate::model::ParsedArtifact,
    i: usize,
    code: &str,
) -> bool {
    let same_shell = before.frontmatter == after.frontmatter
        && before.vars == after.vars
        && before.vars_error == after.vars_error
        && before.blocks.len() == after.blocks.len();
    let (Some(b), Some(a)) = (before.blocks.get(i), after.blocks.get(i)) else {
        return false;
    };
    let others = before
        .blocks
        .iter()
        .zip(&after.blocks)
        .enumerate()
        .all(|(n, (x, y))| n == i || x == y);
    same_shell
        && others
        && (
            a.heading.as_str(),
            a.description.as_str(),
            &a.fence_lang,
            a.code.as_str(),
        ) == (
            b.heading.as_str(),
            b.description.as_str(),
            &b.fence_lang,
            code,
        )
}
