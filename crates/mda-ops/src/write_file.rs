//! `artifact.write_file`: render a whole-file artifact (Template, AIAgentsConfig) and write the
//! result into a folder of the client's workspace — contained to the root the client passes and
//! written through the same atomic path as vault writes.

use crate::command::ExecutionContext;
use std::path::Path;

use mda_core::hash::ContentHash;
use mda_core::model::ParsedArtifact;
use mda_core::naming::output_name;
use mda_core::render::{Values, Warning, check_values, render_artifact};
use mda_vault::{Root, VaultError};

use crate::artifact::{MAX_ARTIFACT_BYTES, load_at, locate_generic, segments};
use crate::render::render_error;
use crate::{OpError, error};

/// `artifact.write_file` params. `workspaceRoot` is absolute; `destDir` is workspace-relative POSIX
/// (`""` = the root). No `expectedHash` → create (never clobbers); a hash → replace that file.
///
/// # Examples
///
/// ```
/// let r: mda_ops::write_file::WriteFileRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Templates/a.md", "workspaceRoot": "/w", "destDir": ""})).unwrap();
/// assert!(r.expected_hash.is_none());
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WriteFileRequest {
    pub path: String,
    #[serde(default)]
    pub block: Option<usize>,
    #[serde(default)]
    pub values: Values,
    pub workspace_root: String,
    pub dest_dir: String,
    #[serde(default)]
    pub file_name: Option<String>,
    #[serde(default)]
    pub expected_hash: Option<String>,
}

impl crate::command::OpMeta for WriteFileRequest {
    const NAME: &'static str = "artifact.write_file";
    const CLASS: crate::command::OpClass = crate::command::OpClass::WorkspaceWrite;
}

impl crate::command::OpRun for WriteFileRequest {
    fn execute(
        self: Box<Self>,
        cx: &crate::command::ExecutionContext<'_>,
    ) -> Result<serde_json::Value, crate::OpError> {
        crate::command::respond(write_file(cx, *self))
    }
}

/// What `artifact.write_file` wrote: the workspace-relative path, the written bytes' hash, the
/// render warnings and whether the bytes hold a terminal control (`has_terminal_control`).
///
/// # Examples
///
/// ```
/// let r = mda_ops::write_file::WriteFileResponse { path: "a.ts".into(), hash: "h".into(), warnings: vec![], contains_escape: false };
/// assert!(serde_json::to_string(&r).unwrap().contains(r#""containsEscape":false"#));
/// ```
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteFileResponse {
    pub path: String,
    pub hash: String,
    pub warnings: Vec<Warning>,
    pub contains_escape: bool,
}

/// `artifact.write_file`: render a whole-file artifact into the client's workspace.
///
/// # Examples
///
/// ```
/// use mda_ops::{Ctx, write_file};
/// let req: write_file::WriteFileRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Templates/a.md", "workspaceRoot": "/w", "destDir": ""})).unwrap();
/// assert_eq!(mda_ops::command::with_ctx(&Ctx::new(None), |cx| write_file::write_file(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn write_file(
    cx: &ExecutionContext<'_>,
    req: WriteFileRequest,
) -> Result<WriteFileResponse, OpError> {
    let r = locate_generic(cx, &req.path)?;
    if !Path::new(&req.workspace_root).is_absolute() {
        return Err(
            OpError::new(error::OP_BAD_REQUEST).with("reason", "workspaceRoot must be absolute")
        );
    }
    check_dest(&req.dest_dir)?;
    check_values(&req.values)?;
    let ws =
        Root::new(Path::new(&req.workspace_root)).map_err(|e| cx.services.errors.rootless(e))?;
    let p = load_at(cx, &r)?.artifact;
    emit(
        cx,
        &WholeFile {
            ws: &ws,
            dest_dir: &req.dest_dir,
            artifact: &p,
            block: req.block,
            file_name: req.file_name.as_deref(),
            values: &req.values,
            expected: req.expected_hash.as_deref(),
        },
    )
}

/// The whole-file checks, in the one skip order (`emit_whole_file`, `index.plan`): the parsed type writes
/// a file → not an index → at most one block.
pub(crate) fn check_whole_file(p: &ParsedArtifact) -> Result<(), OpError> {
    // The parsed type decides, not the directory (TS `writesWholeFile(frontmatter.artifactType)`).
    if !p.frontmatter.artifact_type.info().writes_file {
        return Err(OpError::new(error::ARTIFACT_NOT_WHOLE_FILE)
            .with("type", p.frontmatter.artifact_type.as_str()));
    }
    if p.frontmatter.index == Some(true) {
        return Err(OpError::new(error::ARTIFACT_IS_INDEX));
    }
    if p.blocks.len() > 1 {
        return Err(
            OpError::new(error::ARTIFACT_MULTI_BLOCK).with("count", p.blocks.len().to_string())
        );
    }
    Ok(())
}

/// One whole-file emission: where it goes and what is rendered. Pattern: Parameter Object (Value
/// Object) — replaces the seven loose arguments of the old `emit_whole_file`.
///
/// # Examples
pub(crate) struct WholeFile<'a> {
    pub ws: &'a Root,
    pub dest_dir: &'a str,
    pub artifact: &'a ParsedArtifact,
    pub block: Option<usize>,
    pub file_name: Option<&'a str>,
    pub values: &'a Values,
    pub expected: Option<&'a str>,
}

/// The reusable core: type checks, output name, render, then an atomic write inside `ws` through
/// the workspace sink. Also the per-step writer of `index.run`, so the `destDir` rule lives here
/// and cannot be bypassed.
pub(crate) fn emit(
    cx: &ExecutionContext<'_>,
    w: &WholeFile<'_>,
) -> Result<WriteFileResponse, OpError> {
    check_whole_file(w.artifact)?;
    let name = output_name(w.artifact, w.file_name)?;
    let rel = dest_rel(w.dest_dir, &name)?;
    let out = render_artifact(w.artifact, w.block, None, w.values).map_err(render_error)?;
    let bytes = out.output.as_bytes();
    let path = Path::new(&rel);
    let sink = cx.services.sinks.sink(w.ws);
    match w.expected {
        None => sink
            .create_new(path, bytes)
            .map_err(|e| exists_actual(cx, w.ws, path, &rel, e))?,
        Some(h) => sink
            .replace(path, bytes, &ContentHash::from_hex(h), MAX_ARTIFACT_BYTES)
            .map_err(|e| cx.services.errors.at_root(e, w.ws))?,
    }
    Ok(WriteFileResponse {
        path: rel,
        hash: ContentHash::of(bytes).as_str().to_owned(),
        warnings: out.warnings,
        contains_escape: out.contains_escape,
    })
}

/// `emit` with the loose argument list, for `index.run` (group B) until it builds a `WholeFile`;
/// deleted with that move.
// 8 args only because `cx` joins the old seven; the wrapper dies with its last caller.
#[allow(clippy::too_many_arguments)]
pub(crate) fn emit_whole_file(
    cx: &ExecutionContext<'_>,
    ws: &Root,
    dest_dir: &str,
    p: &ParsedArtifact,
    block: Option<usize>,
    file_name: Option<&str>,
    values: &Values,
    expected: Option<&str>,
) -> Result<WriteFileResponse, OpError> {
    emit(
        cx,
        &WholeFile {
            ws,
            dest_dir,
            artifact: p,
            block,
            file_name,
            values,
            expected,
        },
    )
}

fn check_dest(dest_dir: &str) -> Result<(), OpError> {
    if dest_dir.is_empty() || segments(dest_dir).is_ok() {
        return Ok(());
    }
    Err(OpError::new(error::PATH_OUTSIDE_ROOT).with("path", dest_dir))
}

/// Workspace-relative POSIX path of the output: `name` alone for `destDir` `""`, else
/// `destDir/name`. A `destDir` that is not plain segments is `path.outside_root` (reject, never
/// sanitise); the writer's containment re-checks the real path.
pub(crate) fn dest_rel(dest_dir: &str, name: &str) -> Result<String, OpError> {
    check_dest(dest_dir)?;
    Ok(if dest_dir.is_empty() {
        name.to_owned()
    } else {
        format!("{dest_dir}/{name}")
    })
}

/// Map a create-time vault error: `file.exists` also carries `actual`, the hash of the file in the
/// way, so a client can retry as a replace. The `path` param names the virtual path `virt` (D-1).
pub(crate) fn exists_actual(
    cx: &ExecutionContext<'_>,
    root: &Root,
    rel: &Path,
    virt: &str,
    e: VaultError,
) -> OpError {
    let store = cx.services.stores.store(root);
    cx.services
        .errors
        .exists_actual(&*store, root, rel, virt, e)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_file_request_requires_workspace_root() {
        let r = serde_json::from_value::<WriteFileRequest>(
            serde_json::json!({"path": "Templates/a.md", "destDir": ""}),
        );
        assert!(r.is_err());
    }
}
