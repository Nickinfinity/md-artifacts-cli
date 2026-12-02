//! The `UnsupportedPayload` format: the LeetCode kind's payload until W11 (D-70).

/// A format that reads like today's parser but refuses every write and patch
/// (`artifact.unsupported_type`). Pattern: Null Object (stands in for `LeetCodeSectionsPayload`).
///
/// # Examples
///
/// ```
/// let _f: &'static dyn mda_core::payload::PayloadFormat = &mda_core::payload::UNSUPPORTED;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct UnsupportedPayload;

/// The one [`UnsupportedPayload`] instance. Pattern: Flyweight.
///
/// # Examples
///
/// ```
/// let _f = &mda_core::payload::UNSUPPORTED;
/// ```
pub static UNSUPPORTED: UnsupportedPayload = UnsupportedPayload;
