#![cfg(feature = "test-fakes")]
#![allow(clippy::unwrap_used)] // helpers outside #[test] fns; a failed unwrap is the test failure
//! The payload contract suite (W7, §4.5) run per format over canonical literal notes.

use mda_core::document::DocumentMapper;
use mda_core::document::DocumentParser;
use mda_core::model::ArtifactModel;
use mda_core::payload::{
    FLAGGED, INDEX_LIST, LEETCODE_SECTIONS, MARKDOWN_TEMPLATE, MULTI_FENCE, PayloadFormat,
    SINGLE_FENCE, VARIABLE_SETS, contract,
};

fn model(note: &str) -> ArtifactModel {
    DocumentMapper.model_of(&DocumentParser::new().parse(note, "Snippets/c.md"))
}

fn suite(f: &dyn PayloadFormat, notes: &[&str]) {
    let cases: Vec<_> = notes.iter().map(|n| model(n)).collect();
    contract::run_all(f, &cases);
}

#[test]
fn single_fence() {
    suite(
        &SINGLE_FENCE,
        &["---\nMDArtifact_Type: Snippet\n---\n# t\n\n```js\nx\n```\n"],
    );
}

#[test]
fn multi_fence() {
    suite(
        &MULTI_FENCE,
        &[
            "---\nMDArtifact_Type: AIAgentsInstructions\n---\n# m\n\n## One\n\n```bash\necho one\n```\n\n## Two\n\n```bash\necho 2\n```\n",
        ],
    );
}

#[test]
fn flagged() {
    suite(
        &FLAGGED,
        &[
            "---\nMDArtifact_Type: AIPrompt\n---\n# x\n\nScratch notes.\n\n%%MD:start%%\n# Prompt\n\nReview <VK-repo>.\n%%MD:end%%\n",
        ],
    );
}

#[test]
fn markdown_template() {
    suite(
        &MARKDOWN_TEMPLATE,
        &[
            "---\nMDArtifact_Type: Template\nTemplate_Extension: ts\n---\n# t\n\n```ts\nx\n```\n",
            "---\nMDArtifact_Type: Template\nTemplate_Extension: md\n---\n# t\n\n%%MD:start%%\nHello <VK-a>\n%%MD:end%%\n",
        ],
    );
}

#[test]
fn index_list() {
    suite(
        &INDEX_LIST,
        &["---\nMDArtifact_Type: Template\nMDArtifact_Index: true\n---\n# i\n\n[[a]]\n[[b]]\n"],
    );
}

#[test]
fn variable_sets() {
    suite(
        &VARIABLE_SETS,
        &["---\nMDArtifact_Type: Variables\n---\n# v\n\n## Set\n\n```yaml VKs\nVK-a: x\n```\n"],
    );
}

#[test]
fn leetcode_sections_refuses_generic_writes() {
    let m = model("---\nMDArtifact_Type: Snippet\n---\n# t\n\n```js\nx\n```\n");
    contract::refuses(&LEETCODE_SECTIONS, &m, "```js\nx\n```\n");
}

#[test]
fn leetcode_sections_fixed_point_over_the_fixture_exercises() {
    let dir = format!(
        "{}/../mda/tests/fixtures/vault_leetcode/LeetCode",
        env!("CARGO_MANIFEST_DIR")
    );
    for n in ["ex", "fn", "pkg", "rules", "stack", "write"] {
        let src = std::fs::read_to_string(format!("{dir}/{n}.md")).unwrap();
        contract::leetcode_fixed_point(&src);
    }
}

#[test]
fn leetcode_sections_generic_writer_refuses() {
    let m = model("---\nMDArtifact_Type: Snippet\n---\n# t\n\n```js\nx\n```\n");
    contract::refuses(&LEETCODE_SECTIONS, &m, "```js\nx\n```\n");
}
