//! R8 (W12): repeated SugDir entries.

use std::collections::BTreeMap;

use crate::delivery::DestinationResolver;
use crate::error::SUGDIR_DUPLICATE;
use crate::validate::{
    AndSpec, Finding, HasParsed, IsRefused, NotSpec, Severity, Subject, ValidationRule,
    ValidationSpec,
};

/// R8: a repeated `MDArtifact_SugDir` entry (`sugdir.duplicate`, warning).
///
/// Pattern: Strategy (a [`ValidationRule`]).
///
/// # Examples
///
/// ```
/// let _ = mda_core::validate::rules::SugDirDuplicateRule;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct SugDirDuplicateRule;

impl ValidationRule for SugDirDuplicateRule {
    fn applies(&self) -> &dyn ValidationSpec {
        &AndSpec(HasParsed, NotSpec(IsRefused))
    }

    fn check(&self, s: &Subject<'_>) -> Vec<Finding> {
        let Some(p) = s.parsed else { return vec![] };
        let entries = p.frontmatter.sug_dir.as_deref().unwrap_or_default();
        DestinationResolver::new()
            .duplicate_entries(entries)
            .into_iter()
            .map(|entry| Finding {
                code: SUGDIR_DUPLICATE,
                severity: Severity::Warning,
                params: BTreeMap::from([("entry".to_owned(), entry.to_owned())]),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::DocumentParser;

    #[test]
    fn repeated_entry_warns_once_per_duplicate() {
        let path = "Templates/t.md";
        let content = "---\nMDArtifact_Type: Template\nMDArtifact_SugDir:\n  - a\n  - b\n  - a/\n---\n# t\n```ts\nx\n```\n";
        let p = DocumentParser::new().parse(content, path);
        let f = SugDirDuplicateRule.check(&Subject {
            path,
            content,
            parsed: Some(&p),
        });
        assert_eq!(f.len(), 1);
        assert_eq!(
            (f[0].code, f[0].severity),
            ("sugdir.duplicate", Severity::Warning)
        );
        assert_eq!(f[0].params["entry"], "a/");
    }
}
