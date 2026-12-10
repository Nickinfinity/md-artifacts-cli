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
/// wire bytes; `writesFile` is derived from the delivery strategy, D-137). Pattern: Value
/// Object.
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::kinds::KindDescriptor) {}
/// ```
#[derive(Debug)]
pub struct KindDescriptor {
    pub artifact_type: ArtifactType,
    pub dir: &'static str,
    pub contexts: &'static [Context],
    pub default_enabled: bool,
    pub output_name_key: Option<OutputNameKey>,
    pub multi_block: bool,
    pub language: Option<Language>,
    pub format: Format,
    /// How artifacts of this kind are delivered.
    pub kind: DeliveryKind,
    /// The property-key prefix (`<Prefix>_<Property>`).
    pub prefix: &'static str,
}

impl serde::Serialize for KindDescriptor {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let writes_file = crate::kinds::KindRegistry::of(self.artifact_type).writes_file();
        let mut m = s.serialize_map(None)?;
        m.serialize_entry("type", &self.artifact_type)?;
        m.serialize_entry("dir", self.dir)?;
        m.serialize_entry("contexts", self.contexts)?;
        m.serialize_entry("defaultEnabled", &self.default_enabled)?;
        m.serialize_entry("writesFile", &writes_file)?;
        if let Some(k) = &self.output_name_key {
            m.serialize_entry("outputNameKey", k)?;
        }
        m.serialize_entry("multiBlock", &self.multi_block)?;
        if let Some(l) = &self.language {
            m.serialize_entry("language", l)?;
        }
        if !self.format.is_default() {
            m.serialize_entry("format", &self.format)?;
        }
        m.serialize_entry("kind", &self.kind)?;
        m.serialize_entry("prefix", self.prefix)?;
        m.end()
    }
}
