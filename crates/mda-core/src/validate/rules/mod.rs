//! The pure rules (W12): one unit struct per check of `vault.validate` that needs no service.
//! The ops rules (title, stem, LeetCode) live in `mda-ops` `validate/rules.rs`.

mod index_callout;
mod mixed_variables;
mod refusal;
mod sugdir_duplicate;
mod template_extension;
mod vars_error;

pub use index_callout::IndexCalloutRule;
pub use mixed_variables::MixedVariablesRule;
pub use refusal::LoadRefusalRule;
pub use sugdir_duplicate::SugDirDuplicateRule;
pub use template_extension::TemplateExtensionRule;
pub use vars_error::VarsErrorRule;
