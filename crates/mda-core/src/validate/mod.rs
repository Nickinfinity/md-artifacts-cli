//! `vault.validate`'s checks as composable specifications (W12, D-166): [`ValidationSpec`]
//! (applicability, combined with `and` / `or` / `not`), [`ValidationRule`] (an applicability spec
//! plus `check → Finding`s), [`RuleSet`] (the rules in registration order) and [`LoadRefusal`] (the
//! one owner of the load refusals, read by the loaders and by validate). Pure: no I/O.

mod finding;
mod refusal;
mod rule;
mod rule_set;
pub mod rules;
mod spec;
mod subject;

pub use finding::{Finding, Severity};
pub use refusal::LoadRefusal;
pub use rule::ValidationRule;
pub use rule_set::RuleSet;
pub use spec::{
    AndSpec, HasParsed, IsKind, IsLeetCode, IsRefused, NotSpec, OrSpec, SpecExt, ValidationSpec,
};
pub use subject::Subject;
