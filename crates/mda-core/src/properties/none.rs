//! The schema of the kinds without own keys (`Snippet`, `AIPrompt`, `Variables`).

use crate::properties::shared::SHARED;
use crate::properties::{CompositeSchema, PropertyKey, PropertySchema};

static OWN: CompositeSchema = CompositeSchema::new(&SHARED, &[]);

/// The schema of the kinds without own keys (`Snippet`, `AIPrompt`, `Variables`). Pattern: Strategy (concrete).
///
/// # Examples
///
/// ```
/// let _ = mda_core::properties::NoOwnProperties;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct NoOwnProperties;

impl PropertySchema for NoOwnProperties {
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
