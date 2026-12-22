use super::tree::split_before;
use super::*;
use serde_json::json;

fn j<T: serde::Serialize>(t: &T) -> serde_json::Value {
    serde_json::to_value(t).unwrap()
}

#[test]
fn heading_statics_compile() {
    for r in [&*TESTS_RE, &*FINAL_TESTS_RE, &*EXAMPLES_RE] {
        assert!(r.as_str().starts_with("(?m)"));
    }
    let _ = (&*EXAMPLE_FENCE, &*INPUT_RE, &*OUTPUT_RE, &*CASE_FENCE);
}

#[test]
fn description_stops_at_heading_and_drops_config_fence() {
    assert_eq!(
        extract_description("Some prose.\n\n## Examples"),
        "Some prose."
    );
    assert_eq!(
        extract_description("Prose.\n\n```yaml leetcode\nreturns: int\n# c\n```\n\n## Examples"),
        "Prose."
    );
    assert_eq!(extract_description("Only prose\n"), "Only prose");
    // a fenced column-0 `#` is a comment, not a heading
    assert_eq!(
        extract_description("A\n```py\n# c\n```\nB\n# H"),
        "A\n```py\n# c\n```\nB"
    );
    assert_eq!(
        extract_description("#nospace is prose\n# H"),
        "#nospace is prose"
    );
}

#[test]
fn examples_need_input_and_output() {
    let b = "## Examples\n```example\ninput: x = 1\noutput: 1\n```\n```example\ninput: only\n```\n```example\r\ninput: y\r\noutput:   2 \r\n```";
    assert_eq!(
        j(&extract_examples(b)),
        json!([{"input": "x = 1", "output": "1"}, {"input": "y", "output": "2"}])
    );
    assert!(extract_examples("no section").is_empty());
}

#[test]
fn tests_json_yaml_and_final_do_not_swallow_each_other() {
    let b = "## Tests\n```json\n[{\"input\": {\"x\": 1.0, \"y\": 2.5}, \"expected\": 2}]\n```\n## Final Tests\n```yaml\n- input:\n    x: 9\n  expected: 81\n```\n";
    assert_eq!(
        j(&extract_tests(b)),
        json!([{"input": {"x": 1, "y": 2.5}, "expected": 2}])
    );
    assert_eq!(
        j(&extract_final_tests(b)),
        json!([{"input": {"x": 9}, "expected": 81}])
    );
    assert_eq!(extract_final_tests("## Tests\n```json\n[]\n```").len(), 0);
}

#[test]
fn case_fences_check_attr_config_fence_and_malformed() {
    let b = "## Tests\n```json check=\"app builds\"\n[{\"input\":{},\"expected\":1}]\n```\n```json check=api\n{bad\n```\n```yaml leetcode\nreturns: int\n```\n```json\n[]\n```\n";
    let f = extract_case_fences(b, &TESTS_RE);
    assert_eq!(f.len(), 3);
    assert_eq!(f[0].check.as_deref(), Some("app builds"));
    assert_eq!(f[0].cases.len(), 1);
    assert_eq!(f[1].check.as_deref(), Some("api"));
    assert!(f[1].cases.is_empty());
    assert_eq!(f[2].check, None);
    assert!(extract_case_fences("nothing", &TESTS_RE).is_empty());
}

#[test]
fn raw_keeps_non_input_elements_and_json_proto_key_is_data() {
    let b = "## Tests\n```json\n[{\"request\": {}, \"expect\": 1}, 5, {\"input\": {\"__proto__\": 1}}]\n```";
    let f = &extract_case_fences(b, &TESTS_RE)[0];
    assert_eq!(f.raw.len(), 3);
    assert_eq!(f.cases.len(), 2);
    assert!(matches!(&f.cases[0], TestCase::Http(m) if m.0[0].0 == "request"));
    let TestCase::Call { input, .. } = &f.cases[1] else {
        panic!()
    };
    assert_eq!(input.0[0].0, "__proto__");
}

#[test]
fn big_numbers_follow_js() {
    let b =
        "## Tests\n```json\n[{\"input\":{\"a\":9007199254740993,\"b\":-0},\"expected\":1e2}]\n```";
    let TestCase::Call { input, expected } = &extract_tests(b)[0] else {
        panic!()
    };
    assert_eq!(
        serde_json::to_string(input).unwrap(),
        r#"{"a":9007199254740992,"b":0}"#
    );
    assert_eq!(*expected, CaseValue::Int(100));
}

const TREE: &str = "## Setup\n\n### JavaScript\n```javascript\nfunction f() {}\n```\n```javascript\nsecond\n```\n### Python\nno fence\n\n## Solutions\n\n### Java\n```java\nA\n```\n<!-- meta: {\"solved_at\": \"t\", \"duration\": \"1s\"} -->\n```java\nB\n```\n### Python\n```python\nP\n```\n#### Fast\n<!-- meta: {\"duration\": \"3m\"} -->\n```python\nQ  \n```\n#### Empty\nnothing\n\n## Attempts\n\n### Java\n<!-- attempt: {\"at\": \"a\", \"duration\": \"1m\", \"passed\": true, \"bigO\": \"O(n)\"} -->\n```java\nx\n```\n<!-- attempt: {\"at\": \"a\", \"passed\": true} -->\n```java\nbad\n```\n```java\nbare\n```\n";

#[test]
fn setups_first_fence_per_language() {
    assert_eq!(
        j(&extract_setups(TREE)),
        json!([{"language": "javascript", "code": "function f() {}"}])
    );
}

#[test]
fn solutions_labels_numbering_and_meta() {
    assert_eq!(
        j(&extract_solutions(TREE)),
        json!([
            {"language": "java", "label": "Solution #1", "code": "A"},
            {"language": "java", "label": "Solution #2", "code": "B", "solvedAt": "t", "duration": "1s"},
            {"language": "python", "code": "P"},
            {"language": "python", "label": "Fast", "code": "Q", "duration": "3m"},
        ])
    );
}

#[test]
fn attempts_need_comment_and_required_fields() {
    assert_eq!(
        j(&extract_attempts(TREE)),
        json!([{"language": "java", "at": "a", "duration": "1m", "passed": true, "bigO": "O(n)", "code": "x"}])
    );
}

#[test]
fn split_before_is_the_lookahead_split() {
    let (lead, c) = split_before("pre\n### a\nx\n### b\n", "### ");
    assert_eq!((lead, c), ("pre\n", vec!["### a\nx\n", "### b\n"]));
    assert_eq!(split_before("", "### "), ("", vec![]));
    assert_eq!(split_before("### a", "### "), ("", vec!["### a"]));
    assert_eq!(split_before("x ## a\n", "### ").1.len(), 0);
}

#[test]
fn crlf_and_hostile_inputs_do_not_panic() {
    let b = "## Setup\r\n\r\n### Java\r\n```java\r\ncode\r\n```\r\n";
    assert_eq!(extract_setups(b)[0].code, "code");
    for s in [
        "## Setup\n### \n```",
        "## Solutions\n### é\n#### \n```é",
        "## Tests\n```json\n[[[[",
        "## Examples\n```example\ninput:",
    ] {
        let _ = (
            extract_setups(s),
            extract_solutions(s),
            extract_tests(s),
            extract_examples(s),
            extract_attempts(s),
        );
    }
    let big = format!(
        "## Solutions\n### J\n{}",
        "```java\nx\n```\n".repeat(20_000)
    );
    assert_eq!(extract_solutions(&big).len(), 20_000);
}

/// The engine fields these helpers feed, checked against every exported case that has a body.
#[test]
fn conformance_cases_agree_on_section_fields() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/leetcode");
    let mut checked = 0;
    for group in ["sections", "section-bounds", "yaml-cases", "golden"] {
        let Ok(dir) = std::fs::read_dir(root.join(group)) else {
            continue;
        };
        for e in dir.flatten() {
            let path = e.path();
            if path.extension().and_then(|x| x.to_str()) != Some("md") {
                continue;
            }
            // the extractors see what `parse` hands them: CRLF already normalised (F1)
            let src = crate::parse::decode(&std::fs::read(&path).unwrap()).replace("\r\n", "\n");
            let want: serde_json::Value = serde_json::from_str(
                &std::fs::read_to_string(path.with_extension("expected.json")).unwrap(),
            )
            .unwrap();
            // function exercises only: a project's suites bind to checks (T4.3)
            if want["leetcodeType"] != "function" {
                continue;
            }
            let (_, body) = crate::leetcode::config::split_frontmatter(&src);
            let block = crate::leetcode::config::frontmatter_block(&src);
            let got = json!({
                "title": split_title(body, block).0,
                "description": extract_description(split_title(body, block).1),
                "rules": j(&extract_rules(body)),
                "examples": j(&extract_examples(body)),
                "tests": j(&extract_tests(body)),
                "finalTests": j(&extract_final_tests(body)),
                "setups": j(&tree::extract_setups(body)),
                "solutions": j(&tree::extract_solutions(body)),
                "attempts": j(&tree::extract_attempts(body)),
            });
            for (k, v) in got.as_object().unwrap() {
                // `rules` is absent from a want without a `## Rules` section
                let w = want.get(k).unwrap_or(&serde_json::Value::Null);
                assert_eq!(v, w, "{} field {k}", path.display());
            }
            checked += 1;
        }
    }
    assert!(checked >= 10, "only {checked} cases");
}

#[test]
fn http_case_travels_verbatim_with_key_order_and_extras() {
    let b = "## Tests\n```json\n[{\"expect\": {\"status\": 200}, \"request\": {\"__proto__\": 1, \"path\": \"/\"}, \"note\": \"n\"}, {\"request\": 5}]\n```";
    let t = extract_tests(b);
    assert_eq!(
        serde_json::to_string(&t).unwrap(),
        r#"[{"expect":{"status":200},"request":{"__proto__":1,"path":"/"},"note":"n"},{"request":5}]"#
    );
}

#[test]
fn title_is_the_h1_after_a_frontmatter_block_only() {
    use crate::leetcode::config::FrontmatterBlock as B;
    assert_eq!(
        split_title("# T\nProse.\n", B::Read),
        ("T".into(), "Prose.\n")
    );
    // a skipped (over-cap) block drops the line but names no title; no block: no H1 rule
    assert_eq!(
        split_title("# T\nProse.\n", B::Skipped),
        (String::new(), "Prose.\n")
    );
    assert_eq!(split_title("# T\nProse.\n", B::Absent).0, "");
    assert_eq!(split_title("Prose.\n# T\n", B::Read).0, "");
    assert_eq!(
        split_title("# a\u{2028}b\nx", B::Read),
        (String::new(), "x")
    );
}

#[test]
fn statement_stops_at_the_first_heading_and_rules_keep_their_children() {
    assert_eq!(
        extract_description("A\n\n```md\n## no\n```\nB\n## Rules\nr"),
        "A\n\n```md\n## no\n```\nB"
    );
    let body = "## Rules\n\n- a\n```md\n## fenced\n```\n### Markup contract\n- id\n\n## Examples\n";
    assert_eq!(
        extract_rules(body).as_deref(),
        Some("- a\n```md\n## fenced\n```\n### Markup contract\n- id")
    );
    assert_eq!(extract_rules("## Examples\n"), None);
    assert_eq!(extract_rules("## Rules\n").as_deref(), Some(""));
}
