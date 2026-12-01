//! A kind's static data: today's registry row plus its delivery kind and property prefix.

use crate::registry::{ArtifactType, Context, Format, Language, OutputNameKey};

/// How a kind's artifacts are delivered (plan B.1). Pattern: Value Object.
///
/// # Examples
///
/// ```
/// use mda_core::kinds::DeliveryKind;
/// assert_ne!(DeliveryKind::Fragment, DeliveryKind::WholeFile);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum DeliveryKind {
    /// Inserted into a file (Snippet, Command, AIPrompt).
    Fragment,
    /// Written as a whole file (Template, AIAgentsInstructions).
    WholeFile,
    /// Data for other artifacts (Variables).
    Data,
    /// Not delivered (LeetCode, until FT-13).
    None,
}

/// One kind's static data. Serializes to exactly today's `initialize.types` row (field order is
/// wire bytes); `kind` and `prefix` stay off the wire until the W5 format commit. Pattern: Value
/// Object.
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::kinds::KindDescriptor) {}
/// ```
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KindDescriptor {
    #[serde(rename = "type")]
    pub artifact_type: ArtifactType,
    pub dir: &'static str,
    pub contexts: &'static [Context],
    pub default_enabled: bool,
    pub writes_file: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_name_key: Option<OutputNameKey>,
    pub multi_block: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<Language>,
    #[serde(skip_serializing_if = "Format::is_default")]
    pub format: Format,
    /// How artifacts of this kind are delivered.
    #[serde(skip)]
    pub kind: DeliveryKind,
    /// The property-key prefix (`<Prefix>_<Property>`).
    #[serde(skip)]
    pub prefix: &'static str,
}
