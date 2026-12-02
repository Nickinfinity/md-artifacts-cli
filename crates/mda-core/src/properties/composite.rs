//! A kind's schema: the shared keys around the kind's own keys.

use crate::properties::shared::TAGS;
use crate::properties::{PropertyKey, PropertySchema, SharedProperties};

/// Shared head ++ own ++ shared tail. Pattern: Composite.
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::properties::CompositeSchema) {}
/// ```
#[derive(Debug)]
pub struct CompositeSchema {
    shared: &'static SharedProperties,
    own: &'static [&'static PropertyKey],
}

impl CompositeSchema {
    /// A schema of `shared` around `own` (`const`, so each kind holds it in a `static`).
    pub const fn new(
        shared: &'static SharedProperties,
        own: &'static [&'static PropertyKey],
    ) -> Self {
        Self { shared, own }
    }
}

impl CompositeSchema {
    fn chain(&self) -> impl Iterator<Item = &'static PropertyKey> {
        let (h, o, t) = (self.shared.head, self.own, self.shared.tail);
        h.iter().chain(o).chain(t).copied()
    }
}

impl PropertySchema for CompositeSchema {
    fn keys(&self) -> Vec<&'static PropertyKey> {
        self.chain().collect()
    }

    fn find(&self, disk: &str) -> Option<&'static PropertyKey> {
        self.chain().find(|k| k.disk == disk)
    }

    /// Head ++ own ++ `tags` (D-64: a patch never ranks against `index` / `paths`).
    fn rank(&self) -> Vec<&'static PropertyKey> {
        let (h, o) = (self.shared.head, self.own);
        h.iter().chain(o).chain([&&TAGS]).copied().collect()
    }
}
