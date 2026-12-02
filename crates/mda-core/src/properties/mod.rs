//! Property schemas (W6): which frontmatter keys a kind carries, in which order, with which shape,
//! and how each key binds to its wire field. The one owner of frontmatter key reads, order and
//! emission (plan §4.4).

pub mod agents;
pub mod command;
pub mod composite;
pub mod key;
pub mod leetcode;
pub mod none;
pub mod shared;
pub mod template;
pub mod union;

#[cfg(test)]
mod tests;

pub use agents::AIAgentsInsProperties;
pub use command::CommandProperties;
pub use composite::CompositeSchema;
pub use key::{PropValue, PropertyKey, ValueShape};
pub use leetcode::LeetCodeProperties;
pub use none::NoOwnProperties;
pub use shared::SharedProperties;
pub use template::TemplateProperties;
pub use union::UnionProperties;

/// A kind's frontmatter keys. Pattern: Strategy (one schema per kind; parse, emit, patch and the
/// catalog ask it instead of holding key lists).
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_core::properties::PropertySchema) {}
/// ```
pub trait PropertySchema: Sync {
    /// Every key in emit order.
    fn keys(&self) -> Vec<&'static PropertyKey>;

    /// The key whose disk name is `disk` (exact case), if this schema has it.
    fn find(&self, disk: &str) -> Option<&'static PropertyKey> {
        self.keys().into_iter().find(|k| k.disk == disk)
    }

    /// The keys a patch ranks against when it inserts an absent key (D-64).
    fn rank(&self) -> Vec<&'static PropertyKey> {
        self.keys()
    }
}
