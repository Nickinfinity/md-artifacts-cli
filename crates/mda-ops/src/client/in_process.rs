//! `InProcessClient`: the client port served in this process.

use serde_json::Value;

use super::EngineClient;
use crate::OpError;
use crate::command::{ExecutionContext, factory};
use crate::executor::direct::CoreExecutor;
use crate::executor::guarded::GuardedExecutor;
use crate::executor::policy::AllowAll;
use crate::executor::{Caller, OpExecutor, Policy};
use crate::services::Services;
use crate::session::Session;

/// Builds the command from the registry and runs it through the guarded executor stack against
/// the session and services the composition root injected.
///
/// Pattern: Proxy (real subject of the client port).
///
/// # Examples
///
/// ```
/// use mda_ops::client::{EngineClient, in_process::InProcessClient};
/// use mda_ops::executor::{Caller, FrontEnd};
/// use mda_ops::{services::Services, session::{Session, SessionState}};
/// let (session, services) = (Session::new(SessionState::NoVault, None), Services::fs(None));
/// let c = InProcessClient::new(&session, &services, Caller { front: FrontEnd::Cli, allow_write: true });
/// assert_eq!(c.call("nope", serde_json::json!({})).unwrap_err().code, "op.unknown");
/// ```
pub struct InProcessClient<'a> {
    session: &'a Session,
    services: &'a Services,
    executor: GuardedExecutor,
}

impl<'a> InProcessClient<'a> {
    /// A client that lets every command run ([`AllowAll`]).
    pub fn new(session: &'a Session, services: &'a Services, caller: Caller) -> Self {
        Self::with_policy(session, services, caller, Box::new(AllowAll))
    }

    /// A client guarded by `policy`.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_ops::client::{EngineClient, in_process::InProcessClient};
    /// use mda_ops::executor::{Caller, FrontEnd, policy::AllowAll};
    /// use mda_ops::{services::Services, session::{Session, SessionState}};
    /// let (session, services) = (Session::new(SessionState::NoVault, None), Services::fs(None));
    /// let caller = Caller { front: FrontEnd::Serve, allow_write: false };
    /// let c = InProcessClient::with_policy(&session, &services, caller, Box::new(AllowAll));
    /// assert!(c.call("system.version", serde_json::Value::Null).is_ok());
    /// ```
    pub fn with_policy(
        session: &'a Session,
        services: &'a Services,
        caller: Caller,
        policy: Box<dyn Policy>,
    ) -> Self {
        Self {
            session,
            services,
            executor: GuardedExecutor::new(Box::new(CoreExecutor), policy, caller),
        }
    }
}

impl EngineClient for InProcessClient<'_> {
    fn call(&self, name: &str, params: Value) -> Result<Value, OpError> {
        let cmd = factory().build(name, params)?;
        let cx = ExecutionContext {
            session: self.session,
            services: self.services,
        };
        self.executor.run(&cx, cmd)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::executor::FrontEnd;
    use crate::session::SessionState;
    use serde_json::json;

    #[test]
    fn system_version_through_the_stack() {
        let (session, services) = (
            Session::new(SessionState::NoVault, None),
            Services::fs(None),
        );
        let c = InProcessClient::new(
            &session,
            &services,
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
