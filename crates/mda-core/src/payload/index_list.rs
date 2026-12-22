//! The `IndexListPayload` payload format: an index note's member list (D-69).

/// The payload format for an index note's member list (D-69). Pattern: Strategy (concrete format; Flyweight unit struct handed
/// out as `&'static dyn PayloadFormat`).
///
/// # Examples
///
/// ```
/// let _f: &'static dyn mda_core::payload::PayloadFormat = &mda_core::payload::INDEX_LIST;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct IndexListPayload;

/// The one [`IndexListPayload`] instance. Pattern: Flyweight.
///
/// # Examples
///
/// ```
/// let _f = &mda_core::payload::INDEX_LIST;
/// ```
pub static INDEX_LIST: IndexListPayload = IndexListPayload;
