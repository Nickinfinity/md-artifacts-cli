//! Where a note's `yaml VKs` defaults bind (W9, D-121): to the whole file or to each block.

use super::DEFAULTS_INFO;
use super::read::fence::{fences, parse_vars, vks_fence};
use crate::error::{Limit, VKS_LIMIT, VarsError};
use crate::model::ParsedVar;
use crate::vks::{MAX_BLOCK_DEFAULTS, read_fence};

/// One unit a fence can bind to: a block's (or flag region's) code and the text after it.
///
/// Pattern: Value Object.
///
/// # Examples
///
/// ```
/// let u = mda_core::payload::scope::ScopeUnit { gap: "", own_defaults: false, section: false };
/// assert!(u.gap.is_empty());
/// ```
#[derive(Debug, Clone, Copy)]
pub struct ScopeUnit<'a> {
    /// The text after the unit's code up to the next unit: where its own fence lives.
    pub gap: &'a str,
    /// The unit's first fence is itself a defaults fence (a Variables sub-set).
    pub own_defaults: bool,
    /// The unit is a `##` section (not a flag region or the single code fence).
    pub section: bool,
}

/// The text a scope binds over: what precedes the first unit and the units. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// let t = mda_core::payload::scope::ScopeText { lead: "", units: vec![] };
/// assert!(t.units.is_empty());
/// ```
#[derive(Debug, Clone, Default)]
pub struct ScopeText<'a> {
    /// The text before the first unit: a fence here binds to no unit.
    pub lead: &'a str,
    pub units: Vec<ScopeUnit<'a>>,
}

/// The defaults a scope bound: the file's and one result per unit. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// let b = mda_core::payload::scope::Binding { file: Ok(vec![]), units: vec![] };
/// assert!(b.file.is_ok());
/// ```
#[derive(Debug, Clone)]
pub struct Binding {
    pub file: Result<Vec<ParsedVar>, VarsError>,
    pub units: Vec<Result<Vec<ParsedVar>, VarsError>>,
}

/// Why a note's defaults fences are refused (D-122, D-130). Pattern: Value Object.
///
/// # Examples
///
/// ```
/// use mda_core::payload::scope::DefaultsRefusal;
/// assert_ne!(DefaultsRefusal::Unbound, DefaultsRefusal::Duplicate);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefaultsRefusal {
    /// A fence that binds to no unit.
    Unbound,
    /// A second fence where one is allowed.
    Duplicate,
}

/// How a kind binds its defaults fence. Pattern: Strategy (scope); the two structs are Flyweights.
///
/// # Examples
///
/// ```
/// use mda_core::payload::scope::{VarScope, FILE_SCOPE, BLOCK_SCOPE};
/// assert_ne!(FILE_SCOPE.name(), BLOCK_SCOPE.name());
/// ```
pub trait VarScope: Sync {
    /// `file` or `block`.
    fn name(&self) -> &'static str;

    /// Bind the defaults of `content` over `text`.
    fn bind(&self, content: &str, text: &ScopeText<'_>) -> Binding;

    /// The fence the scope refuses, if any.
    fn refusal(&self, text: &ScopeText<'_>) -> Option<DefaultsRefusal>;

    /// Whether every unit carries its own fence (the writer emits one per block, F9.2).
    fn per_block(&self) -> bool;
}

/// One defaults fence for the whole file. Pattern: Strategy (concrete) / Flyweight.
///
/// # Examples
///
/// ```
/// let _ = mda_core::payload::scope::FileScope::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct FileScope;

impl FileScope {
    /// The (stateless) scope.
    pub const fn new() -> Self {
        Self
    }
}

/// One defaults fence per block. Pattern: Strategy (concrete) / Flyweight.
///
/// # Examples
///
/// ```
/// let _ = mda_core::payload::scope::BlockScope::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct BlockScope;

impl BlockScope {
    /// The (stateless) scope.
    pub const fn new() -> Self {
        Self
    }
}

/// The shared [`FileScope`].
pub static FILE_SCOPE: FileScope = FileScope::new();
/// The shared [`BlockScope`].
pub static BLOCK_SCOPE: BlockScope = BlockScope::new();

/// How many defaults fences `text` holds.
fn defaults_in(text: &str) -> usize {
    fences(text).filter(|f| f.info == DEFAULTS_INFO).count()
}

impl VarScope for FileScope {
    fn name(&self) -> &'static str {
        "file"
    }

    /// The one fence binds every unit; over `MAX_BLOCK_DEFAULTS` defaults in total it is refused
    /// (D-126).
    fn bind(&self, content: &str, text: &ScopeText<'_>) -> Binding {
        let mut file = if text.units.iter().any(|u| u.own_defaults) {
            parse_vars(content)
        } else {
            let gaps = text.units.iter().map(|u| u.gap);
            std::iter::once(text.lead)
                .chain(gaps)
                .find_map(vks_fence)
                .map_or(Ok(vec![]), read_fence)
        };
        let n = file.as_ref().map_or(0, Vec::len);
        let units = text.units.len();
        if units > 1 && units.saturating_mul(n) > MAX_BLOCK_DEFAULTS {
            file = Err(VarsError::new(VKS_LIMIT, 0)
                .with("limit", Limit::BlockDefaults.as_str())
                .with("max", MAX_BLOCK_DEFAULTS.to_string()));
        }
        Binding {
            units: vec![file.clone(); units],
            file,
        }
    }

    /// Two fences anywhere in the note.
    fn refusal(&self, text: &ScopeText<'_>) -> Option<DefaultsRefusal> {
        let own = text.units.iter().filter(|u| u.own_defaults).count();
        let all = text.units.iter().map(|u| defaults_in(u.gap)).sum::<usize>();
        (defaults_in(text.lead) + all + own > 1).then_some(DefaultsRefusal::Duplicate)
    }

    fn per_block(&self) -> bool {
        false
    }
}

impl VarScope for BlockScope {
    fn name(&self) -> &'static str {
        "block"
    }

    /// Each unit reads its own gap; the file's defaults are the lone unit's (none for several).
    /// A Variables file (units that are themselves defaults fences) keeps its first fence.
    fn bind(&self, content: &str, text: &ScopeText<'_>) -> Binding {
        let units: Vec<_> = text
            .units
            .iter()
            .map(|u| vks_fence(u.gap).map_or(Ok(vec![]), read_fence))
            .collect();
        let file = match units.as_slice() {
            _ if text.units.iter().any(|u| u.own_defaults) => parse_vars(content),
            [] => parse_vars(content),
            [one] => one.clone(),
            _ => Ok(vec![]),
        };
        Binding { file, units }
    }

    /// A fence before the first unit, or as a unit's own first fence, binds to nothing; two in
    /// one unit's gap are ambiguous.
    fn refusal(&self, text: &ScopeText<'_>) -> Option<DefaultsRefusal> {
        let unbound = defaults_in(text.lead) > 0
            || text
                .units
                .iter()
                .any(|u| u.own_defaults && (u.section || code_follows(u.gap)));
        if unbound {
            return Some(DefaultsRefusal::Unbound);
        }
        let dup = text.units.iter().any(|u| defaults_in(u.gap) > 1);
        dup.then_some(DefaultsRefusal::Duplicate)
    }

    fn per_block(&self) -> bool {
        true
    }
}

/// Whether a payload (non-defaults) fence follows in `gap`.
fn code_follows(gap: &str) -> bool {
    fences(gap).any(|f| f.info != DEFAULTS_INFO)
}

#[cfg(test)]
mod tests {
    use super::super::read::flags::{END_FLAG, start_flag};
    use super::*;
    use crate::document::DocumentParser;
    use crate::error::VKS_LIMIT;

    const FENCE: &str = "```yaml VKs\nVK-a: 1\n```\n";
    fn unit(gap: &str) -> ScopeUnit<'_> {
        ScopeUnit {
            gap,
            own_defaults: false,
            section: false,
        }
    }
    fn text<'a>(lead: &'a str, units: Vec<ScopeUnit<'a>>) -> ScopeText<'a> {
        ScopeText { lead, units }
    }

    #[test]
    fn a_file_fence_binds_the_file_and_every_unit() {
        let t = text("", vec![unit(""), unit(FENCE)]);
        let b = FILE_SCOPE.bind("", &t);
        let want = vec![ParsedVar::text("VK-a", "1")];
        assert_eq!(b.file, Ok(want.clone()));
        assert_eq!(b.units, vec![Ok(want.clone()), Ok(want)]);
    }

    #[test]
    fn a_block_fence_binds_its_own_unit_and_no_file() {
        let gap = "\n```yaml VKs\nVK-b: 2\n```\n";
        let t = text("", vec![unit(gap), unit("")]);
        let b = BLOCK_SCOPE.bind("", &t);
        assert_eq!(b.units[0], Ok(vec![ParsedVar::text("VK-b", "2")]));
        assert_eq!(b.units[1], Ok(vec![]));
        assert_eq!(b.file, Ok(vec![]));
        // A lone unit is the file's.
        let b = BLOCK_SCOPE.bind("", &text("", vec![unit(gap)]));
        assert_eq!(b.file, b.units[0]);
    }

    #[test]
    fn refusals_by_scope() {
        let two = format!("{FENCE}{FENCE}");
        let t = text("", vec![unit(&two)]);
        assert_eq!(BLOCK_SCOPE.refusal(&t), Some(DefaultsRefusal::Duplicate));
        assert_eq!(FILE_SCOPE.refusal(&t), Some(DefaultsRefusal::Duplicate));
        // A fence in two units' gaps: one each is fine per block, a duplicate per file.
        let t = text("", vec![unit(FENCE), unit(FENCE)]);
        assert_eq!(BLOCK_SCOPE.refusal(&t), None);
        assert_eq!(FILE_SCOPE.refusal(&t), Some(DefaultsRefusal::Duplicate));
        // Before the first unit: unbound per block, the file's per file.
        let t = text(FENCE, vec![unit("")]);
        assert_eq!(BLOCK_SCOPE.refusal(&t), Some(DefaultsRefusal::Unbound));
        assert_eq!(FILE_SCOPE.refusal(&t), None);
    }

    /// 250 defaults: under every vks limit, over the cap from 401 units on.
    fn big_defaults() -> String {
        let body: String = (0..250).map(|i| format!("VK-{i}: 1\n")).collect();
        format!("```yaml VKs\n{body}```\n")
    }

    fn is_cap(e: &VarsError) -> bool {
        e.code == VKS_LIMIT && e.params.get("limit").map(String::as_str) == Some("block_defaults")
    }

    #[test]
    fn the_block_defaults_cap_is_the_file_scopes() {
        let content = big_defaults();
        let t = |n| text(&content, vec![unit(""); n]);
        let b = FILE_SCOPE.bind(&content, &t(401));
        assert!(is_cap(&b.file.unwrap_err()));
        assert!(b.units.iter().all(|u| u.as_ref().is_err_and(is_cap)));
        // 400 units are at the cap, not over it; a lone region is never capped.
        assert!(FILE_SCOPE.bind(&content, &t(400)).file.is_ok());
        assert!(FILE_SCOPE.bind(&content, &t(1)).file.is_ok());
        // A per-block scope has no cap (D-126).
        assert!(BLOCK_SCOPE.bind(&content, &t(401)).file.is_ok());
    }

    fn parse(t: &str, body: &str) -> crate::model::ParsedArtifact {
        let p = format!("{}s/a.md", t);
        DocumentParser::new().parse(&format!("---\nMDArtifact_Type: {t}\n---\n{body}"), &p)
    }

    #[test]
    fn flagged_regions_bind_the_fence_after_their_end_flag() {
        let a = parse(
            "Snippet",
            &format!(
                "{}\nx <VK-a>\n{END_FLAG}\n{FENCE}\n{}\ny <VK-a>\n{END_FLAG}\n",
                start_flag("a"),
                start_flag("b")
            ),
        );
        assert_eq!(a.blocks.len(), 2);
        assert_eq!(a.blocks[0].vars, vec![ParsedVar::text("VK-a", "1")]);
        assert_eq!(a.blocks[1].vars, vec![ParsedVar::text("VK-a", "")]);
        assert!(a.vars.is_empty() && a.layout.notes.is_empty());
    }

    #[test]
    fn a_whole_file_note_shares_its_fence_with_every_region() {
        let a = parse(
            "AIAgentsInstructions",
            &format!(
                "{}\nx <VK-a>\n{END_FLAG}\n{}\ny <VK-a>\n{END_FLAG}\n{FENCE}",
                start_flag("a"),
                start_flag("b")
            ),
        );
        for b in &a.blocks {
            assert_eq!(b.vars, vec![ParsedVar::text("VK-a", "1")]);
        }
    }

    #[test]
    fn flagged_whole_file_regions_over_the_cap_error_on_the_artifact() {
        let region = |n: &str| format!("{}\nx\n{}\n", start_flag(n), END_FLAG);
        let regions: String = (0..401).map(|i| region(&format!("r{i}"))).collect();
        let a = parse("Template", &format!("{regions}{}", big_defaults()));
        assert!(a.vars_error.as_ref().is_some_and(is_cap));
        assert_eq!(a.blocks.len(), 401);
        assert!(a.blocks.iter().all(|b| b.vars_error.is_none()));
    }
}
