//! Regression guards for the executor seam (T2.8, D-21): the catalog, the printer table and the
//! policy sink.
//!
//! Pattern: Value Object (test guards).
mod common;

use mda::cli::output::human::HumanFormatter;
use mda_ops::EngineClient;
use mda_ops::command::OpClass::{self, Config, Read, VaultWrite, WorkspaceWrite};
use mda_ops::command::{catalog::OpCatalog, factory};
use mda_ops::executor::policy::AllowAll;
use mda_ops::executor::{Caller, FrontEnd, Policy};
use mda_ops::{OpError, Root, testing::Fixture};

/// Plan 7.1, one row per registered op (48 since W3b: the migrate ops are gone; 49 with `artifact.repair_title`, 51 with `artifact.block.add|delete`, W8).
const CLASSES: &[(&str, OpClass)] = &[
    ("artifact.block.add", VaultWrite),
    ("artifact.block.delete", VaultWrite),
    ("artifact.create", VaultWrite),
    ("artifact.delete", VaultWrite),
    ("artifact.patch", VaultWrite),
    ("artifact.prefill", Read),
    ("artifact.read", Read),
    ("artifact.rename", VaultWrite),
    ("artifact.render", Read),
    ("artifact.repair_title", VaultWrite),
    ("artifact.tree", Read),
    ("artifact.update", VaultWrite),
    ("artifact.write_file", WorkspaceWrite),
    ("config.get", Read),
    ("index.create", VaultWrite),
    ("index.heal", VaultWrite),
    ("index.plan", Read),
    ("index.run", WorkspaceWrite),
    ("leetcode.create", VaultWrite),
    ("leetcode.read", Read),
    ("leetcode.record_outcome", VaultWrite),
    ("leetcode.write", VaultWrite),
    ("naming.check", Read),
    ("naming.output", Read),
    ("render.text", Read),
    ("system.ops", Read),
    ("system.version", Read),
    ("types.list", Read),
    ("types.move.apply", VaultWrite),
    ("types.move.plan", Read),
    ("types.set_enabled", Config),
    ("types.set_location", Config),
    ("vars.file.new", VaultWrite),
    ("vars.list", Read),
    ("vars.meta.tags", VaultWrite),
    ("vars.search", Read),
    ("vars.subset.add", VaultWrite),
    ("vars.subset.delete", VaultWrite),
    ("vars.subset.describe", VaultWrite),
    ("vars.subset.rename", VaultWrite),
    ("vars.var.add", VaultWrite),
    ("vars.var.delete", VaultWrite),
    ("vars.var.rename", VaultWrite),
    ("vars.var.set", VaultWrite),
    ("varsets.apply", Read),
    ("varsets.match", Read),
    ("varsets.save", VaultWrite),
    ("vault.inspect", Read),
    ("vault.list", Read),
    ("vault.select", Config),
    ("vault.use", Config),
    ("vault.validate", Read),
];

#[test]
fn catalog_has_one_row_per_op_each_with_its_plan_class() {
    let rows = OpCatalog::new(factory()).list();
    assert_eq!(rows.len(), 52);
    let got: Vec<_> = rows.iter().map(|r| (r.name, r.class)).collect();
    assert_eq!(got, CLASSES);
    let names: Vec<_> = mda_ops::ops().iter().map(|r| r.name).collect();
    assert_eq!(names, rows.iter().map(|r| r.name).collect::<Vec<_>>());
}

#[test]
fn every_catalog_op_has_a_printer_entry() {
    let missing: Vec<_> = OpCatalog::new(factory())
        .list()
        .iter()
        .map(|r| r.name)
        .filter(|n| !HumanFormatter::has_entry(n))
        .collect();
    assert!(missing.is_empty(), "no printer row: {missing:?}");
}

/// Test-local policy: refuses everything.
struct DenyAll;

impl Policy for DenyAll {
    fn check(
        &self,
        _caller: &Caller,
        _cmd: &dyn mda_ops::command::OpCommand,
    ) -> Result<(), OpError> {
        Err(OpError::new("op.unknown"))
    }
}

#[test]
fn deny_all_policy_refuses_create_and_writes_nothing() {
    let tmp = std::env::temp_dir().join(format!("mda-op-classes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/vault");
    common::copy_tree(&fixture, &tmp);
    let target = tmp.join("Templates/guard-new.md");
    assert!(!target.exists());

    let ctx = Fixture::new(Some(Root::new(&tmp).unwrap()));
    let caller = Caller {
        front: FrontEnd::Cli,
        allow_write: true,
    };
    let client = ctx.client_with_policy(caller, Box::new(DenyAll));
    let params = serde_json::json!({"path": "Templates/guard-new.md",
        "model": {"artifactType": "Template", "title": "guard-new", "blocks": [{"code": "x"}]}});
    let err = client.call("artifact.create", params.clone()).unwrap_err();
    assert_eq!(err.code, "op.unknown");
    assert!(!target.exists(), "denied write reached the disk");

    // control: the same request through AllowAll does write, so the sink check is meaningful
    let ok = ctx.client_with_policy(caller, Box::new(AllowAll));
    ok.call("artifact.create", params).unwrap();
    assert!(target.exists());
    std::fs::remove_dir_all(&tmp).unwrap();
}
