//! What `plan` and `apply` share: the one source walk and the virtual → target mapping (D-9, D-19).

use std::path::Path;

use mda_core::hash::ContentHash;
use mda_core::ports::{StoreError, WalkMode};
use mda_core::registry::ArtifactType;

use crate::OpError;
use crate::artifact::{MAX_ARTIFACT_BYTES, no_dot_below_root};
use crate::command::ExecutionContext;
use crate::error::{ARTIFACT_BAD_PATH, MOVE_BAD_PATH, MOVE_LEFT_BEHIND};
use crate::location::{Place, map};
use crate::vars::to_virtual;

/// One source file, retained whole: the walk is the only read of it (D-9).
#[derive(Debug)]
pub(crate) struct Src {
    /// Physical vault-relative path in the source place.
    pub rel: String,
    /// The virtual path the client sees.
    pub virt: String,
    pub bytes: Vec<u8>,
}

/// The `file.conflict` error for a buffer whose hash is not the planned one.
pub(crate) fn conflict(virt: &str, expected: &str, actual: &str) -> OpError {
    OpError::new(crate::error::FILE_CONFLICT)
        .with("path", virt)
        .with("expected", expected)
        .with("actual", actual)
}

/// The hex content hash of `bytes` (the plan's and the copies' form).
pub(crate) fn hash_of(bytes: &[u8]) -> String {
    ContentHash::of(bytes).as_str().to_owned()
}

/// Walk the source place once (`VaultWalk`, move mode), sorted by virtual path. Any per-file error refuses
/// the call; the count of entries a move leaves behind is returned.
pub(crate) fn walk_source(
    cx: &ExecutionContext<'_>,
    t: ArtifactType,
    place: &Place,
) -> Result<(Vec<Src>, usize), OpError> {
    let base = place.base.as_deref();
    let errors = &cx.services.errors;
    let mut out = Vec::new();
    let mut first_err: Option<OpError> = None;
    let left = cx
        .services
        .stores
        .walker(std::slice::from_ref(&place.root))
        .walk(
            &[(0, base.unwrap_or(""))],
            MAX_ARTIFACT_BYTES,
            WalkMode::Move,
            &mut |_, rel, res| {
                let virt = to_virtual(t, base, rel);
                match res {
                    Ok(bytes) => out.push(Src {
                        rel: rel.to_owned(),
                        virt,
                        bytes,
                    }),
                    Err(e) => {
                        first_err.get_or_insert(errors.at_virtual(e, &place.root, &virt));
                    }
                }
            },
        )
        .map_err(|e| errors.at_root(e, &place.root))?;
    if let Some(e) = first_err {
        return Err(e);
    }
    out.sort_by(|a, b| a.virt.cmp(&b.virt));
    Ok((out, left))
}

/// The `move.left_behind` warning, when something stays.
pub(crate) fn left_warning(left: usize) -> Option<OpError> {
    (left > 0).then(|| OpError::new(MOVE_LEFT_BEHIND).with("count", left.to_string()))
}

/// The physical path of `virt` in the target `place`. The mapping's `artifact.bad_path` (a
/// `.`-segment headed for a root location, string-level or through a symlink) is `move.bad_path`.
pub(crate) fn target_rel(
    cx: &ExecutionContext<'_>,
    t: ArtifactType,
    place: &Place,
    virt: &str,
) -> Result<String, OpError> {
    let remap = |e: OpError| {
        if e.code == ARTIFACT_BAD_PATH {
            OpError::new(MOVE_BAD_PATH).with("path", virt)
        } else {
            e
        }
    };
    let rel = map(t, place, virt).map_err(remap)?;
    no_dot_below_root(cx, place, &rel, virt).map_err(remap)?;
    Ok(rel)
}

/// Does anything already sit at `rel` in `place`? `len` contains first (a dangling or escaping
/// symlink is its error, as `contain` was); a file or any non-file entry is occupied, only
/// `NotFound` is free.
pub(crate) fn occupied(
    cx: &ExecutionContext<'_>,
    place: &Place,
    rel: &str,
    virt: &str,
) -> Result<bool, OpError> {
    match cx.services.stores.store(&place.root).len(Path::new(rel)) {
        Ok(_) | Err(StoreError::NotRegular { .. }) => Ok(true),
        Err(e @ StoreError::OutsideRoot { .. }) => {
            Err(cx.services.errors.at_virtual(e, &place.root, virt))
        }
        // anything else (ENOTDIR under a file, not found) leaves the name free, as before
        Err(_) => Ok(false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::location::Place;

    /// A target path under a regular file is free (plan still returns), as before the port move.
    #[test]
    fn target_under_a_file_is_free() {
        crate::services::memory::run("occupied-enotdir", |cx, _| {
            let dir = std::env::temp_dir().join(format!("mda-occ-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("f"), b"x").unwrap();
            let root = crate::Root::new(&dir).unwrap();
            let place = Place { root, base: None };
            // fs stores in a real-disk context
            let fs = crate::services::Services::fs(None);
            let fx = crate::testing::Fixture::new(Some(place.root.clone()));
            let r = fx.with(|fcx| occupied(fcx, &place, "f/child.md", "v"));
            let _ = &fs;
            let _ = std::fs::remove_dir_all(dir);
            let _ = cx;
            assert!(matches!(r, Ok(false)), "{r:?}");
        });
    }
}
