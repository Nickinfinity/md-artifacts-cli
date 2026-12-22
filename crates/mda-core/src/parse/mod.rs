//! Text helpers shared by every parser: frontmatter lines, JS string semantics, `<VK-…>` detection.

pub(crate) mod fm_lines;
pub mod text;
pub mod tokens;

pub use text::decode;
