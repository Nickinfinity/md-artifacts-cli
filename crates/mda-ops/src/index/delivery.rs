//! `index.plan` / `index.run` as one plan-then-apply command, and the per-step delivery command.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;

use mda_core::delivery::{
    DeliveryError, DeliveryPlan, DeliveryRequest, DestinationResolver, WorkspaceAnchor,
};
use mda_core::document::DocumentParser;
use mda_core::index::{DeliverableFactory, LinkResolver};
use mda_core::kinds::KindRegistry;
use mda_core::model::ParsedArtifact;
use mda_core::parse::decode;
use mda_core::render::{Values, check_values};
use mda_vault::Root;
use serde_json::Value;

use super::{
    BatchResponse, MAX_LINKS, MAX_PATHS, MAX_STEPS, PlanResponse, PlanStep, Rejected, RunConfirm,
    RunStep, StepResult, limit_error, path_error,
};
use crate::artifact::{MAX_ARTIFACT_BYTES, load_at, locate_generic, refuse_no_payload};
use crate::command::{
    BatchCommand, ExecutionContext, OpClass, OpCommand, OpMeta, OpRun, PlannedCommand,
};
use crate::services::delivery::delivery_error;
use crate::{OpError, error};

/// An index delivery: plan its steps, then apply the client's chosen ones. Pattern: Command
/// (plan / apply; `Confirm` = workspace root + steps + values, D-144).
///
/// # Examples
///
/// ```
/// let d = mda_ops::index::IndexDelivery::new("Templates/i.md".into(), String::new());
/// let _ = d;
/// ```
#[derive(Debug)]
pub struct IndexDelivery {
    path: String,
    mirror_from: String,
}

impl IndexDelivery {
    /// A delivery of the index at `path`, mirrored from `mirror_from` (`""` = workspace root).
    pub const fn new(path: String, mirror_from: String) -> Self {
        Self { path, mirror_from }
    }
}

impl PlannedCommand for IndexDelivery {
    type Plan = PlanResponse;
    type Confirm = RunConfirm;
    type Applied = BatchResponse;

    fn plan(&self, cx: &ExecutionContext<'_>) -> Result<PlanResponse, OpError> {
        let r = locate_generic(cx, &self.path)?;
        let root = &r.place.root;
        // The mirrored folder is client text: reject, never sanitise.
        let anchor = WorkspaceAnchor::new("", &self.mirror_from)
            .map_err(|e| path_error(e, &self.mirror_from))?;
        let links = LinkResolver::new();
        let idx = load_at(cx, &r)?.artifact;
        check_index(&idx, &self.path)?;
        let declared = idx.frontmatter.paths.as_deref().unwrap_or_default();
        if declared.len() > MAX_PATHS {
            return Err(limit_error("paths", MAX_PATHS));
        }
        // Normalised and deduplicated once; every step then copies at most MAX_PATHS entries.
        let mut seen = HashSet::new();
        let paths: Vec<String> = declared
            .iter()
            .filter_map(|p| links.safe_rel_path(p).ok())
            .filter(|p| seen.insert(p.clone()))
            .collect();
        let lp = links.plan(&idx.code);
        if lp.steps.len() + lp.rejected.len() > MAX_LINKS {
            return Err(limit_error("links", MAX_LINKS));
        }
        let (ir, dir) = index_root(cx, &r)?;
        let mut skips: HashMap<String, Option<OpError>> = HashMap::new();
        let steps = lp
            .steps
            .into_iter()
            .map(|s| {
                let skip = skips
                    .entry(s.rel_path.clone())
                    .or_insert_with(|| {
                        read_linked(cx, root, &ir, &dir, &s.rel_path)
                            .and_then(|p| cx.services.delivery.check_whole_file(&p))
                            .err()
                    })
                    .clone();
                PlanStep {
                    candidates: DestinationResolver::new().candidates(&anchor, &s.rel_dir, &paths),
                    raw: s.raw,
                    rel_path: s.rel_path,
                    rel_dir: s.rel_dir,
                    skip,
                }
            })
            .collect();
        let rejected = lp
            .rejected
            .into_iter()
            .map(|(raw, e)| Rejected {
                raw,
                code: e.code(),
            })
            .collect();
        Ok(PlanResponse { steps, rejected })
    }

    fn apply(
        self,
        cx: &ExecutionContext<'_>,
        confirm: RunConfirm,
    ) -> Result<BatchResponse, OpError> {
        let r = locate_generic(cx, &self.path)?;
        if !Path::new(&confirm.workspace_root).is_absolute() {
            return Err(OpError::new(error::OP_BAD_REQUEST)
                .with("reason", "workspaceRoot must be absolute"));
        }
        if confirm.steps.len() > MAX_STEPS {
            return Err(limit_error("steps", MAX_STEPS));
        }
        check_values(&confirm.values)?;
        let ws = Root::new(Path::new(&confirm.workspace_root))
            .map_err(|e| cx.services.errors.rootless(e))?;
        let idx = load_at(cx, &r)?.artifact;
        check_index(&idx, &self.path)?;
        let (ir, dir) = index_root(cx, &r)?;
        let (vault, ws, ir, dir) = (r.place.root.clone(), Rc::new(ws), Rc::new(ir), Rc::new(dir));
        let values = Rc::new(confirm.values);
        let rels: Vec<String> = confirm.steps.iter().map(|s| s.rel_path.clone()).collect();
        // ponytail: total work per run ~ 1 000 x (1 MiB read + <= 1 MiB render + write) ~ 3 GiB worst case -- add a run-wide byte budget if a real client needs it
        let children: Vec<Box<dyn OpCommand>> = confirm
            .steps
            .into_iter()
            .map(|step| {
                Box::new(DeliverStep {
                    vault: vault.clone(),
                    ws: ws.clone(),
                    ir: ir.clone(),
                    dir: dir.clone(),
                    values: values.clone(),
                    step,
                }) as Box<dyn OpCommand>
            })
            .collect();
        let batch = BatchCommand::new("index.run.steps", OpClass::WorkspaceWrite, children)?;
        let results = batch
            .run(cx)
            .into_iter()
            .zip(rels)
            .map(|(res, rel)| match res {
                Ok(v) => written(&v, rel),
                Err(e) => StepResult::skipped(rel, e),
            })
            .collect();
        Ok(BatchResponse::new(results))
    }
}

/// A child's `Value` (a `WriteFileResponse`) stored flattened in a `Written` step (D-142).
fn written(v: &Value, rel_path: String) -> StepResult {
    let get = |k: &str| v.get(k).cloned().unwrap_or(Value::Null);
    StepResult::Written {
        rel_path,
        path: get("path").as_str().unwrap_or_default().to_owned(),
        hash: get("hash").as_str().unwrap_or_default().to_owned(),
        warnings: get("warnings"),
        contains_escape: get("containsEscape").as_bool().unwrap_or_default(),
    }
}

/// One `index.run` step: read the linked file through the index-folder root and deliver it. Any error
/// skips the step, never the run. Pattern: Command (a child of the batch).
struct DeliverStep {
    vault: Root,
    ws: Rc<Root>,
    ir: Rc<Root>,
    dir: Rc<String>,
    values: Rc<Values>,
    step: RunStep,
}

impl OpMeta for DeliverStep {
    const NAME: &'static str = "index.run.step";
    const CLASS: OpClass = OpClass::WorkspaceWrite;
}

impl OpRun for DeliverStep {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<Value, OpError> {
        let s = &self.step;
        let rel = LinkResolver::new()
            .safe_rel_path(&s.rel_path)
            .map_err(|e| path_error(e, &s.rel_path))?;
        let p = read_linked(cx, &self.vault, &self.ir, &self.dir, &rel)
            .map_err(|e| echo_path(e, &s.rel_path))?;
        cx.services.delivery.check_whole_file(&p)?;
        let req = DeliveryRequest {
            block: None,
            file_name: s.file_name.as_deref(),
            values: &self.values,
            dest_dir: &s.dest_dir,
        };
        let kind = KindRegistry::of(p.frontmatter.artifact_type);
        let plans = DeliverableFactory::new()
            .create(kind, &p, req)
            .plan()
            .map_err(delivery_error)?;
        let Some(DeliveryPlan::File(file)) = plans.into_iter().next() else {
            return Err(delivery_error(DeliveryError::NotDelivered));
        };
        let w = cx.services.delivery.deliver(cx, &self.ws, &file, None)?;
        serde_json::to_value(w).map_err(|_| OpError::new(error::OP_INTERNAL))
    }
}

/// `index.not_index` unless the parsed file is a template index.
fn check_index(p: &ParsedArtifact, path: &str) -> Result<(), OpError> {
    if DeliverableFactory::new().is_index(&p.frontmatter) {
        Ok(())
    } else {
        Err(OpError::new(error::INDEX_NOT_INDEX).with("path", path))
    }
}

/// A `Root` on the index's own directory (🔒 R-22): a symlink inside it reaching another vault folder
/// is contained to the vault but not to here. Returns the root and the virtual `index_dir`.
fn index_root(
    cx: &ExecutionContext<'_>,
    r: &crate::location::Resolved,
) -> Result<(Root, String), OpError> {
    let (root, pdir) = (&r.place.root, r.rel.rsplit_once('/').map_or("", |(d, _)| d));
    let vdir = r.virt.rsplit_once('/').map_or("", |(d, _)| d);
    let at = |e| cx.services.errors.at_virtual(e, root, vdir);
    let real = cx
        .services
        .stores
        .store(root)
        .canonical(Path::new(pdir))
        .map_err(at)?;
    // Fs-only: a `Root` is a real directory handle, so the memory fakes' synthetic path cannot be one.
    let ir = Root::new(&real).map_err(at)?;
    Ok((ir, vdir.to_owned()))
}

/// Read and parse one linked file through the index-dir root; errors map against the vault root so
/// params stay vault-relative.
fn read_linked(
    cx: &ExecutionContext<'_>,
    root: &Root,
    ir: &Root,
    index_dir: &str,
    rel: &str,
) -> Result<ParsedArtifact, OpError> {
    let virt = format!("{index_dir}/{rel}");
    let bytes = cx
        .services
        .stores
        .store(ir)
        .read(Path::new(rel), MAX_ARTIFACT_BYTES)
        .map_err(|e| cx.services.errors.at_virtual(e, root, &virt))?;
    let content = decode(&bytes);
    let parsed = DocumentParser::new().parse(&content, &virt);
    refuse_no_payload(&parsed, &content, &virt)?;
    Ok(parsed)
}

/// An escape error names the step's `relPath` as the client sent it, not the index-dir-relative form.
fn echo_path(mut e: OpError, sent: &str) -> OpError {
    if e.code == error::PATH_OUTSIDE_ROOT {
        e.params.insert("path".into(), sent.into());
    }
    e
}
