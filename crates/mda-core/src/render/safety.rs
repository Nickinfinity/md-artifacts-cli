//! Terminal safety of rendered text: which controls a terminal would act on.

/// The terminal-safety rule as a class. Pattern: Specification (is this text safe to print).
///
/// # Examples
///
/// ```
/// let _ = mda_core::render::TerminalSafety::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct TerminalSafety;

impl TerminalSafety {
    /// The (stateless) rule.
    pub const fn new() -> Self {
        Self
    }

    /// True when `s` holds a terminal control: any `char::is_control` (C0, DEL, C1) except TAB, LF
    /// and a CR directly followed by LF (CRLF vault files keep their `\r`; a bare CR rewrites the line).
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_core::render::TerminalSafety;
    /// let t = TerminalSafety::new();
    /// assert!(t.contains_control("a\u{9b}31m") && t.contains_control("a\rb"));
    /// assert!(!t.contains_control("a\r\nb\t"));
    /// ```
    pub fn contains_control(&self, s: &str) -> bool {
        let mut it = s.chars().peekable();
        while let Some(c) = it.next() {
            if c.is_control() && c != '\t' && c != '\n' && !(c == '\r' && it.peek() == Some(&'\n'))
            {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn del_is_a_control() {
        let t = TerminalSafety::new();
        assert!(t.contains_control("\u{7f}") && t.contains_control("a\u{7f}\r"));
    }
}
