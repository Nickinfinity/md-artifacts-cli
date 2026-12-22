#![allow(clippy::unwrap_used)] // test-only helpers: a failed fs read is a test failure
//! Architecture guard (W12, plan §4.5, T12.2): every `pub struct` / `pub trait` in `crates/*/src`
//! documents its `Pattern:`; the dependency direction core ← vault ← ops ← mda holds; no
//! interior-mutable statics outside tests (D-173). Scans comment-stripped source through the
//! shared scanner (`source_scan/`, D-170).

mod source_scan;

use source_scan::{bad_statics, names_word, rs_files, undocumented_items};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Crate directory names under `crates/` that have a `src/`.
fn crate_names() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(root().join("crates"))
        .unwrap()
        .flatten()
        .filter(|e| e.path().join("src").is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

/// Non-test source files of one crate, as `(path relative to the repo root, source)`.
fn sources(krate: &str) -> Vec<(String, String)> {
    let mut files = Vec::new();
    rs_files(&root().join("crates").join(krate).join("src"), &mut files);
    files.sort();
    files
        .into_iter()
        .map(|f| {
            let rel = f
                .strip_prefix(root())
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            (
                rel.trim_start_matches("crates/").to_string(),
                std::fs::read_to_string(&f).unwrap(),
            )
        })
        .filter(|(rel, _)| !rel.ends_with("/tests.rs") && !rel.contains("/tests/"))
        .collect()
}

#[test]
fn scanner_reports_pub_struct_without_pattern() {
    let src = "/// A thing.\n#[derive(Debug)]\npub struct A;\n/// Pattern: DTO\n#[derive(\n    Debug,\n)]\npub struct B;\npub(crate) struct C;\npub trait T {}\n";
    let got: Vec<String> = undocumented_items(src)
        .into_iter()
        .map(|(_, n)| n)
        .collect();
    assert_eq!(got, ["A", "T"]);
}

#[test]
fn scanner_ignores_test_modules_and_test_items() {
    let src = "#[cfg(test)]\nmod tests {\n    pub struct A;\n}\n#[cfg(test)]\nthread_local! {\n    static X: Cell<u8> = Cell::new(0);\n}\n// pub struct B;\n";
    assert!(undocumented_items(src).is_empty());
    assert!(bad_statics(src).is_empty());
}

#[test]
fn scanner_cfg_test_one_line_item_ends_there() {
    let got = undocumented_items("#[cfg(test)]\nfn a() {}\npub struct Y;\n");
    assert_eq!(got.into_iter().map(|(_, n)| n).collect::<Vec<_>>(), ["Y"]);
}

#[test]
fn scanner_statics_rule() {
    let bad = bad_statics(
        "static X: AtomicUsize = AtomicUsize::new(0);\nstatic mut Y: u8 = 0;\npub(in crate::x) static W: Mutex<u8> = M;\nthread_local! {\n    static Z: Cell<u8> = Cell::new(1);\n}\n",
    );
    let names: Vec<&str> = bad.iter().map(|(_, n, _)| n.as_str()).collect();
    assert_eq!(names, ["X", "Y", "W", "thread_local", "Z"]);
    assert!(bad_statics("static R: LazyLock<Regex> = LazyLock::new(|| r());\nstatic O: OnceLock<u8> = OnceLock::new();\nstruct S { c: RefCell<u8> }\n").is_empty());
}

#[test]
fn scanner_names_crate_in_code_only() {
    assert_eq!(
        names_word(
            "// mda_vault\nuse mda_vault::X;\nlet a = \"mda_vault\";\n",
            "mda_vault"
        ),
        [2]
    );
}

/// `<crate>/src/<path>::<Item>` rows of every undocumented item of a crate.
fn undocumented_rows(krate: &str) -> BTreeSet<String> {
    sources(krate)
        .into_iter()
        .flat_map(|(rel, src)| {
            undocumented_items(&src)
                .into_iter()
                .map(move |(_, n)| format!("{rel}::{n}"))
        })
        .collect()
}

#[test]
fn pub_items_document_their_pattern() {
    let report: Vec<String> = crate_names()
        .iter()
        .flat_map(|k| undocumented_rows(k))
        .map(|r| format!("missing `Pattern:` doc: {r}"))
        .collect();
    assert!(report.is_empty(), "\n{}", report.join("\n"));
}

/// The workspace crates each crate may depend on (`[dependencies]` only).
const DEPS: [(&str, &[&str]); 4] = [
    ("mda-core", &[]),
    ("mda-vault", &["mda-core"]),
    ("mda-ops", &["mda-core", "mda-vault"]),
    ("mda", &["mda-ops"]),
];

fn workspace_deps(krate: &str) -> BTreeSet<String> {
    let toml =
        std::fs::read_to_string(root().join("crates").join(krate).join("Cargo.toml")).unwrap();
    let mut on = false;
    let mut out = BTreeSet::new();
    for l in toml.lines().map(str::trim) {
        if l.starts_with('[') {
            on = l == "[dependencies]";
        } else if on {
            let key = l.split(['=', '.', ' ']).next().unwrap_or("");
            if key == "mda" || key.starts_with("mda-") {
                out.insert(key.to_string());
            }
        }
    }
    out
}

#[test]
fn dependency_direction_holds() {
    for (k, allowed) in DEPS {
        let want: BTreeSet<String> = allowed.iter().map(|s| s.to_string()).collect();
        assert_eq!(workspace_deps(k), want, "{k}: workspace dependencies");
    }
    let hits: Vec<String> = sources("mda")
        .iter()
        .flat_map(|(rel, src)| {
            ["mda_core", "mda_vault"].into_iter().flat_map(move |w| {
                names_word(src, w)
                    .into_iter()
                    .map(move |l| format!("{rel}:{l} {w}"))
            })
        })
        .collect();
    assert!(
        hits.is_empty(),
        "crates/mda/src names core / vault:\n{}",
        hits.join("\n")
    );
}

#[test]
fn no_statics_outside_tests_but_the_tmp_counter() {
    let mut hits = Vec::new();
    for k in crate_names() {
        for (rel, src) in sources(&k) {
            for (line, name, why) in bad_statics(&src) {
                let row = format!("{rel}::{name}");
                if row != "mda-vault/src/adapters/writer.rs::TMP_COUNTER" {
                    hits.push(format!("{rel}:{line} {name}: {why}"));
                }
            }
        }
    }
    assert!(hits.is_empty(), "statics (D-173):\n{}", hits.join("\n"));
}
