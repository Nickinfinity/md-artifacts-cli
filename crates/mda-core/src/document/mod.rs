//! The document pipeline (W7): the domain [`Document`], its [`mapper::DocumentMapper`] to and from
//! the wire models, the [`parser::DocumentParser`], the [`writer::DocumentWriter`] with its mandatory
//! [`guard::RoundTripGuard`], the [`patcher::Patcher`] and the [`visitor::DocumentVisitor`].

pub mod builder;
pub mod error;
pub mod guard;
pub(crate) mod head;
pub mod mapper;
pub mod parser;
pub mod patcher;
pub mod visitor;
pub mod writer;

use crate::model::{Frontmatter, Layout, ModelBlock};
use crate::registry::ArtifactType;

pub use builder::DocumentBuilder;
pub use error::SerializeError;
pub use guard::RoundTripGuard;
pub use mapper::DocumentMapper;
pub use parser::DocumentParser;
pub use patcher::{CodeTarget, FmField, PatchError, Patcher};
pub use visitor::DocumentVisitor;
pub use writer::DocumentWriter;

/// One artifact note as the domain sees it: its type, title, description, other properties, blocks
/// and layout, each with one home. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// use mda_core::{document::Document, model::{Frontmatter, Layout}, registry::ArtifactType};
/// let d = Document {
///     artifact_type: ArtifactType::Snippet,
///     title: None,
///     description: None,
///     props: Frontmatter::new(ArtifactType::Snippet),
///     blocks: vec![],
///     layout: Layout::default(),
/// };
/// assert!(d.title.is_none());
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    /// The artifact type.
    pub artifact_type: ArtifactType,
    /// The title (`None` when absent or empty).
    pub title: Option<String>,
    /// The description (`None` when absent or empty).
    pub description: Option<String>,
    /// Every other property; its `title`, `description` and `language` are always `None`.
    pub props: Frontmatter,
    /// The blocks (one for a single-block note).
    pub blocks: Vec<ModelBlock>,
    /// The payload layout.
    pub layout: Layout,
}
