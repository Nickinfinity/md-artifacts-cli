//! The payload formats (W7): how a note's body carries its code — one fence, several `##` blocks,
//! `%%` flag regions, `## Set` variable sets, an index member list. Each format is one unit struct
//! implementing the three role traits ([`PayloadReader`], [`PayloadWriter`], [`PayloadPatcher`]);
//! [`PayloadFormat`] is their union, handed out by `ArtifactKind::payload` (D-68).

pub mod contract;
pub mod flagged;
pub mod index_list;
pub mod leetcode_sections;
pub mod markdown_template;
pub mod multi_fence;
pub mod patch;
pub mod read;
pub mod scope;
pub mod single_fence;
pub mod variable_sets;
pub mod write;

use std::ops::Range;

use crate::document::{CodeTarget, PatchError, SerializeError};
use crate::error::VarsError;
use crate::kinds::KindDescriptor;
use crate::model::{ArtifactModel, Layout, ParsedBlock, ParsedVar, PayloadKind};

/// The info string the emitter writes on a defaults fence (W7d): Obsidian highlights the body as
/// YAML (first word), and `VKs` keeps it apart from a YAML code fence.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::payload::DEFAULTS_INFO, "yaml VKs");
/// ```
pub const DEFAULTS_INFO: &str = "yaml VKs";

/// Fence language reported for a flag-delimited or index payload (the note's own markdown).
pub(crate) const PAYLOAD_LANG: &str = "markdown";

pub use flagged::{FLAGGED, FlaggedMarkdownPayload};
pub use index_list::{INDEX_LIST, IndexListPayload};
pub use leetcode_sections::{LEETCODE_SECTIONS, LeetCodeSectionsPayload};
pub use markdown_template::{MARKDOWN_TEMPLATE, MarkdownTemplatePayload};
pub use multi_fence::{MULTI_FENCE, MultiFencePayload};
pub use single_fence::{SINGLE_FENCE, SingleFencePayload};
pub use variable_sets::{VARIABLE_SETS, VariableSetsPayload};

/// What a payload reader found in a note's body. Pattern: DTO (today's private parse `Payload`).
///
/// # Examples
///
/// ```
/// let p = mda_core::payload::PayloadParts::default();
/// assert!(p.blocks.is_empty() && p.code.is_empty());
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PayloadParts {
    /// The single-body code (empty for multi-block notes).
    pub code: String,
    /// The language of the payload's fence, when one carries it.
    pub fence_lang: Option<String>,
    /// File-level defaults.
    pub vars: Vec<ParsedVar>,
    /// The `##` blocks (multi-block notes, variable sets).
    pub blocks: Vec<ParsedBlock>,
    /// A file-level defaults error.
    pub vars_error: Option<VarsError>,
    /// The layout the reader saw.
    pub layout: Layout,
}

/// Reads a note's payload. Pattern: Strategy (read role of a [`PayloadFormat`]).
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_core::payload::PayloadReader) {}
/// ```
pub trait PayloadReader: Sync {
    /// Read the payload of the whole note `content`; `scope` binds the defaults fence (D-123); `layout` is the parser's candidate (Flags when
    /// flag regions were found, else Index when `MDArtifact_Index` is true, else Fence; D-86).
    fn read(&self, content: &str, layout: PayloadKind, scope: &dyn scope::VarScope)
    -> PayloadParts;
}

/// Writes a model's payload (the body after the frontmatter). Pattern: Strategy (write role).
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_core::payload::PayloadWriter) {}
/// ```
pub trait PayloadWriter: Sync {
    /// The body bytes for `m` (no frontmatter).
    fn write(&self, m: &ArtifactModel) -> Result<String, SerializeError>;
}

/// Locates the bytes a patch replaces. Pattern: Strategy (patch role).
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_core::payload::PayloadPatcher) {}
/// ```
pub trait PayloadPatcher: Sync {
    /// The full code range `target` names (`artifact.patch` code edits; flags refused first).
    fn code_span(&self, content: &str, target: &CodeTarget) -> Result<Range<usize>, PatchError>;
    /// The span of the body `code` occupies (index body edits: the trimmed fence span).
    fn body_span(&self, content: &str, code: &str) -> Result<Range<usize>, PatchError>;
}

/// One payload format: read, write and patch. Pattern: Strategy (the union the kinds hand out).
///
/// # Examples
///
/// ```
/// fn _takes(_: &'static dyn mda_core::payload::PayloadFormat) {}
/// _takes(&mda_core::payload::SINGLE_FENCE);
/// ```
pub trait PayloadFormat: PayloadReader + PayloadWriter + PayloadPatcher {}

impl<T: PayloadReader + PayloadWriter + PayloadPatcher> PayloadFormat for T {}

/// The format a fence / flags / index note of a generic kind uses (every kind but Variables and
/// LeetCode): Flags → [`FLAGGED`], Index → [`INDEX_LIST`], Fence → [`MULTI_FENCE`] when the kind
/// allows several blocks, else [`SINGLE_FENCE`].
///
/// # Examples
///
/// ```
/// use mda_core::{kinds::KindRegistry, model::PayloadKind, payload::standard, registry::ArtifactType};
/// let d = KindRegistry::of(ArtifactType::Snippet).descriptor();
/// let _f = standard(d, PayloadKind::Fence);
/// ```
pub fn standard(d: &KindDescriptor, layout: PayloadKind) -> &'static dyn PayloadFormat {
    match layout {
        PayloadKind::Flags => &FLAGGED,
        PayloadKind::Index => &INDEX_LIST,
        PayloadKind::Fence if d.multi_block => &MULTI_FENCE,
        PayloadKind::Fence => &SINGLE_FENCE,
    }
}
