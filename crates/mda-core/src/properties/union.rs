//! Every kind's keys in today's order, for the seam's reads (D-57; deleted in F6.2).

use crate::properties::agents::{MODEL, PROVIDER, TARGET, VERSION};
use crate::properties::command::ENV;
use crate::properties::shared::{DESCRIPTION, INDEX, LANGUAGE, PATHS, TAGS, TITLE, TYPE};
use crate::properties::template::EXTENSION;
use crate::properties::{PropertyKey, PropertySchema};

static ALL: [&PropertyKey; 13] = [
    &TYPE,
    &TITLE,
    &DESCRIPTION,
    &LANGUAGE,
    &EXTENSION,
    &PROVIDER,
    &MODEL,
    &VERSION,
    &ENV,
    &TARGET,
    &INDEX,
    &PATHS,
    &TAGS,
];

static RANK: [&PropertyKey; 11] = [
    &TYPE,
    &TITLE,
    &DESCRIPTION,
    &LANGUAGE,
    &EXTENSION,
    &PROVIDER,
    &MODEL,
    &VERSION,
    &ENV,
    &TARGET,
    &TAGS,
];

/// Every kind's keys in today's order, for the seam's reads (D-57; deleted in F6.2). Pattern: Composite.
///
/// # Examples
///
/// ```
/// let _ = mda_core::properties::UnionProperties;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct UnionProperties;

impl PropertySchema for UnionProperties {
    fn keys(&self) -> Vec<&'static PropertyKey> {
        ALL.to_vec()
    }

    fn find(&self, disk: &str) -> Option<&'static PropertyKey> {
        ALL.into_iter().find(|k| k.disk == disk)
    }

    /// Without `index` / `paths` (D-64).
    fn rank(&self) -> Vec<&'static PropertyKey> {
        RANK.to_vec()
    }
}
