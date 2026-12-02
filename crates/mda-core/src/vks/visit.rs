//! [`VarValueVisitor`] (W7, T7.5): one walk over a vks value for emit, limits and search text.
//!
//! Reader-side limits (body bytes, line scan, YAML descent) stay in `yaml.rs`: they bound the
//! work of parsing text, which no value tree exists for yet. [`LimitVisitor`] is the emit / check
//! side only: it bounds a tree a client (or the parser) already built.

use std::collections::HashSet;
use std::convert::Infallible;

use super::control::is_control;
use super::yaml::check_key;
use super::{
    MAX_DEPTH, MAX_LIST_ITEMS, MAX_MAP_KEYS, MAX_NODES, VksList, VksRecord, VksValue, limit_error,
};
use crate::error::{Limit, VKS_CONTROL_CHAR, VKS_DUPLICATE_KEY, VarsError};

/// Visits a vks value tree. Pattern: Visitor (concrete visitors: `EmitVisitor`, [`LimitVisitor`],
/// [`SearchTextVisitor`]). `'v` is the borrow of the walked tree, so a visitor may keep references.
///
/// # Examples
///
/// ```
/// fn _takes<'v, V: mda_core::vks::visit::VarValueVisitor<'v>>(_: &mut V) {}
/// ```
pub trait VarValueVisitor<'v> {
    /// Why a visit stops.
    type Error;
    /// A scalar leaf (`key` is `None` for a list item).
    fn scalar(&mut self, key: Option<&'v str>, s: &'v str, depth: usize)
    -> Result<(), Self::Error>;
    /// Entering a list under `key`.
    fn enter_list(&mut self, key: &'v str, l: &'v VksList, depth: usize)
    -> Result<(), Self::Error>;
    /// Entering a record (`key` is `None` for a list item).
    fn enter_record(
        &mut self,
        key: Option<&'v str>,
        r: &'v VksRecord,
        depth: usize,
    ) -> Result<(), Self::Error>;
    /// Leaving the list or record last entered.
    fn leave(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
}

/// Walk `v` (named `key`, at `depth`) with `vis`: a record's fields and a list's items are
/// visited at `depth + 1` (a list's record item at `depth + 1`, its fields at `depth + 2`).
///
/// # Examples
///
/// ```
/// use mda_core::vks::{VksValue, visit::{accept, SearchTextVisitor}};
/// let mut v = SearchTextVisitor::default();
/// let x = VksValue::Str("x".into());
/// let Ok(()) = accept("k", &x, 1, &mut v);
/// assert_eq!(v.out, ["x"]);
/// ```
pub fn accept<'v, V: VarValueVisitor<'v>>(
    key: &'v str,
    v: &'v VksValue,
    depth: usize,
    vis: &mut V,
) -> Result<(), V::Error> {
    match v {
        VksValue::Str(s) => vis.scalar(Some(key), s, depth),
        VksValue::List(l) => {
            vis.enter_list(key, l, depth)?;
            match l {
                VksList::Strings(items) => items
                    .iter()
                    .try_for_each(|i| vis.scalar(None, i, depth + 1))?,
                VksList::Records(recs) => recs.iter().try_for_each(|r| {
                    vis.enter_record(None, r, depth + 1)?;
                    fields(r, depth + 2, vis)?;
                    vis.leave()
                })?,
            }
            vis.leave()
        }
        VksValue::Record(r) => {
            vis.enter_record(Some(key), r, depth)?;
            fields(r, depth + 1, vis)?;
            vis.leave()
        }
    }
}

fn fields<'v, V: VarValueVisitor<'v>>(
    r: &'v VksRecord,
    depth: usize,
    vis: &mut V,
) -> Result<(), V::Error> {
    r.0.iter().try_for_each(|(k, x)| accept(k, x, depth, vis))
}

/// The §9.7 limits, key grammar, duplicate keys and control characters of a built tree. Pattern:
/// Visitor (validation). `nodes` is shared across the vars of one body: pass one visitor to every
/// [`accept`] call. Key and duplicate checks run at child entry, in the record the child sits in.
///
/// # Examples
///
/// ```
/// use mda_core::vks::{VksValue, visit::{accept, LimitVisitor}};
/// let mut v = LimitVisitor::default();
/// let (ok, bad) = (VksValue::Str("x".into()), VksValue::Str("a\u{1}".into()));
/// assert!(accept("k", &ok, 1, &mut v).is_ok());
/// assert!(accept("k", &bad, 1, &mut v).is_err());
/// ```
#[derive(Default)]
pub struct LimitVisitor<'v> {
    nodes: usize,
    /// One entry per open container; `Some` for a record (its keys so far), `None` for a list.
    seen: Vec<Option<HashSet<&'v str>>>,
}

impl<'v> LimitVisitor<'v> {
    /// The child-entry checks for a record field: key grammar, then duplicates.
    fn child(&mut self, key: Option<&'v str>) -> Result<(), VarsError> {
        if let (Some(k), Some(Some(seen))) = (key, self.seen.last_mut()) {
            check_key(k, false, 0)?;
            if !seen.insert(k) {
                return Err(VarsError::new(VKS_DUPLICATE_KEY, 0).with("key", k));
            }
        }
        Ok(())
    }

    fn count(&mut self) -> Result<(), VarsError> {
        if self.nodes >= MAX_NODES {
            return Err(limit_error(Limit::Nodes, MAX_NODES, 0));
        }
        self.nodes += 1;
        Ok(())
    }
}

fn depth_ok(depth: usize) -> Result<(), VarsError> {
    if depth > MAX_DEPTH {
        return Err(limit_error(Limit::Depth, MAX_DEPTH, 0));
    }
    Ok(())
}

/// `\n` is content; every other control, and the JS line separators `js_lines` splits on, is not.
fn text(s: &str) -> Result<(), VarsError> {
    if s.chars()
        .any(|c| (is_control(c) && c != '\n') || c == '\u{2028}' || c == '\u{2029}')
    {
        return Err(VarsError::new(VKS_CONTROL_CHAR, 0));
    }
    Ok(())
}

impl<'v> VarValueVisitor<'v> for LimitVisitor<'v> {
    type Error = VarsError;

    fn scalar(&mut self, key: Option<&'v str>, s: &'v str, _depth: usize) -> Result<(), VarsError> {
        self.child(key)?;
        self.count()?;
        text(s)
    }

    fn enter_list(&mut self, key: &'v str, l: &'v VksList, depth: usize) -> Result<(), VarsError> {
        self.child(Some(key))?;
        self.count()?;
        depth_ok(depth)?;
        let len = match l {
            VksList::Strings(v) => v.len(),
            VksList::Records(v) => v.len(),
        };
        if len > MAX_LIST_ITEMS {
            return Err(limit_error(Limit::ListItems, MAX_LIST_ITEMS, 0));
        }
        self.seen.push(None);
        Ok(())
    }

    fn enter_record(
        &mut self,
        key: Option<&'v str>,
        r: &'v VksRecord,
        depth: usize,
    ) -> Result<(), VarsError> {
        self.child(key)?;
        self.count()?;
        depth_ok(depth)?;
        if r.0.len() > MAX_MAP_KEYS {
            return Err(limit_error(Limit::MapKeys, MAX_MAP_KEYS, 0));
        }
        self.seen.push(Some(HashSet::new()));
        Ok(())
    }

    fn leave(&mut self) -> Result<(), VarsError> {
        self.seen.pop();
        Ok(())
    }
}

/// Collects every string leaf (X-6: record keys are not text), in walk order. Pattern: Visitor
/// (search text).
///
/// # Examples
///
/// ```
/// use mda_core::vks::{VksList, VksValue, visit::{accept, SearchTextVisitor}};
/// let mut v = SearchTextVisitor::default();
/// let l = VksValue::List(VksList::Strings(vec!["a".into(), "b".into()]));
/// let Ok(()) = accept("k", &l, 1, &mut v);
/// assert_eq!(v.out, ["a", "b"]);
/// ```
#[derive(Default)]
pub struct SearchTextVisitor<'a> {
    /// The leaves so far.
    pub out: Vec<&'a str>,
}

impl<'a> VarValueVisitor<'a> for SearchTextVisitor<'a> {
    type Error = Infallible;

    fn scalar(
        &mut self,
        _key: Option<&'a str>,
        s: &'a str,
        _depth: usize,
    ) -> Result<(), Infallible> {
        self.out.push(s);
        Ok(())
    }

    fn enter_list(&mut self, _: &'a str, _: &'a VksList, _: usize) -> Result<(), Infallible> {
        Ok(())
    }

    fn enter_record(
        &mut self,
        _: Option<&'a str>,
        _: &'a VksRecord,
        _: usize,
    ) -> Result<(), Infallible> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ParsedVar;
    use crate::vks::check_vars;

    fn s(x: &str) -> VksValue {
        VksValue::Str(x.into())
    }
    fn rec(v: Vec<(&str, VksValue)>) -> VksValue {
        VksValue::Record(VksRecord(
            v.into_iter().map(|(k, v)| (k.into(), v)).collect(),
        ))
    }
    fn strs(n: usize) -> VksValue {
        VksValue::List(VksList::Strings(vec!["x".into(); n]))
    }
    fn var(n: &str, v: VksValue) -> ParsedVar {
        ParsedVar {
            value: v,
            ..ParsedVar::text(n, "")
        }
    }
    fn nest(d: usize) -> VksValue {
        (0..d).fold(s("x"), |v, _| rec(vec![("a", v)]))
    }
    /// code, then the params sorted by key, as captured from the pre-visitor walk (D-75).
    fn got(vars: &[ParsedVar]) -> String {
        match check_vars(vars) {
            Ok(()) => "ok".into(),
            Err(e) => format!("{} {:?}", e.code, e.params),
        }
    }
    const L: &str = r#""line": "0""#;

    #[test]
    fn limits_pinned_literally() {
        let item = |r: Vec<(&str, VksValue)>| {
            VksValue::List(VksList::Records(vec![VksRecord(
                r.into_iter().map(|(k, v)| (k.into(), v)).collect(),
            )]))
        };
        let cases: Vec<(Vec<ParsedVar>, String)> = vec![
            (
                vec![var("VK-a", nest(7))],
                format!(r#"vks.limit {{"limit": "depth", {L}, "max": "6", "var": "VK-a"}}"#),
            ),
            (vec![var("VK-a", nest(6))], "ok".into()),
            (
                vec![var("VK-a", rec(vec![("a", nest(5)), ("b", strs(1))]))],
                "ok".into(),
            ),
            (
                vec![var(
                    "VK-a",
                    rec(vec![(
                        "a",
                        rec(vec![(
                            "b",
                            rec(vec![(
                                "c",
                                rec(vec![("d", rec(vec![("e", rec(vec![("f", strs(1))]))]))]),
                            )]),
                        )]),
                    )]),
                )],
                format!(r#"vks.limit {{"limit": "depth", {L}, "max": "6", "var": "VK-a"}}"#),
            ),
            (
                vec![var("VK-a", rec(vec![("k", s("1")), ("k", s("2"))]))],
                format!(r#"vks.duplicate_key {{"key": "k", {L}, "var": "VK-a"}}"#),
            ),
            (
                vec![var("VK-a", item(vec![("k", s("1")), ("k", s("2"))]))],
                format!(r#"vks.duplicate_key {{"key": "k", {L}, "var": "VK-a"}}"#),
            ),
            (
                vec![var("VK-a", rec(vec![("a b", s("1"))]))],
                format!(r#"vks.bad_key {{"key": "a b", {L}, "var": "VK-a"}}"#),
            ),
            (
                vec![var("VK-a", s("1")), var("VK-a", s("2"))],
                format!(r#"vks.duplicate_key {{"key": "VK-a", {L}, "var": "VK-a"}}"#),
            ),
            (
                vec![var("VK-a", s("a\u{1}"))],
                format!(r#"vks.control_char {{{L}, "var": "VK-a"}}"#),
            ),
            (
                vec![var(
                    "VK-a",
                    VksValue::List(VksList::Strings(vec!["a".into(), "b\u{7}".into()])),
                )],
                format!(r#"vks.control_char {{{L}, "var": "VK-a"}}"#),
            ),
            (
                vec![var("VK-a", strs(1001))],
                format!(
                    r#"vks.limit {{"limit": "list_items", {L}, "max": "1000", "var": "VK-a"}}"#
                ),
            ),
            (
                vec![var(
                    "VK-a",
                    VksValue::Record(VksRecord(
                        (0..256).map(|i| (format!("k{i}"), s("1"))).collect(),
                    )),
                )],
                format!(r#"vks.limit {{"limit": "map_keys", {L}, "max": "255", "var": "VK-a"}}"#),
            ),
            (
                (0..11)
                    .map(|i| var(&format!("VK-n{i}"), strs(1000)))
                    .collect(),
                format!(r#"vks.limit {{"limit": "nodes", {L}, "max": "10000", "var": "VK-n9"}}"#),
            ),
            (
                vec![var("a.b", s("x"))],
                format!(r#"vks.bad_key {{"key": "a.b", {L}, "var": "a.b"}}"#),
            ),
        ];
        for (vars, want) in cases {
            assert_eq!(got(&vars), want);
        }
    }

    #[test]
    fn search_text_pinned_literally() {
        let r = rec(vec![
            ("k1", s("one")),
            (
                "k2",
                VksValue::List(VksList::Strings(vec!["two".into(), "three".into()])),
            ),
            (
                "k3",
                VksValue::List(VksList::Records(vec![VksRecord(vec![(
                    "k4".into(),
                    s("four"),
                )])])),
            ),
        ]);
        let mut v = SearchTextVisitor::default();
        let Ok(()) = accept("r", &r, 1, &mut v);
        assert_eq!(v.out, ["one", "two", "three", "four"]);
        let mut v = SearchTextVisitor::default();
        let solo = s("solo");
        let Ok(()) = accept("a", &solo, 1, &mut v);
        assert_eq!(v.out, ["solo"]);
        let mut v = SearchTextVisitor::default();
        let two = strs(2);
        let Ok(()) = accept("a", &two, 1, &mut v);
        assert_eq!(v.out, ["x", "x"]);
    }
}
