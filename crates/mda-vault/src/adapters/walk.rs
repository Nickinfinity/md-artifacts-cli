//! `FsVaultWalk`: the bounded walk over several roots under one `WalkBudget` (T4.2b). Containment
//! is re-proven right before every `read_dir` and every file read; symlinked dirs are never
//! descended; limits refuse the whole call before the work they bound (spec §11, §13.2).

use std::fs;
use std::path::Path;

use mda_core::ports::{StoreError, VaultWalk, WalkBudget, WalkCaps, WalkMode, WalkVisit};

use crate::Root;
use crate::adapters::store::sort_names;
use crate::adapters::{ByteLimits, Containment};
use crate::contain::io_err;

/// Walks `.md` files under its roots. Pattern: Adapter (port `VaultWalk` on the filesystem; owns
/// the one walk).
///
/// # Examples
///
/// ```
/// use mda_core::ports::{VaultWalk, WalkMode};
/// use mda_vault::{Root, adapters::FsVaultWalk};
/// let w = FsVaultWalk::new(vec![Root::new(&std::env::temp_dir()).unwrap()]);
/// let n = w.walk(&[(0, "mda-no-such-dir-walk")], 1024, WalkMode::List, &mut |_, _, _| {});
/// assert_eq!(n.unwrap(), 0);
/// ```
#[derive(Debug, Clone)]
pub struct FsVaultWalk {
    roots: Vec<Root>,
    caps: WalkCaps,
}

impl FsVaultWalk {
    /// A walker over `roots` (start `(i, rel)` addresses `roots[i]`) with the engine's caps.
    pub fn new(roots: Vec<Root>) -> Self {
        Self::with_caps(roots, WalkCaps::default())
    }

    /// As `new` with injected caps (tests walk small budgets).
    pub fn with_caps(roots: Vec<Root>, caps: WalkCaps) -> Self {
        Self { roots, caps }
    }
}

impl VaultWalk for FsVaultWalk {
    fn walk(
        &self,
        starts: &[(usize, &str)],
        max_file: u64,
        mode: WalkMode,
        visit: &mut WalkVisit<'_>,
    ) -> Result<usize, StoreError> {
        // One `Walk` for every start: the entry and byte caps bound the whole call (M-8).
        let mut st = Walk {
            max_file,
            skip_dot: false,
            move_mode: mode == WalkMode::Move,
            left: 0,
            budget: WalkBudget::new(self.caps),
            pos: 0,
            visit,
        };
        for (pos, (ri, start)) in starts.iter().enumerate() {
            let root = self
                .roots
                .get(*ri)
                .ok_or_else(|| StoreError::NotFound { path: start.into() })?;
            st.pos = pos;
            st.skip_dot = start.is_empty();
            let abs = Containment::new(root.clone()).resolve(Path::new(start))?;
            // A missing start, or one that is not a directory, is an empty walk (TS `catch → return`).
            if !fs::metadata(&abs).is_ok_and(|m| m.is_dir()) {
                continue;
            }
            walk_dir(&mut st, root, start, 0)?;
        }
        Ok(st.left)
    }
}

/// `rel/name`, or `name` under the root start (`""`): never a leading `/`.
fn join_rel(rel: &str, name: &str) -> String {
    if rel.is_empty() {
        name.to_owned()
    } else {
        format!("{rel}/{name}")
    }
}

/// Walk state: the work counters are shared by the whole call.
struct Walk<'a, 'v> {
    max_file: u64,
    /// Root-location start: `.`-prefixed entries are invisible (D-13).
    skip_dot: bool,
    /// `Move`: count, never visit, a symlinked `.md` and every other non-dir entry.
    move_mode: bool,
    left: usize,
    budget: WalkBudget,
    /// The current start's position in `starts`.
    pos: usize,
    visit: &'a mut WalkVisit<'v>,
}

impl Walk<'_, '_> {
    fn emit(&mut self, rel: &str, r: Result<Vec<u8>, StoreError>) {
        (self.visit)(self.pos, rel, r);
    }
}

/// One directory: its `.md` files first, then its subdirectories, each in `sort_names` order.
/// Only the start (`level == 0`) returns I/O failures; below it they become a `visit` entry.
fn walk_dir(st: &mut Walk<'_, '_>, root: &Root, rel: &str, level: usize) -> Result<(), StoreError> {
    let mut files: Vec<(String, bool, fs::DirEntry)> = Vec::new();
    let mut dirs: Vec<String> = Vec::new();
    // Contain again right before `read_dir`: a dir swapped for a symlink since classification.
    let listed = Containment::new(root.clone())
        .resolve(Path::new(rel))
        .and_then(|abs| {
            for entry in fs::read_dir(&abs).map_err(|e| io_err(&abs, &e))? {
                let entry = entry.map_err(|e| io_err(&abs, &e))?;
                // `file_type` comes from the dirent and does not follow links.
                let ft = entry.file_type().map_err(|e| io_err(&abs, &e))?;
                // ponytail: non-UTF-8 names skipped, as in `list_dir`
                let Ok(name) = entry.file_name().into_string() else {
                    continue;
                };
                if st.skip_dot && name.starts_with('.') {
                    continue;
                }
                if ft.is_dir() {
                    dirs.push(name);
                } else if name.ends_with(".md") && !(st.move_mode && ft.is_symlink()) {
                    files.push((name, ft.is_symlink(), entry));
                } else {
                    // Other names, symlinks included, cost nothing; a move counts what it leaves.
                    st.left += usize::from(st.move_mode);
                    continue;
                }
                // Per-dir memory is bounded before sorting.
                st.budget.fits(files.len() + dirs.len())?;
            }
            Ok(())
        });
    match listed {
        Err(e @ StoreError::Limit { .. }) => return Err(e),
        Err(e) if level == 0 => return Err(e),
        Err(e) => {
            st.emit(rel, Err(e));
            return Ok(());
        }
        Ok(()) => {}
    }
    sort_names(&mut files, |f| &f.0);
    sort_names(&mut dirs, |d| d);
    for (name, is_link, entry) in files {
        st.budget.count()?;
        walk_file(st, root, &join_rel(rel, &name), is_link, &entry)?;
    }
    for name in dirs {
        st.budget.count()?;
        st.budget.depth(level + 1)?;
        walk_dir(st, root, &join_rel(rel, &name), level + 1)?;
    }
    Ok(())
}

/// One `.md` entry: sized (never following an uncontained link) before it is read.
fn walk_file(
    st: &mut Walk<'_, '_>,
    root: &Root,
    rel: &str,
    is_link: bool,
    entry: &fs::DirEntry,
) -> Result<(), StoreError> {
    let abs = root.path().join(rel);
    let meta = if is_link {
        // A link out must not leak its target's size or spend the byte budget.
        match Containment::new(root.clone()).resolve(Path::new(rel)) {
            Ok(real) => fs::metadata(&real),
            Err(e) => {
                st.emit(rel, Err(e));
                return Ok(());
            }
        }
    } else {
        // `DirEntry::metadata` does not follow and is taken relative to the open directory, so a
        // parent swapped for an outside link after `read_dir` cannot redirect the stat.
        entry.metadata()
    };
    let meta = match meta {
        Ok(m) if m.is_dir() => return Ok(()), // a link to a directory is never descended
        Ok(m) => m,
        Err(e) => {
            st.emit(rel, Err(io_err(&abs, &e)));
            return Ok(());
        }
    };
    let len = meta.len();
    if len > st.max_file {
        let e = StoreError::TooLarge {
            path: abs,
            size: len,
            max: st.max_file,
        };
        st.emit(rel, Err(e));
        return Ok(());
    }
    st.budget.check_bytes(len)?;
    let res = ByteLimits.read(&Containment::new(root.clone()), Path::new(rel), st.max_file);
    if let Ok(buf) = &res {
        st.budget.spend(buf.len() as u64)?;
    }
    st.emit(rel, res);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("mda-fswalk-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d.canonicalize().unwrap()
    }

    #[test]
    fn visitor_index_is_start_position_when_starts_share_a_root() {
        let d = tmp("pos");
        fs::create_dir_all(d.join("A")).unwrap();
        fs::create_dir_all(d.join("B")).unwrap();
        fs::write(d.join("A/a.md"), "a").unwrap();
        fs::write(d.join("B/b.md"), "b").unwrap();
        let w = FsVaultWalk::new(vec![Root::new(&d).unwrap()]);
        let mut seen = Vec::new();
        w.walk(
            &[(0, "B"), (0, "A")],
            1024,
            WalkMode::List,
            &mut |i, rel, r| seen.push((i, rel.to_owned(), r.is_ok())),
        )
        .unwrap();
        assert_eq!(
            seen,
            [
                (0, "B/b.md".to_owned(), true),
                (1, "A/a.md".to_owned(), true)
            ]
        );
    }

    #[test]
    fn unknown_root_index_is_an_error_not_a_panic() {
        let w = FsVaultWalk::new(Vec::new());
        let r = w.walk(&[(3, "x")], 1, WalkMode::List, &mut |_, _, _| {});
        assert!(matches!(r, Err(StoreError::NotFound { .. })));
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_dir_is_never_descended() {
        let d = tmp("linkdir");
        fs::create_dir_all(d.join("vault/Snippets")).unwrap();
        fs::create_dir_all(d.join("outside")).unwrap();
        fs::write(d.join("outside/secret.md"), "secret").unwrap();
        std::os::unix::fs::symlink(d.join("outside"), d.join("vault/Snippets/out")).unwrap();
        let w = FsVaultWalk::new(vec![Root::new(&d.join("vault")).unwrap()]);
        let mut seen = Vec::new();
        w.walk(
            &[(0, "Snippets")],
            1024,
            WalkMode::List,
            &mut |_, rel, r| {
                seen.push((rel.to_owned(), r.is_ok()));
            },
        )
        .unwrap();
        // The dirent type does not follow links: the symlink is neither visited nor entered.
        assert!(seen.is_empty(), "{seen:?}");
    }
}
