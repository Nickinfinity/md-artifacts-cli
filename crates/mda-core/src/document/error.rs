//! [`SerializeError`]: why the writer refused a model.

use crate::error::{FieldReason, Unrepresentable, VarsError};

/// Why [`crate::document::DocumentWriter::write`] refused a model. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// use mda_core::document::SerializeError;
/// let e = SerializeError::TooLarge { size: 2 };
/// assert!(matches!(e, SerializeError::TooLarge { .. }));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SerializeError {
    /// A semantic vks check failed (`vks.*` code).
    Vars(VarsError),
    /// The emitter cannot write a value (`vks.unrepresentable`).
    Vks(Unrepresentable),
    /// The model cannot be carried by the format (`artifact.unrepresentable`); `field` is a path
    /// such as `title` or `blocks/0/code`.
    Field { field: String, reason: FieldReason },
    /// The output exceeds the caller's byte limit.
    TooLarge { size: usize },
    /// The type's payload format cannot be written by the generic pipeline (`artifact.unsupported_type`).
    Unsupported(crate::registry::ArtifactType),
}
