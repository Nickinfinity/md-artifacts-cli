//! Goldens: every kind's keys as literal `(disk, wire, shape)` rows in emit order.

use super::ValueShape::{Flag, List, Scalar};
use super::*;
use crate::kinds::KindRegistry;
use crate::registry::ArtifactType;

type Row = (&'static str, &'static str, ValueShape);

fn rows(s: &dyn PropertySchema) -> Vec<Row> {
    s.keys().iter().map(|k| (k.disk, k.wire, k.shape)).collect()
}

const HEAD: [Row; 3] = [
    ("MDArtifact_Type", "artifactType", Scalar),
    ("title", "title", Scalar),
    ("description", "description", Scalar),
];
const TAIL: [Row; 3] = [
    ("MDArtifact_Index", "index", Flag),
    ("paths", "paths", List),
    ("tags", "tags", List),
];

fn kind(own: &[Row]) -> Vec<Row> {
    [&HEAD[..], own, &TAIL[..]].concat()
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
        kind(&[
            ("Template_Extension", "extension", Scalar),
            ("Template_FileName", "outputFileName", Scalar),
        ])
    );
    assert_eq!(
        of(ArtifactType::AIAgentsInstructions),
        kind(&[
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
            ("leetcodeType", "leetcodeType", Scalar),
            ("title", "title", Scalar),
            ("difficulty", "difficulty", Scalar),
            ("status", "status", Scalar),
            ("algorithm", "algorithm", Scalar),
            ("tags", "tags", List),
        ]
    );
}

#[test]
fn rank_skips_index_and_paths() {
    let t: Vec<_> = KindRegistry::of(ArtifactType::Template)
        .props()
        .rank()
        .iter()
        .map(|k| k.disk)
        .collect();
    assert_eq!(
        t,
        [
            "MDArtifact_Type",
            "title",
            "description",
            "Template_Extension",
            "Template_FileName",
            "tags"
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
    (snippet.find("title").unwrap().read)(&mut fm, PropValue::Text("T"));
    (snippet.find("MDArtifact_Index").unwrap().read)(&mut fm, PropValue::Flag(true));
    let tags = vec!["a".to_owned()];
    (snippet.find("tags").unwrap().read)(&mut fm, PropValue::List(&tags));
    assert_eq!(
        (fm.title.as_deref(), fm.index, fm.tags),
        (Some("T"), Some(true), Some(tags))
    );
    let m: ArtifactModel = serde_json::from_str(r#"{"artifactType":"Command","env":"E"}"#).unwrap();
    let command = KindRegistry::of(ArtifactType::Command).props();
    assert_eq!(
        (command.find("Command_Env").unwrap().write)(&m),
        PropValue::Text("E")
    );
    assert_eq!(
        (KindRegistry::of(ArtifactType::LeetCode)
            .props()
            .find("status")
            .unwrap()
            .write)(&m),
        PropValue::Absent
    );
}
