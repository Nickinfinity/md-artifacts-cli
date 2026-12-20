//! The re-parse guard of `leetcode.record_outcome` (W6 D-27): everything but what the request asked to
//! change is unchanged. H6.0 stub with the pinned signature; T6.3 owns this file.

use super::{Attempt, AttemptEntry, LeetCodeExercise, LeetCodeStatus, resolve_lang_id};
use crate::error::{NotSerializableReason, Refused};
use crate::properties::leetcode::{
    ALGORITHM, DESCRIPTION, DIFFICULTY, LEETCODE_TYPE, STATUS, TITLE,
};
use crate::properties::shared::TAGS;

type MetaOf<'a> = (&'a String, &'a Option<String>, &'a Option<String>);

/// What the write was asked to change.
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
        } else if keys.iter().any(|k| k.as_str() != DESCRIPTION.wire) {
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
        use NotSerializableReason as Why;
        if after.status != want.status {
            return Err(Why::Status);
        }
        let target = want.solved.as_ref();
        let is_target = |lang: &str| {
            target.is_some_and(|(l, _, _)| resolve_lang_id(lang) == resolve_lang_id(l))
        };
        if let Some((l, at, dur)) = target {
            let landed = after.solutions.iter().any(|s| {
                resolve_lang_id(&s.language) == resolve_lang_id(l)
                    && s.solved_at.as_deref() == Some(at)
                    && s.duration.as_deref() == Some(dur)
            });
            if !landed {
                return Err(Why::Meta);
            }
        }
        fn meta<'a>(e: &'a LeetCodeExercise, skip: &dyn Fn(&str) -> bool) -> Vec<MetaOf<'a>> {
            e.solutions
                .iter()
                .filter(|s| !skip(&s.language))
                .map(|s| (&s.language, &s.solved_at, &s.duration))
                .collect()
        }
        if meta(before, &is_target) != meta(after, &is_target) {
            return Err(Why::Meta);
        }
        let mut rest = after.attempts.clone();
        if let Some((lang, e)) = &want.attempt {
            let lang = resolve_lang_id(lang);
            // The entry lands under a heading that resolves to `lang` (`## py` for python, as TS
            // findLanguageChunk); `language` is that heading's raw lowercase text, so take it from the match.
            let Some(i) = rest
                .iter()
                .position(|a| resolve_lang_id(&a.language) == lang)
            else {
                return Err(Why::Attempts);
            };
            let got = rest.get(i).ok_or(Why::Attempts)?;
            let new = Attempt {
                language: got.language.clone(),
                code: e.code.trim_end().to_owned(),
                at: e.at.clone(),
                duration: e.duration.clone(),
                passed: e.passed,
                big_o: e.big_o.clone(),
                confidence: e.confidence.clone(),
            };
            if *got != new {
                return Err(Why::Attempts);
            }
            rest.remove(i);
        }
        if rest != before.attempts {
            return Err(Why::Attempts);
        }
        // Everything else: solutions' code/labels, config, warnings. The parts compared above are blanked.
        let blank = |e: &LeetCodeExercise| {
            let mut e = e.clone();
            e.status = want.status;
            e.attempts.clear();
            for s in &mut e.solutions {
                s.solved_at = None;
                s.duration = None;
            }
            serde_json::to_value(e).ok()
        };
        if blank(before) != blank(after) {
            return Err(Why::Other);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::leetcode::parse;

    const BASE: &str = "---\nMDArtifact_Type: LeetCode\ntitle: T\nstatus: attempted\n---\n\n# Solutions\n\n## Python\n```python\nx\n```\n";
    const META: &str = "<!-- meta: { \"solved_at\": \"s\", \"duration\": \"d\" } -->\n";

    fn want(status: LeetCodeStatus) -> OutcomeExpect {
        OutcomeExpect {
            status,
            solved: None,
            attempt: None,
        }
    }
    fn solved(l: &str, at: &str, d: &str) -> Option<(String, String, String)> {
        Some((l.into(), at.into(), d.into()))
    }
    fn run(after: &str, w: &OutcomeExpect) -> Result<(), NotSerializableReason> {
        LeetCodeRoundTripGuard.check_outcome(&parse(BASE), &parse(after), w)
    }

    #[test]
    fn identical_parse_and_status_ok() {
        assert_eq!(run(BASE, &want(LeetCodeStatus::Attempted)), Ok(()));
    }

    #[test]
    fn wrong_status_is_status() {
        assert_eq!(
            run(BASE, &want(LeetCodeStatus::Solved)),
            Err(NotSerializableReason::Status)
        );
    }

    #[test]
    fn meta_must_land_exactly() {
        let after = BASE.replace("```python\nx", &format!("{META}```python\nx"));
        let mut w = want(LeetCodeStatus::Attempted);
        w.solved = solved("python", "s", "d");
        assert_eq!(run(&after, &w), Ok(()));
        w.solved = solved("python", "s", "other");
        assert_eq!(run(&after, &w), Err(NotSerializableReason::Meta));
        w.solved = None; // no duration asked: solutions must be unchanged
        assert_eq!(run(&after, &w), Err(NotSerializableReason::Meta));
        w.solved = solved("python", "s", "d");
        assert_eq!(run(BASE, &w), Err(NotSerializableReason::Meta));
    }

    #[test]
    fn attempts_are_old_plus_exactly_the_entry() {
        let e = AttemptEntry {
            at: "a".into(),
            duration: "1s".into(),
            passed: true,
            big_o: None,
            confidence: None,
            code: "y\n".into(),
        };
        let after = format!(
            "{BASE}\n# Attempts\n\n## python\n<!-- attempt: {{\"at\":\"a\",\"duration\":\"1s\",\"passed\":true}} -->\n```python\ny\n```\n"
        );
        let mut w = want(LeetCodeStatus::Attempted);
        w.attempt = Some(("python".into(), e.clone()));
        assert_eq!(run(&after, &w), Ok(()));
        assert_eq!(run(BASE, &w), Err(NotSerializableReason::Attempts));
        w.attempt = None;
        assert_eq!(run(&after, &w), Err(NotSerializableReason::Attempts));
        let mut bad = e;
        bad.at = "z".into();
        w.attempt = Some(("python".into(), bad));
        assert_eq!(run(&after, &w), Err(NotSerializableReason::Attempts));
    }

    #[test]
    fn attempt_under_an_alias_heading_is_ok() {
        let e = AttemptEntry {
            at: "a".into(),
            duration: "1s".into(),
            passed: true,
            big_o: None,
            confidence: None,
            code: "y\n".into(),
        };
        let base = BASE.to_owned()
            + "\n# Attempts\n\n## py\n<!-- attempt: {\"at\":\"o\",\"duration\":\"1s\",\"passed\":false} -->\n```python\nz\n```\n";
        let after = base.replace("<!-- attempt: {\"at\":\"o\"", "<!-- attempt: {\"at\":\"a\",\"duration\":\"1s\",\"passed\":true} -->\n```python\ny\n```\n<!-- attempt: {\"at\":\"o\"");
        let mut w = want(LeetCodeStatus::Attempted);
        w.attempt = Some(("python".into(), e));
        assert_eq!(
            LeetCodeRoundTripGuard.check_outcome(&parse(&base), &parse(&after), &w),
            Ok(())
        );
    }

    #[test]
    fn any_other_difference_is_other() {
        let after = BASE.replace("\nx\n", "\nz\n");
        assert_eq!(
            run(&after, &want(LeetCodeStatus::Attempted)),
            Err(NotSerializableReason::Other)
        );
        let warned = BASE.replace("title: T", "title: T\ndifficulty: hard");
        assert_eq!(
            run(&warned, &want(LeetCodeStatus::Attempted)),
            Err(NotSerializableReason::Other)
        );
    }

    #[test]
    fn write_guard_compares_parses_not_models() {
        use crate::leetcode::{CaseValue, OrderedMap, TestCase};
        let src = "---\ntitle: T\n---\n\nDesc.\n\n```yaml leetcode\nfunction: f\n```\n";
        let mut want = parse(src);
        assert_eq!(LeetCodeRoundTripGuard.check_write(&want, src), Ok(()));
        // warnings and unimplementedKinds on the request are ignored
        want.unimplemented_kinds.push("x".into());
        assert_eq!(LeetCodeRoundTripGuard.check_write(&want, src), Ok(()));
        // Float(200.0) and Int(200) are the same wire value
        want.tests.push(TestCase::Call {
            input: OrderedMap(vec![]),
            expected: CaseValue::Float(200.0),
        });
        let got =
            format!("{src}\n## Tests\n\n```json\n[{{\"input\":{{}},\"expected\":200}}]\n```\n");
        assert_eq!(LeetCodeRoundTripGuard.check_write(&want, &got), Ok(()));
    }

    #[test]
    fn write_guard_names_the_first_differing_group() {
        let src = "---\ntitle: T\n---\n\nDesc.\n\n```yaml leetcode\nfunction: f\n```\n";
        let want = parse(src);
        let t = src.replace("title: T", "title: U");
        assert_eq!(why(&want, &t), Err(NotSerializableReason::Frontmatter));
        let f = src.replace("function: f", "function: g");
        assert_eq!(why(&want, &f), Err(NotSerializableReason::Fence));
        let s = src.replace("---\n\nDesc", "status: solved\n---\n\nDesc");
        assert_eq!(why(&want, &s), Err(NotSerializableReason::Status));
        let a = format!(
            "{src}\n# Attempts\n\n## python\n<!-- attempt: {{\"at\":\"a\",\"duration\":\"1s\",\"passed\":true}} -->\n```python\ny\n```\n"
        );
        assert_eq!(why(&want, &a), Err(NotSerializableReason::Attempts));
        let d = src.replace("Desc.", "Other.");
        assert_eq!(why(&want, &d), Err(NotSerializableReason::Other));
    }

    #[test]
    fn struct_check_outcome_accepts_and_refuses() {
        let g = LeetCodeRoundTripGuard;
        let (b, a) = (parse(BASE), parse(BASE));
        assert_eq!(
            g.check_outcome(&b, &a, &want(LeetCodeStatus::Attempted)),
            Ok(())
        );
        assert_eq!(
            g.check_outcome(&b, &a, &want(LeetCodeStatus::Solved)),
            Err(NotSerializableReason::Status)
        );
    }

    #[test]
    fn struct_check_write_accepts_and_refuses() {
        let g = LeetCodeRoundTripGuard;
        let src = "---\ntitle: T\n---\n\nDesc.\n\n```yaml leetcode\nfunction: f\n```\n";
        let w = parse(src);
        assert_eq!(g.check_write(&w, src), Ok(()));
        let e = g
            .check_write(&w, &src.replace("title: T", "title: U"))
            .unwrap_err();
        assert_eq!(e.reason, NotSerializableReason::Frontmatter);
        assert_eq!(e.field.as_deref(), Some("title"));
    }

    fn why(w: &LeetCodeExercise, o: &str) -> Result<(), NotSerializableReason> {
        LeetCodeRoundTripGuard
            .check_write(w, o)
            .map_err(|e| e.reason)
    }

    #[test]
    fn write_guard_names_the_differing_field() {
        use crate::leetcode::{CaseValue, OrderedMap, TestCase};
        let src = "---\ntitle: T\n---\n\nDesc.\n\n```yaml leetcode\nfunction: f\n```\n";
        let want = parse(src);
        let t = src.replace("title: T", "title: U");
        assert_eq!(
            LeetCodeRoundTripGuard
                .check_write(&want, &t)
                .unwrap_err()
                .field
                .as_deref(),
            Some("title")
        );
        let mut w2 = parse(src);
        w2.tests.push(TestCase::Call {
            input: OrderedMap(vec![]),
            expected: CaseValue::Int(1),
        });
        assert_eq!(
            LeetCodeRoundTripGuard
                .check_write(&w2, src)
                .unwrap_err()
                .field
                .as_deref(),
            Some("tests")
        );
    }
}
