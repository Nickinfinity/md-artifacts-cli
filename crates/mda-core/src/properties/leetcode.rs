//! The `LeetCode` kind's schema (not a composite: no description, language, index or paths).

use crate::leetcode::{LeetCodeDifficulty, LeetCodeStatus};
use crate::names;
use crate::properties::key::set_text;
use crate::properties::shared::{SUG_DIR, TAGS, TYPE};
use crate::properties::{PropValue, PropertyKey, PropertySchema, ValueShape};

/// The exercise title's wire name; on disk it is the H1, so it is not one of [`LeetCodeProperties::KEYS`].
/// Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::properties::leetcode::TITLE.disk, mda_core::names::KEY_TITLE);
/// ```
pub static TITLE: PropertyKey = PropertyKey {
    disk: names::KEY_TITLE,
    wire: "title",
    shape: ValueShape::Scalar,
    read: |fm, v| set_text(&mut fm.title, v),
    write: |m| PropValue::Text(&m.title),
};

/// The statement's wire name (`description`); on disk it is the body under the H1, not a key.
/// Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::properties::leetcode::DESCRIPTION.disk, mda_core::names::KEY_DESCRIPTION);
/// ```
pub static DESCRIPTION: PropertyKey = PropertyKey {
    disk: names::KEY_DESCRIPTION,
    wire: "description",
    shape: ValueShape::Scalar,
    read: |fm, v| set_text(&mut fm.description, v),
    write: |m| PropValue::Text(&m.description),
};

/// The `leetcodeType` key: not on the generic model, so `read` ignores it and `write` is `Absent`.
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

/// The `difficulty` key: not on the generic model, so `read` ignores it and `write` is `Absent`.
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

/// The `status` key: not on the generic model, so `read` ignores it and `write` is `Absent`.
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

/// The `algorithm` key: not on the generic model, so `read` ignores it and `write` is `Absent`.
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

/// The head scalars of an exercise (declared type, difficulty, status, algorithm), as the
/// frontmatter and config fences declare them (W11, D-152); the title is the H1. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// let h = mda_core::properties::LeetCodeHead::default();
/// assert!(h.algorithm.is_none());
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeetCodeHead {
    /// The `leetcodeType:` scalar as written (last wins), known or not.
    pub declared_type: Option<String>,
    pub difficulty: LeetCodeDifficulty,
    pub status: LeetCodeStatus,
    pub algorithm: Option<String>,
}

impl Default for LeetCodeHead {
    // Same values as `Fm::default`.
    fn default() -> Self {
        Self {
            declared_type: None,
            difficulty: LeetCodeDifficulty::Easy,
            status: LeetCodeStatus::Unsolved,
            algorithm: None,
        }
    }
}

impl LeetCodeProperties {
    /// Fold the `(key, value)` pairs, in order, into a head.
    ///
    /// # Examples
    ///
    /// ```
    /// let _ = mda_core::properties::LeetCodeProperties::head;
    /// ```
    pub fn head(&self, pairs: &[(&str, &str)]) -> LeetCodeHead {
        let mut h = LeetCodeHead::default();
        for &(key, val) in pairs {
            match key {
                names::KEY_ALGORITHM => h.algorithm = Some(val.to_owned()),
                names::KEY_LEETCODE_TYPE => h.declared_type = Some(val.to_owned()),
                // an invalid value keeps the earlier one (TS `applyScalar`)
                names::KEY_DIFFICULTY => {
                    h.difficulty = crate::leetcode::parse_difficulty(val).unwrap_or(h.difficulty);
                }
                names::KEY_STATUS => {
                    h.status = crate::leetcode::parse_status(val).unwrap_or(h.status);
                }
                _ => {}
            }
        }
        h
    }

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
        &DIFFICULTY,
        &STATUS,
        &ALGORITHM,
        &SUG_DIR,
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

#[cfg(test)]
mod tests {
    use super::*;

    fn head(p: &[(&str, &str)]) -> LeetCodeHead {
        LeetCodeProperties.head(p)
    }

    #[test]
    fn last_wins_and_invalid_later_value_keeps_earlier() {
        let h = head(&[
            (names::KEY_DIFFICULTY, "hard"),
            (names::KEY_DIFFICULTY, "bogus"),
            (names::KEY_STATUS, "solved"),
            (names::KEY_STATUS, "nope"),
            (names::KEY_LEETCODE_TYPE, "package"),
            (names::KEY_LEETCODE_TYPE, "stack"),
            (names::KEY_ALGORITHM, "dp"),
            ("function", "f"),
        ]);
        assert_eq!(h.difficulty, LeetCodeDifficulty::Hard);
        assert_eq!(h.status, LeetCodeStatus::Solved);
        assert_eq!(h.declared_type.as_deref(), Some("stack"));
        assert_eq!(h.algorithm.as_deref(), Some("dp"));
    }

    #[test]
    fn empty_is_default() {
        assert_eq!(head(&[]), LeetCodeHead::default());
    }
}
