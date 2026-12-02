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
