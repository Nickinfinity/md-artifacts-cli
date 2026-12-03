//! The stem a title derives (W8): the one rule between a typed title and a vault file name.

/// The file-name stem of a note, derived from a typed title or parsed from a path. Pattern: Value
/// Object (validated by `STEM_RULES`, never here).
///
/// # Examples
///
/// ```
/// use mda_core::naming::stem::StemTitle;
/// fn _takes(_: &StemTitle) {}
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StemTitle(String);

impl StemTitle {
    /// Derive a stem from a typed title (seam: today's slug derivation, see body).
    pub fn from_typed(typed: &str) -> Self {
        // seam: today's derivation (slugify, cut to the stem cap, `untitled` when empty); D-93 swaps it in the format commit
        let mut s = super::slugify(typed);
        s.truncate(s.floor_char_boundary(super::MAX_STEM_BYTES));
        s.truncate(s.trim_end_matches('-').len());
        Self(if s.is_empty() {
            "untitled".to_owned()
        } else {
            s
        })
    }

    /// The stem of a vault path: its last segment minus `.md`.
    pub fn parse(path: &str) -> Self {
        let last = path.rsplit(['/', '\\']).next().unwrap_or(path);
        Self(last.strip_suffix(".md").unwrap_or(last).to_owned())
    }

    /// Whether the note's H1 (`None` = absent) is this stem.
    pub fn matches(&self, h1: Option<&str>) -> bool {
        // H1 optional (seam): no H1 never mismatches
        h1.is_none_or(|h| h == self.0)
    }

    /// The stem text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_today_s_stem() {
        assert_eq!(
            StemTitle::from_typed("Button Group").as_str(),
            "button-group"
        );
        assert_eq!(StemTitle::from_typed("  ").as_str(), "untitled");
        assert_eq!(StemTitle::from_typed(&"a".repeat(300)).as_str().len(), 252);
    }

    #[test]
    fn parses_and_matches() {
        let s = StemTitle::parse("Snippets/sub/Button.md");
        assert_eq!(s.as_str(), "Button");
        assert!(s.matches(None) && s.matches(Some("Button")) && !s.matches(Some("button")));
    }
}
