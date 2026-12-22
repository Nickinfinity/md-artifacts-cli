//! Goldens: every kind's keys as literal `(disk, wire, shape)` rows in emit order.

use super::ValueShape::{Flag, List, Scalar};
use super::*;
use crate::kinds::KindRegistry;
use crate::registry::ArtifactType;

type Row = (&'static str, &'static str, ValueShape);

fn rows(s: &dyn PropertySchema) -> Vec<Row> {
    s.keys().iter().map(|k| (k.disk, k.wire, k.shape)).collect()
}

const TYPE: Row = ("MDArtifact_Type", "artifactType", Scalar);
const SUG: Row = ("MDArtifact_SugDir", "sugDir", List);
const TAIL: [Row; 2] = [("MDArtifact_Index", "index", Flag), ("tags", "tags", List)];

fn kind(own: &[Row]) -> Vec<Row> {
    [&[TYPE][..], own, &TAIL[..]].concat()
}

/// The file-delivered kinds carry `MDArtifact_SugDir` right after the type (D-135).
fn kind_sug(own: &[Row]) -> Vec<Row> {
    [&[TYPE, SUG][..], own, &TAIL[..]].concat()
}

fn of(t: ArtifactType) -> Vec<Row> {
    rows(KindRegistry::of(t).props())
}

#[test]
fn kinds_without_own_keys() {
    for t in [
        ArtifactType::Snippet,
        ArtifactType::AIPrompt,
        ArtifactType::Variables,
    ] {
        assert_eq!(of(t), kind(&[]), "{t:?}");
    }
}

#[test]
fn template_agents_command() {
    assert_eq!(
        of(ArtifactType::Template),
        kind_sug(&[
            ("Template_Extension", "extension", Scalar),
            ("Template_FileName", "outputFileName", Scalar),
        ])
    );
    assert_eq!(
        of(ArtifactType::AIAgentsInstructions),
        kind_sug(&[
            ("AIAgentsIns_Provider", "provider", Scalar),
            ("AIAgentsIns_Model", "model", Scalar),
            ("AIAgentsIns_Version", "version", Scalar),
            ("AIAgentsIns_Target", "target", Scalar),
        ])
    );
    assert_eq!(
        of(ArtifactType::Command),
        kind(&[("Command_Env", "env", Scalar)])
    );
}

#[test]
fn leetcode_keys() {
    assert_eq!(
        of(ArtifactType::LeetCode),
        vec![
            ("MDArtifact_Type", "artifactType", Scalar),
            ("LeetCode_Type", "leetcodeType", Scalar),
            ("LeetCode_Difficulty", "difficulty", Scalar),
            ("LeetCode_Status", "status", Scalar),
            ("LeetCode_Algorithm", "algorithm", Scalar),
            ("MDArtifact_SugDir", "sugDir", List),
            ("tags", "tags", List),
        ]
    );
}

#[test]
fn find_is_exact_case_and_per_kind() {
    let c = KindRegistry::of(ArtifactType::Command).props();
    assert!(c.find("command_env").is_none());
    assert!(c.find("Command_Env").is_some() && c.find("AIAgentsIns_Model").is_none());
    assert!(c.find("env").is_none() && c.find("language").is_none());
    for t in [ArtifactType::Snippet, ArtifactType::Variables] {
        assert!(KindRegistry::of(t).props().find("Command_Env").is_none());
    }
}

#[test]
fn read_and_write_bind_the_fields() {
    use crate::model::{ArtifactModel, Frontmatter};
    let snippet = KindRegistry::of(ArtifactType::Snippet).props();
    let mut fm = Frontmatter::new(ArtifactType::Snippet);
    // A body field is no property of a Snippet (D-55): its schema has no `title` key.
    assert!(snippet.find("title").is_none());
    (snippet.find("MDArtifact_Index").unwrap().read)(&mut fm, PropValue::Flag(true));
    let tags = vec!["a".to_owned()];
    (snippet.find("tags").unwrap().read)(&mut fm, PropValue::List(&tags));
    assert_eq!((fm.index, fm.tags), (Some(true), Some(tags)));
    let m: ArtifactModel = serde_json::from_str(r#"{"artifactType":"Command","env":"E"}"#).unwrap();
    let command = KindRegistry::of(ArtifactType::Command).props();
    assert_eq!(
        (command.find("Command_Env").unwrap().write)(&m),
        PropValue::Text("E")
    );
    assert_eq!(
        (KindRegistry::of(ArtifactType::LeetCode)
            .props()
            .find("LeetCode_Status")
            .unwrap()
            .write)(&m),
        PropValue::Absent
    );
}
