//! Link healing (F10.6).

/// Finds where a broken index link went. Pattern: Service (declared at the seam, built in F10.6).
///
/// # Examples
///
/// ```
/// let _ = mda_core::index::LinkHealer::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct LinkHealer;

impl LinkHealer {
    /// A healer (stateless).
    pub const fn new() -> Self {
        Self
    }
}
