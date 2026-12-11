//! `mda naming output`: human output and exit codes.
#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)] // reason: tests fail loudly

mod common;
use common::run;

const VAULT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/vault");

fn out(args: &[&str]) -> (Option<i32>, String, String) {
    let mut a = vec!["--vault", VAULT, "naming", "output"];
    a.extend_from_slice(args);
    let o = run(&a, b"");
    (
        o.status.code(),
        String::from_utf8(o.stdout).unwrap(),
        String::from_utf8(o.stderr).unwrap(),
    )
}

#[test]
fn prints_the_name() {
    assert_eq!(
        out(&["Templates/component.md"]),
        (
            Some(0),
            "component.tsx\ncandidates: .\n".into(),
            String::new()
        )
    );
}

#[test]
fn typed_name_wins() {
    let (code, o, _) = out(&["Templates/component.md", "--file-name", "Btn"]);
    assert_eq!((code, o.as_str()), (Some(0), "Btn.tsx\ncandidates: .\n"));
}

#[test]
fn refusal_is_english_and_nonzero() {
    let (code, o, e) = out(&["Templates/component.md", "--file-name", "../x"]);
    assert_ne!(code, Some(0));
    assert!(o.is_empty(), "{o}");
    assert!(
        e.contains("naming.path_injection: the file name contains a path separator"),
        "{e}"
    );
    assert!(e.contains("fileName"), "{e}");
}

#[test]
fn json_is_the_response() {
    let (_, o, _) = out(&["Templates/component.md", "--json"]);
    assert_eq!(
        o.trim(),
        r#"{"fileName":"component.tsx","candidates":[""]}"#
    );
}

fn values_file(name: &str, json: &str) -> String {
    let p = std::env::temp_dir().join(format!("mda-nv-{}-{name}.json", std::process::id()));
    std::fs::write(&p, json).unwrap();
    p.to_str().unwrap().to_owned()
}

#[test]
fn values_render_the_sugdir_tokens() {
    let vault = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/vault_delivery");
    let v = values_file("ok", r#"{"VK-m":"app"}"#);
    let o = run(
        &[
            "--vault",
            vault,
            "naming",
            "output",
            "Templates/tok.md",
            "--values",
            &v,
            "--json",
        ],
        b"",
    );
    assert_eq!(o.status.code(), Some(0));
    let out = String::from_utf8(o.stdout).unwrap();
    assert_eq!(
        out.trim(),
        r#"{"fileName":"tok.txt","candidates":["src/app",""]}"#
    );
    let h = run(
        &[
            "--vault",
            vault,
            "naming",
            "output",
            "Templates/tok.md",
            "--values",
            &v,
        ],
        b"",
    );
    assert_eq!(
        String::from_utf8(h.stdout).unwrap(),
        "tok.txt\ncandidates: src/app, .\n"
    );
}

#[test]
fn bad_values_json_is_a_bad_request() {
    let v = values_file("bad", "[1]");
    let (code, o, e) = out(&["Templates/component.md", "--values", &v]);
    assert_eq!(code, Some(1));
    assert!(o.is_empty(), "{o}");
    assert!(e.starts_with("op.bad_request"), "{e}");
}
