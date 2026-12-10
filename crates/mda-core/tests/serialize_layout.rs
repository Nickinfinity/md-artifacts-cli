//! W7c (spec §7.6): `serialize(DocumentMapper.model_of(parse(f)))` writes `f` back byte for byte when `f` is in
//! the canonical layout — flags with their names, notes and `***` chrome, bare bodies, `paths` —
//! and anything the format cannot carry is refused by the guard, never written lossy.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)] // reason: assertion helpers outside #[test] fns; a panic is the failure signal

use mda_core::document::DocumentParser;
use mda_core::document::{DocumentMapper, DocumentWriter, SerializeError};
use mda_core::error::FieldReason;
use mda_core::model::{ArtifactModel, PayloadKind};
use serde_json::{Value, json};

const MAX: usize = 1 << 20;

fn round_trip(src: &str, path: &str) -> String {
    DocumentWriter::new()
        .write(
            &DocumentMapper.model_of(&DocumentParser::new().parse(src, path)),
            MAX,
        )
        .unwrap()
}

fn refused(v: Value) -> (String, FieldReason) {
    let m: ArtifactModel = serde_json::from_value(v).unwrap();
    match DocumentWriter::new().write(&m, MAX) {
        Err(SerializeError::Field { field, reason }) => (field, reason),
        other => panic!("expected Field, got {other:?}"),
    }
}

const FLAGGED: &str = "---
MDArtifact_Type: AIAgentsInstructions
tags:
  - review
---
# Code Review Request

Notes to myself, outside the flags.
Second line.

%%MD:start%%
***
Review `<VK-branch>` against <VK-base>.

```bash
git diff <VK-base>
```

## Not a heading here
***
%%MD:end%%

More notes, after.

vars:
```yaml VKs
VK-base: main
```
";

#[test]
fn flagged_file_round_trips_byte_for_byte() {
    // The payload holds a fence and a `## ` line: both refused before W7c, when it was re-fenced.
    assert_eq!(round_trip(FLAGGED, "AIAgentsInstructions/r.md"), FLAGGED);
}

#[test]
fn read_reports_the_layout() {
    let p = DocumentParser::new().parse(FLAGGED, "AIAgentsInstructions/r.md");
    assert_eq!(p.layout.payload, PayloadKind::Flags);
    assert_eq!(
        p.layout.regions[0].notes,
        "Notes to myself, outside the flags.\nSecond line."
    );
    assert!(p.layout.regions[0].rule);
    assert_eq!(p.layout.notes, "More notes, after.");
    let v = serde_json::to_value(&p).unwrap();
    assert_eq!(v["layout"]["payload"], "flags");
}

const MULTI: &str = "---
MDArtifact_Type: AIAgentsInstructions
---
# Refactor

Intro notes.

%%MD:start Scope%%
***
Map <VK-area>.
***
%%MD:end%%

Between the regions.

%%MD:start Plan%%
Plan for <VK-area>.
%%MD:end%%

vars:
```yaml VKs
VK-area: src
```
";

#[test]
fn named_regions_and_notes_between_them_round_trip() {
    assert_eq!(round_trip(MULTI, "AIAgentsInstructions/m.md"), MULTI);
    let p = DocumentParser::new().parse(MULTI, "AIAgentsInstructions/m.md");
    assert_eq!(p.blocks[1].heading, "Plan");
    assert_eq!(p.layout.regions[1].notes, "Between the regions.");
    assert!(!p.layout.regions[1].rule);
}

#[test]
fn single_region_keeps_its_name_and_an_explicit_language() {
    let src = "---\nMDArtifact_Type: AIAgentsInstructions\nAIAgentsIns_Target: run.py\n---\n\n%%MD:start Main%%\nprint(1)\n%%MD:end%%\n";
    assert_eq!(round_trip(src, "AIAgentsInstructions/a.md"), src);
}

#[test]
fn hand_written_layout_converges_in_one_rewrite() {
    // Unterminated region, no blank lines, defaults fence before the region: one canonical rewrite,
    // after which the file is a fixed point and nothing the reader saw is gone.
    let src = "---\nMDArtifact_Type: AIAgentsInstructions\n---\nnote\nvars:\n\n```yaml VKs\nVK-a: 1\n```\n%%MD:start%%\nhi <VK-a>";
    let once = round_trip(src, "AIAgentsInstructions/h.md");
    assert_eq!(
        once,
        "---\nMDArtifact_Type: AIAgentsInstructions\n---\n\nnote\n\n%%MD:start%%\nhi <VK-a>\n%%MD:end%%\n\nvars:\n```yaml VKs\nVK-a: '1'\n```\n"
    );
    assert_eq!(round_trip(&once, "AIAgentsInstructions/h.md"), once);
}

#[test]
fn index_body_and_paths_round_trip() {
    let src = "---
MDArtifact_Type: AIAgentsInstructions
MDArtifact_Index: true
paths:
  - agents
  - docs/agents
tags:
  - ai-config
---
# Harness

Run me to scaffold every agent.

1. [[claude/CLAUDE]]
2. [Codex](codex/AGENTS.md)
";
    assert_eq!(round_trip(src, "AIAgentsInstructions/i.md"), src);
    let m = DocumentMapper.model_of(&DocumentParser::new().parse(src, "AIAgentsInstructions/i.md"));
    assert_eq!(m.paths, ["agents", "docs/agents"]);
    assert_eq!(m.layout.payload, PayloadKind::Index);
}

#[test]
fn a_client_model_without_regions_gets_default_ones() {
    let m: ArtifactModel = serde_json::from_value(json!({"artifactType":"AIPrompt",
        "layout":{"payload":"flags"},"blocks":[{"code":"# Hi"}]}))
    .unwrap();
    assert_eq!(
        DocumentWriter::new().write(&m, MAX).unwrap(),
        "---\nMDArtifact_Type: AIPrompt\n---\n\n%%MD:start%%\n# Hi\n%%MD:end%%\n"
    );
}

#[test]
fn notes_holding_a_start_flag_are_refused() {
    let r = refused(json!({"artifactType":"AIPrompt","blocks":[{"code":"x"}],
        "layout":{"payload":"flags","regions":[{"name":"","notes":"%%MD:start%%"}]}}));
    assert_eq!(r.1, FieldReason::RoundTrip);
}

#[test]
fn payload_holding_an_end_flag_or_a_rule_line_is_refused() {
    for code in ["a\n%%MD:end%%\nb", "a\n***\nb"] {
        let r = refused(json!({"artifactType":"AIPrompt","blocks":[{"code":code}],
            "layout":{"payload":"flags"}}));
        assert_eq!(
            r,
            ("blocks/0/code".to_owned(), FieldReason::RoundTrip),
            "{code}"
        );
    }
}

#[test]
fn blocks_disagreeing_on_a_default_are_refused() {
    // The reader gives every region every default (§7.3), so two values for one name cannot be written.
    let blocks = json!([
        {"heading":"A","code":"<VK-a>","vars":[{"name":"VK-a","value":"1"}]},
        {"heading":"B","code":"<VK-a>","vars":[{"name":"VK-a","value":"2"}]}]);
    let r = refused(
        json!({"artifactType":"AIAgentsInstructions","layout":{"payload":"flags"},"blocks":blocks}),
    );
    assert_eq!(r.1, FieldReason::RoundTrip);
    // A per-block scope (D-124): each region carries its own value, so they are written.
    let m: ArtifactModel = serde_json::from_value(
        json!({"artifactType":"AIPrompt","layout":{"payload":"flags"},"blocks":blocks}),
    )
    .unwrap();
    assert!(DocumentWriter::new().write(&m, MAX).is_ok());
}

#[test]
fn layout_the_type_cannot_carry_is_refused() {
    // Index is for index notes only; flags are not a Variables shape; notes need flags.
    for v in [
        json!({"artifactType":"Snippet","layout":{"payload":"index"},"blocks":[{"code":"x"}]}),
        json!({"artifactType":"Variables","layout":{"payload":"flags"},"blocks":[]}),
        json!({"artifactType":"Snippet","layout":{"notes":"n"},"blocks":[{"code":"x"}]}),
    ] {
        assert_eq!(refused(v.clone()).1, FieldReason::RoundTrip, "{v}");
    }
}

const AGENTS_BLOCKS: &str = r#"{"artifactType":"AIAgentsInstructions","blocks":[
    {"heading":"A","code":"echo <VK-a>","language":"bash","vars":[{"name":"VK-a","value":"1"}]},
    {"heading":"B","code":"echo <VK-a>","language":"bash","vars":[{"name":"VK-a","value":"1"}]}]}"#;

#[test]
fn a_file_scope_note_with_blocks_gets_one_fence_after_the_last() {
    let m: ArtifactModel = serde_json::from_str(AGENTS_BLOCKS).unwrap();
    let out = DocumentWriter::new().write(&m, MAX).unwrap();
    assert_eq!(out.matches("yaml VKs").count(), 1, "{out}");
    assert!(
        out.trim_end().ends_with("```yaml VKs\nVK-a: '1'\n```"),
        "{out}"
    );
    assert_eq!(round_trip(&out, "AIAgentsInstructions/a.md"), out);
}

#[test]
fn the_guard_refuses_bytes_its_own_reader_refuses() {
    let m: ArtifactModel = serde_json::from_str(AGENTS_BLOCKS).unwrap();
    let good = DocumentWriter::new().write(&m, MAX).unwrap();
    let dup = format!("{good}\n```yaml VKs\nVK-a: '1'\n```\n");
    let e = mda_core::document::RoundTripGuard
        .check(&m, &dup)
        .unwrap_err();
    assert!(
        matches!(e, SerializeError::Field { ref field, reason: FieldReason::RoundTrip } if field == "vars"),
        "{e:?}"
    );
}
