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
        let mut v = tpl(extra);
        v["blocks"][0]["language"] = json!("markdown");
        let out = write(v).unwrap();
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
fn a_flagged_model_is_refused_for_non_markdown_output() {
    // D-118: a fence form of a flags note would be a `markdown` fence, so any flags layout is refused.
    for layout in [
        json!({"payload":"flags","notes":"after","regions":[{"name":""}]}),
        json!({"payload":"flags","regions":[{"name":"Dev"}]}),
        json!({"payload":"flags","regions":[{"name":""}]}),
        json!({"payload":"flags"}),
    ] {
        let r = write(tpl(json!({"extension":"ts","layout":layout})));
        assert!(
            matches!(&r, Err(SerializeError::Field{field, reason: FieldReason::RoundTrip}) if field == "layout"),
            "{r:?}"
        );
    }
}

#[test]
fn a_markdown_block_in_a_non_markdown_output_is_refused() {
    let v = json!({"artifactType":"Template","title":"T","extension":"ts","blocks":[{"language":"markdown","code":"x"}]});
    let r = write(v);
    assert!(
        matches!(&r, Err(SerializeError::Field{field, reason: FieldReason::RoundTrip}) if field == "language"),
        "{r:?}"
    );
}

#[test]
fn a_non_markdown_block_in_a_markdown_output_is_refused() {
    // D-118 mirror: flags would relabel the `ts` block as markdown.
    for extra in [json!({"extension":"md"}), json!({"outputFileName":"a.md"})] {
        let r = write(tpl(extra));
        assert!(
            matches!(&r, Err(SerializeError::Field{field, reason: FieldReason::RoundTrip}) if field == "language"),
            "{r:?}"
        );
    }
}

#[test]
fn the_markdown_extension_may_be_spelled_markdown() {
    let v = json!({"artifactType":"Template","title":"T","extension":"markdown","blocks":[{"code":"x"}]});
    assert!(write(v).unwrap().ends_with("%%MD:start%%\nx\n%%MD:end%%\n"));
}
