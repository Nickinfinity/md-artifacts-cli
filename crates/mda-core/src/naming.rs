//! Output file names for whole-file artifacts (spec §5.1, §5.2): the name precedence per type, the
//! path-injection check on every input, and the final-name validation. Reject, never sanitise.

use crate::error::{
    NAMING_CONTROL_CHAR, NAMING_EDGE_DOT, NAMING_EDGE_SPACE, NAMING_EDGE_UNDERSCORE, NAMING_EMPTY,
    NAMING_ILLEGAL_CHAR, NAMING_MD_EXTENSION, NAMING_NOT_NFC, NAMING_PATH_INJECTION,
    NAMING_RESERVED, NAMING_TOO_LONG,
};

pub mod policy;
mod reserved;
pub mod rules;
mod slug;
pub mod stem;
pub use slug::slugify;

/// Longest output file name, in bytes.
pub const MAX_NAME_BYTES: usize = 255;

/// Which input a path-injection rejection came from.
///
/// # Examples
///
/// ```
/// use mda_core::naming::NameField;
/// assert_eq!(NameField::FileName.as_str(), "fileName");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameField {
    FileName,
    Extension,
    Target,
    Title,
}

impl NameField {
    /// The protocol spelling (the `field` param of `naming.path_injection`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::FileName => "fileName",
            Self::Extension => "extension",
            Self::Target => "target",
            Self::Title => "title",
        }
    }
}

/// Why an output file name was rejected.
///
/// # Examples
///
/// ```
/// use mda_core::naming::{NameError, NameField};
/// assert_eq!(NameError::PathInjection(NameField::Title).code(), "naming.path_injection");
/// assert_eq!(NameError::Empty.code(), "naming.empty");
/// assert_eq!(NameError::EdgeSpace.code(), "naming.edge_space");
/// assert_eq!(NameError::EdgeDot.code(), "naming.edge_dot");
/// assert_eq!(NameError::EdgeUnderscore.code(), "naming.edge_underscore");
/// assert_eq!(NameError::IllegalChar.code(), "naming.illegal_char");
/// assert_eq!(NameError::ControlChar.code(), "naming.control_char");
/// assert_eq!(NameError::Reserved.code(), "naming.reserved");
/// assert_eq!(NameError::TooLong.code(), "naming.too_long");
/// assert_eq!(NameError::MdExtension.code(), "naming.md_extension");
/// assert_eq!(NameError::NotNfc.code(), "naming.not_nfc");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameError {
    PathInjection(NameField),
    Empty,
    EdgeSpace,
    EdgeDot,
    EdgeUnderscore,
    IllegalChar,
    ControlChar,
    Reserved,
    TooLong,
    MdExtension,
    NotNfc,
}

impl NameError {
    /// The `naming.*` code.
    pub fn code(self) -> &'static str {
        match self {
            Self::PathInjection(_) => NAMING_PATH_INJECTION,
            Self::Empty => NAMING_EMPTY,
            Self::EdgeSpace => NAMING_EDGE_SPACE,
            Self::EdgeDot => NAMING_EDGE_DOT,
            Self::EdgeUnderscore => NAMING_EDGE_UNDERSCORE,
            Self::IllegalChar => NAMING_ILLEGAL_CHAR,
            Self::ControlChar => NAMING_CONTROL_CHAR,
            Self::Reserved => NAMING_RESERVED,
            Self::TooLong => NAMING_TOO_LONG,
            Self::MdExtension => NAMING_MD_EXTENSION,
            Self::NotNfc => NAMING_NOT_NFC,
        }
    }
}

/// Longest vault file-name stem, in bytes: `stem.md` must fit in [`MAX_NAME_BYTES`].
const MAX_STEM_BYTES: usize = MAX_NAME_BYTES - 3;

/// Invisible format characters refused in vault names (spec §14.1 row 6); ZWNJ/ZWJ stay allowed.
fn is_format_char(c: char) -> bool {
    matches!(c, '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}'
        | '\u{2066}'..='\u{2069}' | '\u{feff}' | '\u{2028}' | '\u{2029}')
}

/// Reject a name input containing `/`, `\`, NUL or `..` (a substring test, so `a..b` fails).
///
/// # Examples
///
/// ```
/// use mda_core::naming::{NameField, check_injection};
/// assert!(check_injection("Button", NameField::Title).is_ok());
/// assert!(check_injection("a..b", NameField::Title).is_err());
/// ```
pub fn check_injection(value: &str, field: NameField) -> Result<(), NameError> {
    if value.contains(['/', '\\', '\0']) || value.contains("..") {
        return Err(NameError::PathInjection(field));
    }
    Ok(())
}

/// The case-insensitive identity of a file name: NFC, then lower case. Two names with one fold
/// collide on a case-insensitive file system (spec §14.1b).
///
/// # Examples
///
/// ```
/// use mda_core::naming::case_fold;
/// assert_eq!(case_fold("Hello.md"), case_fold("hello.MD"));
/// assert_ne!(case_fold("a.md"), case_fold("b.md"));
/// ```
pub fn case_fold(name: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    name.nfc().collect::<String>().to_lowercase()
}

/// Node `path.parse(name).name`: the text before the last dot, unless that dot starts the name.
///
/// # Examples
///
/// ```
/// let _ = mda_core::naming::node_stem("Button.tsx");
/// ```
pub fn node_stem(name: &str) -> &str {
    match name.rfind('.') {
        Some(i) if i > 0 => name.get(..i).unwrap_or(name),
        _ => name,
    }
}

/// Node `path.extname(name).slice(1)`: the text after the last dot, unless that dot starts the name.
///
/// # Examples
///
/// ```
/// use mda_core::naming::node_ext;
/// assert_eq!(node_ext("a.tar.gz"), "gz");
/// assert_eq!(node_ext(".cursorrules"), "");
/// assert_eq!(node_ext("a."), "");
/// ```
pub fn node_ext(name: &str) -> &str {
    match name.rfind('.') {
        Some(i) if i > 0 => name.get(i + 1..).unwrap_or(""),
        _ => "",
    }
}

/// Stems the rule accepts; T4.2 creates each on disk.
///
/// # Examples
///
/// ```
/// use mda_core::naming::{ACCEPTED_STEMS, rules::STEM_RULES};
/// assert!(ACCEPTED_STEMS.iter().all(|s| STEM_RULES.judge(s).is_ok()));
/// ```
#[doc(hidden)]
pub const ACCEPTED_STEMS: &[&str] = &[
    "a_b",
    "日本語",
    "caf\u{e9}",
    "\u{dc}n\u{ef}c\u{f8}d\u{e9}_\u{2713}",
    // 126 x U+00E9 = 252 bytes (a const cannot call `repeat`).
    concat!(
        "ééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééé",
        "ééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééé"
    ),
];
