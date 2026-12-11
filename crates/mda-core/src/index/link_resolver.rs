//! Link scanning, resolution and rewriting: the one owner for the index scan and the rename rewrite.

use super::wiki_link::{
    LinkForm, LinkPlan, LinkStep, Member, MemberScan, RelPathError, RewriteError, WikiLink,
};
use crate::names::INDEX_CALLOUT;
use crate::parse::text::{compile, js_trim, js_trim_end};
use regex::Regex;
use std::ops::Range;
use std::sync::LazyLock;

/// Wikilink `[[t]]` (group 1) or markdown link `[d](t)` (groups 2, 3); targets exclude
/// brackets/parens/newlines so the scan stays linear (spec §8.2). The `!` embed/image guard is done
/// by hand: `regex` has no lookbehind.
static LINK_RE: LazyLock<Regex> =
    LazyLock::new(|| compile(r"\[\[([^\[\]\n]+)\]\]|\[([^\[\]\n]*)\]\(([^()\n]+)\)"));

/// Scans, resolves and rewrites links. Pattern: Service (stateless).
///
/// # Examples
///
/// ```
/// let _ = mda_core::index::LinkResolver::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct LinkResolver;

impl LinkResolver {
    /// A resolver (stateless).
    pub const fn new() -> Self {
        Self
    }

    /// Every link in `body`, in document order (embeds skipped). `span` is the target's byte range;
    /// for a wikilink it excludes anchor and alias.
    ///
    /// # Examples
    ///
    /// ```
    /// let l = mda_core::index::LinkResolver::new().scan("[[a#h|d]]");
    /// assert_eq!(l[0].target, "a");
    /// ```
    pub fn scan(&self, body: &str) -> Vec<WikiLink> {
        scan_links(body, false)
    }

    /// The links of the first `> [!example] Index:` callout (the header line, then every line
    /// starting with `>`), embeds included as [`LinkForm::Embed`]; links elsewhere are prose. Spans
    /// and lines are relative to `body`; a `\r` before `\n` is not part of a line.
    ///
    /// # Examples
    ///
    /// ```
    /// let s = mda_core::index::LinkResolver::new()
    ///     .members("[[prose]]\n> [!example] Index:\n> - [[a|A]]\n> - ![[e]]\n\n> - [[after]]");
    /// let t: Vec<_> = s.members.iter().map(|m| m.link.target.as_str()).collect();
    /// assert_eq!((t, s.callouts), (vec!["a", "e"], 1));
    /// ```
    pub fn members(&self, body: &str) -> MemberScan {
        let mut scan = MemberScan::default();
        let mut inside = false;
        let mut at = 0;
        for raw in body.split_inclusive('\n') {
            let start = at;
            at += raw.len();
            let line = raw.trim_end_matches('\n').trim_end_matches('\r');
            if line.trim_end() == INDEX_CALLOUT {
                scan.callouts += 1;
                inside = scan.callouts == 1;
                continue;
            }
            inside &= line.starts_with('>');
            if !inside {
                continue;
            }
            let span = start..start + line.len();
            for mut link in scan_links(line, true) {
                link.span = link.span.start + start..link.span.end + start;
                scan.members.push(Member {
                    link,
                    line: span.clone(),
                });
            }
        }
        scan
    }

    /// The link plan of an index's members (its callout, [`Self::members`]); a step keeps its
    /// form, so a client skips the non-wikilink ones (`index.link_form`).
    ///
    /// # Examples
    ///
    /// ```
    /// let p = mda_core::index::LinkResolver::new().plan_members("[[x]]\n> [!example] Index:\n> - [[a]]");
    /// assert_eq!(p.steps.len(), 1);
    /// ```
    pub fn plan_members(&self, body: &str) -> LinkPlan {
        self.plan_links(self.members(body).members.into_iter().map(|m| m.link))
    }
}

/// Every link in `body`, in document order; embeds become [`LinkForm::Embed`] when `embeds`, else
/// they are skipped.
fn scan_links(body: &str, embeds: bool) -> Vec<WikiLink> {
    {
        let mut out = Vec::new();
        let mut at = 0;
        while let Some(c) = LINK_RE.captures_at(body, at) {
            let Some(m) = c.get(0) else { break };
            // JS `(?<!!)`: skip an embed/image but rescan from the next char, so `![T]([[x]])` keeps `[[x]]`.
            let embed = m.start() > 0 && body.as_bytes().get(m.start() - 1) == Some(&b'!');
            if embed && !embeds {
                at = m.start() + 1;
                continue;
            }
            at = m.end();
            let (g, form) = match (c.get(1), c.get(3)) {
                (Some(w), _) => (w, wiki_form(w.as_str(), embed)),
                (None, Some(l)) => (l, LinkForm::Markdown),
                _ => continue,
            };
            let s = g.as_str();
            let (cut, display) = match form {
                LinkForm::Markdown => (s, c.get(2).map(|d| d.as_str().to_owned())),
                _ => (
                    strip_wiki_raw(s),
                    s.split_once('|').map(|(_, d)| js_trim(d).to_owned()),
                ),
            };
            let lead = js_trim_end(cut).len() - js_trim(cut).len();
            let start = g.start() + lead;
            out.push(WikiLink {
                target: js_trim(cut).to_owned(),
                display,
                form,
                span: start..start + js_trim(cut).len(),
            });
        }
        out
    }
}

/// A wikilink's form from its raw inner text (`#^` block, `#` heading, `!` embed first).
fn wiki_form(inner: &str, embed: bool) -> LinkForm {
    let target = inner.split('|').next().unwrap_or("");
    match target.split_once('#') {
        _ if embed => LinkForm::Embed,
        Some((_, h)) if h.starts_with('^') => LinkForm::Block,
        Some(_) => LinkForm::Heading,
        None => LinkForm::Wiki,
    }
}

impl LinkResolver {
    /// The normalised `.md` path a raw link target names: `safe_rel_path`, then `.md` appended
    /// unless already there (ASCII case-insensitive).
    ///
    /// # Examples
    ///
    /// ```
    /// assert_eq!(mda_core::index::LinkResolver::new().resolve("a").unwrap(), "a.md");
    /// ```
    pub fn resolve(&self, raw: &str) -> Result<String, RelPathError> {
        let mut p = self.safe_rel_path(raw)?;
        if strip_md(&p).len() == p.len() {
            p.push_str(".md");
        }
        Ok(p)
    }

    /// Validate and normalise a vault-authored relative path (reject, never sanitise).
    ///
    /// # Examples
    ///
    /// ```
    /// let r = mda_core::index::LinkResolver::new();
    /// assert_eq!(r.safe_rel_path("a//b").unwrap(), "a/b");
    /// ```
    pub fn safe_rel_path(&self, raw: &str) -> Result<String, RelPathError> {
        // Order is the contract (R-20). ponytail: no decoding or Unicode folding; the containment
        // re-check at the read/write decides.
        if raw.is_empty() {
            return Err(RelPathError::Empty);
        }
        // C0 and C1 controls, as TS CONTROL_CHAR_RE.
        if raw
            .chars()
            .any(|c| matches!(c, '\u{0}'..='\u{1f}' | '\u{7f}'..='\u{9f}'))
        {
            return Err(RelPathError::ControlChar);
        }
        if raw.contains(':') {
            return Err(RelPathError::DriveOrScheme);
        }
        if raw.contains('\\') {
            return Err(RelPathError::Backslash);
        }
        if raw.starts_with('/') {
            return Err(RelPathError::Absolute);
        }
        let segs: Vec<&str> = raw
            .split('/')
            .filter(|s| !s.is_empty() && *s != ".")
            .collect();
        if segs.contains(&"..") {
            return Err(RelPathError::ParentSegment);
        }
        if segs.is_empty() {
            return Err(RelPathError::Empty);
        }
        Ok(segs.join("/"))
    }

    /// The link plan of an index body: each target resolved, or rejected with its code.
    ///
    /// # Examples
    ///
    /// ```
    /// let p = mda_core::index::LinkResolver::new().plan("[[a]]");
    /// assert_eq!(p.steps[0].rel_path, "a.md");
    /// ```
    pub fn plan(&self, body: &str) -> LinkPlan {
        self.plan_links(self.scan(body))
    }

    /// Resolve each link into a step, or reject it with its code.
    fn plan_links(&self, links: impl IntoIterator<Item = WikiLink>) -> LinkPlan {
        let mut plan = LinkPlan::default();
        for WikiLink {
            target: raw, form, ..
        } in links
        {
            match self.resolve(&raw) {
                Ok(rel_path) => {
                    let rel_dir = rel_dir_of(&rel_path).to_owned();
                    plan.steps.push(LinkStep {
                        raw,
                        rel_path,
                        rel_dir,
                        form,
                    });
                }
                Err(e) => plan.rejected.push((raw, e)),
            }
        }
        plan
    }

    /// `body` with every link resolving to `from` pointing at `to` (both relative to the index's
    /// directory); only the target text changes (spec §14.3).
    ///
    /// # Examples
    ///
    /// ```
    /// let r = mda_core::index::LinkResolver::new();
    /// assert_eq!(r.rewrite("[[a]]", "a.md", "b.md").unwrap(), "[[b]]");
    /// ```
    pub fn rewrite(&self, body: &str, from: &str, to: &str) -> Result<String, RewriteError> {
        // (span, replacement) per matched link; `want` is the resolved path list the guard expects.
        let mut hits: Vec<(Range<usize>, String)> = Vec::new();
        let (mut want, mut rejected) = (Vec::new(), Vec::new());
        // The new path must be its own normal form, so the guard can compare it exactly.
        let to_ok = self.resolve(to).is_ok_and(|p| p == to);
        let mut bad_target = false;
        for WikiLink {
            target: raw, span, ..
        } in self.scan(body)
        {
            let Ok(rel) = self.resolve(&raw) else {
                rejected.push(raw);
                continue;
            };
            if !rel.eq_ignore_ascii_case(from) {
                want.push(rel);
                continue;
            }
            bad_target |= !to_ok || to.contains(['#', '|', '[', ']', '(', ')']);
            let stem = strip_md(to);
            let had_md = self
                .safe_rel_path(&raw)
                .is_ok_and(|p| strip_md(&p).len() != p.len());
            let new = if had_md {
                format!("{stem}.md")
            } else {
                stem.to_owned()
            };
            want.push(to.to_owned());
            hits.push((span, new));
        }
        if hits.is_empty() {
            return Ok(body.to_owned());
        }
        if bad_target {
            return Err(RewriteError::Unlinkable);
        }
        // One pass, gap by gap: linear however many links match.
        let mut out = String::with_capacity(body.len() + hits.len() * to.len());
        let mut at = 0;
        for (span, new) in &hits {
            out.push_str(body.get(at..span.start).ok_or(RewriteError::Unlinkable)?);
            out.push_str(new);
            at = span.end;
        }
        out.push_str(body.get(at..).ok_or(RewriteError::Unlinkable)?);
        // Guard: the rewritten body must plan exactly the old links with the matched ones swapped.
        let plan = self.plan(&out);
        let got: Vec<&String> = plan.steps.iter().map(|s| &s.rel_path).collect();
        let rej: Vec<&String> = plan.rejected.iter().map(|(r, _)| r).collect();
        if got.iter().copied().eq(want.iter()) && rej.iter().copied().eq(rejected.iter()) {
            Ok(out)
        } else {
            Err(RewriteError::Unlinkable)
        }
    }
}

/// `p` without a trailing `.md` (ASCII case-insensitive).
fn strip_md(p: &str) -> &str {
    match p
        .len()
        .checked_sub(3)
        .and_then(|i| p.get(i..).map(|e| (i, e)))
    {
        Some((i, e)) if e.eq_ignore_ascii_case(".md") => p.get(..i).unwrap_or(p),
        _ => p,
    }
}

/// Text before the last `/`, `""` when none.
fn rel_dir_of(rel: &str) -> &str {
    rel.rsplit_once('/').map_or("", |(d, _)| d)
}

/// A wikilink's target text, untrimmed: cut at the first `|`, then at the first `#` before it.
fn strip_wiki_raw(raw: &str) -> &str {
    let no_alias = raw.split('|').next().unwrap_or("");
    no_alias.split('#').next().unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(body: &str) -> WikiLink {
        let mut v = LinkResolver::new().scan(body);
        assert_eq!(v.len(), 1, "{body}");
        v.remove(0)
    }

    #[test]
    fn plain_wikilink() {
        let l = one("x [[a]] y");
        assert_eq!(
            (l.target.as_str(), l.display, l.form),
            ("a", None, LinkForm::Wiki)
        );
        assert_eq!(l.span, 4..5);
    }

    #[test]
    fn anchor_and_alias() {
        let l = one("[[a#h|d]]");
        assert_eq!(l.target, "a");
        assert_eq!(l.display.as_deref(), Some("d"));
        assert_eq!(l.form, LinkForm::Heading);
        assert_eq!(l.span, 2..3);
        assert_eq!(one("[[a#^b]]").form, LinkForm::Block);
    }

    #[test]
    fn embed_not_scanned() {
        assert!(LinkResolver::new().scan("![[x]]").is_empty());
        assert!(LinkResolver::new().scan("![i](x.png)").is_empty());
    }

    #[test]
    fn markdown_link() {
        let l = one("[d](sub/a.md)");
        assert_eq!(l.target, "sub/a.md");
        assert_eq!(l.display.as_deref(), Some("d"));
        assert_eq!(l.form, LinkForm::Markdown);
        assert_eq!(l.span, 4..12);
    }
}
