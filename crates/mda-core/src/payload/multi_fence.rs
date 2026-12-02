//! The `MultiFencePayload` payload format: `##` blocks, each with its fence (multi-block kinds).

/// The payload format for `##` blocks, each with its fence (multi-block kinds). Pattern: Strategy (concrete format; Flyweight unit struct handed
/// out as `&'static dyn PayloadFormat`).
///
/// # Examples
///
/// ```
/// let _f: &'static dyn mda_core::payload::PayloadFormat = &mda_core::payload::MULTI_FENCE;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct MultiFencePayload;

/// The one [`MultiFencePayload`] instance. Pattern: Flyweight.
///
/// # Examples
///
/// ```
/// let _f = &mda_core::payload::MULTI_FENCE;
/// ```
pub static MULTI_FENCE: MultiFencePayload = MultiFencePayload;
