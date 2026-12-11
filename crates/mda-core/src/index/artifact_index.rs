//! The index as a composite.

use std::collections::HashMap;

use super::{Deliverable, WholeFileArtifact};
use crate::delivery::DeliveryPlan;

/// An index note: its members, each a whole-file deliverable. Pattern: Composite.
///
/// # Examples
///
/// ```
/// let i = mda_core::index::ArtifactIndex { members: vec![] };
/// assert!(i.conflicts().is_empty());
/// ```
#[derive(Clone)]
pub struct ArtifactIndex<'a> {
    pub members: Vec<WholeFileArtifact<'a>>,
}

/// One workspace path several members would write (`index.output_conflict`). Pattern: Value Object.
///
/// # Examples
///
/// ```
/// let c = mda_core::index::OutputConflict { rel: "a.txt".into(), members: vec![0, 2] };
/// assert_eq!(c.members.len(), 2);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputConflict {
    /// The path as the first of them plans it.
    pub rel: String,
    /// The members' positions, in order.
    pub members: Vec<usize>,
}

impl ArtifactIndex<'_> {
    /// Every member planned at once; the groups that write one path, compared case-folded (one file
    /// on macOS and Windows). A member whose plan fails is left out: its own step reports why.
    pub fn conflicts(&self) -> Vec<OutputConflict> {
        let mut groups: Vec<OutputConflict> = Vec::new();
        let mut at: HashMap<String, usize> = HashMap::new();
        for (i, m) in self.members.iter().enumerate() {
            let Ok(plans) = m.plan() else { continue };
            for p in plans {
                let DeliveryPlan::File(f) = p else { continue };
                let g = *at.entry(f.rel.to_lowercase()).or_insert_with(|| {
                    groups.push(OutputConflict {
                        rel: f.rel.clone(),
                        members: Vec::new(),
                    });
                    groups.len() - 1
                });
                if let Some(g) = groups.get_mut(g) {
                    g.members.push(i);
                }
            }
        }
        groups.retain(|g| g.members.len() > 1);
        groups
    }
}
