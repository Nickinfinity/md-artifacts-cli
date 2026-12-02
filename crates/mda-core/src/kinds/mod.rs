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

use crate::model::PayloadKind;
use crate::payload::PayloadFormat;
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
}
