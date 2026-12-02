//! The `AIAgentsInstructions` kind's schema.

use crate::names;
use crate::properties::key::set_text;
use crate::properties::shared::SHARED;
use crate::properties::{CompositeSchema, PropValue, PropertyKey, PropertySchema, ValueShape};

/// The `provider` key (wire `provider`). Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::properties::agents::PROVIDER.disk, mda_core::names::KEY_AGENTS_PROVIDER);
/// ```
pub static PROVIDER: PropertyKey = PropertyKey {
    disk: names::KEY_AGENTS_PROVIDER,
    wire: "provider",
    shape: ValueShape::Scalar,
    read: |fm, v| set_text(&mut fm.provider, v),
    write: |m| PropValue::Text(&m.provider),
};

/// The `model` key (wire `model`). Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::properties::agents::MODEL.disk, mda_core::names::KEY_AGENTS_MODEL);
/// ```
pub static MODEL: PropertyKey = PropertyKey {
    disk: names::KEY_AGENTS_MODEL,
    wire: "model",
    shape: ValueShape::Scalar,
    read: |fm, v| set_text(&mut fm.model, v),
    write: |m| PropValue::Text(&m.model),
};

/// The `version` key (wire `version`). Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::properties::agents::VERSION.disk, mda_core::names::KEY_AGENTS_VERSION);
/// ```
pub static VERSION: PropertyKey = PropertyKey {
    disk: names::KEY_AGENTS_VERSION,
    wire: "version",
    shape: ValueShape::Scalar,
    read: |fm, v| set_text(&mut fm.version, v),
    write: |m| PropValue::Text(&m.version),
};

/// The `target` key (wire `target`). Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::properties::agents::TARGET.disk, mda_core::names::KEY_AGENTS_TARGET);
/// ```
pub static TARGET: PropertyKey = PropertyKey {
    disk: names::KEY_AGENTS_TARGET,
    wire: "target",
    shape: ValueShape::Scalar,
    read: |fm, v| set_text(&mut fm.target, v),
    write: |m| PropValue::Text(&m.target),
};

static OWN: CompositeSchema =
    CompositeSchema::new(&SHARED, &[&PROVIDER, &MODEL, &VERSION, &TARGET]);

/// The `AIAgentsInstructions` kind's schema. Pattern: Strategy (concrete).
///
/// # Examples
///
/// ```
/// let _ = mda_core::properties::AIAgentsInsProperties;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct AIAgentsInsProperties;

impl PropertySchema for AIAgentsInsProperties {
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
