//! Port of `artifact-serializer.test.ts` (Group A direct emit, Group B round trips, YAML safety,
//! empty sub-set), `agent-serialize.test.ts`, plus the W-11 round-trip guard.
//! Cases with vars assert against `emit_body` (the one vks writer); byte goldens are conformance.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)] // reason: assertion helpers outside #[test] fns; a panic is the failure signal

mod common;

use mda_core::document::DocumentParser;
use mda_core::document::{DocumentMapper, DocumentWriter, SerializeError};
use mda_core::error::FieldReason;
use mda_core::kinds::KindRegistry;
use mda_core::model::{ArtifactModel, ParsedArtifact};
use mda_core::registry::ArtifactType;
use mda_core::vks::emit_body;
use serde_json::{Value, json};

const MAX: usize = 1 << 20;

fn model(v: Value) -> ArtifactModel {
    serde_json::from_value(v).unwrap()
}

fn ser(v: Value) -> String {
    DocumentWriter::new().write(&model(v), MAX).unwrap()
}

fn refused(v: Value) -> (String, FieldReason) {
    match DocumentWriter::new().write(&model(v), MAX) {
        Err(SerializeError::Field { field, reason }) => (field, reason),
        other => panic!("expected Field, got {other:?}"),
    }
}

fn body(m: &ArtifactModel, block: usize) -> String {
    emit_body(&m.blocks[block].vars).unwrap()
}

fn j(lines: &[&str]) -> String {
    lines.join("\n")
}

// ── Group A ──────────────────────────────────────────────────────────────────

#[test]
fn snippet_minimal_is_byte_exact() {
    let out = ser(json!({"artifactType":"Snippet","title":"Minimal Snippet",
        "description":"Smallest valid snippet.",
        "blocks":[{"language":"javascript","code":"console.log('hello');"}]}));
    assert_eq!(
        out,
        j(&[
            "---",
            "MDArtifact_Type: Snippet",
            "---",
            "# Minimal Snippet",
            "Smallest valid snippet.",
            "",
            "```javascript",
            "console.log('hello');",
            "```",
            ""
        ])
    );
}

#[test]
fn snippet_plain_text_omits_language_and_emits_a_bare_fence() {
    let out = ser(
        json!({"artifactType":"Snippet","title":"Plain Text Snippet",
        "description":"Plain text with no language field and a bare code fence.",
        "blocks":[{"code":"Some plain text content.\nNo language highlight."}]}),
    );
    assert_eq!(
        out,
        j(&[
            "---",
            "MDArtifact_Type: Snippet",
            "---",
            "# Plain Text Snippet",
            "Plain text with no language field and a bare code fence.",
            "",
            "```",
            "Some plain text content.",
            "No language highlight.",
            "```",
            ""
        ])
    );
}

#[test]
fn quoted_default_emits_tags_and_a_vars_fence() {
    let m = model(
        json!({"artifactType":"Snippet","title":"Quoted Default Snippet",
        "description":"Tests verbatim default preservation with quoted strings.",
        "tags":["ui","state"],
        "blocks":[{"language":"javascript","code":"element.className = <VK-x>;",
            "vars":[{"name":"VK-x","value":"\"active\""}]}]}),
    );
    let want = format!(
        "{}\n```yaml VKs\n{}```\n",
        j(&[
            "---",
            "MDArtifact_Type: Snippet",
            "tags:",
            "  - ui",
            "  - state",
            "---",
            "# Quoted Default Snippet",
            "Tests verbatim default preservation with quoted strings.",
            "",
            "```javascript",
            "element.className = <VK-x>;",
            "```",
            "",
            "vars:"
        ]),
        body(&m, 0)
    );
    assert_eq!(DocumentWriter::new().write(&m, MAX).unwrap(), want);
}

#[test]
fn command_locked_language_is_bash_regardless_of_the_block() {
    let m = model(json!({"artifactType":"Command","title":"Deploy Command",
        "description":"Deploy to a named environment and region.","tags":["deploy"],
        "blocks":[{"language":"","code":"./deploy.sh <VK-env> <VK-region>",
            "vars":[{"name":"VK-env","value":"staging"},{"name":"VK-region","value":"us-east-1"}]}]}));
    let want = format!(
        "{}\n```yaml VKs\n{}```\n",
        j(&[
            "---",
            "MDArtifact_Type: Command",
            "tags:",
            "  - deploy",
            "---",
            "# Deploy Command",
            "Deploy to a named environment and region.",
            "",
            "```bash",
            "./deploy.sh <VK-env> <VK-region>",
            "```",
            "",
            "vars:"
        ]),
        body(&m, 0)
    );
    assert_eq!(DocumentWriter::new().write(&m, MAX).unwrap(), want);
}

#[test]
fn multi_block_has_no_top_level_language_or_fence() {
    let m = model(json!({"artifactType":"Snippet","title":"API URLs",
        "description":"Development and production API base URLs.","tags":["api","urls"],
        "blocks":[
          {"heading":"Development","description":"Local development server URL.","language":"javascript",
           "code":"const baseUrl = 'http://localhost:<VK-PORT>';","vars":[{"name":"VK-PORT","value":"3000"}]},
          {"heading":"Production","description":"Production API base URL.","language":"javascript",
           "code":"const baseUrl = 'https://api.<VK-DOMAIN>';","vars":[{"name":"VK-DOMAIN","value":"example.com"}]}]}));
    let head = j(&[
        "---",
        "MDArtifact_Type: Snippet",
        "tags:",
        "  - api",
        "  - urls",
        "---",
        "# API URLs",
        "Development and production API base URLs.",
        "",
        "## Development",
        "Local development server URL.",
        "",
        "```javascript",
        "const baseUrl = 'http://localhost:<VK-PORT>';",
        "```",
        "",
        "vars:",
        "```yaml VKs",
        "",
    ]);
    let mid = format!(
        "{}```\n\n## Production\nProduction API base URL.\n\n```javascript\nconst baseUrl = 'https://api.<VK-DOMAIN>';\n```\n\nvars:\n```yaml VKs\n",
        body(&m, 0)
    );
    let want = format!("{head}{mid}{}```\n", body(&m, 1));
    assert_eq!(DocumentWriter::new().write(&m, MAX).unwrap(), want);
}

#[test]
fn orphan_default_is_emitted() {
    let m = model(
        json!({"artifactType":"Snippet","title":"Orphan Default Snippet",
        "blocks":[{"language":"javascript","code":"console.log('no tokens here');",
            "vars":[{"name":"VK-extra","value":"hello"}]}]}),
    );
    let out = DocumentWriter::new().write(&m, MAX).unwrap();
    assert!(out.ends_with(&format!("```\n\nvars:\n```yaml VKs\n{}```\n", body(&m, 0))));
}

#[test]
fn blank_scalar_emits_no_line() {
    let m = model(json!({"artifactType":"Snippet","title":"","description":"",
        "blocks":[{"heading":"","description":"","language":"javascript","code":"x","vars":[]}]}));
    let out = DocumentWriter::new().write(&m, MAX).unwrap();
    assert!(
        !out.contains("# ") && !out.contains("title:") && !out.contains("description:"),
        "{out}"
    );
}

#[test]
fn key_order_is_pinned() {
    let keys: Vec<&str> = KindRegistry::of(ArtifactType::Template)
        .props()
        .keys()
        .iter()
        .map(|k| k.disk)
        .collect();
    assert_eq!(
        keys,
        [
            "MDArtifact_Type",
            "MDArtifact_SugDir",
            "Template_Extension",
            "Template_FileName",
            "MDArtifact_Index",
            "paths",
            "tags"
        ]
    );
}

#[test]
fn hostile_frontmatter_many_keys_last_duplicate_wins() {
    use std::fmt::Write;
    let mut fm = String::from("---\nMDArtifact_Type: Snippet\ntags:\n  - a\ntags: [x]\n");
    for i in 0..10_000 {
        let _ = writeln!(fm, "unknown{}: v", i % 5000);
    }
    fm.push_str("title: ignored\n---\n# first\n\n```js\nx\n```\n");
    assert!(fm.len() < 1 << 20);
    let p = DocumentParser::new().parse(&fm, "Snippets/h.md");
    // `title:` in the frontmatter is an unknown key now; the H1 is the title (D-55).
    assert_eq!(p.frontmatter.title.as_deref(), Some("first"));
    assert_eq!(p.frontmatter.tags.as_deref(), Some(&["x".to_owned()][..]));
}

// ── Group B ──────────────────────────────────────────────────────────────────

const MINIMAL: &str = "---\nMDArtifact_Type: Snippet\n---\n# Minimal Snippet\nSmallest valid snippet.\n\n<!-- c -->\n\n```javascript\nconsole.log('hello');\n```\n";
const QUOTED: &str = "---\nMDArtifact_Type: Snippet\ntags: [ui, state]\n---\n# Q\n\n```javascript\nelement.className = <VK-x>;\n```\n\nvars:\n```yaml VKs\nVK-x: '\"active\"'\n```\n";
const PLAIN: &str = "---\nMDArtifact_Type: Snippet\n---\n# P\n\n```\nSome plain text content.\nNo language highlight.\n```\n";
const COMMAND: &str = "---\nMDArtifact_Type: Command\ntags: [deploy]\n---\n# Deploy Command\n\n```\n./deploy.sh <VK-env> <VK-region>\n```\n\nvars:\n```yaml VKs\nVK-env: staging\nVK-region: us-east-1\n```\n";
const MULTI: &str = "---\nMDArtifact_Type: Snippet\ntags: [api, urls]\n---\n# API URLs\n\n## Development\nLocal development server URL.\n\n```javascript\nconst baseUrl = 'http://localhost:<VK-PORT>';\n```\n\n### VKs:\n\n```yaml VKs\nVK-PORT: 3000\n```\n\n## Production\nProduction API base URL.\n\n```javascript\nconst baseUrl = 'https://api.<VK-DOMAIN>';\n```\n\n### VKs:\n\n```yaml VKs\nVK-DOMAIN: example.com\n```\n";
const ORPHAN: &str = "---\nMDArtifact_Type: Snippet\n---\n# O\n\n```javascript\nconsole.log('no tokens here');\n```\n\nvars:\n```yaml VKs\nVK-extra: hello\n```\n";

fn round_trip(src: &str, path: &str) -> (ParsedArtifact, ParsedArtifact, String) {
    let p1 = DocumentParser::new().parse(src, path);
    let out = DocumentWriter::new()
        .write(&DocumentMapper.model_of(&p1), MAX)
        .unwrap();
    (p1, DocumentParser::new().parse(&out, path), out)
}

#[test]
fn fixtures_round_trip_to_an_equal_parse() {
    for (src, path) in [
        (MINIMAL, "Snippets/a.md"),
        (QUOTED, "Snippets/a.md"),
        (PLAIN, "Snippets/a.md"),
        (MULTI, "Snippets/a.md"),
        (ORPHAN, "Snippets/a.md"),
    ] {
        let (p1, p2, _) = round_trip(src, path);
        assert_eq!(p2, p1, "{src}");
    }
}

#[test]
fn command_normalises_to_bash_and_is_idempotent() {
    let (p1, p2, out) = round_trip(COMMAND, "Commands/c.md");
    assert_eq!(p2.frontmatter.language.as_deref(), Some("bash"));
    assert_eq!(p2.code, p1.code);
    assert_eq!(p2.vars, p1.vars);
    assert_eq!(
        DocumentWriter::new()
            .write(&DocumentMapper.model_of(&p2), MAX)
            .unwrap(),
        out
    );
}

// ── YAML safety, sub-sets, agents ────────────────────────────────────────────

fn fm_of(v: Value, path: &str) -> ParsedArtifact {
    DocumentParser::new().parse(&ser(v), path)
}

// A title or description line break is refused, never collapsed (W7, D-76).
#[test]
fn newlines_in_title_and_description_are_refused() {
    let (f, r) = refused(
        json!({"artifactType":"Snippet","title":"Foo\nBar","description":"Line1","blocks":[{"code":"x"}]}),
    );
    assert_eq!((f.as_str(), r), ("title", FieldReason::RoundTrip));
    // Several lines are a description; a blank line inside it would end it early.
    let p = fm_of(
        json!({"artifactType":"Snippet","title":"Foo","description":"Line1\nLine2","blocks":[{"code":"x"}]}),
        "Snippets/p.md",
    );
    assert_eq!(p.frontmatter.description.as_deref(), Some("Line1\nLine2"));
    let (f, _) = refused(
        json!({"artifactType":"Snippet","title":"Foo","description":"Line1\n\nLine2","blocks":[{"code":"x"}]}),
    );
    assert_eq!(f, "description");
}

#[test]
fn crlf_and_cr_in_title_are_refused() {
    let (f, r) = refused(
        json!({"artifactType":"Snippet","title":"A\r\nB\rC","description":"X","blocks":[{"code":"x"}]}),
    );
    assert_eq!((f.as_str(), r), ("title", FieldReason::RoundTrip));
}

// Each way a description could end early or change the parse is refused as `description`.
#[test]
fn description_lines_that_would_change_the_parse_are_refused() {
    for d in [
        "a\n",
        "#h",
        "a\n## B",
        "> q",
        "- i",
        "---",
        "```sh\nx",
        "  ```",
        "%%MD:start%%",
        "%%MD:end%%",
        "a\r\nb",
        "   ",
    ] {
        let (f, _) = refused(
            json!({"artifactType":"Snippet","title":"T","description":d,"blocks":[{"code":"x"}]}),
        );
        assert_eq!(f, "description", "{d:?}");
    }
}

#[test]
fn a_description_without_a_title_is_refused() {
    let (f, r) =
        refused(json!({"artifactType":"Snippet","description":"d","blocks":[{"code":"x"}]}));
    assert_eq!((f.as_str(), r), ("description", FieldReason::RoundTrip));
}

#[test]
fn a_title_with_a_control_character_is_refused() {
    for t in ["a\tb", "a\u{7f}", "a\u{85}", "a\u{0}"] {
        let (f, _) = refused(json!({"artifactType":"Snippet","title":t,"blocks":[{"code":"x"}]}));
        assert_eq!(f, "title", "{t:?}");
    }
}

// An empty title writes today's bytes: frontmatter, blank line, payload (D-76).
#[test]
fn empty_title_writes_no_head() {
    let out = ser(json!({"artifactType":"Snippet","blocks":[{"language":"sh","code":"x"}]}));
    assert_eq!(out, "---\nMDArtifact_Type: Snippet\n---\n\n```sh\nx\n```\n");
}

#[test]
fn empty_default_is_not_emitted() {
    let out = ser(json!({"artifactType":"Snippet","title":"T",
        "blocks":[{"code":"<VK-host>","vars":[{"name":"VK-host","value":""}]}]}));
    assert!(!out.contains("vks"));
}

#[test]
fn empty_sub_set_survives_the_round_trip() {
    let out = ser(json!({"artifactType":"Variables","title":"Dev","blocks":[
        {"heading":"Alpha","vars":[{"name":"VK-a","value":"1"}]},
        {"heading":"Fresh"}]}));
    let p = DocumentParser::new().parse(&out, "Variables/dev.md");
    let heads: Vec<_> = p.blocks.iter().map(|b| b.heading.as_str()).collect();
    assert_eq!(heads, ["Alpha", "Fresh"]);
    assert!(p.blocks[1].vars.is_empty());
}

#[test]
fn one_headed_variables_block_keeps_its_heading_and_flat_stays_flat() {
    let out = ser(
        json!({"artifactType":"Variables","blocks":[{"heading":"Only","vars":[{"name":"VK-a","value":"1"}]}]}),
    );
    assert_eq!(
        DocumentParser::new()
            .parse(&out, "Variables/v.md")
            .blocks
            .len(),
        1
    );
    let flat =
        ser(json!({"artifactType":"Variables","blocks":[{"vars":[{"name":"VK-a","value":"1"}]}]}));
    let p = DocumentParser::new().parse(&flat, "Variables/v.md");
    assert!(p.blocks.is_empty());
    assert_eq!(p.vars.len(), 1);
    assert_eq!(
        ser(json!({"artifactType":"Variables"})),
        "---\nMDArtifact_Type: Variables\n---\n"
    );
}

fn agent(over: Value) -> Value {
    let mut v = json!({"artifactType":"AIAgentsInstructions","title":"Code reviewer","provider":"Claude",
        "model":"Opus","version":"4.8","blocks":[{"language":"plaintext","code":"review it"}]});
    for (k, x) in over.as_object().unwrap() {
        v[k] = x.clone();
    }
    v
}

#[test]
fn agent_keys_in_d3_order() {
    let md = ser(agent(json!({"tags":["review"]})));
    let at = |k: &str| md.find(k).unwrap();
    assert!(
        md.contains("AIAgentsIns_Provider: Claude\n")
            && md.contains("AIAgentsIns_Model: Opus\n")
            && md.contains("AIAgentsIns_Version: 4.8\n")
    );
    assert!(
        at("AIAgentsIns_Provider:") < at("AIAgentsIns_Model:")
            && at("AIAgentsIns_Model:") < at("AIAgentsIns_Version:")
            && at("AIAgentsIns_Version:") < at("tags:")
    );
}

#[test]
fn empty_agent_keys_are_omitted() {
    let md = ser(agent(json!({"provider":"","model":"","version":""})));
    assert!(
        !md.contains("AIAgentsIns_Provider:")
            && !md.contains("AIAgentsIns_Model:")
            && !md.contains("AIAgentsIns_Version:")
    );
}

#[test]
fn newline_injection_in_provider_cannot_override_the_type() {
    let md = ser(agent(json!({"provider":"x\nMDArtifact_Type: Command"})));
    let p = DocumentParser::new().parse(&md, "AIAgentsInstructions/x.md");
    assert_eq!(p.frontmatter.artifact_type.as_str(), "AIAgentsInstructions");
    assert!(!md.contains("\nMDArtifact_Type: Command"));
}

#[test]
fn a_field_of_another_kind_is_refused_not_dropped() {
    for (field, v) in [
        ("extension", "md"),
        ("env", "e"),
        ("outputFileName", "o.txt"),
    ] {
        let m = model(agent(json!({ field: v })));
        match DocumentWriter::new().write(&m, MAX) {
            Err(SerializeError::Field { field: f, reason }) => {
                assert_eq!((f.as_str(), reason), (field, FieldReason::RoundTrip));
            }
            other => panic!("{field}: {other:?}"),
        }
    }
}

#[test]
fn all_ten_frontmatter_strings_round_trip() {
    let m = model(agent(
        json!({"description":"d","target":"AGENTS.md","tags":["a"]}),
    ));
    let out = DocumentWriter::new().write(&m, MAX).unwrap();
    assert_eq!(
        DocumentMapper.model_of(&DocumentParser::new().parse(&out, "AIAgentsInstructions/x.md")),
        m
    );
}

// ── The guard ────────────────────────────────────────────────────────────────

#[test]
fn code_with_a_fence_run_is_written_inside_a_longer_fence() {
    let out = ser(json!({"artifactType":"Snippet","blocks":[{"code":"a```b"}]}));
    assert!(out.ends_with("\n````\na```b\n````\n"), "{out:?}");
}

#[test]
fn tags_are_a_block_list_so_a_comma_survives() {
    // W7c: Obsidian's block-list style; the old inline `[a, b]` split `a,b` in two.
    let out = ser(json!({"artifactType":"Snippet","tags":["a,b","c"],"blocks":[{"code":"x"}]}));
    assert!(
        out.starts_with("---\nMDArtifact_Type: Snippet\ntags:\n  - a,b\n  - c\n---\n"),
        "{out}"
    );
}

#[test]
fn quoted_tag_is_refused() {
    // A block-list item loses one pair of surrounding quotes on read, so it cannot round-trip.
    let r = refused(json!({"artifactType":"Snippet","tags":["'a'"],"blocks":[{"code":"x"}]}));
    assert_eq!(r, ("tags".into(), FieldReason::RoundTrip));
}

#[test]
fn heading_line_in_multi_block_code_is_fenced_code() {
    // D-80: a `## ` line inside a fence is code, so the guard's re-parse still sees two blocks.
    let out = ser(json!({"artifactType":"Snippet","blocks":[
        {"heading":"A","code":"x\n## x\ny"},{"heading":"B","code":"z"}]}));
    assert!(out.contains("```\nx\n## x\ny\n```\n"), "{out:?}");
}

#[test]
fn empty_heading_in_a_two_block_snippet_is_refused() {
    let r = refused(json!({"artifactType":"Snippet","blocks":[
        {"heading":"A","code":"x"},{"heading":"","code":"z"}]}));
    assert_eq!(r, ("blocks".into(), FieldReason::RoundTrip));
}

#[test]
fn template_with_two_blocks_is_multi_block() {
    let r = refused(json!({"artifactType":"Template","blocks":[
        {"heading":"A","code":"x"},{"heading":"B","code":"z"}]}));
    assert_eq!(r, ("blocks".into(), FieldReason::MultiBlock));
}

#[test]
fn output_over_the_limit_is_too_large() {
    let m = model(json!({"artifactType":"Snippet","blocks":[{"code":"x"}]}));
    assert!(
        matches!(DocumentWriter::new().write(&m, 10), Err(SerializeError::TooLarge { size }) if size > 10)
    );
}

#[test]
fn model_var_order_does_not_matter_and_locked_language_is_normalised() {
    let ok = DocumentWriter::new().write(
        &model(json!({"artifactType":"Snippet","blocks":[
            {"heading":"A","code":"<VK-a> <VK-b>","vars":[{"name":"VK-b","value":"2"},{"name":"VK-a","value":"1"}]},
            {"heading":"B","code":"z"}]})),
        MAX,
    );
    assert!(ok.is_ok(), "{ok:?}");
    let out = ser(json!({"artifactType":"Command","blocks":[{"language":"sh","code":"ls"}]}));
    assert!(!out.contains("language:") && out.contains("```bash\n"));
}

#[test]
fn fuzzed_strings_never_panic() {
    for s in common::fuzz_strings(0x5E71, 2_000, 30) {
        for v in [
            json!({"artifactType":"Snippet","title":s,"blocks":[{"code":s}]}),
            json!({"artifactType":"Snippet","blocks":[{"heading":s,"code":"x"},{"heading":"b","description":s,"code":"y"}]}),
            json!({"artifactType":"Variables","blocks":[{"heading":s}]}),
        ] {
            let _ = DocumentWriter::new().write(&model(v), MAX);
        }
    }
}

#[test]
fn variables_block_language_is_normalised_away() {
    let out = DocumentWriter::new().write(
        &model(
            json!({"artifactType":"Variables","blocks":[{"language":"x","vars":[{"name":"VK-a","value":"1"}]}]}),
        ),
        MAX,
    );
    assert!(out.is_ok(), "{out:?}");
}

#[test]
fn a_block_language_equal_to_the_defaults_info_is_refused() {
    // A `## X` block whose only fence is `yaml VKs` reads with that language; written back it would
    // be a top-level defaults fence, i.e. no payload on re-read.
    for blocks in [
        json!([{"language":"yaml VKs","code":"VK-a: x"}]),
        json!([{"heading":"A","language":"yaml VKs","code":"x"},{"heading":"B","code":"y"}]),
    ] {
        let r = refused(json!({"artifactType":"AIAgentsInstructions","blocks":blocks}));
        assert_eq!(r, ("language".into(), FieldReason::RoundTrip));
    }
}
