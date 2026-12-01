//! `types.move.apply`'s copy → verify → switch → delete steps (D-9, D-18). Every step before the
//! switch undoes only this call's copies; after it nothing is undone.

use std::collections::BTreeMap;
use std::path::Path;

use mda_core::hash::ContentHash;
use mda_core::ports::StoreError;

use super::shared::{Src, hash_of};
use crate::Root;
use crate::artifact::{MAX_ARTIFACT_BYTES, artifact_path, bad_path};
use crate::command::ExecutionContext;
use crate::error::{
    FILE_CONFLICT, MOVE_OVERLAP, MOVE_PLAN_STALE, MOVE_SOURCE_KEPT, MOVE_TARGET_EXISTS,
    OP_BAD_REQUEST,
};
use crate::location::Place;
use crate::scope::{FileRef, MAX_APPLY_FILES};
use crate::{ArtifactType, OpError};

/// A target dir inside a root source in the same vault would be walked into itself.
pub(super) fn overlap(src: &Place, target: &Place) -> Result<(), OpError> {
    match (&src.base, &target.base) {
        (None, Some(d)) if src.root.path() == target.root.path() => {
            Err(OpError::new(MOVE_OVERLAP).with("dir", d.as_str()))
        }
        _ => Ok(()),
    }
}

/// Cap, duplicates, and every path virtual and of `t`, before any I/O.
pub(super) fn bounds(t: ArtifactType, files: &[FileRef]) -> Result<(), OpError> {
    let bad = |reason: &str| OpError::new(OP_BAD_REQUEST).with("reason", reason);
    if files.len() > MAX_APPLY_FILES {
        return Err(bad("at most 10000 files"));
    }
    let mut seen = std::collections::BTreeSet::new();
    for f in files {
        if artifact_path(&f.path)? != t {
            return Err(bad_path(&f.path));
        }
        if !seen.insert(f.path.as_str()) {
            return Err(bad("duplicate path"));
        }
    }
    Ok(())
}

/// The re-walked set must be the planned set (`move.plan_stale` names the first difference in
/// sorted order), and every buffer must hash to what the plan read (`file.conflict`).
pub(super) fn matches_plan(files: &[Src], planned: &[FileRef]) -> Result<(), OpError> {
    let want: BTreeMap<&str, &str> = planned
        .iter()
        .map(|f| (f.path.as_str(), f.hash.as_str()))
        .collect();
    let have: BTreeMap<&str, &Src> = files.iter().map(|s| (s.virt.as_str(), s)).collect();
    let stale = want
        .keys()
        .filter(|k| !have.contains_key(**k))
        .chain(have.keys().filter(|k| !want.contains_key(**k)))
        .min();
    if let Some(p) = stale {
        return Err(OpError::new(MOVE_PLAN_STALE).with("path", *p));
    }
    for s in files {
        let actual = hash_of(&s.bytes);
        match want.get(s.virt.as_str()) {
            Some(h) if *h == actual => {}
            Some(h) => return Err(conflict(&s.virt, h, &actual)),
            None => return Err(OpError::new(MOVE_PLAN_STALE).with("path", s.virt.as_str())),
        }
    }
    Ok(())
}

fn conflict(virt: &str, expected: &str, actual: &str) -> OpError {
    OpError::new(FILE_CONFLICT)
        .with("path", virt)
        .with("expected", expected)
        .with("actual", actual)
}

/// Copy every retained buffer (never overwriting), then read each copy back and compare its hash.
/// On any failure this call's copies are removed.
pub(super) fn copy_verified(
    cx: &ExecutionContext<'_>,
    target: &Place,
    files: &[Src],
    rels: &[String],
) -> Result<Vec<(String, String)>, OpError> {
    let mut made: Vec<(String, String)> = Vec::new();
    let res = copy_all(cx, target, files, rels, &mut made);
    if res.is_err() {
        undo(cx, &target.root, &made);
    }
    res.map(|()| made)
}

fn copy_all(
    cx: &ExecutionContext<'_>,
    target: &Place,
    files: &[Src],
    rels: &[String],
    made: &mut Vec<(String, String)>,
) -> Result<(), OpError> {
    let store = cx.services.stores.store(&target.root);
    for (s, rel) in files.iter().zip(rels) {
        match store.create_new(Path::new(rel), &s.bytes) {
            Ok(()) => made.push((rel.clone(), hash_of(&s.bytes))),
            Err(StoreError::Exists { .. }) => {
                return Err(OpError::new(MOVE_TARGET_EXISTS).with("path", s.virt.as_str()));
            }
            Err(e) => return Err(cx.services.errors.at_virtual(e, &target.root, &s.virt)),
        }
    }
    for ((rel, hash), s) in made.iter().zip(files) {
        let back = store
            .read(Path::new(rel), MAX_ARTIFACT_BYTES)
            .map_err(|e| cx.services.errors.at_virtual(e, &target.root, &s.virt))?;
        let actual = hash_of(&back);
        if actual != *hash {
            return Err(conflict(&s.virt, hash, &actual));
        }
    }
    Ok(())
}

/// Delete this call's copies, hash-checked. A copy that cannot be removed stays (logged).
// ponytail: a stuck copy is only logged; an error carries no warnings — add a channel if it bites
fn undo(cx: &ExecutionContext<'_>, root: &Root, made: &[(String, String)]) {
    let store = cx.services.stores.store(root);
    for (rel, hash) in made {
        let hash = ContentHash::from_hex(hash);
        if let Err(e) = store.delete(Path::new(rel), &hash, MAX_ARTIFACT_BYTES) {
            log::warn!("move: copy {rel} left in place: {e}");
        }
    }
}

/// After the switch: delete each source, hash-checked. A failure is a `move.source_kept` warning.
pub(super) fn delete_sources(
    cx: &ExecutionContext<'_>,
    src: &Place,
    files: &[Src],
) -> Vec<OpError> {
    let store = cx.services.stores.store(&src.root);
    files
        .iter()
        .filter(|s| {
            let hash = ContentHash::of(&s.bytes);
            store
                .delete(Path::new(&s.rel), &hash, MAX_ARTIFACT_BYTES)
                .is_err()
        })
        .map(|s| OpError::new(MOVE_SOURCE_KEPT).with("path", s.virt.as_str()))
        .collect()
}

/// Undo hook for the caller when the machine-file write fails.
pub(super) fn rollback(cx: &ExecutionContext<'_>, target: &Place, made: &[(String, String)]) {
    undo(cx, &target.root, made);
}
