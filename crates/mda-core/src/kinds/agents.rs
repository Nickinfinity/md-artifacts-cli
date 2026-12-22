//! The `AIAgentsInstructions` kind.

use crate::kinds::{ArtifactKind, DeliveryKind, KindDescriptor};
use crate::names;
use crate::registry::{ArtifactType, Context, Format, Language, LanguageMode, OutputNameKey};

/// The `AIAgentsInstructions` artifact type's kind. Pattern: Flyweight (unit struct handed out as `&'static dyn
/// ArtifactKind`).
///
/// # Examples
///
/// ```
/// use mda_core::kinds::{agents::AIAgentsInstructionsKind, ArtifactKind};
/// assert_eq!(AIAgentsInstructionsKind.descriptor().dir, mda_core::names::DIR_AI_AGENTS_INSTRUCTIONS);
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct AIAgentsInstructionsKind;

static DESCRIPTOR: KindDescriptor = KindDescriptor {
    artifact_type: ArtifactType::AIAgentsInstructions,
    dir: names::DIR_AI_AGENTS_INSTRUCTIONS,
    contexts: &[Context::Explorer],
    default_enabled: true,
    output_name_key: Some(OutputNameKey::Target),
    multi_block: true,
    language: Some(Language {
        mode: LanguageMode::Free,
        default: "",
    }),
    format: Format::Artifact,
    kind: DeliveryKind::WholeFile,
    prefix: names::AI_AGENTS_INS_PREFIX,
};

impl ArtifactKind for AIAgentsInstructionsKind {
    fn descriptor(&self) -> &'static KindDescriptor {
        &DESCRIPTOR
    }

    fn props(&self) -> &'static dyn crate::properties::PropertySchema {
        &crate::properties::AIAgentsInsProperties
    }

    fn payload(
        &self,
        layout: crate::model::PayloadKind,
    ) -> &'static dyn crate::payload::PayloadFormat {
        crate::payload::standard(self.descriptor(), layout)
    }

    fn output_name(&self) -> Option<&'static dyn crate::naming::policy::OutputNamePolicy> {
        Some(&crate::naming::policy::AgentTargetNaming)
    }

    fn var_scope(&self) -> &'static dyn crate::payload::scope::VarScope {
        &crate::payload::scope::FILE_SCOPE
    }

    fn delivery(&self) -> &'static dyn crate::delivery::Delivery {
        &crate::delivery::WHOLE_FILE_DELIVERY
    }
}
