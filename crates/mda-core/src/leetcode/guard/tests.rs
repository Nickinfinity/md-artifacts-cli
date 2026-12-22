//! Guard tests: outcome (status, meta, attempts) and write (the re-parse comparison).

use super::*;
use crate::leetcode::parse;

const BASE: &str = "---\nMDArtifact_Type: LeetCode\nLeetCode_Status: attempted\n---\n# T\n## Solutions\n\n### Python\n```python\nx\n```\n";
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
        "{BASE}\n## Attempts\n\n### python\n<!-- attempt: {{\"at\":\"a\",\"duration\":\"1s\",\"passed\":true}} -->\n```python\ny\n```\n"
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
        + "\n## Attempts\n\n### py\n<!-- attempt: {\"at\":\"o\",\"duration\":\"1s\",\"passed\":false} -->\n```python\nz\n```\n";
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
    let warned = BASE.replace("\n---\n#", "\nLeetCode_Difficulty: hard\n---\n#");
    assert_eq!(
        run(&warned, &want(LeetCodeStatus::Attempted)),
        Err(NotSerializableReason::Other)
    );
}

#[test]
fn write_guard_compares_parses_not_models() {
    use crate::leetcode::{CaseValue, OrderedMap, TestCase};
    let src =
        "---\nMDArtifact_Type: LeetCode\n---\n# T\nDesc.\n\n```yaml leetcode\nfunction: f\n```\n";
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
    let got = format!("{src}\n## Tests\n\n```json\n[{{\"input\":{{}},\"expected\":200}}]\n```\n");
    assert_eq!(LeetCodeRoundTripGuard.check_write(&want, &got), Ok(()));
}

#[test]
fn write_guard_names_the_first_differing_group() {
    let src =
        "---\nMDArtifact_Type: LeetCode\n---\n# T\nDesc.\n\n```yaml leetcode\nfunction: f\n```\n";
    let want = parse(src);
    let t = src.replace("# T\n", "# U\n");
    assert_eq!(why(&want, &t), Err(NotSerializableReason::Frontmatter));
    let f = src.replace("function: f", "function: g");
    assert_eq!(why(&want, &f), Err(NotSerializableReason::Fence));
    let s = src.replace("\n---\n#", "\nLeetCode_Status: solved\n---\n#");
    assert_eq!(why(&want, &s), Err(NotSerializableReason::Status));
    let a = format!(
        "{src}\n## Attempts\n\n### python\n<!-- attempt: {{\"at\":\"a\",\"duration\":\"1s\",\"passed\":true}} -->\n```python\ny\n```\n"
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
    let src =
        "---\nMDArtifact_Type: LeetCode\n---\n# T\nDesc.\n\n```yaml leetcode\nfunction: f\n```\n";
    let w = parse(src);
    assert_eq!(g.check_write(&w, src), Ok(()));
    let e = g
        .check_write(&w, &src.replace("# T\n", "# U\n"))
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
    let src =
        "---\nMDArtifact_Type: LeetCode\n---\n# T\nDesc.\n\n```yaml leetcode\nfunction: f\n```\n";
    let want = parse(src);
    let t = src.replace("# T\n", "# U\n");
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

#[test]
fn write_guard_names_rules_as_other() {
    let src = "---\nMDArtifact_Type: LeetCode\n---\n# T\nDesc.\n\n## Rules\n\n- a\n\n## Examples\n";
    let want = parse(src);
    assert_eq!(want.rules.as_deref(), Some("- a"));
    assert_eq!(LeetCodeRoundTripGuard.check_write(&want, src), Ok(()));
    let e = LeetCodeRoundTripGuard
        .check_write(&want, &src.replace("- a", "- b"))
        .unwrap_err();
    assert_eq!(e.reason, NotSerializableReason::Other);
    assert_eq!(e.field.as_deref(), Some("rules"));
}
