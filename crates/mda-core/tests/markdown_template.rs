//! F7.5: a Template is written as `%%MD:` flag regions when its output is Markdown, as one fence
//! otherwise; a flagged model a fence cannot hold is refused, never dropped (D-81, D-89).
#![allow(clippy::unwrap_used, clippy::panic)] // reason: assertion helpers outside #[test] fns

use mda_core::document::{DocumentWriter, SerializeError};
use mda_core::error::FieldReason;
use mda_core::model::ArtifactModel;
use serde_json::{Value, json};

fn write(v: Value) -> Result<String, SerializeError> {
    let m: ArtifactModel = serde_json::from_value(v).unwrap();
    DocumentWriter::new().write(&m, 1 << 20)
}

fn tpl(extra: Value) -> Value {
    let mut v =
        json!({"artifactType":"Template","title":"T","blocks":[{"language":"ts","code":"x"}]});
    v.as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    v
}

#[test]
fn markdown_output_writes_one_unnamed_flag_region() {
    for extra in [json!({"extension":"md"}), json!({"outputFileName":"a.md"})] {
        let out = write(tpl(extra)).unwrap();
        assert!(
            out.ends_with("# T\n\n%%MD:start%%\nx\n%%MD:end%%\n"),
            "{out:?}"
        );
    }
}

#[test]
fn other_output_writes_one_fence() {
    let out = write(tpl(json!({"extension":"ts"}))).unwrap();
    assert!(out.ends_with("# T\n\n```ts\nx\n```\n"), "{out:?}");
}

#[test]
fn a_flagged_model_with_notes_or_a_name_is_refused_for_non_markdown_output() {
    for layout in [
        json!({"payload":"flags","notes":"after","regions":[{"name":""}]}),
        json!({"payload":"flags","regions":[{"name":"Dev"}]}),
    ] {
        let r = write(tpl(json!({"extension":"ts","layout":layout})));
        assert!(
            matches!(&r, Err(SerializeError::Field{field, reason: FieldReason::RoundTrip}) if field == "layout"),
            "{r:?}"
        );
    }
    // Flags without notes or names are one fence.
    let out = write(tpl(
        json!({"extension":"ts","layout":{"payload":"flags","regions":[{"name":""}]}}),
    ))
    .unwrap();
    assert!(out.ends_with("```ts\nx\n```\n"), "{out:?}");
}
