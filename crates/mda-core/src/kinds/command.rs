//! The `Command` kind.

use crate::kinds::{ArtifactKind, DeliveryKind, KindDescriptor};
use crate::names;
use crate::registry::{ArtifactType, Context, Format, Language, LanguageMode};

/// The `Command` artifact type's kind. Pattern: Flyweight (unit struct handed out as `&'static dyn
/// ArtifactKind`).
///
/// # Examples
///
/// ```
/// use mda_core::kinds::{command::CommandKind, ArtifactKind};
/// assert_eq!(CommandKind.descriptor().dir, mda_core::names::DIR_COMMANDS);
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct CommandKind;

static DESCRIPTOR: KindDescriptor = KindDescriptor {
    artifact_type: ArtifactType::Command,
    dir: names::DIR_COMMANDS,
    contexts: &[Context::Terminal],
    default_enabled: false,
    output_name_key: None,
    multi_block: true,
    language: Some(Language {
        mode: LanguageMode::Locked,
        default: "bash",
    }),
    format: Format::Artifact,
    kind: DeliveryKind::Fragment,
    prefix: names::COMMAND_PREFIX,
};

impl ArtifactKind for CommandKind {
    fn descriptor(&self) -> &'static KindDescriptor {
        &DESCRIPTOR
    }

    fn props(&self) -> &'static dyn crate::properties::PropertySchema {
        &crate::properties::CommandProperties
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
