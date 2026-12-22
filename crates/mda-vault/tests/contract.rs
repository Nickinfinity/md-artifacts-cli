//! W4a close: the `Fs…` adapters pass the storage ports' contract suites (the same ones the
//! memory fake passes), each check on a fresh temp directory.
// Test-only helpers (`fresh`, `store_at`) outside `#[test]` fns: a failed setup should panic.
#![allow(clippy::unwrap_used)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use mda_core::ports::contract::{config, provisioner, store, walk};
use mda_core::ports::{ArtifactStore, VaultWalk};
use mda_vault::Root;
use mda_vault::adapters::{
    Containment, FsArtifactStore, FsConfigStore, FsPathProvisioner, FsVaultWalk,
};

/// A fresh, empty, canonical directory per call (the suites build one store per check).
fn fresh(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("mda-contract-{}-{tag}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn store_at(dir: &std::path::Path) -> FsArtifactStore {
    FsArtifactStore::new(Containment::new(Root::new(dir).unwrap()))
}

#[test]
fn fs_store_passes_the_store_suite() {
    store::run_all(|| Box::new(store_at(&fresh("store"))));
}

#[test]
fn fs_config_passes_the_config_suite() {
    config::run_config(|| {
        let base = fresh("config");
        let vault = base.join("vault");
        std::fs::create_dir_all(&vault).unwrap();
        Box::new(FsConfigStore::new(
            base.join("machine"),
            Root::new(&vault).unwrap(),
        ))
    });
}

#[test]
fn fs_walk_passes_the_walk_suite() {
    walk::run_walk(|caps| {
        let dirs: Vec<PathBuf> = (0..3).map(|_| fresh("walk")).collect();
        let stores: Vec<Box<dyn ArtifactStore>> = dirs
            .iter()
            .map(|d| Box::new(store_at(d)) as Box<dyn ArtifactStore>)
            .collect();
        let roots = dirs.iter().map(|d| Root::new(d).unwrap()).collect();
        let walker: Box<dyn VaultWalk> = Box::new(FsVaultWalk::with_caps(roots, caps));
        (stores, walker)
    });
}

fn provisioner_at(dir: &std::path::Path) -> FsPathProvisioner {
    FsPathProvisioner::new(Containment::new(Root::new(dir).unwrap()))
}

#[test]
fn fs_provisioner_passes_the_provisioner_suite() {
    provisioner::run_provisioner(|| {
        let d = fresh("prov");
        (Box::new(provisioner_at(&d)), Box::new(store_at(&d)))
    });
}

#[cfg(unix)]
#[test]
fn ensure_dirs_refuses_a_symlinked_segment_and_creates_nothing_outside() {
    use mda_core::ports::{PathProvisioner, StoreError};
    let base = fresh("prov-link");
    let (root, outside) = (base.join("root"), base.join("outside"));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    std::os::unix::fs::symlink(&outside, root.join("link")).unwrap();
    let p = provisioner_at(&root);
    for rel in ["link/x", "link/x/y"] {
        let e = p.ensure_dirs(std::path::Path::new(rel)).unwrap_err();
        assert!(matches!(e, StoreError::OutsideRoot { .. }), "{rel}: {e:?}");
    }
    let e = p.ensure_dirs(std::path::Path::new("../x")).unwrap_err();
    assert!(matches!(e, StoreError::OutsideRoot { .. }));
    assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 0);
    assert!(!base.join("x").exists());
}
