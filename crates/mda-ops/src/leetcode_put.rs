//! `leetcode.write` (W7 D-43): a whole LeetCode file from the model, re-emitting an unchanged layout
//! block's raw text byte for byte. No `expectedHash` → create (never clobbers, `file.exists`);
//! with it → hash-checked replace (`file.conflict`), the layout derived from disk (Q-78). Every write
//! passes the re-parse guard (`LeetCodeRoundTripGuard`), which runs before any directory is created.
//! (`leetcode_outcome.rs` is `leetcode.record_outcome`'s.)

use mda_core::leetcode::{Block, LeetCodeExercise};

use crate::OpError;
use crate::artifact_write::WriteResponse;

use crate::command::{ExecutionContext, OpClass, OpMeta, OpRun, respond};

impl OpMeta for WriteRequest {
    const NAME: &'static str = "leetcode.write";
    const CLASS: OpClass = OpClass::VaultWrite;
}

impl OpRun for WriteRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<serde_json::Value, OpError> {
        respond(write(cx, *self))
    }
}

/// `leetcode.write` params. `exercise` is the model (a `leetcode.read` response's `exercise` is taken
/// verbatim; its `warnings`/`unimplementedKinds` are ignored, Q-71); `layout` the carrier, used as-is
/// on create only.
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let e = serde_json::to_value(mda_core::leetcode::LeetCodeExercise::default()).unwrap();
/// let r: mda_ops::leetcode_put::WriteRequest =
///     serde_json::from_value(serde_json::json!({"path": "LeetCode/a.md", "exercise": e})).unwrap();
/// assert!(r.layout.is_none() && r.expected_hash.is_none());
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct WriteRequest {
    pub path: String,
    pub exercise: LeetCodeExercise,
    #[serde(default)]
    pub layout: Option<Vec<Block>>,
    #[serde(default)]
    pub expected_hash: Option<String>,
}

/// `leetcode.write` (D-43): create (no `expectedHash`, never clobbers) or hash-checked replace with
/// the layout derived from disk (Q-78). The assembled text passes `LeetCodeRoundTripGuard::check_write` and the size cap
/// before the first byte or directory is written.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, leetcode_put};
/// let e = mda_core::leetcode::LeetCodeExercise { title: "a".into(), ..Default::default() };
/// let req = leetcode_put::WriteRequest { path: "LeetCode/a.md".into(), exercise: e, layout: None, expected_hash: None };
/// assert_eq!(Fixture::new(None).with(|cx| leetcode_put::write(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn write(cx: &ExecutionContext<'_>, req: WriteRequest) -> Result<WriteResponse, OpError> {
    cx.services.leetcode.write(cx, req)
}
