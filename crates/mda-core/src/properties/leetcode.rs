//! The `LeetCode` kind's schema (not a composite: no description, language, index or paths).

use crate::names;
use crate::properties::shared::{TAGS, TITLE, TYPE};
use crate::properties::{PropValue, PropertyKey, PropertySchema, ValueShape};

/// The `leetcodeType` key: not on the model until W11, so `read` ignores it and `write` is `Absent`.
/// Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::properties::leetcode::LEETCODE_TYPE.wire, "leetcodeType");
/// ```
pub static LEETCODE_TYPE: PropertyKey = PropertyKey {
    disk: names::KEY_LEETCODE_TYPE,
    wire: "leetcodeType",
    shape: ValueShape::Scalar,
    read: |_, _| {},
    write: |_| PropValue::Absent,
};

/// The `difficulty` key: not on the model until W11, so `read` ignores it and `write` is `Absent`.
/// Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::properties::leetcode::DIFFICULTY.wire, "difficulty");
/// ```
pub static DIFFICULTY: PropertyKey = PropertyKey {
    disk: names::KEY_DIFFICULTY,
    wire: "difficulty",
    shape: ValueShape::Scalar,
    read: |_, _| {},
    write: |_| PropValue::Absent,
};

/// The `status` key: not on the model until W11, so `read` ignores it and `write` is `Absent`.
/// Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::properties::leetcode::STATUS.wire, "status");
/// ```
pub static STATUS: PropertyKey = PropertyKey {
    disk: names::KEY_STATUS,
    wire: "status",
    shape: ValueShape::Scalar,
    read: |_, _| {},
    write: |_| PropValue::Absent,
};

/// The `algorithm` key: not on the model until W11, so `read` ignores it and `write` is `Absent`.
/// Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::properties::leetcode::ALGORITHM.wire, "algorithm");
/// ```
pub static ALGORITHM: PropertyKey = PropertyKey {
    disk: names::KEY_ALGORITHM,
    wire: "algorithm",
    shape: ValueShape::Scalar,
    read: |_, _| {},
    write: |_| PropValue::Absent,
};

/// The `LeetCode` kind's schema (not a composite: no description, language, index or paths). Pattern: Strategy (concrete).
///
/// # Examples
///
/// ```
/// let _ = mda_core::properties::LeetCodeProperties;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct LeetCodeProperties;

impl LeetCodeProperties {
    /// The keys in the order a clean exercise writes them (`CANONICAL_ORDER`).
    ///
    /// # Examples
    ///
    /// ```
    /// assert_eq!(mda_core::properties::LeetCodeProperties::KEYS.len(), 7);
    /// ```
    pub const KEYS: [&'static PropertyKey; 7] = [
        &TYPE,
        &LEETCODE_TYPE,
        &TITLE,
        &DIFFICULTY,
        &STATUS,
        &ALGORITHM,
        &TAGS,
    ];
}

impl PropertySchema for LeetCodeProperties {
    fn keys(&self) -> Vec<&'static PropertyKey> {
        Self::KEYS.to_vec()
    }

    fn find(&self, disk: &str) -> Option<&'static PropertyKey> {
        Self::KEYS.into_iter().find(|k| k.disk == disk)
    }
}
