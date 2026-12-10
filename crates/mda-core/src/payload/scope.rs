//! Where a note's `yaml VKs` defaults bind (W9, D-121): to the whole file or to each block.

use super::read::fence::{parse_vars, vks_fence};
use crate::error::{Limit, VKS_LIMIT, VarsError};
use crate::model::ParsedVar;
use crate::vks::{MAX_BLOCK_DEFAULTS, read_fence};

/// One unit a fence can bind to: a block's code and the text after it.
///
/// Pattern: Value Object.
///
/// # Examples
///
/// ```
/// let u = mda_core::payload::scope::ScopeUnit { code: "x", gap: None };
/// assert!(u.gap.is_none());
/// ```
#[derive(Debug, Clone, Copy)]
pub struct ScopeUnit<'a> {
    pub code: &'a str,
    /// The text after the unit's code that may hold its fence (`None` for a flag region today).
    pub gap: Option<&'a str>,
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

    /// Bind the defaults of `content` over `units`.
    fn bind(&self, content: &str, units: &[ScopeUnit<'_>]) -> Binding;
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

impl VarScope for FileScope {
    fn name(&self) -> &'static str {
        "file"
    }

    fn bind(&self, content: &str, units: &[ScopeUnit<'_>]) -> Binding {
        seam_bind(content, units)
    }
}

impl VarScope for BlockScope {
    fn name(&self) -> &'static str {
        "block"
    }

    fn bind(&self, content: &str, units: &[ScopeUnit<'_>]) -> Binding {
        seam_bind(content, units)
    }
}

/// Today's binding, shared by both scopes until F9.1 (D-129): a unit with a gap reads its own
/// trailing fence, a gapless one (a flag region) the file's, capped by `MAX_BLOCK_DEFAULTS`.
fn seam_bind(content: &str, units: &[ScopeUnit<'_>]) -> Binding {
    let mut file = parse_vars(content);
    // Every gapless unit gets every file default (TS parity): refuse the product past the cap.
    let gapless = units.iter().filter(|u| u.gap.is_none()).count();
    let n = file.as_ref().map_or(0, Vec::len);
    if gapless > 1 && gapless.saturating_mul(n) > MAX_BLOCK_DEFAULTS {
        file = Err(VarsError::new(VKS_LIMIT, 0)
            .with("limit", Limit::BlockDefaults.as_str())
            .with("max", MAX_BLOCK_DEFAULTS.to_string()));
    }
    let units = units
        .iter()
        .map(|u| match u.gap {
            Some(g) => vks_fence(g).map_or(Ok(vec![]), read_fence),
            None => file.clone(),
        })
        .collect();
    Binding { file, units }
}

#[cfg(test)]
mod tests {
    use super::super::read::flags::{END_FLAG, start_flag};
    use super::*;
    use crate::document::DocumentParser;
    use crate::error::VKS_LIMIT;

    const FENCE: &str = "```yaml VKs\nVK-a: 1\n```\n";
    fn none() -> ScopeUnit<'static> {
        ScopeUnit {
            code: "x",
            gap: None,
        }
    }
    fn both() -> [&'static dyn VarScope; 2] {
        [&FILE_SCOPE, &BLOCK_SCOPE]
    }

    #[test]
    fn file_fence_binds_to_the_file_and_to_gapless_units() {
        for s in both() {
            let b = s.bind(FENCE, &[none(), none()]);
            let want = vec![ParsedVar::text("VK-a", "1")];
            assert_eq!(b.file, Ok(want.clone()), "{}", s.name());
            assert_eq!(b.units, vec![Ok(want.clone()), Ok(want)], "{}", s.name());
        }
    }

    #[test]
    fn a_gap_fence_binds_to_its_own_unit() {
        for s in both() {
            let gap = "\n```yaml VKs\nVK-b: 2\n```\n";
            let units = [
                ScopeUnit {
                    code: "x",
                    gap: Some(gap),
                },
                ScopeUnit {
                    code: "y",
                    gap: Some(""),
                },
            ];
            let b = s.bind("", &units);
            assert_eq!(b.units[0], Ok(vec![ParsedVar::text("VK-b", "2")]));
            assert_eq!(b.units[1], Ok(vec![]));
            assert_eq!(b.file, Ok(vec![]));
        }
    }

    /// 250 defaults: under every vks limit, over the cap from 401 gapless units on.
    fn big_defaults() -> String {
        let body: String = (0..250).map(|i| format!("VK-{i}: 1\n")).collect();
        format!("```yaml VKs\n{body}```\n")
    }

    fn is_cap(e: &VarsError) -> bool {
        e.code == VKS_LIMIT && e.params.get("limit").map(String::as_str) == Some("block_defaults")
    }

    #[test]
    fn the_block_defaults_cap_replaces_file_and_gapless_units() {
        let content = big_defaults();
        for s in both() {
            let b = s.bind(&content, &vec![none(); 401]);
            let e = b.file.unwrap_err();
            assert!(is_cap(&e), "{} {e:?}", s.name());
            assert!(b.units.iter().all(|u| u.as_ref().is_err_and(is_cap)));
            // 400 units are at the cap, not over it; a lone region is never capped.
            assert!(s.bind(&content, &vec![none(); 400]).file.is_ok());
            assert!(s.bind(&content, &[none()]).file.is_ok());
        }
    }

    // Seam traps (D-129), through the parser.
    fn parse(t: &str, body: &str) -> crate::model::ParsedArtifact {
        let p = format!("{}s/a.md", t);
        DocumentParser::new().parse(&format!("---\nMDArtifact_Type: {t}\n---\n{body}"), &p)
    }

    #[test]
    fn trap_two_flagged_regions_share_one_trailing_fence() {
        let a = parse(
            "Snippet",
            &format!(
                "{}\nx <VK-a>\n{END_FLAG}\n{}\ny <VK-a>\n{END_FLAG}\n{FENCE}",
                start_flag("a"),
                start_flag("b")
            ),
        );
        assert_eq!(a.blocks.len(), 2);
        for b in &a.blocks {
            assert_eq!(b.vars, vec![ParsedVar::text("VK-a", "1")]);
        }
    }

    #[test]
    fn trap_fenced_prompt_keeps_per_block_defaults_under_file_scope() {
        let a = parse(
            "AIPrompt",
            "## A\n```text\nx <VK-a>\n```\n```yaml VKs\nVK-a: 1\n```\n## B\n```text\ny <VK-a>\n```\n```yaml VKs\nVK-a: 2\n```\n",
        );
        assert_eq!(a.blocks[0].vars, vec![ParsedVar::text("VK-a", "1")]);
        assert_eq!(a.blocks[1].vars, vec![ParsedVar::text("VK-a", "2")]);
    }

    #[test]
    fn trap_flagged_regions_over_the_cap_error_on_the_artifact() {
        let region = |n: &str| format!("{}\nx\n{}\n", start_flag(n), END_FLAG);
        let regions: String = (0..401).map(|i| region(&format!("r{i}"))).collect();
        let a = parse("Snippet", &format!("{regions}{}", big_defaults()));
        assert!(a.vars_error.as_ref().is_some_and(is_cap));
        assert_eq!(a.blocks.len(), 401);
        assert!(a.blocks.iter().all(|b| b.vars_error.is_none()));
    }
}
