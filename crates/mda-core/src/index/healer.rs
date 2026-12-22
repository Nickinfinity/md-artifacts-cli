//! Link healing (F10.6): where a member whose link misses went.

/// What healing found for a member whose file is missing. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// use mda_core::index::Heal;
/// let h = Heal::Relocated { to: "sub/a.md".into() };
/// assert_eq!(serde_json::to_string(&h).unwrap(), r#"{"status":"relocated","to":"sub/a.md"}"#);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum Heal {
    /// One file of that name under the index's folder: the link should point there.
    Relocated { to: String },
    /// Several: no guess.
    Ambiguous { candidates: Vec<String> },
    /// None.
    Missing,
}

/// Finds where a broken index link went. Pattern: Service (pure: the caller walks the index's
/// folder and passes the `.md` paths in).
///
/// # Examples
///
/// ```
/// use mda_core::index::{Heal, LinkHealer};
/// let files = ["new/a.md".to_owned(), "b.md".to_owned()];
/// assert_eq!(LinkHealer::new().heal("old/a.md", &files), Heal::Relocated { to: "new/a.md".into() });
/// assert_eq!(LinkHealer::new().heal("c.md", &files), Heal::Missing);
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct LinkHealer;

impl LinkHealer {
    /// A healer (stateless).
    pub const fn new() -> Self {
        Self
    }

    /// Heal `missing` (index-folder relative) against `files` (the `.md` paths under the index's
    /// folder, same base): match by file name, ASCII case-insensitive like link resolution. A file
    /// a link cannot spell (`#`, `|`, `[`, `]`, `(`, `)`) is never a candidate.
    pub fn heal(&self, missing: &str, files: &[String]) -> Heal {
        let name = |p: &str| p.rsplit('/').next().unwrap_or(p).to_owned();
        let want = name(missing);
        let mut found: Vec<String> = files
            .iter()
            .filter(|f| name(f).eq_ignore_ascii_case(&want))
            .filter(|f| !f.contains(['#', '|', '[', ']', '(', ')']))
            .cloned()
            .collect();
        found.sort();
        match found.len() {
            0 => Heal::Missing,
            1 => Heal::Relocated {
                to: found.remove(0),
            },
            _ => Heal::Ambiguous { candidates: found },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn several_matches_are_ambiguous_and_unlinkable_names_are_skipped() {
        let files = ["x/a.md", "y/A.md", "z(1)/a.md"].map(String::from);
        assert_eq!(
            LinkHealer::new().heal("a.md", &files),
            Heal::Ambiguous {
                candidates: vec!["x/a.md".into(), "y/A.md".into()]
            }
        );
    }
}
