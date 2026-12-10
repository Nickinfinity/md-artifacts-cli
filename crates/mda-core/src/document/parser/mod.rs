//! [`DocumentParser`] (W7, T7.2): parses a note by walking the [`state::ScanState`]s.

pub mod state;

use state::{PayloadScan, ScanState};

use crate::document::head::{self, Head};
use crate::kinds::KindRegistry;
use crate::model::{Frontmatter, ParsedArtifact, PayloadKind};
use crate::parse::fm_lines::{body_range, split_kv, strip};
use crate::parse::text::{js_lines, js_trim};
use crate::payload::PayloadParts;
use crate::payload::read::defaults_refusal as defaults;
use crate::payload::read::{fence, flags, sections};
use crate::payload::scope::DefaultsRefusal;
use crate::properties::shared::TYPE;
use crate::properties::{PropValue, PropertyKey, ValueShape};
use crate::registry::{ArtifactType, type_for_dir};
use std::borrow::Cow;

/// Parses a note: frontmatter, title, description, payload (through the kind's
/// `PayloadFormat`), defaults — one step per [`state::ScanState`]. Pattern: Template Method.
///
/// # Examples
///
/// ```
/// use mda_core::document::DocumentParser;
/// let p = DocumentParser::new().parse("---\nMDArtifact_Type: Snippet\n---\n```sh\nx\n```\n", "Snippets/a.md");
/// assert_eq!(p.code, "x");
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct DocumentParser;

impl DocumentParser {
    /// A parser.
    pub const fn new() -> Self {
        Self
    }

    /// Parse `content`; `path` is vault-relative POSIX (`<TypeDir>/<rel>.md`) and decides the
    /// default type, `fileName` and `relativePath`. Frontmatter first, then the H1 title and the
    /// description lines (D-76; LeetCode keeps both in its frontmatter), then the payload read
    /// without them (flags win over an index flag, which wins over a fence); sections are the
    /// payload reader's job (D-73).
    pub fn parse(&self, content: &str, path: &str) -> ParsedArtifact {
        let (dir, relative_path) = path.split_once('/').unwrap_or((path, ""));
        let default = type_for_dir(dir).unwrap_or(ArtifactType::Snippet);
        let mut fm = Frontmatter::new(default);
        let mut payload = PayloadParts::default();
        let mut head = Head::default();
        // What the payload readers see: the note without its H1 + description lines.
        let mut src = Cow::Borrowed(content);
        let mut state = ScanState::Frontmatter;
        while state != ScanState::Done {
            state = match state {
                ScanState::Frontmatter => {
                    fm = read_frontmatter(content, default);
                    ScanState::Title
                }
                ScanState::Title => {
                    head = Head::of(content, fm.artifact_type);
                    if head::in_body(fm.artifact_type) {
                        fm.title = head.title.clone();
                    }
                    ScanState::Description
                }
                ScanState::Description => {
                    if head::in_body(fm.artifact_type) {
                        fm.description = head.description.take();
                    }
                    src = head.payload_view(content);
                    ScanState::Payload(payload_scan(&src, &fm))
                }
                ScanState::Payload(scan) => {
                    payload = read_payload(&src, &fm, scan);
                    ScanState::Defaults
                }
                // The file-level defaults fence is read inside the payload reader.
                ScanState::Defaults | ScanState::Done => ScanState::Done,
            };
        }
        // The language is the payload's own (W6: the frontmatter carries none, D-60).
        fm.language = payload.fence_lang;
        ParsedArtifact {
            file_path: path.to_owned(),
            file_name: file_name(path),
            relative_path: relative_path.to_owned(),
            frontmatter: fm,
            code: payload.code,
            vars: payload.vars,
            blocks: payload.blocks,
            vars_error: payload.vars_error,
            layout: payload.layout,
        }
    }

    /// Whether the frontmatter-stripped body holds at least one flagged region (spec §7).
    pub fn is_flagged(&self, content: &str) -> bool {
        !flags::extract_flagged_regions(strip(content)).is_empty()
    }

    /// Whether the body holds a content code fence; a `yaml VKs` defaults fence does not count
    /// (spec §7.5 rule 2).
    pub fn has_code_fence(&self, content: &str) -> bool {
        fence::code_block(strip(content))
            .is_some_and(|(_, lang)| lang.as_deref() != Some(crate::payload::DEFAULTS_INFO))
    }

    /// D-118: whether `a`'s payload is a fence that is Markdown: its info string names Markdown
    /// (`markdown`, `md`, any case) or the kind's fixed language is Markdown (an AIPrompt's
    /// fence is that, whatever it says). The writer turns such a model into flags, so the read
    /// refuses it instead of converting silently. Flags, index and the `yaml VKs` defaults fence
    /// are not payload fences; Variables and LeetCode have their own.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_core::document::DocumentParser;
    /// let p = DocumentParser::new();
    /// let at = |s: &str| p.parse(s, "Snippets/a.md");
    /// assert!(p.markdown_fence(&at("---\nMDArtifact_Type: Snippet\n---\n```md\nx\n```\n")));
    /// assert!(!p.markdown_fence(&at("---\nMDArtifact_Type: Snippet\n---\n%%MD:start%%\n```md\nx\n```\n%%MD:end%%\n")));
    /// ```
    pub fn markdown_fence(&self, a: &ParsedArtifact) -> bool {
        let t = a.frontmatter.artifact_type;
        a.layout.payload == PayloadKind::Fence
            && t != ArtifactType::Variables
            && t.info().format == crate::registry::Format::Artifact
            && std::iter::once(crate::payload::write::lang_for(t, ""))
                .chain(
                    std::iter::once(a.frontmatter.language.as_deref())
                        .chain(a.blocks.iter().map(|b| b.fence_lang.as_deref()))
                        .flatten()
                        .map(str::to_owned),
                )
                .any(|l| crate::language::is_markdown(&l))
    }

    /// W9 (D-122, D-130): the defaults fence of `content` the kind's scope refuses, if any: one
    /// that binds to no block (`Unbound`) or a second where one is allowed (`Duplicate`).
    /// Variables and LeetCode have their own defaults rules and are never refused here.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_core::document::DocumentParser;
    /// use mda_core::payload::scope::DefaultsRefusal;
    /// let c = "---\nMDArtifact_Type: Snippet\n---\n```yaml VKs\nVK-a: 1\n```\n## A\n```sh\nx\n```\n";
    /// let p = DocumentParser::new();
    /// let a = p.parse(c, "Snippets/a.md");
    /// assert_eq!(p.defaults_refusal(c, &a), Some(DefaultsRefusal::Unbound));
    /// ```
    pub fn defaults_refusal(&self, content: &str, a: &ParsedArtifact) -> Option<DefaultsRefusal> {
        let t = a.frontmatter.artifact_type;
        if t == ArtifactType::Variables || t.info().format != crate::registry::Format::Artifact {
            return None;
        }
        let src = Head::of(content, t).payload_view(content);
        let kind = KindRegistry::of(t);
        defaults(&src, a.layout.payload, kind.var_scope())
    }

    /// Index of the parsed block whose `vks` fence is also the file-level fence, if any.
    pub fn file_fence_block(&self, content: &str) -> Option<usize> {
        sections::file_fence_block(content)
    }
}

/// The payload mode candidate (D-86): flags win over an index flag, which wins over a fence.
fn payload_scan(content: &str, fm: &Frontmatter) -> PayloadScan {
    if !flags::scan_flags(strip(content)).regions.is_empty() {
        PayloadScan::Flags
    } else if fm.index == Some(true) {
        PayloadScan::Index
    } else {
        PayloadScan::Fence(fence::first_fence(strip(content)).map_or(3, |f| f.len))
    }
}

/// The payload step: the kind's reader for the scanned mode.
fn read_payload(content: &str, fm: &Frontmatter, scan: PayloadScan) -> PayloadParts {
    let layout = match scan {
        PayloadScan::Fence(_) => PayloadKind::Fence,
        PayloadScan::Flags => PayloadKind::Flags,
        PayloadScan::Index => PayloadKind::Index,
    };
    let kind = KindRegistry::of(fm.artifact_type);
    kind.payload(layout).read(content, layout, kind.var_scope())
}

/// Node `basename(p, '.md')`: a name that is exactly `.md` stays `.md`.
fn file_name(path: &str) -> String {
    let base = path.trim_end_matches('/').rsplit('/').next().unwrap_or("");
    match base.strip_suffix(".md") {
        Some(stem) if !stem.is_empty() => stem,
        _ => base,
    }
    .to_owned()
}

/// The frontmatter step: frontmatter of `content`; `default` is the directory-derived type for files that name none.
/// The type is resolved first (the last valid `MDArtifact_Type` wins), then only that kind's keys
/// are read (W6): a key of another kind is ignored like any unknown key.
fn read_frontmatter(content: &str, default: ArtifactType) -> Frontmatter {
    let mut fm = Frontmatter::new(default);
    let Some(block) = body_range(content).and_then(|r| content.get(r)) else {
        return fm;
    };
    read_keys(&mut fm, block, &|k| (k == TYPE.disk).then_some(&TYPE));
    let schema = KindRegistry::of(fm.artifact_type).props();
    read_keys(&mut fm, block, &|k| schema.find(k));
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

    fn fm(body: &str) -> Frontmatter {
        read_frontmatter(&format!("---\n{body}\n---\n"), ArtifactType::Snippet)
    }

    // Obsidian's property editor writes lists in block form (#56).
    #[test]
    fn block_list_tags_and_paths() {
        let f = fm(
            "tags:\n  - agents\n  - ai-config\npaths:\n- src/a.ts\n- 'b,c.ts'\nAIAgentsIns_Model: X",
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
        let f = fm("tags:\r\n  - a\r\n  - \"b\"\r\n  -\r\nMDArtifact_Index: true");
        assert_eq!(
            f.tags.as_deref(),
            Some(&["a".to_owned(), "b".to_owned()][..])
        );
        assert_eq!(f.index, Some(true));
    }

    #[test]
    fn empty_tags_with_no_items_is_empty_and_inline_unchanged() {
        assert_eq!(
            fm("tags:\nMDArtifact_Index: true").tags.as_deref(),
            Some(&[][..])
        );
        assert_eq!(
            fm("tags: [a, b]").tags.as_deref(),
            Some(&["a".to_owned(), "b".to_owned()][..])
        );
        // An item line under another key is not a tag.
        assert_eq!(fm("MDArtifact_Index: true\n  - x").tags, None);
    }
}
