//! Error mapping and small helpers shared by the write ops.

use mda_core::document::{PatchError, SerializeError};
use mda_core::error::Refusal;
use mda_core::hash::ContentHash;

use super::WriteResponse;
use crate::artifact::MAX_ARTIFACT_BYTES;
use crate::{OpError, error};

/// `file.too_large` when `size` exceeds the read limit: the engine never writes a file its own
/// `read_bounded` would refuse.
pub(crate) fn too_large(path: &str, size: usize) -> Result<(), OpError> {
    if size > max_bytes() {
        return Err(OpError::new(error::FILE_TOO_LARGE)
            .with("path", path)
            .with("size", size.to_string())
            .with("max", MAX_ARTIFACT_BYTES.to_string()));
    }
    Ok(())
}

pub(crate) fn max_bytes() -> usize {
    usize::try_from(MAX_ARTIFACT_BYTES).unwrap_or(usize::MAX)
}

pub(crate) fn map_serialize(e: SerializeError, path: &str) -> OpError {
    match e {
        SerializeError::Vars(v) => OpError {
            code: v.code,
            params: v.params,
        },
        SerializeError::Vks(u) => OpError::new(error::VKS_UNREPRESENTABLE)
            .with("var", u.var)
            .with("reason", u.reason.as_str()),
        SerializeError::Field { field, reason } => OpError::new(error::ARTIFACT_UNREPRESENTABLE)
            .with("field", field)
            .with("reason", reason.as_str()),
        SerializeError::TooLarge { size } => OpError::new(error::FILE_TOO_LARGE)
            .with("path", path)
            .with("size", size.to_string())
            .with("max", MAX_ARTIFACT_BYTES.to_string()),
        SerializeError::Unsupported(t) => {
            OpError::new(error::ARTIFACT_UNSUPPORTED_TYPE).with("type", t.as_str())
        }
    }
}

pub(crate) fn map_patch(e: PatchError) -> OpError {
    match e {
        PatchError::Refused(r) => not_serializable(r),
        PatchError::BlockNotFound(i) => OpError::new(error::ARTIFACT_BLOCK_NOT_FOUND)
            .with("block", i.map_or_else(String::new, |i| i.to_string())),
        PatchError::Unrepresentable(f) => OpError::new(error::ARTIFACT_UNREPRESENTABLE)
            .with("field", f)
            .with("reason", "round_trip"),
        PatchError::Unsupported(t) => {
            OpError::new(error::ARTIFACT_UNSUPPORTED_TYPE).with("type", t.as_str())
        }
    }
}

pub(crate) fn not_serializable(r: Refusal) -> OpError {
    OpError::new(error::ARTIFACT_NOT_SERIALIZABLE).with("reason", r.as_str())
}

pub(crate) fn written(path: String, text: &str) -> WriteResponse {
    WriteResponse {
        hash: ContentHash::of(text.as_bytes()).as_str().to_owned(),
        path,
        warnings: vec![],
    }
}
