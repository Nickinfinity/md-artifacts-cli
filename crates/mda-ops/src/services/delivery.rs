//! The delivery use-case (W10): plan a delivery, then write it through the sinks.

use std::path::Path;

use mda_core::delivery::{
    DeliveryError, DestDirRejected, DestRuleError, FilePlan, WHOLE_FILE_DELIVERY,
};
use mda_core::hash::ContentHash;
use mda_core::model::ParsedArtifact;
use mda_core::render::{JoinError, RenderError};

use crate::artifact::MAX_ARTIFACT_BYTES;
use crate::command::ExecutionContext;
use crate::render::{render_error, unjoinable_error};
use crate::write_file::WriteFileResponse;
use crate::{OpError, Root, error};

/// Plans and writes a delivery. Pattern: Facade (plan + write through `FileSinkFactory` /
/// `PathProvisioner`).
///
/// # Examples
///
/// ```
/// let _ = mda_ops::services::delivery::DeliveryService::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct DeliveryService;

impl DeliveryService {
    /// A service (stateless).
    pub const fn new() -> Self {
        Self
    }

    /// The whole-file checks, in the one skip order (`artifact.write_file`, `index.plan`): the parsed
    /// type writes a file, is not an index, has at most one block.
    pub fn check_whole_file(&self, p: &ParsedArtifact) -> Result<(), OpError> {
        WHOLE_FILE_DELIVERY.check(p).map_err(delivery_error)
    }

    /// Write `plan` under `ws` (create-only when `expected` is `None`, else a hash-checked replace).
    pub fn deliver(
        &self,
        cx: &ExecutionContext<'_>,
        ws: &Root,
        plan: &FilePlan,
        expected: Option<&str>,
    ) -> Result<WriteFileResponse, OpError> {
        self.deliver_tracked(cx, ws, plan, expected)
            .map_err(|f| f.error)
    }

    /// [`Self::deliver`], keeping the folders it created when the write then fails (an `OpError`
    /// cannot carry them; `index.run` lists them in the step's result).
    pub fn deliver_tracked(
        &self,
        cx: &ExecutionContext<'_>,
        ws: &Root,
        plan: &FilePlan,
        expected: Option<&str>,
    ) -> Result<WriteFileResponse, DeliveryFailure> {
        let bytes = plan.output.as_bytes();
        let rel = &plan.rel;
        let path = Path::new(rel);
        let mut created_dirs = Vec::new();
        let fail = |error: OpError, created_dirs: &[String]| DeliveryFailure {
            error,
            created_dirs: created_dirs.to_vec(),
        };
        let sink = cx.services.sinks.sink(ws);
        match expected {
            None => {
                // The one folder-creation path: contained, one level at a time; a replace needs none.
                let made = cx
                    .services
                    .stores
                    .provisioner(ws)
                    .ensure_dirs(path.parent().unwrap_or(Path::new("")))
                    .map_err(|e| fail(cx.services.errors.at_root(e, ws), &[]))?;
                created_dirs = made.iter().map(|d| posix(d)).collect();
                sink.create_new(path, bytes).map_err(|e| {
                    fail(
                        cx.services.errors.exists_actual(
                            &*cx.services.stores.store(ws),
                            ws,
                            path,
                            rel,
                            e,
                        ),
                        &created_dirs,
                    )
                })?;
            }
            Some(h) => sink
                .replace(path, bytes, &ContentHash::from_hex(h), MAX_ARTIFACT_BYTES)
                .map_err(|e| fail(cx.services.errors.at_root(e, ws), &[]))?,
        }
        Ok(WriteFileResponse {
            path: plan.rel.clone(),
            hash: ContentHash::of(bytes).as_str().to_owned(),
            warnings: plan.warnings.clone(),
            contains_escape: plan.contains_escape,
            created_dirs,
        })
    }
}

/// A refused delivery and the folders it had already created. Pattern: Value Object (error + partial
/// effect; the `OpError` shape stays the only error a client sees).
///
/// # Examples
///
/// ```
/// let f = mda_ops::services::delivery::DeliveryFailure { error: mda_ops::OpError::new("file.exists"), created_dirs: vec!["a".into()] };
/// assert_eq!(f.created_dirs, ["a"]);
/// ```
#[derive(Debug)]
pub struct DeliveryFailure {
    pub error: OpError,
    pub created_dirs: Vec<String>,
}

/// A workspace-relative path with `/` separators on every OS.
fn posix(p: &Path) -> String {
    p.components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// Today's codes for a delivery refusal (the seam keeps every message and param).
pub(crate) fn delivery_error(e: DeliveryError) -> OpError {
    match e {
        DeliveryError::NotWholeFile { ty } => {
            OpError::new(error::ARTIFACT_NOT_WHOLE_FILE).with("type", ty.as_str())
        }
        DeliveryError::IsIndex => OpError::new(error::ARTIFACT_IS_INDEX),
        DeliveryError::MultiBlock { count } => {
            OpError::new(error::ARTIFACT_MULTI_BLOCK).with("count", count.to_string())
        }
        DeliveryError::Name(n) => OpError::from(n),
        DeliveryError::Render(r) => render_error(r),
        DeliveryError::Join(JoinError::Unjoinable(u)) => unjoinable_error(u),
        DeliveryError::Join(JoinError::Limit(l)) => render_error(RenderError::Limit(l)),
        // ponytail: no seam op reaches an undelivered kind (every caller is whole-file gated) — the format gives it a code
        DeliveryError::NotDelivered => OpError::new(error::OP_INTERNAL),
        DeliveryError::DestDir(d) => dest_error(d),
    }
}

/// The precise code for a refused destination (a `destDir` or a SugDir entry): the `path.*` code of
/// `safe_rel_path` with the text as `path`, the segment rule's `naming.*` code, or the entry limit.
pub(crate) fn dest_error(d: DestDirRejected) -> OpError {
    match d.reason {
        DestRuleError::Path(e) => crate::index::path_error(e, &d.dest_dir),
        DestRuleError::Name(n) => OpError::from(n),
        DestRuleError::TooMany { max } => crate::index::limit_error("sug_dir", max),
        DestRuleError::Render(l) => render_error(RenderError::Limit(l)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::EventPublisher;
    use crate::services::{FileSinkFactory, FsStoreFactory, Services};
    use crate::session::{Session, SessionState};
    use mda_core::ports::{FileWriter, StoreError};
    use std::path::PathBuf;

    /// A sink whose create always fails after the folders exist (a disk error).
    struct Failing;
    impl FileWriter for Failing {
        fn create_new(&self, rel: &Path, _: &[u8]) -> Result<(), StoreError> {
            Err(StoreError::Io {
                path: rel.to_path_buf(),
                kind: std::io::ErrorKind::PermissionDenied,
            })
        }
        fn replace(&self, rel: &Path, _: &[u8], _: &ContentHash, _: u64) -> Result<(), StoreError> {
            Err(StoreError::NotFound {
                path: rel.to_path_buf(),
            })
        }
        fn delete(&self, rel: &Path, _: &ContentHash, _: u64) -> Result<(), StoreError> {
            Err(StoreError::NotFound {
                path: rel.to_path_buf(),
            })
        }
    }
    struct FailingSinks;
    impl FileSinkFactory for FailingSinks {
        fn sink(&self, _: &Root) -> Box<dyn FileWriter> {
            Box::new(Failing)
        }
    }

    fn tmp(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let d = std::env::temp_dir().join(format!("mda-dl-{tag}-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn plan(rel: &str) -> FilePlan {
        FilePlan {
            rel: rel.into(),
            output: "x".into(),
            warnings: vec![],
            contains_escape: false,
        }
    }

    /// A write that fails after its folders were created keeps them and lists them (D-136).
    #[test]
    fn a_failing_write_keeps_and_lists_the_folders_it_created() {
        let ws_dir = tmp("fail");
        let ws = Root::new(&ws_dir).unwrap();
        let services = Services::new(
            Box::new(FsStoreFactory),
            Box::new(FailingSinks),
            None,
            EventPublisher::standard(),
        );
        let session = Session::new(SessionState::NoVault, None);
        let cx = ExecutionContext {
            session: &session,
            services: &services,
        };
        let f = DeliveryService::new()
            .deliver_tracked(&cx, &ws, &plan("a/b/f.txt"), None)
            .unwrap_err();
        assert_eq!(f.error.code, error::IO_FAILED);
        assert_eq!(f.created_dirs, ["a", "a/b"]);
        assert!(ws_dir.join("a/b").is_dir());
        std::fs::remove_dir_all(&ws_dir).unwrap();
    }

    /// 🔒 A workspace folder that is a link out of the root: refused `path.outside_root`; nothing is
    /// created in the link's target.
    #[cfg(unix)]
    #[test]
    fn a_symlinked_dest_dir_segment_out_of_the_workspace_is_refused() {
        let base = tmp("link");
        let (ws_dir, outside) = (base.join("ws"), base.join("outside"));
        std::fs::create_dir_all(&ws_dir).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        std::os::unix::fs::symlink(&outside, ws_dir.join("link")).unwrap();
        let ws = Root::new(&ws_dir).unwrap();
        let services = Services::fs(None);
        let session = Session::new(SessionState::NoVault, None);
        let cx = ExecutionContext {
            session: &session,
            services: &services,
        };
        for rel in ["link/f.txt", "link/deep/er/f.txt"] {
            let e = DeliveryService::new()
                .deliver(&cx, &ws, &plan(rel), None)
                .unwrap_err();
            assert_eq!(e.code, error::PATH_OUTSIDE_ROOT, "{rel}");
        }
        assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 0);
        std::fs::remove_dir_all(&base).unwrap();
    }
}
