//! R7 (W12): second index callout.

use std::collections::BTreeMap;

use crate::error::INDEX_SECOND_CALLOUT;
use crate::index::{DeliverableFactory, LinkResolver};
use crate::validate::{
    AndSpec, Finding, HasParsed, IsRefused, NotSpec, Severity, Subject, ValidationRule,
    ValidationSpec,
};

/// R7: an index note with a second member callout (`index.second_callout`, warning).
///
/// Pattern: Strategy (a [`ValidationRule`]).
///
/// # Examples
///
/// ```
/// let _ = mda_core::validate::rules::IndexCalloutRule;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct IndexCalloutRule;

impl ValidationRule for IndexCalloutRule {
    fn applies(&self) -> &dyn ValidationSpec {
        &AndSpec(HasParsed, NotSpec(IsRefused))
    }

    fn check(&self, s: &Subject<'_>) -> Vec<Finding> {
        let Some(p) = s.parsed else { return vec![] };
        // Only the first member callout counts (spec §8.2); a second one is a mistake worth a warning.
        if DeliverableFactory::new().is_index(&p.frontmatter)
            && LinkResolver::new().members(&p.code).callouts > 1
        {
            return vec![Finding {
                code: INDEX_SECOND_CALLOUT,
                severity: Severity::Warning,
                params: BTreeMap::from([("path".to_owned(), s.path.to_owned())]),
            }];
        }
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::DocumentParser;

    fn run(body: &str) -> Vec<Finding> {
        let path = "Templates/idx.md";
        let content =
            format!("---\nMDArtifact_Type: Template\nMDArtifact_Index: true\n---\n# idx\n\n{body}");
        let p = DocumentParser::new().parse(&content, path);
        IndexCalloutRule.check(&Subject {
            path,
            content: &content,
            parsed: Some(&p),
        })
    }

    #[test]
    fn second_callout_warns_with_path() {
        let f = run("> [!example] Index:\n> - [[a]]\n\nText\n\n> [!example] Index:\n> - [[b]]\n");
        assert_eq!(f.len(), 1);
        assert_eq!(
            (f[0].code, f[0].severity),
            ("index.second_callout", Severity::Warning)
        );
        assert_eq!(f[0].params["path"], "Templates/idx.md");
    }

    #[test]
    fn one_callout_is_clean() {
        assert!(run("> [!example] Index:\n> - [[a]]\n").is_empty());
    }
}
