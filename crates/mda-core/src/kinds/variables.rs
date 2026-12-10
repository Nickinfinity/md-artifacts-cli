//! The `Variables` kind.

use crate::kinds::{ArtifactKind, DeliveryKind, KindDescriptor};
use crate::names;
use crate::registry::{ArtifactType, Context, Format};

/// The `Variables` artifact type's kind. Pattern: Flyweight (unit struct handed out as `&'static dyn
/// ArtifactKind`).
///
/// # Examples
///
/// ```
/// use mda_core::kinds::{variables::VariablesKind, ArtifactKind};
/// assert_eq!(VariablesKind.descriptor().dir, mda_core::names::DIR_VARIABLES);
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct VariablesKind;

static DESCRIPTOR: KindDescriptor = KindDescriptor {
    // `multi_block` = sub-sets (spec §5); no fence language.
    artifact_type: ArtifactType::Variables,
    dir: names::DIR_VARIABLES,
    contexts: &[Context::All],
    default_enabled: false,
    output_name_key: None,
    multi_block: true,
    language: None,
    format: Format::Artifact,
    kind: DeliveryKind::Data,
    prefix: names::VARIABLES_PREFIX,
};

impl ArtifactKind for VariablesKind {
    fn descriptor(&self) -> &'static KindDescriptor {
        &DESCRIPTOR
    }

    fn props(&self) -> &'static dyn crate::properties::PropertySchema {
        &crate::properties::NoOwnProperties
    }

    fn payload(
        &self,
        _layout: crate::model::PayloadKind,
    ) -> &'static dyn crate::payload::PayloadFormat {
        &crate::payload::VARIABLE_SETS
    }

    fn output_name(&self) -> Option<&'static dyn crate::naming::policy::OutputNamePolicy> {
        None
    }

    fn var_scope(&self) -> &'static dyn crate::payload::scope::VarScope {
        &crate::payload::scope::BLOCK_SCOPE
    }

    fn delivery(&self) -> &'static dyn crate::delivery::Delivery {
        &crate::delivery::NO_DELIVERY
    }
}
