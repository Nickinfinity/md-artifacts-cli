//! `index.create` (spec §8): scaffold a template index plus one empty sibling artifact per path, every
//! check done before the first write, collisions skipped (never overwritten).

use mda_core::index::{IndexBuilder, MemberLink};
use std::collections::{HashMap, HashSet};
use std::path::Path;

use mda_core::document::DocumentWriter;
use mda_core::hash::ContentHash;
use mda_core::index::LinkResolver;
use mda_core::kinds::KindRegistry;
use mda_core::naming::rules::STEM_RULES;
use mda_core::naming::{MAX_NAME_BYTES, NameError, case_fold};
use mda_core::registry::ArtifactType;

use crate::artifact::{bad_path, check_dirs, generic_type, no_dot_below_root, segments};
use crate::artifact_write::{map_serialize, max_bytes};
use crate::index::{BatchResponse, MAX_STEPS, StepResult, limit_error, path_error};
use crate::location::{Place, map, physical};
use crate::services::artifact::CaseCollisionRule;
use crate::write_file::WriteFileResponse;
use crate::{OpError, error};

/// `index.create` params: the whole-file type, the vault-relative folder (starting with the type's dir) and the
/// workspace-style paths each sibling stands for.
///
/// Pattern: DTO (request).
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
    if !KindRegistry::of(t).writes_file() {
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
    check_dirs(cx, place, info.dir, below)?;
    cx.services
        .stores
        .store(root)
        .canonical(Path::new(&r.rel))
        .map_err(|e| cx.services.errors.at_virtual(e, root, &req.dir))?;

    // Derive, build and serialize every file before the first write: a late rejection leaves nothing.
    let builder = IndexBuilder::new(t);
    let mut used = HashSet::new();
    let mut folders = HashMap::new();
    let mut files: Vec<(String, String, String)> = Vec::new(); // (result relPath, vault path, bytes)
    let mut links = Vec::new();
    for raw in &req.paths {
        let norm = LinkResolver::new()
            .safe_rel_path(raw)
            .map_err(|e| path_error(e, raw))?;
        let link = derive_link(cx, place, below, &norm, &mut used, &builder)?;
        one_spelling(&req.dir, &link, &mut folders)?;
        let model = builder.sibling(&link, &norm);
        let path = format!("{}/{link}.md", req.dir);
        let text = DocumentWriter::new()
            .write(&model, max_bytes())
            .map_err(|e| map_serialize(e, &path))?;
        files.push((norm, path, text));
        links.push(link);
    }
    let name = builder.name(&links);
    let path = format!("{}/{name}.md", req.dir);
    let text = DocumentWriter::new()
        .write(&builder.index(&links, &name), max_bytes())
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
                        created_dirs: vec![],
                    },
                ),
                Err(e) => StepResult::skipped(
                    rel_path,
                    cx.services
                        .errors
                        .exists_actual(&*store, root, rel, &path, e),
                ),
            }
        })
        .collect();
    Ok(BatchResponse::new(results))
}

/// W13 (D-186): the folders one call derives must not fold equal to each other (`claude/x`,
/// `Claude/y` would be one folder on macOS / Windows): `folders` maps each folded folder prefix of
/// the links so far to its first spelling; a later differing spelling is `file.exists{path}`, `path`
/// the first spelling's folder under `dir`. Refused, never rewritten; before any write.
fn one_spelling(
    dir: &str,
    link: &str,
    folders: &mut HashMap<String, String>,
) -> Result<(), OpError> {
    let mut ends = link.match_indices('/').map(|(i, _)| i);
    ends.try_for_each(|i| {
        let prefix = link.get(..i).unwrap_or_default();
        let first = folders
            .entry(case_fold(prefix))
            .or_insert_with(|| prefix.to_owned());
        if first == prefix {
            Ok(())
        } else {
            Err(OpError::new(error::FILE_EXISTS).with("path", format!("{dir}/{first}")))
        }
    })
}

/// The member link for a normalised input path, unique (case-folded) within `used`: the pure part is
/// `IndexBuilder::member_link`, then the rules judge, never fix (W13): an empty derived segment
/// (`naming.empty{segment}`), `check_dirs` (I/O), `TooLong`, `STEM_RULES`.
fn derive_link(
    cx: &ExecutionContext<'_>,
    place: &Place,
    below: &[&str],
    norm: &str,
    used: &mut HashSet<String>,
    builder: &IndexBuilder,
) -> Result<String, OpError> {
    let MemberLink { link, segments } = builder.member_link(norm, used);
    // Every dir segment is a directory name; the last (with its suffix and `.md`) is the file name.
    let file = link.rsplit('/').next().unwrap_or_default();
    let derived = segments.split_last().map_or(&[][..], |(_, d)| d);
    // A dir empty after from_typed + leading dots (`" "`, `" .."`, `.`) would join to `a//b` or link
    // `[[../b]]`; `check_dirs` passes it under a present parent, so refuse it here, before any write.
    if let Some(raw) = derived
        .iter()
        .zip(norm.split('/'))
        .find_map(|(d, raw)| d.is_empty().then_some(raw))
    {
        return Err(OpError::from(NameError::Empty).with("segment", raw));
    }
    // D-28: the request dir's segments, then the derived dirs (`too_long` included).
    let dirs: Vec<&str> = below
        .iter()
        .copied()
        .chain(derived.iter().map(String::as_str))
        .collect();
    check_dirs(cx, place, builder.t.info().dir, &dirs)?;
    if file.len() + ".md".len() > MAX_NAME_BYTES {
        return Err(NameError::TooLong.into());
    }
    STEM_RULES.judge(file)?;
    used.insert(case_fold(&link));
    Ok(link)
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
