//! The Variables-file use-case (W9): the nine edits and `file.new`.

use mda_core::document::DocumentBuilder;
use mda_core::edit::{
    AddSubset, AddVar, DeleteSubset, DeleteVar, DescribeSubset, DocumentEdit, RenameSubset,
    RenameVar, SetTags, SetVar,
};
use mda_core::parse::text::js_trim;

use crate::artifact::{artifact_path, bad_path, locate};
use crate::artifact_write::WriteResponse;
use crate::command::ExecutionContext;
use crate::vars::create_variables_file;
use crate::vars::{
    NewFileRequest, SubsetAddRequest, SubsetDeleteRequest, SubsetDescribeRequest,
    SubsetRenameRequest, TagsRequest, VarAddRequest, VarDeleteRequest, VarRenameRequest,
    VarSetRequest,
};
use crate::{ArtifactType, OpError, error};

type Done = Result<WriteResponse, OpError>;

/// Runs the Variables edits through the one rewrite path. Pattern: Facade (Variables use-case).
///
/// # Examples
///
/// ```
/// let _ = mda_ops::services::variables::VariablesEditor::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct VariablesEditor;

impl VariablesEditor {
    /// The (stateless) facade.
    pub const fn new() -> Self {
        Self
    }

    /// The one edit path: the file must sit under `Variables/`; the edit (a model edit, which refuses a
    /// note that is not a Variables file with `WrongType`, so a Snippet parked there is never rewritten
    /// as vars) goes through the rewriter.
    pub fn edit(
        &self,
        cx: &ExecutionContext<'_>,
        path: &str,
        hash: &str,
        e: &dyn DocumentEdit,
    ) -> Done {
        if artifact_path(path)? != ArtifactType::Variables {
            return Err(bad_path(path));
        }
        cx.services
            .artifacts
            .rewriter()
            .rewrite(cx, &locate(cx, path)?, hash, e)
    }

    /// `vars.file.new`.
    pub fn file_new(&self, cx: &ExecutionContext<'_>, req: NewFileRequest) -> Done {
        let title = js_trim(&req.title);
        if title.is_empty() {
            return Err(OpError::new(error::VARS_BAD_TITLE));
        }
        let mut model = DocumentBuilder::new(ArtifactType::Variables)
            .title(title)
            .build();
        model.description = req.description;
        model.tags = req.tags;
        create_variables_file(cx, req.dir.as_deref(), model)
    }

    /// `vars.meta.tags`.
    pub fn tags(&self, cx: &ExecutionContext<'_>, req: TagsRequest) -> Done {
        self.edit(
            cx,
            &req.path,
            &req.expected_hash,
            &SetTags { tags: req.tags },
        )
    }

    /// `vars.subset.add`.
    pub fn subset_add(&self, cx: &ExecutionContext<'_>, req: SubsetAddRequest) -> Done {
        self.edit(
            cx,
            &req.path,
            &req.expected_hash,
            &AddSubset {
                heading: req.heading,
            },
        )
    }

    /// `vars.subset.rename`.
    pub fn subset_rename(&self, cx: &ExecutionContext<'_>, req: SubsetRenameRequest) -> Done {
        self.edit(
            cx,
            &req.path,
            &req.expected_hash,
            &RenameSubset {
                at: req.subset,
                heading: req.heading,
            },
        )
    }

    /// `vars.subset.describe`.
    pub fn subset_describe(&self, cx: &ExecutionContext<'_>, req: SubsetDescribeRequest) -> Done {
        self.edit(
            cx,
            &req.path,
            &req.expected_hash,
            &DescribeSubset {
                at: req.subset,
                description: req.description,
            },
        )
    }

    /// `vars.subset.delete`.
    pub fn subset_delete(&self, cx: &ExecutionContext<'_>, req: SubsetDeleteRequest) -> Done {
        self.edit(
            cx,
            &req.path,
            &req.expected_hash,
            &DeleteSubset { at: req.subset },
        )
    }

    /// `vars.var.add`.
    pub fn var_add(&self, cx: &ExecutionContext<'_>, req: VarAddRequest) -> Done {
        self.edit(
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

    /// `vars.var.rename`.
    pub fn var_rename(&self, cx: &ExecutionContext<'_>, req: VarRenameRequest) -> Done {
        self.edit(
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

    /// `vars.var.set`.
    pub fn var_set(&self, cx: &ExecutionContext<'_>, req: VarSetRequest) -> Done {
        self.edit(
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

    /// `vars.var.delete`.
    pub fn var_delete(&self, cx: &ExecutionContext<'_>, req: VarDeleteRequest) -> Done {
        self.edit(
            cx,
            &req.path,
            &req.expected_hash,
            &DeleteVar {
                at: req.subset,
                name: req.name,
            },
        )
    }
}
