//! [`Patcher`] (W7, T7.6): surgical in-place edits of a note. Every other byte is left as it is;
//! each result is re-parsed and checked before it is returned.

use std::ops::Range;

use crate::document::DocumentParser;
use crate::document::writer::single_line;
use crate::error::Refusal;
use crate::kinds::KindRegistry;
use crate::names;
use crate::parse::fm_lines::{body_range, key_of};
use crate::parse::text::js_trim_end;
use crate::payload::{FLAGGED, PayloadPatcher};
use crate::properties::PropertyKey;

/// The frontmatter fields a patch may set. Pattern: Value Object.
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
    /// The frontmatter key.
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

/// Edits a note's bytes in place: a frontmatter field, a block's code, an index body. The bytes
/// are located through the kind's `PayloadPatcher` (`kind.payload(layout)`).
/// Pattern: Facade (over the payload patch role).
///
/// # Examples
///
/// ```
/// use mda_core::{document::Patcher, document::FmField};
/// let out = Patcher.field("---\ntitle: a\n---\n", "Snippets/a.md", FmField::Title, "b").unwrap();
/// assert_eq!(out, "---\ntitle: b\n---\n");
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct Patcher;

impl Patcher {
    /// Set (or, with `""`, remove) one frontmatter field; `path` is vault-relative.
    pub fn field(
        &self,
        content: &str,
        path: &str,
        field: FmField,
        value: &str,
    ) -> Result<String, PatchError> {
        // Frontmatter bytes only, so a flagged body is safe (W7c; `patch_code` still refuses it).
        let bad = PatchError::Unrepresentable(field.as_str());
        let range = body_range(content).ok_or(PatchError::Refused(Refusal::NoFrontmatter))?;
        let v = single_line(value);
        let eol = if content.starts_with("---\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let body = content.get(range.clone()).ok_or(bad.clone())?;
        let mut want = DocumentParser::new().parse(content, path);
        // An absent key is inserted in the file's own kind's order (W6, D-64).
        let order = KindRegistry::of(want.frontmatter.artifact_type)
            .props()
            .rank();
        let edited = edit_lines(body, field.as_str(), &v, eol, &order);
        let out = splice(content, &range, &edited).ok_or(bad.clone())?;

        // Guard: only the field may differ, in the frontmatter and nowhere else.
        let slot = match field {
            FmField::Title => &mut want.frontmatter.title,
            FmField::Description => &mut want.frontmatter.description,
        };
        *slot = (!v.is_empty()).then_some(v);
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
        let out = splice(content, &range, &format!("{new_code}\n")).ok_or(bad.clone())?;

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

/// The text of a segment from `split_inclusive('\n')`, terminator removed.
fn text_of(seg: &str) -> &str {
    seg.trim_end_matches(['\n', '\r'])
}

/// The frontmatter `body` with `key` set to `v` (non-empty) or removed (empty), line by line so
/// every other byte survives. The parser reads the LAST duplicate, so that one is replaced; an
/// absent key goes before the first line `order` ranks after it.
fn edit_lines(body: &str, key: &str, v: &str, eol: &str, order: &[&PropertyKey]) -> String {
    let mut lines: Vec<String> = body.split_inclusive('\n').map(str::to_owned).collect();
    let is_key = |l: &String| key_of(text_of(l)) == Some(key);
    if v.is_empty() {
        let last_hit = lines.last().is_some_and(is_key);
        lines.retain(|l| !is_key(l));
        let mut out = lines.concat();
        if last_hit && out.ends_with('\n') {
            // The closing dashes' own terminator follows the body: don't leave a blank line.
            out.pop();
            if out.ends_with('\r') {
                out.pop();
            }
        }
        return out;
    }
    if let Some(i) = lines.iter().rposition(is_key) {
        if let Some(l) = lines.get_mut(i) {
            let term = l.get(text_of(l).len()..).unwrap_or("").to_owned();
            *l = format!("{key}: {v}{term}");
        }
        return lines.concat();
    }
    let rank = |k: &str| order.iter().position(|o| o.disk == k);
    let mine = rank(key);
    let at = lines
        .iter()
        .position(|l| {
            key_of(text_of(l)).and_then(rank) > mine && key_of(text_of(l)).and_then(rank).is_some()
        })
        .unwrap_or(lines.len());
    if at == lines.len() {
        if let Some(last) = lines.last_mut().filter(|l| !l.ends_with('\n')) {
            last.push_str(eol);
        }
        lines.push(format!("{key}: {v}"));
    } else {
        lines.insert(at, format!("{key}: {v}{eol}"));
    }
    lines.concat()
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
