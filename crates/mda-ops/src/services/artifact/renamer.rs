//! Renaming one artifact.

use std::path::Path;

use mda_core::edit::{DocumentEdit, UpdateDocument};
use mda_core::hash::ContentHash;
use mda_vault::{Root, VaultError};

use super::CaseCollisionRule;
use crate::artifact::{
    MAX_ARTIFACT_BYTES, artifact_path, bad_path, check_dirs, generic_path, locate, mid_dirs,
    no_dot_below_root, segments,
};
use crate::artifact_rename::{RenameRequest, RenameResponse, UpdatedIndex};
use crate::command::ExecutionContext;
use crate::events::DomainEvent;
use crate::location::{Resolved, map};
use crate::{OpError, error};

/// Renames one artifact without clobbering, publishing the rename. Pattern: Facade (use-case;
/// stateless).
///
/// # Examples
///
/// ```
/// let _s = mda_ops::services::artifact::ArtifactRenamer;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct ArtifactRenamer;

impl ArtifactRenamer {
    /// `artifact.rename`: refuse before any write, then move without clobbering.
    pub fn rename(
        &self,
        cx: &ExecutionContext<'_>,
        req: RenameRequest,
    ) -> Result<RenameResponse, OpError> {
        if req.model.is_some() {
            generic_path(&req.path)?;
        }
        let edit = req.model.map(|model| UpdateDocument { model });
        self.rename_with(
            cx,
            &req.path,
            &req.new_path,
            &req.expected_hash,
            req.update_links,
            edit.as_ref().map(|e| e as &dyn DocumentEdit),
        )
    }

    /// Move `path` to `new` (same type dir), its bytes verbatim or — with `edit` — the edit's
    /// output published in the same `rename_new`, so the content and the name change together.
    pub fn rename_with(
        &self,
        cx: &ExecutionContext<'_>,
        path: &str,
        new: &str,
        expected_hash: &str,
        update_links: bool,
        edit: Option<&dyn DocumentEdit>,
    ) -> Result<RenameResponse, OpError> {
        let r = locate(cx, path)?;
        let root = &r.place.root;
        let new_rel = self.guard_target(cx, &r, path, new)?;
        let hash_of = ContentHash::from_hex(expected_hash);
        let store = cx.services.stores.store(root);
        let bytes = match edit {
            // Verbatim: the file is never parsed; `rename_new` does the one hash check.
            None => None,
            // Same guards as `artifact.update`; type mismatch names the old path, as there.
            Some(e) => Some(cx.services.artifacts.rewriter().prepare(
                cx,
                &r,
                new,
                expected_hash,
                e,
            )?),
        };
        let same = r.rel.rsplit('/').next();
        CaseCollisionRule.judge_at(&*store, &new_rel, new, same)?;
        store
            .rename_new(
                Path::new(&r.rel),
                Path::new(&new_rel),
                &hash_of,
                bytes.as_deref().map(str::as_bytes),
                MAX_ARTIFACT_BYTES,
            )
            .map_err(|e| rename_err(cx, root, &r, &new_rel, new, e))?;
        let hash = bytes.map_or_else(
            || expected_hash.to_owned(),
            |t| ContentHash::of(t.as_bytes()).as_str().to_owned(),
        );
        let event = |ev| cx.services.events.publish(&ev, cx);
        event(DomainEvent::ArtifactWritten {
            path: new.to_owned(),
            hash: hash.clone(),
        });
        let outcome = event(DomainEvent::ArtifactRenamed {
            place: r.place.clone(),
            old: path.to_owned(),
            new: new.to_owned(),
            update_links,
        });
        // `None` vs `[]` is the request's, not the outcome's.
        let updated = outcome
            .updated
            .into_iter()
            .map(|(path, hash)| UpdatedIndex { path, hash })
            .collect();
        Ok(RenameResponse {
            path: new.to_owned(),
            hash,
            warnings: outcome.warnings,
            updated_indexes: update_links.then_some(updated),
        })
    }

    /// Move `moved` back to `original` (the undo of a rename): bytes verbatim, hash-checked, never
    /// clobbering and contained like any rename, but with no name rules — the original name was
    /// already there, whatever today's rules say of it.
    pub(crate) fn restore(
        &self,
        cx: &ExecutionContext<'_>,
        moved: &str,
        original: &str,
        hash: &str,
    ) -> Result<(), OpError> {
        let r = locate(cx, moved)?;
        let rel = map(r.ty, &r.place, original)?;
        cx.services
            .stores
            .store(&r.place.root)
            .rename_new(
                Path::new(&r.rel),
                Path::new(&rel),
                &ContentHash::from_hex(hash),
                None,
                MAX_ARTIFACT_BYTES,
            )
            .map_err(|e| rename_err(cx, &r.place.root, &r, &rel, original, e))?;
        cx.services.events.publish(
            &DomainEvent::ArtifactRenamed {
                place: r.place.clone(),
                old: moved.to_owned(),
                new: original.to_owned(),
                update_links: false,
            },
            cx,
        );
        Ok(())
    }

    /// Every refusal of the target name, before any write; the target's store path.
    fn guard_target(
        &self,
        cx: &ExecutionContext<'_>,
        r: &Resolved,
        path: &str,
        new: &str,
    ) -> Result<String, OpError> {
        let (root, t) = (&r.place.root, r.ty);
        // Same type dir; `newPath` maps against the SAME place (resolved once) and passes the same
        // guards: `.md` path rule, dot rule at a root location, canonical dot check.
        if artifact_path(new)? != t || new.split('/').next() != path.split('/').next() {
            return Err(bad_path(new));
        }
        let new_rel = map(t, &r.place, new)?;
        no_dot_below_root(cx, &r.place, &new_rel, new)?;
        let new_segs = segments(new).map_err(|()| bad_path(new))?;
        check_dirs(cx, &r.place, t.info().dir, mid_dirs(&new_segs))?;
        let stem = new.rsplit('/').next().and_then(|f| f.strip_suffix(".md"));
        mda_core::naming::rules::STEM_RULES.judge(stem.unwrap_or_default())?;
        if new == path {
            return Err(OpError::new(error::OP_BAD_REQUEST).with("reason", "same_path"));
        }
        // Type-dir pin: canonical, so a symlinked type dir works, an in-vault symlink to another type
        // dir does not; a symlink out of the vault is `contain`'s own `path.outside_root`.
        let store = cx.services.stores.store(root);
        let pin = |rel: &Path| {
            store
                .canonical(rel)
                .map_err(|e| cx.services.errors.at_virtual(e, root, new))
        };
        let dir_abs = pin(Path::new(r.place.base.as_deref().unwrap_or_default()))?;
        let new_abs = pin(Path::new(&new_rel))?;
        if !new_abs.starts_with(&dir_abs) {
            return Err(bad_path(new));
        }
        Ok(new_rel)
    }
}

/// A `rename_new` error with virtual paths (D-1): `Exists` names the target (plus `actual`); any
/// other error names the target when it carries the target's physical path, else the source.
fn rename_err(
    cx: &ExecutionContext<'_>,
    root: &Root,
    r: &Resolved,
    new_rel: &str,
    new: &str,
    e: VaultError,
) -> OpError {
    let store = cx.services.stores.store(root);
    cx.services
        .errors
        .renamed(&*store, root, &r.virt, new_rel, new, e)
}
