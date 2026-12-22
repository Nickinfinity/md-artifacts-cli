//! `TypeCatalog`: the `initialize.types` rows from the kind registry (T5.3; `propertyKeys` W6).

use serde::Serialize;

use crate::{ArtifactKind, KindDescriptor};

/// One `initialize.types` row: the kind's descriptor fields, then its frontmatter keys (W6, D-63:
/// every disk key in emit order, an additive tail like `kind` / `prefix`).
///
/// Pattern: DTO.
///
/// # Examples
///
/// ```
/// use mda_ops::KindRegistry;
/// use mda_ops::system::catalog::TypeCatalogRow;
/// let json = serde_json::to_value(TypeCatalogRow::new(KindRegistry::all()[0])).unwrap();
/// assert_eq!(json["propertyKeys"][0], "MDArtifact_Type");
/// ```
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TypeCatalogRow {
    #[serde(flatten)]
    descriptor: &'static KindDescriptor,
    property_keys: Vec<&'static str>,
}

impl TypeCatalogRow {
    /// The row of `kind`.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_ops::KindRegistry;
    /// let _ = mda_ops::system::catalog::TypeCatalogRow::new(KindRegistry::all()[0]);
    /// ```
    pub fn new(kind: &'static dyn ArtifactKind) -> Self {
        Self {
            descriptor: kind.descriptor(),
            property_keys: kind.props().keys().iter().map(|k| k.disk).collect(),
        }
    }
}

/// The `initialize.types` payload: one [`TypeCatalogRow`] per artifact kind, in registry order.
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
    rows: Vec<TypeCatalogRow>,
}

impl TypeCatalog {
    /// Collects each kind's row, keeping the given order.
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
            rows: kinds.iter().map(|&k| TypeCatalogRow::new(k)).collect(),
        }
    }
}
