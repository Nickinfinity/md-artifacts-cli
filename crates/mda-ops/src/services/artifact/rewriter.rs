//! Rewriting one artifact through a [`DocumentEdit`].

use std::path::Path;

use mda_core::document::{DocumentParser, DocumentWriter};
use mda_core::edit::{DocumentEdit, EditContext, EditError, EditMode, Edited};
use mda_core::error::Refusal;
use mda_core::hash::ContentHash;
use mda_core::model::PayloadKind;
use mda_core::parse::decode;
use mda_core::registry::{ArtifactType, Format};

use super::{GENERIC_REWRITE, LEETCODE_REWRITE, RewritePolicy, TitleCheck};
use crate::artifact::{MAX_ARTIFACT_BYTES, bad_path};
use crate::artifact_write::{
    WriteResponse, map_patch, map_serialize, max_bytes, not_serializable, written,
};
use crate::command::ExecutionContext;
use crate::events::DomainEvent;
use crate::location::Resolved;
use crate::{OpError, error};

/// The one rewrite path: read, hash-check, refuse, edit, serialize, guard, replace. Pattern:
/// Template Method (two branches by `EditMode`: `Model` gets the model refusals, `Bytes` only the
/// no-payload refusal and the post-bound).
///
/// # Examples
///
/// ```
/// let _s = mda_ops::services::artifact::ArtifactRewriter;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct ArtifactRewriter;

impl ArtifactRewriter {
    /// Read the file at `r`, checking its hash against `expected` — before anything is parsed, so
    /// a file another client changed reports `file.conflict`, not a refusal.
    pub fn read_checked(
        &self,
        cx: &ExecutionContext<'_>,
        r: &Resolved,
        expected: &str,
    ) -> Result<Vec<u8>, OpError> {
        let root = &r.place.root;
        let bytes = cx
            .services
            .stores
            .store(root)
            .read(Path::new(&r.rel), MAX_ARTIFACT_BYTES)
            .map_err(|e| cx.services.errors.at_virtual(e, root, &r.virt))?;
        let actual = ContentHash::of(&bytes);
        if actual.as_str() != expected {
            return Err(OpError::new(error::FILE_CONFLICT)
                .with("path", &r.virt)
                .with("expected", expected)
                .with("actual", actual.as_str()));
        }
        Ok(bytes)
    }

    /// Read, check, edit and serialize; the new content, nothing written. `err_path` names the
    /// file in serialize / size errors (differs from the source for `artifact.rename`).
    pub fn prepare(
        &self,
        cx: &ExecutionContext<'_>,
        r: &Resolved,
        err_path: &str,
        expected: &str,
        edit: &dyn DocumentEdit,
    ) -> Result<String, OpError> {
        match self.run_edit(cx, r, err_path, expected, edit)? {
            Prepared::Text(t) => Ok(t),
            // Renamer edits never return `Unchanged`.
            Prepared::Unchanged => Err(OpError::new(crate::error::OP_INTERNAL)),
        }
    }

    fn run_edit(
        &self,
        cx: &ExecutionContext<'_>,
        r: &Resolved,
        err_path: &str,
        expected: &str,
        edit: &dyn DocumentEdit,
    ) -> Result<Prepared, OpError> {
        let policy: &dyn RewritePolicy = if r.ty.info().format == Format::LeetCode {
            &LEETCODE_REWRITE
        } else {
            &GENERIC_REWRITE
        };
        let src = r.virt.as_str();
        let bytes = self.read_checked(cx, r, expected)?;
        // Lossy like Obsidian's own save: invalid UTF-8 becomes U+FFFD (decision #35).
        let content = decode(&bytes);
        let cur = DocumentParser::new().parse(&content, src);
        policy.pre_refuse(&cur, &content, src)?;
        let flagged = cur.layout.payload == PayloadKind::Flags;
        let fm = &cur.frontmatter;
        if edit.mode() == EditMode::Model {
            // A Variables file's content is its vks fence (spec §3): flags cannot be written back.
            if flagged && fm.artifact_type == ArtifactType::Variables {
                return Err(not_serializable(Refusal::Flagged));
            }
            if cur.vars_error.is_some() || cur.blocks.iter().any(|b| b.vars_error.is_some()) {
                return Err(OpError::new(error::ARTIFACT_VARS_INVALID).with("path", src));
            }
        }
        let cx_edit = EditContext {
            parsed: &cur,
            content: &content,
            path: src,
            max: max_bytes(),
        };
        let edited = edit.apply(&cx_edit).map_err(|e| map_edit(e, src))?;
        debug_assert_eq!(
            edit.mode() == EditMode::Model,
            matches!(edited, Edited::Model(_)),
            "an edit's mode() must agree with the variant it returns"
        );
        match edited {
            Edited::Unchanged => Ok(Prepared::Unchanged),
            Edited::Bytes(text) => {
                // The outgoing H1 of a surgical edit is the one in the patched bytes.
                if policy.check_title() {
                    let h1 = policy.h1_of(&text, err_path);
                    TitleCheck::refuse(err_path, h1.as_deref())?;
                }
                Ok(Prepared::Text(text))
            }
            Edited::Model(model) => {
                // Data-loss protection: a model that says `fence` for a flagged file would
                // silently drop its notes and flags (W-7).
                if flagged && model.layout.payload != PayloadKind::Flags {
                    return Err(not_serializable(Refusal::Flagged));
                }
                let text = DocumentWriter::new()
                    .write(&model, max_bytes())
                    .map_err(|e| map_serialize(e, err_path))?;
                if policy.check_title() {
                    TitleCheck::refuse(err_path, Some(&model.title))?;
                }
                Ok(Prepared::Text(text))
            }
        }
    }

    /// `prepare`, then replace the file (hash-checked) and publish `ArtifactWritten`.
    pub fn rewrite(
        &self,
        cx: &ExecutionContext<'_>,
        r: &Resolved,
        expected: &str,
        edit: &dyn DocumentEdit,
    ) -> Result<WriteResponse, OpError> {
        let text = match self.run_edit(cx, r, &r.virt, expected, edit)? {
            Prepared::Text(t) => t,
            // The hash was checked by `read_checked`, so `expected` is the raw bytes' hash.
            Prepared::Unchanged => {
                return Ok(WriteResponse {
                    path: r.virt.clone(),
                    hash: expected.to_owned(),
                    warnings: vec![],
                });
            }
        };
        let root = &r.place.root;
        cx.services
            .stores
            .store(root)
            .replace(
                Path::new(&r.rel),
                text.as_bytes(),
                &ContentHash::from_hex(expected),
                MAX_ARTIFACT_BYTES,
            )
            .map_err(|e| cx.services.errors.at_virtual(e, root, &r.virt))?;
        let out = written(r.virt.clone(), &text);
        cx.services.events.publish(
            &DomainEvent::ArtifactWritten {
                path: out.path.clone(),
                hash: out.hash.clone(),
            },
            cx,
        );
        Ok(out)
    }
}

/// What `run_edit` yields: new text, or the edit changed nothing.
enum Prepared {
    Text(String),
    Unchanged,
}

/// An edit refusal as an op error; the variants that need the path are mapped here (D-112).
fn map_edit(e: EditError, path: &str) -> OpError {
    match e {
        EditError::Patch(p) => map_patch(p),
        EditError::WrongType(_) => bad_path(path),
        EditError::TooLarge { size } => OpError::new(error::FILE_TOO_LARGE)
            .with("path", path)
            .with("size", size.to_string())
            .with("max", MAX_ARTIFACT_BYTES.to_string()),
        other => other.into(),
    }
}

#[cfg(test)]
mod tests {
    use mda_core::document::DocumentMapper;
    use mda_core::edit::UpdateDocument;
    use mda_core::hash::ContentHash;
    use mda_core::ports::{ArtifactReader, FileWriter};

    use super::*;
    use crate::services::memory::run;

    const NOTE: &str = "---\nMDArtifact_Type: Snippet\n---\n# a\n\n```sh\necho hi\n```\n";

    #[test]
    fn rewrite_replaces_in_the_memory_store_and_conflict_names_the_virtual_path() {
        run("rewriter", |cx, store| {
            store
                .create_new("Snippets/a.md".as_ref(), NOTE.as_bytes())
                .unwrap();
            let r = crate::artifact::locate_generic(cx, "Snippets/a.md").unwrap();
            let parsed = DocumentParser::new().parse(NOTE, "Snippets/a.md");
            let mut model = DocumentMapper.model_of(&parsed);
            let rw = ArtifactRewriter;
            let e = rw
                .rewrite(
                    cx,
                    &r,
                    "stale",
                    &UpdateDocument {
                        model: model.clone(),
                    },
                )
                .unwrap_err();
            assert_eq!(
                (e.code, e.params["path"].as_str()),
                ("file.conflict", "Snippets/a.md")
            );
            model.description = "Changed".into();
            let h = ContentHash::of(NOTE.as_bytes());
            rw.rewrite(cx, &r, h.as_str(), &UpdateDocument { model })
                .unwrap();
            let now = store.read("Snippets/a.md".as_ref(), 1 << 20).unwrap();
            assert!(String::from_utf8(now).unwrap().contains("Changed"));
        });
    }

    /// A test-local edit on a LeetCode file.
    struct Fixed(Result<Edited, ()>, EditMode);

    impl DocumentEdit for Fixed {
        fn mode(&self) -> EditMode {
            self.1
        }
        fn apply(&self, _: &EditContext<'_>) -> Result<Edited, EditError> {
            match &self.0 {
                Ok(Edited::Bytes(t)) => Ok(Edited::Bytes(t.clone())),
                _ => Ok(Edited::Unchanged),
            }
        }
    }

    const LC: &[u8] = b"---\nMDArtifact_Type: LeetCode\n---\n# Not the stem\n\nprose\n";

    fn lc(
        cx: &ExecutionContext<'_>,
        store: &mda_core::ports::memory::MemoryArtifactStore,
        raw: &[u8],
    ) -> Resolved {
        store.create_new("LeetCode/a.md".as_ref(), raw).unwrap();
        crate::artifact::locate(cx, "LeetCode/a.md").unwrap()
    }

    #[test]
    fn unchanged_writes_nothing_and_answers_the_raw_hash() {
        // incl. invalid UTF-8: the hash is of the raw bytes, not the lossy decode
        for raw in [LC.to_vec(), [LC, b"\xff\xfe"].concat()] {
            run("rw-unchanged", |cx, store| {
                let r = lc(cx, store, &raw);
                let h = ContentHash::of(&raw);
                let out = ArtifactRewriter
                    .rewrite(
                        cx,
                        &r,
                        h.as_str(),
                        &Fixed(Ok(Edited::Unchanged), EditMode::Bytes),
                    )
                    .unwrap();
                assert_eq!(
                    (out.path.as_str(), out.hash.as_str()),
                    ("LeetCode/a.md", h.as_str())
                );
                assert!(out.warnings.is_empty());
                assert_eq!(store.read("LeetCode/a.md".as_ref(), 1 << 20).unwrap(), raw);
            });
        }
    }

    #[test]
    fn bytes_on_a_leetcode_file_are_title_checked() {
        run("rw-title", |cx, store| {
            let r = lc(cx, store, LC);
            let h = ContentHash::of(LC);
            let new = "---\nMDArtifact_Type: LeetCode\n---\n# Still not the stem\n\nprose\n";
            let edit = Fixed(Ok(Edited::Bytes(new.into())), EditMode::Bytes);
            let e = ArtifactRewriter
                .rewrite(cx, &r, h.as_str(), &edit)
                .unwrap_err();
            assert_eq!(e.code, "artifact.title_mismatch");
            let now = store.read("LeetCode/a.md".as_ref(), 1 << 20).unwrap();
            assert_eq!(now, LC);
        });
    }

    /// 🔒 A LeetCode-location file whose discriminator is not `LeetCode` is never edited.
    #[test]
    fn hostile_non_exercise_is_refused_and_the_store_is_unchanged() {
        let raw = b"---\nMDArtifact_Type: Snippet\n---\n# a\n\n```sh\necho\n```\n";
        run("rw-hostile", |cx, store| {
            let r = lc(cx, store, raw);
            let h = ContentHash::of(raw);
            let e = ArtifactRewriter
                .rewrite(
                    cx,
                    &r,
                    h.as_str(),
                    &Fixed(Ok(Edited::Bytes("pwn".into())), EditMode::Bytes),
                )
                .unwrap_err();
            assert_eq!(
                (e.code, e.params["path"].as_str()),
                ("leetcode.not_exercise", "LeetCode/a.md")
            );
            assert_eq!(store.read("LeetCode/a.md".as_ref(), 1 << 20).unwrap(), raw);
        });
    }
}
