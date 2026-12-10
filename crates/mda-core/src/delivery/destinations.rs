//! Destination resolution (W10): where a delivered file may go, relative to the workspace.

use crate::index::LinkResolver;
use crate::index::wiki_link::RelPathError;
use std::collections::HashSet;

/// The client's allowed root and the mirrored base. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::delivery::WorkspaceAnchor) {}
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceAnchor {
    /// The client's destination folder (`""` for `index.plan`).
    pub dest_dir: String,
    /// The mirrored folder base (an index member's folder under the index).
    pub mirror: String,
}

impl WorkspaceAnchor {
    /// An anchor; the mirror is checked as a vault-authored relative path.
    pub fn new(dest_dir: &str, mirror: &str) -> Result<Self, RelPathError> {
        let mirror = if mirror.is_empty() {
            String::new()
        } else {
            LinkResolver::new().safe_rel_path(mirror)?
        };
        Ok(Self {
            dest_dir: dest_dir.to_owned(),
            mirror,
        })
    }
}

/// A `destDir` the resolver refused. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// let e = mda_core::delivery::DestDirRejected { dest_dir: "../x".into() };
/// assert_eq!(e.dest_dir, "../x");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DestDirRejected {
    /// The refused folder, as given.
    pub dest_dir: String,
}

/// Resolves delivery destinations. Pattern: Service (candidates and the contained relative path).
///
/// # Examples
///
/// ```
/// let _ = mda_core::delivery::DestinationResolver::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct DestinationResolver;

impl DestinationResolver {
    /// A resolver (stateless).
    pub const fn new() -> Self {
        Self
    }

    /// The candidate folders for a member: the mirrored folder first, then accepted `paths:` entries,
    /// deduplicated (first wins).
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_core::delivery::{DestinationResolver, WorkspaceAnchor};
    /// let a = WorkspaceAnchor::new("", "").unwrap();
    /// assert_eq!(DestinationResolver::new().candidates(&a, "sub", &[]), vec!["sub"]);
    /// ```
    pub fn candidates(
        &self,
        anchor: &WorkspaceAnchor,
        rel_dir: &str,
        paths: &[String],
    ) -> Vec<String> {
        let mirrored = [anchor.mirror.as_str(), rel_dir]
            .iter()
            .filter(|s| !s.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join("/");
        let links = LinkResolver::new();
        let mut seen = HashSet::new();
        std::iter::once(mirrored)
            .chain(paths.iter().filter_map(|p| links.safe_rel_path(p).ok()))
            .filter(|c| seen.insert(c.clone()))
            .collect()
    }

    /// The workspace-relative path of `name` under `dest_dir`.
    ///
    /// # Examples
    ///
    /// ```
    /// let r = mda_core::delivery::DestinationResolver::new();
    /// assert_eq!(r.dest_rel("a", "f.ts").unwrap(), "a/f.ts");
    /// assert!(r.dest_rel("../x", "f.ts").is_err());
    /// ```
    pub fn dest_rel(&self, dest_dir: &str, name: &str) -> Result<String, DestDirRejected> {
        if !dest_dir.is_empty() && self.segments(dest_dir).is_none() {
            return Err(DestDirRejected {
                dest_dir: dest_dir.to_owned(),
            });
        }
        Ok(if dest_dir.is_empty() {
            name.to_owned()
        } else {
            format!("{dest_dir}/{name}")
        })
    }

    /// String-level path rule (reject, never sanitise): every `/` segment non-empty, not `.` / `..`,
    /// no `\\`, no NUL. `None` when the path breaks it.
    ///
    /// # Examples
    ///
    /// ```
    /// let r = mda_core::delivery::DestinationResolver::new();
    /// assert_eq!(r.segments("a/b"), Some(vec!["a", "b"]));
    /// assert!(r.segments("../x").is_none());
    /// ```
    pub fn segments<'a>(&self, p: &'a str) -> Option<Vec<&'a str>> {
        let segs: Vec<&str> = p.split('/').collect();
        let ok = segs
            .iter()
            .all(|s| !s.is_empty() && *s != "." && *s != ".." && !s.contains(['\\', '\0']));
        ok.then_some(segs)
    }
}
