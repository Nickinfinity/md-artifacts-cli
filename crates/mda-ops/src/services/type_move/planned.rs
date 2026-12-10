//! The type move as a plan-then-apply command.

use super::{MovePlan, TypeMoveCommand};
use crate::command::{ExecutionContext, PlannedCommand};
use crate::location::{LocationSpec, check_location, place_for, resolve};
use crate::scope::FileRef;
use crate::steps::StepRunner;
use crate::types_move::shared;
use crate::types_move::{ApplyRequest, ApplyResponse, PlanResponse};
use crate::vault::machine;
use crate::{ArtifactType, OpError};

/// A type and where it would go. Pattern: Command (`PlannedCommand`: plan reports conflicts,
/// apply re-checks overlap and bounds).
///
/// # Examples
///
/// ```
/// use mda_ops::services::type_move::TypeMove;
/// use mda_ops::location::LocationSpec;
/// let _ = TypeMove { t: mda_ops::ArtifactType::Snippet, to: LocationSpec::default() };
/// ```
pub struct TypeMove {
    pub t: ArtifactType,
    pub to: LocationSpec,
}

impl PlannedCommand for TypeMove {
    type Plan = PlanResponse;
    type Confirm = Vec<FileRef>;
    type Applied = ApplyResponse;

    fn plan(&self, cx: &ExecutionContext<'_>) -> Result<PlanResponse, OpError> {
        let t = self.t;
        let (_, cfg) = machine(cx)?;
        let loc = self.to.to_location(t)?;
        check_location(cx, &cfg, t, loc.as_ref())?;
        let target = place_for(cx, t, loc.as_ref())?;
        let (files, left) = shared::walk_source(cx, t, &resolve(cx, t)?)?;
        let mut conflicts = Vec::new();
        for s in &files {
            let clash = match shared::target_rel(cx, t, &target, &s.virt) {
                Ok(rel) => shared::occupied(cx, &target, &rel, &s.virt)?,
                Err(e) if e.code == crate::error::MOVE_BAD_PATH => true,
                Err(e) => return Err(e),
            };
            if clash {
                conflicts.push(s.virt.clone());
            }
        }
        Ok(PlanResponse {
            bytes: files.iter().map(|s| s.bytes.len() as u64).sum(),
            files: files
                .iter()
                .map(|s| FileRef {
                    path: s.virt.clone(),
                    hash: shared::hash_of(&s.bytes),
                })
                .collect(),
            conflicts,
            warnings: shared::left_warning(left).into_iter().collect(),
        })
    }

    fn apply(
        self,
        cx: &ExecutionContext<'_>,
        files: Vec<FileRef>,
    ) -> Result<ApplyResponse, OpError> {
        let req = ApplyRequest {
            artifact_type: self.t,
            to: self.to,
            files,
        };
        TypeMoveCommand::new(MovePlan::build(cx, &req)?).execute(cx, &StepRunner)
    }
}
