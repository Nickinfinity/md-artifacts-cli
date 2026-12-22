//! The directive nodes.

use super::super::Warning;
use super::super::loops::{BlockSpan, JoinShape, join_values, warn};
use super::super::resolve::{Item, Resolved, Scope};
use super::super::scan::{Kind, Tok};
use super::RenderContext;
use crate::error::{
    LimitExceeded, RENDER_EACH_NOT_LIST, RENDER_JOIN_EMPTY, RENDER_JOIN_RECORD, RENDER_UNKNOWN_VAR,
};
use crate::vks::VksList;

/// One node of the template tree. Pattern: Interpreter (expression, Composite).
pub(in crate::render) trait DirectiveNode {
    /// Append this node's output to the context, spending its budget. The node's own text gap
    /// (from the context cursor to the node) is emitted first.
    fn eval<'s, 'v>(
        &'s self,
        cx: &mut RenderContext<'_, 'v>,
        scopes: &mut Vec<Scope<'s, 'v>>,
    ) -> Result<(), LimitExceeded>;
}

/// The literal template text after the last node, up to `to`. Pattern: Interpreter (terminal
/// expression).
pub(in crate::render) struct TextNode {
    pub(in crate::render) to: usize,
}

impl DirectiveNode for TextNode {
    fn eval<'s, 'v>(
        &'s self,
        cx: &mut RenderContext<'_, 'v>,
        _scopes: &mut Vec<Scope<'s, 'v>>,
    ) -> Result<(), LimitExceeded> {
        cx.gap(self.to)
    }
}

/// Resolve one `Var` token (plain or dotted) and push it, or push it as written with a warning.
fn emit_var<'s, 'v>(
    tok: &Tok<'_>,
    cx: &mut RenderContext<'_, 'v>,
    scopes: &[Scope<'s, 'v>],
) -> Result<(), LimitExceeded> {
    cx.gap(tok.start)?;
    cx.budget.step()?;
    let literal = cx.slice(tok.start, tok.end);
    match &tok.kind {
        Kind::Var { path, .. } => match cx.table.resolve(scopes, path) {
            Resolved::Text(s) => cx.budget.push(s)?,
            Resolved::Literal(wcode) => {
                let key = if path.contains('.') { "path" } else { "name" };
                cx.warnings
                    .add(Warning::new(wcode, tok.line).with(key, format!("VK-{path}")));
                cx.budget.push(literal)?;
            }
        },
        // A marker that reaches here failed to pair or to loop; it stays as written.
        _ => cx.budget.push(literal)?,
    }
    cx.pos = tok.end;
    Ok(())
}

/// A plain `<VK-x>` token (or a marker that failed to pair). Pattern: Interpreter (terminal
/// expression).
pub(in crate::render) struct TokenNode<'a> {
    pub(in crate::render) tok: &'a Tok<'a>,
}

impl DirectiveNode for TokenNode<'_> {
    fn eval<'s, 'v>(
        &'s self,
        cx: &mut RenderContext<'_, 'v>,
        scopes: &mut Vec<Scope<'s, 'v>>,
    ) -> Result<(), LimitExceeded> {
        emit_var(self.tok, cx, scopes)
    }
}

/// A dotted-path token. Pattern: Interpreter (terminal expression).
pub(in crate::render) struct PathNode<'a> {
    pub(in crate::render) tok: &'a Tok<'a>,
}

impl DirectiveNode for PathNode<'_> {
    fn eval<'s, 'v>(
        &'s self,
        cx: &mut RenderContext<'_, 'v>,
        scopes: &mut Vec<Scope<'s, 'v>>,
    ) -> Result<(), LimitExceeded> {
        emit_var(self.tok, cx, scopes)
    }
}

/// A `join` directive. Pattern: Interpreter (terminal expression).
pub(in crate::render) struct JoinNode<'a> {
    pub(in crate::render) tok: &'a Tok<'a>,
    pub(in crate::render) path: &'a str,
    pub(in crate::render) sep: Option<&'a str>,
}

impl DirectiveNode for JoinNode<'_> {
    fn eval<'s, 'v>(
        &'s self,
        cx: &mut RenderContext<'_, 'v>,
        scopes: &mut Vec<Scope<'s, 'v>>,
    ) -> Result<(), LimitExceeded> {
        cx.gap(self.tok.start)?;
        cx.budget.step()?;
        let mut found = Vec::new();
        let failure = match cx.table.locate(scopes, self.path) {
            None => Some(RENDER_UNKNOWN_VAR),
            Some((item, segs, _)) => match join_values(item, &segs, &mut cx.budget, &mut found)? {
                JoinShape::Record => Some(RENDER_JOIN_RECORD),
                JoinShape::Strings if found.is_empty() => Some(RENDER_JOIN_EMPTY),
                JoinShape::Strings => None,
            },
        };
        if let Some(code) = failure {
            warn(&mut cx.warnings, code, self.tok, self.path);
            let literal = cx.slice(self.tok.start, self.tok.end);
            cx.budget.push(literal)?;
        } else {
            for (k, s) in found.iter().enumerate() {
                if k > 0 {
                    cx.budget.push(self.sep.unwrap_or(", "))?;
                }
                cx.budget.push(s)?;
            }
        }
        cx.pos = self.tok.end;
        Ok(())
    }
}

/// An `each` ... `end` loop. Pattern: Interpreter (non-terminal expression, Composite).
pub(in crate::render) struct EachNode<'a> {
    pub(in crate::render) each: &'a Tok<'a>,
    pub(in crate::render) end: &'a Tok<'a>,
    pub(in crate::render) path: &'a str,
    pub(in crate::render) sep: Option<&'a str>,
    pub(in crate::render) span: Option<BlockSpan<'a>>,
    pub(in crate::render) body: Vec<Box<dyn DirectiveNode + 'a>>,
}

impl<'a> EachNode<'a> {
    /// The list this loop iterates, or `None` (markers stay literal, warning added).
    fn list<'s, 'v>(
        &self,
        cx: &mut RenderContext<'_, 'v>,
        scopes: &[Scope<'s, 'v>],
    ) -> Option<&'v VksList> {
        let code = match cx.table.node(scopes, self.path) {
            Ok((Item::List(l), _)) => return Some(l),
            Ok(_) => RENDER_EACH_NOT_LIST,
            Err(c) => c,
        };
        warn(&mut cx.warnings, code, self.each, self.path);
        None
    }

    /// The body nodes, then the text up to `to`.
    fn body<'s, 'v>(
        &'s self,
        cx: &mut RenderContext<'_, 'v>,
        scopes: &mut Vec<Scope<'s, 'v>>,
        to: usize,
    ) -> Result<(), LimitExceeded> {
        for n in &self.body {
            n.eval(cx, scopes)?;
        }
        cx.gap(to)?;
        cx.pos = to;
        Ok(())
    }

    /// The loop could not run: both markers stay as written, the body is plain text.
    fn literal<'s, 'v>(
        &'s self,
        cx: &mut RenderContext<'_, 'v>,
        scopes: &mut Vec<Scope<'s, 'v>>,
    ) -> Result<(), LimitExceeded> {
        emit_var(self.each, cx, scopes)?;
        self.body(cx, scopes, self.end.start)?;
        emit_var(self.end, cx, scopes)
    }
}

impl DirectiveNode for EachNode<'_> {
    fn eval<'s, 'v>(
        &'s self,
        cx: &mut RenderContext<'_, 'v>,
        scopes: &mut Vec<Scope<'s, 'v>>,
    ) -> Result<(), LimitExceeded> {
        let Some(list) = self.list(cx, scopes) else {
            return self.literal(cx, scopes);
        };
        cx.gap(self.span.map_or(self.each.start, |s| s.cut_from))?;
        cx.budget.step()?;
        let (from, to, nl) = match self.span {
            Some(s) => (s.body_from, s.body_to, s.nl),
            None => (self.each.end, self.end.start, ""),
        };
        let sep = self.sep.unwrap_or("");
        let n = Item::list_len(list);
        for k in 0..n {
            cx.budget.iteration()?;
            if k > 0 {
                cx.budget.push(sep)?;
                cx.budget.push(nl)?;
            }
            let Some(item) = Item::list_item(list, k) else {
                break;
            };
            scopes.push((self.path.split('.').collect(), item));
            cx.pos = from;
            let r = self.body(cx, scopes, to);
            scopes.pop();
            r?;
        }
        if n > 0 {
            cx.budget.push(nl)?;
        }
        cx.pos = self.span.map_or(self.end.end, |s| s.after);
        Ok(())
    }
}
