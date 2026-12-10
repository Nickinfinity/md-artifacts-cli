//! `artifact.tree`: one level of a type directory.

use super::{TreeRequest, TreeResponse};
use crate::OpError;
use crate::command::ExecutionContext;

/// `artifact.tree`: one level of a type directory.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, artifact, ArtifactType};
/// let req = artifact::TreeRequest { artifact_type: ArtifactType::Snippet, dir: None };
/// assert!(Fixture::new(None).with(|cx| artifact::tree(cx, req)).is_err());
/// ```
pub fn tree(cx: &ExecutionContext<'_>, req: TreeRequest) -> Result<TreeResponse, OpError> {
    crate::services::tree::TreeLister::new().list(cx, req)
}
