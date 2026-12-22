//! R12 (W12, D-181): a note whose type disagrees with its folder.

use std::collections::BTreeMap;

use crate::error::ARTIFACT_TYPE_MISMATCH;
use crate::registry::type_for_dir;
use crate::validate::{
    AndSpec, Finding, HasParsed, IsRefused, NotSpec, Severity, Subject, ValidationRule,
    ValidationSpec,
};

/// R12: the parsed `MDArtifact_Type` differs from the type of the path's first segment
/// (`artifact.type_mismatch{path, type, dir}`, warning).
///
/// Pattern: Strategy (a [`ValidationRule`]).
///
/// # Examples
///
/// ```
/// let _ = mda_core::validate::rules::TypeFolderRule;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct TypeFolderRule;

impl ValidationRule for TypeFolderRule {
    fn applies(&self) -> &dyn ValidationSpec {
        &AndSpec(HasParsed, NotSpec(IsRefused))
    }

    fn check(&self, s: &Subject<'_>) -> Vec<Finding> {
        let Some(p) = s.parsed else { return vec![] };
        let dir = s.path.split('/').next().unwrap_or_default();
        let t = p.frontmatter.artifact_type;
        if type_for_dir(dir).is_none_or(|d| d == t) {
            return vec![];
        }
        vec![Finding {
            code: ARTIFACT_TYPE_MISMATCH,
            severity: Severity::Warning,
            params: BTreeMap::from([
                ("path".to_owned(), s.path.to_owned()),
                ("type".to_owned(), t.as_str().to_owned()),
                ("dir".to_owned(), dir.to_owned()),
            ]),
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::DocumentParser;

    fn run(path: &str, t: &str) -> Vec<Finding> {
        let content = format!("---\nMDArtifact_Type: {t}\n---\n# x\n\n```bash\nls\n```\n");
        let p = DocumentParser::new().parse(&content, path);
        TypeFolderRule.check(&Subject {
            path,
            content: &content,
            parsed: Some(&p),
        })
    }

    #[test]
    fn disagreeing_folder_warns_with_both_names() {
        let f = run("Snippets/x.md", "Command");
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].code, "artifact.type_mismatch");
        assert_eq!(f[0].severity, Severity::Warning);
        assert_eq!(
            (f[0].params["type"].as_str(), f[0].params["dir"].as_str()),
            ("Command", "Snippets")
        );
        assert!(run("Commands/x.md", "Command").is_empty());
        assert!(run("Other/x.md", "Command").is_empty());
    }
}
