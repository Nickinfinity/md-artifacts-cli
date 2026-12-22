//! The write role of every payload format (W7, T7.4w): the [`PayloadWriter`] impls. Each returns
//! the body bytes (after the frontmatter); the fall-throughs of the old emitter live here.

use std::collections::HashSet;

use super::{
    FLAGGED, FlaggedMarkdownPayload, IndexListPayload, LeetCodeSectionsPayload, MULTI_FENCE,
    MultiFencePayload, PayloadWriter, SINGLE_FENCE, SingleFencePayload, VariableSetsPayload,
};
use crate::document::SerializeError;
use crate::error::{FieldReason, Limit};
use crate::kinds::KindRegistry;
use crate::language;
use crate::model::{ArtifactModel, ModelBlock, ParsedVar, RegionLayout};
use crate::parse::text::{js_trim, js_trim_end};
use crate::payload::DEFAULTS_INFO;
use crate::payload::read::fence::fence_len;
use crate::payload::read::flags::{END_FLAG, start_flag, trim_blank_lines};
use crate::registry::{ArtifactType, LanguageMode};
use crate::vks::{self, VksValue};

/// A Variables file is sub-sets when it has several blocks or one headed block (TS `keepsHeading`,
/// `serializer.ts:54`); otherwise one flat, heading-less fence.
pub(crate) fn variables_subsets(blocks: &[ModelBlock]) -> bool {
    blocks.len() > 1 || blocks.first().is_some_and(|b| !b.heading.is_empty())
}

/// Fence info string for a block: locked/hidden types fix it, Variables have none (`ts:304-310`).
pub(crate) fn lang_for(t: ArtifactType, block_lang: &str) -> String {
    match t.info().language {
        Some(l) if l.mode != LanguageMode::Free => l.default.to_owned(),
        Some(_) => block_lang.to_owned(),
        None => String::new(),
    }
}

/// The fence info a non-Variables block is written with. The defaults info is refused: such a
/// fence is the file's defaults, so the block would read back with no payload.
fn block_lang(t: ArtifactType, block_lang: &str) -> Result<String, SerializeError> {
    let lang = lang_for(t, block_lang);
    if lang == DEFAULTS_INFO {
        return Err(SerializeError::Field {
            field: crate::names::KEY_LANGUAGE.to_owned(),
            reason: FieldReason::RoundTrip,
        });
    }
    Ok(lang)
}

/// D-118: whether `m`'s payload is Markdown and so is written as flags, never a fence: true when
/// every block's effective language is Markdown, false when none is, a mix is refused. Kinds with
/// a fixed language are judged by it (`lang_for`).
pub(crate) fn markdown_payload(m: &ArtifactModel) -> Result<bool, SerializeError> {
    let t = m.artifact_type;
    let n = m
        .blocks
        .iter()
        .filter(|b| language::is_markdown(&lang_for(t, &b.language)))
        .count();
    if n == 0 || n == m.blocks.len() {
        return Ok(n > 0);
    }
    Err(SerializeError::Field {
        field: crate::names::KEY_LANGUAGE.to_owned(),
        reason: FieldReason::RoundTrip,
    })
}

/// True for a detected-but-empty token (not a default).
pub(crate) fn is_empty_str(v: &ParsedVar) -> bool {
    matches!(&v.value, VksValue::Str(s) if s.is_empty())
}

/// Region payload as the reader yields it: blank lines trimmed at both ends, no trailing space.
pub(crate) fn flag_code(code: &str) -> String {
    js_trim_end(&trim_blank_lines(code)).to_owned()
}

/// `\n```yaml VKs\n<body>```\n` ([`DEFAULTS_INFO`]); with no vars the empty fence a sub-set needs (`ts:181-210`).
fn vks_fence(vars: &[ParsedVar]) -> Result<String, SerializeError> {
    let body = vks::emit_body(vars).map_err(SerializeError::Vks)?;
    // Per fence, where the reader applies the same bound (X-15): a larger body could not be re-read.
    if body.len() > vks::MAX_BODY_BYTES {
        return Err(SerializeError::Vars(vks::limit_error(
            Limit::BodyBytes,
            vks::MAX_BODY_BYTES,
            0,
        )));
    }
    Ok(format!("\n```{DEFAULTS_INFO}\n{body}```\n"))
}

/// The `vars:` section of a code block: only vars that carry a value (`ts:281-284`, spec §1.4).
fn vars_part(vars: &[ParsedVar]) -> Result<String, SerializeError> {
    let kept: Vec<ParsedVar> = vars.iter().filter(|v| !is_empty_str(v)).cloned().collect();
    if kept.is_empty() {
        return Ok(String::new());
    }
    Ok(format!("\nvars:{}", vks_fence(&kept)?))
}

fn subset(b: &ModelBlock) -> Result<String, SerializeError> {
    let desc = if b.description.is_empty() {
        String::new()
    } else {
        format!("{}\n", b.description)
    };
    Ok(format!("\n## {}\n{desc}{}", b.heading, vks_fence(&b.vars)?))
}

fn multi_block(b: &ModelBlock, t: ArtifactType, own: bool) -> Result<String, SerializeError> {
    let desc = if b.description.is_empty() {
        "\n".to_owned()
    } else {
        format!("{}\n\n", b.description)
    };
    let lang = block_lang(t, &b.language)?;
    let code = js_trim_end(&b.code);
    let f = "`".repeat(fence_len(code));
    Ok(format!(
        "\n## {}\n{desc}{f}{lang}\n{code}\n{f}\n{}",
        b.heading,
        if own {
            vars_part(&b.vars)?
        } else {
            String::new()
        }
    ))
}

impl PayloadWriter for SingleFencePayload {
    fn write(&self, m: &ArtifactModel) -> Result<String, SerializeError> {
        if markdown_payload(m)? {
            return FLAGGED.write(m);
        }
        let t = m.artifact_type;
        let empty = ModelBlock::default();
        let b = m.blocks.first().unwrap_or(&empty);
        let lang = block_lang(t, &b.language)?;
        // A whole-file artifact with nothing to write is an empty fence, so it reads back as one
        // empty block (frontmatter only would be "no payload", refused on read).
        if crate::kinds::KindRegistry::of(t).writes_file()
            && m.blocks.len() <= 1
            && js_trim_end(&b.code).is_empty()
            && vars_part(&b.vars)?.is_empty()
        {
            return Ok(format!("\n```{lang}\n```\n"));
        }
        let code = js_trim_end(&b.code);
        let f = "`".repeat(fence_len(code));
        Ok(format!("\n{f}{lang}\n{code}\n{f}\n") + &vars_part(&b.vars)?)
    }
}

impl PayloadWriter for MultiFencePayload {
    fn write(&self, m: &ArtifactModel) -> Result<String, SerializeError> {
        if m.blocks.len() <= 1 {
            return SINGLE_FENCE.write(m);
        }
        if markdown_payload(m)? {
            return FLAGGED.write(m);
        }
        let t = m.artifact_type;
        // One fence for the whole file under a file scope (D-121), after the last block.
        let own = KindRegistry::of(t).var_scope().per_block();
        let blocks: String = m
            .blocks
            .iter()
            .map(|b| multi_block(b, t, own))
            .collect::<Result<_, _>>()?;
        if own {
            return Ok(blocks);
        }
        Ok(blocks + &vars_part(&file_defaults(&m.blocks))?)
    }
}

impl PayloadWriter for FlaggedMarkdownPayload {
    /// `[notes]` + one region per block, then the trailing notes, then the file defaults (§7.3).
    /// Under a per-block scope (Fragments, D-124) each region's defaults follow its end flag
    /// instead; the one file fence is the WholeFile kinds'.
    fn write(&self, m: &ArtifactModel) -> Result<String, SerializeError> {
        let one = [ModelBlock::default()];
        let blocks: &[ModelBlock] = if m.blocks.is_empty() { &one } else { &m.blocks };
        let multi = blocks.len() > 1;
        let per_block = KindRegistry::of(m.artifact_type).var_scope().per_block();
        let mut out = String::new();
        let none = RegionLayout::default();
        for (i, b) in blocks.iter().enumerate() {
            let r = m.layout.regions.get(i).unwrap_or(&none);
            out.push('\n');
            push_notes(&mut out, &r.notes, "\n\n");
            let name = if multi { &b.heading } else { &r.name };
            out.push_str(&region(js_trim(name), r.rule, &b.code));
            if per_block {
                out.push_str(&block_defaults(&b.vars)?);
            }
        }
        let trailing = trim_blank_lines(&m.layout.notes);
        if !trailing.is_empty() {
            out.push('\n');
            push_notes(&mut out, &trailing, "\n");
        }
        if per_block {
            return Ok(out);
        }
        Ok(out + &vars_part(&file_defaults(blocks))?)
    }
}

/// A region's own defaults fence (no `vars:` label); nothing when no var carries a value.
fn block_defaults(vars: &[ParsedVar]) -> Result<String, SerializeError> {
    let kept: Vec<ParsedVar> = vars.iter().filter(|v| !is_empty_str(v)).cloned().collect();
    if kept.is_empty() {
        return Ok(String::new());
    }
    vks_fence(&kept)
}

fn push_notes(out: &mut String, notes: &str, after: &str) {
    let notes = trim_blank_lines(notes);
    if !notes.is_empty() {
        out.push_str(&notes);
        out.push_str(after);
    }
}

fn region(name: &str, rule: bool, code: &str) -> String {
    let rule = if rule { "***\n" } else { "" };
    let (start, code) = (start_flag(name), flag_code(code));
    format!("{start}\n{rule}{code}\n{rule}{END_FLAG}\n")
}

/// The one defaults fence of a flagged file: every valued var of every block, first value wins.
/// The reader gives every block every default (§7.3), so a model whose blocks disagree is refused
/// by the guard, not written.
fn file_defaults(blocks: &[ModelBlock]) -> Vec<ParsedVar> {
    let mut seen = HashSet::new();
    blocks
        .iter()
        .flat_map(|b| &b.vars)
        .filter(|v| !is_empty_str(v) && seen.insert(v.name.as_str()))
        .cloned()
        .collect()
}

impl PayloadWriter for VariableSetsPayload {
    fn write(&self, m: &ArtifactModel) -> Result<String, SerializeError> {
        if variables_subsets(&m.blocks) {
            return m.blocks.iter().map(subset).collect();
        }
        match m.blocks.first() {
            Some(b) if !b.vars.is_empty() => vks_fence(&b.vars),
            _ => Ok(String::new()),
        }
    }
}

impl PayloadWriter for IndexListPayload {
    /// The whole body is the member list. An empty body reads back as the empty fenced shape and
    /// several blocks cannot be a member list, so both fall through to the fence writers.
    fn write(&self, m: &ArtifactModel) -> Result<String, SerializeError> {
        if m.blocks.len() > 1 {
            return MULTI_FENCE.write(m);
        }
        let empty = ModelBlock::default();
        let b = m.blocks.first().unwrap_or(&empty);
        let code = js_trim(&b.code);
        if code.is_empty() {
            return SINGLE_FENCE.write(m);
        }
        Ok(format!("\n{code}\n{}", vars_part(&b.vars)?))
    }
}

impl PayloadWriter for LeetCodeSectionsPayload {
    fn write(&self, m: &ArtifactModel) -> Result<String, SerializeError> {
        Err(SerializeError::Unsupported(m.artifact_type))
    }
}

#[cfg(test)]
mod tests {
    use crate::kinds::KindRegistry;
    use crate::model::ArtifactModel;
    use std::path::Path;

    /// Every `serialize` / `idempotent` conformance case: the chosen writer's bytes equal the
    /// expected file after its frontmatter.
    #[test]
    fn writers_match_conformance_bodies() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance");
        let manifest = std::fs::read_to_string(dir.join("manifest.toml")).unwrap();
        let manifest: toml::Table = manifest.parse().unwrap();
        let mut n = 0;
        for c in manifest["cases"].as_array().unwrap() {
            let get = |k: &str| c.get(k).and_then(|v| v.as_str());
            let (model, want) = match get("kind").unwrap() {
                "serialize" => {
                    let m = std::fs::read_to_string(dir.join(get("input").unwrap())).unwrap();
                    let w = std::fs::read_to_string(dir.join(get("expected").unwrap())).unwrap();
                    (serde_json::from_str::<ArtifactModel>(&m).unwrap(), w)
                }
                "idempotent" => {
                    let bytes = std::fs::read(dir.join(get("input").unwrap())).unwrap();
                    let text = crate::parse::decode(&bytes);
                    let p =
                        crate::document::DocumentParser::new().parse(&text, get("path").unwrap());
                    (crate::document::DocumentMapper.model_of(&p), text)
                }
                _ => continue,
            };
            let body = want
                .strip_prefix("---")
                .and_then(|r| r.split_once("\n---\n"));
            let body = body.map_or("", |(_, b)| b);
            // The head is the document writer's step, not the payload's.
            let body = &body[crate::document::head::Head::scan(body).end..];
            let got = KindRegistry::of(model.artifact_type)
                .payload(model.layout.payload)
                .write(&model)
                .unwrap();
            assert_eq!(got, body, "{}", get("id").unwrap());
            n += 1;
        }
        assert!(n > 20);
    }
}
