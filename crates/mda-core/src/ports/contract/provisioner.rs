//! Contract suite for `PathProvisioner::ensure_dirs` (W10, D-136): newly created dirs only,
//! outermost first; a file segment is `NotDir`; a path leaving the root is `OutsideRoot`.
// A test suite shipped behind a feature: assertions panic by design.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

use crate::ports::{FileWriter, PathProvisioner, StoreError};

/// A provisioner and a writer over the same (fresh) root.
pub type ProvisionerFixture = (Box<dyn PathProvisioner>, Box<dyn FileWriter>);

fn rels(v: Vec<PathBuf>) -> Vec<String> {
    v.iter()
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .collect()
}

/// Run every `ensure_dirs` check, each on a fresh fixture from `make`.
///
/// # Examples
///
/// ```no_run
/// # fn make() -> mda_core::ports::contract::provisioner::ProvisionerFixture { unimplemented!() }
/// mda_core::ports::contract::provisioner::run_provisioner(make);
/// ```
pub fn run_provisioner(make: impl Fn() -> ProvisionerFixture) {
    let (p, _) = make();
    assert_eq!(
        rels(p.ensure_dirs(Path::new("a/b/c")).unwrap()),
        ["a", "a/b", "a/b/c"]
    );
    assert!(p.ensure_dirs(Path::new("a/b/c")).unwrap().is_empty());
    assert_eq!(
        rels(p.ensure_dirs(Path::new("a/b/d/e")).unwrap()),
        ["a/b/d", "a/b/d/e"]
    );

    let (p, w) = make();
    w.create_new(Path::new("f.md"), b"x").unwrap();
    let e = p.ensure_dirs(Path::new("f.md/sub")).unwrap_err();
    assert!(
        matches!(e, StoreError::NotDir { .. }),
        "file segment: {e:?}"
    );

    let (p, _) = make();
    let e = p.ensure_dirs(Path::new("../x")).unwrap_err();
    assert!(matches!(e, StoreError::OutsideRoot { .. }), "dotdot: {e:?}");
    let e = p.ensure_dirs(Path::new("ok/../../x")).unwrap_err();
    assert!(
        matches!(e, StoreError::OutsideRoot { .. }),
        "inner dotdot: {e:?}"
    );
}
