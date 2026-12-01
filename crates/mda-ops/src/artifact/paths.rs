//! The artifact path rules, pure and before any I/O: segments, type, name checks, the dot rule.

use std::path::{Path, PathBuf};

use mda_core::naming::{NameError, validate_dir_segment};
use mda_core::ports::{ArtifactReader, DirState, StoreError};
use mda_core::registry::{ArtifactType, Format, type_for_dir};
use mda_vault::Root;
use mda_vault::adapters::Containment;

use crate::command::ExecutionContext;
use crate::error::ErrorTranslator;
use crate::location::Place;
use crate::{OpError, error};

/// String-level path rule (reject, never sanitise): every `/` segment non-empty, not `.`/`..`,
/// no `\\`, no NUL. Runs before any I/O; containment is re-checked by the vault on the real path.
pub(crate) fn segments(p: &str) -> Result<Vec<&str>, ()> {
    let segs: Vec<&str> = p.split('/').collect();
    let ok = segs
        .iter()
        .all(|s| !s.is_empty() && *s != "." && *s != ".." && !s.contains(['\\', '\0']));
    if ok { Ok(segs) } else { Err(()) }
}

pub(crate) fn bad_path(p: &str) -> OpError {
    OpError::new(error::ARTIFACT_BAD_PATH).with("path", p)
}

/// D-28: every new directory segment below a resolved place's base (or the vault root) passes
/// `validate_dir_segment`. The pure check runs first (no filesystem touch); `Reserved` is always
/// refused, any other failure only when the directory does not already exist (a Finder-made NFD
/// folder keeps its files, D-8).
pub(crate) fn check_dirs(
    cx: &ExecutionContext<'_>,
    place: &Place,
    dirs: &[&str],
) -> Result<(), OpError> {
    check_dirs_in(
        &*cx.services.stores.store(&place.root),
        place.base.as_deref(),
        dirs,
    )
}

/// `check_dirs` over the filesystem store, for the groups still on the old call (B: index, vars;
/// C1: leetcode_create) until they pass `cx`; deleted with the last of them.
pub(crate) fn check_dirs_at(place: &Place, dirs: &[&str]) -> Result<(), OpError> {
    use crate::services::{FsStoreFactory, StoreFactory};
    check_dirs_in(
        &*FsStoreFactory.store(&place.root),
        place.base.as_deref(),
        dirs,
    )
}

fn check_dirs_in(
    store: &dyn ArtifactReader,
    base: Option<&str>,
    dirs: &[&str],
) -> Result<(), OpError> {
    let mut prefix = base.unwrap_or_default().to_string();
    for sk in dirs {
        if !prefix.is_empty() {
            prefix.push('/');
        }
        prefix.push_str(sk);
        let Err(e) = validate_dir_segment(sk) else {
            continue;
        };
        if e == NameError::Reserved || store.dir_state(Path::new(&prefix)) != DirState::Present {
            return Err(OpError::from(e).with("segment", *sk));
        }
    }
    Ok(())
}

/// The segments strictly between the type dir (first) and the file (last) of `segs`.
pub(crate) fn mid_dirs<'a>(segs: &'a [&'a str]) -> &'a [&'a str] {
    segs.split_first()
        .and_then(|(_, r)| r.split_last())
        .map_or(&[], |(_, m)| m)
}

/// The artifact path rule (before any I/O): `<TypeDir>/<rel>.md`, every segment valid. Returns the
/// type of the directory the path is in.
pub(crate) fn artifact_path(p: &str) -> Result<ArtifactType, OpError> {
    let segs = segments(p).map_err(|()| bad_path(p))?;
    match segs.first().and_then(|d| type_for_dir(d)) {
        Some(t) if segs.len() >= 2 && p.ends_with(".md") => Ok(t),
        _ => Err(bad_path(p)),
    }
}

/// The generic ops parse the artifact format; a type in another format (LeetCode) is refused by
/// type, pure, before any I/O. Delete, verbatim rename, tree and `naming.check` skip this.
pub(crate) fn generic_type(t: ArtifactType) -> Result<ArtifactType, OpError> {
    if t.info().format == Format::Artifact {
        Ok(t)
    } else {
        Err(OpError::new(error::ARTIFACT_UNSUPPORTED_TYPE).with("type", t.as_str()))
    }
}

/// `artifact_path` then `generic_type`: the path rule first, so a bad path stays `bad_path`.
pub(crate) fn generic_path(p: &str) -> Result<ArtifactType, OpError> {
    generic_type(artifact_path(p)?)
}

/// The `leetcode.*` path rule (before any I/O): `artifact_path`, then the type's format must be
/// LeetCode, else `artifact.bad_path` (the inverse of `generic_path`).
pub(crate) fn leetcode_path(p: &str) -> Result<ArtifactType, OpError> {
    match artifact_path(p)? {
        t if t.info().format == Format::LeetCode => Ok(t),
        _ => Err(bad_path(p)),
    }
}

/// The canonical (symlinks resolved), contained form of `rel` under `root`, for the identity pins
/// (the dot rule, the type-dir pin, the moved-file skip).
// shortcut: no storage port yields a canonical path (the ports speak relative paths), so this one
// helper asks the `Containment` adapter directly — one owner for the three pin sites; a
// `canonical` method on `ArtifactReader` retires it, at the W4c close.
pub(crate) fn canonical(root: &Root, rel: &Path) -> Result<PathBuf, StoreError> {
    Containment::new(root.clone()).resolve(rel)
}

/// At a root place, refuse a physical `rel` whose canonical form has a `.`-prefixed component.
pub(crate) fn no_dot_below_root(place: &Place, rel: &str, virt: &str) -> Result<(), OpError> {
    if place.base.is_some() {
        return Ok(());
    }
    let full = canonical(&place.root, Path::new(rel))
        .map_err(|e| ErrorTranslator.at_virtual(e, &place.root, virt))?;
    let dotted = full.strip_prefix(place.root.path()).is_ok_and(|p| {
        p.components()
            .any(|c| c.as_os_str().to_str().is_none_or(|s| s.starts_with('.')))
    });
    if dotted { Err(bad_path(virt)) } else { Ok(()) }
}
