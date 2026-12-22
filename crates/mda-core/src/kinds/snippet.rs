//! The `Snippet` kind.

use crate::kinds::{ArtifactKind, DeliveryKind, KindDescriptor};
use crate::names;
use crate::registry::{ArtifactType, Context, Format, Language, LanguageMode};

/// The `Snippet` artifact type's kind. Pattern: Flyweight (unit struct handed out as `&'static dyn
/// ArtifactKind`).
///
/// # Examples
///
/// ```
/// use mda_core::kinds::{snippet::SnippetKind, ArtifactKind};
/// assert_eq!(SnippetKind.descriptor().dir, mda_core::names::DIR_SNIPPETS);
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct SnippetKind;

static DESCRIPTOR: KindDescriptor = KindDescriptor {
    artifact_type: ArtifactType::Snippet,
    dir: names::DIR_SNIPPETS,
    contexts: &[Context::Editor],
    default_enabled: true,
    output_name_key: None,
    multi_block: true,
    language: Some(Language {
        mode: LanguageMode::Free,
        default: "",
    }),
    format: Format::Artifact,
    kind: DeliveryKind::Fragment,
    prefix: names::SNIPPET_PREFIX,
};

impl ArtifactKind for SnippetKind {
    fn descriptor(&self) -> &'static KindDescriptor {
        &DESCRIPTOR
    }

    fn props(&self) -> &'static dyn crate::properties::PropertySchema {
        &crate::properties::NoOwnProperties
    }

    fn payload(
        &self,
        layout: crate::model::PayloadKind,
    ) -> &'static dyn crate::payload::PayloadFormat {
        crate::payload::standard(self.descriptor(), layout)
    }

    fn output_name(&self) -> Option<&'static dyn crate::naming::policy::OutputNamePolicy> {
        None
    }

    fn var_scope(&self) -> &'static dyn crate::payload::scope::VarScope {
        &crate::payload::scope::BLOCK_SCOPE
    }

    fn delivery(&self) -> &'static dyn crate::delivery::Delivery {
        &crate::delivery::FRAGMENT_DELIVERY
    }
}
