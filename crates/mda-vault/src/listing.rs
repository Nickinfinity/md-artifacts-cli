//! One level of a vault directory: sub-directory names and `.md` file names, sorted (Q-F).

use std::fs;
use std::path::Path;

use crate::contain::io_err;
use mda_core::ports::{VaultWalk, WalkMode};

use crate::adapters::FsVaultWalk;
use crate::{Root, VaultError, contain};

pub use mda_core::ports::DirListing;

/// List `rel` (relative to `root`): contained first, then one `read_dir`. Entries are classified
/// with `fs::metadata` (follows links; never opens, so a FIFO cannot block). A symlinked directory
/// shows up in `dirs`; `contain` refuses it on the next call if it leaves the root.
///
/// # Examples
///
/// ```
/// use mda_vault::{Root, list_dir};
/// let root = Root::new(&std::env::temp_dir()).unwrap();
/// let _ = list_dir(&root, std::path::Path::new("."));
/// ```
pub fn list_dir(root: &Root, rel: &Path) -> Result<DirListing, VaultError> {
    let abs = contain(root, rel)?;
    log::debug!("list {}", abs.display());
    let meta = fs::metadata(&abs).map_err(|e| io_err(&abs, &e))?;
    if !meta.is_dir() {
        return Err(VaultError::NotFound { path: abs });
    }
    let mut out = DirListing::default();
    for entry in fs::read_dir(&abs).map_err(|e| io_err(&abs, &e))? {
        let entry = entry.map_err(|e| io_err(&abs, &e))?;
        // ponytail: names travel as strings; non-UTF-8 skipped — carry bytes if a client needs them
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        // Error (dangling link) counts as not-a-dir, so a `.md` link still lists as a file.
        if fs::metadata(entry.path()).is_ok_and(|m| m.is_dir()) {
            out.dirs.push(name);
        } else if name.ends_with(".md") {
            out.files.push(name);
        }
    }
    sort_names(&mut out.dirs, |n| n);
    sort_names(&mut out.files, |n| n);
    Ok(out)
}

/// Case-insensitive order with the exact name as tiebreak (Q-F).
pub(crate) fn sort_names<T>(v: &mut [T], name: impl Fn(&T) -> &str) {
    v.sort_by_cached_key(|t| (name(t).to_lowercase(), name(t).to_owned()));
}

pub use mda_core::ports::{MAX_WALK_BYTES, MAX_WALK_DEPTH, MAX_WALK_FILES};

/// Every `.md` under each of `starts` (vault-relative POSIX), in `starts` order, depth-first;
/// `visit(rel, bytes-or-error)` once per file. One budget for the whole call (depth per start,
/// entries and bytes across starts). Symlinked directories are never descended; limits refuse the
/// whole call (spec §11, §13.2). A missing start, or one that is not a directory, is skipped.
/// A `""` start is the vault root: paths have no leading `/` and `.`-prefixed entries are hidden
/// at every level (spec §15; only exactly `""`, never `"."`).
///
/// # Examples
///
/// ```
/// let root = mda_vault::Root::new(&std::env::temp_dir()).unwrap();
/// let r = mda_vault::walk_md(&root, &["mda-no-such-dir-walk"], 1024, |_, _| {});
/// assert!(r.is_ok());
/// ```
pub fn walk_md<F: FnMut(&str, Result<Vec<u8>, VaultError>)>(
    root: &Root,
    starts: &[&str],
    max_file: u64,
    mut visit: F,
) -> Result<(), VaultError> {
    let pairs: Vec<(&Root, &str)> = starts.iter().map(|s| (root, *s)).collect();
    walk_md_multi(&pairs, max_file, |_, rel, r| visit(rel, r))
}

/// Every `.md` under each `(root, start)` pair, possibly across vaults: `visit(start index,
/// root-relative path, bytes-or-error)`. One budget for the whole call, vaults included (depth per
/// start). A `""` start is the root itself (paths `x.md`, no leading `/`) and hides every
/// `.`-prefixed entry at every level (D-13); any other start lists what it lists. Spec §15, D-10.
///
/// # Examples
///
/// ```
/// let root = mda_vault::Root::new(&std::env::temp_dir()).unwrap();
/// let r = mda_vault::walk_md_multi(&[(&root, "mda-no-such-dir-walk")], 1024, |_, _, _| {});
/// assert!(r.is_ok());
/// ```
pub fn walk_md_multi<F: FnMut(usize, &str, Result<Vec<u8>, VaultError>)>(
    starts: &[(&Root, &str)],
    max_file: u64,
    visit: F,
) -> Result<(), VaultError> {
    delegate(starts, max_file, WalkMode::List, visit).map(|_| ())
}

/// `walk_md_multi` for `types.move.*` (D-9): the same walk, but a symlinked `.md` and every
/// entry that is neither a directory nor a `.md` (symlinked directories included) is **counted,
/// not visited**; the count (`leftBehind`) is returned. Dot entries at a `""` start are skipped
/// before counting, so `.obsidian`/`.git`/`.mda` never count.
///
/// # Examples
///
/// ```
/// let root = mda_vault::Root::new(&std::env::temp_dir()).unwrap();
/// let n = mda_vault::walk_md_move(&[(&root, "mda-no-such-dir-walk")], 1024, |_, _, _| {});
/// assert_eq!(n.unwrap(), 0);
/// ```
pub fn walk_md_move<F: FnMut(usize, &str, Result<Vec<u8>, VaultError>)>(
    starts: &[(&Root, &str)],
    max_file: u64,
    visit: F,
) -> Result<usize, VaultError> {
    delegate(starts, max_file, WalkMode::Move, visit)
}

/// One `FsVaultWalk` over the start roots (start `i` addresses root `i`), until W4c.
fn delegate<F: FnMut(usize, &str, Result<Vec<u8>, VaultError>)>(
    starts: &[(&Root, &str)],
    max_file: u64,
    mode: WalkMode,
    mut visit: F,
) -> Result<usize, VaultError> {
    let roots = starts.iter().map(|(r, _)| (*r).clone()).collect();
    let at: Vec<(usize, &str)> = starts
        .iter()
        .enumerate()
        .map(|(i, (_, s))| (i, *s))
        .collect();
    FsVaultWalk::new(roots).walk(&at, max_file, mode, &mut visit)
}

#[cfg(test)]
mod tests {
    use super::sort_names;

    #[test]
    fn sort_is_lowercase_then_exact() {
        let mut v = vec!["b".to_string(), "a".into(), "A".into(), "B".into()];
        sort_names(&mut v, |n| n);
        assert_eq!(v, ["A", "a", "B", "b"]);
    }
}
