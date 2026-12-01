//! `GuardedExecutor`: the proxy that asks a policy before running.

use serde_json::Value;

use super::{Caller, OpExecutor, Policy};
use crate::OpError;
use crate::command::{ExecutionContext, OpCommand};

/// Pattern: Proxy (protection). Asks the [`Policy`] first; on denial the inner executor is never
/// reached, so the command executes nothing.
///
/// # Examples
///
/// ```
/// use mda_ops::executor::{Caller, FrontEnd, OpExecutor, direct::CoreExecutor, guarded::GuardedExecutor, policy::AllowAll};
/// let caller = Caller { front: FrontEnd::Cli, allow_write: false };
/// let g = GuardedExecutor::new(Box::new(CoreExecutor), Box::new(AllowAll), caller);
/// let _: &dyn OpExecutor = &g;
/// ```
pub struct GuardedExecutor {
    inner: Box<dyn OpExecutor>,
    policy: Box<dyn Policy>,
    caller: Caller,
}

impl GuardedExecutor {
    /// Wrap `inner`; every command must pass `policy` for `caller`.
    pub fn new(inner: Box<dyn OpExecutor>, policy: Box<dyn Policy>, caller: Caller) -> Self {
        Self {
            inner,
            policy,
            caller,
        }
    }
}

impl OpExecutor for GuardedExecutor {
    fn run(&self, cx: &ExecutionContext<'_>, cmd: Box<dyn OpCommand>) -> Result<Value, OpError> {
        self.policy.check(&self.caller, cmd.as_ref())?;
        self.inner.run(cx, cmd)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{OpClass, OpMeta, OpRun};
    use crate::executor::{FrontEnd, direct::CoreExecutor, policy::AllowAll};
    use std::path::PathBuf;

    struct DenyAll;
    impl Policy for DenyAll {
        fn check(&self, _: &Caller, _: &dyn OpCommand) -> Result<(), OpError> {
            Err(OpError::new(crate::error::OP_UNKNOWN)) // no denial code exists yet
        }
    }

    struct Writer(PathBuf);
    impl OpMeta for Writer {
        const NAME: &'static str = "t.write";
        const CLASS: OpClass = OpClass::VaultWrite;
    }
    impl OpRun for Writer {
        fn execute(self: Box<Self>, _: &ExecutionContext<'_>) -> Result<Value, OpError> {
            std::fs::write(&self.0, b"x").map_err(|_| OpError::new(crate::error::OP_INTERNAL))?;
            Ok(Value::Null)
        }
    }

    fn caller() -> Caller {
        Caller {
            front: FrontEnd::Mcp,
            allow_write: false,
        }
    }
    fn sink(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("mda-guarded-{}-{name}", std::process::id()));
        let _ = std::fs::remove_file(&p);
        p
    }

    #[test]
    fn denied_command_executes_nothing() {
        let path = sink("denied");
        let ctx = crate::Ctx::new(None);
        let (s, sv) = (
            crate::session::Session::from_ctx(&ctx),
            crate::services::Services::for_ctx(&ctx),
        );
        let g = GuardedExecutor::new(Box::new(CoreExecutor), Box::new(DenyAll), caller());
        let e = g
            .run(
                &ExecutionContext {
                    ctx: &ctx,
                    session: &s,
                    services: &sv,
                },
                Box::new(Writer(path.clone())),
            )
            .unwrap_err();
        assert_eq!(e.code, crate::error::OP_UNKNOWN);
        assert!(!path.exists(), "denied command wrote its sink");
    }

    #[test]
    fn allowed_command_runs() {
        let path = sink("allowed");
        let ctx = crate::Ctx::new(None);
        let (s, sv) = (
            crate::session::Session::from_ctx(&ctx),
            crate::services::Services::for_ctx(&ctx),
        );
        let g = GuardedExecutor::new(Box::new(CoreExecutor), Box::new(AllowAll), caller());
        g.run(
            &ExecutionContext {
                ctx: &ctx,
                session: &s,
                services: &sv,
            },
            Box::new(Writer(path.clone())),
        )
        .unwrap();
        assert!(path.exists());
        let _ = std::fs::remove_file(&path);
    }
}
