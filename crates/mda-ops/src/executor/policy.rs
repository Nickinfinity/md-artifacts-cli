//! Policies: `AllowAll`, `AllOf`, `AnyOf`.

use super::{Caller, Policy};
use crate::OpError;
use crate::command::OpCommand;

/// Pattern: Null Object (Policy). Lets every command run.
///
/// # Examples
///
/// ```
/// use mda_ops::executor::{Caller, FrontEnd, Policy, policy::AllowAll};
/// use mda_ops::command::{OpClass, OpMeta, OpRun, OpCommand, ExecutionContext};
/// struct P;
/// impl OpMeta for P { const NAME: &'static str = "t.p"; const CLASS: OpClass = OpClass::Read; }
/// impl OpRun for P {
///     fn execute(self: Box<Self>, _: &ExecutionContext<'_>) -> Result<serde_json::Value, mda_ops::OpError> { Ok(().into()) }
/// }
/// let c = Caller { front: FrontEnd::Cli, allow_write: false };
/// assert!(AllowAll.check(&c, &P).is_ok());
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct AllowAll;

impl Policy for AllowAll {
    fn check(&self, _: &Caller, _: &dyn OpCommand) -> Result<(), OpError> {
        Ok(())
    }
}

/// Pattern: Composite (Policy, conjunction). Every member must allow; the first denial is returned.
/// Zero members allow (the empty conjunction).
///
/// # Examples
///
/// ```
/// use mda_ops::executor::policy::{AllOf, AllowAll};
/// let _all = AllOf::new(vec![Box::new(AllowAll), Box::new(AllowAll)]);
/// ```
pub struct AllOf(Vec<Box<dyn Policy>>);

impl AllOf {
    /// Combine `members`.
    pub fn new(members: Vec<Box<dyn Policy>>) -> Self {
        Self(members)
    }
}

impl Policy for AllOf {
    fn check(&self, caller: &Caller, cmd: &dyn OpCommand) -> Result<(), OpError> {
        self.0.iter().try_for_each(|p| p.check(caller, cmd))
    }
}

/// Pattern: Composite (Policy, disjunction). One allowing member suffices; otherwise the last
/// denial is returned. Zero members **deny** (safer than the vacuous allow): the error is
/// `op.unknown` until a real denial code lands.
///
/// # Examples
///
/// ```
/// use mda_ops::executor::policy::{AnyOf, AllowAll};
/// let _any = AnyOf::new(vec![Box::new(AllowAll)]);
/// ```
pub struct AnyOf(Vec<Box<dyn Policy>>);

impl AnyOf {
    /// Combine `members`.
    pub fn new(members: Vec<Box<dyn Policy>>) -> Self {
        Self(members)
    }
}

impl Policy for AnyOf {
    fn check(&self, caller: &Caller, cmd: &dyn OpCommand) -> Result<(), OpError> {
        let mut last = OpError::new(crate::error::OP_UNKNOWN);
        for p in &self.0 {
            match p.check(caller, cmd) {
                Ok(()) => return Ok(()),
                Err(e) => last = e,
            }
        }
        Err(last)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{ExecutionContext, OpClass, OpMeta, OpRun};
    use crate::executor::FrontEnd;

    struct Cmd;
    impl OpMeta for Cmd {
        const NAME: &'static str = "t.cmd";
        const CLASS: OpClass = OpClass::Read;
    }
    impl OpRun for Cmd {
        fn execute(
            self: Box<Self>,
            _: &ExecutionContext<'_>,
        ) -> Result<serde_json::Value, OpError> {
            Ok(serde_json::Value::Null)
        }
    }
    struct Deny;
    impl Policy for Deny {
        fn check(&self, _: &Caller, _: &dyn OpCommand) -> Result<(), OpError> {
            Err(OpError::new(crate::error::OP_BAD_REQUEST))
        }
    }
    const C: Caller = Caller {
        front: FrontEnd::Cli,
        allow_write: false,
    };

    fn b<P: Policy + 'static>(p: P) -> Box<dyn Policy> {
        Box::new(p)
    }

    #[test]
    fn all_of() {
        assert!(AllOf::new(vec![]).check(&C, &Cmd).is_ok());
        assert!(
            AllOf::new(vec![b(AllowAll), b(AllowAll)])
                .check(&C, &Cmd)
                .is_ok()
        );
        let e = AllOf::new(vec![b(AllowAll), b(Deny)])
            .check(&C, &Cmd)
            .unwrap_err();
        assert_eq!(e.code, crate::error::OP_BAD_REQUEST);
    }

    #[test]
    fn any_of() {
        assert!(AnyOf::new(vec![]).check(&C, &Cmd).is_err());
        assert!(
            AnyOf::new(vec![b(Deny), b(AllowAll)])
                .check(&C, &Cmd)
                .is_ok()
        );
        assert!(AnyOf::new(vec![b(Deny), b(Deny)]).check(&C, &Cmd).is_err());
    }
}
