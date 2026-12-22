//! Building the node tree from the scanned tokens.

use super::super::loops::{block_mode, match_markers};
use super::super::scan::{Kind, Tok};
use super::{DirectiveNode, EachNode, JoinNode, PathNode, RenderContext, TextNode, TokenNode};
use crate::error::LimitExceeded;

type Nodes<'a> = Vec<Box<dyn DirectiveNode + 'a>>;

/// Match the markers, build the tree and evaluate it into `cx`. Markers are paired over the whole
/// token list first, so the tree's depth is at most one level per pair (<= `MAX_LOOP_DEPTH`).
pub(in crate::render) fn run<'a>(
    toks: &'a [Tok<'a>],
    cx: &mut RenderContext<'a, '_>,
) -> Result<(), LimitExceeded> {
    let partner = match_markers(toks, &mut cx.warnings)?;
    let mut nodes = build(cx.code, toks, &partner, 0, toks.len());
    nodes.push(Box::new(TextNode { to: cx.code.len() }));
    let mut scopes = Vec::new();
    for n in &nodes {
        n.eval(cx, &mut scopes)?;
    }
    Ok(())
}

/// The nodes of tokens `from..to`; a paired `each` swallows its body up to its `end`.
fn build<'a>(
    code: &'a str,
    toks: &'a [Tok<'a>],
    partner: &[Option<usize>],
    from: usize,
    to: usize,
) -> Nodes<'a> {
    let mut out: Nodes<'a> = Vec::new();
    let mut i = from;
    while let Some(t) = toks.get(i).filter(|_| i < to) {
        let end = partner
            .get(i)
            .copied()
            .flatten()
            .and_then(|e| toks.get(e).map(|x| (e, x)));
        match (&t.kind, end) {
            (Kind::Each { path, sep }, Some((e, end))) => {
                out.push(Box::new(EachNode {
                    each: t,
                    end,
                    path,
                    sep: sep.as_deref(),
                    span: block_mode(code, t, end),
                    body: build(code, toks, partner, i + 1, e),
                }));
                i = e + 1;
                continue;
            }
            (Kind::Join { path, sep }, _) => out.push(Box::new(JoinNode {
                tok: t,
                path,
                sep: sep.as_deref(),
            })),
            (Kind::Var { path, .. }, _) if path.contains('.') => {
                out.push(Box::new(PathNode { tok: t }));
            }
            // Plain tokens, and a marker that failed to pair, which stays as written.
            _ => out.push(Box::new(TokenNode { tok: t })),
        }
        i += 1;
    }
    out
}
