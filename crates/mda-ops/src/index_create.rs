//! `index.create` (spec §8): scaffold a template index plus one empty sibling artifact per path, every
//! check done before the first write, collisions skipped (never overwritten).

use std::collections::HashSet;
use std::path::Path;

use mda_core::document::DocumentWriter;
use mda_core::hash::ContentHash;
use mda_core::model::{ArtifactModel, ModelBlock, PayloadKind};
use mda_core::multi_index::safe_rel_path;
use mda_core::naming::rules::STEM_RULES;
use mda_core::naming::{MAX_NAME_BYTES, NameError, node_ext, node_stem, slugify};
use mda_core::registry::{ArtifactType, OutputNameKey};

use crate::artifact::{bad_path, check_dirs, generic_type, no_dot_below_root, segments};
use crate::artifact_write::{map_serialize, max_bytes};
use crate::index::{BatchResponse, MAX_STEPS, StepResult, limit_error, path_error};
use crate::location::{Place, map, physical};
use crate::services::artifact::CaseCollisionRule;
use crate::write_file::{WriteFileResponse, exists_actual};
use crate::{OpError, error};

/// `index.create` params: the whole-file type, the vault-relative folder (under the type's dir) and the
/// workspace-style paths each sibling stands for.
///
/// # Examples
///
/// ```
/// let r: mda_ops::index_create::CreateIndexRequest = serde_json::from_value(serde_json::json!(
///     {"type": "Template", "dir": "Templates/gen", "paths": ["a.ts"]})).unwrap();
/// assert_eq!(r.paths.len(), 1);
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateIndexRequest {
    #[serde(rename = "type")]
    pub artifact_type: ArtifactType,
    pub dir: String,
    pub paths: Vec<String>,
}

/// `index.create`: write the siblings, then the index.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, index_create};
/// let req: index_create::CreateIndexRequest = serde_json::from_value(serde_json::json!(
///     {"type": "Template", "dir": "Templates", "paths": []})).unwrap();
/// assert_eq!(Fixture::new(None).with(|cx| index_create::create(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn create(
    cx: &ExecutionContext<'_>,
    req: CreateIndexRequest,
) -> Result<BatchResponse, OpError> {
    let t = generic_type(req.artifact_type)?;
    let info = t.info();
    if !info.writes_file {
        return Err(OpError::new(error::ARTIFACT_NOT_WHOLE_FILE).with("type", t.as_str()));
    }
    let dir_ok = segments(&req.dir).is_ok_and(|s| s.first() == Some(&info.dir));
    if !dir_ok {
        return Err(bad_path(&req.dir));
    }
    if req.paths.len() > MAX_STEPS {
        return Err(limit_error("steps", MAX_STEPS));
    }
    let dir_segs = segments(&req.dir).unwrap_or_default();
    let below = dir_segs.get(1..).unwrap_or_default();
    let r = physical(cx, &req.dir)?;
    let (place, root) = (&r.place, &r.place.root);
    no_dot_below_root(cx, place, &r.rel, &req.dir)?;
    check_dirs(cx, place, below)?;
    cx.services
        .stores
        .store(root)
        .canonical(Path::new(&r.rel))
        .map_err(|e| cx.services.errors.at_virtual(e, root, &req.dir))?;

    // Derive, build and serialize every file before the first write: a late rejection leaves nothing.
    let mut used = HashSet::new();
    let mut files: Vec<(String, String, String)> = Vec::new(); // (result relPath, vault path, bytes)
    let mut links = Vec::new();
    for raw in &req.paths {
        let norm = safe_rel_path(raw).map_err(|e| path_error(e, raw))?;
        let link = derive_link(cx, place, below, &norm, &mut used)?;
        let model = sibling(t, &link, &norm);
        let path = format!("{}/{link}.md", req.dir);
        let text = DocumentWriter::new()
            .write(&model, max_bytes())
            .map_err(|e| map_serialize(e, &path))?;
        files.push((norm, path, text));
        links.push(link);
    }
    let name = index_name(&links);
    let path = format!("{}/{name}.md", req.dir);
    let text = DocumentWriter::new()
        .write(&index_model(t, &links, &name), max_bytes())
        .map_err(|e| map_serialize(e, &path))?;
    files.push((String::new(), path, text));

    let store = cx.services.stores.store(root);
    let results = files
        .into_iter()
        .map(|(rel_path, path, text)| {
            let phys = match map(t, place, &path) {
                Ok(p) => p,
                Err(e) => return StepResult::skipped(rel_path, e),
            };
            let rel = Path::new(&phys);
            if let Err(e) = CaseCollisionRule.judge_at(&*store, &phys, &path, None) {
                return StepResult::skipped(rel_path, e);
            }
            match store.create_new(rel, text.as_bytes()) {
                Ok(()) => StepResult::written(
                    rel_path,
                    WriteFileResponse {
                        hash: ContentHash::of(text.as_bytes()).as_str().to_owned(),
                        path,
                        warnings: vec![],
                        contains_escape: false,
                    },
                ),
                Err(e) => StepResult::skipped(rel_path, exists_actual(cx, root, rel, &path, e)),
            }
        })
        .collect();
    Ok(BatchResponse::new(results))
}

/// The slugged link for a normalised input path, unique within `used` (the emitted set, so
/// `a.ts, a.md, a-2.ts` give `a, a-2, a-2-2`).
fn derive_link(
    cx: &ExecutionContext<'_>,
    place: &Place,
    below: &[&str],
    norm: &str,
    used: &mut HashSet<String>,
) -> Result<String, OpError> {
    let mut raw: Vec<&str> = norm.split('/').collect();
    let base = raw.pop().unwrap_or_default();
    raw.push(node_stem(base));
    let mut slugs = Vec::with_capacity(raw.len());
    for seg in raw {
        let s = slugify(seg);
        if s.is_empty() {
            return Err(OpError::new(error::INDEX_UNSLUGGABLE).with("segment", seg));
        }
        slugs.push(s);
    }
    let stem = slugs.join("/");
    let mut link = stem.clone();
    let mut n = 1;
    while used.contains(&link) {
        n += 1;
        link = format!("{stem}-{n}");
    }
    // Every dir slug is a directory name; the last (with its suffix and `.md`) is the file name.
    let file = link.rsplit('/').next().unwrap_or_default();
    // D-28: the request dir's segments, then the derived dir slugs (`too_long` included).
    let derived = slugs.split_last().map_or(&[][..], |(_, d)| d);
    let dirs: Vec<&str> = below
        .iter()
        .copied()
        .chain(derived.iter().map(String::as_str))
        .collect();
    check_dirs(cx, place, &dirs)?;
    if file.len() + ".md".len() > MAX_NAME_BYTES {
        return Err(NameError::TooLong.into());
    }
    STEM_RULES.judge(file)?;
    used.insert(link.clone());
    Ok(link)
}

/// An empty whole-file artifact for `norm`: title is the link's last segment, the output name is
/// carried by the type's own key (`extension` or `target`).
fn sibling(t: ArtifactType, link: &str, norm: &str) -> ArtifactModel {
    let base = norm.rsplit('/').next().unwrap_or(norm);
    let mut m = model(t, link.rsplit('/').next().unwrap_or(link));
    match t.info().output_name_key {
        Some(OutputNameKey::Extension) => m.extension = node_ext(base).to_owned(),
        Some(OutputNameKey::Target) => m.target = base.to_owned(),
        None => {}
    }
    m.blocks = vec![ModelBlock::default()];
    m
}

/// The index: `index: true`, one numbered `[[link]]` per sibling.
fn index_model(t: ArtifactType, links: &[String], name: &str) -> ArtifactModel {
    let mut m = model(t, name);
    m.index = true;
    let code = links
        .iter()
        .enumerate()
        .map(|(i, l)| format!("{}. [[{l}]]", i + 1))
        .collect::<Vec<_>>()
        .join("\n");
    if !links.is_empty() {
        m.layout.payload = PayloadKind::Index;
    }
    m.blocks = vec![ModelBlock {
        code,
        ..ModelBlock::default()
    }];
    m
}

/// `index`, else `index-2`, `index-3`… while a link has exactly that name.
fn index_name(links: &[String]) -> String {
    let mut name = "index".to_owned();
    let mut n = 1;
    while links.contains(&name) {
        n += 1;
        name = format!("index-{n}");
    }
    name
}

pub(crate) fn model(t: ArtifactType, title: &str) -> ArtifactModel {
    ArtifactModel {
        artifact_type: t,
        title: title.to_owned(),
        description: String::new(),
        tags: vec![],
        extension: String::new(),
        output_file_name: String::new(),
        provider: String::new(),
        model: String::new(),
        version: String::new(),
        env: String::new(),
        target: String::new(),
        index: false,
        paths: vec![],
        sug_dir: vec![],
        blocks: vec![],
        layout: Default::default(),
    }
}

use crate::command::{ExecutionContext, OpClass, OpMeta, OpRun, respond};
use serde_json::Value;

/// Pattern: Command (metadata): `index.create`.
impl OpMeta for CreateIndexRequest {
    const NAME: &'static str = "index.create";
    const CLASS: OpClass = OpClass::VaultWrite;
}

/// Pattern: Command (execution): `index.create` runs its handler unchanged.
impl OpRun for CreateIndexRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<Value, crate::OpError> {
        respond(create(cx, *self))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_request_type_is_exact() {
        let v = serde_json::json!({"type": "template", "dir": "Templates", "paths": []});
        assert!(serde_json::from_value::<CreateIndexRequest>(v).is_err());
    }
}
