//! `DocumentParser` (W7 T7.2): every `conformance/parse` case through it, plus bounded
//! adversarial inputs (D-71). Asserts exact outputs, never timings.
#![allow(clippy::unwrap_used, clippy::expect_used)] // test file: a failing test is the point

use mda_core::document::DocumentParser;
use mda_core::model::PayloadKind;
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
struct Manifest {
    #[serde(default)]
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    id: String,
    kind: String,
    input: String,
    expected: Option<String>,
    path: Option<String>,
}

#[test]
fn every_parse_case_matches_through_the_document_parser() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance");
    let m: Manifest =
        toml::from_str(&std::fs::read_to_string(dir.join("manifest.toml")).unwrap()).unwrap();
    let (mut n, mut bad) = (0, Vec::new());
    for c in m.cases.iter().filter(|c| c.kind == "parse") {
        let content = mda_core::parse::decode(&std::fs::read(dir.join(&c.input)).unwrap());
        let got = DocumentParser::new().parse(&content, c.path.as_deref().unwrap());
        let got = serde_json::to_value(got).unwrap();
        let want: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(dir.join(c.expected.as_ref().unwrap())).unwrap(),
        )
        .unwrap();
        n += 1;
        if got != want {
            bad.push(c.id.clone());
        }
    }
    assert!(n > 100, "only {n} parse cases ran");
    assert!(bad.is_empty(), "differs from expected: {bad:?}");
}

#[test]
fn predicates_agree_with_the_old_functions() {
    let p = DocumentParser::new();
    let fence = "---\nMDArtifact_Type: Snippet\n---\n```js\nx\n```\n";
    let flagged = "%%MD:start%%\nx\n%%MD:end%%\n";
    assert!(!p.is_flagged(fence) && p.is_flagged(flagged));
    assert!(p.has_code_fence(fence) && !p.has_code_fence("prose\n"));
    let c = "## A\n```yaml VKs\nVK-a: 1\n```\n## B\n```yaml VKs\nVK-b: 2\n```\n";
    assert_eq!(p.file_fence_block(c), Some(0));
    assert_eq!(p.file_fence_block("no fence"), None);
}

/// Pins today's parser output: (blocks, code bytes, vars, payload kind, regions).
fn pin(content: &str) -> (usize, usize, usize, PayloadKind, usize) {
    let a = DocumentParser::new().parse(content, "Snippets/a.md");
    (
        a.blocks.len(),
        a.code.len(),
        a.vars.len(),
        a.layout.payload,
        a.layout.regions.len(),
    )
}

#[test]
fn a_megabyte_of_flag_openers_is_one_unterminated_region() {
    let c = "%%MD:start%%\n".repeat((1 << 20) / 13);
    // The later openers are region content; vars stay under MAX_BLOCK_DEFAULTS.
    assert_eq!(pin(&c), (0, 1_048_553, 0, PayloadKind::Flags, 1));
}

#[test]
fn a_megabyte_of_backticks_is_one_unclosed_run() {
    assert_eq!(pin(&"`".repeat(1 << 20)), (0, 0, 0, PayloadKind::Fence, 0));
}

#[test]
fn a_hundred_thousand_headings_make_no_block() {
    assert_eq!(
        pin(&"## \n".repeat(100_000)),
        (0, 0, 0, PayloadKind::Fence, 0)
    );
}
