//! The outcome check of [`LeetCodeRoundTripGuard`](super::LeetCodeRoundTripGuard): `after` differs
//! from `before` only by what the request asked for (status, solved meta, one attempt).

use super::{MetaOf, OutcomeExpect};
use crate::error::NotSerializableReason;
use crate::leetcode::{Attempt, LeetCodeExercise, resolve_lang_id};

/// `after` must differ from `before` only by `want`.
pub(super) fn check(
    before: &LeetCodeExercise,
    after: &LeetCodeExercise,
    want: &OutcomeExpect,
) -> Result<(), NotSerializableReason> {
    use NotSerializableReason as Why;
    if after.status != want.status {
        return Err(Why::Status);
    }
    let target = want.solved.as_ref();
    let is_target =
        |lang: &str| target.is_some_and(|(l, _, _)| resolve_lang_id(lang) == resolve_lang_id(l));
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
