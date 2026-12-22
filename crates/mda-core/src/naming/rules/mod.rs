//! The name rules (W8): one struct per rule, three ordered chains over them. The order is the
//! contract (first failure wins); today's order, spec §14.1.

mod control;
mod edge;
mod empty;
mod extension;
mod illegal;
mod length;
mod nfc;
mod reserved;

pub use control::ControlRule;
pub use edge::{EdgeDotRule, EdgeSpaceRule, EdgeUnderscoreRule};
pub use empty::EmptyRule;
pub use extension::MdExtensionRule;
pub use illegal::{IllegalCharRule, WhitespaceRule, WikilinkCharRule};
pub use length::LengthRule;
pub use nfc::NfcRule;
pub use reserved::ReservedRule;

use super::{MAX_NAME_BYTES, MAX_STEM_BYTES, NameError};

/// One check of a name. Pattern: Chain of Responsibility (handler; `Sync` so rules live in
/// `static` chains).
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_core::naming::rules::NameRule) {}
/// ```
pub trait NameRule: Sync {
    /// The rule's stable name (what the order tests pin).
    fn name(&self) -> &'static str;

    /// `Ok` when `s` passes this rule.
    fn judge(&self, s: &str) -> Result<(), NameError>;
}

/// An ordered list of rules: the first failure wins. Pattern: Chain of Responsibility (the chain;
/// Flyweight statics [`STEM_RULES`], [`SEGMENT_RULES`], [`OUTPUT_RULES`]).
///
/// # Examples
///
/// ```
/// use mda_core::naming::rules::STEM_RULES;
/// assert_eq!(STEM_RULES.names()[0], "length");
/// ```
pub struct NameChain {
    rules: &'static [&'static dyn NameRule],
}

impl NameChain {
    /// A chain over `rules`, in order.
    pub const fn new(rules: &'static [&'static dyn NameRule]) -> Self {
        Self { rules }
    }

    /// Run the rules in order; the first failure is the answer.
    pub fn judge(&self, s: &str) -> Result<(), NameError> {
        self.rules.iter().try_for_each(|r| r.judge(s))
    }

    /// The rule names in chain order.
    pub fn names(&self) -> Vec<&'static str> {
        self.rules.iter().map(|r| r.name()).collect()
    }
}

/// The rules for a new vault file-name stem (`.md` excluded). Pattern: Flyweight.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::naming::rules::STEM_RULES.names().len(), 12);
/// ```
pub static STEM_RULES: NameChain = NameChain::new(&[
    &LengthRule {
        max: MAX_STEM_BYTES,
    },
    &EmptyRule,
    &EdgeSpaceRule { unicode: true },
    &EdgeDotRule { leading: true },
    &EdgeUnderscoreRule,
    &IllegalCharRule,
    &WikilinkCharRule,
    &WhitespaceRule,
    &ControlRule { format: true },
    &NfcRule,
    &ReservedRule,
    &MdExtensionRule,
]);

/// The rules for a new directory segment of a vault path. Pattern: Flyweight.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::naming::rules::SEGMENT_RULES.names().len(), 11);
/// ```
pub static SEGMENT_RULES: NameChain = NameChain::new(&[
    &LengthRule {
        max: MAX_NAME_BYTES,
    },
    &EmptyRule,
    &EdgeSpaceRule { unicode: true },
    &EdgeDotRule { leading: false },
    &EdgeUnderscoreRule,
    &IllegalCharRule,
    &WikilinkCharRule,
    &WhitespaceRule,
    &ControlRule { format: true },
    &NfcRule,
    &ReservedRule,
]);

/// The rules for a final output file name. Pattern: Flyweight.
///
/// # Examples
///
/// ```
/// assert_eq!(mda_core::naming::rules::OUTPUT_RULES.names().len(), 7);
/// ```
pub static OUTPUT_RULES: NameChain = NameChain::new(&[
    &LengthRule {
        max: MAX_NAME_BYTES,
    },
    &EmptyRule,
    &EdgeSpaceRule { unicode: false },
    &EdgeDotRule { leading: false },
    &IllegalCharRule,
    &ControlRule { format: false },
    &ReservedRule,
]);

#[cfg(test)]
mod tests {
    use super::*;

    const OUT_BASE: [&str; 5] = ["length", "empty", "edge_space", "edge_dot", "illegal_char"];
    const VAULT_BASE: [&str; 8] = [
        "length",
        "empty",
        "edge_space",
        "edge_dot",
        "edge_underscore",
        "illegal_char",
        "wikilink_char",
        "whitespace",
    ];

    #[test]
    fn chains_keep_their_order() {
        let mut stem = VAULT_BASE.to_vec();
        stem.extend(["control_char", "not_nfc", "reserved", "md_extension"]);
        assert_eq!(STEM_RULES.names(), stem);
        let mut seg = VAULT_BASE.to_vec();
        seg.extend(["control_char", "not_nfc", "reserved"]);
        assert_eq!(SEGMENT_RULES.names(), seg);
        let mut out = OUT_BASE.to_vec();
        out.extend(["control_char", "reserved"]);
        assert_eq!(OUTPUT_RULES.names(), out);
    }

    #[test]
    fn each_rule_refuses_its_input() {
        use NameError::*;
        let cases: [(&dyn NameRule, &str, NameError); 13] = [
            (&LengthRule { max: 3 }, "abcd", TooLong),
            (&EmptyRule, " \t", Empty),
            (&EdgeSpaceRule { unicode: false }, " a", EdgeSpace),
            (&EdgeSpaceRule { unicode: true }, "a\t", EdgeSpace),
            (&EdgeUnderscoreRule, "a_", EdgeUnderscore),
            (&WikilinkCharRule, "a[b", IllegalChar),
            (&WhitespaceRule, "a\u{a0}b", IllegalChar),
            (&EdgeDotRule { leading: true }, ".a", EdgeDot),
            (&IllegalCharRule, "a|b", IllegalChar),
            (&ControlRule { format: true }, "a\u{200b}", ControlChar),
            (&NfcRule, "e\u{301}", NotNfc),
            (&ReservedRule, "CON", Reserved),
            (&MdExtensionRule, "x.MD", MdExtension),
        ];
        for (r, input, err) in cases {
            assert_eq!(r.judge(input), Err(err), "{}", r.name());
        }
        assert_eq!(EdgeSpaceRule { unicode: false }.judge("a\t"), Ok(()));
        assert_eq!(OUTPUT_RULES.judge("a#b^[c]"), Ok(()));
        assert_eq!(EdgeDotRule { leading: false }.judge(".a"), Ok(()));
        assert_eq!(ControlRule { format: false }.judge("a\u{200b}"), Ok(()));
    }

    #[test]
    fn vault_chains_judge_the_new_rule() {
        assert_eq!(STEM_RULES.judge("C#_Tips"), Err(NameError::IllegalChar));
        assert_eq!(STEM_RULES.judge("__init__"), Err(NameError::EdgeUnderscore));
    }

    #[test]
    fn first_failure_wins() {
        // too long beats illegal char, per chain order
        assert_eq!(STEM_RULES.judge(&"/".repeat(300)), Err(NameError::TooLong));
        assert_eq!(STEM_RULES.judge("a/ "), Err(NameError::EdgeSpace));
    }
}
