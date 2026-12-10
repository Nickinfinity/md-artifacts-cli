//! [`RoundTripGuard`] (W7, T7.3): every emitted note re-parses to its model (W-11), layout and
//! `paths` included (W7c), under [`canonical`]'s documented normalisations.

use super::DocumentMapper;
use super::visitor::{DocumentVisitor, walk};
use super::writer::single_line;
use crate::document::DocumentParser;
use crate::document::SerializeError;
use crate::error::FieldReason;
use crate::kinds::KindRegistry;
use crate::language::is_markdown;
use crate::model::{ArtifactModel, Layout, ModelBlock, PayloadKind};
use crate::names;
use crate::parse::text::{js_trim, js_trim_end};
use crate::payload::PAYLOAD_LANG;
use crate::payload::markdown_template::{flag_chrome, outputs_markdown};
use crate::payload::read::flags::trim_blank_lines;
use crate::payload::write::{flag_code, is_empty_str, lang_for, variables_subsets};
use crate::properties::{PropValue, PropertyKey, shared};
use crate::registry::ArtifactType;

/// Re-parses emitted bytes and compares them with the model under the documented normalisations;
/// a model the format cannot carry is refused, never written lossy. Pattern: Proxy (the
/// mandatory validation step inside `DocumentWriter`).
///
/// # Examples
///
/// ```
/// let _g = mda_core::document::RoundTripGuard;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct RoundTripGuard;

impl RoundTripGuard {
    /// Check that `out` carries `m`; the first differing field is the error.
    pub fn check(&self, m: &ArtifactModel, out: &str) -> Result<(), SerializeError> {
        guard(m, out)
    }
}

fn refuse(field: &str, reason: FieldReason) -> SerializeError {
    SerializeError::Field {
        field: field.to_owned(),
        reason,
    }
}

fn guard(model: &ArtifactModel, out: &str) -> Result<(), SerializeError> {
    let t = model.artifact_type;
    let parsed = DocumentParser::new().parse(out, &format!("{}/_.md", t.info().dir));
    let sections = if t == ArtifactType::Variables {
        variables_subsets(&model.blocks)
    } else {
        model.blocks.len() > 1
    };
    // A one-block model shows no `##` sections; extra ones were smuggled in by the code.
    let want_blocks = if sections { model.blocks.len() } else { 0 };
    if parsed.blocks.len() != want_blocks {
        return Err(refuse("blocks", FieldReason::RoundTrip));
    }
    // W9: the writer must never emit a note its own reader refuses (unbound / duplicate fences).
    if DocumentParser::new()
        .defaults_refusal(out, &parsed)
        .is_some()
    {
        return Err(refuse("vars", FieldReason::RoundTrip));
    }
    if let Some(field) = foreign_field(model) {
        return Err(refuse(field, FieldReason::RoundTrip));
    }
    let a = flatten(&canonical(model));
    let b = flatten(&canonical(&DocumentMapper.model_of(&parsed)));
    match a.iter().zip(&b).find(|(x, y)| x != y) {
        Some(((field, _), _)) => Err(refuse(field, FieldReason::RoundTrip)),
        None => Ok(()),
    }
}

/// The serializer's documented normalisations and nothing else; applied to both sides of the guard.
/// Vars are sorted by name because a re-parse puts detected tokens first (model order is not kept).
fn canonical(m: &ArtifactModel) -> ArtifactModel {
    let t = m.artifact_type;
    let variables = t == ArtifactType::Variables;
    let sections = if variables {
        variables_subsets(&m.blocks)
    } else {
        m.blocks.len() > 1
    };
    let mut c = m.clone();
    for s in [
        &mut c.extension,
        &mut c.output_file_name,
        &mut c.provider,
        &mut c.model,
        &mut c.version,
        &mut c.env,
        &mut c.target,
    ] {
        *s = single_line(s);
    }
    let list = |l: &[String]| -> Vec<String> {
        l.iter()
            .map(|s| js_trim(s).to_owned())
            .filter(|s| !s.is_empty())
            .collect()
    };
    c.tags = list(&m.tags);
    c.paths = list(&m.paths);
    c.sug_dir = list(&m.sug_dir);
    if variables && !sections {
        c.blocks = match m.blocks.first() {
            Some(b) if !b.vars.is_empty() => vec![b.clone()],
            _ => vec![],
        };
    } else if m.blocks.is_empty() {
        c.blocks = vec![ModelBlock::default()];
    }
    for b in &mut c.blocks {
        if sections || variables {
            b.heading = js_trim(&b.heading).to_owned();
            b.description = js_trim(&b.description).to_owned();
        } else {
            b.heading.clear();
            b.description.clear();
        }
        b.language = lang_for(t, &b.language); // Variables → ""
        if !variables {
            b.code = js_trim_end(&b.code).to_owned();
            b.vars.retain(|v| !is_empty_str(v));
        }
        b.vars.sort_by(|x, y| x.name.cmp(&y.name));
    }
    canonical_layout(&mut c, sections);
    c
}

/// Layout normalisations (W7c, spec §7.6): notes are blank-line trimmed; a flagged file has one
/// region entry per block (missing ones are default), named by the block heading when there are
/// several; the payload language defaults to `markdown`; an empty index body is the fenced shape.
fn canonical_layout(c: &mut ArtifactModel, sections: bool) {
    let t = c.artifact_type;
    // A Markdown Template is written as flags, any other as one fence (F7.5): compare in that form.
    if t == ArtifactType::Template && c.layout.payload != PayloadKind::Index {
        if outputs_markdown(&c.extension, &c.output_file_name) {
            c.layout.payload = PayloadKind::Flags;
        } else if !flag_chrome(&c.layout) {
            c.layout.payload = PayloadKind::Fence;
            c.layout.regions.clear();
            c.layout.notes.clear();
        }
    }
    // D-118: a Markdown payload is written as flags, so a fenced model of one compares as flags.
    if c.layout.payload == PayloadKind::Fence
        && t != ArtifactType::Variables
        && !c.blocks.is_empty()
        && c.blocks.iter().all(|b| is_markdown(&b.language))
    {
        c.layout.payload = PayloadKind::Flags;
    }
    let kind = c.layout.payload;
    let one_code = c.blocks.first().map_or("", |b| b.code.as_str());
    if kind == PayloadKind::Index && !sections && js_trim(one_code).is_empty() {
        c.layout.payload = PayloadKind::Fence;
    }
    match c.layout.payload {
        // Notes or regions on a fenced / index model are not normalised away: the guard refuses them.
        PayloadKind::Fence => {}
        PayloadKind::Index => {
            for b in &mut c.blocks {
                b.code = js_trim(&b.code).to_owned();
                b.language = payload_language(t);
            }
        }
        PayloadKind::Flags => {
            c.layout.notes = trim_blank_lines(&c.layout.notes);
            let n = c.blocks.len().max(1);
            if c.layout.regions.len() < n {
                c.layout.regions.resize(n, Default::default());
            }
            for (i, r) in c.layout.regions.iter_mut().enumerate() {
                r.notes = trim_blank_lines(&r.notes);
                r.name = match c.blocks.get(i) {
                    Some(b) if sections => b.heading.clone(),
                    _ => js_trim(&r.name).to_owned(),
                };
            }
            for b in &mut c.blocks {
                b.code = flag_code(&b.code);
                b.language = payload_language(t);
            }
        }
    }
}

/// The language a flags / index payload reads back with: the type's fixed one, else `markdown`
/// (W6, D-60: no frontmatter `language` can name another).
fn payload_language(t: ArtifactType) -> String {
    let l = lang_for(t, "");
    if l.is_empty() {
        PAYLOAD_LANG.to_owned()
    } else {
        l
    }
}

/// The wire field of the first non-empty value whose key belongs only to other kinds: the file's
/// kind has no key for it, so writing would drop it silently (W6: refused, never lost).
fn foreign_field(m: &ArtifactModel) -> Option<&'static str> {
    let own = KindRegistry::of(m.artifact_type).props();
    KindRegistry::all()
        .iter()
        .flat_map(|k| k.props().keys())
        .filter(|k| own.find(k.disk).is_none())
        // The body fields (LeetCode's frontmatter keeps them until W11) are carried by every kind.
        .filter(|k| ![names::KEY_TITLE, names::KEY_DESCRIPTION].contains(&k.disk))
        .find(|k| match (k.write)(m) {
            PropValue::Text(t) => !single_line(t).is_empty(),
            PropValue::Flag(b) => b,
            PropValue::List(l) => l.iter().any(|s| !js_trim(s).is_empty()),
            PropValue::Absent => false,
        })
        .map(|k| k.wire)
}

/// Collects the `(path, value)` pairs; the first differing pair names the field. Pattern: Visitor.
/// Labels are wire names (D-56): scalars and the flag in the kind's key order, then the lists with
/// `tags` first (D-66), then the block count, blocks and layout.
struct Flatten {
    pairs: Vec<(String, String)>,
    lists: Vec<(String, String)>,
    title: String,
    description: String,
    blocks: usize,
    flushed: bool,
}

impl Flatten {
    fn push(&mut self, k: &str, v: String) {
        self.pairs.push((k.to_owned(), v));
    }

    /// Lists and the block count come after every property, before the first block.
    fn flush(&mut self) {
        if self.flushed {
            return;
        }
        self.flushed = true;
        // The body fields are no longer frontmatter pairs; compared verbatim (D-76).
        let (title, description) = (self.title.clone(), self.description.clone());
        self.push(names::KEY_TITLE, title);
        self.push(names::KEY_DESCRIPTION, description);
        let mut lists = std::mem::take(&mut self.lists);
        lists.sort_by_key(|(k, _)| k != shared::TAGS.wire);
        self.pairs.extend(lists);
        let n = self.blocks.to_string();
        self.push("blocks", n);
    }
}

impl DocumentVisitor for Flatten {
    fn property(&mut self, k: &'static PropertyKey, v: PropValue<'_>) {
        match v {
            PropValue::Text(t) => self.push(k.wire, t.to_owned()),
            PropValue::Flag(b) => self.push(k.wire, b.to_string()),
            PropValue::List(l) => self.lists.push((k.wire.to_owned(), format!("{l:?}"))),
            PropValue::Absent => {}
        }
    }

    fn block(&mut self, i: usize, b: &ModelBlock) {
        self.flush();
        self.push(&format!("blocks/{i}/heading"), b.heading.clone());
        self.push(&format!("blocks/{i}/description"), b.description.clone());
        self.push(&format!("blocks/{i}/language"), b.language.clone());
        self.push(&format!("blocks/{i}/code"), b.code.clone());
        self.push(&format!("blocks/{i}/vars"), format!("{:?}", b.vars));
    }

    // After the blocks, so a refusal names the same field it did before W7c.
    fn layout(&mut self, l: &Layout) {
        self.flush();
        self.push("layout/payload", format!("{:?}", l.payload));
        self.push("layout/notes", l.notes.clone());
        self.push("layout/regions", l.regions.len().to_string());
        for (i, r) in l.regions.iter().enumerate() {
            self.push(&format!("layout/regions/{i}/name"), r.name.clone());
            self.push(&format!("layout/regions/{i}/notes"), r.notes.clone());
            self.push(&format!("layout/regions/{i}/rule"), r.rule.to_string());
        }
    }
}

fn flatten(m: &ArtifactModel) -> Vec<(String, String)> {
    let mut f = Flatten {
        pairs: Vec::new(),
        lists: Vec::new(),
        title: m.title.clone(),
        description: m.description.clone(),
        blocks: m.blocks.len(),
        flushed: false,
    };
    walk(m, &mut f);
    f.pairs
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D-66 pin: scalars in `keys()` order, then lists with `tags` before `paths`, then blocks, then layout.
    #[test]
    fn flatten_pairs_are_pinned() {
        let m: ArtifactModel = serde_json::from_str(
            r#"{"artifactType":"Template","title":"T","description":"D","extension":"rs","outputFileName":"o","index":true,"paths":["p"],"tags":["a","b"],"blocks":[{"code":"c","language":"rust"}]}"#,
        )
        .unwrap();
        let got: Vec<String> = flatten(&m)
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect();
        let want = [
            "artifactType=Template",
            "extension=rs",
            "outputFileName=o",
            "index=true",
            "title=T",
            "description=D",
            "tags=[\"a\", \"b\"]",
            "sugDir=[]",
            "paths=[\"p\"]",
            "blocks=1",
            "blocks/0/heading=",
            "blocks/0/description=",
            "blocks/0/language=rust",
            "blocks/0/code=c",
            "blocks/0/vars=[]",
            "layout/payload=Fence",
            "layout/notes=",
            "layout/regions=0",
        ];
        assert_eq!(got, want);
    }
}
