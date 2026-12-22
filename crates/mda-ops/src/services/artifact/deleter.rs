//! Deleting one artifact.

use std::path::Path;

use mda_core::hash::ContentHash;

use crate::OpError;
use crate::artifact::{MAX_ARTIFACT_BYTES, locate};
use crate::artifact_write::{DeleteRequest, DeleteResponse};
use crate::command::ExecutionContext;
use crate::events::DomainEvent;

/// Deletes one artifact (hash-checked). Pattern: Facade (use-case; stateless).
///
/// # Examples
///
/// ```
/// let _s = mda_ops::services::artifact::ArtifactDeleter;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct ArtifactDeleter;

impl ArtifactDeleter {
    /// `artifact.delete`.
    pub fn delete(
        &self,
        cx: &ExecutionContext<'_>,
        req: DeleteRequest,
    ) -> Result<DeleteResponse, OpError> {
        let r = locate(cx, &req.path)?;
        let root = &r.place.root;
        cx.services
            .stores
            .store(root)
            .delete(
                Path::new(&r.rel),
                &ContentHash::from_hex(&req.expected_hash),
                MAX_ARTIFACT_BYTES,
            )
            .map_err(|e| cx.services.errors.at_virtual(e, root, &req.path))?;
        cx.services.events.publish(
            &DomainEvent::ArtifactDeleted {
                path: req.path.clone(),
            },
            cx,
        );
        Ok(DeleteResponse { path: req.path })
    }
}
