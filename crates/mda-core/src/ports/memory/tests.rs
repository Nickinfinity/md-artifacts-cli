//! Unit tests of the memory fakes.

use std::path::Path;
use std::rc::Rc;

use super::*;
use crate::ports::{
    ArtifactMover, ArtifactReader, ConfigScope, ConfigStore, ContentHash, DirState, FileWriter,
    PathProvisioner, StoreError, VaultWalk, WalkCaps, WalkMode,
};

fn p(s: &str) -> &Path {
    Path::new(s)
}
fn seeded() -> MemoryArtifactStore {
    let s = MemoryArtifactStore::new();
    s.create_new(p("d/a.md"), b"one").unwrap();
    s
}

#[test]
fn replace_with_wrong_hash_conflicts() {
    let s = seeded();
    let e = s
        .replace(p("d/a.md"), b"two", &ContentHash::of(b"nope"), 99)
        .unwrap_err();
    assert!(matches!(e, StoreError::Conflict { .. }));
    assert_eq!(s.read(p("d/a.md"), 99).unwrap(), b"one");
    s.replace(p("d/a.md"), b"two", &ContentHash::of(b"one"), 99)
        .unwrap();
    assert_eq!(s.read(p("d/a.md"), 99).unwrap(), b"two");
}

#[test]
fn paths_and_creates() {
    let s = seeded();
    assert!(matches!(
        s.create_new(p("../x.md"), b""),
        Err(StoreError::OutsideRoot { .. })
    ));
    assert!(matches!(
        s.create_new(p("d/a.md"), b""),
        Err(StoreError::Exists { .. })
    ));
    assert!(matches!(
        s.create_new(p("d/a.md/x.md"), b""),
        Err(StoreError::NotDir { .. })
    ));
    assert!(matches!(
        s.read(p("d/a.md"), 2),
        Err(StoreError::TooLarge { .. })
    ));
    assert!(matches!(
        s.read(p("d"), 9),
        Err(StoreError::NotRegular { .. })
    ));
    assert!(matches!(
        s.read(p("nope.md"), 9),
        Err(StoreError::NotFound { .. })
    ));
    assert_eq!(s.len(p("d/a.md")).unwrap(), 3);
}

#[test]
fn delete_and_rename_check_hash_and_never_clobber() {
    let s = seeded();
    let h = ContentHash::of(b"one");
    let bad = ContentHash::of(b"x");
    assert!(matches!(
        s.delete(p("d/a.md"), &bad, 9),
        Err(StoreError::Conflict { .. })
    ));
    s.create_new(p("b.md"), b"b").unwrap();
    assert!(matches!(
        s.rename_new(p("d/a.md"), p("b.md"), &h, None, 9),
        Err(StoreError::Exists { .. })
    ));
    assert!(matches!(
        s.rename_new(p("d/a.md"), p("c.md"), &bad, None, 9),
        Err(StoreError::Conflict { .. })
    ));
    s.rename_new(p("d/a.md"), p("n/c.md"), &h, Some(b"new"), 9)
        .unwrap();
    assert_eq!(s.read(p("n/c.md"), 9).unwrap(), b"new");
    assert!(matches!(
        s.read(p("d/a.md"), 9),
        Err(StoreError::NotFound { .. })
    ));
    s.delete(p("n/c.md"), &ContentHash::of(b"new"), 9).unwrap();
}

#[test]
fn list_sorts_and_filters() {
    let s = MemoryArtifactStore::new();
    for f in ["b.md", "A.md", "a.md", "x.txt", "z/in.md", "Y/in.md"] {
        s.create_new(p(f), b"").unwrap();
    }
    let l = s.list(p("")).unwrap();
    assert_eq!(l.files, ["A.md", "a.md", "b.md"]);
    assert_eq!(l.dirs, ["Y", "z"]);
    assert!(matches!(
        s.list(p("b.md")),
        Err(StoreError::NotFound { .. })
    ));
}

#[test]
fn dir_state_and_provisioner() {
    let s = seeded();
    assert_eq!(s.dir_state(p("d")), DirState::Present);
    assert_eq!(s.dir_state(p("d/a.md")), DirState::Blocked);
    assert_eq!(s.dir_state(p("zz")), DirState::Missing);
    assert_eq!(s.ensure_dirs(p("x/y")).unwrap().len(), 2);
    assert!(s.ensure_dirs(p("x/y")).unwrap().is_empty());
    assert!(s.create_dir(p("x/z")).unwrap());
    assert!(!s.create_dir(p("x/z")).unwrap());
    assert!(matches!(
        s.create_dir(p("d/a.md")),
        Err(StoreError::NotDir { .. })
    ));
    assert!(matches!(
        s.create_dir(p("q/r")),
        Err(StoreError::NotFound { .. })
    ));
}

fn walker(caps: WalkCaps) -> (Vec<Rc<MemoryArtifactStore>>, MemoryVaultWalk) {
    let (a, b) = (
        Rc::new(MemoryArtifactStore::new()),
        Rc::new(MemoryArtifactStore::new()),
    );
    for f in [
        "T/b.md",
        "T/a.md",
        "T/s/c.md",
        "T/n.txt",
        ".hid/h.md",
        "r.md",
    ] {
        a.create_new(p(f), b"1").unwrap();
    }
    b.create_new(p("T/o.md"), b"22").unwrap();
    let roots = vec![a, b];
    (roots.clone(), MemoryVaultWalk::new(roots, caps))
}

fn collect(
    w: &MemoryVaultWalk,
    starts: &[(usize, &str)],
    mode: WalkMode,
) -> (Vec<(usize, String)>, usize) {
    let mut seen = Vec::new();
    let n = w
        .walk(starts, 99, mode, &mut |i, r, _| {
            seen.push((i, r.to_owned()))
        })
        .unwrap();
    (seen, n)
}

#[test]
fn walk_order_index_missing_and_dot() {
    let (_r, w) = walker(WalkCaps::default());
    let (seen, n) = collect(
        &w,
        &[(0, "T"), (0, "gone"), (1, "T"), (0, "")],
        WalkMode::List,
    );
    let got: Vec<_> = seen.iter().map(|(i, r)| format!("{i}:{r}")).collect();
    assert_eq!(
        got,
        [
            "0:T/a.md",
            "0:T/b.md",
            "0:T/s/c.md",
            "2:T/o.md",
            "3:r.md",
            "3:T/a.md",
            "3:T/b.md",
            "3:T/s/c.md"
        ]
    );
    assert_eq!(n, 0);
    let (_, left) = collect(&w, &[(0, "")], WalkMode::Move);
    assert_eq!(left, 1); // n.txt counted; .hid hidden
}

#[test]
fn walk_caps_refuse_whole_call_across_roots() {
    let caps = WalkCaps {
        files: 4,
        ..WalkCaps::default()
    };
    let (_r, w) = walker(caps);
    let e = w.walk(&[(0, "T"), (1, "T")], 99, WalkMode::List, &mut |_, _, _| {});
    assert!(matches!(e, Err(StoreError::Limit { .. })));
    let caps = WalkCaps {
        depth: 0,
        ..WalkCaps::default()
    };
    let (_r, w) = walker(caps);
    let e = w.walk(&[(0, "T")], 99, WalkMode::List, &mut |_, _, _| {});
    assert!(matches!(e, Err(StoreError::Limit { .. })));
}

#[test]
fn config_store_contract() {
    let c = MemoryConfigStore::new();
    assert!(c.read(ConfigScope::Machine).unwrap().is_none());
    c.write(ConfigScope::Machine, b"a", None).unwrap();
    let (_, h) = c.read(ConfigScope::Machine).unwrap().unwrap();
    assert!(matches!(
        c.write(ConfigScope::Machine, b"b", None),
        Err(StoreError::Conflict { expected, actual, .. }) if expected.is_empty() && actual == h.as_str()
    ));
    let stale = ContentHash::of(b"zz");
    assert!(matches!(
        c.write(ConfigScope::Machine, b"b", Some(&stale)),
        Err(StoreError::Conflict { .. })
    ));
    c.write(ConfigScope::Machine, b"b", Some(&h)).unwrap();
    assert!(c.read(ConfigScope::Vault).unwrap().is_none());
    assert!(matches!(
        c.write(ConfigScope::Vault, b"b", Some(&h)),
        Err(StoreError::NotFound { .. })
    ));
}

// W4a close: the memory fakes honour the same contract suites as the `Fs…` adapters.
mod contract_suites {
    use std::rc::Rc;

    use crate::ports::contract::{config, store, walk};
    use crate::ports::memory::{MemoryArtifactStore, MemoryConfigStore, MemoryVaultWalk};
    use crate::ports::{ArtifactStore, VaultWalk};

    #[test]
    fn memory_store_passes_the_store_suite() {
        store::run_all(|| Box::new(MemoryArtifactStore::new()));
    }

    #[test]
    fn memory_config_passes_the_config_suite() {
        config::run_config(|| Box::new(MemoryConfigStore::new()));
    }

    #[test]
    fn memory_walk_passes_the_walk_suite() {
        walk::run_walk(|caps| {
            let roots: Vec<Rc<MemoryArtifactStore>> = (0..3)
                .map(|_| Rc::new(MemoryArtifactStore::new()))
                .collect();
            let stores: Vec<Box<dyn ArtifactStore>> = roots
                .iter()
                .map(|r| Box::new(Rc::clone(r)) as Box<dyn ArtifactStore>)
                .collect();
            let walker: Box<dyn VaultWalk> = Box::new(MemoryVaultWalk::new(roots, caps));
            (stores, walker)
        });
    }
}

#[test]
fn memory_passes_the_provisioner_suite() {
    crate::ports::contract::provisioner::run_provisioner(|| {
        let s = Rc::new(MemoryArtifactStore::new());
        (Box::new(s.clone()), Box::new(s))
    });
}
