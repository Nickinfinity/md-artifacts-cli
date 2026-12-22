//! The `SingleFencePayload` payload format: one code fence (single-block kinds).

/// The payload format for one code fence (single-block kinds). Pattern: Strategy (concrete format; Flyweight unit struct handed
/// out as `&'static dyn PayloadFormat`).
///
/// # Examples
///
/// ```
/// let _f: &'static dyn mda_core::payload::PayloadFormat = &mda_core::payload::SINGLE_FENCE;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct SingleFencePayload;

/// The one [`SingleFencePayload`] instance. Pattern: Flyweight.
///
/// # Examples
///
/// ```
/// let _f = &mda_core::payload::SINGLE_FENCE;
/// ```
pub static SINGLE_FENCE: SingleFencePayload = SingleFencePayload;
