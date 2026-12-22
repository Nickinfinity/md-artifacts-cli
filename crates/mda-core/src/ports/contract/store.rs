//! Contract suite for `ArtifactStore` (reader, writer, mover): one set of named checks every
//! implementation (`Fs…`, `MemoryArtifactStore`) must pass.
// A test suite shipped behind a feature: assertions panic by design.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::Path;

use crate::ports::{ArtifactStore, ContentHash, DirState, StoreError};

const MAX: u64 = 1 << 20;

fn p(s: &str) -> &Path {
    Path::new(s)
}

fn seed<S: ArtifactStore + ?Sized>(s: &S, rel: &str, bytes: &[u8]) {
    s.create_new(p(rel), bytes).expect("seed through the port");
}

fn bytes_of<S: ArtifactStore + ?Sized>(s: &S, rel: &str) -> Vec<u8> {
    s.read(p(rel), MAX).expect("read back through the port")
}

/// Run every store check, each against a fresh store from `make`; a failure panics with the
/// check's name.
///
/// # Examples
///
/// ```no_run
/// # fn make() -> Box<dyn mda_core::ports::ArtifactStore> { unimplemented!() }
/// mda_core::ports::contract::store::run_all(make);
/// ```
pub fn run_all<S: ArtifactStore + ?Sized>(make: impl Fn() -> Box<S>) {
    let checks: [fn(&S); 11] = [
        replace_with_wrong_hash_conflicts,
        create_new_never_clobbers,
        rename_new_never_clobbers,
        rename_new_checks_hash,
        delete_checks_hash,
        read_refuses_over_max,
        dotdot_refused,
        canonical_refuses_dotdot,
        canonical_is_stable,
        list_sorts_dirs_and_md_files,
        dir_state_present_missing_blocked,
    ];
    for check in checks {
        check(&*make());
    }
}

fn replace_with_wrong_hash_conflicts<S: ArtifactStore + ?Sized>(s: &S) {
    const N: &str = "replace_with_wrong_hash_conflicts";
    seed(s, "T/a.md", b"one");
    let r = s.replace(p("T/a.md"), b"two", &ContentHash::of(b"other"), MAX);
    assert!(
        matches!(r, Err(StoreError::Conflict { .. })),
        "{N}: wrong hash"
    );
    assert_eq!(bytes_of(s, "T/a.md"), b"one", "{N}: file kept its bytes");
    s.replace(p("T/a.md"), b"two", &ContentHash::of(b"one"), MAX)
        .expect(N);
    assert_eq!(bytes_of(s, "T/a.md"), b"two", "{N}: right hash replaces");
    let r = s.replace(p("T/none.md"), b"x", &ContentHash::of(b""), MAX);
    assert!(
        matches!(r, Err(StoreError::NotFound { .. })),
        "{N}: missing file"
    );
}

fn create_new_never_clobbers<S: ArtifactStore + ?Sized>(s: &S) {
    const N: &str = "create_new_never_clobbers";
    seed(s, "deep/er/a.md", b"one");
    let r = s.create_new(p("deep/er/a.md"), b"two");
    assert!(
        matches!(r, Err(StoreError::Exists { .. })),
        "{N}: second create"
    );
    assert_eq!(bytes_of(s, "deep/er/a.md"), b"one", "{N}: original kept");
}

fn rename_new_never_clobbers<S: ArtifactStore + ?Sized>(s: &S) {
    const N: &str = "rename_new_never_clobbers";
    seed(s, "T/a.md", b"from");
    seed(s, "T/b.md", b"target");
    let h = ContentHash::of(b"from");
    let r = s.rename_new(p("T/a.md"), p("T/b.md"), &h, None, MAX);
    assert!(
        matches!(r, Err(StoreError::Exists { .. })),
        "{N}: target exists"
    );
    assert_eq!(bytes_of(s, "T/a.md"), b"from", "{N}: source kept");
    assert_eq!(bytes_of(s, "T/b.md"), b"target", "{N}: target kept");
    s.rename_new(p("T/a.md"), p("U/new/c.md"), &h, None, MAX)
        .expect(N);
    assert_eq!(bytes_of(s, "U/new/c.md"), b"from", "{N}: verbatim move");
    assert!(
        matches!(s.read(p("T/a.md"), MAX), Err(StoreError::NotFound { .. })),
        "{N}: source gone"
    );
    seed(s, "T/d.md", b"old");
    s.rename_new(
        p("T/d.md"),
        p("T/e.md"),
        &ContentHash::of(b"old"),
        Some(b"new"),
        MAX,
    )
    .expect(N);
    assert_eq!(bytes_of(s, "T/e.md"), b"new", "{N}: moved with new bytes");
}

fn rename_new_checks_hash<S: ArtifactStore + ?Sized>(s: &S) {
    const N: &str = "rename_new_checks_hash";
    seed(s, "T/a.md", b"from");
    let r = s.rename_new(p("T/a.md"), p("T/b.md"), &ContentHash::of(b"x"), None, MAX);
    assert!(
        matches!(r, Err(StoreError::Conflict { .. })),
        "{N}: wrong hash"
    );
    assert_eq!(bytes_of(s, "T/a.md"), b"from", "{N}: source kept");
    assert!(
        matches!(s.read(p("T/b.md"), MAX), Err(StoreError::NotFound { .. })),
        "{N}: nothing published"
    );
}

fn delete_checks_hash<S: ArtifactStore + ?Sized>(s: &S) {
    const N: &str = "delete_checks_hash";
    seed(s, "T/a.md", b"one");
    let r = s.delete(p("T/a.md"), &ContentHash::of(b"x"), MAX);
    assert!(
        matches!(r, Err(StoreError::Conflict { .. })),
        "{N}: wrong hash"
    );
    assert_eq!(bytes_of(s, "T/a.md"), b"one", "{N}: file kept");
    s.delete(p("T/a.md"), &ContentHash::of(b"one"), MAX)
        .expect(N);
    assert!(
        matches!(s.read(p("T/a.md"), MAX), Err(StoreError::NotFound { .. })),
        "{N}: deleted"
    );
}

fn read_refuses_over_max<S: ArtifactStore + ?Sized>(s: &S) {
    const N: &str = "read_refuses_over_max";
    seed(s, "T/a.md", b"0123456789");
    let r = s.read(p("T/a.md"), 5);
    assert!(
        matches!(
            r,
            Err(StoreError::TooLarge {
                size: 10,
                max: 5,
                ..
            })
        ),
        "{N}: over"
    );
    assert_eq!(
        s.read(p("T/a.md"), 10).expect(N),
        b"0123456789",
        "{N}: at max"
    );
    assert_eq!(s.len(p("T/a.md")).expect(N), 10, "{N}: len");
    assert!(
        matches!(s.read(p("T/zz.md"), 5), Err(StoreError::NotFound { .. })),
        "{N}: missing"
    );
}

fn dotdot_refused<S: ArtifactStore + ?Sized>(s: &S) {
    const N: &str = "dotdot_refused";
    seed(s, "T/a.md", b"one");
    let h = ContentHash::of(b"one");
    let out = p("../x.md");
    let refused = |r: Result<(), StoreError>, what: &str| {
        assert!(
            matches!(r, Err(StoreError::OutsideRoot { .. })),
            "{N}: {what}"
        );
    };
    refused(s.read(out, MAX).map(drop), "read");
    refused(s.create_new(out, b"x"), "create_new");
    refused(s.replace(out, b"x", &h, MAX), "replace");
    refused(s.delete(out, &h, MAX), "delete");
    refused(s.rename_new(out, p("T/b.md"), &h, None, MAX), "rename from");
    refused(
        s.rename_new(p("T/a.md"), p("T/../../b.md"), &h, None, MAX),
        "rename to",
    );
    assert_eq!(bytes_of(s, "T/a.md"), b"one", "{N}: source kept");
}

fn canonical_refuses_dotdot<S: ArtifactStore + ?Sized>(s: &S) {
    let r = s.canonical(p("../x.md"));
    assert!(
        matches!(r, Err(StoreError::OutsideRoot { .. })),
        "canonical_refuses_dotdot"
    );
}

fn canonical_is_stable<S: ArtifactStore + ?Sized>(s: &S) {
    const N: &str = "canonical_is_stable";
    seed(s, "T/a.md", b"one");
    let a = s.canonical(p("T/a.md")).expect(N);
    assert!(a.is_absolute(), "{N}: absolute");
    assert_eq!(a, s.canonical(p("T/a.md")).expect(N), "{N}: same rel");
    assert_ne!(a, s.canonical(p("T/b.md")).expect(N), "{N}: other rel");
}

fn list_sorts_dirs_and_md_files<S: ArtifactStore + ?Sized>(s: &S) {
    const N: &str = "list_sorts_dirs_and_md_files";
    for f in [
        "T/c.md",
        "T/a.md",
        "T/B.md",
        "T/note.txt",
        "T/zed/x.md",
        "T/Alpha/x.md",
    ] {
        seed(s, f, b"x");
    }
    let l = s.list(p("T")).expect(N);
    assert_eq!(l.dirs, ["Alpha", "zed"], "{N}: dirs, case-insensitive");
    assert_eq!(
        l.files,
        ["a.md", "B.md", "c.md"],
        "{N}: .md only, case-insensitive"
    );
    assert!(
        matches!(s.list(p("nope")), Err(StoreError::NotFound { .. })),
        "{N}: missing dir"
    );
}

fn dir_state_present_missing_blocked<S: ArtifactStore + ?Sized>(s: &S) {
    const N: &str = "dir_state_present_missing_blocked";
    seed(s, "T/a.md", b"x");
    assert_eq!(s.dir_state(p("T")), DirState::Present, "{N}: present");
    assert_eq!(s.dir_state(p("Nope")), DirState::Missing, "{N}: missing");
    assert_eq!(
        s.dir_state(p("T/a.md")),
        DirState::Blocked,
        "{N}: a file is blocked"
    );
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::HashMap;

    use super::*;
    use crate::ports::{ArtifactMover, ArtifactReader, DirListing, FileWriter};

    /// In-test stub; `strict` false makes `replace` ignore `expected` (the wrong-but-plausible one).
    struct Stub {
        files: RefCell<HashMap<String, Vec<u8>>>,
        strict: bool,
    }

    fn key(rel: &Path) -> String {
        rel.to_string_lossy().into_owned()
    }

    fn bad(rel: &Path) -> Option<StoreError> {
        crate::ports::normal_only(rel).err()
    }

    impl ArtifactReader for Stub {
        fn canonical(&self, rel: &Path) -> Result<std::path::PathBuf, StoreError> {
            crate::ports::normal_only(rel)?;
            Ok(Path::new("/stub").join(key(rel)))
        }
        fn read(&self, rel: &Path, max: u64) -> Result<Vec<u8>, StoreError> {
            if let Some(e) = bad(rel) {
                return Err(e);
            }
            let b = self.files.borrow().get(&key(rel)).cloned();
            let b = b.ok_or_else(|| StoreError::NotFound { path: rel.into() })?;
            let size = b.len() as u64;
            if size > max {
                return Err(StoreError::TooLarge {
                    path: rel.into(),
                    size,
                    max,
                });
            }
            Ok(b)
        }
        fn len(&self, rel: &Path) -> Result<u64, StoreError> {
            self.read(rel, u64::MAX).map(|b| b.len() as u64)
        }
        fn list(&self, rel: &Path) -> Result<DirListing, StoreError> {
            let pre = format!("{}/", key(rel));
            let mut out = DirListing::default();
            for k in self.files.borrow().keys() {
                let Some(rest) = k.strip_prefix(&pre) else {
                    continue;
                };
                match rest.split_once('/') {
                    Some((d, _)) if !out.dirs.iter().any(|x| x == d) => out.dirs.push(d.into()),
                    None if rest.ends_with(".md") => out.files.push(rest.into()),
                    _ => {}
                }
            }
            if out.dirs.is_empty() && out.files.is_empty() && !self.has_dir(rel) {
                return Err(StoreError::NotFound { path: rel.into() });
            }
            let k = |n: &String| (n.to_lowercase(), n.clone());
            out.dirs.sort_by_key(k);
            out.files.sort_by_key(k);
            Ok(out)
        }
        fn dir_state(&self, rel: &Path) -> DirState {
            if self.files.borrow().contains_key(&key(rel)) {
                DirState::Blocked
            } else if self.has_dir(rel) {
                DirState::Present
            } else {
                DirState::Missing
            }
        }
    }

    impl Stub {
        fn has_dir(&self, rel: &Path) -> bool {
            let pre = format!("{}/", key(rel));
            self.files.borrow().keys().any(|k| k.starts_with(&pre))
        }
        fn check(&self, rel: &Path, expected: &ContentHash, max: u64) -> Result<(), StoreError> {
            let cur = self.read(rel, max)?;
            if ContentHash::of(&cur) != *expected {
                return Err(StoreError::Conflict {
                    path: rel.into(),
                    expected: expected.as_str().into(),
                    actual: ContentHash::of(&cur).as_str().into(),
                });
            }
            Ok(())
        }
    }

    impl FileWriter for Stub {
        fn create_new(&self, rel: &Path, bytes: &[u8]) -> Result<(), StoreError> {
            if let Some(e) = bad(rel) {
                return Err(e);
            }
            let mut f = self.files.borrow_mut();
            if f.contains_key(&key(rel)) {
                return Err(StoreError::Exists { path: rel.into() });
            }
            f.insert(key(rel), bytes.to_vec());
            Ok(())
        }
        fn replace(
            &self,
            rel: &Path,
            b: &[u8],
            e: &ContentHash,
            max: u64,
        ) -> Result<(), StoreError> {
            if self.strict {
                self.check(rel, e, max)?;
            } else {
                self.read(rel, max)?;
            }
            self.files.borrow_mut().insert(key(rel), b.to_vec());
            Ok(())
        }
        fn delete(&self, rel: &Path, e: &ContentHash, max: u64) -> Result<(), StoreError> {
            self.check(rel, e, max)?;
            self.files.borrow_mut().remove(&key(rel));
            Ok(())
        }
    }

    impl ArtifactMover for Stub {
        fn rename_new(
            &self,
            from: &Path,
            to: &Path,
            e: &ContentHash,
            bytes: Option<&[u8]>,
            max: u64,
        ) -> Result<(), StoreError> {
            if let Some(err) = bad(to) {
                return Err(err);
            }
            self.check(from, e, max)?;
            let cur = self.read(from, max)?;
            self.create_new(to, bytes.unwrap_or(&cur))?;
            self.files.borrow_mut().remove(&key(from));
            Ok(())
        }
    }

    fn stub(strict: bool) -> Box<Stub> {
        Box::new(Stub {
            files: RefCell::default(),
            strict,
        })
    }

    #[test]
    #[should_panic(expected = "replace_with_wrong_hash_conflicts")]
    fn lax_replace_is_caught() {
        run_all(|| stub(false));
    }

    #[test]
    fn correct_stub_passes() {
        run_all(|| stub(true));
    }
}
