//! The write side of [`LeetCodeService`](super::LeetCodeService): `write` (create or replace) and
//! `record_outcome`. Replace and outcome run through the one `ArtifactRewriter` path (D-153).

use std::path::Path;

use mda_core::edit::{RecordOutcome, ReplaceExercise};
use mda_core::hash::ContentHash;
use mda_core::leetcode::{
    AttemptEntry, Block, LeetCodeRoundTripGuard, LeetCodeStatus, MAX_LAYOUT_BLOCKS, OutcomeExpect,
    emit::assemble, validate_language,
};

use super::LeetCodeService;
use crate::artifact::{MAX_ARTIFACT_BYTES, leetcode_path, locate};
use crate::artifact_write::{WriteResponse, too_large, written};
use crate::command::ExecutionContext;
use crate::error::leetcode_refused;
use crate::leetcode_create::check_new_path;
use crate::leetcode_outcome::RecordOutcomeRequest;
use crate::leetcode_put::WriteRequest;
use crate::services::artifact::{CaseCollisionRule, TitleCheck};
use crate::{OpError, error};

/// 64 KiB: the largest attempt `code` (Q-47).
const MAX_CODE: usize = 64 * 1024;

fn bad(reason: &str) -> OpError {
    OpError::new(error::OP_BAD_REQUEST).with("reason", reason)
}

/// A supplied layout is hostile when too long or when a raw text holds NUL / U+FEFF (the decoder
/// strips the BOM, so neither can come from a file).
fn check_supplied(l: &[Block]) -> Result<(), OpError> {
    // Byte cap first, summed without building the text.
    if l.len() > MAX_LAYOUT_BLOCKS
        || l.iter().map(|b| b.raw.len() as u64).sum::<u64>() > MAX_ARTIFACT_BYTES
    {
        return Err(bad("layout_too_large"));
    }
    if l.iter().any(|b| b.raw.contains(['\0', '\u{feff}'])) {
        return Err(bad("layout"));
    }
    Ok(())
}

impl LeetCodeService {
    /// `leetcode.write`: no `expectedHash` creates (never clobbers); with it, a hash-checked
    /// replace through the rewriter, the layout derived from disk (Q-78). The assembled text passes
    /// the guard and the size cap before the first byte or directory is written.
    ///
    /// # Examples
    ///
    /// ```
    /// let _ = mda_ops::services::leetcode::LeetCodeService::write;
    /// ```
    pub fn write(
        &self,
        cx: &ExecutionContext<'_>,
        req: WriteRequest,
    ) -> Result<WriteResponse, OpError> {
        if let Some(l) = &req.layout {
            check_supplied(l)?;
        }
        leetcode_path(&req.path)?;
        // D-155: the exercise's H1 is the file stem; refused before any I/O.
        TitleCheck::refuse(&req.path, Some(&req.exercise.title))?;
        let r = locate(cx, &req.path)?;
        if let Some(h) = &req.expected_hash {
            let edit = ReplaceExercise {
                exercise: req.exercise,
                supplied: req.layout,
            };
            return cx.services.artifacts.rewriter().rewrite(cx, &r, h, &edit);
        }
        let rel = Path::new(&r.rel);
        let store = cx.services.stores.store(&r.place.root);
        check_new_path(cx, &r, &req.path)?;
        // Probe first so `file.exists` wins and no assemble work runs; `create_new` stays the
        // atomic authority (a race still ends in `ErrorTranslator::exists_actual`).
        if let Ok(b) = store.read(rel, MAX_ARTIFACT_BYTES) {
            return Err(OpError::new(error::FILE_EXISTS)
                .with("path", &req.path)
                .with("actual", ContentHash::of(&b).as_str()));
        }
        CaseCollisionRule.judge_at(&*store, &r.rel, &req.path, None)?;
        let out = assemble(&req.exercise, req.layout.as_deref()).map_err(leetcode_refused)?;
        LeetCodeRoundTripGuard
            .check_write(&req.exercise, &out)
            .map_err(leetcode_refused)?;
        too_large(&r.virt, out.len())?;
        store.create_new(rel, out.as_bytes()).map_err(|e| {
            let root = &r.place.root;
            cx.services.errors.exists_actual(
                &*cx.services.stores.store(root),
                root,
                rel,
                &req.path,
                e,
            )
        })?;
        Ok(written(r.virt, &out))
    }

    /// `leetcode.record_outcome`: pure request checks first, then one hash-checked, guarded
    /// rewrite; a request that changes nothing writes nothing and returns the current `{path, hash}`.
    ///
    /// # Examples
    ///
    /// ```
    /// let _ = mda_ops::services::leetcode::LeetCodeService::record_outcome;
    /// ```
    pub fn record_outcome(
        &self,
        cx: &ExecutionContext<'_>,
        req: RecordOutcomeRequest,
    ) -> Result<WriteResponse, OpError> {
        let lang = validate_language(&req.language).map_err(|e| bad(e.as_str()))?;
        if req
            .attempt
            .as_ref()
            .is_some_and(|a| a.code.len() > MAX_CODE)
        {
            return Err(bad("code_too_large"));
        }
        if req.solved.is_some() && req.status != LeetCodeStatus::Solved {
            return Err(bad("solved_requires_status"));
        }
        leetcode_path(&req.path)?;
        let r = locate(cx, &req.path)?;
        let RecordOutcomeRequest {
            status,
            solved,
            attempt,
            expected_hash,
            ..
        } = req;
        // Q-43: no `duration` writes no meta, so nothing is expected of the solutions.
        let solved =
            solved.and_then(|s| Some((s.solved_at, s.duration.filter(|d| !d.is_empty())?)));
        let attempt: Option<AttemptEntry> = attempt.map(Into::into);
        let want = OutcomeExpect {
            status,
            solved: solved.map(|(at, d)| (lang.clone(), at, d)),
            attempt: attempt.map(|a| (lang, a)),
        };
        cx.services
            .artifacts
            .rewriter()
            .rewrite(cx, &r, &expected_hash, &RecordOutcome { want })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mda_core::leetcode::BlockKind;

    fn block(raw: String) -> Block {
        Block {
            raw,
            kind: BlockKind::Prose,
            fields: vec![],
        }
    }

    fn reason(l: &[Block]) -> String {
        check_supplied(l).unwrap_err().params["reason"].clone()
    }

    /// Q-78 bounds: the block count and the raw byte sum are refused before any parse or concat.
    #[test]
    fn supplied_layout_is_bounded_by_blocks_and_bytes() {
        let many: Vec<Block> = (0..=MAX_LAYOUT_BLOCKS)
            .map(|_| block(String::new()))
            .collect();
        assert_eq!(reason(&many), "layout_too_large");
        let half = || block("x".repeat(MAX_ARTIFACT_BYTES as usize / 2 + 1));
        let big = [half(), half()];
        assert_eq!(reason(&big), "layout_too_large");
        assert!(check_supplied(&[block("ok".into())]).is_ok());
    }
}

#[cfg(all(test, unix))]
mod hostile {
    use super::*;
    use crate::testing::Fixture;
    use mda_core::leetcode::LeetCodeExercise;

    /// 🔒 A symlink under the LeetCode root pointing outside the vault: refused, the outside file
    /// keeps its bytes (the sink), for both the replace and the outcome path.
    #[test]
    fn symlink_out_of_the_vault_is_refused_and_the_target_is_untouched() {
        let base = std::env::temp_dir().join(format!("mda-lc-symlink-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let vault = base.join("vault");
        std::fs::create_dir_all(vault.join(".obsidian")).unwrap();
        std::fs::create_dir_all(vault.join("LeetCode")).unwrap();
        let outside = base.join("outside.md");
        let bytes = "---\nMDArtifact_Type: LeetCode\n---\nsecret\n";
        std::fs::write(&outside, bytes).unwrap();
        std::os::unix::fs::symlink(&outside, vault.join("LeetCode/link.md")).unwrap();
        let hash = ContentHash::of(bytes.as_bytes()).as_str().to_owned();
        let ctx =
            Fixture::new(Some(crate::Root::new(&vault).unwrap())).with_config_dir(base.join("cfg"));
        let w = WriteRequest {
            path: "LeetCode/link.md".into(),
            exercise: LeetCodeExercise {
                title: "link".into(),
                ..LeetCodeExercise::default()
            },
            layout: None,
            expected_hash: Some(hash.clone()),
        };
        let o = RecordOutcomeRequest {
            path: "LeetCode/link.md".into(),
            expected_hash: hash,
            status: LeetCodeStatus::Solved,
            language: "python".into(),
            solved: None,
            attempt: None,
        };
        let svc = LeetCodeService::new();
        let (a, b) = ctx.with(|cx| (svc.write(cx, w), svc.record_outcome(cx, o)));
        let after = std::fs::read_to_string(&outside).unwrap();
        let _ = std::fs::remove_dir_all(&base);
        assert_eq!(a.unwrap_err().code, "path.outside_root");
        assert_eq!(b.unwrap_err().code, "path.outside_root");
        assert_eq!(after, bytes);
    }
}

#[cfg(test)]
mod title_rule {
    use super::*;
    use crate::leetcode_create::CreateRequest;
    use mda_core::leetcode::{LeetCodeDifficulty, LeetCodeExercise, LeetcodeType};
    use mda_core::ports::ArtifactReader;

    fn wrong(path: &str, hash: Option<String>) -> WriteRequest {
        WriteRequest {
            path: path.into(),
            exercise: LeetCodeExercise {
                title: "Other".into(),
                ..LeetCodeExercise::default()
            },
            layout: None,
            expected_hash: hash,
        }
    }

    /// 🔒 D-155: an exercise whose title is not the stem is refused on create and on replace; the
    /// file is absent / keeps its bytes (the sink).
    #[test]
    fn title_mismatch_is_refused_and_nothing_is_written() {
        crate::services::memory::run("lc-title", |cx, store| {
            let svc = LeetCodeService::new();
            let e = svc.write(cx, wrong("LeetCode/new.md", None)).unwrap_err();
            assert_eq!(e.code, "artifact.title_mismatch");
            assert_eq!(
                (e.params["h1"].as_str(), e.params["stem"].as_str()),
                ("Other", "new")
            );
            assert!(store.read(Path::new("LeetCode/new.md"), 1 << 20).is_err());

            let req = CreateRequest {
                path: "LeetCode/Two_Sum.md".into(),
                leetcode_type: LeetcodeType::Function,
                difficulty: LeetCodeDifficulty::Easy,
                algorithm: None,
                tags: None,
                rules: None,
            };
            let made = svc.create(cx, req).unwrap();
            let before = store
                .read(Path::new("LeetCode/Two_Sum.md"), 1 << 20)
                .unwrap();
            let e = svc
                .write(cx, wrong("LeetCode/Two_Sum.md", Some(made.hash)))
                .unwrap_err();
            assert_eq!(e.code, "artifact.title_mismatch");
            let after = store
                .read(Path::new("LeetCode/Two_Sum.md"), 1 << 20)
                .unwrap();
            assert_eq!(before, after);
        });
    }
}
