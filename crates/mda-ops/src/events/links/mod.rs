//! The template-index links that point at a vault path (spec §14.3). `artifact.rename` reports them as
//! `rename.index_link` warnings; with `updateLinks` it rewrites each linking index's link targets
//! instead (D-34…D-40), file by file, after the move and after the whole scan.

use std::collections::HashSet;
use std::path::Path;

use mda_core::document::DocumentParser;
use mda_core::document::Patcher;
use mda_core::hash::ContentHash;
use mda_core::index::{DeliverableFactory, LinkResolver};
use mda_core::kinds::KindRegistry;
use mda_core::parse::decode;
use mda_core::ports::{StoreError, WalkMode};
use mda_core::registry::type_for_dir;

use crate::OpError;
use crate::artifact::MAX_ARTIFACT_BYTES;
use crate::artifact_rename::UpdatedIndex;
use crate::command::ExecutionContext;
use crate::error::{RENAME_INDEX_LINK, RENAME_LINK_UPDATE_FAILED, RENAME_LINKS_UNCHECKED};
use crate::location::{Place, map};

/// A scan visitor: one `.md` file's virtual-less physical path and its bytes or read error.
type Visit<'v> = dyn FnMut(&str, Result<Vec<u8>, StoreError>) + 'v;

/// One linking index found by the scan: its bytes as read (the write's hash check), the distinct raw
/// links to the old path, and how many link steps match (undeduped: it sizes the rewrite).
struct Hit {
    /// Virtual path (what clients see); `phys` is the vault-relative file.
    rel: String,
    phys: String,
    bytes: Vec<u8>,
    links: Vec<String>,
    matches: usize,
}

/// What the walk found; `unchecked` is the `rename.links_unchecked` warning of a walk that stopped early.
struct Scan {
    hits: Vec<Hit>,
    unchecked: Option<OpError>,
}

/// Virtual `<TypeDir>/<rest>` of the vault-relative physical `phys` in `place` (D-1).
fn to_virt(place: &Place, ty_dir: &str, phys: &str) -> Option<String> {
    let rest = match place.base.as_deref() {
        Some(b) => phys.strip_prefix(b)?.strip_prefix('/')?,
        None => phys,
    };
    Some(format!("{ty_dir}/{rest}"))
}

/// The walk start of a place: its base, or exactly `""` at a root location.
fn start(place: &Place) -> &str {
    place.base.as_deref().unwrap_or_default()
}

/// The warn-only scan behind [`LinkRewriter`].
pub(crate) fn warn_links(cx: &ExecutionContext<'_>, place: &Place, old: &str) -> Vec<OpError> {
    let Some((dir, _)) = old.split_once('/') else {
        return vec![];
    };
    warnings(collect(cx, place, old, dir, |visit| walk(cx, place, visit)))
}

/// The scan-then-rewrite behind [`LinkRewriter`].
pub(crate) fn rewrite_links_to(
    cx: &ExecutionContext<'_>,
    place: &Place,
    old: &str,
    new: &str,
) -> (Vec<OpError>, Vec<UpdatedIndex>) {
    let Some((dir, _)) = old.split_once('/') else {
        return (vec![], vec![]);
    };
    let scan = collect(cx, place, old, dir, |visit| walk(cx, place, visit));
    apply(cx, place, old, new, scan)
}

/// The bounded `.md` walk of the place's start through the services' walker.
fn walk(cx: &ExecutionContext<'_>, place: &Place, visit: &mut Visit<'_>) -> Result<(), StoreError> {
    cx.services
        .stores
        .walker(std::slice::from_ref(&place.root))
        .walk(
            &[(0, start(place))],
            MAX_ARTIFACT_BYTES,
            WalkMode::List,
            &mut |_, rel, r| visit(rel, r),
        )
        .map(|_| ())
}

/// A hit's `rename.index_link` warnings.
fn hit_warnings(hit: &Hit) -> impl Iterator<Item = OpError> + '_ {
    hit.links.iter().map(|raw| {
        OpError::new(RENAME_INDEX_LINK)
            .with("index", &hit.rel)
            .with("link", raw)
    })
}

fn warnings(scan: Scan) -> Vec<OpError> {
    let mut out: Vec<_> = scan.hits.iter().flat_map(hit_warnings).collect();
    out.extend(scan.unchecked);
    out
}

/// Rewrite every hit; a failed one stays byte-identical and warns `rename.link_update_failed` then its
/// `rename.index_link` rows. `rename.links_unchecked` stays last (D-35).
fn apply(
    cx: &ExecutionContext<'_>,
    place: &Place,
    old: &str,
    new: &str,
    scan: Scan,
) -> (Vec<OpError>, Vec<UpdatedIndex>) {
    let (mut out, mut done) = (Vec::new(), Vec::new());
    // The moved file is skipped by canonical identity (right on case-insensitive and -sensitive
    // filesystems alike). A `contain` error means "not the moved file": `rewrite_one`'s own pin
    // then refuses a path it cannot contain, and a vanished `new` cannot match anything.
    let store = cx.services.stores.store(&place.root);
    let moved = type_for_dir(new.split('/').next().unwrap_or_default())
        .and_then(|t| map(t, place, new).ok())
        .and_then(|p| store.canonical(Path::new(&p)).ok());
    for hit in &scan.hits {
        if moved.is_some() && store.canonical(Path::new(&hit.phys)).ok() == moved {
            continue;
        }
        // D-114 exception: no `ArtifactWritten` per index write. This runs inside a subscriber
        // (`LinkRewriter::on`, called by `publish`), whose outcome would have to absorb a nested
        // publish; nothing subscribes to `ArtifactWritten` yet, so the nested publish waits for one.
        match rewrite_one(cx, place, hit, old, new) {
            Ok(row) => done.push(row),
            Err(reason) => {
                out.push(
                    OpError::new(RENAME_LINK_UPDATE_FAILED)
                        .with("index", &hit.rel)
                        .with("reason", reason),
                );
                out.extend(hit_warnings(hit));
            }
        }
    }
    out.extend(scan.unchecked);
    (out, done)
}

/// `s` without the ASCII-case-insensitive prefix `p` (`.get()`: never panics on a char boundary).
/// Only `old` is matched this way, as the scan does; `new` is compared exactly.
fn strip_prefix_ci<'a>(s: &'a str, p: &str) -> Option<&'a str> {
    let head = s.get(..p.len())?;
    head.eq_ignore_ascii_case(p)
        .then(|| s.get(p.len()..))
        .flatten()
}

/// Rewrite one index in place; the `Err` is the D-36 `reason`.
fn rewrite_one(
    cx: &ExecutionContext<'_>,
    place: &Place,
    hit: &Hit,
    old: &str,
    new: &str,
) -> Result<UpdatedIndex, &'static str> {
    let prefix = format!("{}/", hit.rel.rsplit_once('/').map_or("", |(d, _)| d));
    let (Some(from_rel), Some(to_rel)) = (strip_prefix_ci(old, &prefix), new.strip_prefix(&prefix))
    else {
        return Err("unreachable");
    };
    // Raw bytes, never the lossy decode: a replacement char would be written back.
    let text = std::str::from_utf8(&hit.bytes).map_err(|_| "not_patchable")?;
    // `replace` bounds the current file, not the new text. ponytail: overestimates (the removed
    // spans are ignored), so a file just under the cap can be refused — exact sizing if it ever bites.
    let grown = hit
        .bytes
        .len()
        .saturating_add(hit.matches.saturating_mul(to_rel.len()));
    if grown as u64 > MAX_ARTIFACT_BYTES {
        return Err("not_patchable");
    }
    let (bom, body) = match text.strip_prefix('\u{feff}') {
        Some(rest) => ("\u{feff}", rest),
        None => ("", text),
    };
    let code = DocumentParser::new().parse(body, &hit.rel).code;
    let new_code = LinkResolver::new()
        .rewrite(&code, from_rel, to_rel)
        .map_err(|_| "unlinkable")?;
    let patched = Patcher
        .index_body(body, &hit.rel, &new_code)
        .map_err(|_| "not_patchable")?;
    let out = format!("{bom}{patched}");
    // Pin: an in-vault symlink to another type dir must not be written through.
    let store = cx.services.stores.store(&place.root);
    match (
        store.canonical(Path::new(start(place))),
        store.canonical(Path::new(&hit.phys)),
    ) {
        (Ok(d), Ok(f)) if f.starts_with(&d) => {}
        _ => return Err("not_patchable"),
    }
    store
        .replace(
            Path::new(&hit.phys),
            out.as_bytes(),
            &ContentHash::of(&hit.bytes),
            MAX_ARTIFACT_BYTES,
        )
        .map_err(|e| match e {
            StoreError::Conflict { .. } | StoreError::NotFound { .. } => "conflict",
            _ => "write_failed",
        })?;
    Ok(UpdatedIndex {
        path: hit.rel.clone(),
        hash: ContentHash::of(out.as_bytes()).as_str().to_owned(),
    })
}

/// The scan over any walker (the seam lets a test inject a walk error after some files).
fn collect(
    cx: &ExecutionContext<'_>,
    place: &Place,
    old: &str,
    dir: &str,
    walker: impl FnOnce(&mut Visit<'_>) -> Result<(), StoreError>,
) -> Scan {
    let mut scan = Scan {
        hits: Vec::new(),
        unchecked: None,
    };
    // Only whole-file types can be indexes.
    if !type_for_dir(dir).is_some_and(|t| KindRegistry::of(t).writes_file()) {
        return scan;
    }
    let root = &place.root;
    let Some(ty_dir) = type_for_dir(dir).map(|t| t.info().dir) else {
        return scan;
    };
    let mut visit = |phys: &str, res: Result<Vec<u8>, StoreError>| {
        let Some(rel) = to_virt(place, ty_dir, phys) else {
            return;
        };
        let rel = rel.as_str();
        // Unreadable or oversize files are skipped; the renamed file is never its own warning.
        let Ok(bytes) = res else { return };
        if rel.eq_ignore_ascii_case(old) {
            return;
        }
        let file = DocumentParser::new().parse(&decode(&bytes), rel);
        if !DeliverableFactory::new().is_index(&file.frontmatter) {
            return;
        }
        let idx_dir = rel.rsplit_once('/').map_or("", |(d, _)| d);
        let (mut seen, mut links, mut matches) = (HashSet::new(), Vec::new(), 0);
        for step in LinkResolver::new().plan(&file.code).steps {
            // The joined vault path, not `rel_path` alone: links resolve from the index's dir.
            let target = format!("{idx_dir}/{}", step.rel_path);
            if target.eq_ignore_ascii_case(old) {
                matches += 1;
                if seen.insert(step.raw.clone()) {
                    links.push(step.raw);
                }
            }
        }
        if matches > 0 {
            scan.hits.push(Hit {
                rel: rel.to_owned(),
                phys: phys.to_owned(),
                bytes,
                links,
                matches,
            });
        }
    };
    if let Err(e) = walker(&mut visit) {
        let mut w = OpError::new(RENAME_LINKS_UNCHECKED);
        if matches!(e, StoreError::Limit { .. }) {
            // Same params as `walk.limit`: one mapping only.
            w.params = cx.services.errors.at_root(e, root).params;
        }
        scan.unchecked = Some(w);
    }
    scan
}

#[cfg(test)]
mod tests;
