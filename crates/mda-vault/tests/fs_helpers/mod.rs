//! Test helpers: the adapters (`Containment`, `ByteLimits`, `FsFileWriter`, `FsArtifactStore`,
//! `FsPathProvisioner`, `FsVaultWalk`, `ContentHash`) called the way the old free fns were, so the
//! hostile-input cases keep their shape while the code under test is the adapter.
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)] // reason: test helpers

use std::path::{Path, PathBuf};

use mda_core::hash::ContentHash;
use mda_core::ports::{
    ArtifactMover, ArtifactReader, DirListing, DirState, FileWriter, PathProvisioner, VaultWalk,
    WalkMode,
};
use mda_vault::adapters::{
    ByteLimits, Containment, FsArtifactStore, FsFileWriter, FsPathProvisioner, FsVaultWalk,
};
use mda_vault::{Root, VaultError};

fn at(root: &Root) -> Containment {
    Containment::new(root.clone())
}

fn store(root: &Root) -> FsArtifactStore {
    FsArtifactStore::new(at(root))
}

pub fn contain(root: &Root, p: &Path) -> Result<PathBuf, VaultError> {
    at(root).resolve(p)
}

pub fn read_bounded(root: &Root, rel: &Path, max: u64) -> Result<Vec<u8>, VaultError> {
    ByteLimits.read(&at(root), rel, max)
}

pub fn file_len(root: &Root, rel: &Path) -> Result<u64, VaultError> {
    ByteLimits.len(&at(root), rel)
}

pub fn content_hash(bytes: &[u8]) -> String {
    ContentHash::of(bytes).as_str().to_owned()
}

pub fn create_new(root: &Root, rel: &Path, bytes: &[u8]) -> Result<(), VaultError> {
    FsFileWriter::new(at(root)).create_new(rel, bytes)
}

pub fn replace(
    root: &Root,
    rel: &Path,
    bytes: &[u8],
    expected: &str,
    max: u64,
) -> Result<(), VaultError> {
    FsFileWriter::new(at(root)).replace(rel, bytes, &ContentHash::from_hex(expected), max)
}

pub fn delete(root: &Root, rel: &Path, expected: &str, max: u64) -> Result<(), VaultError> {
    FsFileWriter::new(at(root)).delete(rel, &ContentHash::from_hex(expected), max)
}

pub fn rename_new(
    root: &Root,
    from: &Path,
    to: &Path,
    expected: &str,
    bytes: Option<&[u8]>,
    max: u64,
) -> Result<(), VaultError> {
    store(root).rename_new(from, to, &ContentHash::from_hex(expected), bytes, max)
}

pub fn list_dir(root: &Root, rel: &Path) -> Result<DirListing, VaultError> {
    store(root).list(rel)
}

pub fn dir_state(root: &Root, dir: &str) -> DirState {
    store(root).dir_state(Path::new(dir))
}

pub fn create_type_dir(root: &Root, dir: &str) -> Result<bool, VaultError> {
    FsPathProvisioner::new(at(root)).create_dir(Path::new(dir))
}

pub fn walk_md<F: FnMut(&str, Result<Vec<u8>, VaultError>)>(
    root: &Root,
    starts: &[&str],
    max_file: u64,
    mut visit: F,
) -> Result<(), VaultError> {
    let pairs: Vec<(&Root, &str)> = starts.iter().map(|s| (root, *s)).collect();
    walk_md_multi(&pairs, max_file, |_, rel, r| visit(rel, r))
}

pub fn walk_md_multi<F: FnMut(usize, &str, Result<Vec<u8>, VaultError>)>(
    starts: &[(&Root, &str)],
    max_file: u64,
    visit: F,
) -> Result<(), VaultError> {
    walk(starts, max_file, WalkMode::List, visit).map(|_| ())
}

pub fn walk_md_move<F: FnMut(usize, &str, Result<Vec<u8>, VaultError>)>(
    starts: &[(&Root, &str)],
    max_file: u64,
    visit: F,
) -> Result<usize, VaultError> {
    walk(starts, max_file, WalkMode::Move, visit)
}

fn walk<F: FnMut(usize, &str, Result<Vec<u8>, VaultError>)>(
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
