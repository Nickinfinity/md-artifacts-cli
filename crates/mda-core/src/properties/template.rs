//! The `Template` kind's schema.

use crate::names;
use crate::properties::key::set_text;
use crate::properties::shared::SHARED;
use crate::properties::{CompositeSchema, PropValue, PropertyKey, PropertySchema, ValueShape};

/// The `extension` key (wire `extension`). Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::properties::template::EXTENSION.disk, mda_core::names::KEY_EXTENSION);
/// ```
pub static EXTENSION: PropertyKey = PropertyKey {
    disk: names::KEY_EXTENSION,
    wire: "extension",
    shape: ValueShape::Scalar,
    read: |fm, v| set_text(&mut fm.extension, v),
    write: |m| PropValue::Text(&m.extension),
};

static OWN: CompositeSchema = CompositeSchema::new(&SHARED, &[&EXTENSION]);

/// The `Template` kind's schema. Pattern: Strategy (concrete).
///
/// # Examples
///
/// ```
/// let _ = mda_core::properties::TemplateProperties;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct TemplateProperties;

impl PropertySchema for TemplateProperties {
    fn keys(&self) -> Vec<&'static PropertyKey> {
        OWN.keys()
    }

    fn find(&self, disk: &str) -> Option<&'static PropertyKey> {
        OWN.find(disk)
    }

    fn rank(&self) -> Vec<&'static PropertyKey> {
        OWN.rank()
    }
}
