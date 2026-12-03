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
pub use edge::{EdgeDotRule, EdgeSpaceRule};
pub use empty::EmptyRule;
pub use extension::MdExtensionRule;
pub use illegal::IllegalCharRule;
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
/// assert_eq!(mda_core::naming::rules::STEM_RULES.names().len(), 9);
/// ```
pub static STEM_RULES: NameChain = NameChain::new(&[
    &LengthRule {
        max: MAX_STEM_BYTES,
    },
    &EmptyRule,
    &EdgeSpaceRule,
    &EdgeDotRule { leading: true },
    &IllegalCharRule,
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
/// assert_eq!(mda_core::naming::rules::SEGMENT_RULES.names().len(), 8);
/// ```
pub static SEGMENT_RULES: NameChain = NameChain::new(&[
    &LengthRule {
        max: MAX_NAME_BYTES,
    },
    &EmptyRule,
    &EdgeSpaceRule,
    &EdgeDotRule { leading: false },
    &IllegalCharRule,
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
    &EdgeSpaceRule,
    &EdgeDotRule { leading: false },
    &IllegalCharRule,
    &ControlRule { format: false },
    &ReservedRule,
]);

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: [&str; 5] = ["length", "empty", "edge_space", "edge_dot", "illegal_char"];

    #[test]
    fn chains_keep_todays_order() {
        let mut stem = BASE.to_vec();
        stem.extend(["control_char", "not_nfc", "reserved", "md_extension"]);
        assert_eq!(STEM_RULES.names(), stem);
        let mut seg = BASE.to_vec();
        seg.extend(["control_char", "not_nfc", "reserved"]);
        assert_eq!(SEGMENT_RULES.names(), seg);
        let mut out = BASE.to_vec();
        out.extend(["control_char", "reserved"]);
        assert_eq!(OUTPUT_RULES.names(), out);
    }

    #[test]
    fn each_rule_refuses_its_input() {
        use NameError::*;
        let cases: [(&dyn NameRule, &str, NameError); 9] = [
            (&LengthRule { max: 3 }, "abcd", TooLong),
            (&EmptyRule, " \t", Empty),
            (&EdgeSpaceRule, " a", EdgeSpace),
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
        assert_eq!(EdgeDotRule { leading: false }.judge(".a"), Ok(()));
        assert_eq!(ControlRule { format: false }.judge("a\u{200b}"), Ok(()));
    }

    #[test]
    fn first_failure_wins() {
        // too long beats illegal char, per chain order
        assert_eq!(STEM_RULES.judge(&"/".repeat(300)), Err(NameError::TooLong));
        assert_eq!(STEM_RULES.judge("a/ "), Err(NameError::EdgeSpace));
    }
}
