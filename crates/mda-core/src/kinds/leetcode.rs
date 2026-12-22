//! The `LeetCode` kind.

use crate::kinds::{ArtifactKind, DeliveryKind, KindDescriptor};
use crate::names;
use crate::registry::{ArtifactType, Format};

/// The `LeetCode` artifact type's kind. Pattern: Flyweight (unit struct handed out as `&'static dyn
/// ArtifactKind`).
///
/// # Examples
///
/// ```
/// use mda_core::kinds::{leetcode::LeetCodeKind, ArtifactKind};
/// assert_eq!(LeetCodeKind.descriptor().dir, mda_core::names::DIR_LEETCODE);
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct LeetCodeKind;

static DESCRIPTOR: KindDescriptor = KindDescriptor {
    // Exercises (D-20): their own format; no insertion context; disabled by default.
    artifact_type: ArtifactType::LeetCode,
    dir: names::DIR_LEETCODE,
    contexts: &[],
    default_enabled: false,
    output_name_key: None,
    multi_block: false,
    language: None,
    format: Format::LeetCode,
    kind: DeliveryKind::None,
    prefix: names::LEETCODE_PREFIX,
};

impl ArtifactKind for LeetCodeKind {
    fn descriptor(&self) -> &'static KindDescriptor {
        &DESCRIPTOR
    }

    fn props(&self) -> &'static dyn crate::properties::PropertySchema {
        &crate::properties::LeetCodeProperties
    }

    fn payload(
        &self,
        _layout: crate::model::PayloadKind,
    ) -> &'static dyn crate::payload::PayloadFormat {
        &crate::payload::LEETCODE_SECTIONS
    }

    fn output_name(&self) -> Option<&'static dyn crate::naming::policy::OutputNamePolicy> {
        None
    }

    fn var_scope(&self) -> &'static dyn crate::payload::scope::VarScope {
        &crate::payload::scope::FILE_SCOPE
    }

    fn delivery(&self) -> &'static dyn crate::delivery::Delivery {
        &crate::delivery::NO_DELIVERY
    }
}
