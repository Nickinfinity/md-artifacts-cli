//! The ops rules of `vault.validate` (W12, D-167, D-178): the checks that need an ops collaborator.

use mda_core::naming::rules::STEM_RULES;
use mda_core::naming::stem::StemTitle;
use mda_core::validate::{
    AndSpec, Finding, HasParsed, IsLeetCode, IsRefused, NotSpec, Severity, Subject, ValidationRule,
    ValidationSpec,
};

use crate::OpError;
use crate::services::artifact::TitleCheck;
use crate::services::leetcode::LeetCodeService;

/// R9: the H1 against the stem (`artifact.title_mismatch`, warning), over `TitleCheck`.
///
/// Pattern: Strategy (a [`ValidationRule`]).
///
/// # Examples
///
/// ```
/// let _ = mda_ops::validate::rules::TitleRule;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct TitleRule;

/// R10: the stem against the stem rule (`naming.*`, warning), over `STEM_RULES` and the ops
/// `NameError` mapping.
///
/// Pattern: Strategy (a [`ValidationRule`]).
///
/// # Examples
///
/// ```
/// let _ = mda_ops::validate::rules::StemRule;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct StemRule;

/// L1–L4: a LeetCode exercise's findings, over [`LeetCodeService::issues`].
///
/// Pattern: Strategy (a [`ValidationRule`]; the service injected by constructor).
///
/// # Examples
///
/// ```
/// let lc = mda_ops::services::leetcode::LeetCodeService::new();
/// let _ = mda_ops::validate::rules::LeetCodeRule::new(&lc);
/// ```
#[derive(Clone, Copy)]
pub struct LeetCodeRule<'a> {
    service: &'a LeetCodeService,
}

impl<'a> LeetCodeRule<'a> {
    /// The rule over this service.
    pub fn new(service: &'a LeetCodeService) -> Self {
        Self { service }
    }
}

/// An [`OpError`] as a warning finding.
fn warning(e: OpError) -> Finding {
    Finding {
        code: e.code,
        severity: Severity::Warning,
        params: e.params,
    }
}

impl ValidationRule for TitleRule {
    fn applies(&self) -> &dyn ValidationSpec {
        &AndSpec(HasParsed, NotSpec(IsRefused))
    }

    fn check(&self, s: &Subject<'_>) -> Vec<Finding> {
        let Some(p) = s.parsed else { return vec![] };
        TitleCheck::warning(s.path, p.frontmatter.title.as_deref())
            .map(warning)
            .into_iter()
            .collect()
    }
}

impl ValidationRule for StemRule {
    fn applies(&self) -> &dyn ValidationSpec {
        &AndSpec(HasParsed, NotSpec(IsRefused))
    }

    fn check(&self, s: &Subject<'_>) -> Vec<Finding> {
        // D-99: reads never check the stem rule; validate reports it.
        STEM_RULES
            .judge(StemTitle::parse(s.path).as_str())
            .err()
            .map(|e| warning(OpError::from(e)))
            .into_iter()
            .collect()
    }
}

impl ValidationRule for LeetCodeRule<'_> {
    fn applies(&self) -> &dyn ValidationSpec {
        &IsLeetCode
    }

    fn check(&self, s: &Subject<'_>) -> Vec<Finding> {
        self.service.issues(s.path, s.content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mda_core::document::DocumentParser;

    fn run(rule: &dyn ValidationRule, path: &str, content: &str) -> Vec<Finding> {
        let p = DocumentParser::new().parse(content, path);
        rule.check(&Subject {
            path,
            content,
            parsed: Some(&p),
        })
    }

    #[test]
    fn title_warns_on_h1_not_stem() {
        let note = "---\nMDArtifact_Type: Snippet\n---\n# b\n\n```rust\nx\n```\n";
        let f = run(&TitleRule, "Snippets/a.md", note);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].code, "artifact.title_mismatch");
        assert_eq!(f[0].severity, Severity::Warning);
        assert_eq!(
            (f[0].params["h1"].as_str(), f[0].params["stem"].as_str()),
            ("b", "a")
        );
        assert!(run(&TitleRule, "Snippets/b.md", note).is_empty());
    }

    #[test]
    fn stem_warns_on_bad_stem() {
        let note = "---\nMDArtifact_Type: Snippet\n---\n# a b\n";
        let f = run(&StemRule, "Snippets/a b.md", note);
        assert_eq!(f.len(), 1);
        assert!(f[0].code.starts_with("naming."));
        assert_eq!(f[0].severity, Severity::Warning);
        assert!(run(&StemRule, "Snippets/ab.md", note).is_empty());
    }

    #[test]
    fn leetcode_rule_applies_only_to_leetcode_and_reports() {
        let lc = LeetCodeService::new();
        let rule = LeetCodeRule::new(&lc);
        let s = Subject {
            path: "LeetCode/a.md",
            content: "# a\n",
            parsed: None,
        };
        assert!(rule.applies().is_satisfied_by(&s));
        let f = rule.check(&s);
        assert_eq!(f[0].code, "leetcode.not_exercise");
        assert_eq!(f[0].severity, Severity::Warning);
        let p = DocumentParser::new().parse("# a\n", "Snippets/a.md");
        let t = Subject {
            parsed: Some(&p),
            path: "Snippets/a.md",
            ..s
        };
        assert!(!rule.applies().is_satisfied_by(&t));
    }
}
