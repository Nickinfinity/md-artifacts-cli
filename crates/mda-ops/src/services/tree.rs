//! The `artifact.tree` use-case (W9): list one level, summarise each row.

use std::path::Path;

use mda_core::parse::decode;
use mda_core::ports::StoreError;
use mda_core::registry::Format;

use crate::artifact::{LeetCodeTree, TreeError, TreeFile, TreeRequest, TreeResponse};
use crate::artifact::{bad_path, load_at, no_dot_below_root, read_at, segments};
use crate::command::ExecutionContext;
use crate::location::{Resolved, resolve};
use crate::{ArtifactType, OpError, error};

/// Summarises one directory entry as a tree row. Pattern: Strategy (row summary).
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_ops::services::tree::TreeEntrySummarizer) {}
/// ```
pub trait TreeEntrySummarizer: Sync {
    /// The row of the file `name` at `path` under `r`.
    fn summarize(
        &self,
        cx: &ExecutionContext<'_>,
        r: &Resolved,
        path: String,
        name: String,
    ) -> TreeFile;
}

/// A generic artifact row (its `load_at` summary). Pattern: Strategy (concrete).
///
/// # Examples
///
/// ```
/// let _ = mda_ops::services::tree::GenericSummary;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct GenericSummary;

impl TreeEntrySummarizer for GenericSummary {
    fn summarize(
        &self,
        cx: &ExecutionContext<'_>,
        r: &Resolved,
        path: String,
        name: String,
    ) -> TreeFile {
        match load_at(cx, r).map(|r| r.artifact) {
            Ok(a) => TreeFile {
                path,
                name,
                title: a.frontmatter.title,
                description: a.frontmatter.description,
                tags: a.frontmatter.tags,
                leetcode: None,
                error: None,
            },
            Err(e) => ErrorRow { code: e.code }.summarize(cx, r, path, name),
        }
    }
}

/// A LeetCode row: `read_at` bytes (bounded), decoded, then the frontmatter-only `summary`;
/// a non-exercise carries only the error (no title/tags leak). Pattern: Strategy (concrete).
///
/// # Examples
///
/// ```
/// let _ = mda_ops::services::tree::LeetCodeSummary;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct LeetCodeSummary;

impl TreeEntrySummarizer for LeetCodeSummary {
    fn summarize(
        &self,
        cx: &ExecutionContext<'_>,
        r: &Resolved,
        path: String,
        name: String,
    ) -> TreeFile {
        let src = match read_at(cx, r) {
            Ok(b) => decode(&b),
            Err(e) => return ErrorRow { code: e.code }.summarize(cx, r, path, name),
        };
        if !mda_core::leetcode::is_exercise(&src) {
            let row = ErrorRow {
                code: error::LEETCODE_NOT_EXERCISE,
            };
            return row.summarize(cx, r, path, name);
        }
        let s = mda_core::leetcode::summary(&src);
        TreeFile {
            path,
            name,
            title: Some(s.title).filter(|t| !t.is_empty()),
            description: None,
            tags: Some(s.tags).filter(|t| !t.is_empty()),
            leetcode: Some(LeetCodeTree {
                leetcode_type: s.leetcode_type,
                difficulty: s.difficulty,
                status: s.status,
                algorithm: s.algorithm,
            }),
            error: None,
        }
    }
}

/// The row of a file that cannot be read. Pattern: Null Object (a summary that is an error row).
///
/// # Examples
///
/// ```
/// let _ = mda_ops::services::tree::ErrorRow { code: "file.too_large" };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct ErrorRow {
    pub code: &'static str,
}

impl TreeEntrySummarizer for ErrorRow {
    fn summarize(
        &self,
        _cx: &ExecutionContext<'_>,
        _r: &Resolved,
        path: String,
        name: String,
    ) -> TreeFile {
        TreeFile {
            path,
            name,
            title: None,
            description: None,
            tags: None,
            leetcode: None,
            error: Some(TreeError { code: self.code }),
        }
    }
}

static GENERIC: GenericSummary = GenericSummary;
static LEETCODE: LeetCodeSummary = LeetCodeSummary;

/// Lists one level of a type directory. Pattern: Facade (tree use-case).
///
/// # Examples
///
/// ```
/// let _ = mda_ops::services::tree::TreeLister::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct TreeLister;

impl TreeLister {
    /// The (stateless) facade.
    pub const fn new() -> Self {
        Self
    }

    /// `artifact.tree`.
    pub fn list(
        &self,
        cx: &ExecutionContext<'_>,
        req: TreeRequest,
    ) -> Result<TreeResponse, OpError> {
        let ty = req.artifact_type;
        let place = resolve(cx, ty)?;
        let root = &place.root;
        if let Some(d) = &req.dir {
            segments(d).map_err(|()| bad_path(d))?;
            // Root location: `.obsidian` and friends are not a type's files (D-13).
            if place.base.is_none() && d.split('/').any(|s| s.starts_with('.')) {
                return Err(bad_path(d));
            }
        }
        let join = |base: Option<&str>| match (base, &req.dir) {
            (Some(b), Some(d)) => format!("{b}/{d}"),
            (Some(b), None) => b.to_owned(),
            (None, Some(d)) => d.clone(),
            (None, None) => String::new(),
        };
        let (rel, virt) = (join(place.base.as_deref()), join(Some(ty.info().dir)));
        no_dot_below_root(cx, &place, &rel, &virt)?;
        let listing = match cx.services.stores.store(root).list(Path::new(&rel)) {
            Ok(l) => l,
            // A fresh vault has no type directories yet (TS parity).
            Err(StoreError::NotFound { .. }) if req.dir.is_none() => {
                return Ok(TreeResponse::default());
            }
            Err(e) => return Err(cx.services.errors.at_virtual(e, root, &virt)),
        };
        let root_dot_ok = place.base.is_some();
        let visible = |n: &String| root_dot_ok || !n.starts_with('.');
        let summarizer = self.summarizer(ty);
        let dir = Resolved {
            ty,
            place,
            rel: rel.to_string(),
            virt: virt.to_string(),
        };
        // ponytail: every file is parsed per call; cache only if a real vault proves slow (E-11)
        let files = listing
            .files
            .iter()
            .filter(|f| visible(f))
            .map(|f| Self::row(cx, summarizer, &dir, f))
            .collect();
        Ok(TreeResponse {
            dirs: listing.dirs.into_iter().filter(visible).collect(),
            files,
        })
    }

    /// One row: the file `file` under the listed directory `dir`.
    fn row(
        cx: &ExecutionContext<'_>,
        summarizer: &dyn TreeEntrySummarizer,
        dir: &Resolved,
        file: &str,
    ) -> TreeFile {
        let path = format!("{}/{file}", dir.virt);
        let name = file.strip_suffix(".md").unwrap_or(file).to_owned();
        let phys = if dir.rel.is_empty() {
            file.to_owned()
        } else {
            format!("{}/{file}", dir.rel)
        };
        let r = Resolved {
            ty: dir.ty,
            place: dir.place.clone(),
            rel: phys,
            virt: path.clone(),
        };
        summarizer.summarize(cx, &r, path, name)
    }

    /// The summarizer for `ty`'s rows (LeetCode by `Format`, before any load).
    pub fn summarizer(&self, ty: ArtifactType) -> &'static dyn TreeEntrySummarizer {
        if ty.info().format == Format::LeetCode {
            &LEETCODE
        } else {
            &GENERIC
        }
    }
}
