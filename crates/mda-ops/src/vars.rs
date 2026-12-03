//! The Variables-file edit ops (`vars.*`, W5): create a file, set its tags, add / rename /
//! describe / delete sub-sets, add / rename / set / delete variables. Every edit but `file.new`
//! carries the hash the client last read and goes through the one rewrite path (X-12).

use crate::command::ExecutionContext;

use mda_core::edit::{
    AddSubset, AddVar, DeleteSubset, DeleteVar, DescribeSubset, DocumentEdit, RenameSubset,
    RenameVar, SetTags, SetVar,
};
use mda_core::parse::text::js_trim;

use crate::artifact::{artifact_path, bad_path, locate};
use crate::artifact_write::WriteResponse;
use crate::{ArtifactType, OpError, error, index_create};

mod create;
mod list;
mod requests;
mod scan;
pub(crate) use create::create_variables_file;
pub use list::*;
pub use requests::*;
pub(crate) use scan::to_virtual;
pub(crate) use scan::{Scanned, scan, walk_types};

/// The one edit path: the file must sit under `Variables/`; the edit (a model edit, which refuses a
/// note that is not a Variables file with `WrongType`, so a Snippet parked there is never rewritten
/// as vars) goes through the rewriter.
fn edit(
    cx: &ExecutionContext<'_>,
    path: &str,
    hash: &str,
    edit: &dyn DocumentEdit,
) -> Result<WriteResponse, OpError> {
    if artifact_path(path)? != ArtifactType::Variables {
        return Err(bad_path(path));
    }
    cx.services
        .artifacts
        .rewriter()
        .rewrite(cx, &locate(cx, path)?, hash, edit)
}

/// `vars.file.new`: create a blank Variables file; never overwrites (`file.exists`).
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, vars::{file_new, NewFileRequest}};
/// let req: NewFileRequest = serde_json::from_value(serde_json::json!({"title": "Dev"})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| file_new(cx, req)).unwrap_err().code, "vault.not_selected");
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
/// use mda_ops::{testing::Fixture, vars::{meta_tags, TagsRequest}};
/// let req: TagsRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "tags": []})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| meta_tags(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn meta_tags(cx: &ExecutionContext<'_>, req: TagsRequest) -> Result<WriteResponse, OpError> {
    edit(
        cx,
        &req.path,
        &req.expected_hash,
        &SetTags { tags: req.tags },
    )
}

/// `vars.subset.add`: append an empty sub-set.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, vars::{subset_add, SubsetAddRequest}};
/// let req: SubsetAddRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "heading": "P"})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| subset_add(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn subset_add(
    cx: &ExecutionContext<'_>,
    req: SubsetAddRequest,
) -> Result<WriteResponse, OpError> {
    edit(
        cx,
        &req.path,
        &req.expected_hash,
        &AddSubset {
            heading: req.heading,
        },
    )
}

/// `vars.subset.rename`: rename a sub-set.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, vars::{subset_rename, SubsetRenameRequest}};
/// let req: SubsetRenameRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "subset": {"index": 0, "heading": "A"}, "heading": "B"})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| subset_rename(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn subset_rename(
    cx: &ExecutionContext<'_>,
    req: SubsetRenameRequest,
) -> Result<WriteResponse, OpError> {
    edit(
        cx,
        &req.path,
        &req.expected_hash,
        &RenameSubset {
            at: req.subset,
            heading: req.heading,
        },
    )
}

/// `vars.subset.describe`: set or remove a sub-set's description.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, vars::{subset_describe, SubsetDescribeRequest}};
/// let req: SubsetDescribeRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "subset": {"index": 0, "heading": "A"}, "description": "d"})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| subset_describe(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn subset_describe(
    cx: &ExecutionContext<'_>,
    req: SubsetDescribeRequest,
) -> Result<WriteResponse, OpError> {
    edit(
        cx,
        &req.path,
        &req.expected_hash,
        &DescribeSubset {
            at: req.subset,
            description: req.description,
        },
    )
}

/// `vars.subset.delete`: delete a sub-set.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, vars::{subset_delete, SubsetDeleteRequest}};
/// let req: SubsetDeleteRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "subset": {"index": 0, "heading": "A"}})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| subset_delete(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn subset_delete(
    cx: &ExecutionContext<'_>,
    req: SubsetDeleteRequest,
) -> Result<WriteResponse, OpError> {
    edit(
        cx,
        &req.path,
        &req.expected_hash,
        &DeleteSubset { at: req.subset },
    )
}

/// `vars.var.add`: add a variable.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, vars::{var_add, VarAddRequest}};
/// let req: VarAddRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "name": "VK-a"})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| var_add(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn var_add(cx: &ExecutionContext<'_>, req: VarAddRequest) -> Result<WriteResponse, OpError> {
    edit(
        cx,
        &req.path,
        &req.expected_hash,
        &AddVar {
            at: req.subset,
            name: req.name,
            value: req.value,
        },
    )
}

/// `vars.var.rename`: rename a variable, keeping its value.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, vars::{var_rename, VarRenameRequest}};
/// let req: VarRenameRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "name": "VK-a", "newName": "VK-b"})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| var_rename(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn var_rename(
    cx: &ExecutionContext<'_>,
    req: VarRenameRequest,
) -> Result<WriteResponse, OpError> {
    edit(
        cx,
        &req.path,
        &req.expected_hash,
        &RenameVar {
            at: req.subset,
            name: req.name,
            new_name: req.new_name,
        },
    )
}

/// `vars.var.set`: set a variable's value.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, vars::{var_set, VarSetRequest}};
/// let req: VarSetRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "name": "VK-a", "value": "x"})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| var_set(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn var_set(cx: &ExecutionContext<'_>, req: VarSetRequest) -> Result<WriteResponse, OpError> {
    edit(
        cx,
        &req.path,
        &req.expected_hash,
        &SetVar {
            at: req.subset,
            name: req.name,
            value: req.value,
        },
    )
}

/// `vars.var.delete`: delete a variable (every var of that name).
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, vars::{var_delete, VarDeleteRequest}};
/// let req: VarDeleteRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "name": "VK-a"})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| var_delete(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn var_delete(
    cx: &ExecutionContext<'_>,
    req: VarDeleteRequest,
) -> Result<WriteResponse, OpError> {
    edit(
        cx,
        &req.path,
        &req.expected_hash,
        &DeleteVar {
            at: req.subset,
            name: req.name,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use mda_core::ports::ArtifactReader;
    use std::path::Path;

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
