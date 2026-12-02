//! Name catalogue: type names, folder names and frontmatter keys. Today's values plus the
//! new-format prefixes (not used yet; W2a replaces the literals elsewhere).
//!
//! Pattern: Value Object (name catalogue).

/// Today's type name `Snippet`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::TYPE_SNIPPET, "Snippet");
/// ```
pub const TYPE_SNIPPET: &str = "Snippet";

/// Today's type name `AIAgentsInstructions`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::TYPE_AI_AGENTS_INSTRUCTIONS, "AIAgentsInstructions");
/// ```
pub const TYPE_AI_AGENTS_INSTRUCTIONS: &str = "AIAgentsInstructions";

/// Today's type name `Command`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::TYPE_COMMAND, "Command");
/// ```
pub const TYPE_COMMAND: &str = "Command";

/// Today's type name `Template`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::TYPE_TEMPLATE, "Template");
/// ```
pub const TYPE_TEMPLATE: &str = "Template";

/// Today's type name `Variables`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::TYPE_VARIABLES, "Variables");
/// ```
pub const TYPE_VARIABLES: &str = "Variables";

/// Today's type name `AIPrompt`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::TYPE_AI_PROMPT, "AIPrompt");
/// ```
pub const TYPE_AI_PROMPT: &str = "AIPrompt";

/// Today's type name `LeetCode`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::TYPE_LEETCODE, "LeetCode");
/// ```
pub const TYPE_LEETCODE: &str = "LeetCode";

/// Today's folder name `Snippets`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::DIR_SNIPPETS, "Snippets");
/// ```
pub const DIR_SNIPPETS: &str = "Snippets";

/// Today's folder name `AIAgentsInstructions`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::DIR_AI_AGENTS_INSTRUCTIONS, "AIAgentsInstructions");
/// ```
pub const DIR_AI_AGENTS_INSTRUCTIONS: &str = "AIAgentsInstructions";

/// Today's folder name `Commands`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::DIR_COMMANDS, "Commands");
/// ```
pub const DIR_COMMANDS: &str = "Commands";

/// Today's folder name `Templates`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::DIR_TEMPLATES, "Templates");
/// ```
pub const DIR_TEMPLATES: &str = "Templates";

/// Today's folder name `Variables`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::DIR_VARIABLES, "Variables");
/// ```
pub const DIR_VARIABLES: &str = "Variables";

/// Today's folder name `AIPrompts`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::DIR_AI_PROMPTS, "AIPrompts");
/// ```
pub const DIR_AI_PROMPTS: &str = "AIPrompts";

/// Today's folder name `LeetCode`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::DIR_LEETCODE, "LeetCode");
/// ```
pub const DIR_LEETCODE: &str = "LeetCode";

/// The type key `MDArtifact_Type` (`MD_PREFIX` + `_Type`).
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// use mda_core::names::{prop_key, KEY_TYPE, MD_PREFIX};
/// assert_eq!(KEY_TYPE, prop_key(MD_PREFIX, "Type"));
/// ```
pub const KEY_TYPE: &str = "MDArtifact_Type";

/// Today's frontmatter key `title`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::KEY_TITLE, "title");
/// ```
pub const KEY_TITLE: &str = "title";

/// Today's frontmatter key `description`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::KEY_DESCRIPTION, "description");
/// ```
pub const KEY_DESCRIPTION: &str = "description";

/// Today's frontmatter key `language`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::KEY_LANGUAGE, "language");
/// ```
pub const KEY_LANGUAGE: &str = "language";

/// Today's frontmatter key `extension`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::KEY_EXTENSION, "extension");
/// ```
pub const KEY_EXTENSION: &str = "extension";

/// Today's frontmatter key `provider`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::KEY_PROVIDER, "provider");
/// ```
pub const KEY_PROVIDER: &str = "provider";

/// Today's frontmatter key `model`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::KEY_MODEL, "model");
/// ```
pub const KEY_MODEL: &str = "model";

/// Today's frontmatter key `version`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::KEY_VERSION, "version");
/// ```
pub const KEY_VERSION: &str = "version";

/// Today's frontmatter key `env`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::KEY_ENV, "env");
/// ```
pub const KEY_ENV: &str = "env";

/// Today's frontmatter key `target`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::KEY_TARGET, "target");
/// ```
pub const KEY_TARGET: &str = "target";

/// Today's frontmatter key `tags`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::KEY_TAGS, "tags");
/// ```
pub const KEY_TAGS: &str = "tags";

/// Today's frontmatter key `index`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::KEY_INDEX, "index");
/// ```
pub const KEY_INDEX: &str = "index";

/// Today's frontmatter key `paths`.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::KEY_PATHS, "paths");
/// ```
pub const KEY_PATHS: &str = "paths";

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
    use crate::serialize::FRONTMATTER_KEY_ORDER;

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
        let order = [
            KEY_TYPE,
            KEY_TITLE,
            KEY_DESCRIPTION,
            KEY_LANGUAGE,
            KEY_EXTENSION,
            KEY_PROVIDER,
            KEY_MODEL,
            KEY_VERSION,
            KEY_ENV,
            KEY_TARGET,
            KEY_TAGS,
        ];
        assert_eq!(order, FRONTMATTER_KEY_ORDER);
        assert_eq!((KEY_INDEX, KEY_PATHS), ("index", "paths"));
    }
}
