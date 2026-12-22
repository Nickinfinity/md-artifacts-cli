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
    /// Derive a stem from a typed title (D-93): trim, then every run of Unicode white space becomes
    /// one `_`; nothing else changes (case kept, no slugging). Length and the other rules are
    /// `STEM_RULES`' to refuse; a title is never truncated.
    pub fn from_typed(typed: &str) -> Self {
        let words: Vec<&str> = typed
            .split(char::is_whitespace)
            .filter(|w| !w.is_empty())
            .collect();
        Self(words.join("_"))
    }

    /// The stem of a vault path: its last segment minus `.md`.
    pub fn parse(path: &str) -> Self {
        let last = path.rsplit(['/', '\\']).next().unwrap_or(path);
        Self(last.strip_suffix(".md").unwrap_or(last).to_owned())
    }

    /// Whether the note's H1 (`None` = absent) is this stem; an H1 is mandatory, so none never matches.
    pub fn matches(&self, h1: Option<&str>) -> bool {
        h1 == Some(self.0.as_str())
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
    fn typed_title_changes_only_white_space() {
        assert_eq!(StemTitle::from_typed("  ").as_str(), "");
        assert_eq!(
            StemTitle::from_typed("Caf\u{e9}\u{3000}\tTips!").as_str(),
            "Caf\u{e9}_Tips!"
        );
        assert_eq!(StemTitle::from_typed(&"a".repeat(300)).as_str().len(), 300);
    }

    #[test]
    fn typed_title_is_trimmed_and_spaces_become_underscores() {
        assert_eq!(
            StemTitle::from_typed(" Button  Group ").as_str(),
            "Button_Group"
        );
    }

    #[test]
    fn parses_and_matches() {
        let s = StemTitle::parse("Snippets/sub/Button.md");
        assert_eq!(s.as_str(), "Button");
        assert!(!s.matches(None) && s.matches(Some("Button")) && !s.matches(Some("button")));
    }
}
