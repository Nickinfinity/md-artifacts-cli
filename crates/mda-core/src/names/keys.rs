//! Frontmatter keys (disk names).
//!
//! Pattern: Value Object (name catalogue).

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

/// The Template output extension key `Template_Extension` (`TEMPLATE_PREFIX` + `_Extension`).
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// use mda_core::names::{prop_key, KEY_TEMPLATE_EXTENSION, TEMPLATE_PREFIX};
/// assert_eq!(KEY_TEMPLATE_EXTENSION, prop_key(TEMPLATE_PREFIX, "Extension"));
/// ```
pub const KEY_TEMPLATE_EXTENSION: &str = "Template_Extension";

/// The Template output file name key `Template_FileName` (`TEMPLATE_PREFIX` + `_FileName`).
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// use mda_core::names::{prop_key, KEY_TEMPLATE_FILE_NAME, TEMPLATE_PREFIX};
/// assert_eq!(KEY_TEMPLATE_FILE_NAME, prop_key(TEMPLATE_PREFIX, "FileName"));
/// ```
pub const KEY_TEMPLATE_FILE_NAME: &str = "Template_FileName";

/// The agent provider key `AIAgentsIns_Provider` (`AI_AGENTS_INS_PREFIX` + `_Provider`).
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// use mda_core::names::{prop_key, KEY_AGENTS_PROVIDER, AI_AGENTS_INS_PREFIX};
/// assert_eq!(KEY_AGENTS_PROVIDER, prop_key(AI_AGENTS_INS_PREFIX, "Provider"));
/// ```
pub const KEY_AGENTS_PROVIDER: &str = "AIAgentsIns_Provider";

/// The agent model key `AIAgentsIns_Model` (`AI_AGENTS_INS_PREFIX` + `_Model`).
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// use mda_core::names::{prop_key, KEY_AGENTS_MODEL, AI_AGENTS_INS_PREFIX};
/// assert_eq!(KEY_AGENTS_MODEL, prop_key(AI_AGENTS_INS_PREFIX, "Model"));
/// ```
pub const KEY_AGENTS_MODEL: &str = "AIAgentsIns_Model";

/// The agent version key `AIAgentsIns_Version` (`AI_AGENTS_INS_PREFIX` + `_Version`).
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// use mda_core::names::{prop_key, KEY_AGENTS_VERSION, AI_AGENTS_INS_PREFIX};
/// assert_eq!(KEY_AGENTS_VERSION, prop_key(AI_AGENTS_INS_PREFIX, "Version"));
/// ```
pub const KEY_AGENTS_VERSION: &str = "AIAgentsIns_Version";

/// The Command environment key `Command_Env` (`COMMAND_PREFIX` + `_Env`).
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// use mda_core::names::{prop_key, KEY_COMMAND_ENV, COMMAND_PREFIX};
/// assert_eq!(KEY_COMMAND_ENV, prop_key(COMMAND_PREFIX, "Env"));
/// ```
pub const KEY_COMMAND_ENV: &str = "Command_Env";

/// The agent target file key `AIAgentsIns_Target` (`AI_AGENTS_INS_PREFIX` + `_Target`).
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// use mda_core::names::{prop_key, KEY_AGENTS_TARGET, AI_AGENTS_INS_PREFIX};
/// assert_eq!(KEY_AGENTS_TARGET, prop_key(AI_AGENTS_INS_PREFIX, "Target"));
/// ```
pub const KEY_AGENTS_TARGET: &str = "AIAgentsIns_Target";

/// The wire field `language` (a block's fence info; no frontmatter key since W6).
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::KEY_LANGUAGE, "language");
/// ```
pub const KEY_LANGUAGE: &str = "language";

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

/// The index-note flag key `MDArtifact_Index` (`MD_PREFIX` + `_Index`).
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// use mda_core::names::{prop_key, KEY_MD_INDEX, MD_PREFIX};
/// assert_eq!(KEY_MD_INDEX, prop_key(MD_PREFIX, "Index"));
/// ```
pub const KEY_MD_INDEX: &str = "MDArtifact_Index";

/// The frontmatter key `MDArtifact_SugDir`: suggested destination folders, kept on every rewrite.
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::KEY_SUG_DIR, "MDArtifact_SugDir");
/// ```
pub const KEY_SUG_DIR: &str = "MDArtifact_SugDir";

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

/// Today's LeetCode frontmatter key `leetcodeType` (`LeetCode_Type` in W11).
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::KEY_LEETCODE_TYPE, "leetcodeType");
/// ```
pub const KEY_LEETCODE_TYPE: &str = "leetcodeType";

/// Today's LeetCode frontmatter key `difficulty` (`LeetCode_Difficulty` in W11).
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::KEY_DIFFICULTY, "difficulty");
/// ```
pub const KEY_DIFFICULTY: &str = "difficulty";

/// Today's LeetCode frontmatter key `status` (`LeetCode_Status` in W11).
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::KEY_STATUS, "status");
/// ```
pub const KEY_STATUS: &str = "status";

/// Today's LeetCode frontmatter key `algorithm` (`LeetCode_Algorithm` in W11).
///
/// Pattern: Value Object (name catalogue).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::names::KEY_ALGORITHM, "algorithm");
/// ```
pub const KEY_ALGORITHM: &str = "algorithm";
