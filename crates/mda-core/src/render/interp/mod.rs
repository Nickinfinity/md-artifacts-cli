//! The directive interpreter (W9): the template as a tree of [`DirectiveNode`]s evaluated over one
//! [`RenderContext`]. One pass: inserted text is never scanned again.

mod build;
mod context;
mod node;

pub(in crate::render) use build::run;
pub(in crate::render) use context::RenderContext;
pub(in crate::render) use node::{
    DirectiveNode, EachNode, JoinNode, PathNode, TextNode, TokenNode,
};
