//! The read role of every payload format (W7, T7.4r): the [`PayloadReader`] impls. The scanners
//! they share live in `fence` (code / vks fences), `sections` (`##` blocks) and `flags` (flag
//! regions).

pub mod fence;
pub mod flags;
pub mod sections;

use super::{
    FlaggedMarkdownPayload, IndexListPayload, LeetCodeSectionsPayload, MultiFencePayload,
    PayloadParts, PayloadReader, SingleFencePayload, VariableSetsPayload,
};
use crate::error::VarsError;
use crate::model::{Layout, ParsedBlock, ParsedVar, PayloadKind};
use crate::parse::fm_lines::strip;
use crate::parse::text::js_trim;
use crate::parse::tokens;
use crate::payload::scope::{DefaultsRefusal, ScopeText, ScopeUnit, VarScope};
use crate::payload::{DEFAULTS_INFO, PAYLOAD_LANG};
use crate::vks::VksValue;
use flags::scan_flags;
use std::collections::{HashMap, HashSet};

/// Overlay `defaults` onto the detected vars, keeping code order: a default with a matching name
/// supplies the value (last duplicate wins); every default with no match is appended, duplicates
/// included. A rejected `vks` body leaves the detected vars at `""` and returns the error.
pub(crate) fn overlay(
    detected: Vec<ParsedVar>,
    defaults: Result<Vec<ParsedVar>, VarsError>,
) -> (Vec<ParsedVar>, Option<VarsError>) {
    let defaults = match defaults {
        Ok(d) if !d.is_empty() => d,
        Ok(_) => return (detected, None),
        Err(e) => return (detected, Some(e)),
    };
    let by_name: HashMap<&str, &VksValue> = defaults
        .iter()
        .map(|d| (d.name.as_str(), &d.value))
        .collect();
    let mut merged: Vec<ParsedVar> = detected
        .iter()
        .map(|v| ParsedVar {
            name: v.name.clone(),
            value: by_name
                .get(v.name.as_str())
                .map_or_else(|| v.value.clone(), |&d| d.clone()),
        })
        .collect();
    let seen: HashSet<&str> = detected.iter().map(|v| v.name.as_str()).collect();
    let extras = defaults.iter().filter(|d| !seen.contains(d.name.as_str()));
    merged.extend(extras.cloned());
    (merged, None)
}

/// The classic fence payload: top-level vars are the file's defaults **only** (no token detection),
/// blocks are the `##` sections.
pub(crate) fn fenced(content: &str, scope: &dyn VarScope) -> PayloadParts {
    let (code, fence_lang) = fence::code_block(strip(content)).unwrap_or_default();
    let split = sections::split(strip(content));
    let bound = scope.bind(content, &split.text());
    let blocks = split.blocks(&bound, scope.per_block());
    let (vars, vars_error) = bound.file.map_or_else(|e| (vec![], Some(e)), |v| (v, None));
    PayloadParts {
        code,
        fence_lang,
        vars,
        blocks,
        vars_error,
        layout: Layout::default(),
    }
}

/// A flag-less file: the fenced payload, or, for an index note with no content fence, its body (the
/// member list). A `vks` fence is the defaults section, not content. Any other note with no fence
/// is a fenced payload with no blocks (`load_at` refuses it).
pub(crate) fn unflagged(content: &str, index: bool, scope: &dyn VarScope) -> PayloadParts {
    let fenced = fenced(content, scope);
    let has_content_fence =
        !fenced.code.is_empty() && fenced.fence_lang.as_deref() != Some(DEFAULTS_INFO);
    // An empty content fence is the written form of an empty body: a fenced payload, not a list.
    let empty_fence = fenced.code.is_empty()
        && fenced.fence_lang.as_deref() != Some(DEFAULTS_INFO)
        && fence::top_code_range(content).is_some();
    if has_content_fence || empty_fence || !index {
        return fenced;
    }
    let body = fence::strip_vars_section(strip(content));
    let body = js_trim(&body);
    if body.is_empty() {
        return fenced;
    }
    let (vars, vars_error) = overlay(tokens::detect_vars(body), fence::parse_vars(content));
    PayloadParts {
        code: body.to_owned(),
        fence_lang: Some(PAYLOAD_LANG.into()),
        vars,
        blocks: vec![],
        vars_error,
        layout: Layout {
            payload: PayloadKind::Index,
            ..Layout::default()
        },
    }
}

/// A flag-delimited payload: region content is the artifact, verbatim. One region is a single-block
/// file; two or more become blocks. Vars are detected per region and overlaid with the file's
/// defaults; a defaults error goes on the artifact only (blocks keep `""` defaults, no error).
pub(crate) fn flagged(content: &str, scope: &dyn VarScope) -> PayloadParts {
    let scan = scan_flags(strip(content));
    let regions = &scan.regions;
    let text = flag_text(&scan);
    let bound = scope.bind(content, &text);
    let multi = regions.len() > 1;
    let (code, vars, vars_error) = match regions.first() {
        // Several blocks of a per-block scope: the blocks carry their own defaults (D-125).
        Some(first) if multi && scope.per_block() => (first.content.clone(), vec![], None),
        Some(first) => {
            let (vars, err) = overlay(tokens::detect_vars(&first.content), bound.file.clone());
            (first.content.clone(), vars, err)
        }
        None => (String::new(), vec![], None),
    };
    let blocks = if multi {
        regions
            .iter()
            .zip(&bound.units)
            .map(|(r, defaults)| {
                let (vars, err) = overlay(tokens::detect_vars(&r.content), defaults.clone());
                ParsedBlock {
                    heading: r.name.clone(),
                    description: String::new(),
                    code: r.content.clone(),
                    fence_lang: Some(PAYLOAD_LANG.into()),
                    vars,
                    vars_error: err.filter(|_| scope.per_block()),
                }
            })
            .collect()
    } else {
        vec![]
    };
    PayloadParts {
        code,
        fence_lang: Some(PAYLOAD_LANG.into()),
        vars,
        blocks,
        vars_error,
        layout: Layout {
            payload: PayloadKind::Flags,
            regions: scan.layouts,
            notes: scan.notes,
        },
    }
}

/// The units of a flagged note: each region with the gap after it; the text before the first
/// region is the lead.
fn flag_text(scan: &flags::FlagScan) -> ScopeText<'_> {
    let gaps = scan.gaps.iter().skip(1);
    ScopeText {
        lead: scan.gaps.first().map_or("", String::as_str),
        units: gaps
            .take(scan.regions.len())
            .map(|g| ScopeUnit {
                gap: g,
                own_defaults: false,
                section: false,
            })
            .collect(),
    }
}

/// The defaults refusal of a note's payload (W9, D-122, D-130): the scope's verdict over the
/// units of `layout`, or the index rule (one fence on the member list).
pub(crate) fn defaults_refusal(
    content: &str,
    layout: PayloadKind,
    scope: &dyn VarScope,
) -> Option<DefaultsRefusal> {
    let body = strip(content);
    match layout {
        PayloadKind::Flags => scope.refusal(&flag_text(&scan_flags(body))),
        PayloadKind::Index => {
            let n = fence::fences(body)
                .filter(|f| f.info == DEFAULTS_INFO)
                .count();
            (n > 1).then_some(DefaultsRefusal::Duplicate)
        }
        PayloadKind::Fence => scope.refusal(&sections::split(body).text()),
    }
}

/// The payload `layout` names: the one dispatch a format without a layout of its own shares.
fn by_layout(content: &str, layout: PayloadKind, scope: &dyn VarScope) -> PayloadParts {
    match layout {
        PayloadKind::Flags => flagged(content, scope),
        PayloadKind::Index => unflagged(content, true, scope),
        PayloadKind::Fence => fenced(content, scope),
    }
}

impl PayloadReader for SingleFencePayload {
    fn read(&self, content: &str, _layout: PayloadKind, scope: &dyn VarScope) -> PayloadParts {
        fenced(content, scope)
    }
}

impl PayloadReader for MultiFencePayload {
    fn read(&self, content: &str, _layout: PayloadKind, scope: &dyn VarScope) -> PayloadParts {
        fenced(content, scope)
    }
}

impl PayloadReader for FlaggedMarkdownPayload {
    fn read(&self, content: &str, _layout: PayloadKind, scope: &dyn VarScope) -> PayloadParts {
        flagged(content, scope)
    }
}

impl PayloadReader for VariableSetsPayload {
    fn read(&self, content: &str, layout: PayloadKind, scope: &dyn VarScope) -> PayloadParts {
        by_layout(content, layout, scope)
    }
}

impl PayloadReader for IndexListPayload {
    fn read(&self, content: &str, _layout: PayloadKind, scope: &dyn VarScope) -> PayloadParts {
        unflagged(content, true, scope)
    }
}

impl PayloadReader for LeetCodeSectionsPayload {
    fn read(&self, content: &str, layout: PayloadKind, scope: &dyn VarScope) -> PayloadParts {
        by_layout(content, layout, scope)
    }
}

#[cfg(test)]
mod tests {
    use crate::kinds::KindRegistry;
    use crate::model::PayloadKind;
    use serde_json::Value;

    /// Every `conformance/parse` case: the kind's format reads the literal expected payload.
    #[test]
    fn every_parse_case_reads_through_its_kinds_format() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance");
        let manifest: toml::Table =
            toml::from_str(&std::fs::read_to_string(root.join("manifest.toml")).unwrap()).unwrap();
        let mut n = 0;
        for c in manifest["cases"].as_array().unwrap() {
            if c["kind"].as_str() != Some("parse") {
                continue;
            }
            let id = c["id"].as_str().unwrap();
            let bytes = std::fs::read(root.join(c["input"].as_str().unwrap())).unwrap();
            let content = crate::parse::decode(&bytes);
            let want: Value = serde_json::from_str(
                &std::fs::read_to_string(root.join(c["expected"].as_str().unwrap())).unwrap(),
            )
            .unwrap();
            let t = want["frontmatter"]["artifactType"].clone();
            let t: crate::registry::ArtifactType = serde_json::from_value(t).unwrap();
            let layout: PayloadKind = want.get("layout").map_or(PayloadKind::Fence, |l| {
                serde_json::from_value(l["payload"].clone()).unwrap_or_default()
            });
            let content = crate::document::head::Head::of(&content, t).payload_view(&content);
            let got = KindRegistry::of(t).payload(layout).read(
                &content,
                layout,
                KindRegistry::of(t).var_scope(),
            );
            assert_eq!(got.code, want["code"], "{id}: code");
            assert_eq!(
                serde_json::to_value(&got.blocks).unwrap(),
                want["blocks"],
                "{id}: blocks"
            );
            assert_eq!(
                serde_json::to_value(&got.vars).unwrap(),
                want["vars"],
                "{id}: vars"
            );
            assert_eq!(
                got.fence_lang.as_deref(),
                want["frontmatter"]["language"].as_str(),
                "{id}: language"
            );
            assert_eq!(
                serde_json::to_value(&got.vars_error).unwrap(),
                want.get("varsError").cloned().unwrap_or(Value::Null),
                "{id}: varsError"
            );
            let l = serde_json::to_value(&got.layout).unwrap();
            assert_eq!(
                (!got.layout.is_default()).then_some(&l),
                want.get("layout"),
                "{id}: layout"
            );
            n += 1;
        }
        assert!(n > 100, "ran {n} cases");
    }

    use super::*;
    use crate::document::DocumentParser;
    use crate::error::{VKS_SYNTAX, VarsError};
    use crate::payload::scope::FILE_SCOPE;

    #[test]
    fn index_note_reads_as_the_index_layout_with_its_members() {
        let c = "---\nMDArtifact_Type: Template\nMDArtifact_Index: true\n---\n# I\n\n> [!note]\n1. [[a]]\n2. [[b]]\n";
        let a = DocumentParser::new().parse(c, "Templates/i.md");
        assert_eq!(a.layout.payload, PayloadKind::Index);
        assert_eq!(a.code, "> [!note]\n1. [[a]]\n2. [[b]]");
        let plain = "---\nMDArtifact_Type: Template\n---\nprose\n";
        let a = DocumentParser::new().parse(plain, "Templates/p.md");
        assert!(a.layout.payload.is_fence() && a.code.is_empty() && a.blocks.is_empty());
    }

    #[test]
    fn index_note_with_an_empty_tagged_fence_is_a_fenced_empty_body() {
        let c = "---\nMDArtifact_Type: Template\nMDArtifact_Index: true\n---\n\n```markdown\n```\n";
        let a = DocumentParser::new().parse(c, "Templates/i.md");
        assert!(a.layout.payload.is_fence() && a.code.is_empty() && a.blocks.is_empty());
    }

    fn regions(rs: &[(&str, &str)]) -> String {
        rs.iter()
            .map(|(n, c)| format!("{}\n{c}\n{}\n", flags::start_flag(n), flags::END_FLAG))
            .collect()
    }

    #[test]
    fn one_flagged_region_is_a_single_block_file() {
        let p = flagged(&regions(&[("r", "Hi <VK-a>")]), &FILE_SCOPE);
        assert_eq!(p.code, "Hi <VK-a>");
        assert_eq!(p.fence_lang.as_deref(), Some("markdown"));
        assert!(p.blocks.is_empty());
        assert_eq!(p.vars, vec![ParsedVar::text("VK-a", "")]);
    }

    #[test]
    fn two_flagged_regions_become_blocks_with_file_defaults_overlaid() {
        let content = format!(
            "```yaml VKs\nVK-a: 1\nVK-b: 2\n```\n{}",
            regions(&[("one", "x <VK-a>"), ("two", "y <VK-c>")])
        );
        let p = flagged(&content, &FILE_SCOPE);
        assert_eq!(p.blocks.len(), 2);
        assert_eq!(p.blocks[0].heading, "one");
        assert_eq!(p.blocks[1].fence_lang.as_deref(), Some("markdown"));
        assert_eq!(
            p.blocks[0].vars,
            vec![ParsedVar::text("VK-a", "1"), ParsedVar::text("VK-b", "2")]
        );
        assert_eq!(
            p.blocks[1].vars,
            vec![
                ParsedVar::text("VK-c", ""),
                ParsedVar::text("VK-a", "1"),
                ParsedVar::text("VK-b", "2")
            ]
        );
        assert_eq!(p.code, "x <VK-a>");
    }

    #[test]
    fn overlay_error_keeps_detected_vars_and_returns_the_error() {
        let detected = vec![ParsedVar::text("VK-a", "")];
        let err = VarsError::new(VKS_SYNTAX, 2);
        let (vars, e) = overlay(detected.clone(), Err(err.clone()));
        assert_eq!(vars, detected);
        assert_eq!(e, Some(err));
    }

    #[test]
    fn overlay_last_duplicate_wins_and_unmatched_extras_repeat() {
        let t = ParsedVar::text;
        let d = vec![
            t("VK-a", "1"),
            t("VK-a", "2"),
            t("VK-z", "9"),
            t("VK-z", "8"),
        ];
        let (vars, e) = overlay(vec![t("VK-a", "")], Ok(d));
        assert_eq!(vars, vec![t("VK-a", "2"), t("VK-z", "9"), t("VK-z", "8")]);
        assert_eq!(e, None);
    }
}
