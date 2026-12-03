//! The `MarkdownTemplatePayload` payload format: the Template kind's Fence / Flags payload (F7.5).
//! A Template whose output is Markdown is written as `%%MD:` flag regions, any other as one fence;
//! either form is read and patched by the layout it has.

use std::ops::Range;

use super::{FLAGGED, PayloadParts, PayloadPatcher, PayloadReader, PayloadWriter, SINGLE_FENCE};
use crate::document::{CodeTarget, PatchError, SerializeError};
use crate::error::FieldReason;
use crate::model::{ArtifactModel, Layout, PayloadKind};
use crate::parse::fm_lines::strip;
use crate::payload::read::flags::extract_flagged_regions;

/// The payload format of a Template note: flags for Markdown output, one fence otherwise.
/// Pattern: Strategy (concrete format that picks between two others; Flyweight unit struct handed
/// out as `&'static dyn PayloadFormat`).
///
/// # Examples
///
/// ```
/// let _f: &'static dyn mda_core::payload::PayloadFormat = &mda_core::payload::MARKDOWN_TEMPLATE;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct MarkdownTemplatePayload;

/// The one [`MarkdownTemplatePayload`] instance. Pattern: Flyweight.
///
/// # Examples
///
/// ```
/// let _f = &mda_core::payload::MARKDOWN_TEMPLATE;
/// ```
pub static MARKDOWN_TEMPLATE: MarkdownTemplatePayload = MarkdownTemplatePayload;

/// Whether the Template's output is Markdown: `Template_Extension` is `md` or `Template_FileName`
/// ends with `.md`.
///
/// # Examples
///
/// ```
/// use mda_core::payload::markdown_template::outputs_markdown;
/// assert!(outputs_markdown("md", "") && outputs_markdown("", "a.md") && !outputs_markdown("ts", "a.ts"));
/// ```
pub fn outputs_markdown(extension: &str, output_file_name: &str) -> bool {
    extension == "md" || output_file_name.ends_with(".md")
}

/// Whether a flags layout carries what one fence cannot hold: notes, region names or `***` rules.
pub(crate) fn flag_chrome(l: &Layout) -> bool {
    !l.notes.trim().is_empty()
        || l.regions
            .iter()
            .any(|r| !r.name.trim().is_empty() || !r.notes.trim().is_empty() || r.rule)
}

impl PayloadReader for MarkdownTemplatePayload {
    fn read(&self, content: &str, layout: PayloadKind) -> PayloadParts {
        match layout {
            PayloadKind::Flags => FLAGGED.read(content, layout),
            _ => SINGLE_FENCE.read(content, layout),
        }
    }
}

impl PayloadWriter for MarkdownTemplatePayload {
    /// Flags when the output is Markdown (a fenced model becomes one unnamed region); one fence
    /// otherwise, refusing a flagged model whose notes or region names a fence cannot hold.
    fn write(&self, m: &ArtifactModel) -> Result<String, SerializeError> {
        if outputs_markdown(&m.extension, &m.output_file_name) {
            return FLAGGED.write(m);
        }
        if m.layout.payload == PayloadKind::Flags && flag_chrome(&m.layout) {
            return Err(SerializeError::Field {
                field: "layout".to_owned(),
                reason: FieldReason::RoundTrip,
            });
        }
        SINGLE_FENCE.write(m)
    }
}

/// The format whose layout `content` has: flagged when it holds a region, else one fence.
fn of(content: &str) -> &'static dyn PayloadPatcher {
    if extract_flagged_regions(strip(content)).is_empty() {
        &SINGLE_FENCE
    } else {
        &FLAGGED
    }
}

impl PayloadPatcher for MarkdownTemplatePayload {
    fn code_span(&self, content: &str, target: &CodeTarget) -> Result<Range<usize>, PatchError> {
        of(content).code_span(content, target)
    }

    fn body_span(&self, content: &str, code: &str) -> Result<Range<usize>, PatchError> {
        of(content).body_span(content, code)
    }
}
