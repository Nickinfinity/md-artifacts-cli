//! R5 (W12): mixed Variables files.

use crate::document::DocumentParser;
use crate::error::VARS_MIXED_FILE;
use crate::registry::ArtifactType;
use crate::validate::{
    AndSpec, Finding, HasParsed, IsKind, IsRefused, NotSpec, Severity, Subject, ValidationRule,
    ValidationSpec,
};
use crate::variables::{EditError, model_of};

/// R5: a Variables file mixing a file fence with sections (`vars.mixed_file`, warning).
///
/// Pattern: Strategy (a [`ValidationRule`]).
///
/// # Examples
///
/// ```
/// let _ = mda_core::validate::rules::MixedVariablesRule;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct MixedVariablesRule;

impl ValidationRule for MixedVariablesRule {
    fn applies(&self) -> &dyn ValidationSpec {
        &AndSpec(
            AndSpec(HasParsed, NotSpec(IsRefused)),
            IsKind(ArtifactType::Variables),
        )
    }

    fn check(&self, s: &Subject<'_>) -> Vec<Finding> {
        let Some(p) = s.parsed else { return vec![] };
        if p.frontmatter.artifact_type == ArtifactType::Variables
            && !DocumentParser::new().is_flagged(s.content)
            && model_of(p) == Err(EditError::Mixed)
        {
            return vec![Finding {
                code: VARS_MIXED_FILE,
                severity: Severity::Warning,
                params: Default::default(),
            }];
        }
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(content: &str) -> Vec<Finding> {
        let path = "Variables/v.md";
        let p = DocumentParser::new().parse(content, path);
        MixedVariablesRule.check(&Subject {
            path,
            content,
            parsed: Some(&p),
        })
    }

    #[test]
    fn file_fence_plus_section_warns() {
        let note = "---\nMDArtifact_Type: Variables\n---\n# v\n\n```yaml VKs\nVK-a: 1\n```\n\n## s\n\n```yaml VKs\nVK-b: 2\n```\n";
        let f = run(note);
        assert_eq!(f.len(), 1);
        assert_eq!(
            (f[0].code, f[0].severity),
            ("vars.mixed_file", Severity::Warning)
        );
        assert!(f[0].params.is_empty());
    }

    #[test]
    fn plain_file_is_clean() {
        let note = "---\nMDArtifact_Type: Variables\n---\n# v\n\n```yaml VKs\nVK-a: 1\n```\n";
        assert!(run(note).is_empty());
    }
}
