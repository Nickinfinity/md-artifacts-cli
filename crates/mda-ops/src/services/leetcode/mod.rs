//! The LeetCode use-cases (W11, D-157): read, create, write, record, summary, issues.

use std::collections::BTreeMap;
use std::path::Path;

use mda_core::error::BadField;
use mda_core::hash::ContentHash;
use mda_core::leetcode::{
    self, Discriminator, LayoutRefusal, LeetCodeSummary, SkeletonBuilder, discriminator,
    frontmatter_rules, is_exercise, layout, validate_scalar, validate_tag,
};
use mda_core::parse::decode;
use mda_core::validate::{Finding, Severity};

use crate::artifact::{leetcode_path, locate, read_at};
use crate::artifact_write::{WriteResponse, too_large, written};
use crate::command::ExecutionContext;
use crate::leetcode::{ReadRequest, ReadResponse};
use crate::leetcode_create::{CreateRequest, check_new_path};
use crate::services::artifact::{CaseCollisionRule, TitleCheck};
use crate::{OpError, error};

mod write;

/// The LeetCode use-cases as one entry. Pattern: Facade (over the stores, the rewriter and the
/// LeetCode payload; reached through `cx.services`).
///
/// # Examples
///
/// ```
/// let _s = mda_ops::services::leetcode::LeetCodeService::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct LeetCodeService;

impl LeetCodeService {
    /// The service (no constructor dependencies).
    pub const fn new() -> Self {
        Self
    }

    /// `leetcode.read`: the path rule runs before any I/O; the file is read once (bounded), hashed
    /// as bytes, then decoded (BOM) for the discriminator check and the parse.
    ///
    /// # Examples
    ///
    /// ```
    /// let _ = mda_ops::services::leetcode::LeetCodeService::read;
    /// ```
    pub fn read(
        &self,
        cx: &ExecutionContext<'_>,
        req: ReadRequest,
    ) -> Result<ReadResponse, OpError> {
        leetcode_path(&req.path)?;
        let r = locate(cx, &req.path)?;
        let bytes = read_at(cx, &r)?;
        let hash = ContentHash::of(&bytes).as_str().to_owned();
        let text = decode(&bytes);
        if !is_exercise(&text) {
            return Err(OpError::new(error::LEETCODE_NOT_EXERCISE).with("path", r.virt));
        }
        let layout = if req.layout {
            Some(layout(&text).map_err(|LayoutRefusal::TooManyBlocks| {
                OpError::new(error::OP_BAD_REQUEST).with("reason", "layout_too_large")
            })?)
        } else {
            None
        };
        Ok(ReadResponse {
            exercise: leetcode::parse(&text),
            hash,
            layout,
        })
    }

    /// `leetcode.create` (skeleton only): field checks before any I/O, then the path rule;
    /// never overwrites (`file.exists` carries `actual`).
    ///
    /// # Examples
    ///
    /// ```
    /// let _ = mda_ops::services::leetcode::LeetCodeService::create;
    /// ```
    pub fn create(
        &self,
        cx: &ExecutionContext<'_>,
        req: CreateRequest,
    ) -> Result<WriteResponse, OpError> {
        let bad = |f: BadField| OpError::new(error::OP_BAD_REQUEST).with("reason", f.as_str());
        if let Some(t) = &req.algorithm {
            validate_scalar(t).map_err(bad)?;
        }
        for t in req.tags.iter().flatten() {
            validate_tag(t).map_err(bad)?;
        }
        leetcode_path(&req.path)?;
        let r = locate(cx, &req.path)?;
        check_new_path(cx, &r, &req.path)?;
        let path = req.path.clone();
        let rules = req.rules.clone();
        let text = SkeletonBuilder::new(req.into()).with_rules(rules).build();
        too_large(&path, text.len())?;
        let rel = Path::new(&r.rel);
        let store = cx.services.stores.store(&r.place.root);
        CaseCollisionRule.judge_at(&*store, &r.rel, &path, None)?;
        store.create_new(rel, text.as_bytes()).map_err(|e| {
            let root = &r.place.root;
            cx.services
                .errors
                .exists_actual(&*cx.services.stores.store(root), root, rel, &path, e)
        })?;
        Ok(written(path, &text))
    }

    /// The tree summary of an exercise (`None`: not an exercise).
    ///
    /// # Examples
    ///
    /// ```
    /// let s = mda_ops::services::leetcode::LeetCodeService::new();
    /// assert!(s.summary("# note\n").is_none());
    /// ```
    pub fn summary(&self, src: &str) -> Option<LeetCodeSummary> {
        is_exercise(src).then(|| leetcode::summary(src))
    }

    /// The `vault.validate` findings of an exercise file: no generic `vars.*` checks. `Other` is
    /// rule 3 from `frontmatter_rules`, `Absent` is not an exercise.
    ///
    /// # Examples
    ///
    /// ```
    /// let s = mda_ops::services::leetcode::LeetCodeService::new();
    /// assert_eq!(s.issues("LeetCode/a.md", "# a\n")[0].code, "leetcode.not_exercise");
    /// ```
    pub fn issues(&self, path: &str, content: &str) -> Vec<Finding> {
        let f = |code, params, severity| Finding {
            code,
            severity,
            params,
        };
        let w = |c: &'static str, p| f(c, p, Severity::Warning);
        let mut v = Vec::new();
        match discriminator(content) {
            Discriminator::Absent => v.push(w(error::LEETCODE_NOT_EXERCISE, BTreeMap::new())),
            Discriminator::Other(_) | Discriminator::Exact => {
                for r in frontmatter_rules(content) {
                    v.push(f(r.code, r.params, Severity::Error));
                }
                // Q-17: the parser's warnings; the H1 is the stem (a missing H1 reads as "").
                let ex = leetcode::parse(content);
                if let Some(e) = TitleCheck::warning(path, Some(&ex.title)) {
                    v.push(w(e.code, e.params));
                }
                for r in ex.warnings {
                    v.push(w(r.code, r.params));
                }
            }
        }
        v
    }
}
