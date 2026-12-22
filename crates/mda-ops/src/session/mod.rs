//! The session (W4b): which vault this process or `serve` session works on, as a State.

pub mod inspector;
pub mod resolver;

use std::cell::{Ref, RefCell};
use std::path::{Path, PathBuf};

use crate::registry::Source;
use crate::{OpError, Root};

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
}

impl Session {
    /// A session in `state`.
    pub fn new(state: SessionState, config_dir: Option<PathBuf>) -> Self {
        Self {
            state: RefCell::new(state),
            config_dir,
        }
    }

    /// The current state.
    pub fn state(&self) -> Ref<'_, SessionState> {
        self.state.borrow()
    }

    /// Switch the state (`vault.select` / `vault.use`).
    pub fn set(&self, state: SessionState) {
        *self.state.borrow_mut() = state;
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

    /// Where the active vault came from (`Source::None` when there is none).
    pub fn source(&self) -> Source {
        match &*self.state.borrow() {
            SessionState::ActiveVault { source, .. } => *source,
            _ => Source::None,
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_gives_the_root_or_why_not() {
        let root = Root::new(&std::env::temp_dir()).unwrap();
        let active = Session::new(
            SessionState::ActiveVault {
                root: root.clone(),
                source: Source::Flag,
            },
            None,
        );
        assert_eq!(active.root().unwrap().path(), root.path());
        let none = Session::new(SessionState::NoVault, None);
        assert_eq!(
            none.root().unwrap_err().code,
            crate::error::VAULT_NOT_SELECTED
        );
        let stale = OpError::new(crate::error::VAULT_UNAVAILABLE).with("path", "p");
        let s = Session::new(SessionState::UnavailableVault(stale.clone()), None);
        assert_eq!(s.root().unwrap_err(), stale);
    }

    #[test]
    fn switching_to_a_vault_clears_the_deferred_error() {
        let s = Session::new(
            SessionState::UnavailableVault(OpError::new(crate::error::VAULT_UNAVAILABLE)),
            None,
        );
        let root = Root::new(&std::env::temp_dir()).unwrap();
        s.set(SessionState::ActiveVault {
            root,
            source: Source::Default,
        });
        assert!(s.root().is_ok());
    }
}
