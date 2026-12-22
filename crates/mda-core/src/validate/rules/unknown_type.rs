//! R13 (W12, D-181): an `MDArtifact_Type` naming no known type.

use std::collections::BTreeMap;

use crate::error::ARTIFACT_UNKNOWN_TYPE;
use crate::names::KEY_TYPE;
use crate::parse::fm_lines::{body_range, key_of, split_kv, unquote};
use crate::registry::ArtifactType;
use crate::validate::{
    AndSpec, Finding, HasParsed, IsRefused, NotSpec, Severity, Subject, ValidationRule,
    ValidationSpec,
};

/// R13: the raw frontmatter type is present and unknown (`artifact.unknown_type{path, found}`,
/// warning; the parse drops it, so the rule reads the frontmatter itself, last key wins).
///
/// Pattern: Strategy (a [`ValidationRule`]).
///
/// # Examples
///
/// ```
/// let _ = mda_core::validate::rules::UnknownTypeRule;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct UnknownTypeRule;

impl ValidationRule for UnknownTypeRule {
    fn applies(&self) -> &dyn ValidationSpec {
        &AndSpec(HasParsed, NotSpec(IsRefused))
    }

    fn check(&self, s: &Subject<'_>) -> Vec<Finding> {
        let Some(range) = body_range(s.content) else {
            return vec![];
        };
        let found = s.content.get(range).and_then(|body| {
            body.lines()
                .filter(|l| key_of(l) == Some(KEY_TYPE))
                .filter_map(split_kv)
                .map(|(_, v)| unquote(v.trim()))
                .next_back()
        });
        found
            .filter(|f| !f.is_empty() && ArtifactType::from_name(f).is_none())
            .map(|f| Finding {
                code: ARTIFACT_UNKNOWN_TYPE,
                severity: Severity::Warning,
                params: BTreeMap::from([
                    ("path".to_owned(), s.path.to_owned()),
                    ("found".to_owned(), f.to_owned()),
                ]),
            })
            .into_iter()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::DocumentParser;

    fn run(fm: &str) -> Vec<Finding> {
        let content = format!("---\n{fm}\n---\n# x\n\n```bash\nls\n```\n");
        let p = DocumentParser::new().parse(&content, "Snippets/x.md");
        UnknownTypeRule.check(&Subject {
            path: "Snippets/x.md",
            content: &content,
            parsed: Some(&p),
        })
    }

    #[test]
    fn unknown_value_warns_known_and_absent_do_not() {
        let f = run("MDArtifact_Type: Bogus");
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].code, "artifact.unknown_type");
        assert_eq!(f[0].params["found"], "Bogus");
        assert!(run("MDArtifact_Type: Snippet").is_empty());
        assert!(run("tags: []").is_empty());
        assert_eq!(
            run("MDArtifact_Type: Snippet\nMDArtifact_Type: Nope").len(),
            1
        );
        assert!(run("MDArtifact_Type: Nope\nMDArtifact_Type: Snippet").is_empty());
    }
}
