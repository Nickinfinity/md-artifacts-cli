//! One frontmatter key: its disk name, wire field, value shape and binding.

use crate::model::{ArtifactModel, Frontmatter};

/// How a key's value is written on disk.
///
/// Pattern: Value Object.
///
/// # Examples
///
/// ```
/// use mda_core::properties::ValueShape;
/// assert_ne!(ValueShape::Scalar, ValueShape::List);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueShape {
    /// `key: value` on one line.
    Scalar,
    /// A block list (`key:` then `  - item` lines).
    List,
    /// `key: true`, written only when set.
    Flag,
}

/// A key's value on its way between disk and the model.
///
/// Pattern: Value Object.
///
/// # Examples
///
/// ```
/// use mda_core::properties::PropValue;
/// assert!(matches!(PropValue::Text("x"), PropValue::Text(_)));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropValue<'a> {
    /// A scalar.
    Text(&'a str),
    /// A flag.
    Flag(bool),
    /// A list.
    List(&'a [String]),
    /// The payload's language: the emitter substitutes the fence language, the guard skips it.
    Payload,
    /// A key the model does not carry (LeetCode keys until W11).
    Absent,
}

/// One frontmatter key. Pattern: Value Object carrying a Strategy (its own `read` / `write`
/// binding, so no disk-key `match` exists elsewhere; D-65). No `PartialEq`: fn-pointer fields.
///
/// # Examples
///
/// ```
/// fn _shape(k: &mda_core::properties::PropertyKey) -> mda_core::properties::ValueShape { k.shape }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct PropertyKey {
    /// The on-disk key.
    pub disk: &'static str,
    /// The wire (model) field name.
    pub wire: &'static str,
    /// How the value is written.
    pub shape: ValueShape,
    /// Stores a parsed value into the frontmatter.
    pub read: fn(&mut Frontmatter, PropValue<'_>),
    /// Reads the value to emit from the model.
    pub write: for<'a> fn(&'a ArtifactModel) -> PropValue<'a>,
}

/// Stores a scalar into `slot`; any other value kind is ignored (the `apply` rule: text always sets).
pub(crate) fn set_text(slot: &mut Option<String>, v: PropValue<'_>) {
    if let PropValue::Text(t) = v {
        *slot = Some(t.to_owned());
    }
}

/// Stores a list into `slot`; any other value kind is ignored.
pub(crate) fn set_list(slot: &mut Option<Vec<String>>, v: PropValue<'_>) {
    if let PropValue::List(l) = v {
        *slot = Some(l.to_vec());
    }
}
