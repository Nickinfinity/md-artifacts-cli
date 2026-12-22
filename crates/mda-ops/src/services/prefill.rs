//! How each prefill source shapes the create-form model (W9).

use mda_core::document::DocumentBuilder;
use mda_core::kinds::KindDescriptor;

use mda_core::naming::rules::OUTPUT_RULES;
use mda_core::naming::{NameField, check_injection, node_ext};
use mda_core::registry::{LanguageMode, OutputNameKey};

use crate::{OpError, error};

/// One prefill source's rules. Pattern: Strategy (input).
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_ops::services::prefill::PrefillInput) {}
/// ```
pub trait PrefillInput: Sync {
    /// The language of the block: `mapped` unless the source overrides it.
    fn language<'a>(&self, mapped: &'a str, d: &'static KindDescriptor) -> &'a str;

    /// Set the naming fields of the model (default: none).
    fn naming(
        &self,
        _file_name: Option<&str>,
        _d: &KindDescriptor,
        b: DocumentBuilder,
    ) -> Result<DocumentBuilder, OpError> {
        Ok(b)
    }
}

/// An editor selection. Pattern: Strategy (concrete) / Flyweight.
///
/// # Examples
///
/// ```
/// let _ = mda_ops::services::prefill::SelectionInput::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct SelectionInput;

/// A whole file. Pattern: Strategy (concrete) / Flyweight.
///
/// # Examples
///
/// ```
/// let _ = mda_ops::services::prefill::FileInput::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct FileInput;

/// Terminal text. Pattern: Strategy (concrete) / Flyweight.
///
/// # Examples
///
/// ```
/// let _ = mda_ops::services::prefill::TerminalInput::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct TerminalInput;

macro_rules! ctor {
    ($($name:ident, $stat:ident;)*) => {$(
        impl $name {
            /// The (stateless) input.
            pub const fn new() -> Self {
                Self
            }
        }
        pub(crate) static $stat: $name = $name::new();
    )*};
}
ctor!(SelectionInput, SELECTION; FileInput, FILE; TerminalInput, TERMINAL;);

/// Hidden types never show a language picker, so the capture is overridden (TS captures).
fn hidden_default<'a>(mapped: &'a str, d: &'static KindDescriptor) -> &'a str {
    match d.language {
        Some(l) if l.mode == LanguageMode::Hidden => l.default,
        _ => mapped,
    }
}

impl PrefillInput for SelectionInput {
    fn language<'a>(&self, mapped: &'a str, d: &'static KindDescriptor) -> &'a str {
        hidden_default(mapped, d)
    }
}

impl PrefillInput for TerminalInput {
    fn language<'a>(&self, _mapped: &'a str, d: &'static KindDescriptor) -> &'a str {
        hidden_default("", d)
    }
}

impl PrefillInput for FileInput {
    fn language<'a>(&self, mapped: &'a str, _d: &'static KindDescriptor) -> &'a str {
        mapped
    }

    fn naming(
        &self,
        file_name: Option<&str>,
        d: &KindDescriptor,
        b: DocumentBuilder,
    ) -> Result<DocumentBuilder, OpError> {
        let name = file_name.ok_or_else(|| {
            OpError::new(error::OP_BAD_REQUEST).with("reason", "fileName required")
        })?;
        check_injection(name, NameField::FileName)?;
        OUTPUT_RULES.judge(name)?;
        Ok(match d.output_name_key {
            Some(OutputNameKey::Target) => b.target(name),
            Some(OutputNameKey::Extension) => b.extension(node_ext(name)),
            None => b,
        })
    }
}
