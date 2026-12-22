//! The state of one `types.move.apply`: what is copied where.

use std::collections::BTreeMap;
use std::path::PathBuf;

use mda_vault::Location;
use mda_vault::config::MachineConfig;

use crate::artifact::{artifact_path, bad_path};
use crate::command::ExecutionContext;
use crate::error::{MOVE_OVERLAP, MOVE_PLAN_STALE, OP_BAD_REQUEST};
use crate::location::{Place, check_location, place_for, resolve};
use crate::scope::{FileRef, MAX_APPLY_FILES};
use crate::types_move::ApplyRequest;
use crate::types_move::shared::{Src, conflict, hash_of, target_rel, walk_source};
use crate::{ArtifactType, OpError};

/// The validated state of a move: source and target places and the planned files. Pattern: Value
/// Object (built once, then executed).
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_ops::services::type_move::MovePlan) {}
/// ```
pub struct MovePlan {
    /// Where the type's files are now.
    pub source: Place,
    /// Where they go.
    pub target: Place,
    /// The planned files (virtual path, hash).
    pub files: Vec<FileRef>,
    pub(super) artifact_type: ArtifactType,
    /// The machine config dir and the config read once: its hash guards the switch.
    pub(super) config_dir: PathBuf,
    pub(super) config: MachineConfig,
    pub(super) location: Option<Location>,
    /// The retained source buffers (the walk is the only read) and their target paths.
    pub(super) sources: Vec<Src>,
    pub(super) rels: Vec<String>,
    /// Entries a move leaves behind.
    pub(super) left: usize,
}

impl MovePlan {
    /// Validate `req` and resolve both places; every check runs before the first write.
    pub fn build(cx: &ExecutionContext<'_>, req: &ApplyRequest) -> Result<Self, OpError> {
        let t = req.artifact_type;
        let (config_dir, config) = crate::vault::machine(cx)?;
        let location = req.to.to_location(t)?;
        check_location(cx, &config, t, location.as_ref())?;
        let target = place_for(cx, t, location.as_ref())?;
        let source = resolve(cx, t)?; // kept: after the switch `resolve` points at the target
        overlap(&source, &target)?;
        bounds(t, &req.files)?;
        let (sources, left) = walk_source(cx, t, &source)?;
        matches_plan(&sources, &req.files)?;
        let rels = sources
            .iter()
            .map(|s| target_rel(cx, t, &target, &s.virt))
            .collect::<Result<Vec<_>, _>>()?;
        let files = sources
            .iter()
            .map(|s| FileRef {
                path: s.virt.clone(),
                hash: hash_of(&s.bytes),
            })
            .collect();
        Ok(Self {
            source,
            target,
            files,
            artifact_type: t,
            config_dir,
            config,
            location,
            sources,
            rels,
            left,
        })
    }
}

/// A target dir inside a root source in the same vault would be walked into itself.
fn overlap(src: &Place, target: &Place) -> Result<(), OpError> {
    match (&src.base, &target.base) {
        (None, Some(d)) if src.root.path() == target.root.path() => {
            Err(OpError::new(MOVE_OVERLAP).with("dir", d.as_str()))
        }
        _ => Ok(()),
    }
}

/// Cap, duplicates, and every path virtual and of `t`, before any I/O.
fn bounds(t: ArtifactType, files: &[FileRef]) -> Result<(), OpError> {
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
fn matches_plan(files: &[Src], planned: &[FileRef]) -> Result<(), OpError> {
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
