//! The `Command` kind's schema.

use crate::names;
use crate::properties::key::set_text;
use crate::properties::shared::SHARED;
use crate::properties::{CompositeSchema, PropValue, PropertyKey, PropertySchema, ValueShape};

/// The `env` key (wire `env`). Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::properties::command::ENV.disk, mda_core::names::KEY_COMMAND_ENV);
/// ```
pub static ENV: PropertyKey = PropertyKey {
    disk: names::KEY_COMMAND_ENV,
    wire: "env",
    shape: ValueShape::Scalar,
    read: |fm, v| set_text(&mut fm.env, v),
    write: |m| PropValue::Text(&m.env),
};

static OWN: CompositeSchema = CompositeSchema::new(&SHARED, &[&ENV]);

/// The `Command` kind's schema. Pattern: Strategy (concrete).
///
/// # Examples
///
/// ```
/// let _ = mda_core::properties::CommandProperties;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct CommandProperties;

impl PropertySchema for CommandProperties {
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
