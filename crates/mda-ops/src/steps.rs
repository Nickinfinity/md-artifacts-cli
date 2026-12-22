//! Compensation (W8, D-105, D-110): a multi-step write whose steps undo themselves.

use crate::OpError;
use crate::command::ExecutionContext;

/// One step of a compensated operation. Pattern: Command (reversible).
///
/// # Examples
///
/// ```
/// fn _takes(_: &mut dyn mda_ops::steps::ReversibleStep) {}
/// ```
pub trait ReversibleStep {
    /// The step's name (for the log).
    fn name(&self) -> &'static str;

    /// Do the step; the warnings (e.g. `move.source_kept`) are merged by the runner.
    fn run(&mut self, cx: &ExecutionContext<'_>) -> Result<Vec<OpError>, OpError>;

    /// Undo the step's work (and any partial work of a failed `run`).
    fn undo(&mut self, cx: &ExecutionContext<'_>) -> Result<(), OpError>;
}

/// Runs steps in order; on a failure undoes the failing step, then the earlier ones in reverse.
/// Pattern: Command (invoker with compensation).
///
/// # Examples
///
/// ```
/// let _r = mda_ops::steps::StepRunner;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct StepRunner;

impl StepRunner {
    /// Run `steps`; a failed undo is logged and the run continues (D-105).
    pub fn run(
        &self,
        cx: &ExecutionContext<'_>,
        steps: &mut [Box<dyn ReversibleStep + '_>],
    ) -> Result<Vec<OpError>, OpError> {
        let mut warnings = Vec::new();
        let mut done = 0;
        while let Some(step) = steps.get_mut(done) {
            match step.run(cx) {
                Ok(w) => warnings.extend(w),
                Err(e) => {
                    // the failing step too: it may have left partial work
                    for s in steps.iter_mut().take(done + 1).rev() {
                        if let Err(u) = s.undo(cx) {
                            log::warn!("step {} could not be undone: {}", s.name(), u.code);
                        }
                    }
                    return Err(e);
                }
            }
            done += 1;
        }
        Ok(warnings)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;

    type Log = Rc<RefCell<Vec<String>>>;

    struct Fake {
        name: &'static str,
        log: Log,
        fail_run: bool,
        fail_undo: bool,
    }

    impl ReversibleStep for Fake {
        fn name(&self) -> &'static str {
            self.name
        }
        fn run(&mut self, _: &ExecutionContext<'_>) -> Result<Vec<OpError>, OpError> {
            self.log.borrow_mut().push(format!("run {}", self.name));
            if self.fail_run {
                return Err(OpError::new("test.run"));
            }
            Ok(vec![OpError::new("test.warn")])
        }
        fn undo(&mut self, _: &ExecutionContext<'_>) -> Result<(), OpError> {
            self.log.borrow_mut().push(format!("undo {}", self.name));
            if self.fail_undo {
                return Err(OpError::new("test.undo"));
            }
            Ok(())
        }
    }

    fn fakes(log: &Log, spec: &[(&'static str, bool, bool)]) -> Vec<Box<dyn ReversibleStep>> {
        spec.iter()
            .map(|&(name, fail_run, fail_undo)| {
                Box::new(Fake {
                    name,
                    log: log.clone(),
                    fail_run,
                    fail_undo,
                }) as Box<dyn ReversibleStep>
            })
            .collect()
    }

    #[test]
    fn all_steps_pass_and_warnings_merge() {
        crate::services::memory::run("steps-ok", |cx, _| {
            let log = Log::default();
            let mut steps = fakes(&log, &[("a", false, false), ("b", false, false)]);
            let w = StepRunner.run(cx, &mut steps).unwrap();
            assert_eq!(w.len(), 2);
            assert_eq!(*log.borrow(), ["run a", "run b"]);
        });
    }

    #[test]
    fn failure_undoes_the_failing_step_then_earlier_ones_in_reverse() {
        crate::services::memory::run("steps-fail", |cx, _| {
            let log = Log::default();
            let mut steps = fakes(
                &log,
                &[
                    ("a", false, false),
                    ("b", false, false),
                    ("c", true, false),
                    ("d", false, false),
                ],
            );
            let e = StepRunner.run(cx, &mut steps).unwrap_err();
            assert_eq!(e.code, "test.run");
            assert_eq!(
                *log.borrow(),
                ["run a", "run b", "run c", "undo c", "undo b", "undo a"]
            );
        });
    }

    #[test]
    fn a_failed_undo_is_logged_and_the_run_continues() {
        crate::services::memory::run("steps-undo-fail", |cx, _| {
            let log = Log::default();
            let mut steps = fakes(
                &log,
                &[("a", false, false), ("b", false, true), ("c", true, false)],
            );
            let e = StepRunner.run(cx, &mut steps).unwrap_err();
            assert_eq!(e.code, "test.run");
            assert_eq!(
                *log.borrow(),
                ["run a", "run b", "run c", "undo c", "undo b", "undo a"]
            );
        });
    }
}
