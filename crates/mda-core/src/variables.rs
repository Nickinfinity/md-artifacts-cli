//! Variables-file edits on an [`ArtifactModel`] (spec §3, §13.1): variables and `##` sub-sets, the
//! name rule, the shape transitions blank / flat / sets. Pure: the serializer decides emission and
//! runs the codec's checks; every function here validates fully before its first model write.

use crate::document::DocumentMapper;
use crate::model::{ArtifactModel, ModelBlock, ParsedArtifact};
use crate::parse::text::js_trim;
use crate::parse::tokens::TOKEN_RE;

pub use crate::edit::EditError;

/// Which sub-set an edit targets: its index in the model's blocks and its heading; both must
/// match (X-10). `{index: 0, heading: ""}` is a flat file's untitled block.
///
/// Pattern: Value Object (sub-set address).
///
/// # Examples
///
/// ```
/// use mda_core::variables::SubsetRef;
/// let r: SubsetRef = serde_json::from_value(serde_json::json!({"index": 1, "heading": "Prod"})).unwrap();
/// assert_eq!(r, SubsetRef { index: 1, heading: "Prod".into() });
/// assert_eq!(serde_json::to_value(&r).unwrap(), serde_json::json!({"index": 1, "heading": "Prod"}));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SubsetRef {
    pub index: usize,
    pub heading: String,
}

/// Whether `name` is a variable name a plain token can reference: `VK-` + a letter, then
/// letters, digits or `_`, no dots (X-13).
///
/// # Examples
///
/// ```
/// assert!(mda_core::variables::is_var_name("VK-host"));
/// assert!(!mda_core::variables::is_var_name("host"));
/// ```
pub fn is_var_name(name: &str) -> bool {
    // A full match of one *plain* token (group 2): closing, each/join and end tags are refusals, and
    // a dotted path is a reference, not a name.
    let tok = format!("<{name}>");
    !name.contains('.')
        && TOKEN_RE
            .captures(&tok)
            .is_some_and(|c| c.get(0).is_some_and(|w| w.len() == tok.len()) && c.get(2).is_some())
}

/// `Default`, or `Default 2`, `Default 3`, … — the first not in `taken` (TS `uniqueDefaultName`).
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::variables::unique_default_name(&[]), "Default");
/// ```
pub fn unique_default_name(taken: &[&str]) -> String {
    std::iter::once("Default".to_owned())
        .chain((2..).map(|n| format!("Default {n}")))
        .find(|c| !taken.contains(&c.as_str()))
        .unwrap_or_default()
}

/// The editable model of a parsed Variables file; refuses a mixed file ([`EditError::Mixed`]).
///
/// # Examples
///
/// ```
/// use mda_core::{document::DocumentParser, variables::model_of};
/// let p = DocumentParser::new().parse("---\nMDArtifact_Type: Variables\n---\n# B\n", "Variables/b.md");
/// assert!(model_of(&p).unwrap().blocks.is_empty());
/// ```
pub fn model_of(p: &ParsedArtifact) -> Result<ArtifactModel, EditError> {
    // `from_parsed` lets blocks win over the top fence, so a mixed file would silently lose it. The
    // parser's file-level vars come from the first fence anywhere: in a pure `sets` file they equal
    // some section's vars. ponytail: a top fence byte-equal to a section's vars is not detected —
    // exact detection needs the raw content.
    let mixed =
        !p.vars.is_empty() && !p.blocks.is_empty() && !p.blocks.iter().any(|b| b.vars == p.vars);
    if mixed {
        return Err(EditError::Mixed);
    }
    Ok(DocumentMapper.model_of(p))
}

pub(crate) fn is_flat(m: &ArtifactModel) -> bool {
    matches!(m.blocks.as_slice(), [b] if b.heading.is_empty())
}

/// Block `i`, mutably; `target` already vouched for `i`, so the error arm is unreachable.
pub(crate) fn block(m: &mut ArtifactModel, i: usize) -> Result<&mut ModelBlock, EditError> {
    m.blocks.get_mut(i).ok_or(EditError::BlockNotFound(Some(i)))
}

/// The block an edit addresses (X-10): index and heading must both match; absent `at` is the
/// untitled block of a flat file. Shared by the edits and `varsets.apply` (one address rule).
///
/// # Examples
///
/// ```
/// use mda_core::{document::DocumentParser, document::DocumentMapper, variables::target};
/// let p = DocumentParser::new().parse("---\nMDArtifact_Type: Variables\n---\n\n```yaml VKs\nVK-a: x\n```\n", "Variables/f.md");
/// assert_eq!(target(&DocumentMapper.model_of(&p), None), Ok(0));
/// ```
pub fn target(m: &ArtifactModel, at: Option<&SubsetRef>) -> Result<usize, EditError> {
    match at {
        Some(r) => m
            .blocks
            .get(r.index)
            .filter(|b| b.heading == r.heading)
            .map(|_| r.index)
            .ok_or(EditError::BlockNotFound(Some(r.index))),
        None if is_flat(m) => Ok(0),
        None => Err(EditError::BlockNotFound(None)),
    }
}

/// The trimmed heading, unique among the blocks other than `except`.
pub(crate) fn new_heading(
    m: &ArtifactModel,
    heading: &str,
    except: Option<usize>,
) -> Result<String, EditError> {
    let h = js_trim(heading);
    if h.is_empty() {
        return Err(EditError::EmptyHeading);
    }
    let taken = m
        .blocks
        .iter()
        .enumerate()
        .any(|(i, b)| Some(i) != except && b.heading == h);
    if taken {
        return Err(EditError::SubsetExists(h.to_owned()));
    }
    Ok(h.to_owned())
}

/// Index of the first var named exactly `name`.
pub(crate) fn var_at(b: &ModelBlock, name: &str) -> Result<usize, EditError> {
    b.vars
        .iter()
        .position(|v| v.name == name)
        .ok_or_else(|| EditError::VarNotFound(name.to_owned()))
}
