#![allow(clippy::unwrap_used)] // helpers outside #[test] fns; a failed unwrap is the test failure
//! `DocumentMapper` (T7.1): the wire model survives a trip through the domain `Document`, and
//! today's `from_parsed` output is pinned as literal JSON.

use mda_core::document::DocumentMapper;
use mda_core::document::DocumentParser;
use mda_core::model::ArtifactModel;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance");

#[test]
fn every_serialize_model_round_trips_through_document() {
    let mut n = 0;
    for e in std::fs::read_dir(format!("{ROOT}/serialize")).unwrap() {
        let p = e.unwrap().path();
        if !p.to_string_lossy().ends_with(".model.json") {
            continue;
        }
        let m: ArtifactModel = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
        let back = DocumentMapper.to_model(&DocumentMapper.from_model(&m));
        assert_eq!(back, m, "{}", p.display());
        n += 1;
    }
    assert!(n > 10, "only {n} model files found");
}

fn model_of(file: &str, path: &str) -> serde_json::Value {
    let t = std::fs::read_to_string(format!("{ROOT}/parse/{file}.md")).unwrap();
    let m = DocumentMapper.model_of(&DocumentParser::new().parse(&t, path));
    serde_json::to_value(&m).unwrap()
}

fn lit(s: &str) -> serde_json::Value {
    serde_json::from_str(s).unwrap()
}

#[test]
fn flags_note_pinned() {
    let got = model_of(
        "fp-each-region-becomes-a-block-keyed-by-its-flag-na",
        "AIAgentsInstructions/a.md",
    );
    assert_eq!(
        got,
        lit(
            r#"{"artifactType":"AIAgentsInstructions","title":"Reviewer","description":"","tags":[],"extension":"","outputFileName":"","provider":"","model":"","version":"","env":"","target":"","blocks":[{"heading":"Dev","description":"","language":"markdown","code":"Review the dev branch of <VK-repo>.","vars":[{"name":"VK-repo","defaultValue":""}]},{"heading":"Prod","description":"","language":"markdown","code":"Review a production release.","vars":[]}],"layout":{"payload":"flags","regions":[{"name":"Dev"},{"name":"Prod","notes":"Notes between the two configs."}]}}"#
        )
    );
}

#[test]
fn index_note_pinned() {
    let got = model_of("fx-mi-index", "Templates/a.md");
    assert_eq!(
        got,
        lit(
            r#"{"artifactType":"Template","title":"","description":"","tags":[],"extension":"","outputFileName":"","provider":"","model":"","version":"","env":"","target":"","index":true,"blocks":[{"heading":"","description":"","language":"markdown","code":"1. [[dir_2/subdir1/Button]]\n2. [T](dir_2/subdir1/Button.test.md)\n3. [[../escape]]\n4. [[dir_1/barrel]]","vars":[]}],"layout":{"payload":"index"}}"#
        )
    );
}

#[test]
fn variables_note_pinned() {
    let got = model_of(
        "pb-vks-fence-parses-key-value-pairs-into-block-vars",
        "Variables/a.md",
    );
    assert_eq!(
        got,
        lit(
            r#"{"artifactType":"Variables","title":"","description":"","tags":[],"extension":"","outputFileName":"","provider":"","model":"","version":"","env":"","target":"","blocks":[{"heading":"Local Dev","description":"","language":"","code":"","vars":[{"name":"VK-host","defaultValue":"localhost"},{"name":"VK-port","defaultValue":"3000"}]}]}"#
        )
    );
}
