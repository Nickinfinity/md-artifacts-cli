//! The `AIPrompt` kind.

use crate::kinds::{ArtifactKind, DeliveryKind, KindDescriptor};
use crate::names;
use crate::registry::{ArtifactType, Context, Format, Language, LanguageMode};

/// The `AIPrompt` artifact type's kind. Pattern: Flyweight (unit struct handed out as `&'static dyn
/// ArtifactKind`).
///
/// # Examples
///
/// ```
/// use mda_core::kinds::{prompt::AIPromptKind, ArtifactKind};
/// assert_eq!(AIPromptKind.descriptor().dir, mda_core::names::DIR_AI_PROMPTS);
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct AIPromptKind;

static DESCRIPTOR: KindDescriptor = KindDescriptor {
    artifact_type: ArtifactType::AIPrompt,
    dir: names::DIR_AI_PROMPTS,
    contexts: &[Context::Editor, Context::Terminal],
    default_enabled: true,
    output_name_key: None,
    multi_block: true,
    language: Some(Language {
        mode: LanguageMode::Hidden,
        default: "markdown",
    }),
    format: Format::Artifact,
    kind: DeliveryKind::Fragment,
    prefix: names::AI_PROMPT_PREFIX,
};

impl ArtifactKind for AIPromptKind {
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
