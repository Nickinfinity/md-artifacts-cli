//! [`DocumentWriter`] (W7, T7.3): the one path that emits a note's bytes, and the §1.4 single-line
//! rule. The frontmatter opener lives only here (guard `tests/no_unguarded_write.rs`).

use super::{RoundTripGuard, head};
use crate::document::SerializeError;
use crate::error::FieldReason;
use crate::kinds::KindRegistry;
use crate::model::ArtifactModel;
use crate::names;
use crate::parse::text::js_trim;
use crate::properties::PropValue;
use crate::vks;

/// The §1.4 single-line rule (`safeYamlValue`, `artifact-serializer.service.ts:328-330`): every
/// `\r\n` / `\r` / `\n` becomes one space, runs of spaces collapse, then JS `trim`. A newline would
/// otherwise inject a sibling frontmatter key on re-parse.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::document::writer::single_line(" a\r\nb   c\n"), "a b c");
/// ```
pub fn single_line(s: &str) -> String {
    let flat = s.replace("\r\n", " ").replace(['\r', '\n'], " ");
    let mut out = String::with_capacity(flat.len());
    let mut prev_space = false;
    for c in flat.chars() {
        if c == ' ' && prev_space {
            continue;
        }
        prev_space = c == ' ';
        out.push(c);
    }
    js_trim(&out).to_owned()
}

/// Emits a model as file bytes (spec §1.4, §2.1, §3, §7.6; vks bodies as YAML only, D-8) —
/// frontmatter, then the payload through the kind's `PayloadFormat` — and always runs the
/// [`RoundTripGuard`] before returning them. The title and description follow the frontmatter as an
/// H1 and plain lines (D-55). Pattern: Template Method.
///
/// # Examples
///
/// ```
/// use mda_core::{document::DocumentWriter, model::ArtifactModel};
/// let m: ArtifactModel = serde_json::from_str(r#"{"artifactType":"Snippet"}"#).unwrap();
/// assert!(DocumentWriter::new().write(&m, 1 << 20).unwrap().starts_with("---\nMDArtifact_Type: Snippet\n"));
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct DocumentWriter {
    guard: RoundTripGuard,
}

impl DocumentWriter {
    /// A writer with its guard.
    pub const fn new() -> Self {
        Self {
            guard: RoundTripGuard,
        }
    }

    /// Emit `m`, at most `max_bytes` long: vks checks, multi-block refusal, frontmatter, payload,
    /// size, then the round-trip guard (W-11) — always, so a model the format cannot carry is
    /// refused rather than written lossy.
    pub fn write(&self, m: &ArtifactModel, max_bytes: usize) -> Result<String, SerializeError> {
        for b in &m.blocks {
            vks::check_vars(&b.vars).map_err(SerializeError::Vars)?;
        }
        if !m.artifact_type.info().multi_block && m.blocks.len() > 1 {
            return Err(SerializeError::Field {
                field: "blocks".to_owned(),
                reason: FieldReason::MultiBlock,
            });
        }
        let payload = KindRegistry::of(m.artifact_type)
            .payload(m.layout.payload)
            .write(m)?;
        let out = frontmatter(m) + &head(m)? + &payload;
        if out.len() > max_bytes {
            return Err(SerializeError::TooLarge { size: out.len() });
        }
        self.guard.check(m, &out)?;
        Ok(out)
    }
}

/// The note head: `# <title>` and the description lines, only for a non-empty title (D-76). A
/// description without a title, a title with a control character and a description line that
/// would end the description early or change the parse are refused, never collapsed; LeetCode
/// keeps both in its frontmatter until W11.
fn head(m: &ArtifactModel) -> Result<String, SerializeError> {
    let refuse = |field: &str| SerializeError::Field {
        field: field.to_owned(),
        reason: FieldReason::RoundTrip,
    };
    if !head::in_body(m.artifact_type) {
        return Ok(String::new());
    }
    if m.title.is_empty() {
        return if m.description.is_empty() {
            Ok(String::new())
        } else {
            Err(refuse(names::KEY_DESCRIPTION))
        };
    }
    if !head::title_ok(&m.title) {
        return Err(refuse(names::KEY_TITLE));
    }
    if !m.description.is_empty() && !head::description_ok(&m.description) {
        return Err(refuse(names::KEY_DESCRIPTION));
    }
    let desc = if m.description.is_empty() {
        String::new()
    } else {
        format!("{}\n", m.description)
    };
    Ok(format!("# {}\n{desc}", m.title))
}

/// Frontmatter in the kind's schema order (`MDArtifact_Index` and `paths` before `tags`); empty
/// values are omitted, strings go through [`single_line`]. Lists are YAML block lists (Obsidian
/// style), items emitted raw: the guard refuses any that do not survive the re-parse. The payload
/// language is not a property (W6, D-60): the fence carries it.
fn frontmatter(m: &ArtifactModel) -> String {
    let mut out = String::from("---\n");
    for k in KindRegistry::of(m.artifact_type).props().keys() {
        match (k.write)(m) {
            PropValue::Text(t) => {
                let s = single_line(t);
                if !s.is_empty() {
                    out.push_str(&format!("{}: {s}\n", k.disk));
                }
            }
            PropValue::Flag(true) => out.push_str(&format!("{}: true\n", k.disk)),
            PropValue::List(l) => out.push_str(&block_list(k.disk, l)),
            PropValue::Flag(false) | PropValue::Absent => {}
        }
    }
    out + "---\n"
}

/// `key:` then one `  - item` line per item; nothing for an empty list.
fn block_list(key: &str, items: &[String]) -> String {
    if items.is_empty() {
        return String::new();
    }
    let lines: String = items.iter().map(|i| format!("  - {i}\n")).collect();
    format!("{key}:\n{lines}")
}
