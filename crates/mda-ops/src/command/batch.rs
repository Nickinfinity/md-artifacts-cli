//! A command that runs several commands.

use serde_json::Value;

use super::{ExecutionContext, OpClass, OpCommand};
use crate::OpError;
use crate::executor::OpExecutor;
use crate::executor::direct::CoreExecutor;

/// Runs N child commands on `CoreExecutor` after one pass through the Proxy (D-138). Pattern:
/// Composite Command.
///
/// # Examples
///
/// ```
/// let b = mda_ops::command::BatchCommand::new("t.batch", mda_ops::command::OpClass::Read, vec![]).unwrap();
/// assert!(b.is_empty());
/// ```
pub struct BatchCommand {
    name: &'static str,
    class: OpClass,
    children: Vec<Box<dyn OpCommand>>,
}

impl BatchCommand {
    /// Whether the batch has no children.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.children.is_empty()
    }

    /// A batch of `children`; refused (`op.internal`) if a child's class differs from the batch's,
    /// because the Proxy checks only the batch's class.
    pub fn new(
        name: &'static str,
        class: OpClass,
        children: Vec<Box<dyn OpCommand>>,
    ) -> Result<Self, OpError> {
        if children.iter().any(|c| c.class() != class) {
            return Err(OpError::new(crate::error::OP_INTERNAL));
        }
        Ok(Self {
            name,
            class,
            children,
        })
    }

    /// Run every child; one result each, in order.
    pub fn run(self, cx: &ExecutionContext<'_>) -> Vec<Result<Value, OpError>> {
        // Children never reach the caller's policy: the batch's own class was checked once (D-138).
        let core = CoreExecutor;
        self.children.into_iter().map(|c| core.run(cx, c)).collect()
    }
}

impl OpCommand for BatchCommand {
    fn name(&self) -> &'static str {
        self.name
    }

    fn class(&self) -> OpClass {
        self.class
    }

    /// A JSON array of the children's results (D-145).
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<Value, OpError> {
        let items = self
            .run(cx)
            .into_iter()
            .map(|r| match r {
                Ok(v) => serde_json::json!({ "ok": v }),
                Err(e) => serde_json::json!({ "error": e }),
            })
            .collect();
        Ok(Value::Array(items))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{OpMeta, OpRun};
    use crate::executor::guarded::GuardedExecutor;
    use crate::executor::{Caller, FrontEnd, Policy};
    use std::cell::Cell;
    use std::rc::Rc;

    struct Count(Rc<Cell<usize>>);
    impl Policy for Count {
        fn check(&self, _: &Caller, _: &dyn OpCommand) -> Result<(), OpError> {
            self.0.set(self.0.get() + 1);
            Ok(())
        }
    }

    struct Child(Rc<Cell<usize>>);
    impl OpMeta for Child {
        const NAME: &'static str = "t.child";
        const CLASS: OpClass = OpClass::Read;
    }
    impl OpRun for Child {
        fn execute(self: Box<Self>, _: &ExecutionContext<'_>) -> Result<Value, OpError> {
            self.0.set(self.0.get() + 1);
            Ok(Value::from(self.0.get()))
        }
    }

    #[test]
    fn batch_passes_the_proxy_once_and_runs_every_child() {
        let (asked, ran) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
        let kids: Vec<Box<dyn OpCommand>> =
            (0..3).map(|_| Box::new(Child(ran.clone())) as _).collect();
        let batch = BatchCommand::new("t.batch", OpClass::Read, kids).unwrap();
        let caller = Caller {
            front: FrontEnd::Mcp,
            allow_write: false,
        };
        let g = GuardedExecutor::new(
            Box::new(CoreExecutor),
            Box::new(Count(asked.clone())),
            caller,
        );
        let v = crate::testing::Fixture::new(None)
            .with(|cx| g.run(cx, Box::new(batch)))
            .unwrap();
        assert_eq!(asked.get(), 1);
        assert_eq!(ran.get(), 3);
        assert_eq!(v, serde_json::json!([{"ok": 1}, {"ok": 2}, {"ok": 3}]));
    }

    struct Writer;
    impl OpMeta for Writer {
        const NAME: &'static str = "t.writer";
        const CLASS: OpClass = OpClass::VaultWrite;
    }
    impl OpRun for Writer {
        fn execute(self: Box<Self>, _: &ExecutionContext<'_>) -> Result<Value, OpError> {
            Ok(Value::Null)
        }
    }

    #[test]
    fn read_batch_refuses_a_write_child() {
        let kids: Vec<Box<dyn OpCommand>> = vec![Box::new(Writer)];
        let e = BatchCommand::new("t.batch", OpClass::Read, kids)
            .err()
            .unwrap();
        assert_eq!(e.code, crate::error::OP_INTERNAL);
    }

    #[test]
    fn child_error_is_tagged() {
        struct Bad;
        impl OpMeta for Bad {
            const NAME: &'static str = "t.bad";
            const CLASS: OpClass = OpClass::Read;
        }
        impl OpRun for Bad {
            fn execute(self: Box<Self>, _: &ExecutionContext<'_>) -> Result<Value, OpError> {
                Err(OpError::new(crate::error::OP_UNKNOWN))
            }
        }
        let b = BatchCommand::new("t.batch", OpClass::Read, vec![Box::new(Bad)]).unwrap();
        let v = crate::testing::Fixture::new(None)
            .with(|cx| Box::new(b).execute(cx))
            .unwrap();
        assert_eq!(v[0]["error"]["code"], crate::error::OP_UNKNOWN);
    }
}
