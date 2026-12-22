//! The LeetCode kind's payload format (W11, D-151): sections of one exercise file.

use crate::error::{NotSerializableReason, Refused};
use crate::leetcode::{
    Block, LeetCodeExercise, OutcomeExpect, insert_solved_meta, patch_status, prepend_attempt,
};

/// The LeetCode exercise format: typed read / write / record entry points; the generic role
/// traits read like the generic parser and refuse every generic write and patch (D-151). Pattern: Adapter (the exercise parser and
/// emitters behind the payload roles).
///
/// # Examples
///
/// ```
/// let _f: &'static dyn mda_core::payload::PayloadFormat = &mda_core::payload::LEETCODE_SECTIONS;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct LeetCodeSectionsPayload;

/// The one [`LeetCodeSectionsPayload`] instance. Pattern: Flyweight.
///
/// # Examples
///
/// ```
/// let _f = &mda_core::payload::LEETCODE_SECTIONS;
/// ```
pub static LEETCODE_SECTIONS: LeetCodeSectionsPayload = LeetCodeSectionsPayload;

impl LeetCodeSectionsPayload {
    /// Parse an exercise file (infallible; malformed input degrades with warnings).
    ///
    /// # Examples
    ///
    /// ```
    /// let _ = mda_core::payload::LeetCodeSectionsPayload::read_exercise;
    /// ```
    pub fn read_exercise(&self, content: &str) -> LeetCodeExercise {
        crate::leetcode::parse(content)
    }

    /// The canonical file text of `ex`, `layout` carrying the blocks of an existing file.
    ///
    /// # Examples
    ///
    /// ```
    /// let _ = mda_core::payload::LeetCodeSectionsPayload::write_exercise;
    /// ```
    pub fn write_exercise(
        &self,
        ex: &LeetCodeExercise,
        layout: Option<&[Block]>,
    ) -> Result<String, Refused> {
        crate::leetcode::emit::assemble(ex, layout)
    }

    /// `content` patched for the outcome `want` (patches only, unguarded).
    ///
    /// # Examples
    ///
    /// ```
    /// let _ = mda_core::payload::LeetCodeSectionsPayload::record;
    /// ```
    pub fn record(
        &self,
        content: &str,
        before: &LeetCodeExercise,
        want: &OutcomeExpect,
    ) -> Result<String, NotSerializableReason> {
        let mut out = content.to_owned();
        if want.status != before.status {
            out = patch_status(&out, want.status)?;
        }
        if let Some((lang, at, dur)) = &want.solved {
            out = insert_solved_meta(&out, lang, at, dur)?;
        }
        if let Some((lang, entry)) = &want.attempt {
            out = prepend_attempt(&out, lang, entry)?;
        }
        Ok(out)
    }
}
