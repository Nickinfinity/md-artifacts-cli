//! `KindRegistry`: the one table of kinds.

use crate::kinds::agents::AIAgentsInstructionsKind;
use crate::kinds::command::CommandKind;
use crate::kinds::leetcode::LeetCodeKind;
use crate::kinds::prompt::AIPromptKind;
use crate::kinds::snippet::SnippetKind;
use crate::kinds::template::TemplateKind;
use crate::kinds::variables::VariablesKind;
use crate::kinds::{ArtifactKind, KindDescriptor};
use crate::registry::ArtifactType;

/// Every kind, in today's order (Snippet, AIAgents, Command, Template, Variables, AIPrompt,
/// LeetCode). Pattern: Registry (immutable static; Flyweight kinds).
///
/// # Examples
///
/// ```
/// let _all = mda_core::kinds::KindRegistry::all();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct KindRegistry;

impl KindRegistry {
    /// Every kind, in order.
    pub fn all() -> &'static [&'static dyn ArtifactKind] {
        &KINDS
    }

    /// Every kind's descriptor, in order.
    ///
    /// # Examples
    ///
    /// ```
    /// let first = mda_core::kinds::KindRegistry::descriptors().next();
    /// assert_eq!(first.map(|d| d.dir), Some(mda_core::names::DIR_SNIPPETS));
    /// ```
    pub fn descriptors() -> impl Iterator<Item = &'static KindDescriptor> {
        KINDS.iter().map(|k| k.descriptor())
    }

    /// The kind of `t`: the one exhaustive match, so a new type fails to compile until it has one.
    pub fn of(t: ArtifactType) -> &'static dyn ArtifactKind {
        match t {
            ArtifactType::Snippet => &SnippetKind,
            ArtifactType::AIAgentsInstructions => &AIAgentsInstructionsKind,
            ArtifactType::Command => &CommandKind,
            ArtifactType::Template => &TemplateKind,
            ArtifactType::Variables => &VariablesKind,
            ArtifactType::AIPrompt => &AIPromptKind,
            ArtifactType::LeetCode => &LeetCodeKind,
        }
    }
}

static KINDS: [&'static dyn ArtifactKind; 7] = [
    &SnippetKind,
    &AIAgentsInstructionsKind,
    &CommandKind,
    &TemplateKind,
    &VariablesKind,
    &AIPromptKind,
    &LeetCodeKind,
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::names;

    /// `serde_json::to_string(&TYPES)` captured before T5.1 (wire bytes of `initialize.types`).
    const GOLDEN: &str = r#"[{"type":"Snippet","dir":"Snippets","contexts":["editor"],"defaultEnabled":true,"writesFile":false,"multiBlock":true,"language":{"mode":"free","default":""},"kind":"fragment","prefix":"Snippet"},{"type":"AIAgentsInstructions","dir":"AIAgentsInstructions","contexts":["explorer"],"defaultEnabled":true,"writesFile":true,"outputNameKey":"target","multiBlock":true,"language":{"mode":"free","default":""},"kind":"wholeFile","prefix":"AIAgentsIns"},{"type":"Command","dir":"Commands","contexts":["terminal"],"defaultEnabled":false,"writesFile":false,"multiBlock":true,"language":{"mode":"locked","default":"bash"},"kind":"fragment","prefix":"Command"},{"type":"Template","dir":"Templates","contexts":["explorer"],"defaultEnabled":false,"writesFile":true,"outputNameKey":"extension","multiBlock":false,"language":{"mode":"free","default":""},"kind":"wholeFile","prefix":"Template"},{"type":"Variables","dir":"Variables","contexts":["all"],"defaultEnabled":false,"writesFile":false,"multiBlock":true,"kind":"data","prefix":"Variables"},{"type":"AIPrompt","dir":"AIPrompts","contexts":["editor","terminal"],"defaultEnabled":true,"writesFile":false,"multiBlock":true,"language":{"mode":"hidden","default":"markdown"},"kind":"fragment","prefix":"AIPrompt"},{"type":"LeetCode","dir":"LeetCode","contexts":[],"defaultEnabled":false,"writesFile":false,"multiBlock":false,"format":"leetcode","kind":"none","prefix":"LeetCode"}]"#;

    #[test]
    fn descriptors_serialize_to_the_golden_rows() {
        let rows: Vec<_> = KindRegistry::descriptors().collect();
        assert_eq!(serde_json::to_string(&rows).unwrap(), GOLDEN);
    }

    #[test]
    fn every_type_has_a_kind_in_order() {
        // Exhaustive match: a new `ArtifactType` variant fails to compile here until it has a kind.
        let index = |t: ArtifactType| match t {
            ArtifactType::Snippet => 0,
            ArtifactType::AIAgentsInstructions => 1,
            ArtifactType::Command => 2,
            ArtifactType::Template => 3,
            ArtifactType::Variables => 4,
            ArtifactType::AIPrompt => 5,
            ArtifactType::LeetCode => 6,
        };
        let all = KindRegistry::all();
        assert_eq!(all.len(), 7);
        for (i, k) in all.iter().enumerate() {
            let t = k.descriptor().artifact_type;
            assert_eq!(index(t), i);
            assert!(std::ptr::eq(
                KindRegistry::of(t).descriptor(),
                k.descriptor()
            ));
        }
    }

    #[test]
    fn every_kind_has_a_schema_led_by_the_type_key() {
        for k in KindRegistry::all() {
            assert_eq!(k.props().keys()[0].disk, names::KEY_TYPE);
        }
    }

    #[test]
    fn wire_value_is_the_type_name() {
        // FT-01: the serde variant (wire value) and `as_str` (disk value) are one spelling.
        for d in KindRegistry::descriptors() {
            let t = d.artifact_type;
            assert_eq!(serde_json::to_value(t).unwrap(), t.as_str());
        }
        assert_eq!(
            KindRegistry::of(ArtifactType::AIAgentsInstructions)
                .descriptor()
                .dir,
            names::DIR_AI_AGENTS_INSTRUCTIONS
        );
    }

    #[test]
    fn kind_and_prefix_table() {
        use crate::kinds::DeliveryKind::*;
        let want = [
            (Fragment, names::SNIPPET_PREFIX),
            (WholeFile, names::AI_AGENTS_INS_PREFIX),
            (Fragment, names::COMMAND_PREFIX),
            (WholeFile, names::TEMPLATE_PREFIX),
            (Data, names::VARIABLES_PREFIX),
            (Fragment, names::AI_PROMPT_PREFIX),
            (None, names::LEETCODE_PREFIX),
        ];
        for (k, (d, p)) in KindRegistry::all().iter().zip(want) {
            assert_eq!((k.descriptor().kind, k.descriptor().prefix), (d, p));
        }
    }

    #[test]
    fn every_kind_and_layout_has_its_payload_format() {
        use crate::model::PayloadKind::{Fence, Flags, Index};
        use crate::payload::{
            LEETCODE_SECTIONS, MARKDOWN_TEMPLATE, PayloadFormat, VARIABLE_SETS, standard,
        };
        // Compare the data pointers: a `dyn` fat pointer's vtable half is not stable.
        let same = |a: &dyn PayloadFormat, b: &dyn PayloadFormat| {
            std::ptr::eq(a as *const _ as *const u8, b as *const _ as *const u8)
        };
        for k in KindRegistry::all() {
            let d = k.descriptor();
            for l in [Fence, Flags, Index] {
                let want: &dyn PayloadFormat = match d.artifact_type {
                    ArtifactType::Variables => &VARIABLE_SETS,
                    ArtifactType::LeetCode => &LEETCODE_SECTIONS,
                    ArtifactType::Template if l != Index => &MARKDOWN_TEMPLATE,
                    _ => standard(d, l),
                };
                assert!(same(k.payload(l), want), "{:?} {l:?}", d.artifact_type);
            }
        }
    }
}
