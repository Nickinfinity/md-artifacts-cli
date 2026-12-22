//! The LeetCode edits (W11): outcome recording and whole-exercise replacement, both byte edits.

use super::{DocumentEdit, EditContext, EditError, EditMode, Edited};
use crate::leetcode::{
    Block, LayoutRefusal, LeetCodeExercise, LeetCodeRoundTripGuard, OutcomeExpect, layout,
};
use crate::payload::LEETCODE_SECTIONS;

/// `TooLarge` is checked after the guard (D-157).
fn bounded(out: String, max: usize) -> Result<Edited, EditError> {
    if out.len() > max {
        return Err(EditError::TooLarge { size: out.len() });
    }
    Ok(Edited::Bytes(out))
}

/// Record a solve / attempt on an exercise; changes nothing when the outcome is a no-op.
/// Pattern: Command (a [`DocumentEdit`]).
///
/// # Examples
///
/// ```
/// use mda_core::leetcode::{LeetCodeStatus, OutcomeExpect};
/// let r = mda_core::edit::RecordOutcome {
///     want: OutcomeExpect { status: LeetCodeStatus::Solved, solved: None, attempt: None },
/// };
/// assert!(r.want.attempt.is_none());
/// ```
#[derive(Debug, Clone)]
pub struct RecordOutcome {
    /// What the file must say afterwards.
    pub want: OutcomeExpect,
}

impl DocumentEdit for RecordOutcome {
    fn mode(&self) -> EditMode {
        EditMode::Bytes
    }

    fn apply(&self, cx: &EditContext<'_>) -> Result<Edited, EditError> {
        let before = LEETCODE_SECTIONS.read_exercise(cx.content);
        let w = &self.want;
        if w.solved.is_none() && w.attempt.is_none() && w.status == before.status {
            return Ok(Edited::Unchanged);
        }
        let out = LEETCODE_SECTIONS
            .record(cx.content, &before, w)
            .map_err(|r| EditError::LeetCode(r.into()))?;
        LeetCodeRoundTripGuard
            .check_outcome(&before, &LEETCODE_SECTIONS.read_exercise(&out), w)
            .map_err(|r| EditError::LeetCode(r.into()))?;
        bounded(out, cx.max)
    }
}

/// Replace an exercise with a new model, keeping the layout blocks of the file or the ones
/// `supplied`. Pattern: Command (a [`DocumentEdit`]).
///
/// # Examples
///
/// ```
/// let r = mda_core::edit::ReplaceExercise {
///     exercise: mda_core::leetcode::LeetCodeExercise::default(),
///     supplied: None,
/// };
/// assert!(r.supplied.is_none());
/// ```
#[derive(Debug, Clone)]
pub struct ReplaceExercise {
    /// The exercise to write.
    pub exercise: LeetCodeExercise,
    /// Layout blocks the client carried (`None`: derive them from the current file).
    pub supplied: Option<Vec<Block>>,
}

impl DocumentEdit for ReplaceExercise {
    fn mode(&self) -> EditMode {
        EditMode::Bytes
    }

    fn apply(&self, cx: &EditContext<'_>) -> Result<Edited, EditError> {
        let blocks = layout(cx.content)
            .map_err(|LayoutRefusal::TooManyBlocks| EditError::BadBlock("layout_too_large"))?;
        if let Some(s) = &self.supplied
            && s.iter().map(|b| b.raw.as_str()).collect::<String>() != cx.content
        {
            return Err(EditError::BadBlock("layout"));
        }
        let out = LEETCODE_SECTIONS
            .write_exercise(&self.exercise, Some(&blocks))
            .map_err(EditError::LeetCode)?;
        LeetCodeRoundTripGuard
            .check_write(&self.exercise, &out)
            .map_err(EditError::LeetCode)?;
        bounded(out, cx.max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::DocumentParser;
    use crate::error::NotSerializableReason as Why;
    use crate::leetcode::{AttemptEntry, LeetCodeStatus, parse};
    use crate::payload::LEETCODE_SECTIONS;

    const SRC: &str = include_str!("../../../mda/tests/fixtures/vault_leetcode/LeetCode/write.md");

    fn run(e: &dyn DocumentEdit, content: &str) -> Result<Edited, EditError> {
        let p = DocumentParser::new().parse(content, "LeetCode/write.md");
        e.apply(&EditContext {
            parsed: &p,
            content,
            path: "LeetCode/write.md",
            max: 1 << 20,
        })
    }

    fn bytes(r: Result<Edited, EditError>) -> String {
        match r.unwrap() {
            Edited::Bytes(b) => b,
            other => panic!("not bytes: {other:?}"),
        }
    }

    fn want(status: LeetCodeStatus, code: &str) -> OutcomeExpect {
        OutcomeExpect {
            status,
            solved: None,
            attempt: Some((
                "python".into(),
                AttemptEntry {
                    at: "t".into(),
                    duration: "1s".into(),
                    passed: false,
                    big_o: None,
                    confidence: None,
                    code: code.into(),
                },
            )),
        }
    }

    #[test]
    fn solved_meta_matches_the_op_case_bytes() {
        let w = OutcomeExpect {
            status: LeetCodeStatus::Solved,
            solved: Some((
                "python".into(),
                "2026-11-05T10:00:00Z".into(),
                "6m03s".into(),
            )),
            attempt: None,
        };
        let out = bytes(run(&RecordOutcome { want: w }, SRC));
        // ok.toml's expect_files: status flipped, meta line before the solution fence.
        let expect = SRC.replace("LeetCode_Status: attempted", "LeetCode_Status: solved").replace(
            "### Python\n```python\ndef isAnagram(s, t):\n    return sorted",
            "### Python\n<!-- meta: { \"solved_at\": \"2026-11-05T10:00:00Z\", \"duration\": \"6m03s\" } -->\n```python\ndef isAnagram(s, t):\n    return sorted",
        );
        assert_eq!(out, expect);
        let status_only = OutcomeExpect {
            status: LeetCodeStatus::Solved,
            solved: None,
            attempt: None,
        };
        assert!(matches!(
            run(&RecordOutcome { want: status_only }, &out),
            Ok(Edited::Unchanged)
        ));
    }

    #[test]
    fn noop_outcome_is_unchanged() {
        let w = OutcomeExpect {
            status: parse(SRC).status,
            solved: None,
            attempt: None,
        };
        assert!(matches!(
            run(&RecordOutcome { want: w }, SRC),
            Ok(Edited::Unchanged)
        ));
    }

    #[test]
    fn attempt_code_with_fence_is_refused() {
        let w = want(LeetCodeStatus::Attempted, "a ``` b");
        let e = run(&RecordOutcome { want: w }, SRC).unwrap_err();
        assert!(matches!(e, EditError::LeetCode(r) if r.reason == Why::Fence));
    }

    #[test]
    fn attempt_code_with_headings_stays_inside_the_fence() {
        let code = "x\n## Attempts\n---\ny";
        let out = bytes(run(
            &RecordOutcome {
                want: want(LeetCodeStatus::Attempted, code),
            },
            SRC,
        ));
        assert_eq!(parse(&out).attempts[0].code, code);
    }

    #[test]
    fn replace_with_foreign_layout_is_bad_block() {
        let ex = parse(SRC);
        let block = crate::leetcode::layout(SRC).unwrap();
        let mut sup = block.clone();
        sup[0].raw.push('x');
        let e = run(
            &ReplaceExercise {
                exercise: ex,
                supplied: Some(sup),
            },
            SRC,
        )
        .unwrap_err();
        assert_eq!(e, EditError::BadBlock("layout"));
    }

    #[test]
    fn replace_rewrites_only_the_changed_solution() {
        let mut ex = parse(SRC);
        ex.solutions[0].code =
            "def isAnagram(s, t):\n    return sorted(s) == sorted(t) or False".into();
        let out = bytes(run(
            &ReplaceExercise {
                exercise: ex.clone(),
                supplied: None,
            },
            SRC,
        ));
        assert_eq!(
            out,
            LEETCODE_SECTIONS
                .write_exercise(&ex, Some(&crate::leetcode::layout(SRC).unwrap()))
                .unwrap()
        );
        assert!(out.contains("sorted(t) or False\n```"));
        assert!(!out.contains("meta:"));
    }

    #[test]
    fn replace_beyond_max_is_too_large() {
        let p = DocumentParser::new().parse(SRC, "x");
        let e = ReplaceExercise {
            exercise: parse(SRC),
            supplied: None,
        }
        .apply(&EditContext {
            parsed: &p,
            content: SRC,
            path: "x",
            max: 10,
        })
        .unwrap_err();
        assert!(matches!(e, EditError::TooLarge { .. }));
    }
}
