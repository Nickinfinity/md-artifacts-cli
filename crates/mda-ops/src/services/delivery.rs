//! The delivery use-case (W10): plan a delivery, then write it through the sinks.

use std::path::Path;

use mda_core::delivery::{DeliveryError, DestDirRejected, FilePlan, WHOLE_FILE_DELIVERY};
use mda_core::hash::ContentHash;
use mda_core::model::ParsedArtifact;
use mda_core::render::{JoinError, RenderError};

use crate::artifact::MAX_ARTIFACT_BYTES;
use crate::command::ExecutionContext;
use crate::render::{render_error, unjoinable_error};
use crate::write_file::WriteFileResponse;
use crate::{OpError, Root, error};

/// Plans and writes a delivery. Pattern: Facade (plan + write through `FileSinkFactory` /
/// `PathProvisioner`).
///
/// # Examples
///
/// ```
/// let _ = mda_ops::services::delivery::DeliveryService::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct DeliveryService;

impl DeliveryService {
    /// A service (stateless).
    pub const fn new() -> Self {
        Self
    }

    /// The whole-file checks, in the one skip order (`artifact.write_file`, `index.plan`): the parsed
    /// type writes a file, is not an index, has at most one block.
    pub fn check_whole_file(&self, p: &ParsedArtifact) -> Result<(), OpError> {
        WHOLE_FILE_DELIVERY.check(p).map_err(delivery_error)
    }

    /// Write `plan` under `ws` (create-only when `expected` is `None`, else a hash-checked replace).
    pub fn deliver(
        &self,
        cx: &ExecutionContext<'_>,
        ws: &Root,
        plan: &FilePlan,
        expected: Option<&str>,
    ) -> Result<WriteFileResponse, OpError> {
        let bytes = plan.output.as_bytes();
        let rel = &plan.rel;
        let path = Path::new(rel);
        let sink = cx.services.sinks.sink(ws);
        match expected {
            None => sink.create_new(path, bytes).map_err(|e| {
                cx.services
                    .errors
                    .exists_actual(&*cx.services.stores.store(ws), ws, path, rel, e)
            })?,
            Some(h) => sink
                .replace(path, bytes, &ContentHash::from_hex(h), MAX_ARTIFACT_BYTES)
                .map_err(|e| cx.services.errors.at_root(e, ws))?,
        }
        Ok(WriteFileResponse {
            path: plan.rel.clone(),
            hash: ContentHash::of(bytes).as_str().to_owned(),
            warnings: plan.warnings.clone(),
            contains_escape: plan.contains_escape,
        })
    }
}

/// Today's codes for a delivery refusal (the seam keeps every message and param).
pub(crate) fn delivery_error(e: DeliveryError) -> OpError {
    match e {
        DeliveryError::NotWholeFile { ty } => {
            OpError::new(error::ARTIFACT_NOT_WHOLE_FILE).with("type", ty.as_str())
        }
        DeliveryError::IsIndex => OpError::new(error::ARTIFACT_IS_INDEX),
        DeliveryError::MultiBlock { count } => {
            OpError::new(error::ARTIFACT_MULTI_BLOCK).with("count", count.to_string())
        }
        DeliveryError::Name(n) => OpError::from(n),
        DeliveryError::Render(r) => render_error(r),
        DeliveryError::Join(JoinError::Unjoinable(u)) => unjoinable_error(u),
        DeliveryError::Join(JoinError::Limit(l)) => render_error(RenderError::Limit(l)),
        // ponytail: no seam op reaches an undelivered kind (every caller is whole-file gated) — the format gives it a code
        DeliveryError::NotDelivered => OpError::new(error::OP_INTERNAL),
        DeliveryError::DestDir(d) => dest_error(d),
    }
}

/// `path.outside_root{path: destDir}`: every refused `destDir`.
pub(crate) fn dest_error(d: DestDirRejected) -> OpError {
    OpError::new(error::PATH_OUTSIDE_ROOT).with("path", d.dest_dir)
}
