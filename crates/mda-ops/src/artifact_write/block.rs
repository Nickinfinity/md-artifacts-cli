//! `artifact.block.add` and `artifact.block.delete` (spec §2): grow or shrink a multi-block note.
//! Deleting down to one block promotes it: the note is renamed after the block first (no clobber),
//! then rewritten, and renamed back when the rewrite fails (D-92, D-105).

use mda_core::document::DocumentParser;
use mda_core::edit::{AddBlock, DeleteBlock, DocumentEdit, EditError, holds_blocks};
use mda_core::naming::{rules::STEM_RULES, stem::StemTitle};
use mda_core::parse::decode;

use super::WriteResponse;
use crate::artifact::locate_generic;
use crate::command::{ExecutionContext, OpClass, OpMeta, OpRun, respond};
use crate::steps::{ReversibleStep, StepRunner};
use crate::{OpError, error};

/// `artifact.block.add` params: a new block at the end of the note at `path`. Pattern: Command (the request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::artifact_write::BlockAddRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Snippets/a.md", "expectedHash": "h", "heading": "Two", "code": "x"})).unwrap();
/// assert!(r.language.is_none());
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BlockAddRequest {
    pub path: String,
    pub expected_hash: String,
    pub heading: String,
    pub code: String,
    #[serde(default)]
    pub language: Option<String>,
}

impl OpMeta for BlockAddRequest {
    const NAME: &'static str = "artifact.block.add";
    const CLASS: OpClass = OpClass::VaultWrite;
}

impl OpRun for BlockAddRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<serde_json::Value, OpError> {
        respond(block_add(cx, *self))
    }
}

/// `artifact.block.delete` params: remove block `index` of the note at `path`. Pattern: Command (the request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::artifact_write::BlockDeleteRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Snippets/a.md", "expectedHash": "h", "index": 1})).unwrap();
/// assert_eq!(r.index, 1);
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BlockDeleteRequest {
    pub path: String,
    pub expected_hash: String,
    pub index: usize,
}

impl OpMeta for BlockDeleteRequest {
    const NAME: &'static str = "artifact.block.delete";
    const CLASS: OpClass = OpClass::VaultWrite;
}

impl OpRun for BlockDeleteRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<serde_json::Value, OpError> {
        respond(block_delete(cx, *self))
    }
}

/// `artifact.block.add`: append a block (a single-block note becomes multi-block), when the file's
/// hash is `expectedHash`.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, artifact_write::{block_add, BlockAddRequest}};
/// let req: BlockAddRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Snippets/a.md", "expectedHash": "h", "heading": "Two", "code": "x"})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| block_add(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn block_add(
    cx: &ExecutionContext<'_>,
    req: BlockAddRequest,
) -> Result<WriteResponse, OpError> {
    let r = locate_generic(cx, &req.path)?;
    let edit = AddBlock {
        heading: req.heading,
        code: req.code,
        language: req.language.unwrap_or_default(),
    };
    cx.services
        .artifacts
        .rewriter()
        .rewrite(cx, &r, &req.expected_hash, &edit)
}

/// `artifact.block.delete`: remove a block, when the file's hash is `expectedHash`; the last block
/// but one promotes the other (the note takes its name).
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, artifact_write::{block_delete, BlockDeleteRequest}};
/// let req: BlockDeleteRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Snippets/a.md", "expectedHash": "h", "index": 0})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| block_delete(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn block_delete(
    cx: &ExecutionContext<'_>,
    req: BlockDeleteRequest,
) -> Result<WriteResponse, OpError> {
    let r = locate_generic(cx, &req.path)?;
    let edit = DeleteBlock { index: req.index };
    let rewriter = cx.services.artifacts.rewriter();
    let Some(new) = promoted_path(cx, &req)? else {
        return rewriter.rewrite(cx, &r, &req.expected_hash, &edit);
    };
    let mut out = None;
    let moved = std::cell::Cell::new(false);
    let mut steps: Vec<Box<dyn ReversibleStep + '_>> = vec![
        Box::new(RenameStep {
            from: &req.path,
            to: &new,
            hash: &req.expected_hash,
            moved: &moved,
        }),
        Box::new(RewriteStep {
            path: &new,
            hash: &req.expected_hash,
            edit: &edit,
            out: &mut out,
        }),
    ];
    // The rewrite runs at the new path; a refused run is undone, so name the path the client sent.
    let warnings = StepRunner.run(cx, &mut steps).map_err(|mut e| {
        if moved.get() && e.params.get("path") == Some(&new) {
            e.params.insert("path".into(), req.path.clone());
        }
        e
    })?;
    drop(steps);
    let mut done = out.ok_or_else(|| OpError::new(error::OP_INTERNAL))?;
    done.warnings = warnings;
    Ok(done)
}

/// The new virtual path when the delete leaves one block whose stem is not the note's, else `None`.
/// The hash is checked first (a stale client reports `file.conflict`); the stem passes `STEM_RULES`.
fn promoted_path(
    cx: &ExecutionContext<'_>,
    req: &BlockDeleteRequest,
) -> Result<Option<String>, OpError> {
    let r = locate_generic(cx, &req.path)?;
    let bytes = cx
        .services
        .artifacts
        .rewriter()
        .read_checked(cx, &r, &req.expected_hash)?;
    let parsed = DocumentParser::new().parse(&decode(&bytes), &r.virt);
    // Before any write: the same predicate as the edit, so a refused kind never moves.
    let t = parsed.frontmatter.artifact_type;
    if !holds_blocks(t) {
        return Err(EditError::NotMultiBlock(t).into());
    }
    let left = match parsed.blocks.as_slice() {
        [a, b] if req.index < 2 => Some(if req.index == 0 { b } else { a }),
        _ => None,
    };
    let Some(block) = left else { return Ok(None) };
    let stem = StemTitle::from_typed(&block.heading);
    if stem == StemTitle::parse(&r.virt) {
        return Ok(None);
    }
    STEM_RULES.judge(stem.as_str())?;
    let dir = r.virt.rsplit_once('/').map_or("", |(d, _)| d);
    Ok(Some(format!("{dir}/{}.md", stem.as_str())))
}

/// Step 1 of a promotion: move the note, bytes verbatim. Pattern: Command (reversible: rename back).
struct RenameStep<'a> {
    from: &'a str,
    to: &'a str,
    hash: &'a str,
    moved: &'a std::cell::Cell<bool>,
}

impl ReversibleStep for RenameStep<'_> {
    fn name(&self) -> &'static str {
        "rename"
    }

    fn run(&mut self, cx: &ExecutionContext<'_>) -> Result<Vec<OpError>, OpError> {
        let done = cx
            .services
            .artifacts
            .renamer()
            .rename_with(cx, self.from, self.to, self.hash, false, None)?;
        self.moved.set(true);
        Ok(done.warnings)
    }

    fn undo(&mut self, cx: &ExecutionContext<'_>) -> Result<(), OpError> {
        if self.moved.get() {
            // `restore`, not a rename: the old name may break today's stem rules (old vaults).
            cx.services
                .artifacts
                .renamer()
                .restore(cx, self.to, self.from, self.hash)?;
        }
        Ok(())
    }
}

/// Step 2 of a promotion: rewrite the moved note with the delete. Pattern: Command (reversible:
/// the replace is atomic, so a failed run leaves nothing to undo).
struct RewriteStep<'a> {
    path: &'a str,
    hash: &'a str,
    edit: &'a dyn DocumentEdit,
    out: &'a mut Option<WriteResponse>,
}

impl ReversibleStep for RewriteStep<'_> {
    fn name(&self) -> &'static str {
        "rewrite"
    }

    fn run(&mut self, cx: &ExecutionContext<'_>) -> Result<Vec<OpError>, OpError> {
        let r = locate_generic(cx, self.path)?;
        *self.out = Some(
            cx.services
                .artifacts
                .rewriter()
                .rewrite(cx, &r, self.hash, self.edit)?,
        );
        Ok(vec![])
    }

    fn undo(&mut self, _: &ExecutionContext<'_>) -> Result<(), OpError> {
        Ok(())
    }
}
