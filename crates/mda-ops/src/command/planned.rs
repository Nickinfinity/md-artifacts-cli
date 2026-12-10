//! Plan-then-apply commands.

use serde::Serialize;

use super::ExecutionContext;
use crate::OpError;

/// An operation with a read-only plan and a separate apply. Pattern: Command (`plan` / `apply`).
///
/// # Examples
///
/// ```
/// fn _takes<P: mda_ops::command::PlannedCommand>() {}
/// ```
pub trait PlannedCommand {
    /// What `plan` reports.
    type Plan: Serialize;
    /// What `apply` needs beyond the plan (D-144).
    type Confirm;
    /// What `apply` reports.
    type Applied: Serialize;

    /// Read-only: what applying would do.
    fn plan(&self, cx: &ExecutionContext<'_>) -> Result<Self::Plan, OpError>;
    /// Do it.
    fn apply(
        self,
        cx: &ExecutionContext<'_>,
        confirm: Self::Confirm,
    ) -> Result<Self::Applied, OpError>;
}
