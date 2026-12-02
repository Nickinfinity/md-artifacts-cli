//! `mda vault …` through the real binary: paths, stdout purity, and where the machine file lands.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // reason: tests

mod common;
use common::{bin, copy_tree, json_lines, run, run_cfg, run_with};

const BARE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/vault_bare");

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("mda-clivault-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn stderr(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn select_relative_path_stores_absolute() {
    let parent = tmp("rel");
    copy_tree(std::path::Path::new(BARE), &parent.join("v"));
    let cfg = tmp("rel-cfg");
    let mut cmd = bin();
    cmd.env("MDA_CONFIG_DIR", &cfg).current_dir(&parent);
    let out = run_with(cmd, &["vault", "select", "v"], b"");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let toml = std::fs::read_to_string(cfg.join("config.toml")).unwrap();
    // parsed: the writer picks `'...'` for backslashes, so the text form differs per OS
    let want = mda_ops::Containment::plain(&parent.join("v").canonicalize().unwrap());
    let t: toml::Table = toml::from_str(&toml).unwrap();
    assert_eq!(t["default"].as_str(), want.to_str(), "{toml}");
    assert!(
        String::from_utf8(out.stdout)
            .unwrap()
            .starts_with("selected ")
    );
}

#[test]
fn json_select_is_one_json_line() {
    let v = tmp("json");
    copy_tree(std::path::Path::new(BARE), &v);
    let out = run_cfg(
        &["--json", "vault", "select", v.to_str().unwrap()],
        b"",
        &tmp("json-cfg"),
    );
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(json_lines(&out.stdout).len(), 1);
}

#[test]
fn os_config_dir_lands_inside_temp_home() {
    let home = tmp("home");
    let v = tmp("os-vault");
    copy_tree(std::path::Path::new(BARE), &v);
    let mut cmd = bin();
    cmd.env_remove("MDA_CONFIG_DIR")
        .env("HOME", &home)
        .env_remove("XDG_CONFIG_HOME")
        // Windows reads APPDATA, not HOME: point it at the same temp dir.
        .env("APPDATA", &home);
    let out = run_with(cmd, &["vault", "select", v.to_str().unwrap()], b"");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let rel = if cfg!(windows) {
        "mda/config.toml"
    } else if cfg!(target_os = "macos") {
        "Library/Application Support/mda/config.toml"
    } else {
        ".config/mda/config.toml"
    };
    assert!(home.join(rel).is_file(), "missing {rel}");
}

#[test]
fn explicit_config_dir_leaves_home_untouched() {
    let home = tmp("home2");
    let cfg = tmp("cfg2");
    let v = tmp("v2");
    copy_tree(std::path::Path::new(BARE), &v);
    let mut cmd = bin();
    cmd.env("MDA_CONFIG_DIR", &cfg).env("HOME", &home);
    let out = run_with(cmd, &["vault", "select", v.to_str().unwrap()], b"");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(std::fs::read_dir(&home).unwrap().count(), 0);
    assert!(cfg.join("config.toml").is_file());
}

#[test]
fn relative_config_dir_is_refused() {
    let cwd = tmp("relcfg");
    let v = tmp("v3");
    copy_tree(std::path::Path::new(BARE), &v);
    let mut cmd = bin();
    cmd.env("MDA_CONFIG_DIR", "rel").current_dir(&cwd);
    let out = run_with(cmd, &["vault", "select", v.to_str().unwrap()], b"");
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out).starts_with("config.invalid"),
        "{}",
        stderr(&out)
    );
    assert!(!cwd.join("rel").exists());
}

#[test]
fn bad_bool_is_a_clap_error_and_unknown_vault_exits_1() {
    let cfg = tmp("cfg4");
    let out = run_cfg(&["types", "set-enabled", "Command", "maybe"], b"", &cfg);
    assert_eq!(out.status.code(), Some(2));
    let v = tmp("v4");
    copy_tree(std::path::Path::new(BARE), &v);
    let out = run_cfg(&["vault", "use", v.to_str().unwrap()], b"", &cfg);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out).starts_with("vault.unknown:"),
        "{}",
        stderr(&out)
    );
}

fn validate_copy(tag: &str) -> std::path::PathBuf {
    let d = tmp(tag);
    copy_tree(
        std::path::Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/vault_validate"
        )),
        &d,
    );
    d
}

fn validate(v: &std::path::Path, args: &[&str]) -> (Option<i32>, Vec<String>) {
    let mut a = vec!["--vault", v.to_str().unwrap()];
    a.extend_from_slice(args);
    let o = run(&a, b"");
    let out = String::from_utf8_lossy(&o.stdout)
        .lines()
        .map(str::to_owned)
        .collect();
    (o.status.code(), out)
}

#[test]
fn validate_exit_codes() {
    let v = validate_copy("val");
    let (rc, out) = validate(&v, &["vault", "validate"]);
    assert_eq!(rc, Some(1));
    assert_eq!(out.last().unwrap(), "14 files, 3 errors, 1 warnings");

    let (rc, out) = validate(&v, &["--json", "vault", "validate"]);
    assert_eq!(rc, Some(1));
    assert_eq!(out.len(), 1);
    assert!(serde_json::from_str::<serde_json::Value>(&out[0]).is_ok());

    let (rc, _) = validate(&v, &["call", "vault.validate", "{}"]);
    assert_eq!(rc, Some(0));

    let vars = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/vault_vars");
    let (rc, _) = validate(&vars, &["vault", "validate"]);
    assert_eq!(rc, Some(0));
    std::fs::remove_dir_all(&v).unwrap();
}

#[test]
fn validate_without_vault_fails() {
    let o = run(&["vault", "validate"], b"");
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("vault.not_selected:"));
    assert_eq!(
        json_lines(&run(&["--json", "system", "ops"], b"").stdout).len(),
        1
    );
}

#[cfg(unix)]
#[test]
fn esc_in_path_is_escaped() {
    let v = validate_copy("esc");
    std::fs::write(
        v.join("Variables/e\x1bx.md"),
        "---\nMDArtifact_Type: Variables\ntitle: E\n---\n\n```yaml VKs\nVK-a.b: 1\n```\n",
    )
    .unwrap();
    let o = run(&["--vault", v.to_str().unwrap(), "vault", "validate"], b"");
    assert_eq!(o.status.code(), Some(1));
    assert!(!o.stdout.contains(&0x1b), "raw ESC on stdout");
    assert!(String::from_utf8_lossy(&o.stdout).contains("e\\u{1b}x.md"));
    std::fs::remove_dir_all(&v).unwrap();
}
