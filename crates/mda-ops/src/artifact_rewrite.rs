//! The one rewrite path (X-12): the hash-checked bounded read and the read → check → edit →
//! serialize → replace sequence shared by `artifact.update` and every `vars.*` edit.

use std::path::Path;

use mda_core::document::DocumentParser;
use mda_core::document::DocumentWriter;
use mda_core::error::Refusal;
use mda_core::hash::ContentHash;
use mda_core::model::{ArtifactModel, ParsedArtifact, PayloadKind};
use mda_core::parse::decode;
use mda_core::registry::ArtifactType;
use mda_vault::Root;

use crate::artifact::{MAX_ARTIFACT_BYTES, refuse_no_payload};
use crate::artifact_write::{WriteResponse, map_serialize, max_bytes, not_serializable, written};
use crate::command::ExecutionContext;
use crate::location::Resolved;
use crate::{OpError, error};

/// The file's bytes, read bounded from the physical `rel`, whose hash must be `expected` — checked
/// before anything is parsed, so a file another client changed reports `file.conflict`, not a
/// refusal. Errors name the virtual path (D-1).
pub(crate) fn read_checked_at(
    cx: &ExecutionContext<'_>,
    r: &Resolved,
    expected: &str,
) -> Result<Vec<u8>, OpError> {
    read_checked_in(cx, &r.place.root, &r.rel, &r.virt, expected)
}

fn read_checked_in(
    cx: &ExecutionContext<'_>,
    root: &Root,
    rel: &str,
    path: &str,
    expected: &str,
) -> Result<Vec<u8>, OpError> {
    let bytes = cx
        .services
        .stores
        .store(root)
        .read(Path::new(rel), MAX_ARTIFACT_BYTES)
        .map_err(|e| cx.services.errors.at_virtual(e, root, path))?;
    let actual = ContentHash::of(&bytes);
    if actual.as_str() != expected {
        return Err(OpError::new(error::FILE_CONFLICT)
            .with("path", path)
            .with("expected", expected)
            .with("actual", actual.as_str()));
    }
    Ok(bytes)
}

/// The pre-write half of the rewrite path (X-12) on a resolved location: read bounded → hash check
/// → refuse varsError → `edit` → layout guards → serialize + guard; returns the text to write.
/// Physical read, virtual parse (the type) and errors. `err_path` names the file in serialize/size
/// errors (differs from the source for `artifact.rename`).
pub(crate) fn prepare_at(
    cx: &ExecutionContext<'_>,
    r: &Resolved,
    err_path: &str,
    expected: &str,
    edit: impl FnOnce(ParsedArtifact) -> Result<ArtifactModel, OpError>,
) -> Result<String, OpError> {
    prepare_in(cx, &r.place.root, &r.rel, &r.virt, err_path, expected, edit)
}

fn prepare_in(
    cx: &ExecutionContext<'_>,
    root: &Root,
    rel: &str,
    src: &str,
    err_path: &str,
    expected: &str,
    edit: impl FnOnce(ParsedArtifact) -> Result<ArtifactModel, OpError>,
) -> Result<String, OpError> {
    let bytes = read_checked_in(cx, root, rel, src, expected)?;
    let content = decode(&bytes);
    let cur = DocumentParser::new().parse(&content, src);
    refuse_no_payload(&cur, &content, src)?;
    let flagged = cur.layout.payload == PayloadKind::Flags;
    let fm = &cur.frontmatter;
    let paths = fm.index == Some(true) && fm.paths.as_ref().is_some_and(|p| !p.is_empty());
    // A Variables file's content is its vks fence (spec §3): flags there cannot be written back.
    if flagged && fm.artifact_type == ArtifactType::Variables {
        return Err(not_serializable(Refusal::Flagged));
    }
    if cur.vars_error.is_some() || cur.blocks.iter().any(|b| b.vars_error.is_some()) {
        return Err(OpError::new(error::ARTIFACT_VARS_INVALID).with("path", src));
    }
    let model = edit(cur)?;
    // Data-loss protection: a model that says `fence` for a flagged file (or has no `paths` for an
    // index) would silently drop the notes, flags or `paths`: refused, the file unchanged (W-7).
    if flagged && model.layout.payload != PayloadKind::Flags {
        return Err(not_serializable(Refusal::Flagged));
    }
    if paths && model.paths.is_empty() {
        return Err(not_serializable(Refusal::Index));
    }
    DocumentWriter::new()
        .write(&model, max_bytes())
        .map_err(|e| map_serialize(e, err_path))
}

/// The one rewrite path (X-12): [`prepare_at`] then replace, on a resolved location (physical
/// `rel`, virtual answer). Shared by `artifact.update` and every `vars.*` edit, so lossy UTF-8
/// (#35), no BOM (#36) and legacy → YAML (W-3) hold for all of them; a flagged or index file is
/// rewritten when the model carries its layout / `paths` (spec §7.6).
pub(crate) fn rewrite_at(
    cx: &ExecutionContext<'_>,
    r: &Resolved,
    expected: &str,
    edit: impl FnOnce(ParsedArtifact) -> Result<ArtifactModel, OpError>,
) -> Result<WriteResponse, OpError> {
    rewrite_in(cx, &r.place.root, &r.rel, &r.virt, expected, edit)
}

fn rewrite_in(
    cx: &ExecutionContext<'_>,
    root: &Root,
    rel: &str,
    path: &str,
    expected: &str,
    edit: impl FnOnce(ParsedArtifact) -> Result<ArtifactModel, OpError>,
) -> Result<WriteResponse, OpError> {
    let text = prepare_in(cx, root, rel, path, path, expected, edit)?;
    cx.services
        .stores
        .store(root)
        .replace(
            Path::new(rel),
            text.as_bytes(),
            &ContentHash::from_hex(expected),
            MAX_ARTIFACT_BYTES,
        )
        .map_err(|e| cx.services.errors.at_virtual(e, root, path))?;
    Ok(written(path.to_owned(), &text))
}

#[cfg(test)]
mod tests {
    use mda_core::document::DocumentMapper;
    use mda_core::hash::ContentHash;
    use mda_core::ports::{ArtifactReader, FileWriter};

    use super::*;
    use crate::artifact::{ReadRequest, read};
    use crate::services::memory::run;

    const NOTE: &str = "---\nMDArtifact_Type: Snippet\ntitle: Seeded\n---\n\n```sh\necho hi\n```\n";

    #[test]
    fn read_op_reads_the_seeded_memory_note_not_the_disk() {
        run("read", |cx, store| {
            store
                .create_new("Snippets/a.md".as_ref(), NOTE.as_bytes())
                .unwrap();
            let r = read(
                cx,
                ReadRequest {
                    path: "Snippets/a.md".into(),
                },
            )
            .unwrap();
            assert_eq!(r.artifact.frontmatter.title.as_deref(), Some("Seeded"));
            assert_eq!(r.hash, ContentHash::of(NOTE.as_bytes()).as_str());
        });
    }

    #[test]
    fn rewrite_replaces_in_the_memory_store_and_conflict_names_the_virtual_path() {
        run("rewrite", |cx, store| {
            store
                .create_new("Snippets/a.md".as_ref(), NOTE.as_bytes())
                .unwrap();
            let r = crate::artifact::locate_generic(cx, "Snippets/a.md").unwrap();
            let e =
                rewrite_at(cx, &r, "stale", |cur| Ok(DocumentMapper.model_of(&cur))).unwrap_err();
            assert_eq!(
                (e.code, e.params["path"].as_str()),
                ("file.conflict", "Snippets/a.md")
            );
            let h = ContentHash::of(NOTE.as_bytes());
            rewrite_at(cx, &r, h.as_str(), |cur| {
                let mut m = DocumentMapper.model_of(&cur);
                m.title = "Changed".into();
                Ok(m)
            })
            .unwrap();
            let now = store.read("Snippets/a.md".as_ref(), 1 << 20).unwrap();
            assert!(String::from_utf8(now).unwrap().contains("title: Changed"));
        });
    }
}
