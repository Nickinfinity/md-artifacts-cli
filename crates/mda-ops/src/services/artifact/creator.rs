//! Creating one artifact.

use std::path::Path;

use mda_core::document::DocumentWriter;
use mda_core::model::ArtifactModel;

use super::{CaseCollisionRule, TitleCheck};
use crate::OpError;
use crate::artifact::{bad_path, check_dirs, locate_generic, mid_dirs, segments};
use crate::artifact_write::{WriteResponse, map_serialize, max_bytes, written};
use crate::command::ExecutionContext;
use crate::events::DomainEvent;

/// Creates one artifact: the one name-creating write path. Pattern: Facade (use-case; stateless).
///
/// # Examples
///
/// ```
/// let _s = mda_ops::services::artifact::ArtifactCreator;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct ArtifactCreator;

impl ArtifactCreator {
    /// Write `model` as a new note at the virtual path `virt`.
    pub fn create(
        &self,
        cx: &ExecutionContext<'_>,
        virt: &str,
        model: &ArtifactModel,
    ) -> Result<WriteResponse, OpError> {
        let r = locate_generic(cx, virt)?;
        let root = &r.place.root;
        if r.ty != model.artifact_type {
            return Err(bad_path(virt));
        }
        // D-7/D-8: only the last segment's stem is name-checked, and only on a new name; new
        // directory segments (D-28) are checked first.
        let segs = segments(virt).map_err(|()| bad_path(virt))?;
        check_dirs(cx, &r.place, r.ty.info().dir, mid_dirs(&segs))?;
        let file = virt.rsplit('/').next().unwrap_or_default();
        mda_core::naming::rules::STEM_RULES.judge(file.strip_suffix(".md").unwrap_or(file))?;
        let text = DocumentWriter::new()
            .write(model, max_bytes())
            .map_err(|e| map_serialize(e, virt))?;
        // The outgoing H1 is the model's title, compared literally (D-96); before any I/O.
        TitleCheck::refuse(virt, Some(&model.title))?;
        let rel = Path::new(&r.rel);
        let store = cx.services.stores.store(root);
        CaseCollisionRule.judge_at(&*store, &r.rel, virt, None)?;
        store.create_new(rel, text.as_bytes()).map_err(|e| {
            cx.services
                .errors
                .exists_actual(&*cx.services.stores.store(root), root, rel, virt, e)
        })?;
        let out = written(virt.to_owned(), &text);
        cx.services.events.publish(
            &DomainEvent::ArtifactWritten {
                path: out.path.clone(),
                hash: out.hash.clone(),
            },
            cx,
        );
        Ok(out)
    }
}
