//! The type move as a command: copy, verify, switch, delete.

use std::cell::RefCell;
use std::path::Path;

use mda_core::hash::ContentHash;
use mda_core::ports::StoreError;
use mda_vault::Location;
use mda_vault::config::MachineConfig;

use super::MovePlan;
use crate::OpError;
use crate::artifact::MAX_ARTIFACT_BYTES;
use crate::command::ExecutionContext;
use crate::error::{MOVE_SOURCE_KEPT, MOVE_TARGET_EXISTS};
use crate::location::{LocationView, persist_location};
use crate::steps::{ReversibleStep, StepRunner};
use crate::types_move::ApplyResponse;
use crate::types_move::shared::{conflict, hash_of, left_warning};

/// (target path, hash) of each copy this call made.
type Made = RefCell<Vec<(String, String)>>;

/// Executes a [`MovePlan`] as reversible steps. Pattern: Command (receiver: the plan).
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_ops::services::type_move::TypeMoveCommand) {}
/// ```
pub struct TypeMoveCommand {
    pub plan: MovePlan,
}

impl TypeMoveCommand {
    /// A command over `plan`.
    pub const fn new(plan: MovePlan) -> Self {
        Self { plan }
    }

    /// Run copy → verify → switch → delete through `runner`.
    pub fn execute(
        self,
        cx: &ExecutionContext<'_>,
        runner: &StepRunner,
    ) -> Result<ApplyResponse, OpError> {
        let p = self.plan;
        let made = Made::default();
        let mut steps: Vec<Box<dyn ReversibleStep + '_>> = vec![
            Box::new(CopyStep {
                plan: &p,
                made: &made,
            }),
            Box::new(VerifyStep {
                plan: &p,
                made: &made,
            }),
            Box::new(SwitchStep {
                plan: &p,
                config: Some(p.config.clone()),
                location: p.location.clone(),
            }),
            Box::new(DeleteStep { plan: &p }),
        ];
        let delete_warnings = runner.run(cx, &mut steps)?;
        let mut warnings: Vec<OpError> = left_warning(p.left).into_iter().collect();
        warnings.extend(delete_warnings);
        Ok(ApplyResponse {
            moved: p.files.len(),
            location: LocationView::of(&p.target),
            warnings,
        })
    }
}

/// Copy every retained buffer, never overwriting. Pattern: Command (reversible).
struct CopyStep<'a> {
    plan: &'a MovePlan,
    made: &'a Made,
}

impl ReversibleStep for CopyStep<'_> {
    fn name(&self) -> &'static str {
        "copy"
    }

    fn run(&mut self, cx: &ExecutionContext<'_>) -> Result<Vec<OpError>, OpError> {
        let target = &self.plan.target;
        let store = cx.services.stores.store(&target.root);
        for (s, rel) in self.plan.sources.iter().zip(&self.plan.rels) {
            match store.create_new(Path::new(rel), &s.bytes) {
                Ok(()) => self
                    .made
                    .borrow_mut()
                    .push((rel.clone(), hash_of(&s.bytes))),
                Err(StoreError::Exists { .. }) => {
                    return Err(OpError::new(MOVE_TARGET_EXISTS).with("path", s.virt.as_str()));
                }
                Err(e) => return Err(cx.services.errors.at_virtual(e, &target.root, &s.virt)),
            }
        }
        Ok(Vec::new())
    }

    /// Delete this call's copies, hash-checked; a copy that cannot be removed stays (logged).
    fn undo(&mut self, cx: &ExecutionContext<'_>) -> Result<(), OpError> {
        let store = cx.services.stores.store(&self.plan.target.root);
        for (rel, hash) in self.made.borrow().iter() {
            let hash = ContentHash::from_hex(hash);
            if let Err(e) = store.delete(Path::new(rel), &hash, MAX_ARTIFACT_BYTES) {
                log::warn!("move: copy {rel} left in place: {e}");
            }
        }
        Ok(())
    }
}

/// Read each copy back and compare its hash. Pattern: Command (reversible; the copy step undoes).
struct VerifyStep<'a> {
    plan: &'a MovePlan,
    made: &'a Made,
}

impl ReversibleStep for VerifyStep<'_> {
    fn name(&self) -> &'static str {
        "verify"
    }

    fn run(&mut self, cx: &ExecutionContext<'_>) -> Result<Vec<OpError>, OpError> {
        let root = &self.plan.target.root;
        let store = cx.services.stores.store(root);
        for ((rel, hash), s) in self.made.borrow().iter().zip(&self.plan.sources) {
            let back = store
                .read(Path::new(rel), MAX_ARTIFACT_BYTES)
                .map_err(|e| cx.services.errors.at_virtual(e, root, &s.virt))?;
            let actual = hash_of(&back);
            if actual != *hash {
                return Err(conflict(&s.virt, hash, &actual));
            }
        }
        Ok(Vec::new())
    }

    fn undo(&mut self, _cx: &ExecutionContext<'_>) -> Result<(), OpError> {
        Ok(())
    }
}

/// Point the type at the target in the machine file. Pattern: Command (reversible).
struct SwitchStep<'a> {
    plan: &'a MovePlan,
    config: Option<MachineConfig>,
    location: Option<Location>,
}

impl ReversibleStep for SwitchStep<'_> {
    fn name(&self) -> &'static str {
        "switch"
    }

    fn run(&mut self, cx: &ExecutionContext<'_>) -> Result<Vec<OpError>, OpError> {
        let config = self
            .config
            .take()
            .ok_or_else(|| OpError::new(crate::error::CONFIG_INVALID))?;
        persist_location(
            cx,
            &self.plan.config_dir,
            config,
            self.plan.artifact_type,
            self.location.take(),
        )?;
        Ok(Vec::new())
    }

    /// Nothing: a failed write leaves the machine file as it was, and only `delete` follows.
    fn undo(&mut self, _cx: &ExecutionContext<'_>) -> Result<(), OpError> {
        Ok(())
    }
}

/// After the switch: delete each source, hash-checked; a failure is a `move.source_kept` warning.
/// Pattern: Command (reversible: past the switch nothing is undone).
struct DeleteStep<'a> {
    plan: &'a MovePlan,
}

impl ReversibleStep for DeleteStep<'_> {
    fn name(&self) -> &'static str {
        "delete"
    }

    fn run(&mut self, cx: &ExecutionContext<'_>) -> Result<Vec<OpError>, OpError> {
        let store = cx.services.stores.store(&self.plan.source.root);
        Ok(self
            .plan
            .sources
            .iter()
            .filter(|s| {
                let hash = ContentHash::of(&s.bytes);
                store
                    .delete(Path::new(&s.rel), &hash, MAX_ARTIFACT_BYTES)
                    .is_err()
            })
            .map(|s| OpError::new(MOVE_SOURCE_KEPT).with("path", s.virt.as_str()))
            .collect())
    }

    fn undo(&mut self, _cx: &ExecutionContext<'_>) -> Result<(), OpError> {
        Ok(())
    }
}
