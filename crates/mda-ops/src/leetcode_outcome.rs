//! `leetcode.record_outcome` (W6 D-27): the request types and the shell over
//! `LeetCodeService::record_outcome` (W11).

use mda_core::leetcode::{AttemptEntry, LeetCodeStatus};

use crate::OpError;
use crate::artifact_write::WriteResponse;

use crate::command::{ExecutionContext, OpClass, OpMeta, OpRun, respond};

impl OpMeta for RecordOutcomeRequest {
    const NAME: &'static str = "leetcode.record_outcome";
    const CLASS: OpClass = OpClass::VaultWrite;
}

impl OpRun for RecordOutcomeRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<serde_json::Value, OpError> {
        respond(record_outcome(cx, *self))
    }
}

/// `leetcode.record_outcome` params.
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::leetcode_outcome::RecordOutcomeRequest = serde_json::from_value(serde_json::json!({
///     "path": "LeetCode/ex.md", "expectedHash": "h", "status": "solved", "language": "python"
/// })).unwrap();
/// assert!(r.solved.is_none());
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RecordOutcomeRequest {
    pub path: String,
    pub expected_hash: String,
    pub status: LeetCodeStatus,
    pub language: String,
    #[serde(default)]
    pub solved: Option<SolvedRequest>,
    #[serde(default)]
    pub attempt: Option<AttemptRequest>,
}

/// `solved`: when and how long; no `duration` writes no meta (Q-43).
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let s: mda_ops::leetcode_outcome::SolvedRequest =
///     serde_json::from_value(serde_json::json!({"solvedAt": "2026-11-05T10:00:00Z"})).unwrap();
/// assert!(s.duration.is_none());
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SolvedRequest {
    pub solved_at: String,
    #[serde(default)]
    pub duration: Option<String>,
}

/// `attempt`: one run, prepended under `# Attempts` / `## <Language>`.
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let a: mda_ops::leetcode_outcome::AttemptRequest = serde_json::from_value(serde_json::json!({
///     "at": "t", "duration": "1m", "passed": true, "code": "x", "bigO": "O(n)"
/// })).unwrap();
/// assert_eq!(a.big_o.as_deref(), Some("O(n)"));
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AttemptRequest {
    pub at: String,
    pub duration: String,
    pub passed: bool,
    #[serde(default)]
    pub big_o: Option<String>,
    #[serde(default)]
    pub confidence: Option<String>,
    pub code: String,
}

impl From<AttemptRequest> for AttemptEntry {
    fn from(a: AttemptRequest) -> Self {
        AttemptEntry {
            at: a.at,
            duration: a.duration,
            passed: a.passed,
            big_o: a.big_o,
            confidence: a.confidence,
            code: a.code,
        }
    }
}

/// `leetcode.record_outcome`: set the status, optionally stamp the solved meta and prepend one
/// attempt, in one hash-checked, re-parse-guarded atomic write. Pure request checks run first; a
/// request that changes nothing writes nothing and returns the current `{path, hash}`.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, leetcode_outcome};
/// let req: leetcode_outcome::RecordOutcomeRequest = serde_json::from_value(serde_json::json!({
///     "path": "LeetCode/ex.md", "expectedHash": "h", "status": "solved", "language": "python"
/// })).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| leetcode_outcome::record_outcome(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn record_outcome(
    cx: &ExecutionContext<'_>,
    req: RecordOutcomeRequest,
) -> Result<WriteResponse, OpError> {
    cx.services.leetcode.record_outcome(cx, req)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mda_core::hash::ContentHash;
    use mda_core::leetcode::{LeetCodeDifficulty, LeetcodeType, SkeletonBuilder, SkeletonInput};
    use mda_core::ports::{ArtifactReader, FileWriter};
    use std::path::Path;

    /// W4c1: the hash-checked replace goes through the injected store.
    #[test]
    fn record_outcome_replaces_through_the_store() {
        crate::services::memory::run("lc-outcome", |cx, store| {
            let text = SkeletonBuilder::new(SkeletonInput {
                title: "t".into(),
                leetcode_type: LeetcodeType::Function,
                difficulty: LeetCodeDifficulty::Easy,
                algorithm: None,
                tags: vec![],
            })
            .build();
            let p = Path::new("LeetCode/t.md");
            store.create_new(p, text.as_bytes()).unwrap();
            let req = RecordOutcomeRequest {
                path: "LeetCode/t.md".into(),
                expected_hash: ContentHash::of(text.as_bytes()).as_str().into(),
                status: LeetCodeStatus::Solved,
                language: "python".into(),
                solved: None,
                attempt: None,
            };
            let r = record_outcome(cx, req).unwrap();
            let now = store.read(p, 1 << 20).unwrap();
            assert_ne!(now, text.as_bytes());
            assert_eq!(r.hash, ContentHash::of(&now).as_str());
        });
    }
}
