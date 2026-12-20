//! The link-healing edit (F10.6).

use std::ops::Range;

use super::{DocumentEdit, EditContext, EditError, EditMode, Edited};
use crate::document::Patcher;
use crate::index::{LinkForm, LinkResolver};

/// Rewrite or drop an index's broken member links; only the callout's wikilinks change, the
/// display text stays. Pattern: Command (a [`DocumentEdit`]).
///
/// # Examples
///
/// ```
/// let h = mda_core::edit::HealLinks { relocations: vec![], missing: vec![], remove_missing: false };
/// assert!(!h.remove_missing);
/// ```
#[derive(Debug, Clone)]
pub struct HealLinks {
    /// `(old path, new path)` pairs, both resolved `.md` paths relative to the index's folder.
    pub relocations: Vec<(String, String)>,
    /// Resolved paths of members found nowhere.
    pub missing: Vec<String>,
    /// Drop the lines of the `missing` members.
    pub remove_missing: bool,
}

impl HealLinks {
    /// The `(range, replacement)` splices for `code`, in order, never overlapping.
    fn splices(&self, code: &str) -> Vec<(Range<usize>, String)> {
        let links = LinkResolver::new();
        let same = |a: &str, b: &String| a.eq_ignore_ascii_case(b);
        let mut out: Vec<(Range<usize>, String)> = Vec::new();
        for m in links.members(code).members {
            let Ok(rel) = links.resolve(&m.link.target) else {
                continue;
            };
            if m.link.form != LinkForm::Wiki {
                continue;
            }
            if self.remove_missing && self.missing.iter().any(|x| same(&rel, x)) {
                // The whole line and its line break; a second link on the same line adds nothing.
                let end = code
                    .get(m.line.end..)
                    .and_then(|t| t.find('\n'))
                    .map_or(code.len(), |i| m.line.end + i + 1);
                if out.last().is_none_or(|(r, _)| r.start != m.line.start) {
                    out.retain(|(r, _)| r.end <= m.line.start);
                    out.push((m.line.start..end, String::new()));
                }
            } else if let Some((_, to)) = self.relocations.iter().find(|(f, _)| same(&rel, f)) {
                if out.last().is_some_and(|(r, _)| r.end > m.link.span.start) {
                    continue; // inside a removed line
                }
                let keep_md = m.link.target.to_ascii_lowercase().ends_with(".md");
                let text = if keep_md {
                    to.clone()
                } else {
                    to.get(..to.len().saturating_sub(3))
                        .unwrap_or(to)
                        .to_owned()
                };
                out.push((m.link.span.clone(), text));
            }
        }
        out
    }
}

impl DocumentEdit for HealLinks {
    fn mode(&self) -> EditMode {
        EditMode::Bytes
    }

    fn apply(&self, cx: &EditContext<'_>) -> Result<Edited, EditError> {
        let code = &cx.parsed.code;
        let mut new = String::with_capacity(code.len());
        let mut at = 0;
        for (r, with) in self.splices(code) {
            new.push_str(code.get(at..r.start).unwrap_or_default());
            new.push_str(&with);
            at = r.end;
        }
        new.push_str(code.get(at..).unwrap_or_default());
        Patcher
            .index_body(cx.content, cx.path, new.trim_end())
            .map(Edited::Bytes)
            .map_err(EditError::Patch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::DocumentParser;

    const IDX: &str = "---\nMDArtifact_Type: Template\nMDArtifact_Index: true\n---\n# i\n\nprose [[a]]\n\n> [!example] Index:\n> - [[a|A]]\n> - [[gone]]\n> - [[a#h]]\n> - [[keep]]\n";

    fn heal(h: &HealLinks) -> String {
        let p = DocumentParser::new().parse(IDX, "Templates/i.md");
        let cx = EditContext {
            parsed: &p,
            content: IDX,
            path: "Templates/i.md",
            max: 1 << 20,
        };
        match h.apply(&cx).unwrap() {
            Edited::Bytes(b) => b,
            Edited::Model(_) | Edited::Unchanged => unreachable!(),
        }
    }

    #[test]
    fn relocates_member_wikilinks_only_and_removes_missing_lines() {
        let out = heal(&HealLinks {
            relocations: vec![("a.md".into(), "sub/a.md".into())],
            missing: vec!["gone.md".into()],
            remove_missing: true,
        });
        assert!(out.ends_with(
            "prose [[a]]\n\n> [!example] Index:\n> - [[sub/a|A]]\n> - [[a#h]]\n> - [[keep]]\n"
        ));
    }

    #[test]
    fn missing_lines_stay_without_remove_missing() {
        let h = HealLinks {
            relocations: vec![],
            missing: vec!["gone.md".into()],
            remove_missing: false,
        };
        assert_eq!(heal(&h), IDX);
    }
}
