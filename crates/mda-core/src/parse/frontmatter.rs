//! Frontmatter (`parser.service.ts:14-46, 71-73, 126-195`).

use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use super::text::{compile, js_lines, js_trim};
use crate::kinds::KindRegistry;
use crate::model::Frontmatter;
use crate::properties::shared::TYPE;
use crate::properties::{PropValue, PropertyKey, ValueShape};
use crate::registry::ArtifactType;

// `---x` closes too (no line-end anchor after the closing dashes) and `---\n---` is not a block:
// both are TS behaviour, pinned by tests.
static BLOCK_RE: LazyLock<Regex> = LazyLock::new(|| compile(r"\A---\r?\n((?s:.)*?)\r?\n---"));
static STRIP_RE: LazyLock<Regex> = LazyLock::new(|| compile(r"\A---\r?\n(?s:.)*?\r?\n---\r?\n?"));

/// `content` without its leading frontmatter block (itself when there is none).
pub(super) fn strip(content: &str) -> &str {
    match STRIP_RE.find(content) {
        Some(m) => content.get(m.end()..).unwrap_or(""),
        None => content,
    }
}

/// Frontmatter of `content`; `default` is the directory-derived type for files that name none.
/// The type is resolved first (the last valid `MDArtifact_Type` wins), then only that kind's keys
/// are read (W6): a key of another kind is ignored like any unknown key.
pub(super) fn parse(content: &str, default: ArtifactType) -> Frontmatter {
    let mut fm = Frontmatter::new(default);
    let Some(block) = BLOCK_RE.captures(content).and_then(|c| c.get(1)) else {
        return fm;
    };
    read_keys(&mut fm, block.as_str(), &|k| {
        (k == TYPE.disk).then_some(&TYPE)
    });
    let schema = KindRegistry::of(fm.artifact_type).props();
    read_keys(&mut fm, block.as_str(), &|k| schema.find(k));
    fm
}

/// One pass over the frontmatter lines, storing every key `find` knows (the last occurrence wins).
fn read_keys(
    fm: &mut Frontmatter,
    block: &str,
    find: &dyn Fn(&str) -> Option<&'static PropertyKey>,
) {
    let mut lines = js_lines(block).peekable();
    while let Some(line) = lines.next() {
        let Some((key, raw)) = split_kv(line) else {
            continue;
        };
        let Some(k) = find(key) else {
            continue;
        };
        if raw.is_empty() && k.shape == ValueShape::List {
            // A YAML block list (`tags:` then `  - a` lines), as Obsidian's property editor writes
            // it; the TS parser reads inline arrays only (#56, deviation by #37).
            let mut items = Vec::new();
            while let Some(item) = lines.peek().and_then(|l| list_item(l)) {
                items.extend(item);
                lines.next();
            }
            (k.read)(fm, PropValue::List(&items));
        } else {
            apply(fm, k, raw);
        }
    }
}

/// `- value` (any indent) → `Some(Some(value))` without one pair of matching quotes, `Some(None)`
/// for an empty item; `None` when the line is not a list item.
fn list_item(line: &str) -> Option<Option<String>> {
    let rest = js_trim(line).strip_prefix('-')?;
    if !(rest.is_empty() || rest.starts_with([' ', '\t'])) {
        return None;
    }
    let v = js_trim(rest);
    let v = [('"', '"'), ('\'', '\'')]
        .iter()
        .find_map(|&(a, b)| v.strip_prefix(a)?.strip_suffix(b))
        .unwrap_or(v);
    Some((!v.is_empty()).then(|| v.to_owned()))
}

/// `key: raw` split at the first `:`, both sides `js_trim`med: the parser's line rule.
fn split_kv(line: &str) -> Option<(&str, &str)> {
    line.split_once(':').map(|(k, r)| (js_trim(k), js_trim(r)))
}

/// The key a frontmatter `line` sets, by the parser's own rule (the patcher finds lines with it).
pub(crate) fn key_of(line: &str) -> Option<&str> {
    split_kv(line).map(|(k, _)| k)
}

/// Byte range of the frontmatter text between the dashes (BLOCK_RE group 1); `None` without a block.
pub(crate) fn body_range(content: &str) -> Option<Range<usize>> {
    BLOCK_RE.captures(content)?.get(1).map(|m| m.range())
}

/// Stores `raw` through `k`'s binding, shaped by the key (exact-case match already done by `find`).
fn apply(fm: &mut Frontmatter, k: &PropertyKey, raw: &str) {
    let items;
    let value = match k.shape {
        ValueShape::Scalar => PropValue::Text(raw),
        ValueShape::Flag => PropValue::Flag(raw == "true"),
        ValueShape::List => {
            items = inline_array(raw);
            PropValue::List(&items)
        }
    };
    (k.read)(fm, value);
}

/// `[a, b]` or `a, b`: one optional bracket each side stripped, split on `,`, trimmed, empties dropped.
fn inline_array(raw: &str) -> Vec<String> {
    let inner = raw.strip_prefix('[').unwrap_or(raw);
    let inner = inner.strip_suffix(']').unwrap_or(inner);
    inner
        .split(',')
        .map(js_trim)
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statics_compile() {
        LazyLock::force(&BLOCK_RE);
        LazyLock::force(&STRIP_RE);
    }

    fn fm(body: &str) -> Frontmatter {
        parse(&format!("---\n{body}\n---\n"), ArtifactType::Snippet)
    }

    // Obsidian's property editor writes lists in block form (#56).
    #[test]
    fn block_list_tags_and_paths() {
        let f = fm(
            "title: T\ntags:\n  - agents\n  - ai-config\npaths:\n- src/a.ts\n- 'b,c.ts'\nAIAgentsIns_Model: X",
        );
        assert_eq!(
            f.tags.as_deref(),
            Some(&["agents".to_owned(), "ai-config".to_owned()][..])
        );
        assert_eq!(
            f.paths.as_deref(),
            Some(&["src/a.ts".to_owned(), "b,c.ts".to_owned()][..])
        );
        // Another kind's key is ignored like an unknown one (W6: a Snippet has no agent keys).
        assert_eq!(f.model, None);
    }

    #[test]
    fn block_list_ends_at_first_non_item_and_crlf_ok() {
        let f = fm("tags:\r\n  - a\r\n  - \"b\"\r\n  -\r\ntitle: T");
        assert_eq!(
            f.tags.as_deref(),
            Some(&["a".to_owned(), "b".to_owned()][..])
        );
        assert_eq!(f.title.as_deref(), Some("T"));
    }

    #[test]
    fn empty_tags_with_no_items_is_empty_and_inline_unchanged() {
        assert_eq!(fm("tags:\ntitle: T").tags.as_deref(), Some(&[][..]));
        assert_eq!(
            fm("tags: [a, b]").tags.as_deref(),
            Some(&["a".to_owned(), "b".to_owned()][..])
        );
        // An item line under another key is not a tag.
        assert_eq!(fm("title: T\n  - x").tags, None);
    }
}
