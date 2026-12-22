//! `artifact.write_file`: render a whole-file artifact (Template, AIAgentsInstructions) and write the
//! result into a folder of the client's workspace — contained to the root the client passes and
//! written through the same atomic path as vault writes.

use crate::command::ExecutionContext;
use std::path::Path;

use mda_core::delivery::{
    DeliveryError, DeliveryPlan, DeliveryPlanBuilder, DestinationResolver, WHOLE_FILE_DELIVERY,
};
use mda_core::render::{Values, Warning, check_values};
use mda_vault::Root;

use crate::artifact::{load_at, locate_generic};
use crate::services::delivery::{delivery_error, dest_error};
use crate::{OpError, error};

/// `artifact.write_file` params. `workspaceRoot` is absolute; `destDir` is workspace-relative POSIX
/// (`""` = the root). No `expectedHash` → create (never clobbers); a hash → replace that file.
///
/// Pattern: DTO (request).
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
/// render warnings and whether the bytes hold a terminal control (`TerminalSafety::contains_control`).
///
/// Pattern: DTO (response).
///
/// # Examples
///
/// ```
/// let r = mda_ops::write_file::WriteFileResponse { path: "a.ts".into(), hash: "h".into(), warnings: vec![], contains_escape: false, created_dirs: vec![] };
/// assert!(serde_json::to_string(&r).unwrap().contains(r#""containsEscape":false"#));
/// ```
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteFileResponse {
    pub path: String,
    pub hash: String,
    pub warnings: Vec<Warning>,
    pub contains_escape: bool,
    /// The workspace-relative folders this write created, outermost first (absent when none).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub created_dirs: Vec<String>,
}

/// `artifact.write_file`: render a whole-file artifact into the client's workspace.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, write_file};
/// let req: write_file::WriteFileRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Templates/a.md", "workspaceRoot": "/w", "destDir": ""})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| write_file::write_file(cx, req)).unwrap_err().code, "vault.not_selected");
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
    let plan = DeliveryPlanBuilder::new(&p)
        .block(req.block)
        .file_name(req.file_name.as_deref())
        .values(&req.values)
        .dest_dir(&req.dest_dir)
        .build(&WHOLE_FILE_DELIVERY)
        .map_err(delivery_error)?;
    let DeliveryPlan::File(file) = plan else {
        return Err(delivery_error(DeliveryError::NotDelivered));
    };
    cx.services
        .delivery
        .deliver(cx, &ws, &file, req.expected_hash.as_deref())
}

fn check_dest(dest_dir: &str) -> Result<(), OpError> {
    DestinationResolver::new()
        .dest_rel(dest_dir, "")
        .map(drop)
        .map_err(dest_error)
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

    /// 🔒 an untrusted `destDir` `../x` is refused before any sink: nothing appears in the
    /// workspace's parent (the escape target) nor in the workspace.
    #[test]
    fn dest_dir_escape_leaves_no_dir_in_the_workspace_parent() {
        use crate::testing::Fixture;
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let parent = std::env::temp_dir().join(format!("mda-wf-{}-{nanos}", std::process::id()));
        let (vault, ws) = (parent.join("vault"), parent.join("ws"));
        std::fs::create_dir_all(vault.join("Templates")).unwrap();
        std::fs::create_dir_all(&ws).unwrap();
        std::fs::write(
            vault.join("Templates/a.md"),
            "---\nMDArtifact_Type: Template\nTemplate_Extension: txt\n---\n# a\n```txt\nhi\n```\n",
        )
        .unwrap();
        let fx = Fixture::new(Some(Root::new(&vault).unwrap()));
        let req = |dest: &str| WriteFileRequest {
            path: "Templates/a.md".into(),
            block: None,
            values: Values::default(),
            workspace_root: ws.to_str().unwrap().into(),
            dest_dir: dest.into(),
            file_name: Some("f".into()),
            expected_hash: None,
        };
        let e = fx.with(|cx| write_file(cx, req("../x"))).unwrap_err();
        assert_eq!(e.code, "path.parent_segment");
        assert_eq!(e.params["path"], "../x");
        assert!(!parent.join("x").exists() && !parent.join("x/f.txt").exists());
        assert_eq!(std::fs::read_dir(&ws).unwrap().count(), 0);
        // control: a plain destDir does write
        assert!(fx.with(|cx| write_file(cx, req("ok"))).is_ok());
        assert!(ws.join("ok/f.txt").is_file());
        std::fs::remove_dir_all(&parent).unwrap();
    }
}
