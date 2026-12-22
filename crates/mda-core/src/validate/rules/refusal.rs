//! R3+R4 (W12): the load refusals as findings.

use crate::error::ARTIFACT_NO_PAYLOAD;
use crate::validate::{
    Finding, HasParsed, LoadRefusal, Severity, Subject, ValidationRule, ValidationSpec,
};

/// R3+R4: the load refusals of a note, as errors (`LoadRefusal::all` minus `artifact.no_payload` in the seam).
///
/// Pattern: Strategy (a [`ValidationRule`]).
///
/// # Examples
///
/// ```
/// let _ = mda_core::validate::rules::LoadRefusalRule;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct LoadRefusalRule;

impl ValidationRule for LoadRefusalRule {
    fn applies(&self) -> &dyn ValidationSpec {
        &HasParsed
    }

    fn check(&self, s: &Subject<'_>) -> Vec<Finding> {
        let Some(a) = s.parsed else { return Vec::new() };
        LoadRefusal::new()
            .all(s.content, a)
            .into_iter()
            .filter(|c| *c != ARTIFACT_NO_PAYLOAD)
            .map(|code| Finding {
                code,
                severity: Severity::Error,
                params: [("path".to_string(), s.path.to_string())].into(),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::DocumentParser;

    #[test]
    fn reports_markdown_fence_not_no_payload() {
        let note = "---\nMDArtifact_Type: Snippet\n---\n# x\n\n```markdown\nhi\n```\n";
        let a = DocumentParser::new().parse(note, "Snippets/x.md");
        let s = Subject {
            path: "Snippets/x.md",
            content: note,
            parsed: Some(&a),
        };
        let f = LoadRefusalRule.check(&s);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].code, "artifact.markdown_fence");
        assert_eq!(f[0].params["path"], "Snippets/x.md");
        let bare = "---\nMDArtifact_Type: Snippet\n---\n# x\n";
        let a = DocumentParser::new().parse(bare, "Snippets/x.md");
        let s = Subject {
            path: "Snippets/x.md",
            content: bare,
            parsed: Some(&a),
        };
        assert!(LoadRefusalRule.check(&s).is_empty());
    }
}
