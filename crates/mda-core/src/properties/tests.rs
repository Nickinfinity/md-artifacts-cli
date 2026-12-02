//! Goldens: every kind's keys as literal `(disk, wire, shape)` rows in emit order.

use super::ValueShape::{Flag, List, Scalar};
use super::*;
use crate::kinds::KindRegistry;
use crate::registry::ArtifactType;

type Row = (&'static str, &'static str, ValueShape);

fn rows(s: &dyn PropertySchema) -> Vec<Row> {
    s.keys().iter().map(|k| (k.disk, k.wire, k.shape)).collect()
}

const HEAD: [Row; 4] = [
    ("MDArtifact_Type", "artifactType", Scalar),
    ("title", "title", Scalar),
    ("description", "description", Scalar),
    ("language", "language", Scalar),
];
const TAIL: [Row; 3] = [
    ("index", "index", Flag),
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
        kind(&[("extension", "extension", Scalar)])
    );
    assert_eq!(
        of(ArtifactType::AIAgentsInstructions),
        kind(&[
            ("provider", "provider", Scalar),
            ("model", "model", Scalar),
            ("version", "version", Scalar),
            ("target", "target", Scalar),
        ])
    );
    assert_eq!(of(ArtifactType::Command), kind(&[("env", "env", Scalar)]));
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
fn union_is_todays_order_and_rank_skips_index_and_paths() {
    let disks: Vec<_> = UnionProperties.keys().iter().map(|k| k.disk).collect();
    assert_eq!(
        disks,
        [
            "MDArtifact_Type",
            "title",
            "description",
            "language",
            "extension",
            "provider",
            "model",
            "version",
            "env",
            "target",
            "index",
            "paths",
            "tags"
        ]
    );
    let rank: Vec<_> = UnionProperties.rank().iter().map(|k| k.disk).collect();
    assert_eq!(rank.len(), 11);
    assert!(!rank.contains(&"index") && !rank.contains(&"paths"));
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
            "language",
            "extension",
            "tags"
        ]
    );
}

#[test]
fn find_is_exact_case_and_union_matches_every_key() {
    assert!(UnionProperties.find("Title").is_none());
    for k in UnionProperties.keys() {
        assert_eq!(UnionProperties.find(k.disk).map(|f| f.wire), Some(k.wire));
    }
    let c = KindRegistry::of(ArtifactType::Command).props();
    assert!(c.find("env").is_some() && c.find("model").is_none());
}

#[test]
fn read_and_write_bind_the_fields() {
    use crate::model::{ArtifactModel, Frontmatter};
    let mut fm = Frontmatter::new(ArtifactType::Snippet);
    (UnionProperties.find("title").unwrap().read)(&mut fm, PropValue::Text("T"));
    (UnionProperties.find("index").unwrap().read)(&mut fm, PropValue::Flag(true));
    let tags = vec!["a".to_owned()];
    (UnionProperties.find("tags").unwrap().read)(&mut fm, PropValue::List(&tags));
    assert_eq!(
        (fm.title.as_deref(), fm.index, fm.tags),
        (Some("T"), Some(true), Some(tags))
    );
    let m: ArtifactModel = serde_json::from_str(r#"{"artifactType":"Command","env":"E"}"#).unwrap();
    assert_eq!(
        (UnionProperties.find("env").unwrap().write)(&m),
        PropValue::Text("E")
    );
    assert_eq!(
        (UnionProperties.find("language").unwrap().write)(&m),
        PropValue::Payload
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
