//! The session (W4b): which vault this process or `serve` session works on, as a State. Built
//! beside today's `Ctx` (deleted in W4c); until then `InProcessClient` bridges the two per call
//! (D-36), so one state owner holds.

pub mod inspector;
pub mod resolver;

use std::cell::{Cell, Ref, RefCell};
use std::path::{Path, PathBuf};

use crate::registry::Source;
use crate::{Ctx, OpError, Root};

/// The session's vault state. Pattern: State (value of `Session`).
///
/// # Examples
///
/// ```
/// use mda_ops::session::SessionState;
/// assert!(matches!(SessionState::NoVault, SessionState::NoVault));
/// ```
#[derive(Debug, Clone)]
pub enum SessionState {
    /// No vault: vault-needing ops answer `vault.unavailable`.
    NoVault,
    /// A valid vault and where it came from.
    ActiveVault { root: Root, source: Source },
    /// A stale or corrupt default: the deferred error vault-needing ops return (never a startup
    /// abort).
    UnavailableVault(OpError),
}

/// One session: its vault state and the machine config dir. Single-threaded (`serve` is), so a
/// `RefCell` suffices; never hold `state()` across a call that may `set`. Pattern: State (context).
///
/// # Examples
///
/// ```
/// use mda_ops::session::{Session, SessionState};
/// let s = Session::new(SessionState::NoVault, None);
/// assert!(s.active_root().is_none());
/// ```
#[derive(Debug)]
pub struct Session {
    state: RefCell<SessionState>,
    config_dir: Option<PathBuf>,
    /// Set by `set`: only a changed session is written back to `Ctx` (D-36 bridge).
    dirty: Cell<bool>,
}

impl Session {
    /// A session in `state`.
    pub fn new(state: SessionState, config_dir: Option<PathBuf>) -> Self {
        Self {
            state: RefCell::new(state),
            config_dir,
            dirty: Cell::new(false),
        }
    }

    /// The current state.
    pub fn state(&self) -> Ref<'_, SessionState> {
        self.state.borrow()
    }

    /// Switch the state (`vault.select` / `vault.use`).
    pub fn set(&self, state: SessionState) {
        *self.state.borrow_mut() = state;
        self.dirty.set(true);
    }

    /// The machine config dir (`None`: no machine config).
    pub fn config_dir(&self) -> Option<&Path> {
        self.config_dir.as_deref()
    }

    /// The active vault's root, if any.
    pub fn active_root(&self) -> Option<Root> {
        match &*self.state.borrow() {
            SessionState::ActiveVault { root, .. } => Some(root.clone()),
            _ => None,
        }
    }

    /// The active root, or why there is none: the deferred error of a stale or corrupt default,
    /// else `vault.not_selected` (today's `root_of`; W4c callers use this, never `active_root`).
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_ops::session::{Session, SessionState};
    /// let s = Session::new(SessionState::NoVault, None);
    /// assert_eq!(s.root().unwrap_err().code, "vault.not_selected");
    /// ```
    pub fn root(&self) -> Result<Root, OpError> {
        match &*self.state.borrow() {
            SessionState::ActiveVault { root, .. } => Ok(root.clone()),
            SessionState::UnavailableVault(e) => Err(e.clone()),
            SessionState::NoVault => Err(OpError::new(crate::error::VAULT_NOT_SELECTED)),
        }
    }

    /// D-36 bridge (deleted at the W4c close): the session `ctx` describes. Lossless with
    /// [`Session::write_back`].
    ///
    /// # Examples
    ///
    /// ```
    /// let ctx = mda_ops::Ctx::new(None);
    /// let s = mda_ops::session::Session::from_ctx(&ctx);
    /// assert!(s.active_root().is_none());
    /// ```
    pub fn from_ctx(ctx: &Ctx) -> Self {
        let state = match (&*ctx.root.borrow(), &*ctx.default_error.borrow()) {
            (Some(root), _) => SessionState::ActiveVault {
                root: root.clone(),
                source: ctx.source.get(),
            },
            (None, Some(e)) => SessionState::UnavailableVault(e.clone()),
            (None, None) => SessionState::NoVault,
        };
        Self::new(state, ctx.config_dir.clone())
    }

    /// D-36 bridge: copy a **changed** session back into `ctx` (an unchanged one leaves `ctx`
    /// alone, so ops still on `Ctx` keep what they wrote).
    pub fn write_back(&self, ctx: &Ctx) {
        if !self.dirty.get() {
            return;
        }
        match &*self.state.borrow() {
            SessionState::ActiveVault { root, source } => {
                *ctx.root.borrow_mut() = Some(root.clone());
                ctx.source.set(*source);
                // A switched-to vault clears a stale default's deferred error (as `vault::switch`).
                ctx.default_error.borrow_mut().take();
            }
            SessionState::UnavailableVault(e) => {
                *ctx.root.borrow_mut() = None;
                *ctx.default_error.borrow_mut() = Some(e.clone());
            }
            SessionState::NoVault => {
                *ctx.root.borrow_mut() = None;
                *ctx.default_error.borrow_mut() = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bridge_round_trip_leaves_ctx_unchanged_unless_set() {
        let root = Root::new(&std::env::temp_dir()).unwrap();
        let ctx = Ctx::new(Some(root.clone()));
        let s = Session::from_ctx(&ctx);
        *ctx.root.borrow_mut() = None; // an op still on `Ctx` changed it
        s.write_back(&ctx);
        assert!(
            ctx.root.borrow().is_none(),
            "unchanged session must not overwrite Ctx"
        );
        s.set(SessionState::ActiveVault {
            root,
            source: Source::Default,
        });
        s.write_back(&ctx);
        assert!(ctx.root.borrow().is_some());
        assert_eq!(ctx.source.get(), Source::Default);
    }

    #[test]
    fn root_matches_root_of_for_every_state() {
        let root = Root::new(&std::env::temp_dir()).unwrap();
        let stale = OpError::new(crate::error::VAULT_UNAVAILABLE).with("path", "p");
        let cases = [Ctx::new(Some(root)), Ctx::new(None), {
            let c = Ctx::new(None);
            *c.default_error.borrow_mut() = Some(stale);
            c
        }];
        for ctx in &cases {
            let new = Session::from_ctx(ctx)
                .root()
                .map(|r| r.path().to_path_buf());
            let old = crate::command::with_ctx(ctx, crate::artifact::root_of)
                .map(|r| r.path().to_path_buf());
            assert_eq!(new, old);
        }
    }

    #[test]
    fn switching_to_a_vault_clears_the_deferred_error() {
        let ctx = Ctx::new(None);
        *ctx.default_error.borrow_mut() = Some(OpError::new(crate::error::VAULT_UNAVAILABLE));
        let s = Session::from_ctx(&ctx);
        let root = Root::new(&std::env::temp_dir()).unwrap();
        s.set(SessionState::ActiveVault {
            root,
            source: Source::Default,
        });
        s.write_back(&ctx);
        assert!(ctx.default_error.borrow().is_none());
    }
}
