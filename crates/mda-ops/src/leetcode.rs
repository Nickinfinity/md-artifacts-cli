//! `leetcode.read`: parse one LeetCode exercise with its content hash, and on request its layout
//! (W7 Q-72) — the carrier `leetcode.write` re-emits byte for byte.

use mda_core::leetcode::{Block, LeetCodeExercise};

use crate::OpError;

use crate::command::{ExecutionContext, OpClass, OpMeta, OpRun, respond};

impl OpMeta for ReadRequest {
    const NAME: &'static str = "leetcode.read";
    const CLASS: OpClass = OpClass::Read;
}

impl OpRun for ReadRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<serde_json::Value, OpError> {
        respond(read(cx, *self))
    }
}

/// `leetcode.read` params: a virtual path `LeetCode/<rel>.md`; `layout: true` adds the layout (Q-72).
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::leetcode::ReadRequest =
///     serde_json::from_value(serde_json::json!({"path": "LeetCode/ex.md"})).unwrap();
/// assert_eq!(r.path, "LeetCode/ex.md");
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadRequest {
    pub path: String,
    #[serde(default)]
    pub layout: bool,
}

/// `leetcode.read` response: the parsed exercise (warnings live inside it, D-24) and the content
/// hash of the raw bytes, which writes must send back.
///
/// Pattern: DTO (response).
///
/// # Examples
///
/// ```
/// let e = mda_core::leetcode::parse("---\nMDArtifact_Type: LeetCode\n---\n# T\n");
/// let r = mda_ops::leetcode::ReadResponse { exercise: e, hash: "h".into(), layout: None };
/// assert_eq!(serde_json::to_value(&r).unwrap()["hash"], "h");
/// ```
#[derive(Debug, serde::Serialize)]
pub struct ReadResponse {
    pub exercise: LeetCodeExercise,
    pub hash: String,
    /// Only when the request asked for it (Q-72): default responses are unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout: Option<Vec<Block>>,
}

/// `leetcode.read`: a shell over `LeetCodeService::read` (the body lives there, W11).
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, leetcode};
/// let req = leetcode::ReadRequest { path: "Snippets/a.md".into(), layout: false };
/// assert_eq!(Fixture::new(None).with(|cx| leetcode::read(cx, req)).unwrap_err().code, "artifact.bad_path");
/// ```
pub fn read(cx: &ExecutionContext<'_>, req: ReadRequest) -> Result<ReadResponse, OpError> {
    cx.services.leetcode.read(cx, req)
}
