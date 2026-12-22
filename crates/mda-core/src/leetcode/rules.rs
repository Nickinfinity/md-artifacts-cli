//! The LeetCode structural rules 2-3 (D-29; TS `exercise-verify/frontmatter.rules.ts`), pure, on
//! decoded text. Each fires independently and every violation is reported; the verdict
//! (`vault.validate`: errors) is the caller's. `sanitizeUntrustedText` is dropped (Q-2).

use super::config::split_frontmatter;
use super::{Discriminator, discriminator, order_violation};
use crate::error::{LEETCODE_RULE_DISCRIMINATOR, LEETCODE_RULE_KEY_ORDER};
use crate::render::Warning;

fn rule(code: &'static str, params: &[(&str, String)]) -> Warning {
    Warning {
        code,
        params: params
            .iter()
            .map(|(k, v)| ((*k).to_owned(), v.clone()))
            .collect(),
    }
}

/// Every rule violation of `src`, codes from `LEETCODE_RULE_CODES`, in rule order: 2 key order
/// (`key`, `before`), 3 a discriminator that is present but not `LeetCode` (`found`, at most 200
/// chars). A missing discriminator is not a rule violation (`leetcode.not_exercise` is the caller's).
///
/// # Examples
///
/// ```
/// let w = mda_core::leetcode::frontmatter_rules("---\nLeetCode_Type: function\nMDArtifact_Type: LeetCode\n---\n# X\n");
/// assert_eq!(w[0].code, "leetcode.rule.key_order");
/// assert!(mda_core::leetcode::frontmatter_rules("").is_empty());
/// ```
pub fn frontmatter_rules(src: &str) -> Vec<Warning> {
    let fm_raw = split_frontmatter(src).0;
    let mut out = vec![];
    if let Some(v) = order_violation(fm_raw) {
        out.push(rule(
            LEETCODE_RULE_KEY_ORDER,
            &[("key", v.key), ("before", v.before)],
        ));
    }
    if let Discriminator::Other(found) = discriminator(src) {
        out.push(rule(LEETCODE_RULE_DISCRIMINATOR, &[("found", found)]));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(src: &str) -> Vec<(&'static str, Vec<(String, String)>)> {
        frontmatter_rules(src)
            .into_iter()
            .map(|w| (w.code, w.params.into_iter().collect()))
            .collect()
    }
    fn codes(src: &str) -> Vec<&'static str> {
        frontmatter_rules(src).iter().map(|w| w.code).collect()
    }
    fn p(k: &str, v: &str) -> (String, String) {
        (k.to_owned(), v.to_owned())
    }

    #[test]
    fn clean_exercise_has_no_violation() {
        assert!(
            codes("---\nMDArtifact_Type: LeetCode\nLeetCode_Type: function\n---\n# X\nBody")
                .is_empty()
        );
        assert!(codes("").is_empty());
        assert!(codes("no frontmatter").is_empty());
    }

    #[test]
    fn lowercase_type_is_not_a_legacy_violation() {
        assert!(!codes("---\ntype: leetcode\n---\n").contains(&"leetcode.rule.legacy_type"));
    }

    #[test]
    fn rule2_key_order_with_params() {
        let r = rules("---\nLeetCode_Type: function\nMDArtifact_Type: LeetCode\n---\n# X\n");
        assert_eq!(
            r,
            vec![(
                "leetcode.rule.key_order",
                vec![p("before", "LeetCode_Type"), p("key", "MDArtifact_Type")]
            )]
        );
    }

    #[test]
    fn rule3_discriminator_found() {
        let r = rules("---\nMDArtifact_Type: recipe\n---\n");
        assert_eq!(
            r,
            vec![("leetcode.rule.discriminator", vec![p("found", "recipe")])]
        );
        assert!(codes("---\n---\n# X\n").is_empty());
        let q = rules("---\nMDArtifact_Type: \"LeetCode\"\n---\n");
        assert_eq!(q[0].1, vec![p("found", "\"LeetCode\"")]);
        let long = format!("---\nMDArtifact_Type: {}\n---\n", "x".repeat(900));
        assert_eq!(
            frontmatter_rules(&long)[0].params["found"].chars().count(),
            200
        );
    }

    #[test]
    fn every_rule_is_reported_in_order_not_first_only() {
        let src = "---\nLeetCode_Type: function\nMDArtifact_Type: recipe\n---\n# X\n";
        assert_eq!(
            codes(src),
            ["leetcode.rule.key_order", "leetcode.rule.discriminator"]
        );
    }

    #[test]
    fn bom_decoded_text_and_crlf() {
        let t = crate::parse::decode(
            b"\xEF\xBB\xBF---\r\nLeetCode_Type: function\r\nMDArtifact_Type: LeetCode\r\n---\r\n",
        );
        assert_eq!(codes(&t), ["leetcode.rule.key_order"]);
    }

    #[test]
    fn rules_do_not_read_the_body() {
        assert!(
            codes("---\nMDArtifact_Type: LeetCode\n---\n```yaml leetcode\nfunction: f\n```\n")
                .is_empty()
        );
    }
}
