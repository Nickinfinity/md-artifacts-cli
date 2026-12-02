//! The keys every artifact kind shares.

use crate::names;
use crate::properties::key::{set_list, set_text};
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

/// The `title` key (wire `title`). Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::properties::shared::TITLE.disk, mda_core::names::KEY_TITLE);
/// ```
pub static TITLE: PropertyKey = PropertyKey {
    disk: names::KEY_TITLE,
    wire: "title",
    shape: ValueShape::Scalar,
    read: |fm, v| set_text(&mut fm.title, v),
    write: |m| PropValue::Text(&m.title),
};

/// The `description` key (wire `description`). Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::properties::shared::DESCRIPTION.disk, mda_core::names::KEY_DESCRIPTION);
/// ```
pub static DESCRIPTION: PropertyKey = PropertyKey {
    disk: names::KEY_DESCRIPTION,
    wire: "description",
    shape: ValueShape::Scalar,
    read: |fm, v| set_text(&mut fm.description, v),
    write: |m| PropValue::Text(&m.description),
};

/// The `language` key (wire `language`); written from the fence, so `write` is `Payload`.
/// Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::properties::shared::LANGUAGE.disk, mda_core::names::KEY_LANGUAGE);
/// ```
pub static LANGUAGE: PropertyKey = PropertyKey {
    disk: names::KEY_LANGUAGE,
    wire: "language",
    shape: ValueShape::Scalar,
    read: |fm, v| set_text(&mut fm.language, v),
    write: |_| PropValue::Payload,
};

/// The `index` flag (wire `index`): set only when the raw value was `true`. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::properties::shared::INDEX.disk, mda_core::names::KEY_INDEX);
/// ```
pub static INDEX: PropertyKey = PropertyKey {
    disk: names::KEY_INDEX,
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

/// The keys every kind shares: head `MDArtifact_Type, title, description, language`, tail
/// `index, paths, tags`. Pattern: Flyweight.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::properties::shared::SHARED.head.len(), 4);
/// ```
pub static SHARED: SharedProperties = SharedProperties {
    head: &[&TYPE, &TITLE, &DESCRIPTION, &LANGUAGE],
    tail: &[&INDEX, &PATHS, &TAGS],
};
