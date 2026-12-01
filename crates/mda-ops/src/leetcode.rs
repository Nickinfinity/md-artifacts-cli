//! `leetcode.read`: parse one LeetCode exercise with its content hash, and on request its layout
//! (W7 Q-72) — the carrier `leetcode.write` re-emits byte for byte.

use mda_core::hash::ContentHash;
use mda_core::leetcode::{Block, LayoutRefusal, LeetCodeExercise, is_exercise, layout, parse};
use mda_core::parse::decode;

use crate::artifact::{leetcode_path, locate, read_at};
use crate::{OpError, error};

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
/// # Examples
///
/// ```
/// let e = mda_core::leetcode::parse("---\ntitle: T\n---\n");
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

/// `leetcode.read`: parse one exercise. The path rule runs before any I/O; the file is read once
/// (bounded), hashed as bytes, then decoded (BOM) for the discriminator check and the parse, which
/// normalises CRLF to LF (spec §10).
///
/// # Examples
///
/// ```
/// use mda_ops::{Ctx, leetcode};
/// let req = leetcode::ReadRequest { path: "Snippets/a.md".into(), layout: false };
/// assert_eq!(mda_ops::command::with_ctx(&Ctx::new(None), |cx| leetcode::read(cx, req)).unwrap_err().code, "artifact.bad_path");
/// ```
pub fn read(cx: &ExecutionContext<'_>, req: ReadRequest) -> Result<ReadResponse, OpError> {
    leetcode_path(&req.path)?;
    let r = locate(cx, &req.path)?;
    let bytes = read_at(cx, &r)?;
    let hash = ContentHash::of(&bytes).as_str().to_owned();
    let text = decode(&bytes);
    if !is_exercise(&text) {
        return Err(OpError::new(error::LEETCODE_NOT_EXERCISE).with("path", r.virt));
    }
    let layout = if req.layout {
        Some(layout(&text).map_err(|LayoutRefusal::TooManyBlocks| {
            OpError::new(error::OP_BAD_REQUEST).with("reason", "layout_too_large")
        })?)
    } else {
        None
    };
    Ok(ReadResponse {
        exercise: parse(&text),
        hash,
        layout,
    })
}
