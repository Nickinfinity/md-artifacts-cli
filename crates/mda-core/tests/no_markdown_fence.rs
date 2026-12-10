//! D-118 guard: the writer never emits a payload fence whose info string is a Markdown language;
//! a Markdown payload is `%%MD:` flags or a refusal, for every kind and every layout.
#![allow(clippy::unwrap_used)] // reason: test helpers outside #[test] fns

use mda_core::document::DocumentWriter;
use mda_core::model::ArtifactModel;
use mda_core::payload::read::fence::fences;
use serde_json::{Value, json};

const KINDS: [&str; 5] = [
    "Snippet",
    "Command",
    "Template",
    "AIAgentsInstructions",
    "AIPrompt",
];

fn models(kind: &str, lang: &str) -> Vec<Value> {
    let b = |l: &str| json!({"heading":"H","language":l,"code":"x"});
    let mut out = vec![];
    for blocks in [
        json!([{"language":lang,"code":"x"}]),
        json!([b(lang), b(lang)]),
        json!([b(lang), b("ts")]),
    ] {
        for extra in [
            json!({}),
            json!({"extension":"md"}),
            json!({"extension":"ts"}),
            json!({"layout":{"payload":"flags"}}),
            json!({"extension":"ts","layout":{"payload":"flags"}}),
        ] {
            let mut v = json!({"artifactType":kind,"title":"T","blocks":blocks});
            v.as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            out.push(v);
        }
    }
    out
}

#[test]
fn the_writer_never_emits_a_markdown_payload_fence() {
    let mut written = 0;
    for kind in KINDS {
        for lang in ["markdown", "md", "MD", "Markdown"] {
            for v in models(kind, lang) {
                let m: ArtifactModel = serde_json::from_value(v.clone()).unwrap();
                let Ok(out) = DocumentWriter::new().write(&m, 1 << 20) else {
                    continue;
                };
                written += 1;
                for f in fences(&out) {
                    let l = mda_core::language::normalize_lang_id(f.info);
                    assert_ne!(l, "markdown", "{v}\n{out}");
                }
            }
        }
    }
    assert!(written > 20);
}
