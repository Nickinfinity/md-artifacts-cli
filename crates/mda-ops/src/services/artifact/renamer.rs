//! Renaming one artifact.

use std::path::Path;

use mda_core::edit::UpdateDocument;
use mda_core::hash::ContentHash;
use mda_vault::{Root, VaultError};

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
        let r = locate(cx, &req.path)?;
        let (root, t) = (&r.place.root, r.ty);
        let new = req.new_path.as_str();
        // Same type dir; `newPath` maps against the SAME place (resolved once) and passes the same
        // guards: `.md` path rule, dot rule at a root location, canonical dot check.
        if artifact_path(new)? != t || new.split('/').next() != req.path.split('/').next() {
            return Err(bad_path(new));
        }
        let new_rel = map(t, &r.place, new)?;
        no_dot_below_root(cx, &r.place, &new_rel, new)?;
        let new_segs = segments(new).map_err(|()| bad_path(new))?;
        check_dirs(cx, &r.place, mid_dirs(&new_segs))?;
        let stem = new.rsplit('/').next().and_then(|f| f.strip_suffix(".md"));
        mda_core::naming::rules::STEM_RULES.judge(stem.unwrap_or_default())?;
        if new == req.path {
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
        let hash_of = ContentHash::from_hex(&req.expected_hash);
        let store = cx.services.stores.store(root);
        let hash = match req.model {
            None => {
                // Verbatim: the file is never parsed; `rename_new` does the one hash check.
                store
                    .rename_new(
                        Path::new(&r.rel),
                        Path::new(&new_rel),
                        &hash_of,
                        None,
                        MAX_ARTIFACT_BYTES,
                    )
                    .map_err(|e| rename_err(cx, root, &r, &new_rel, new, e))?;
                req.expected_hash
            }
            Some(model) => {
                // Same guards as `artifact.update`; type mismatch names the old path, as there.
                let edit = UpdateDocument { model };
                let text = cx.services.artifacts.rewriter().prepare(
                    cx,
                    &r,
                    new,
                    &req.expected_hash,
                    &edit,
                )?;
                store
                    .rename_new(
                        Path::new(&r.rel),
                        Path::new(&new_rel),
                        &hash_of,
                        Some(text.as_bytes()),
                        MAX_ARTIFACT_BYTES,
                    )
                    .map_err(|e| rename_err(cx, root, &r, &new_rel, new, e))?;
                ContentHash::of(text.as_bytes()).as_str().to_owned()
            }
        };
        let event = |ev| cx.services.events.publish(&ev, cx);
        event(DomainEvent::ArtifactWritten {
            path: req.new_path.clone(),
            hash: hash.clone(),
        });
        let outcome = event(DomainEvent::ArtifactRenamed {
            place: r.place.clone(),
            old: req.path,
            new: req.new_path.clone(),
            update_links: req.update_links,
        });
        // `None` vs `[]` is the request's, not the outcome's.
        let updated = outcome
            .updated
            .into_iter()
            .map(|(path, hash)| UpdatedIndex { path, hash })
            .collect();
        Ok(RenameResponse {
            path: req.new_path,
            hash,
            warnings: outcome.warnings,
            updated_indexes: req.update_links.then_some(updated),
        })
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
