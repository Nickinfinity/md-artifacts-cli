//! The `VariableSetsPayload` payload format: `## Set` sections with a `yaml VKs` fence (Variables files).

/// The payload format for `## Set` sections with a `yaml VKs` fence (Variables files). Pattern: Strategy (concrete format; Flyweight unit struct handed
/// out as `&'static dyn PayloadFormat`).
///
/// # Examples
///
/// ```
/// let _f: &'static dyn mda_core::payload::PayloadFormat = &mda_core::payload::VARIABLE_SETS;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct VariableSetsPayload;

/// The one [`VariableSetsPayload`] instance. Pattern: Flyweight.
///
/// # Examples
///
/// ```
/// let _f = &mda_core::payload::VARIABLE_SETS;
/// ```
pub static VARIABLE_SETS: VariableSetsPayload = VariableSetsPayload;
