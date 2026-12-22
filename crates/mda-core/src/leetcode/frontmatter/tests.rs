//! T4.1 tests: summary, discriminator, order (TS `frontmatter-order`, `leetcode-type-derivation`,
//! the frontmatter half of `leetcode-parser`).

use super::*;
use crate::leetcode::{LeetCodeDifficulty, LeetCodeStatus, LeetcodeType};
use crate::parse::decode;

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| (*x).to_owned()).collect()
}
fn ord(fm: &str) -> Option<(String, String)> {
    order_violation(fm).map(|v| (v.key, v.before))
}
fn pair(a: &str, b: &str) -> Option<(String, String)> {
    Some((a.to_owned(), b.to_owned()))
}

// ---- order_violation (frontmatter-order.test.ts) ----

#[test]
fn order_reports_first_violation() {
    assert_eq!(
        ord("LeetCode_Type: X\nMDArtifact_Type: LeetCode\n"),
        pair("MDArtifact_Type", "LeetCode_Type")
    );
}

#[test]
fn order_ok_cases() {
    let full = "MDArtifact_Type: LeetCode\nLeetCode_Type: function\nLeetCode_Difficulty: easy\nLeetCode_Status: unsolved\nLeetCode_Algorithm: array\ntags: [a, b]\n";
    assert_eq!(ord(full), None);
    assert_eq!(ord("LeetCode_Type: X\nLeetCode_Status: unsolved\n"), None);
    assert_eq!(ord(""), None);
    assert_eq!(ord("\n\n\n"), None);
    assert_eq!(
        ord("MDArtifact_Type: LeetCode\ncustomField: whatever\nLeetCode_Type: X\n"),
        None
    );
}

#[test]
fn order_hostile() {
    assert_eq!(
        ord("MDArtifact_Type: x\nLeetCode_Type: X\nLeetCode_Type: Y\n"),
        None
    );
    assert_eq!(
        ord("LeetCode_Type: X\nLeetCode_Type: Y\nMDArtifact_Type: x\n"),
        pair("MDArtifact_Type", "LeetCode_Type")
    );
    assert_eq!(
        ord("__proto__: 1\nMDArtifact_Type: x\nLeetCode_Type: X\n"),
        None
    );
    assert_eq!(
        ord("tags: x\n__proto__: 1\nLeetCode_Type: Y\n"),
        pair("LeetCode_Type", "tags")
    );
    assert_eq!(
        ord("not-a-key-line-at-all\nMDArtifact_Type: x\nLeetCode_Type: X\n"),
        None
    );
    assert_eq!(
        ord("LeetCode_Type: X\r\nMDArtifact_Type: x\r\n"),
        pair("MDArtifact_Type", "LeetCode_Type")
    );
    let long = format!(
        "{}: 1\nMDArtifact_Type: x\nLeetCode_Type: X\n",
        "a".repeat(10_000)
    );
    assert_eq!(ord(&long), None);
    // an indented key is not top level
    assert_eq!(ord("LeetCode_Type: X\n  MDArtifact_Type: x\n"), None);
}

// ---- summary (parseFrontmatterOnly + leetcode-type-derivation end to end) ----

#[test]
fn summary_reads_the_retained_keys() {
    let md = "---\nMDArtifact_Type: LeetCode\nLeetCode_Type: package\nLeetCode_Difficulty: hard\nLeetCode_Status: solved\nLeetCode_Algorithm: hash-map\ntags: [a, b]\n---\n# Two Sum\nBody\n";
    let x = summary(md);
    assert_eq!(x.title, "Two Sum");
    assert_eq!(x.leetcode_type, Some(LeetcodeType::Package));
    assert_eq!(x.difficulty, LeetCodeDifficulty::Hard);
    assert_eq!(x.status, LeetCodeStatus::Solved);
    assert_eq!(x.algorithm.as_deref(), Some("hash-map"));
    assert_eq!(x.tags, s(&["a", "b"]));
}

#[test]
fn summary_defaults_and_unknown_values() {
    let x = summary("---\nLeetCode_Difficulty: extreme\nLeetCode_Status: done\n---\n# Demo\n");
    assert_eq!(x.title, "Demo");
    assert_eq!(x.leetcode_type, None);
    assert_eq!(x.difficulty, LeetCodeDifficulty::Easy);
    assert_eq!(x.status, LeetCodeStatus::Unsolved);
    assert_eq!((x.algorithm, x.tags), (None, vec![]));
    assert_eq!(summary("no frontmatter").title, "");
}

#[test]
fn summary_block_tags_quoted_values_and_last_wins() {
    let x = summary(
        "---\nLeetCode_Status: \"solved\"\ntags:\n  - a\n  - b\n---\n# Quoted: Title\n# Second\n",
    );
    assert_eq!(x.title, "Quoted: Title");
    assert_eq!(x.tags, s(&["a", "b"]));
    assert_eq!(
        summary("---\nLeetCode_Algorithm: 'tp'\n---\n")
            .algorithm
            .as_deref(),
        Some("'tp'")
    );
}

#[test]
fn summary_type_is_declared_only_and_unknown_derives() {
    assert_eq!(
        summary("---\nLeetCode_Type: stack\n---\n").leetcode_type,
        Some(LeetcodeType::Stack)
    );
    // frontmatter-only: a v1 test: block does not make an undeclared type
    assert_eq!(
        summary("---\ntest:\n  type: service\n---\n# D\n").leetcode_type,
        None
    );
    // declared but unknown: the parse's fallback (function), as the whole-file parse reports
    assert_eq!(
        summary("---\nLeetCode_Type: bogus\n---\n").leetcode_type,
        Some(LeetcodeType::Function)
    );
    assert_eq!(
        summary("---\nLeetCode_Type: __proto__\n---\n").leetcode_type,
        Some(LeetcodeType::Function)
    );
}

#[test]
fn summary_through_decode_bom_and_crlf() {
    let bytes =
        b"\xEF\xBB\xBF---\r\nMDArtifact_Type: LeetCode\r\ntags: [x]\r\n---\r\n# Bom\r\nBody\r\n";
    let text = decode(bytes);
    assert_eq!(summary(&text).title, "Bom");
    assert_eq!(summary(&text).tags, s(&["x"]));
    assert_eq!(discriminator(&text), Discriminator::Exact);
}

#[test]
fn summary_ignores_the_body_and_huge_frontmatter() {
    assert_eq!(
        summary(
            "---\nMDArtifact_Type: LeetCode\n---\n# A\n```yaml leetcode\nparams: x\n```\ntitle: B\n"
        )
        .title,
        "A"
    );
    let big = format!("---\n{}\n---\n# A\n", "k: v\n".repeat(20_000));
    assert_eq!(summary(&big).title, "");
}

// ---- discriminator ----

fn disc(fm: &str) -> Discriminator {
    discriminator(&format!("---\n{fm}\n---\nBody\n"))
}

#[test]
fn discriminator_classes() {
    assert_eq!(discriminator("# just a note\n"), Discriminator::Absent);
    assert_eq!(discriminator(""), Discriminator::Absent);
    assert_eq!(disc("title: X"), Discriminator::Absent);
    assert_eq!(disc("MDArtifact_Type: LeetCode"), Discriminator::Exact);
    assert_eq!(disc("MDArtifact_Type:   LeetCode  "), Discriminator::Exact);
    assert_eq!(
        disc("MDArtifact_Type: leetcode"),
        Discriminator::Other("leetcode".into())
    );
    assert_eq!(
        disc("MDArtifact_Type: recipe"),
        Discriminator::Other("recipe".into())
    );
    assert_eq!(
        disc("MDArtifact_Type:"),
        Discriminator::Other(String::new())
    );
}

#[test]
fn discriminator_quoted_and_commented_are_other() {
    assert_eq!(
        disc("MDArtifact_Type: \"LeetCode\""),
        Discriminator::Other("\"LeetCode\"".into())
    );
    assert_eq!(
        disc("MDArtifact_Type: 'leetcode'"),
        Discriminator::Other("'leetcode'".into())
    );
    assert_eq!(
        disc("MDArtifact_Type: LeetCode # c"),
        Discriminator::Other("LeetCode # c".into())
    );
}

#[test]
fn discriminator_last_line_wins() {
    assert_eq!(
        disc("MDArtifact_Type: leetcode\nMDArtifact_Type: LeetCode"),
        Discriminator::Exact
    );
    assert_eq!(
        disc("MDArtifact_Type: LeetCode\nMDArtifact_Type: leetcode"),
        Discriminator::Other("leetcode".into())
    );
}

#[test]
fn discriminator_only_reads_frontmatter_and_truncates() {
    assert_eq!(
        discriminator("---\n---\n# X\nMDArtifact_Type: LeetCode\n"),
        Discriminator::Absent
    );
    let long = format!("MDArtifact_Type: {}", "é".repeat(500));
    let Discriminator::Other(found) = disc(&long) else {
        panic!("not other")
    };
    assert_eq!(found.chars().count(), 200);
    assert!(is_exercise("---\r\nMDArtifact_Type: LeetCode\r\n---\r\n"));
    assert!(!is_exercise("---\nMDArtifact_Type: leetcode\n---\n"));
}

// ---- the fields T4.1 produces, against conformance/leetcode/<group>/ expected JSON ----

fn conformance_cases(group: &str) -> Vec<(String, String, serde_json::Value)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/leetcode")
        .join(group);
    let mut out = vec![];
    for e in std::fs::read_dir(dir).expect("group dir") {
        let p = e.expect("entry").path();
        if p.extension().is_some_and(|x| x == "md") {
            let want =
                std::fs::read_to_string(p.with_extension("expected.json")).expect("expected");
            let src = decode(&std::fs::read(&p).expect("md"));
            out.push((
                p.display().to_string(),
                src,
                serde_json::from_str(&want).expect("json"),
            ));
        }
    }
    assert!(!out.is_empty(), "{group}");
    out
}

#[test]
fn summary_matches_conformance_fields() {
    for group in [
        "frontmatter",
        "frontmatter-order",
        "type-derivation",
        "rules",
    ] {
        for (id, src, want) in conformance_cases(group) {
            let got = serde_json::to_value(summary(&src)).expect("to_value");
            for k in ["title", "difficulty", "status", "algorithm", "tags"] {
                assert_eq!(got.get(k), want.get(k), "{id}: {k}");
            }
        }
    }
}

#[test]
fn fm_type_and_w02_match_type_derivation_cases() {
    use crate::leetcode::config::{
        extract_config_blocks, split_frontmatter, without_body_set_keys,
    };
    for (id, src, want) in conformance_cases("type-derivation") {
        let (fm_raw, body) = split_frontmatter(&src);
        let text = format!(
            "{}\n{}",
            without_body_set_keys(fm_raw),
            extract_config_blocks(body).raw
        );
        let fm = parse_frontmatter(&text);
        assert_eq!(
            serde_json::to_value(fm.leetcode_type).expect("v"),
            want["leetcodeType"],
            "{id}"
        );
        let w02: Vec<_> = want["warnings"]
            .as_array()
            .expect("arr")
            .iter()
            .filter(|w| w["code"] == "leetcode.type.unknown")
            .collect();
        assert_eq!(fm.type_warning.is_some(), !w02.is_empty(), "{id}");
        if let (Some(got), Some(w)) = (&fm.type_warning, w02.first()) {
            assert_eq!(
                serde_json::to_value(&got.params).expect("p"),
                w["params"],
                "{id}"
            );
        }
    }
}

#[test]
fn rules_cases_report_the_expected_rule() {
    let rules = conformance_cases("rules");
    assert!(!rules.is_empty(), "the rules group must not be empty");
    for (id, src, _) in rules {
        let codes: Vec<_> = crate::leetcode::frontmatter_rules(&src)
            .iter()
            .map(|w| w.code)
            .collect();
        assert_eq!(codes, ["leetcode.rule.discriminator"], "{id}");
    }
    for (id, src, _) in conformance_cases("frontmatter-order") {
        assert_eq!(
            order_violation(split_fm(&src)).map(|v| v.key),
            Some("LeetCode_Difficulty".to_owned()),
            "{id}"
        );
    }
}

fn split_fm(src: &str) -> &str {
    crate::leetcode::config::split_frontmatter(src).0
}
