//! THE artifact-type table: behaviour fields only (no UI prose). Ports the extension's
//! `constants.ts:21-121` rows and `artifact-type-config.service.ts:327-330`. `initialize` sends it to
//! clients verbatim.

use crate::kinds::{KindDescriptor, KindRegistry};
use crate::names;

/// The seven artifact types. Serialized as the exact frontmatter spelling (`MDArtifact_Type: Snippet`).
///
/// # Examples
///
/// ```
/// use mda_core::registry::ArtifactType;
/// assert_eq!(ArtifactType::from_name("AIPrompt"), Some(ArtifactType::AIPrompt));
/// assert_eq!(ArtifactType::Command.info().dir, "Commands");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ArtifactType {
    Snippet,
    AIAgentsInstructions,
    Command,
    Template,
    Variables,
    AIPrompt,
    LeetCode,
}

/// Where a type's artifacts are offered for insertion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Context {
    Editor,
    Terminal,
    Explorer,
    All,
}

/// Whether the client lets the user pick a fence language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LanguageMode {
    Free,
    Locked,
    Hidden,
}

/// A type's fence-language behaviour.
///
/// Pattern: Value Object (wire enum).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct Language {
    pub mode: LanguageMode,
    pub default: &'static str,
}

/// The frontmatter key that names a whole-file artifact's output file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum OutputNameKey {
    Target,
    Extension,
}

/// How a type's files are read: the generic artifact format, or the LeetCode exercise format
/// (`spec/LEETCODE_FILE_FORMAT.md`). Generic content ops refuse a non-`Artifact` type.
///
/// # Examples
///
/// ```
/// use mda_core::registry::{ArtifactType, Format};
/// assert!(ArtifactType::Snippet.info().format.is_default());
/// assert_eq!(ArtifactType::LeetCode.info().format, Format::LeetCode);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Artifact,
    LeetCode,
}

impl Format {
    /// `true` for [`Format::Artifact`]: the wire omits the default (existing rows serialize unchanged).
    pub fn is_default(&self) -> bool {
        *self == Format::Artifact
    }
}

impl ArtifactType {
    /// This type's registry row.
    pub fn info(self) -> &'static KindDescriptor {
        KindRegistry::of(self).descriptor()
    }

    /// The exact PascalCase name, the inverse of [`ArtifactType::from_name`].
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_core::{kinds::KindRegistry, registry::ArtifactType};
    /// for k in KindRegistry::all() {
    ///     let a = k.descriptor().artifact_type;
    ///     assert_eq!(ArtifactType::from_name(a.as_str()), Some(a));
    /// }
    /// ```
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Snippet => names::TYPE_SNIPPET,
            Self::AIAgentsInstructions => names::TYPE_AI_AGENTS_INSTRUCTIONS,
            Self::Command => names::TYPE_COMMAND,
            Self::Template => names::TYPE_TEMPLATE,
            Self::Variables => names::TYPE_VARIABLES,
            Self::AIPrompt => names::TYPE_AI_PROMPT,
            Self::LeetCode => names::TYPE_LEETCODE,
        }
    }

    /// The type named exactly `s` (case-sensitive, as `parser.service.ts:12,160`).
    pub fn from_name(s: &str) -> Option<Self> {
        Some(match s {
            names::TYPE_SNIPPET => Self::Snippet,
            names::TYPE_AI_AGENTS_INSTRUCTIONS => Self::AIAgentsInstructions,
            names::TYPE_COMMAND => Self::Command,
            names::TYPE_TEMPLATE => Self::Template,
            names::TYPE_VARIABLES => Self::Variables,
            names::TYPE_AI_PROMPT => Self::AIPrompt,
            names::TYPE_LEETCODE => Self::LeetCode,
            _ => return None,
        })
    }
}

/// The type whose directory is `dir`, ASCII case-insensitive (TS `toLowerCase`; every dir is ASCII).
///
/// # Examples
///
/// ```
/// use mda_core::registry::{type_for_dir, ArtifactType};
/// assert_eq!(type_for_dir("commands"), Some(ArtifactType::Command));
/// assert_eq!(type_for_dir("Other"), None);
/// ```
pub fn type_for_dir(dir: &str) -> Option<ArtifactType> {
    KindRegistry::descriptors()
        .find(|d| d.dir.eq_ignore_ascii_case(dir))
        .map(|d| d.artifact_type)
}
