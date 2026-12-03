//! Creating a Variables file (shared by `vars.file.new` and `varsets.save`).

use mda_core::model::ArtifactModel;
use mda_core::naming::default_stem;

use crate::artifact::{bad_path, no_dot_below_root, segments};
use crate::artifact_write::WriteResponse;
use crate::command::ExecutionContext;
use crate::location::physical;
use crate::{ArtifactType, OpError};

/// Create `<dir>/<slug(title)>.md` from `model`, never overwriting (`file.exists`). `dir` defaults
/// to `Variables` and must be it or under it. Shared with `varsets.save` (W5b).
pub(crate) fn create_variables_file(
    cx: &ExecutionContext<'_>,
    dir: Option<&str>,
    model: ArtifactModel,
) -> Result<WriteResponse, OpError> {
    let dir = dir.unwrap_or(ArtifactType::Variables.info().dir);
    let segs = segments(dir).map_err(|()| bad_path(dir))?;
    if segs.first() != Some(&ArtifactType::Variables.info().dir) {
        return Err(bad_path(dir));
    }
    let at = physical(cx, dir)?;
    no_dot_below_root(cx, &at.place, &at.rel, dir)?;
    let stem = default_stem(&model.title);
    let path = format!("{dir}/{stem}.md");
    cx.services.artifacts.creator().create(cx, &path, &model)
}
