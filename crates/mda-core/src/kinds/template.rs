//! The `Template` kind.

use crate::kinds::{ArtifactKind, DeliveryKind, KindDescriptor};
use crate::names;
use crate::registry::{ArtifactType, Context, Format, Language, LanguageMode, OutputNameKey};

/// The `Template` artifact type's kind. Pattern: Flyweight (unit struct handed out as `&'static dyn
/// ArtifactKind`).
///
/// # Examples
///
/// ```
/// use mda_core::kinds::{template::TemplateKind, ArtifactKind};
/// assert_eq!(TemplateKind.descriptor().dir, mda_core::names::DIR_TEMPLATES);
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct TemplateKind;

static DESCRIPTOR: KindDescriptor = KindDescriptor {
    artifact_type: ArtifactType::Template,
    dir: names::DIR_TEMPLATES,
    contexts: &[Context::Explorer],
    default_enabled: false,
    output_name_key: Some(OutputNameKey::Extension),
    multi_block: false,
    language: Some(Language {
        mode: LanguageMode::Free,
        default: "",
    }),
    format: Format::Artifact,
    kind: DeliveryKind::WholeFile,
    prefix: names::TEMPLATE_PREFIX,
};

impl ArtifactKind for TemplateKind {
    fn descriptor(&self) -> &'static KindDescriptor {
        &DESCRIPTOR
    }

    fn props(&self) -> &'static dyn crate::properties::PropertySchema {
        &crate::properties::TemplateProperties
    }

    fn payload(
        &self,
        layout: crate::model::PayloadKind,
    ) -> &'static dyn crate::payload::PayloadFormat {
        use crate::model::PayloadKind::Index;
        match layout {
            Index => crate::payload::standard(self.descriptor(), layout),
            _ => &crate::payload::MARKDOWN_TEMPLATE,
        }
    }

    fn output_name(&self) -> Option<&'static dyn crate::naming::policy::OutputNamePolicy> {
        Some(&crate::naming::policy::TemplateNaming)
    }

    fn var_scope(&self) -> &'static dyn crate::payload::scope::VarScope {
        &crate::payload::scope::FILE_SCOPE
    }

    fn delivery(&self) -> &'static dyn crate::delivery::Delivery {
        &crate::delivery::WHOLE_FILE_DELIVERY
    }
}
