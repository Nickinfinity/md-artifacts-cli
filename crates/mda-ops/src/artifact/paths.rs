//! The artifact path rules, pure and before any I/O: segments, type, name checks, the dot rule.

use std::path::Path;

use mda_core::naming::rules::{NameRule, ReservedRule, SEGMENT_RULES};
use mda_core::ports::{ArtifactReader, DirState};
use mda_core::registry::{ArtifactType, Format, type_for_dir};

use crate::command::ExecutionContext;
use crate::location::Place;
use crate::services::artifact::CaseCollisionRule;
use crate::{OpError, error};

/// String-level path rule (reject, never sanitise): every `/` segment non-empty, not `.`/`..`,
/// no `\\`, no NUL. Runs before any I/O; containment is re-checked by the vault on the real path.
pub(crate) fn segments(p: &str) -> Result<Vec<&str>, ()> {
    mda_core::delivery::DestinationResolver::new()
        .segments(p)
        .ok_or(())
}

pub(crate) fn bad_path(p: &str) -> OpError {
    OpError::new(error::ARTIFACT_BAD_PATH).with("path", p)
}

/// D-28: every new directory segment below a resolved place's base (or the vault root) passes
/// `validate_dir_segment`. The pure check runs first (no filesystem touch); `Reserved` is always
/// refused, any other failure only when the directory does not already exist (a Finder-made NFD
/// folder keeps its files, D-8). W13 (D-186): a segment not present under exactly its name must
/// not fold equal to another entry of its parent (`CaseCollisionRule`, `file.exists{path}` naming
/// that entry under `type_dir`, the virtual type folder).
pub(crate) fn check_dirs(
    cx: &ExecutionContext<'_>,
    place: &Place,
    type_dir: &str,
    dirs: &[&str],
) -> Result<(), OpError> {
    check_dirs_in(
        &*cx.services.stores.store(&place.root),
        place.base.as_deref(),
        type_dir,
        dirs,
    )
}

fn check_dirs_in(
    store: &dyn ArtifactReader,
    base: Option<&str>,
    type_dir: &str,
    dirs: &[&str],
) -> Result<(), OpError> {
    let mut prefix = base.unwrap_or_default().to_string();
    let mut virt = type_dir.to_string();
    for sk in dirs {
        if !prefix.is_empty() {
            prefix.push('/');
        }
        prefix.push_str(sk);
        virt.push('/');
        virt.push_str(sk);
        if let Err(e) = SEGMENT_RULES.judge(sk) {
            // `reserved` is asked directly: the chain reports `CON .txt` as illegal_char first
            if ReservedRule.judge(sk).is_err()
                || store.dir_state(Path::new(&prefix)) != DirState::Present
            {
                return Err(OpError::from(e).with("segment", *sk));
            }
        }
        CaseCollisionRule.judge_dir_at(store, &prefix, &virt)?;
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

/// At a root place, refuse a physical `rel` whose canonical form has a `.`-prefixed component.
pub(crate) fn no_dot_below_root(
    cx: &ExecutionContext<'_>,
    place: &Place,
    rel: &str,
    virt: &str,
) -> Result<(), OpError> {
    if place.base.is_some() {
        return Ok(());
    }
    let store = cx.services.stores.store(&place.root);
    let at = |e| cx.services.errors.at_virtual(e, &place.root, virt);
    let full = store.canonical(Path::new(rel)).map_err(at)?;
    let base = store.canonical(Path::new("")).map_err(at)?;
    let dotted = full.strip_prefix(base).is_ok_and(|p| {
        p.components()
            .any(|c| c.as_os_str().to_str().is_none_or(|s| s.starts_with('.')))
    });
    if dotted { Err(bad_path(virt)) } else { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mda_core::ports::FileWriter as _;
    use mda_core::ports::memory::MemoryArtifactStore;

    /// 🔒 an existing directory is exempt from the segment rules except `reserved`, which the chain
    /// reports only after `illegal_char` for `CON .txt`.
    #[test]
    fn existing_dir_with_a_reserved_name_is_not_exempt() {
        let s = MemoryArtifactStore::new();
        for d in ["Templates/CON .txt", "Templates/My Dir"] {
            s.create_new(Path::new(&format!("{d}/a.md")), b"x").unwrap();
        }
        let ok = check_dirs_in(&s, Some("Templates"), "Templates", &["My Dir"]);
        assert!(ok.is_ok(), "{ok:?}");
        let e = check_dirs_in(&s, Some("Templates"), "Templates", &["CON .txt"]).unwrap_err();
        assert_eq!(e.code, "naming.illegal_char");
    }

    /// W13 (D-186): a new folder folding equal to a sibling folder is refused, named by its virtual
    /// path (the place base `Data/T` maps to the type dir `Templates`); a vault that already holds
    /// both spellings keeps using either, since only a segment absent under its exact name is judged.
    #[test]
    fn new_dir_folding_equal_to_a_sibling_is_refused() {
        let s = MemoryArtifactStore::new();
        for d in ["Data/T/claude", "Data/T/Both", "Data/T/both"] {
            s.create_new(Path::new(&format!("{d}/a.md")), b"x").unwrap();
        }
        let e = check_dirs_in(&s, Some("Data/T"), "Templates", &["Claude", "x"]).unwrap_err();
        assert_eq!(e.code, "file.exists");
        assert_eq!(e.params["path"], "Templates/claude");
        assert!(!e.params.contains_key("actual"), "a folder has no hash");
        for ok in [
            &["claude", "New"][..],
            &["Both"],
            &["both"],
            &["other", "Claude"],
        ] {
            assert!(
                check_dirs_in(&s, Some("Data/T"), "Templates", ok).is_ok(),
                "{ok:?}"
            );
        }
    }
}
