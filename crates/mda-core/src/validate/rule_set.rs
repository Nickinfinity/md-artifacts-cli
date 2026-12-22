//! The rules of one validate run.

use super::{Finding, Subject, ValidationRule};

/// The rules in registration order; `check` runs each whose spec admits the subject.
///
/// Pattern: Composite (of [`ValidationRule`]s).
///
/// # Examples
///
/// ```
/// let set = mda_core::validate::RuleSet::new(Vec::new());
/// let _ = set;
/// ```
pub struct RuleSet<'a> {
    rules: Vec<Box<dyn ValidationRule + 'a>>,
}

impl<'a> RuleSet<'a> {
    /// The set, in the order the findings are reported.
    pub fn new(rules: Vec<Box<dyn ValidationRule + 'a>>) -> Self {
        Self { rules }
    }

    /// Every applicable rule's findings, rule by rule.
    pub fn check(&self, s: &Subject<'_>) -> Vec<Finding> {
        self.rules
            .iter()
            .filter(|r| r.applies().is_satisfied_by(s))
            .flat_map(|r| r.check(s))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validate::{HasParsed, Severity, SpecExt, ValidationSpec};

    struct R(&'static str, bool);
    impl ValidationRule for R {
        fn applies(&self) -> &dyn ValidationSpec {
            if self.1 { &HasParsed } else { &NEVER }
        }
        fn check(&self, _: &Subject<'_>) -> Vec<Finding> {
            vec![Finding {
                code: self.0,
                severity: Severity::Error,
                params: Default::default(),
            }]
        }
    }
    const NEVER: crate::validate::NotSpec<HasParsed> = crate::validate::NotSpec(HasParsed);

    #[test]
    fn runs_applicable_rules_in_order() {
        let a = crate::document::DocumentParser::new().parse("# x\n", "Snippets/x.md");
        let s = Subject {
            path: "Snippets/x.md",
            content: "# x\n",
            parsed: Some(&a),
        };
        let set = RuleSet::new(vec![
            Box::new(R("a", true)),
            Box::new(R("b", false)),
            Box::new(R("c", true)),
        ]);
        let codes: Vec<_> = set.check(&s).iter().map(|f| f.code).collect();
        assert_eq!(codes, ["a", "c"]);
        let _ = HasParsed.not();
    }
}
