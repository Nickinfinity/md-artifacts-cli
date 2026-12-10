//! Locating and loading one artifact: the hub fns every generic op starts from.

use std::path::Path;

use mda_core::document::DocumentParser;
use mda_core::hash::ContentHash;
use mda_core::model::{ParsedArtifact, PayloadKind};
use mda_core::parse::decode;
use mda_core::payload::scope::DefaultsRefusal;
use mda_core::registry::{ArtifactType, Format};

use super::paths::{artifact_path, generic_path, no_dot_below_root};
use super::{MAX_ARTIFACT_BYTES, ReadRequest, ReadResponse};
use crate::command::ExecutionContext;
use crate::location::{Resolved, physical};
use crate::services::artifact::TitleCheck;
use crate::{OpError, error};

/// `locate` for the generic ops: refuses non-artifact-format types before `locate`'s I/O.
pub(crate) fn locate_generic(cx: &ExecutionContext<'_>, virt: &str) -> Result<Resolved, OpError> {
    generic_path(virt)?;
    locate(cx, virt)
}

/// D-5 + W1 review (b): the artifact path rule, then the virtual → physical mapping, then at a
/// root location the canonical path may hold no `.`-component (a symlink into `.obsidian`).
pub(crate) fn locate(cx: &ExecutionContext<'_>, virt: &str) -> Result<Resolved, OpError> {
    artifact_path(virt)?;
    let r = physical(cx, virt)?;
    no_dot_below_root(cx, &r.place, &r.rel, virt)?;
    Ok(r)
}

/// D-12/D-22, the one owner: a note holds a fence or flags (an index its member list); only a
/// Variables file may be blank. D-118, the same owner: a payload fence whose info string is
/// Markdown is refused `artifact.markdown_fence` (Markdown payloads are flags). Every reader and the rewrite path call this before using or editing
/// a parsed note, so a payload-less note is never read as empty nor overwritten (its prose lost).
pub(crate) fn refuse_no_payload(
    a: &ParsedArtifact,
    content: &str,
    path: &str,
) -> Result<(), OpError> {
    let fm = &a.frontmatter;
    let refusal = DocumentParser::new().defaults_refusal(content, a);
    // D-130: a note whose first fence is a defaults fence with a code fence behind it is unbound,
    // not payload-less; the scope's verdict wins over `no_payload` only then.
    if fm.artifact_type != ArtifactType::Variables
        && fm.index != Some(true)
        && a.layout.payload == PayloadKind::Fence
        && a.blocks.is_empty()
        && !DocumentParser::new().has_code_fence(content)
        && refusal != Some(DefaultsRefusal::Unbound)
    {
        return Err(OpError::new(error::ARTIFACT_NO_PAYLOAD).with("path", path));
    }
    if DocumentParser::new().markdown_fence(a) {
        return Err(OpError::new(error::ARTIFACT_MARKDOWN_FENCE).with("path", path));
    }
    match refusal {
        Some(DefaultsRefusal::Unbound) => {
            Err(OpError::new(error::ARTIFACT_DEFAULTS_UNBOUND).with("path", path))
        }
        Some(DefaultsRefusal::Duplicate) => {
            Err(OpError::new(error::ARTIFACT_DEFAULTS_DUPLICATE).with("path", path))
        }
        None => Ok(()),
    }
}

/// Read and parse one artifact on a resolved location: reads the physical `rel`, parses (types)
/// and names errors by the virtual path.
pub(crate) fn load_at(cx: &ExecutionContext<'_>, r: &Resolved) -> Result<ReadResponse, OpError> {
    let bytes = read_at(cx, r)?;
    let content = decode(&bytes);
    let artifact = DocumentParser::new().parse(&content, &r.virt);
    refuse_no_payload(&artifact, &content, &r.virt)?;
    // LeetCode keeps its own title keys until W11 (D-91).
    let warnings = (r.ty.info().format != Format::LeetCode)
        .then(|| TitleCheck::warning(&r.virt, artifact.frontmatter.title.as_deref()))
        .flatten()
        .into_iter()
        .collect();
    Ok(ReadResponse {
        artifact,
        warnings,
        hash: ContentHash::of(&bytes).as_str().to_owned(),
    })
}

/// The raw bytes of one file on a resolved location: bounded by `MAX_ARTIFACT_BYTES` before
/// reading, contained, errors named by the virtual path. One read serves both hash and parse.
pub(crate) fn read_at(cx: &ExecutionContext<'_>, r: &Resolved) -> Result<Vec<u8>, OpError> {
    cx.services
        .stores
        .store(&r.place.root)
        .read(Path::new(&r.rel), MAX_ARTIFACT_BYTES)
        .map_err(|e| cx.services.errors.at_virtual(e, &r.place.root, &r.virt))
}

/// `artifact.read`: parse one artifact file.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, artifact};
/// let req = artifact::ReadRequest { path: "Snippets/a.md".into() };
/// assert_eq!(Fixture::new(None).with(|cx| artifact::read(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn read(cx: &ExecutionContext<'_>, req: ReadRequest) -> Result<ReadResponse, OpError> {
    cx.services.artifacts.reader().read(cx, req)
}
