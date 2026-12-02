#![cfg(feature = "test-fakes")]
#![allow(clippy::unwrap_used)] // helpers outside #[test] fns; a failed unwrap is the test failure
//! The payload contract suite (W7, §4.5) run per format over canonical literal notes.

use mda_core::document::DocumentMapper;
use mda_core::document::DocumentParser;
use mda_core::model::ArtifactModel;
use mda_core::payload::{
    FLAGGED, INDEX_LIST, MULTI_FENCE, PayloadFormat, SINGLE_FENCE, UNSUPPORTED, VARIABLE_SETS,
    contract,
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
        &["---\nMDArtifact_Type: Snippet\ntitle: t\n---\n\n```js\nx\n```\n"],
    );
}

#[test]
fn multi_fence() {
    suite(
        &MULTI_FENCE,
        &[
            "---\nMDArtifact_Type: AIAgentsInstructions\ntitle: m\n---\n\n## One\n\n```bash\necho one\n```\n\n## Two\n\n```bash\necho 2\n```\n",
        ],
    );
}

#[test]
fn flagged() {
    suite(
        &FLAGGED,
        &[
            "---\nMDArtifact_Type: AIPrompt\ntitle: x\n---\n\nScratch notes.\n\n%%oa:start%%\n# Prompt\n\nReview <VK-repo>.\n%%oa:end%%\n",
        ],
    );
}

#[test]
fn index_list() {
    suite(
        &INDEX_LIST,
        &[
            "---\nMDArtifact_Type: Template\ntitle: i\nMDArtifact_Index: true\n---\n\n[[a]]\n[[b]]\n",
        ],
    );
}

#[test]
fn variable_sets() {
    suite(
        &VARIABLE_SETS,
        &[
            "---\nMDArtifact_Type: Variables\ntitle: v\n---\n\n## Set\n\n```yaml VKs\nVK-a: x\n```\n",
        ],
    );
}

#[test]
fn unsupported_refuses() {
    let m = model("---\nMDArtifact_Type: Snippet\ntitle: t\n---\n\n```js\nx\n```\n");
    contract::refuses(&UNSUPPORTED, &m, "```js\nx\n```\n");
}
