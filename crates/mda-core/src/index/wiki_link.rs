//! A link in an index body, and the value types of its scan and plan.

use crate::error::{
    PATH_ABSOLUTE, PATH_BACKSLASH, PATH_CONTROL_CHAR, PATH_DRIVE_OR_SCHEME, PATH_EMPTY,
    PATH_PARENT_SEGMENT,
};
use std::ops::Range;

/// Which syntax a link was written in; only [`LinkForm::Wiki`] names an index member (spec §8.2).
/// Pattern: Value Object.
///
/// # Examples
///
/// ```
/// use mda_core::index::LinkForm;
/// assert_ne!(LinkForm::Wiki, LinkForm::Markdown);
/// assert_eq!(LinkForm::Heading.as_str(), "heading");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkForm {
    /// `[[target]]` / `[[target|display]]`.
    Wiki,
    /// `[display](target)`.
    Markdown,
    /// `[[target#heading]]`.
    Heading,
    /// `[[target#^block]]`.
    Block,
    /// `![[target]]` (found only by the member scan; the body scan skips embeds).
    Embed,
}

impl LinkForm {
    /// The form's wire name (`index.link_form{form}`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Wiki => "wiki",
            Self::Markdown => "markdown",
            Self::Heading => "heading",
            Self::Block => "block",
            Self::Embed => "embed",
        }
    }
}

/// One link inside the index callout and the byte range of its line (`\n` excluded), both
/// relative to the scanned text. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// let m = &mda_core::index::LinkResolver::new().members("> [!example] Index:\n> - [[a]]").members[0];
/// assert_eq!((m.link.target.as_str(), m.line.clone()), ("a", 20..29));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub link: WikiLink,
    pub line: Range<usize>,
}

/// The links of an index's first `> [!example] Index:` callout, and how many such callouts the text
/// holds (a second one is a validate warning). Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::index::LinkResolver::new().members("[[a]]").callouts, 0);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MemberScan {
    pub members: Vec<Member>,
    pub callouts: usize,
}

/// One link: raw target, display text, form and where its target sits in the body. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// use mda_core::index::{LinkForm, WikiLink};
/// let l = WikiLink { target: "a".into(), display: None, form: LinkForm::Wiki, span: 0..5 };
/// assert_eq!(l.span.len(), 5);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WikiLink {
    pub target: String,
    pub display: Option<String>,
    pub form: LinkForm,
    pub span: Range<usize>,
}

/// Why `safe_rel_path` rejected a vault-authored path (spec §8.3, checked in this order).
/// Pattern: Value Object (error).
///
/// # Examples
///
/// ```
/// use mda_core::index::wiki_link::RelPathError as E;
/// assert_eq!(E::Empty.code(), "path.empty");
/// assert_eq!(E::ControlChar.code(), "path.control_char");
/// assert_eq!(E::DriveOrScheme.code(), "path.drive_or_scheme");
/// assert_eq!(E::Backslash.code(), "path.backslash");
/// assert_eq!(E::Absolute.code(), "path.absolute");
/// assert_eq!(E::ParentSegment.code(), "path.parent_segment");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelPathError {
    Empty,
    ControlChar,
    DriveOrScheme,
    Backslash,
    Absolute,
    ParentSegment,
}

impl RelPathError {
    /// The `path.*` code.
    pub fn code(self) -> &'static str {
        match self {
            Self::Empty => PATH_EMPTY,
            Self::ControlChar => PATH_CONTROL_CHAR,
            Self::DriveOrScheme => PATH_DRIVE_OR_SCHEME,
            Self::Backslash => PATH_BACKSLASH,
            Self::Absolute => PATH_ABSOLUTE,
            Self::ParentSegment => PATH_PARENT_SEGMENT,
        }
    }
}

/// One accepted link of an index: the raw target, its normalised `.md` path, that path's directory
/// and the form it was written in. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// use mda_core::index::{LinkForm, wiki_link::LinkStep};
/// let s = LinkStep { raw: "a".into(), rel_path: "a.md".into(), rel_dir: String::new(), form: LinkForm::Wiki };
/// assert!(s.rel_dir.is_empty());
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkStep {
    pub raw: String,
    pub rel_path: String,
    pub rel_dir: String,
    pub form: LinkForm,
}

/// An index body's links: accepted steps in document order, and rejected raw targets with why.
/// Pattern: Value Object.
///
/// # Examples
///
/// ```
/// assert!(mda_core::index::wiki_link::LinkPlan::default().steps.is_empty());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LinkPlan {
    pub steps: Vec<LinkStep>,
    pub rejected: Vec<(String, RelPathError)>,
}

/// Why a link rewrite refused: the new target cannot be spelled as a link.
/// Pattern: Value Object (error).
///
/// # Examples
///
/// ```
/// use mda_core::index::wiki_link::RewriteError;
/// assert_eq!(RewriteError::Unlinkable, RewriteError::Unlinkable);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RewriteError {
    Unlinkable,
}
