//! Reading one artifact.

use crate::OpError;
use crate::artifact::{ReadRequest, ReadResponse, load_at, locate_generic};
use crate::command::ExecutionContext;

/// Reads and parses one artifact. Pattern: Facade (use-case; stateless).
///
/// # Examples
///
/// ```
/// let _s = mda_ops::services::artifact::ArtifactReaderService;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct ArtifactReaderService;

impl ArtifactReaderService {
    /// `artifact.read`.
    pub fn read(
        &self,
        cx: &ExecutionContext<'_>,
        req: ReadRequest,
    ) -> Result<ReadResponse, OpError> {
        load_at(cx, &locate_generic(cx, &req.path)?)
    }
}
