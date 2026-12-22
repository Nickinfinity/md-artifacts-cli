//! The re-parse guards (W6 D-27, W11): a write or an outcome is checked against what the parser
//! reads back; everything but what the request asked to change is unchanged. The outcome check is
//! `outcome.rs`.

mod outcome;
#[cfg(test)]
mod tests;

use super::{AttemptEntry, LeetCodeExercise, LeetCodeStatus};
use crate::error::{NotSerializableReason, Refused};
use crate::properties::leetcode::{
    ALGORITHM, DESCRIPTION, DIFFICULTY, LEETCODE_TYPE, STATUS, TITLE,
};
use crate::properties::shared::TAGS;

/// The wire name of the `## Rules` text (a section, not a frontmatter key).
const RULES_WIRE: &str = "rules";

pub(super) type MetaOf<'a> = (&'a String, &'a Option<String>, &'a Option<String>);

/// What the write was asked to change.
///
/// Pattern: Value Object (expected outcome).
///
/// # Examples
///
/// ```
/// use mda_core::leetcode::{LeetCodeStatus, OutcomeExpect};
/// let w = OutcomeExpect { status: LeetCodeStatus::Solved, solved: None, attempt: None };
/// assert!(w.solved.is_none());
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutcomeExpect {
    pub status: LeetCodeStatus,
    /// `(resolved language, solvedAt, duration)`: only when `solved` came with a `duration` (Q-43).
    pub solved: Option<(String, String, String)>,
    /// `(resolved language, the whole new entry)` (Q-60).
    pub attempt: Option<(String, AttemptEntry)>,
}

/// The re-parse guards as one object (W11, D-155): a write or an outcome is checked against what
/// the parser reads back. Pattern: Guard (the write and outcome re-parse checks).
///
/// # Examples
///
/// ```
/// let _ = mda_core::leetcode::LeetCodeRoundTripGuard;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct LeetCodeRoundTripGuard;

impl LeetCodeRoundTripGuard {
    /// `out` must parse back to `want` (warnings and unimplemented kinds aside).
    ///
    /// # Examples
    ///
    /// ```
    /// let _ = mda_core::leetcode::LeetCodeRoundTripGuard::check_write;
    /// ```
    pub fn check_write(&self, want: &LeetCodeExercise, out: &str) -> Result<(), Refused> {
        use serde_json::Value;
        let fm = [
            LEETCODE_TYPE.wire,
            TITLE.wire,
            DIFFICULTY.wire,
            STATUS.wire,
            ALGORITHM.wire,
            TAGS.wire,
        ];
        let strip = |e: &LeetCodeExercise| match serde_json::to_value(e) {
            Ok(Value::Object(mut m)) => {
                m.remove("warnings");
                m.remove("unimplementedKinds");
                Some(m)
            }
            _ => None,
        };
        let (Some(got), Some(want)) = (strip(&crate::leetcode::parse(out)), strip(want)) else {
            return Err(NotSerializableReason::Other.into());
        };
        if got == want {
            return Ok(());
        }
        let mut keys: Vec<&String> = want.keys().chain(got.keys()).collect();
        keys.retain(|k| want.get(*k) != got.get(*k));
        let reason = if keys.iter().any(|k| k.as_str() == STATUS.wire) {
            NotSerializableReason::Status
        } else if keys.iter().any(|k| k.as_str() == "attempts") {
            NotSerializableReason::Attempts
        } else if keys.iter().any(|k| fm.contains(&k.as_str())) {
            NotSerializableReason::Frontmatter
        } else if keys
            .iter()
            .any(|k| ![DESCRIPTION.wire, RULES_WIRE].contains(&k.as_str()))
        {
            NotSerializableReason::Fence
        } else {
            NotSerializableReason::Other
        };
        // First differing key in `want`'s wire order (preserve_order); keys only in `got` follow.
        let field = keys.first().map(|k| (*k).clone());
        Err(Refused { reason, field })
    }

    /// `after` must differ from `before` only by `want`.
    ///
    /// # Examples
    ///
    /// ```
    /// let _ = mda_core::leetcode::LeetCodeRoundTripGuard::check_outcome;
    /// ```
    pub fn check_outcome(
        &self,
        before: &LeetCodeExercise,
        after: &LeetCodeExercise,
        want: &OutcomeExpect,
    ) -> Result<(), NotSerializableReason> {
        outcome::check(before, after, want)
    }
}
