//! How the rewriter treats a kind's files (W11, D-153): the pre-refusal and the title check.

use mda_core::document::DocumentParser;
use mda_core::leetcode::{Discriminator, discriminator};
use mda_core::model::ParsedArtifact;

use crate::artifact::refuse_no_payload;
use crate::{OpError, error};

/// What the rewriter asks before and after an edit. Pattern: Strategy (per format).
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_ops::services::artifact::RewritePolicy) {}
/// ```
pub trait RewritePolicy: Sync {
    /// Refuse a file the edit must not touch (generic: no payload; LeetCode: not an exercise).
    fn pre_refuse(&self, parsed: &ParsedArtifact, content: &str, path: &str)
    -> Result<(), OpError>;

    /// Whether the H1 = file stem rule applies to the result.
    fn check_title(&self) -> bool;

    /// The H1 of patched bytes (generic: the document head; LeetCode: its own parser, whose
    /// head is not read by the generic parser).
    fn h1_of(&self, text: &str, path: &str) -> Option<String>;
}

/// The policy of every generic kind. Pattern: Strategy (concrete).
///
/// # Examples
///
/// ```
/// let _ = mda_ops::services::artifact::GenericRewrite;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct GenericRewrite;

/// The policy of LeetCode files. Pattern: Strategy (concrete).
///
/// # Examples
///
/// ```
/// let _ = mda_ops::services::artifact::LeetCodeRewrite;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct LeetCodeRewrite;

/// The one [`GenericRewrite`]. Pattern: Flyweight.
///
/// # Examples
///
/// ```
/// let _ = &mda_ops::services::artifact::GENERIC_REWRITE;
/// ```
pub static GENERIC_REWRITE: GenericRewrite = GenericRewrite;

/// The one [`LeetCodeRewrite`]. Pattern: Flyweight.
///
/// # Examples
///
/// ```
/// let _ = &mda_ops::services::artifact::LEETCODE_REWRITE;
/// ```
pub static LEETCODE_REWRITE: LeetCodeRewrite = LeetCodeRewrite;

impl RewritePolicy for GenericRewrite {
    fn pre_refuse(
        &self,
        parsed: &ParsedArtifact,
        content: &str,
        path: &str,
    ) -> Result<(), OpError> {
        refuse_no_payload(parsed, content, path)
    }

    fn check_title(&self) -> bool {
        true
    }

    fn h1_of(&self, text: &str, path: &str) -> Option<String> {
        DocumentParser::new().parse(text, path).frontmatter.title
    }
}

impl RewritePolicy for LeetCodeRewrite {
    fn pre_refuse(&self, _: &ParsedArtifact, content: &str, path: &str) -> Result<(), OpError> {
        // Same refusal `leetcode_put` / `leetcode_outcome` raise today.
        if discriminator(content) != Discriminator::Exact {
            return Err(OpError::new(error::LEETCODE_NOT_EXERCISE).with("path", path));
        }
        Ok(())
    }

    fn check_title(&self) -> bool {
        true
    }

    fn h1_of(&self, text: &str, _: &str) -> Option<String> {
        Some(mda_core::leetcode::parse(text).title)
    }
}
