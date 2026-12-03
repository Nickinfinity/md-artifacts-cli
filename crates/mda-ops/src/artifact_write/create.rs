//! `artifact.create`.

use super::{CreateRequest, WriteResponse};
use crate::OpError;
use crate::command::ExecutionContext;

/// `artifact.create`: write a new file from a model; never overwrites (`file.exists`).
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, artifact_write::{create, CreateRequest}};
/// let req: CreateRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Templates/a.md", "model": {"artifactType": "Template"}})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| create(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn create(cx: &ExecutionContext<'_>, req: CreateRequest) -> Result<WriteResponse, OpError> {
    cx.services
        .artifacts
        .creator()
        .create(cx, &req.path, &req.model)
}
