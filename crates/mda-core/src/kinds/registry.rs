//! `KindRegistry`: the one table of kinds.

use crate::kinds::agents::AIAgentsKind;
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
            ArtifactType::AIAgentsConfig => &AIAgentsKind,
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
    &AIAgentsKind,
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
    const GOLDEN: &str = r#"[{"type":"Snippet","dir":"Snippets","contexts":["editor"],"defaultEnabled":true,"writesFile":false,"multiBlock":true,"language":{"mode":"free","default":""}},{"type":"AIAgentsConfig","dir":"AIAgentsConf","contexts":["explorer"],"defaultEnabled":true,"writesFile":true,"outputNameKey":"target","multiBlock":true,"language":{"mode":"free","default":""}},{"type":"Command","dir":"Commands","contexts":["terminal"],"defaultEnabled":false,"writesFile":false,"multiBlock":true,"language":{"mode":"locked","default":"bash"}},{"type":"Template","dir":"Templates","contexts":["explorer"],"defaultEnabled":false,"writesFile":true,"outputNameKey":"extension","multiBlock":false,"language":{"mode":"free","default":""}},{"type":"Variables","dir":"Variables","contexts":["all"],"defaultEnabled":false,"writesFile":false,"multiBlock":true},{"type":"AIPrompt","dir":"AIPrompts","contexts":["editor","terminal"],"defaultEnabled":true,"writesFile":false,"multiBlock":true,"language":{"mode":"hidden","default":"markdown"}},{"type":"LeetCode","dir":"LeetCode","contexts":[],"defaultEnabled":false,"writesFile":false,"multiBlock":false,"format":"leetcode"}]"#;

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
            ArtifactType::AIAgentsConfig => 1,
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
}
