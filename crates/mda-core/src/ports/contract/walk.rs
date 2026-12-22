//! Contract suite for `VaultWalk`: caps, one budget across roots, visit index, `Move` mode.
// A test suite shipped behind a feature: assertions panic by design.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::Path;

use crate::ports::{ArtifactStore, StoreError, VaultWalk, WalkCaps, WalkLimit, WalkMode};

/// Seedable stores (one per root) and a walker over their roots, built with `caps`.
pub type WalkFixture = (Vec<Box<dyn ArtifactStore>>, Box<dyn VaultWalk>);

const BIG: WalkCaps = WalkCaps {
    depth: 32,
    files: 1000,
    bytes: 1 << 20,
};
const MAX_FILE: u64 = 1 << 20;

/// Run every walk check; `make` builds a fresh fixture (at least two roots) with small caps
/// injected. A failure panics with the check's name.
///
/// # Examples
///
/// ```no_run
/// # fn make(_: mda_core::ports::WalkCaps) -> mda_core::ports::contract::walk::WalkFixture { unimplemented!() }
/// mda_core::ports::contract::walk::run_walk(make);
/// ```
pub fn run_walk(make: impl Fn(WalkCaps) -> WalkFixture) {
    walk_order_and_dot_hiding(&make);
    depth_cap_refuses(&make);
    files_cap_refuses(&make);
    bytes_cap_refuses(&make);
    multi_root_visit_index_is_start_position(&make);
    one_budget_across_starts(&make);
    missing_start_skipped(&make);
    oversized_file_is_a_visit_error(&make);
    move_mode_counts_non_md(&make);
}

fn seed(f: &WalkFixture, root: usize, rel: &str, bytes: &[u8]) {
    let s = f.0.get(root).expect("fixture has this root");
    s.create_new(Path::new(rel), bytes)
        .expect("seed through the port");
}

type Seen = Vec<(usize, String, bool)>;

fn walk(
    f: &WalkFixture,
    starts: &[(usize, &str)],
    max_file: u64,
    mode: WalkMode,
) -> (Result<usize, StoreError>, Seen) {
    let mut seen = Seen::new();
    let r = f.1.walk(starts, max_file, mode, &mut |i, rel, res| {
        seen.push((i, rel.to_owned(), res.is_ok()));
    });
    (r, seen)
}

fn names(seen: &Seen) -> Vec<(usize, &str)> {
    seen.iter().map(|(i, p, _)| (*i, p.as_str())).collect()
}

fn limit_is(r: &Result<usize, StoreError>, want: WalkLimit) -> bool {
    matches!(r, Err(StoreError::Limit { limit, .. }) if *limit == want)
}

fn walk_order_and_dot_hiding(make: &impl Fn(WalkCaps) -> WalkFixture) {
    const N: &str = "walk_order_and_dot_hiding";
    let f = make(BIG);
    for p in [
        "A/b.md",
        "A/a.md",
        "A/s/z.md",
        "top.md",
        ".hid/x.md",
        ".dot.md",
    ] {
        seed(&f, 0, p, b"x");
    }
    let (r, seen) = walk(&f, &[(0, "A")], MAX_FILE, WalkMode::List);
    assert_eq!(r.expect(N), 0, "{N}: list leaves nothing behind");
    assert_eq!(
        names(&seen),
        [(0, "A/a.md"), (0, "A/b.md"), (0, "A/s/z.md")],
        "{N}: files before subdirs, root-relative paths"
    );
    let (_, seen) = walk(&f, &[(0, "")], MAX_FILE, WalkMode::List);
    assert_eq!(
        names(&seen).iter().map(|x| x.1).collect::<Vec<_>>(),
        ["top.md", "A/a.md", "A/b.md", "A/s/z.md"],
        "{N}: a root start hides dot entries"
    );
}

fn depth_cap_refuses(make: &impl Fn(WalkCaps) -> WalkFixture) {
    const N: &str = "depth_cap_refuses";
    let f = make(WalkCaps { depth: 1, ..BIG });
    seed(&f, 0, "a/b/x.md", b"x");
    seed(&f, 0, "a/c/d/y.md", b"x");
    let (r, _) = walk(&f, &[(0, "a")], MAX_FILE, WalkMode::List);
    assert!(
        limit_is(&r, WalkLimit::Depth),
        "{N}: level 2 under a start refused"
    );
    let ok = make(WalkCaps { depth: 1, ..BIG });
    seed(&ok, 0, "a/b/x.md", b"x");
    let (r, seen) = walk(&ok, &[(0, "a")], MAX_FILE, WalkMode::List);
    assert!(
        r.is_ok() && seen.len() == 1,
        "{N}: level 1 is within the cap"
    );
}

fn files_cap_refuses(make: &impl Fn(WalkCaps) -> WalkFixture) {
    const N: &str = "files_cap_refuses";
    let f = make(WalkCaps { files: 2, ..BIG });
    for p in ["d/a.md", "d/b.md", "d/c.md"] {
        seed(&f, 0, p, b"x");
    }
    let (r, _) = walk(&f, &[(0, "d")], MAX_FILE, WalkMode::List);
    assert!(
        limit_is(&r, WalkLimit::Files),
        "{N}: three files over a cap of two"
    );
    let ok = make(WalkCaps { files: 2, ..BIG });
    seed(&ok, 0, "d/a.md", b"x");
    seed(&ok, 0, "d/b.md", b"x");
    assert!(
        walk(&ok, &[(0, "d")], MAX_FILE, WalkMode::List).0.is_ok(),
        "{N}: at the cap"
    );
}

fn bytes_cap_refuses(make: &impl Fn(WalkCaps) -> WalkFixture) {
    const N: &str = "bytes_cap_refuses";
    let f = make(WalkCaps { bytes: 10, ..BIG });
    seed(&f, 0, "d/a.md", b"123456");
    seed(&f, 0, "d/b.md", b"123456");
    let (r, _) = walk(&f, &[(0, "d")], MAX_FILE, WalkMode::List);
    assert!(
        limit_is(&r, WalkLimit::Bytes),
        "{N}: 12 bytes over a cap of 10"
    );
}

fn multi_root_visit_index_is_start_position(make: &impl Fn(WalkCaps) -> WalkFixture) {
    const N: &str = "multi_root_visit_index_is_start_position";
    let f = make(BIG);
    assert!(f.0.len() >= 2, "{N}: fixture needs two roots");
    seed(&f, 0, "A/a.md", b"x");
    seed(&f, 1, "B/b.md", b"x");
    seed(&f, 0, "C/c.md", b"x");
    let starts = [(0, "A"), (1, "B"), (0, "C")];
    let (r, seen) = walk(&f, &starts, MAX_FILE, WalkMode::List);
    r.expect(N);
    assert_eq!(
        names(&seen),
        [(0, "A/a.md"), (1, "B/b.md"), (2, "C/c.md")],
        "{N}: index is the position in starts, not the root; starts in order"
    );
}

fn one_budget_across_starts(make: &impl Fn(WalkCaps) -> WalkFixture) {
    const N: &str = "one_budget_across_starts";
    let f = make(WalkCaps { files: 3, ..BIG });
    for p in ["A/1.md", "A/2.md"] {
        seed(&f, 0, p, b"x");
    }
    for p in ["B/1.md", "B/2.md"] {
        seed(&f, 1, p, b"x");
    }
    assert!(
        walk(&f, &[(0, "A")], MAX_FILE, WalkMode::List).0.is_ok(),
        "{N}: one start fits"
    );
    let (r, _) = walk(&f, &[(0, "A"), (1, "B")], MAX_FILE, WalkMode::List);
    assert!(
        limit_is(&r, WalkLimit::Files),
        "{N}: the cap spans every start and root"
    );
}

fn missing_start_skipped(make: &impl Fn(WalkCaps) -> WalkFixture) {
    const N: &str = "missing_start_skipped";
    let f = make(BIG);
    seed(&f, 0, "A/a.md", b"x");
    seed(&f, 0, "file.md", b"x");
    let starts = [(0, "nope"), (0, "file.md"), (0, "A")];
    let (r, seen) = walk(&f, &starts, MAX_FILE, WalkMode::List);
    r.expect(N);
    assert_eq!(
        names(&seen),
        [(2, "A/a.md")],
        "{N}: missing and non-dir starts are empty"
    );
}

fn oversized_file_is_a_visit_error(make: &impl Fn(WalkCaps) -> WalkFixture) {
    const N: &str = "oversized_file_is_a_visit_error";
    let f = make(BIG);
    seed(&f, 0, "A/big.md", b"0123456789");
    let (r, seen) = walk(&f, &[(0, "A")], 5, WalkMode::List);
    r.expect(N);
    assert_eq!(
        seen,
        [(0, "A/big.md".to_owned(), false)],
        "{N}: visited with an error"
    );
}

fn move_mode_counts_non_md(make: &impl Fn(WalkCaps) -> WalkFixture) {
    const N: &str = "move_mode_counts_non_md";
    let f = make(BIG);
    for p in ["M/a.md", "M/b.txt", "M/c.png", "M/sub/d.md", "M/sub/e.bin"] {
        seed(&f, 0, p, b"x");
    }
    let (r, seen) = walk(&f, &[(0, "M")], MAX_FILE, WalkMode::Move);
    assert_eq!(r.expect(N), 3, "{N}: three non-md entries left behind");
    assert_eq!(
        names(&seen),
        [(0, "M/a.md"), (0, "M/sub/d.md")],
        "{N}: only .md visited"
    );
    let (r, _) = walk(&f, &[(0, "M")], MAX_FILE, WalkMode::List);
    assert_eq!(r.expect(N), 0, "{N}: list counts nothing");
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::rc::Rc;

    use super::*;
    use crate::ports::{
        ArtifactMover, ArtifactReader, ContentHash, DirListing, DirState, FileWriter, WalkBudget,
        WalkVisit,
    };

    type Files = Rc<RefCell<BTreeMap<String, Vec<u8>>>>;

    /// Minimal store: only `create_new` is real; the walk reads the shared map.
    struct S(Files);

    impl ArtifactReader for S {
        fn read(&self, _: &Path, _: u64) -> Result<Vec<u8>, StoreError> {
            unreachable!()
        }
        fn len(&self, _: &Path) -> Result<u64, StoreError> {
            unreachable!()
        }
        fn list(&self, _: &Path) -> Result<DirListing, StoreError> {
            unreachable!()
        }
        fn dir_state(&self, _: &Path) -> DirState {
            unreachable!()
        }
        fn canonical(&self, _: &Path) -> Result<std::path::PathBuf, StoreError> {
            unreachable!()
        }
    }
    impl FileWriter for S {
        fn create_new(&self, rel: &Path, b: &[u8]) -> Result<(), StoreError> {
            self.0
                .borrow_mut()
                .insert(rel.to_string_lossy().into(), b.to_vec());
            Ok(())
        }
        fn replace(&self, _: &Path, _: &[u8], _: &ContentHash, _: u64) -> Result<(), StoreError> {
            unreachable!()
        }
        fn delete(&self, _: &Path, _: &ContentHash, _: u64) -> Result<(), StoreError> {
            unreachable!()
        }
    }
    impl ArtifactMover for S {
        fn rename_new(
            &self,
            _: &Path,
            _: &Path,
            _: &ContentHash,
            _: Option<&[u8]>,
            _: u64,
        ) -> Result<(), StoreError> {
            unreachable!()
        }
    }

    /// Walker over the stub roots; `checked` false ignores the caps (the wrong-but-plausible one).
    struct W {
        roots: Vec<Files>,
        caps: WalkCaps,
        checked: bool,
    }

    impl W {
        fn dir(
            &self,
            files: &Files,
            rel: &str,
            level: usize,
            st: &mut St<'_>,
        ) -> Result<(), StoreError> {
            let pre = if rel.is_empty() {
                String::new()
            } else {
                format!("{rel}/")
            };
            let map = files.borrow();
            let mut mine: Vec<(&String, &Vec<u8>)> = map
                .iter()
                .filter(|(k, _)| k.strip_prefix(&pre).is_some_and(|r| !r.contains('/')))
                .filter(|(k, _)| !(rel.is_empty() && k.starts_with('.')))
                .collect();
            mine.sort_by_key(|(k, _)| (k.to_lowercase(), (*k).clone()));
            for (k, v) in mine {
                if k.ends_with(".md") {
                    if self.checked {
                        st.budget.count()?;
                        st.budget.check_bytes(v.len() as u64)?;
                        st.budget.spend(v.len() as u64)?;
                    }
                    let r = if v.len() as u64 > st.max {
                        Err(StoreError::Io {
                            path: k.into(),
                            kind: std::io::ErrorKind::Other,
                        })
                    } else {
                        Ok((*v).clone())
                    };
                    (st.visit)(st.idx, k, r);
                } else if st.mode == WalkMode::Move {
                    st.left += 1;
                }
            }
            let mut dirs: Vec<String> = map
                .keys()
                .filter_map(|k| {
                    k.strip_prefix(&pre)?
                        .split_once('/')
                        .map(|(d, _)| d.to_owned())
                })
                .filter(|d| !(rel.is_empty() && d.starts_with('.')))
                .collect();
            dirs.sort_by_key(|d| (d.to_lowercase(), d.clone()));
            dirs.dedup();
            drop(map);
            for d in dirs {
                if self.checked {
                    st.budget.count()?;
                    st.budget.depth(level + 1)?;
                }
                let sub = format!("{pre}{d}");
                self.dir(files, &sub, level + 1, st)?;
            }
            Ok(())
        }
    }

    struct St<'a> {
        budget: WalkBudget,
        max: u64,
        mode: WalkMode,
        left: usize,
        idx: usize,
        visit: &'a mut WalkVisit<'a>,
    }

    impl VaultWalk for W {
        fn walk(
            &self,
            starts: &[(usize, &str)],
            max_file: u64,
            mode: WalkMode,
            visit: &mut WalkVisit<'_>,
        ) -> Result<usize, StoreError> {
            let mut st = St {
                budget: WalkBudget::new(self.caps),
                max: max_file,
                mode,
                left: 0,
                idx: 0,
                visit: shorten(visit),
            };
            for (i, (root, rel)) in starts.iter().enumerate() {
                let files = &self.roots[*root];
                let is_dir = rel.is_empty()
                    || files
                        .borrow()
                        .keys()
                        .any(|k| k.starts_with(&format!("{rel}/")));
                if !is_dir {
                    continue;
                }
                st.idx = i;
                self.dir(files, rel, 0, &mut st)?;
            }
            Ok(st.left)
        }
    }

    /// Reborrow the visitor for the call only (the stub's state ties both to one lifetime).
    fn shorten<'a>(v: &'a mut WalkVisit<'_>) -> &'a mut WalkVisit<'a> {
        v
    }

    fn fixture(checked: bool) -> impl Fn(WalkCaps) -> WalkFixture {
        move |caps| {
            let roots: Vec<Files> = (0..2).map(|_| Files::default()).collect();
            let stores = roots
                .iter()
                .map(|f| Box::new(S(f.clone())) as Box<dyn ArtifactStore>)
                .collect();
            (
                stores,
                Box::new(W {
                    roots,
                    caps,
                    checked,
                }),
            )
        }
    }

    #[test]
    #[should_panic(expected = "depth_cap_refuses")]
    fn unchecked_walk_is_caught() {
        run_walk(fixture(false));
    }

    #[test]
    fn correct_stub_passes() {
        run_walk(fixture(true));
    }
}
