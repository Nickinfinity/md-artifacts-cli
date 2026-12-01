//! `InProcessClient`: the client port served in this process.

use serde_json::Value;

use super::EngineClient;
use crate::command::{ExecutionContext, factory};
use crate::executor::direct::CoreExecutor;
use crate::executor::guarded::GuardedExecutor;
use crate::executor::policy::AllowAll;
use crate::executor::{Caller, OpExecutor, Policy};
use crate::services::Services;
use crate::session::Session;
use crate::{Ctx, OpError};

/// Builds the command from the registry and runs it through the guarded executor stack.
///
/// Pattern: Proxy (real subject of the client port).
///
/// # Examples
///
/// ```
/// use mda_ops::client::{EngineClient, in_process::InProcessClient};
/// use mda_ops::executor::{Caller, FrontEnd};
/// let ctx = mda_ops::Ctx::new(None);
/// let c = InProcessClient::new(&ctx, Caller { front: FrontEnd::Cli, allow_write: true });
/// assert_eq!(c.call("nope", serde_json::json!({})).unwrap_err().code, "op.unknown");
/// ```
pub struct InProcessClient<'a> {
    ctx: &'a Ctx,
    services: Held<'a>,
    executor: GuardedExecutor,
}

/// The services a client runs with: injected by the composition root, or built from `ctx` (the
/// D-36 fallback, deleted at the W4c close).
enum Held<'a> {
    Own(Box<Services>),
    Injected(&'a Services),
}

impl Held<'_> {
    fn get(&self) -> &Services {
        match self {
            Self::Own(s) => s,
            Self::Injected(s) => s,
        }
    }
}

impl<'a> InProcessClient<'a> {
    /// A client over `ctx` that lets every command run ([`AllowAll`]).
    pub fn new(ctx: &'a Ctx, caller: Caller) -> Self {
        Self::with_policy(ctx, caller, Box::new(AllowAll))
    }

    /// A client over `ctx` guarded by `policy`.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_ops::client::{EngineClient, in_process::InProcessClient};
    /// use mda_ops::executor::{Caller, FrontEnd, policy::AllowAll};
    /// let ctx = mda_ops::Ctx::new(None);
    /// let caller = Caller { front: FrontEnd::Serve, allow_write: false };
    /// let c = InProcessClient::with_policy(&ctx, caller, Box::new(AllowAll));
    /// assert!(c.call("system.version", serde_json::Value::Null).is_ok());
    /// ```
    pub fn with_policy(ctx: &'a Ctx, caller: Caller, policy: Box<dyn Policy>) -> Self {
        let executor = GuardedExecutor::new(Box::new(CoreExecutor), policy, caller);
        Self {
            ctx,
            services: Held::Own(Box::new(Services::for_ctx(ctx))),
            executor,
        }
    }

    /// A client over `ctx` running with `services` injected by the composition root.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_ops::client::{EngineClient, in_process::InProcessClient};
    /// use mda_ops::executor::{Caller, FrontEnd, policy::AllowAll};
    /// let ctx = mda_ops::Ctx::new(None);
    /// let sv = mda_ops::services::Services::fs(None);
    /// let caller = Caller { front: FrontEnd::Cli, allow_write: true };
    /// let c = InProcessClient::with_services(&ctx, caller, Box::new(AllowAll), &sv);
    /// assert!(c.call("system.version", serde_json::Value::Null).is_ok());
    /// ```
    pub fn with_services(
        ctx: &'a Ctx,
        caller: Caller,
        policy: Box<dyn Policy>,
        services: &'a Services,
    ) -> Self {
        let executor = GuardedExecutor::new(Box::new(CoreExecutor), policy, caller);
        Self {
            ctx,
            services: Held::Injected(services),
            executor,
        }
    }
}

impl EngineClient for InProcessClient<'_> {
    fn call(&self, name: &str, params: Value) -> Result<Value, OpError> {
        let cmd = factory().build(name, params)?;
        // D-36 bridge (deleted at the W4c close): one state owner while ops move off `Ctx`.
        let session = Session::from_ctx(self.ctx);
        let cx = ExecutionContext {
            ctx: self.ctx,
            session: &session,
            services: self.services.get(),
        };
        let out = self.executor.run(&cx, cmd);
        session.write_back(self.ctx);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::executor::FrontEnd;
    use serde_json::json;

    #[test]
    fn system_version_through_the_stack() {
        let ctx = Ctx::new(None);
        let c = InProcessClient::new(
            &ctx,
            Caller {
                front: FrontEnd::Cli,
                allow_write: true,
            },
        );
        assert_eq!(
            c.call("system.version", Value::Null).unwrap(),
            json!({"engine": env!("CARGO_PKG_VERSION"), "protocol": crate::PROTOCOL})
        );
    }
}
