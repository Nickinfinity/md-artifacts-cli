//! Name catalogue: type names, folder names and frontmatter keys. Today's values plus the
//! new-format prefixes (not used yet; W2a replaces the literals elsewhere).
//!
//! Pattern: Value Object (name catalogue).

mod keys;
mod types;

pub use keys::*;
pub use types::*;

/// New-format property prefix `MDArtifact` (`<Prefix>_<Part>`, see [`prop_key`]); not used yet.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::MD_PREFIX, "MDArtifact");
/// ```
pub const MD_PREFIX: &str = "MDArtifact";

/// New-format property prefix `Template` (`<Prefix>_<Part>`, see [`prop_key`]); not used yet.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::TEMPLATE_PREFIX, "Template");
/// ```
pub const TEMPLATE_PREFIX: &str = "Template";

/// New-format property prefix `AIAgentsIns` (`<Prefix>_<Part>`, see [`prop_key`]); not used yet.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::AI_AGENTS_INS_PREFIX, "AIAgentsIns");
/// ```
pub const AI_AGENTS_INS_PREFIX: &str = "AIAgentsIns";

/// New-format property prefix `Command` (`<Prefix>_<Part>`, see [`prop_key`]); not used yet.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::COMMAND_PREFIX, "Command");
/// ```
pub const COMMAND_PREFIX: &str = "Command";

/// New-format property prefix `LeetCode` (`<Prefix>_<Part>`, see [`prop_key`]); not used yet.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::LEETCODE_PREFIX, "LeetCode");
/// ```
pub const LEETCODE_PREFIX: &str = "LeetCode";

/// New-format property prefix `Snippet`; not used yet.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::SNIPPET_PREFIX, "Snippet");
/// ```
pub const SNIPPET_PREFIX: &str = "Snippet";

/// New-format property prefix `Variables`; not used yet.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::VARIABLES_PREFIX, "Variables");
/// ```
pub const VARIABLES_PREFIX: &str = "Variables";

/// New-format property prefix `AIPrompt`; not used yet.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::AI_PROMPT_PREFIX, "AIPrompt");
/// ```
pub const AI_PROMPT_PREFIX: &str = "AIPrompt";

/// The header line of an index's member callout (spec §8.2): exact, no fold marker, no title after it.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::INDEX_CALLOUT, "> [!example] Index:");
/// ```
pub const INDEX_CALLOUT: &str = "> [!example] Index:";

/// Builds a new-format property key `<prefix>_<part>`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// use mda_core::names::{prop_key, TEMPLATE_PREFIX};
/// assert_eq!(prop_key(TEMPLATE_PREFIX, "Extension"), "Template_Extension");
/// ```
pub fn prop_key(prefix: &str, part: &str) -> String {
    format!("{prefix}_{part}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kinds::KindRegistry;
    use crate::registry::ArtifactType;

    #[test]
    fn prop_key_joins_prefix_and_part() {
        assert_eq!(prop_key(TEMPLATE_PREFIX, "Extension"), "Template_Extension");
    }

    #[test]
    fn new_format_keys_follow_the_prefix_rule() {
        let keys = [
            ("MDArtifact_Type", MD_PREFIX, "Type"),
            ("MDArtifact_Index", MD_PREFIX, "Index"),
            ("MDArtifact_SugDir", MD_PREFIX, "SugDir"),
            ("Command_Env", COMMAND_PREFIX, "Env"),
            ("Template_Extension", TEMPLATE_PREFIX, "Extension"),
            ("Template_FileName", TEMPLATE_PREFIX, "FileName"),
            ("AIAgentsIns_Provider", AI_AGENTS_INS_PREFIX, "Provider"),
            ("AIAgentsIns_Model", AI_AGENTS_INS_PREFIX, "Model"),
            ("AIAgentsIns_Version", AI_AGENTS_INS_PREFIX, "Version"),
            ("AIAgentsIns_Target", AI_AGENTS_INS_PREFIX, "Target"),
            ("Snippet_X", SNIPPET_PREFIX, "X"),
            ("Variables_X", VARIABLES_PREFIX, "X"),
            ("AIPrompt_X", AI_PROMPT_PREFIX, "X"),
            ("LeetCode_Type", LEETCODE_PREFIX, "Type"),
            ("LeetCode_Difficulty", LEETCODE_PREFIX, "Difficulty"),
            ("LeetCode_Status", LEETCODE_PREFIX, "Status"),
            ("LeetCode_Algorithm", LEETCODE_PREFIX, "Algorithm"),
        ];
        for (key, prefix, part) in keys {
            assert_eq!(prop_key(prefix, part), key);
        }
    }

    #[test]
    fn today_consts_match_the_tree() {
        let types = [
            TYPE_SNIPPET,
            TYPE_AI_AGENTS_INSTRUCTIONS,
            TYPE_COMMAND,
            TYPE_TEMPLATE,
            TYPE_VARIABLES,
            TYPE_AI_PROMPT,
            TYPE_LEETCODE,
        ];
        let dirs = [
            DIR_SNIPPETS,
            DIR_AI_AGENTS_INSTRUCTIONS,
            DIR_COMMANDS,
            DIR_TEMPLATES,
            DIR_VARIABLES,
            DIR_AI_PROMPTS,
            DIR_LEETCODE,
        ];
        for (k, (n, d)) in KindRegistry::all()
            .iter()
            .zip(types.iter().zip(dirs.iter()))
        {
            let t = k.descriptor();
            assert_eq!(t.artifact_type.as_str(), *n);
            assert_eq!(t.dir, *d);
        }
        assert_eq!(
            ArtifactType::from_name(TYPE_LEETCODE),
            Some(ArtifactType::LeetCode)
        );
        let prefixed = [
            (KEY_TYPE, MD_PREFIX, "Type"),
            (KEY_MD_INDEX, MD_PREFIX, "Index"),
            (KEY_COMMAND_ENV, COMMAND_PREFIX, "Env"),
            (KEY_TEMPLATE_EXTENSION, TEMPLATE_PREFIX, "Extension"),
            (KEY_TEMPLATE_FILE_NAME, TEMPLATE_PREFIX, "FileName"),
            (KEY_AGENTS_PROVIDER, AI_AGENTS_INS_PREFIX, "Provider"),
            (KEY_AGENTS_MODEL, AI_AGENTS_INS_PREFIX, "Model"),
            (KEY_AGENTS_VERSION, AI_AGENTS_INS_PREFIX, "Version"),
            (KEY_AGENTS_TARGET, AI_AGENTS_INS_PREFIX, "Target"),
        ];
        for (key, prefix, part) in prefixed {
            assert_eq!(key, prop_key(prefix, part));
        }
    }
}
