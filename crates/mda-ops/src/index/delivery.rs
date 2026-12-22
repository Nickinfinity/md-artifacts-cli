//! `index.plan` / `index.run` as one plan-then-apply command, and the per-step delivery command.

use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

use mda_core::delivery::{
    DeliveryError, DeliveryPlan, DeliveryRequest, DestinationResolver, WorkspaceAnchor,
};
use mda_core::document::DocumentParser;
use mda_core::index::wiki_link::LinkStep;
use mda_core::index::{
    ArtifactIndex, DeliverableFactory, Heal, LinkForm, LinkHealer, LinkResolver, WholeFileArtifact,
};
use mda_core::kinds::KindRegistry;
use mda_core::model::ParsedArtifact;
use mda_core::parse::decode;
use mda_core::ports::WalkMode;
use mda_core::render::{Values, check_values};
use mda_vault::Root;
use serde_json::Value;

use super::{
    BatchResponse, MAX_LINKS, MAX_STEPS, PlanResponse, PlanStep, Rejected, RunConfirm, RunStep,
    StepResult, conflict_error, limit_error, path_error,
};
use crate::artifact::{MAX_ARTIFACT_BYTES, load_at, locate_generic, refuse_no_payload};
use crate::command::{
    BatchCommand, ExecutionContext, OpClass, OpCommand, OpMeta, OpRun, PlannedCommand,
};
use crate::services::delivery::{delivery_error, dest_error};
use crate::{OpError, error};

/// An index delivery: plan its steps, then apply the client's chosen ones. Pattern: Command
/// (plan / apply; `Confirm` = workspace root + steps + values, D-144).
///
/// # Examples
///
/// ```
/// let d = mda_ops::index::IndexDelivery::new("Templates/i.md".into(), String::new(), Default::default());
/// let _ = d;
/// ```
#[derive(Debug)]
pub struct IndexDelivery {
    path: String,
    mirror_from: String,
    values: Values,
}

impl IndexDelivery {
    /// A delivery of the index at `path`, mirrored from `mirror_from` (`""` = workspace root);
    /// `values` render the tokens of members' SugDir entries (plan only).
    pub const fn new(path: String, mirror_from: String, values: Values) -> Self {
        Self {
            path,
            mirror_from,
            values,
        }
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
        let idx = load_at(cx, &r)?.artifact;
        check_index(&idx, &self.path)?;
        // Members are the callout's links only (spec §8.2); prose links are not steps.
        let lp = LinkResolver::new().plan_members(&idx.code);
        if lp.steps.len() + lp.rejected.len() > MAX_LINKS {
            return Err(limit_error("links", MAX_LINKS));
        }
        check_values(&self.values)?;
        let (ir, dir) = index_root(cx, &r)?;
        // Per linked file, once (the composite below borrows the parsed members).
        let mut found = Found::default();
        let mut memo: HashMap<String, Loaded> = HashMap::new();
        for s in lp.steps.iter().filter(|s| s.form == LinkForm::Wiki) {
            if !memo.contains_key(&s.rel_path) {
                let l = self.load(cx, root, &ir, &dir, &anchor, s, &mut found);
                memo.insert(s.rel_path.clone(), l);
            }
        }
        let resolver = DestinationResolver::new();
        let mut steps: Vec<PlanStep> = Vec::with_capacity(lp.steps.len());
        let mut members = Vec::new();
        for s in lp.steps {
            let mut step = PlanStep {
                candidates: vec![resolver.mirrored(&anchor, &s.rel_dir)],
                raw: s.raw,
                rel_path: s.rel_path,
                rel_dir: s.rel_dir,
                skip: None,
                heal: None,
                conflict: None,
            };
            match memo
                .get(&step.rel_path)
                .filter(|_| s.form == LinkForm::Wiki)
            {
                None => {
                    step.skip =
                        Some(OpError::new(error::INDEX_LINK_FORM).with("form", s.form.as_str()));
                }
                Some(l) => {
                    step.candidates.clone_from(&l.candidates);
                    step.skip.clone_from(&l.skip);
                    step.heal.clone_from(&l.heal);
                    // Default destination: the first candidate, the member's own output name.
                    if let (Some(p), Some(dest)) = (&l.parsed, l.candidates.first()) {
                        members.push((steps.len(), self.leaf(p, dest)));
                    }
                }
            }
            steps.push(step);
        }
        let index = ArtifactIndex {
            members: members.iter().map(|(_, m)| *m).collect(),
        };
        for c in index.conflicts() {
            let at: Vec<usize> = c
                .members
                .iter()
                .filter_map(|&m| members.get(m).map(|x| x.0))
                .collect();
            let names: Vec<&str> = at
                .iter()
                .filter_map(|&i| steps.get(i).map(|s| s.rel_path.as_str()))
                .collect();
            let e = conflict_error(&c.rel, names);
            for &i in &at {
                if let Some(s) = steps.get_mut(i) {
                    s.conflict = Some(e.clone());
                }
            }
        }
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
        refuse_conflicts(cx, &r.place.root, &ir, &dir, &confirm)?;
        let (vault, ws, ir, dir) = (r.place.root.clone(), Rc::new(ws), Rc::new(ir), Rc::new(dir));
        let values = Rc::new(confirm.values);
        let rels: Vec<String> = confirm.steps.iter().map(|s| s.rel_path.clone()).collect();
        // A failing step keeps the folders it created; an `OpError` cannot carry them, so each step
        // shares a cell with its result.
        let made: Vec<Created> = rels.iter().map(|_| Created::default()).collect();
        // ponytail: total work per run ~ 1 000 x (1 MiB read + <= 1 MiB render + write) ~ 3 GiB worst case -- add a run-wide byte budget if a real client needs it
        let children: Vec<Box<dyn OpCommand>> = confirm
            .steps
            .into_iter()
            .zip(&made)
            .map(|(step, created)| {
                Box::new(DeliverStep {
                    created: created.clone(),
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
            .zip(rels.into_iter().zip(made))
            .map(|(res, (rel, created))| match res {
                Ok(v) => written(&v, rel),
                Err(e) => StepResult::skipped_after(rel, e, created.take()),
            })
            .collect();
        Ok(BatchResponse::new(results))
    }
}

impl IndexDelivery {
    /// One member's plan entry: its candidates, why it is skipped, where it went when missing, and
    /// the parsed note when it can be delivered. A note that cannot be delivered keeps the mirrored
    /// folder; a SugDir the resolver refuses skips the step with the entry's own code and offers
    /// nothing (D-135).
    #[allow(clippy::too_many_arguments)]
    fn load(
        &self,
        cx: &ExecutionContext<'_>,
        root: &Root,
        ir: &Root,
        dir: &str,
        anchor: &WorkspaceAnchor,
        s: &LinkStep,
        found: &mut Found,
    ) -> Loaded {
        let resolver = DestinationResolver::new();
        let mirrored = vec![resolver.mirrored(anchor, &s.rel_dir)];
        let loaded = read_linked(cx, root, ir, dir, &s.rel_path)
            .and_then(|p| cx.services.delivery.check_whole_file(&p).map(|()| p));
        let p = match loaded {
            Err(e) => {
                // Only a miss heals; the walk runs once per plan, on the first miss.
                let heal = (e.code == error::PATH_NOT_FOUND)
                    .then(|| found.heal(cx, ir, &s.rel_path))
                    .flatten();
                return Loaded::skipped(mirrored, e, heal);
            }
            Ok(p) => p,
        };
        match resolver.candidates(anchor, &s.rel_dir, &p, &self.values) {
            Ok(candidates) => Loaded {
                candidates,
                skip: None,
                heal: None,
                parsed: Some(p),
            },
            Err(d) => {
                // The refused entry, rendered, names the culprit for every rule.
                let entry = d.dest_dir.clone();
                let e = dest_error(d);
                let e = if entry.is_empty() {
                    e
                } else {
                    e.with("entry", entry)
                };
                Loaded::skipped(Vec::new(), e, None)
            }
        }
    }

    /// A member planned to `dest` with its own output name and the plan's values.
    fn leaf<'a>(&'a self, p: &'a ParsedArtifact, dest: &'a str) -> WholeFileArtifact<'a> {
        WholeFileArtifact {
            delivery: KindRegistry::of(p.frontmatter.artifact_type).delivery(),
            p,
            req: DeliveryRequest {
                block: None,
                file_name: None,
                values: &self.values,
                dest_dir: dest,
            },
        }
    }
}

/// One linked file as the plan saw it.
struct Loaded {
    candidates: Vec<String>,
    skip: Option<OpError>,
    heal: Option<Heal>,
    parsed: Option<ParsedArtifact>,
}

impl Loaded {
    fn skipped(candidates: Vec<String>, e: OpError, heal: Option<Heal>) -> Self {
        Self {
            candidates,
            skip: Some(e),
            heal,
            parsed: None,
        }
    }
}

/// The `.md` paths under the index's folder, walked on the first miss (names only).
#[derive(Default)]
struct Found(Option<Result<Vec<String>, ()>>);

impl Found {
    /// Where the missing `rel` went; `None` when the walk itself failed (a cap, an I/O error).
    fn heal(&mut self, cx: &ExecutionContext<'_>, ir: &Root, rel: &str) -> Option<Heal> {
        let files = self
            .0
            .get_or_insert_with(|| index_files(cx, ir).map_err(|_| ()));
        files.as_ref().ok().map(|f| LinkHealer::new().heal(rel, f))
    }
}

/// Every `.md` under the index-folder root `ir`, root-relative. `max_file` 0 reads nothing: a
/// non-empty file reaches the visitor as `TooLarge`, its path is all healing needs.
pub(super) fn index_files(cx: &ExecutionContext<'_>, ir: &Root) -> Result<Vec<String>, OpError> {
    let mut files = Vec::new();
    cx.services
        .stores
        .walker(std::slice::from_ref(ir))
        .walk(&[(0, "")], 0, WalkMode::List, &mut |_, rel, _| {
            files.push(rel.to_owned());
        })
        .map_err(|e| cx.services.errors.rootless(e))?;
    Ok(files)
}

/// `index.run` refuses before any write when two steps would write one workspace path (D-140); a
/// step that cannot be read or planned is left out, it skips on its own.
// shortcut: members are read and rendered here and again by their step (<= 2x the run's work);
// hand the plans to the steps if a real index proves slow.
fn refuse_conflicts(
    cx: &ExecutionContext<'_>,
    root: &Root,
    ir: &Root,
    dir: &str,
    confirm: &RunConfirm,
) -> Result<(), OpError> {
    let links = LinkResolver::new();
    let parsed: Vec<Option<ParsedArtifact>> = confirm
        .steps
        .iter()
        .map(|s| {
            let rel = links.safe_rel_path(&s.rel_path).ok()?;
            read_linked(cx, root, ir, dir, &rel).ok()
        })
        .collect();
    let members: Vec<(usize, WholeFileArtifact<'_>)> = parsed
        .iter()
        .zip(&confirm.steps)
        .enumerate()
        .filter_map(|(i, (p, s))| {
            let p = p.as_ref()?;
            let leaf = WholeFileArtifact {
                delivery: KindRegistry::of(p.frontmatter.artifact_type).delivery(),
                p,
                req: DeliveryRequest {
                    block: None,
                    file_name: s.file_name.as_deref(),
                    values: &confirm.values,
                    dest_dir: &s.dest_dir,
                },
            };
            Some((i, leaf))
        })
        .collect();
    let index = ArtifactIndex {
        members: members.iter().map(|(_, m)| *m).collect(),
    };
    match index.conflicts().into_iter().next() {
        None => Ok(()),
        Some(c) => {
            let names = c
                .members
                .iter()
                .filter_map(|&m| members.get(m))
                .filter_map(|(i, _)| confirm.steps.get(*i))
                .map(|s| s.rel_path.as_str());
            Err(conflict_error(&c.rel, names))
        }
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
        created_dirs: get("createdDirs")
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|d| d.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default(),
    }
}

/// One `index.run` step: read the linked file through the index-folder root and deliver it. Any error
/// skips the step, never the run. Pattern: Command (a child of the batch).
struct DeliverStep {
    created: Created,
    vault: Root,
    ws: Rc<Root>,
    ir: Rc<Root>,
    dir: Rc<String>,
    values: Rc<Values>,
    step: RunStep,
}

/// The folders one step created, shared between the step and the batch's result (a failure cannot
/// carry them in its `OpError`).
type Created = Rc<std::cell::RefCell<Vec<String>>>;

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
        let w = cx
            .services
            .delivery
            .deliver_tracked(cx, &self.ws, &file, None)
            .map_err(|f| {
                *self.created.borrow_mut() = f.created_dirs;
                f.error
            })?;
        serde_json::to_value(w).map_err(|_| OpError::new(error::OP_INTERNAL))
    }
}

/// `index.not_index` unless the parsed file is a template index.
pub(super) fn check_index(p: &ParsedArtifact, path: &str) -> Result<(), OpError> {
    if DeliverableFactory::new().is_index(&p.frontmatter) {
        Ok(())
    } else {
        Err(OpError::new(error::INDEX_NOT_INDEX).with("path", path))
    }
}

/// A `Root` on the index's own directory (🔒 R-22): a symlink inside it reaching another vault folder
/// is contained to the vault but not to here. Returns the root and the virtual `index_dir`.
pub(super) fn index_root(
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
