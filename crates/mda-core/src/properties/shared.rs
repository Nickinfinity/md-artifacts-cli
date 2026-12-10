//! The keys every artifact kind shares.

use crate::names;
use crate::properties::key::set_list;
use crate::properties::{PropValue, PropertyKey, ValueShape};
use crate::registry::ArtifactType;

/// The shared keys: a head before a kind's own keys and a tail after them.
///
/// Pattern: Value Object (the shared half of a [`CompositeSchema`](crate::properties::CompositeSchema)).
///
/// # Examples
///
/// ```
/// fn _head(s: &mda_core::properties::SharedProperties) -> usize { s.head.len() }
/// ```
#[derive(Debug)]
pub struct SharedProperties {
    /// Keys emitted before the kind's own keys.
    pub head: &'static [&'static PropertyKey],
    /// Keys emitted after the kind's own keys.
    pub tail: &'static [&'static PropertyKey],
}

/// The `MDArtifact_Type` key (wire `artifactType`); only a valid type name is stored.
/// Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::properties::shared::TYPE.wire, "artifactType");
/// ```
pub static TYPE: PropertyKey = PropertyKey {
    disk: names::KEY_TYPE,
    wire: "artifactType",
    shape: ValueShape::Scalar,
    read: |fm, v| {
        if let PropValue::Text(t) = v
            && let Some(a) = ArtifactType::from_name(t)
        {
            fm.artifact_type = a;
        }
    },
    write: |m| PropValue::Text(m.artifact_type.as_str()),
};

/// The `index` flag (wire `index`): set only when the raw value was `true`. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::properties::shared::INDEX.disk, mda_core::names::KEY_MD_INDEX);
/// ```
pub static INDEX: PropertyKey = PropertyKey {
    disk: names::KEY_MD_INDEX,
    wire: "index",
    shape: ValueShape::Flag,
    read: |fm, v| {
        if let PropValue::Flag(b) = v {
            fm.index = Some(b);
        }
    },
    write: |m| PropValue::Flag(m.index),
};

/// The `paths` list (wire `paths`). Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::properties::shared::PATHS.disk, mda_core::names::KEY_PATHS);
/// ```
pub static PATHS: PropertyKey = PropertyKey {
    disk: names::KEY_PATHS,
    wire: "paths",
    shape: ValueShape::List,
    read: |fm, v| set_list(&mut fm.paths, v),
    write: |m| PropValue::List(&m.paths),
};

/// The `MDArtifact_SugDir` list (wire `sugDir`): suggested destination folders. Read and written
/// back unchanged on every kind, so a rewrite never drops it (its meaning arrives with delivery, W10).
/// Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::properties::shared::SUG_DIR.disk, mda_core::names::KEY_SUG_DIR);
/// ```
pub static SUG_DIR: PropertyKey = PropertyKey {
    disk: names::KEY_SUG_DIR,
    wire: "sugDir",
    shape: ValueShape::List,
    read: |fm, v| set_list(&mut fm.sug_dir, v),
    write: |m| PropValue::List(&m.sug_dir),
};

/// The `tags` list (wire `tags`). Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::properties::shared::TAGS.disk, mda_core::names::KEY_TAGS);
/// ```
pub static TAGS: PropertyKey = PropertyKey {
    disk: names::KEY_TAGS,
    wire: "tags",
    shape: ValueShape::List,
    read: |fm, v| set_list(&mut fm.tags, v),
    write: |m| PropValue::List(&m.tags),
};

/// The keys every kind shares: head `MDArtifact_Type, MDArtifact_SugDir`, tail
/// `MDArtifact_Index, paths, tags`. Pattern: Flyweight.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::properties::shared::SHARED.head.len(), 2);
/// ```
pub static SHARED: SharedProperties = SharedProperties {
    head: &[&TYPE, &SUG_DIR],
    tail: &[&INDEX, &PATHS, &TAGS],
};
