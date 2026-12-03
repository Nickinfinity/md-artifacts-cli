//! `artifact.delete`.

use super::{DeleteRequest, DeleteResponse};
use crate::OpError;
use crate::command::ExecutionContext;

/// `artifact.delete`: remove a file, when its hash is `expectedHash`.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, artifact_write::{delete, DeleteRequest}};
/// let req: DeleteRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Templates/a.md", "expectedHash": "h"})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| delete(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn delete(cx: &ExecutionContext<'_>, req: DeleteRequest) -> Result<DeleteResponse, OpError> {
    cx.services.artifacts.deleter().delete(cx, req)
}
