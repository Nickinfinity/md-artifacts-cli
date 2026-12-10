//! Var-set scoring and ordering as a class.

use std::cmp::Ordering;
use std::collections::HashSet;

use super::{Profile, Score};
use crate::model::ParsedVar;

/// Scores and orders variable sets against a profile. Pattern: Strategy (scoring).
///
/// # Examples
///
/// ```
/// let _ = mda_core::varset::SetScorer::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct SetScorer;

impl SetScorer {
    /// The (stateless) scorer.
    pub const fn new() -> Self {
        Self
    }

    /// X-16: `matchRatio × 0.7 + tagRatio × 0.3`, one pass over the **set's** vars and tags.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_core::varset::{Profile, SetScorer};
    /// let s = SetScorer::new().score(&Profile::new(vec![], &[]), &[], &[]);
    /// assert!(s.matched_vars.is_empty());
    /// ```
    pub fn score(&self, a: &Profile, set_vars: &[ParsedVar], set_tags: &[String]) -> Score {
        let mut seen = HashSet::new();
        let mut hits: Vec<(usize, &str)> = Vec::new();
        let mut extra_vars = Vec::new();
        for v in set_vars.iter().filter(|v| seen.insert(v.name.as_str())) {
            match a.pos.get(&v.name) {
                Some(&i) => hits.push((i, &v.name)),
                None => extra_vars.push(v.name.clone()),
            }
        }
        hits.sort_unstable_by_key(|h| h.0);
        let matched_vars: Vec<String> = hits.iter().map(|h| h.1.to_owned()).collect();
        let ratio = |n: usize, d: usize| if d == 0 { 0.0 } else { n as f64 / d as f64 };
        let match_ratio = ratio(matched_vars.len(), a.names.len());
        // Distinct set tags only: the artifact side already carries its duplicates (TS reduce).
        let distinct: HashSet<&String> = set_tags.iter().collect();
        let tag_matches = distinct.iter().filter_map(|t| a.tags.get(*t)).sum();
        let score = match_ratio * 0.7 + ratio(tag_matches, a.n_tags) * 0.3;
        Score {
            score,
            match_ratio,
            tag_matches,
            matched_vars,
            extra_vars,
        }
    }

    /// X-16 order: score descending (`total_cmp`), then path (bytes), then sub-set index.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::cmp::Ordering;
    /// use mda_core::varset::SetScorer;
    /// assert_eq!(SetScorer::new().order((0.5, "a", 0), (0.5, "a", 0)), Ordering::Equal);
    /// ```
    pub fn order(&self, a: (f64, &str, usize), b: (f64, &str, usize)) -> Ordering {
        b.0.total_cmp(&a.0)
            .then_with(|| a.1.as_bytes().cmp(b.1.as_bytes()))
            .then_with(|| a.2.cmp(&b.2))
    }
}
