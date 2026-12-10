//! Applying a set's defaults over the current values as a class.

use std::collections::{BTreeMap, BTreeSet};

use super::{Action, Applied, Change};
use crate::model::ParsedVar;
use crate::render::Values;
use crate::vks::VksValue;

/// Applies a variable set to the current values. Pattern: Strategy (apply).
///
/// # Examples
///
/// ```
/// let _ = mda_core::varset::SetApplier::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct SetApplier;

impl SetApplier {
    /// The (stateless) applier.
    pub const fn new() -> Self {
        Self
    }

    /// X-17: union of current and set names (name order); the set's value wins; "old empty" = absent or `""`.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_core::{render::Values, varset::SetApplier};
    /// assert!(SetApplier::new().apply(&Values::new(), &[]).changes.is_empty());
    /// ```
    pub fn apply(&self, current: &Values, set_vars: &[ParsedVar]) -> Applied {
        let set: BTreeMap<&str, &VksValue> = set_vars
            .iter()
            .map(|v| (v.name.as_str(), &v.value))
            .collect();
        let empty = VksValue::Str(String::new());
        let names: BTreeSet<&str> = current
            .keys()
            .map(String::as_str)
            .chain(set.keys().copied())
            .collect();
        let mut values = Values::new();
        let mut changes = Vec::with_capacity(names.len());
        for name in names {
            let old = current.get(name).unwrap_or(&empty);
            let (new, action) = match set.get(name) {
                Some(n) if *old == empty => ((*n).clone(), Action::Filled),
                Some(n) => ((*n).clone(), Action::Overridden),
                None => (old.clone(), Action::Kept),
            };
            values.insert(name.to_owned(), new.clone());
            changes.push(Change {
                name: name.to_owned(),
                old_value: old.clone(),
                new_value: new,
                action,
            });
        }
        Applied { values, changes }
    }
}
