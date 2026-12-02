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
/// assert_eq!(mda_core::properties::template::EXTENSION.disk, mda_core::names::KEY_TEMPLATE_EXTENSION);
/// ```
pub static EXTENSION: PropertyKey = PropertyKey {
    disk: names::KEY_TEMPLATE_EXTENSION,
    wire: "extension",
    shape: ValueShape::Scalar,
    read: |fm, v| set_text(&mut fm.extension, v),
    write: |m| PropValue::Text(&m.extension),
};

/// The `Template_FileName` key (wire `outputFileName`, D-58). Pattern: Value Object.
///
/// # Examples
///
/// ```
/// use mda_core::properties::template::FILE_NAME;
/// assert_eq!(FILE_NAME.disk, mda_core::names::KEY_TEMPLATE_FILE_NAME);
/// ```
pub static FILE_NAME: PropertyKey = PropertyKey {
    disk: names::KEY_TEMPLATE_FILE_NAME,
    wire: "outputFileName",
    shape: ValueShape::Scalar,
    read: |fm, v| set_text(&mut fm.output_file_name, v),
    write: |m| PropValue::Text(&m.output_file_name),
};

static OWN: CompositeSchema = CompositeSchema::new(&SHARED, &[&EXTENSION, &FILE_NAME]);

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
