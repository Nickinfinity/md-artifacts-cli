//! R6 (W12): Template extension vs language.

use std::collections::BTreeMap;

use crate::error::TEMPLATE_EXTENSION_MISMATCH;
use crate::naming::policy::extension_mismatch;
use crate::validate::{
    AndSpec, Finding, HasParsed, IsRefused, NotSpec, Severity, Subject, ValidationRule,
    ValidationSpec,
};

/// R6: a Template whose extension and fence language disagree (`template.extension_mismatch`, warning).
///
/// Pattern: Strategy (a [`ValidationRule`]).
///
/// # Examples
///
/// ```
/// let _ = mda_core::validate::rules::TemplateExtensionRule;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct TemplateExtensionRule;

impl ValidationRule for TemplateExtensionRule {
    fn applies(&self) -> &dyn ValidationSpec {
        &AndSpec(HasParsed, NotSpec(IsRefused))
    }

    fn check(&self, s: &Subject<'_>) -> Vec<Finding> {
        let Some((extension, language)) = s.parsed.and_then(extension_mismatch) else {
            return vec![];
        };
        vec![Finding {
            code: TEMPLATE_EXTENSION_MISMATCH,
            severity: Severity::Warning,
            params: BTreeMap::from([
                ("extension".to_owned(), extension),
                ("language".to_owned(), language),
            ]),
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::DocumentParser;

    fn run(ext: &str, lang: &str) -> Vec<Finding> {
        let path = "Templates/b.md";
        let content = format!(
            "---\nMDArtifact_Type: Template\nTemplate_Extension: {ext}\n---\n# b\n```{lang}\nx\n```\n"
        );
        let p = DocumentParser::new().parse(&content, path);
        TemplateExtensionRule.check(&Subject {
            path,
            content: &content,
            parsed: Some(&p),
        })
    }

    #[test]
    fn mismatch_warns_with_both_names() {
        let f = run("py", "ts");
        assert_eq!(f.len(), 1);
        assert_eq!(
            (f[0].code, f[0].severity),
            ("template.extension_mismatch", Severity::Warning)
        );
        assert_eq!(f[0].params["extension"], "py");
        assert_eq!(f[0].params["language"], "ts");
    }

    #[test]
    fn agreeing_alias_is_clean() {
        assert!(run("ts", "typescript").is_empty());
    }
}
