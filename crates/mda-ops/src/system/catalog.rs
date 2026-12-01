//! `TypeCatalog`: the `initialize.types` rows from the kind registry (T5.3).

use serde::Serialize;

use crate::{ArtifactKind, KindDescriptor};

/// The `initialize.types` payload: one descriptor row per artifact kind, in registry order.
///
/// Pattern: DTO / Adapter (adapts the kind registry to the wire rows; serializes as a bare array).
///
/// # Examples
///
/// ```
/// use mda_ops::KindRegistry;
/// use mda_ops::system::catalog::TypeCatalog;
/// let json = serde_json::to_value(TypeCatalog::new(KindRegistry::all())).unwrap();
/// assert_eq!(json.as_array().map(Vec::len), Some(7));
/// ```
#[derive(Serialize)]
#[serde(transparent)]
pub struct TypeCatalog {
    rows: Vec<&'static KindDescriptor>,
}

impl TypeCatalog {
    /// Collects each kind's descriptor, keeping the given order.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_ops::KindRegistry;
    /// use mda_ops::system::catalog::TypeCatalog;
    /// let _ = TypeCatalog::new(KindRegistry::all());
    /// ```
    pub fn new(kinds: &[&'static dyn ArtifactKind]) -> Self {
        Self {
            rows: kinds.iter().map(|k| k.descriptor()).collect(),
        }
    }
}
