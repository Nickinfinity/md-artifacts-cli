//! The `artifact.read` / `artifact.tree` requests and responses (DTOs, Value Objects).

use mda_core::model::ParsedArtifact;
use mda_core::registry::ArtifactType;

/// `artifact.read` params: a vault-relative POSIX path `<TypeDir>/<rel>.md`.
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::artifact::ReadRequest =
///     serde_json::from_value(serde_json::json!({"path": "Snippets/a.md"})).unwrap();
/// assert_eq!(r.path, "Snippets/a.md");
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadRequest {
    pub path: String,
}

impl crate::command::OpMeta for ReadRequest {
    const NAME: &'static str = "artifact.read";
    const CLASS: crate::command::OpClass = crate::command::OpClass::Read;
}

impl crate::command::OpRun for ReadRequest {
    fn execute(
        self: Box<Self>,
        cx: &crate::command::ExecutionContext<'_>,
    ) -> Result<serde_json::Value, crate::OpError> {
        crate::command::respond(super::read(cx, *self))
    }
}

/// `artifact.tree` params: a type and an optional sub-directory of its type directory.
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::artifact::TreeRequest =
///     serde_json::from_value(serde_json::json!({"type": "Snippet"})).unwrap();
/// assert!(r.dir.is_none());
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TreeRequest {
    #[serde(rename = "type")]
    pub artifact_type: ArtifactType,
    #[serde(default)]
    pub dir: Option<String>,
}

impl crate::command::OpMeta for TreeRequest {
    const NAME: &'static str = "artifact.tree";
    const CLASS: crate::command::OpClass = crate::command::OpClass::Read;
}

impl crate::command::OpRun for TreeRequest {
    fn execute(
        self: Box<Self>,
        cx: &crate::command::ExecutionContext<'_>,
    ) -> Result<serde_json::Value, crate::OpError> {
        crate::command::respond(super::tree(cx, *self))
    }
}

/// `artifact.read` response: the parsed file plus the SHA-256 `hash` of the exact bytes parsed —
/// the hash a client sends back with its next write (W-9).
///
/// Pattern: DTO (response).
///
/// # Examples
///
/// ```
/// let a = mda_core::document::DocumentParser::new().parse("", "Snippets/a.md");
/// let r = mda_ops::artifact::ReadResponse { artifact: a, hash: "h".into(), warnings: vec![] };
/// let v = serde_json::to_value(&r).unwrap();
/// assert_eq!(v["hash"], "h");
/// assert_eq!(v["filePath"], "Snippets/a.md");
/// ```
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct ReadResponse {
    #[serde(flatten)]
    pub artifact: ParsedArtifact,
    pub hash: String,
    /// `artifact.title_mismatch` when the H1 is not the stem (spec §1.5); omitted when empty.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<crate::OpError>,
}

/// One level of a type directory: sub-directory names, then files.
///
/// Pattern: DTO (response).
///
/// # Examples
///
/// ```
/// let t = mda_ops::artifact::TreeResponse::default();
/// assert_eq!(serde_json::to_string(&t).unwrap(), r#"{"dirs":[],"files":[]}"#);
/// ```
#[derive(Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct TreeResponse {
    pub dirs: Vec<String>,
    pub files: Vec<TreeFile>,
}

/// One `.md` file in a listing; `error` set (and the parsed fields `None`) when it failed to read.
///
/// Pattern: DTO (response row).
///
/// # Examples
///
/// ```
/// let f = mda_ops::artifact::TreeFile { path: "Snippets/a.md".into(), name: "a".into(),
///     title: None, description: None, tags: None, leetcode: None, error: None };
/// assert_eq!(serde_json::to_string(&f).unwrap(), r#"{"path":"Snippets/a.md","name":"a"}"#);
/// ```
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct TreeFile {
    pub path: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// LeetCode rows only (D-25): the picker fields, from the frontmatter-only `summary`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub leetcode: Option<LeetCodeTree>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<TreeError>,
}

/// The LeetCode fields of a tree row.
///
/// Pattern: DTO (response row).
///
/// # Examples
///
/// ```
/// use mda_ops::artifact::LeetCodeTree;
/// use mda_core::leetcode::{LeetCodeDifficulty, LeetCodeStatus};
/// let t = LeetCodeTree { leetcode_type: None, difficulty: LeetCodeDifficulty::Easy,
///     status: LeetCodeStatus::Unsolved, algorithm: None };
/// assert_eq!(serde_json::to_string(&t).unwrap(), r#"{"difficulty":"easy","status":"unsolved"}"#);
/// ```
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LeetCodeTree {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub leetcode_type: Option<mda_core::leetcode::LeetcodeType>,
    pub difficulty: mda_core::leetcode::LeetCodeDifficulty,
    pub status: mda_core::leetcode::LeetCodeStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub algorithm: Option<String>,
}

/// Why one listed file could not be read.
///
/// Pattern: DTO (response row).
///
/// # Examples
///
/// ```
/// let e = mda_ops::artifact::TreeError { code: "file.not_regular" };
/// assert_eq!(serde_json::to_string(&e).unwrap(), r#"{"code":"file.not_regular"}"#);
/// ```
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct TreeError {
    pub code: &'static str,
}
