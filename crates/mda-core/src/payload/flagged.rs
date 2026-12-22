//! The `FlaggedMarkdownPayload` payload format: Markdown between `%%` start / end flags.

/// The payload format for Markdown between `%%` start / end flags. Pattern: Strategy (concrete format; Flyweight unit struct handed
/// out as `&'static dyn PayloadFormat`).
///
/// # Examples
///
/// ```
/// let _f: &'static dyn mda_core::payload::PayloadFormat = &mda_core::payload::FLAGGED;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct FlaggedMarkdownPayload;

/// The one [`FlaggedMarkdownPayload`] instance. Pattern: Flyweight.
///
/// # Examples
///
/// ```
/// let _f = &mda_core::payload::FLAGGED;
/// ```
pub static FLAGGED: FlaggedMarkdownPayload = FlaggedMarkdownPayload;
