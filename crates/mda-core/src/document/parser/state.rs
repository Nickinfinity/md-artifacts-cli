//! The parser's states (W7): [`ScanState`] and the payload mode [`PayloadScan`].

/// Where the parser is in a note. Pattern: State (the steps of the parse Template Method).
///
/// # Examples
///
/// ```
/// use mda_core::document::parser::state::{PayloadScan, ScanState};
/// assert_ne!(ScanState::Payload(PayloadScan::Fence(3)), ScanState::Done);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanState {
    /// The frontmatter block.
    Frontmatter,
    /// The H1 title line.
    Title,
    /// The description lines after the title.
    Description,
    /// The payload, in one of its modes.
    Payload(PayloadScan),
    /// The file-level defaults fence.
    Defaults,
    /// Finished.
    Done,
}

/// How the payload is carried. Pattern: Value Object (the `Payload` state's mode).
///
/// # Examples
///
/// ```
/// use mda_core::document::parser::state::PayloadScan;
/// assert_eq!(PayloadScan::Fence(3), PayloadScan::Fence(3));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PayloadScan {
    /// Inside a code fence opened by this many backticks.
    Fence(usize),
    /// Flag regions.
    Flags,
    /// An index member list.
    Index,
}
