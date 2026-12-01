//! `artifact.tree`: one level of a type directory.

use std::path::Path;

use mda_core::parse::decode;
use mda_core::ports::StoreError;
use mda_core::registry::{ArtifactType, Format};

use super::load::{load_at, read_at};
use super::paths::{bad_path, no_dot_below_root, segments};
use super::{LeetCodeTree, TreeError, TreeFile, TreeRequest, TreeResponse};
use crate::command::ExecutionContext;
use crate::location::{Place, Resolved, resolve};
use crate::{OpError, error};

/// `artifact.tree`: one level of a type directory.
///
/// # Examples
///
/// ```
/// use mda_ops::{Ctx, artifact, ArtifactType};
/// let req = artifact::TreeRequest { artifact_type: ArtifactType::Snippet, dir: None };
/// assert!(mda_ops::command::with_ctx(&Ctx::new(None), |cx| artifact::tree(cx, req)).is_err());
/// ```
pub fn tree(cx: &ExecutionContext<'_>, req: TreeRequest) -> Result<TreeResponse, OpError> {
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
        Err(StoreError::NotFound { .. }) if req.dir.is_none() => return Ok(TreeResponse::default()),
        Err(e) => return Err(cx.services.errors.at_virtual(e, root, &virt)),
    };
    let visible = |n: &String| place.base.is_some() || !n.starts_with('.');
    // ponytail: every file is parsed per call; cache only if a real vault proves slow (E-11)
    let files = listing
        .files
        .iter()
        .filter(|f| visible(f))
        .map(|f| tree_file(cx, ty, &place, &rel, &virt, f))
        .collect();
    Ok(TreeResponse {
        dirs: listing.dirs.into_iter().filter(visible).collect(),
        files,
    })
}

fn tree_file(
    cx: &ExecutionContext<'_>,
    ty: ArtifactType,
    place: &Place,
    rel: &str,
    virt: &str,
    file: &str,
) -> TreeFile {
    let path = format!("{virt}/{file}");
    let name = file.strip_suffix(".md").unwrap_or(file).to_owned();
    let phys = if rel.is_empty() {
        file.to_owned()
    } else {
        format!("{rel}/{file}")
    };
    let r = Resolved {
        ty,
        place: place.clone(),
        rel: phys,
        virt: path.clone(),
    };
    if ty.info().format == Format::LeetCode {
        return leetcode_row(cx, &r, path, name);
    }
    match load_at(cx, &r).map(|r| r.artifact) {
        Ok(a) => TreeFile {
            path,
            name,
            title: a.frontmatter.title,
            description: a.frontmatter.description,
            tags: a.frontmatter.tags,
            leetcode: None,
            error: None,
        },
        Err(e) => err_row(path, name, e.code),
    }
}

fn err_row(path: String, name: String, code: &'static str) -> TreeFile {
    TreeFile {
        path,
        name,
        title: None,
        description: None,
        tags: None,
        leetcode: None,
        error: Some(TreeError { code }),
    }
}

/// A LeetCode row: `read_at` bytes (bounded), decoded, then the frontmatter-only `summary`;
/// a non-exercise carries only the error (no title/tags leak).
fn leetcode_row(cx: &ExecutionContext<'_>, r: &Resolved, path: String, name: String) -> TreeFile {
    let src = match read_at(cx, r) {
        Ok(b) => decode(&b),
        Err(e) => return err_row(path, name, e.code),
    };
    if !mda_core::leetcode::is_exercise(&src) {
        return err_row(path, name, error::LEETCODE_NOT_EXERCISE);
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
