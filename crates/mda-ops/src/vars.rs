//! The Variables-file edit ops (`vars.*`, W5): create a file, set its tags, add / rename /
//! describe / delete sub-sets, add / rename / set / delete variables. Every edit but `file.new`
//! carries the hash the client last read and goes through the one rewrite path (X-12).

use crate::command::ExecutionContext;
use std::path::Path;

use mda_core::hash::ContentHash;
use mda_core::model::ArtifactModel;
use mda_core::naming::{default_stem, validate_stem};
use mda_core::parse::text::js_trim;
use mda_core::serialize::serialize;
use mda_core::variables::{self, EditError};

use crate::artifact::{
    artifact_path, bad_path, check_dirs_at, locate, no_dot_below_root, segments,
};
use crate::artifact_rewrite::rewrite_at;
use crate::artifact_write::{WriteResponse, map_serialize, max_bytes};
use crate::location::physical;
use crate::write_file::exists_actual;
use crate::{ArtifactType, OpError, error, index_create};

mod list;
mod requests;
mod scan;
pub use list::*;
pub use requests::*;
pub(crate) use scan::to_virtual;
pub(crate) use scan::{Scanned, scan, walk_types};

/// The one edit path: the file must sit under `Variables/` **and** parse as a Variables file (a
/// Snippet parked there must not be rewritten as vars), then `f` edits the model and `rewrite`
/// does the hash check, serialize + guard and atomic replace.
fn edit(
    cx: &ExecutionContext<'_>,
    path: &str,
    hash: &str,
    f: impl FnOnce(&mut ArtifactModel) -> Result<(), EditError>,
) -> Result<WriteResponse, OpError> {
    if artifact_path(path)? != ArtifactType::Variables {
        return Err(bad_path(path));
    }
    rewrite_at(cx, &locate(cx, path)?, hash, |cur| {
        if cur.frontmatter.artifact_type != ArtifactType::Variables {
            return Err(bad_path(path));
        }
        let mut m = variables::model_of(&cur)?;
        f(&mut m)?;
        Ok(m)
    })
}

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
    no_dot_below_root(&at.place, &at.rel, dir)?;
    check_dirs_at(&at.place, mid_dirs_of(&segs))?;
    let stem = default_stem(&model.title);
    validate_stem(&stem)?;
    let path = format!("{dir}/{stem}.md");
    let text = serialize(&model, max_bytes()).map_err(|e| map_serialize(e, &path))?;
    // `rel` is empty for `Variables` at a root location (the vault root itself).
    let phys = if at.rel.is_empty() {
        format!("{stem}.md")
    } else {
        format!("{}/{stem}.md", at.rel)
    };
    let (root, rel) = (&at.place.root, Path::new(&phys));
    cx.services
        .stores
        .store(root)
        .create_new(rel, text.as_bytes())
        .map_err(|e| exists_actual(cx, root, rel, &path, e))?;
    let hash = ContentHash::of(text.as_bytes()).as_str().to_owned();
    Ok(WriteResponse { path, hash })
}

/// `vars.file.new`: create a blank Variables file; never overwrites (`file.exists`).
///
/// # Examples
///
/// ```
/// use mda_ops::{Ctx, vars::{file_new, NewFileRequest}};
/// let req: NewFileRequest = serde_json::from_value(serde_json::json!({"title": "Dev"})).unwrap();
/// assert_eq!(mda_ops::command::with_ctx(&Ctx::new(None), |cx| file_new(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn file_new(cx: &ExecutionContext<'_>, req: NewFileRequest) -> Result<WriteResponse, OpError> {
    let title = js_trim(&req.title);
    if title.is_empty() {
        return Err(OpError::new(error::VARS_BAD_TITLE));
    }
    let mut model = index_create::model(ArtifactType::Variables, title);
    model.description = req.description;
    model.tags = req.tags;
    create_variables_file(cx, req.dir.as_deref(), model)
}

/// `vars.meta.tags`: replace the file's tags.
///
/// # Examples
///
/// ```
/// use mda_ops::{Ctx, vars::{meta_tags, TagsRequest}};
/// let req: TagsRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "tags": []})).unwrap();
/// assert_eq!(mda_ops::command::with_ctx(&Ctx::new(None), |cx| meta_tags(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn meta_tags(cx: &ExecutionContext<'_>, req: TagsRequest) -> Result<WriteResponse, OpError> {
    edit(cx, &req.path, &req.expected_hash, |m| {
        m.tags = req.tags;
        Ok(())
    })
}

/// `vars.subset.add`: append an empty sub-set.
///
/// # Examples
///
/// ```
/// use mda_ops::{Ctx, vars::{subset_add, SubsetAddRequest}};
/// let req: SubsetAddRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "heading": "P"})).unwrap();
/// assert_eq!(mda_ops::command::with_ctx(&Ctx::new(None), |cx| subset_add(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn subset_add(
    cx: &ExecutionContext<'_>,
    req: SubsetAddRequest,
) -> Result<WriteResponse, OpError> {
    edit(cx, &req.path, &req.expected_hash, |m| {
        variables::add_subset(m, &req.heading)
    })
}

/// `vars.subset.rename`: rename a sub-set.
///
/// # Examples
///
/// ```
/// use mda_ops::{Ctx, vars::{subset_rename, SubsetRenameRequest}};
/// let req: SubsetRenameRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "subset": {"index": 0, "heading": "A"}, "heading": "B"})).unwrap();
/// assert_eq!(mda_ops::command::with_ctx(&Ctx::new(None), |cx| subset_rename(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn subset_rename(
    cx: &ExecutionContext<'_>,
    req: SubsetRenameRequest,
) -> Result<WriteResponse, OpError> {
    edit(cx, &req.path, &req.expected_hash, |m| {
        variables::rename_subset(m, &req.subset, &req.heading)
    })
}

/// `vars.subset.describe`: set or remove a sub-set's description.
///
/// # Examples
///
/// ```
/// use mda_ops::{Ctx, vars::{subset_describe, SubsetDescribeRequest}};
/// let req: SubsetDescribeRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "subset": {"index": 0, "heading": "A"}, "description": "d"})).unwrap();
/// assert_eq!(mda_ops::command::with_ctx(&Ctx::new(None), |cx| subset_describe(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn subset_describe(
    cx: &ExecutionContext<'_>,
    req: SubsetDescribeRequest,
) -> Result<WriteResponse, OpError> {
    edit(cx, &req.path, &req.expected_hash, |m| {
        variables::describe_subset(m, &req.subset, &req.description)
    })
}

/// `vars.subset.delete`: delete a sub-set.
///
/// # Examples
///
/// ```
/// use mda_ops::{Ctx, vars::{subset_delete, SubsetDeleteRequest}};
/// let req: SubsetDeleteRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "subset": {"index": 0, "heading": "A"}})).unwrap();
/// assert_eq!(mda_ops::command::with_ctx(&Ctx::new(None), |cx| subset_delete(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn subset_delete(
    cx: &ExecutionContext<'_>,
    req: SubsetDeleteRequest,
) -> Result<WriteResponse, OpError> {
    edit(cx, &req.path, &req.expected_hash, |m| {
        variables::delete_subset(m, &req.subset)
    })
}

/// `vars.var.add`: add a variable.
///
/// # Examples
///
/// ```
/// use mda_ops::{Ctx, vars::{var_add, VarAddRequest}};
/// let req: VarAddRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "name": "VK-a"})).unwrap();
/// assert_eq!(mda_ops::command::with_ctx(&Ctx::new(None), |cx| var_add(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn var_add(cx: &ExecutionContext<'_>, req: VarAddRequest) -> Result<WriteResponse, OpError> {
    edit(cx, &req.path, &req.expected_hash, |m| {
        variables::add_var(m, req.subset.as_ref(), &req.name, req.value)
    })
}

/// `vars.var.rename`: rename a variable, keeping its value.
///
/// # Examples
///
/// ```
/// use mda_ops::{Ctx, vars::{var_rename, VarRenameRequest}};
/// let req: VarRenameRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "name": "VK-a", "newName": "VK-b"})).unwrap();
/// assert_eq!(mda_ops::command::with_ctx(&Ctx::new(None), |cx| var_rename(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn var_rename(
    cx: &ExecutionContext<'_>,
    req: VarRenameRequest,
) -> Result<WriteResponse, OpError> {
    edit(cx, &req.path, &req.expected_hash, |m| {
        variables::rename_var(m, req.subset.as_ref(), &req.name, &req.new_name)
    })
}

/// `vars.var.set`: set a variable's value.
///
/// # Examples
///
/// ```
/// use mda_ops::{Ctx, vars::{var_set, VarSetRequest}};
/// let req: VarSetRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "name": "VK-a", "value": "x"})).unwrap();
/// assert_eq!(mda_ops::command::with_ctx(&Ctx::new(None), |cx| var_set(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn var_set(cx: &ExecutionContext<'_>, req: VarSetRequest) -> Result<WriteResponse, OpError> {
    edit(cx, &req.path, &req.expected_hash, |m| {
        variables::set_var(m, req.subset.as_ref(), &req.name, req.value)
    })
}

/// `vars.var.delete`: delete a variable (every var of that name).
///
/// # Examples
///
/// ```
/// use mda_ops::{Ctx, vars::{var_delete, VarDeleteRequest}};
/// let req: VarDeleteRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "name": "VK-a"})).unwrap();
/// assert_eq!(mda_ops::command::with_ctx(&Ctx::new(None), |cx| var_delete(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn var_delete(
    cx: &ExecutionContext<'_>,
    req: VarDeleteRequest,
) -> Result<WriteResponse, OpError> {
    edit(cx, &req.path, &req.expected_hash, |m| {
        variables::delete_var(m, req.subset.as_ref(), &req.name)
    })
}

/// The directory segments below the type dir of `dir`'s segments (all of them; `dir` has no file).
fn mid_dirs_of<'a>(segs: &'a [&'a str]) -> &'a [&'a str] {
    segs.get(1..).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use mda_core::ports::ArtifactReader;

    #[test]
    fn file_new_writes_through_the_store() {
        crate::services::memory::run("vars-file-new", |cx, store| {
            let req: NewFileRequest =
                serde_json::from_value(serde_json::json!({"title": "Dev"})).unwrap();
            let got = file_new(cx, req).unwrap();
            let bytes = store.read(Path::new("Variables/dev.md"), 1 << 20).unwrap();
            assert_eq!(got.hash, mda_core::hash::ContentHash::of(&bytes).as_str());
        });
    }
}
