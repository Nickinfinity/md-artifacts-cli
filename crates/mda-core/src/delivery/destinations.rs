//! Destination resolution (W10): where a delivered file may go, relative to the workspace.

use crate::error::LimitExceeded;
use crate::index::LinkResolver;
use crate::index::wiki_link::RelPathError;
use crate::model::ParsedArtifact;
use crate::naming::NameError;
use crate::naming::rules::OUTPUT_RULES;
use crate::render::{Values, render, select_block};

/// `a/b` from two parts, leaving out an empty one.
fn join(a: &str, b: &str) -> String {
    [a, b]
        .iter()
        .filter(|s| !s.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join("/")
}

/// The client's allowed root and the mirrored base. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::delivery::WorkspaceAnchor) {}
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceAnchor {
    /// The client's destination folder (`""` for `index.plan`).
    pub dest_dir: String,
    /// The mirrored folder base (an index member's folder under the index).
    pub mirror: String,
}

impl WorkspaceAnchor {
    /// An anchor; the mirror is checked as a vault-authored relative path.
    pub fn new(dest_dir: &str, mirror: &str) -> Result<Self, RelPathError> {
        let mirror = if mirror.is_empty() {
            String::new()
        } else {
            LinkResolver::new().safe_rel_path(mirror)?
        };
        Ok(Self {
            dest_dir: dest_dir.to_owned(),
            mirror,
        })
    }
}

/// Why a destination (a `destDir` or a SugDir entry) was refused. Pattern: Value Object (error).
///
/// # Examples
///
/// ```
/// use mda_core::{delivery::DestRuleError, index::wiki_link::RelPathError};
/// assert_eq!(DestRuleError::Path(RelPathError::ParentSegment), DestRuleError::Path(RelPathError::ParentSegment));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DestRuleError {
    /// `safe_rel_path` refused the whole string.
    Path(RelPathError),
    /// A segment broke `OUTPUT_RULES` (workspace folders are not vault notes, D-149).
    Name(NameError),
    /// More SugDir entries than [`MAX_SUG_DIR`].
    TooMany { max: usize },
    /// Rendering an entry's tokens hit a render limit.
    Render(LimitExceeded),
}

/// A destination the resolver refused. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// use mda_core::{delivery::{DestDirRejected, DestRuleError}, index::wiki_link::RelPathError};
/// let e = DestDirRejected { dest_dir: "../x".into(), reason: DestRuleError::Path(RelPathError::ParentSegment) };
/// assert_eq!(e.dest_dir, "../x");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DestDirRejected {
    /// The refused text, as given (rendered, for a SugDir entry; `""` for the entry-count limit).
    pub dest_dir: String,
    /// The rule it broke.
    pub reason: DestRuleError,
}

/// Most SugDir entries one note may carry (`index.limit{limit: sug_dir}`).
pub const MAX_SUG_DIR: usize = 64;

/// Resolves delivery destinations. Pattern: Service (candidates and the contained relative path).
///
/// # Examples
///
/// ```
/// let _ = mda_core::delivery::DestinationResolver::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct DestinationResolver;

impl DestinationResolver {
    /// A resolver (stateless).
    pub const fn new() -> Self {
        Self
    }

    /// The mirrored folder of a member: the anchor's base and the member's folder under the index.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_core::delivery::{DestinationResolver, WorkspaceAnchor};
    /// let a = WorkspaceAnchor::new("", "base").unwrap();
    /// assert_eq!(DestinationResolver::new().mirrored(&a, "sub"), "base/sub");
    /// ```
    pub fn mirrored(&self, anchor: &WorkspaceAnchor, rel_dir: &str) -> String {
        join(&anchor.mirror, rel_dir)
    }

    /// The candidate folders for a whole-file note, in order: its `MDArtifact_SugDir` entries (tokens
    /// rendered with `values`, then the note's own defaults; each relative to the anchor, `.` = the
    /// anchor), then the mirrored folder (an index member) or the anchor (a standalone write).
    /// Duplicates keep their first place. One bad entry refuses the whole list (reject, never sanitise).
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_core::{delivery::{DestinationResolver, WorkspaceAnchor}, document::DocumentParser, render::Values};
    /// let p = DocumentParser::new().parse(
    ///     "---\nMDArtifact_Type: Template\nTemplate_Extension: txt\nMDArtifact_SugDir:\n  - out/a\n  - .\n---\n# t\n```txt\nx\n```\n", "Templates/t.md");
    /// let a = WorkspaceAnchor::new("", "base").unwrap();
    /// let c = DestinationResolver::new().candidates(&a, "", &p, &Values::new()).unwrap();
    /// assert_eq!(c, vec!["base/out/a", "base"]);
    /// ```
    pub fn candidates(
        &self,
        anchor: &WorkspaceAnchor,
        rel_dir: &str,
        p: &ParsedArtifact,
        values: &Values,
    ) -> Result<Vec<String>, DestDirRejected> {
        let entries = p.frontmatter.sug_dir.as_deref().unwrap_or_default();
        if entries.len() > MAX_SUG_DIR {
            return Err(DestDirRejected {
                dest_dir: String::new(),
                reason: DestRuleError::TooMany { max: MAX_SUG_DIR },
            });
        }
        let vars = select_block(p, None).map_or(&[][..], |(_, v)| v);
        let mut out: Vec<String> = Vec::with_capacity(entries.len() + 1);
        for raw in entries {
            let text = render(raw, vars, values)
                .map_err(|l| DestDirRejected {
                    dest_dir: raw.clone(),
                    reason: DestRuleError::Render(l),
                })?
                .output;
            let folder = self.folder(&text).map_err(|reason| DestDirRejected {
                dest_dir: text.clone(),
                reason,
            })?;
            out.push(join(&anchor.mirror, &folder));
        }
        out.push(self.mirrored(anchor, rel_dir));
        let mut seen = std::collections::HashSet::new();
        out.retain(|c| seen.insert(c.clone()));
        Ok(out)
    }

    /// The SugDir entries (as written) that repeat an earlier one, compared after normalisation
    /// (`a` and `a/` are the same folder; an entry the rule refuses compares as written).
    ///
    /// # Examples
    ///
    /// ```
    /// let r = mda_core::delivery::DestinationResolver::new();
    /// let e = ["a", "b", "a/"].map(String::from);
    /// assert_eq!(r.duplicate_entries(&e), vec!["a/"]);
    /// ```
    pub fn duplicate_entries<'a>(&self, entries: &'a [String]) -> Vec<&'a str> {
        let mut seen = std::collections::HashSet::new();
        entries
            .iter()
            .filter(|e| !seen.insert(self.folder(e).unwrap_or_else(|_| (*e).clone())))
            .map(String::as_str)
            .collect()
    }

    /// One destination folder under the rule shared by SugDir entries and a client `destDir`
    /// (D-136): `.` is the anchor (`""`, special-cased because `safe_rel_path` refuses it), a trailing
    /// `/` is fine, every other form goes through `safe_rel_path` and then `OUTPUT_RULES` per segment (D-149).
    ///
    /// # Examples
    ///
    /// ```
    /// let r = mda_core::delivery::DestinationResolver::new();
    /// assert_eq!(r.folder("out//a/").unwrap(), "out/a");
    /// assert_eq!(r.folder(".").unwrap(), "");
    /// assert!(r.folder("a/CON").is_err());
    /// assert!(r.folder("").is_err());
    /// ```
    pub fn folder(&self, raw: &str) -> Result<String, DestRuleError> {
        if raw.trim_end_matches('/') == "." {
            return Ok(String::new());
        }
        let rel = LinkResolver::new()
            .safe_rel_path(raw)
            .map_err(DestRuleError::Path)?;
        rel.split('/')
            .try_for_each(|seg| OUTPUT_RULES.judge(seg))
            .map_err(DestRuleError::Name)?;
        Ok(rel)
    }

    /// The workspace-relative path of `name` under `dest_dir` (`""` and `.` = the root).
    ///
    /// # Examples
    ///
    /// ```
    /// let r = mda_core::delivery::DestinationResolver::new();
    /// assert_eq!(r.dest_rel("a", "f.ts").unwrap(), "a/f.ts");
    /// assert!(r.dest_rel("../x", "f.ts").is_err());
    /// ```
    pub fn dest_rel(&self, dest_dir: &str, name: &str) -> Result<String, DestDirRejected> {
        if dest_dir.is_empty() {
            return Ok(name.to_owned());
        }
        let folder = self.folder(dest_dir).map_err(|reason| DestDirRejected {
            dest_dir: dest_dir.to_owned(),
            reason,
        })?;
        Ok(join(&folder, name))
    }

    /// String-level path rule (reject, never sanitise): every `/` segment non-empty, not `.` / `..`,
    /// no `\\`, no NUL. `None` when the path breaks it.
    ///
    /// # Examples
    ///
    /// ```
    /// let r = mda_core::delivery::DestinationResolver::new();
    /// assert_eq!(r.segments("a/b"), Some(vec!["a", "b"]));
    /// assert!(r.segments("../x").is_none());
    /// ```
    pub fn segments<'a>(&self, p: &'a str) -> Option<Vec<&'a str>> {
        let segs: Vec<&str> = p.split('/').collect();
        let ok = segs
            .iter()
            .all(|s| !s.is_empty() && *s != "." && *s != ".." && !s.contains(['\\', '\0']));
        ok.then_some(segs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::DocumentParser;
    use crate::naming::NameError;

    fn note(entries: &[&str], vars: &str) -> ParsedArtifact {
        let list: String = entries.iter().map(|e| format!("  - '{e}'\n")).collect();
        let md = format!(
            "---\nMDArtifact_Type: Template\nTemplate_Extension: txt\nMDArtifact_SugDir:\n{list}---\n# t\n```txt\nx\n```\n\nvars:\n```yaml VKs\n{vars}\n```\n"
        );
        DocumentParser::new().parse(&md, "Templates/t.md")
    }

    fn cands(entries: &[&str], values: &Values) -> Result<Vec<String>, DestDirRejected> {
        let a = WorkspaceAnchor::new("", "").unwrap();
        DestinationResolver::new().candidates(&a, "", &note(entries, "VK-m: d"), values)
    }

    /// 🔒 Every hostile form is refused with its own reason; one bad entry refuses the list.
    #[test]
    fn hostile_entries_are_refused_with_their_reason() {
        let none = Values::new();
        let reason = |e: &str| cands(&["ok", e], &none).unwrap_err().reason;
        assert_eq!(
            reason("../x"),
            DestRuleError::Path(RelPathError::ParentSegment)
        );
        assert_eq!(reason("/abs"), DestRuleError::Path(RelPathError::Absolute));
        assert_eq!(
            reason("C:\\x"),
            DestRuleError::Path(RelPathError::DriveOrScheme)
        );
        assert_eq!(reason("a\\b"), DestRuleError::Path(RelPathError::Backslash));
        // the YAML list reader drops an empty item, so the model is built by hand for `""`
        let mut p = note(&["ok"], "VK-m: d");
        p.frontmatter.sug_dir = Some(vec![String::new()]);
        let a = WorkspaceAnchor::new("", "").unwrap();
        let e = DestinationResolver::new().candidates(&a, "", &p, &none);
        assert_eq!(
            e.unwrap_err().reason,
            DestRuleError::Path(RelPathError::Empty)
        );
        assert!(matches!(
            reason("CON/x"),
            DestRuleError::Name(NameError::Reserved)
        ));
        assert!(matches!(
            reason("a/b?c"),
            DestRuleError::Name(NameError::IllegalChar)
        ));
    }

    /// 🔒 A token's value cannot smuggle a path past the rule: rendering comes first.
    #[test]
    fn a_token_value_is_judged_after_rendering() {
        let v = Values::from([(
            "VK-m".to_owned(),
            crate::vks::VksValue::Str("../../e".into()),
        )]);
        let e = cands(&["src/<VK-m>"], &v).unwrap_err();
        assert_eq!(e.dest_dir, "src/../../e");
        assert_eq!(e.reason, DestRuleError::Path(RelPathError::ParentSegment));
        // the note's own default applies without a client value
        assert_eq!(
            cands(&["src/<VK-m>"], &Values::new()).unwrap(),
            ["src/d", ""]
        );
    }

    #[test]
    fn the_entry_cap_is_sixty_four() {
        let at = |n: usize| {
            let e: Vec<String> = (0..n).map(|i| format!("d{i}")).collect();
            let refs: Vec<&str> = e.iter().map(String::as_str).collect();
            cands(&refs, &Values::new())
        };
        assert_eq!(at(64).unwrap().len(), 65);
        assert_eq!(
            at(65).unwrap_err().reason,
            DestRuleError::TooMany { max: 64 }
        );
    }

    /// `destDir` follows the same rule (D-136).
    #[test]
    fn workspace_folders_take_spaces_and_wikilink_chars() {
        // Workspace folders are not vault notes (D-149): the output-name rules, not the stem rules.
        let r = DestinationResolver::new();
        assert_eq!(
            r.folder("My Project/src [v2]").unwrap(),
            "My Project/src [v2]"
        );
        assert!(r.folder("a/CON").is_err());
        assert!(r.folder("a/x?y").is_err());
    }

    #[test]
    fn dest_dir_gets_the_entry_rule() {
        let r = DestinationResolver::new();
        assert_eq!(r.dest_rel(".", "f").unwrap(), "f");
        assert_eq!(r.dest_rel("a//b/", "f").unwrap(), "a/b/f");
        for bad in ["../x", "a/../b", "/abs", "a\\b", "C:\\x", "a/CON", "a/b "] {
            assert!(r.dest_rel(bad, "f").is_err(), "{bad}");
        }
    }
}
