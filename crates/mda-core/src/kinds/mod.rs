//! The artifact kinds (W5): one unit struct per artifact type, each answering for its type's
//! behaviour. W5 holds the data (`descriptor`); later waves add one method per wave with its type
//! (D-39: W6 `props`, W7 `payload`, W8 `output_name`, W9 `var_scope`, W10 `delivery`).

pub mod agents;
pub mod command;
pub mod descriptor;
pub mod leetcode;
pub mod prompt;
pub mod registry;
pub mod snippet;
pub mod template;
pub mod variables;

pub use descriptor::{DeliveryKind, KindDescriptor};
pub use registry::KindRegistry;

use crate::delivery::Delivery;
use crate::model::PayloadKind;
use crate::naming::policy::OutputNamePolicy;
use crate::payload::PayloadFormat;
use crate::payload::scope::VarScope;
use crate::properties::PropertySchema;

/// One artifact type's behaviour. Pattern: Abstract Factory (each kind hands out its type's
/// strategies; W5: its descriptor). `Sync` so kinds live in a `static` registry.
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_core::kinds::ArtifactKind) {}
/// ```
pub trait ArtifactKind: Sync {
    /// The type's static data (the row `initialize.types` reports).
    fn descriptor(&self) -> &'static KindDescriptor;

    /// The type's frontmatter keys (W6).
    fn props(&self) -> &'static dyn PropertySchema;

    /// The format that carries the payload of a note of this type laid out as `layout` (W7, D-68).
    fn payload(&self, layout: PayloadKind) -> &'static dyn PayloadFormat;

    /// The type's output-file-name policy; `None` for kinds that are not written to a workspace as
    /// a file of their own name (W8, T8.1 routes `naming::output_name` through it).
    fn output_name(&self) -> Option<&'static dyn OutputNamePolicy>;

    /// How the type binds its `yaml VKs` defaults (W9, D-121).
    fn var_scope(&self) -> &'static dyn VarScope;

    /// How the type's artifacts leave the vault (W10, D-139).
    fn delivery(&self) -> &'static dyn Delivery;

    /// Whether artifacts of this kind are written as a whole file (D-137: derived from the delivery
    /// strategy, no descriptor flag).
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_core::{kinds::KindRegistry, registry::ArtifactType};
    /// assert!(KindRegistry::of(ArtifactType::Template).writes_file());
    /// assert!(!KindRegistry::of(ArtifactType::Snippet).writes_file());
    /// ```
    fn writes_file(&self) -> bool {
        self.delivery().name() == crate::delivery::WHOLE_FILE_DELIVERY.name()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::ArtifactType as T;

    #[test]
    fn every_kind_maps_its_output_name_policy() {
        // Zero-sized policies share one address, so presence per kind is what can be pinned; the
        // name keys the descriptors carry say which kinds compose a name (D-107).
        assert_eq!(KindRegistry::all().len(), 7);
        for k in KindRegistry::all() {
            let d = k.descriptor();
            let want = matches!(d.artifact_type, T::Template | T::AIAgentsInstructions);
            assert_eq!(k.output_name().is_some(), want, "{:?}", d.artifact_type);
            assert_eq!(d.output_name_key.is_some(), want, "{:?}", d.artifact_type);
        }
    }

    #[test]
    fn every_kind_maps_its_var_scope() {
        // D-121 (W9 format): WholeFile kinds bind one fence per file, Fragment kinds per block.
        for k in KindRegistry::all() {
            let d = k.descriptor();
            let want = match d.artifact_type {
                T::Template | T::AIAgentsInstructions | T::LeetCode => "file",
                T::Snippet | T::Command | T::AIPrompt | T::Variables => "block",
            };
            assert_eq!(k.var_scope().name(), want, "{:?}", d.artifact_type);
        }
    }

    #[test]
    fn every_kind_maps_its_delivery() {
        // D-141: the strategy agrees with the descriptor's delivery kind; LeetCode is None (D-139).
        use crate::kinds::DeliveryKind as K;
        for k in KindRegistry::all() {
            let d = k.descriptor();
            let want = match d.kind {
                K::WholeFile => "whole_file",
                K::Fragment => "fragment",
                K::Data | K::None => "none",
            };
            assert_eq!(k.delivery().name(), want, "{:?}", d.artifact_type);
        }
    }
}
