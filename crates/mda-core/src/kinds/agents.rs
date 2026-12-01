//! The `AIAgentsConfig` kind.

use crate::kinds::{ArtifactKind, DeliveryKind, KindDescriptor};
use crate::names;
use crate::registry::{ArtifactType, Context, Format, Language, LanguageMode, OutputNameKey};

/// The `AIAgentsConfig` artifact type's kind. Pattern: Flyweight (unit struct handed out as `&'static dyn
/// ArtifactKind`).
///
/// # Examples
///
/// ```
/// use mda_core::kinds::{agents::AIAgentsKind, ArtifactKind};
/// assert_eq!(AIAgentsKind.descriptor().dir, mda_core::names::DIR_AI_AGENTS_CONF);
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct AIAgentsKind;

static DESCRIPTOR: KindDescriptor = KindDescriptor {
    artifact_type: ArtifactType::AIAgentsConfig,
    dir: names::DIR_AI_AGENTS_CONF,
    contexts: &[Context::Explorer],
    default_enabled: true,
    writes_file: true,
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

impl ArtifactKind for AIAgentsKind {
    fn descriptor(&self) -> &'static KindDescriptor {
        &DESCRIPTOR
    }
}
