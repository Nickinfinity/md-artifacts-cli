//! Var-set scoring, ordering and apply (spec §13.3, X-16, X-17). The artifact's side is built once
//! per call (`Profile`), so scoring stays linear in the input (#26).

use std::collections::HashMap;

use crate::render::Values;
use crate::vks::VksValue;

/// An artifact's side of a match, built once per call: names → first position, tag → count, tag total.
///
/// Pattern: DTO (wire shape).
///
/// # Examples
///
/// ```
/// use mda_core::varset::Profile;
/// let p = Profile::new(vec!["VK-a".into()], &["api".into()]);
/// assert_eq!(p.names(), ["VK-a"]);
/// ```
#[derive(Debug, Clone)]
pub struct Profile {
    pub(super) names: Vec<String>,
    pub(super) pos: HashMap<String, usize>,
    pub(super) tags: HashMap<String, usize>,
    pub(super) n_tags: usize,
}

impl Profile {
    /// The profile of an artifact's variable names (render rule) and its tags.
    pub fn new(names: Vec<String>, tags: &[String]) -> Self {
        let mut pos = HashMap::with_capacity(names.len());
        for (i, n) in names.iter().enumerate() {
            pos.entry(n.clone()).or_insert(i);
        }
        let mut counts: HashMap<String, usize> = HashMap::new();
        for t in tags {
            *counts.entry(t.clone()).or_insert(0) += 1;
        }
        Self {
            names,
            pos,
            tags: counts,
            n_tags: tags.len(),
        }
    }

    /// The artifact's variable names, in order.
    pub fn names(&self) -> &[String] {
        &self.names
    }
}

/// One candidate's score against a [`Profile`].
///
/// Pattern: DTO (wire shape).
///
/// # Examples
///
/// ```
/// use mda_core::varset::{Profile, SetScorer};
/// let s = SetScorer::new().score(&Profile::new(vec![], &[]), &[], &[]);
/// assert_eq!(s.match_ratio, 0.0);
/// ```
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Score {
    pub score: f64,
    pub match_ratio: f64,
    pub tag_matches: usize,
    pub matched_vars: Vec<String>,
    pub extra_vars: Vec<String>,
}

/// What applying a set did to one variable.
///
/// # Examples
///
/// ```
/// assert_eq!(serde_json::to_value(mda_core::varset::Action::Filled).unwrap(), "filled");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Filled,
    Overridden,
    Kept,
}

/// One variable's change.
///
/// Pattern: DTO (wire shape).
///
/// # Examples
///
/// ```
/// use mda_core::{varset::{Action, Change}, vks::VksValue};
/// let c = Change { name: "VK-a".into(), old_value: VksValue::Str(String::new()), new_value: VksValue::Str("x".into()), action: Action::Filled };
/// assert!(serde_json::to_value(&c).unwrap().get("oldValue").is_some());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Change {
    pub name: String,
    pub old_value: VksValue,
    pub new_value: VksValue,
    pub action: Action,
}

/// The merged values and the per-variable changes, in name order.
///
/// Pattern: DTO (wire shape).
///
/// # Examples
///
/// ```
/// use mda_core::{render::Values, varset::Applied};
/// let a = Applied { values: Values::new(), changes: vec![] };
/// assert!(a.changes.is_empty());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Applied {
    pub values: Values,
    pub changes: Vec<Change>,
}
