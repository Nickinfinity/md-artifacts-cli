//! Every request of the index / vars group knows its registered name and op class (plan 7.1).

use mda_ops::command::{OpClass, OpMeta};

#[test]
fn index_plan() {
    assert_eq!(<mda_ops::index::PlanRequest as OpMeta>::NAME, "index.plan");
    assert_eq!(
        <mda_ops::index::PlanRequest as OpMeta>::CLASS,
        OpClass::Read
    );
}

#[test]
fn index_run() {
    assert_eq!(<mda_ops::index::RunRequest as OpMeta>::NAME, "index.run");
    assert_eq!(
        <mda_ops::index::RunRequest as OpMeta>::CLASS,
        OpClass::WorkspaceWrite
    );
}

#[test]
fn index_create() {
    assert_eq!(
        <mda_ops::index_create::CreateIndexRequest as OpMeta>::NAME,
        "index.create"
    );
    assert_eq!(
        <mda_ops::index_create::CreateIndexRequest as OpMeta>::CLASS,
        OpClass::VaultWrite
    );
}

#[test]
fn migrate_frontmatter_plan() {
    assert_eq!(
        <mda_ops::migrate::PlanRequest as OpMeta>::NAME,
        "migrate.frontmatter.plan"
    );
    assert_eq!(
        <mda_ops::migrate::PlanRequest as OpMeta>::CLASS,
        OpClass::Read
    );
}

#[test]
fn migrate_frontmatter_apply() {
    assert_eq!(
        <mda_ops::migrate::ApplyRequest as OpMeta>::NAME,
        "migrate.frontmatter.apply"
    );
    assert_eq!(
        <mda_ops::migrate::ApplyRequest as OpMeta>::CLASS,
        OpClass::VaultWrite
    );
}

#[test]
fn vault_validate() {
    assert_eq!(
        <mda_ops::validate::ValidateRequest as OpMeta>::NAME,
        "vault.validate"
    );
    assert_eq!(
        <mda_ops::validate::ValidateRequest as OpMeta>::CLASS,
        OpClass::Read
    );
}

#[test]
fn varsets_match() {
    assert_eq!(
        <mda_ops::varsets::MatchRequest as OpMeta>::NAME,
        "varsets.match"
    );
    assert_eq!(
        <mda_ops::varsets::MatchRequest as OpMeta>::CLASS,
        OpClass::Read
    );
}

#[test]
fn varsets_apply() {
    assert_eq!(
        <mda_ops::varsets::ApplyRequest as OpMeta>::NAME,
        "varsets.apply"
    );
    assert_eq!(
        <mda_ops::varsets::ApplyRequest as OpMeta>::CLASS,
        OpClass::Read
    );
}

#[test]
fn varsets_save() {
    assert_eq!(
        <mda_ops::varsets::SaveRequest as OpMeta>::NAME,
        "varsets.save"
    );
    assert_eq!(
        <mda_ops::varsets::SaveRequest as OpMeta>::CLASS,
        OpClass::VaultWrite
    );
}

#[test]
fn vars_list() {
    assert_eq!(<mda_ops::vars::ListRequest as OpMeta>::NAME, "vars.list");
    assert_eq!(<mda_ops::vars::ListRequest as OpMeta>::CLASS, OpClass::Read);
}

#[test]
fn vars_search() {
    assert_eq!(
        <mda_ops::vars::SearchRequest as OpMeta>::NAME,
        "vars.search"
    );
    assert_eq!(
        <mda_ops::vars::SearchRequest as OpMeta>::CLASS,
        OpClass::Read
    );
}

#[test]
fn vars_file_new() {
    assert_eq!(
        <mda_ops::vars::NewFileRequest as OpMeta>::NAME,
        "vars.file.new"
    );
    assert_eq!(
        <mda_ops::vars::NewFileRequest as OpMeta>::CLASS,
        OpClass::VaultWrite
    );
}

#[test]
fn vars_meta_tags() {
    assert_eq!(
        <mda_ops::vars::TagsRequest as OpMeta>::NAME,
        "vars.meta.tags"
    );
    assert_eq!(
        <mda_ops::vars::TagsRequest as OpMeta>::CLASS,
        OpClass::VaultWrite
    );
}

#[test]
fn vars_subset_add() {
    assert_eq!(
        <mda_ops::vars::SubsetAddRequest as OpMeta>::NAME,
        "vars.subset.add"
    );
    assert_eq!(
        <mda_ops::vars::SubsetAddRequest as OpMeta>::CLASS,
        OpClass::VaultWrite
    );
}

#[test]
fn vars_subset_rename() {
    assert_eq!(
        <mda_ops::vars::SubsetRenameRequest as OpMeta>::NAME,
        "vars.subset.rename"
    );
    assert_eq!(
        <mda_ops::vars::SubsetRenameRequest as OpMeta>::CLASS,
        OpClass::VaultWrite
    );
}

#[test]
fn vars_subset_describe() {
    assert_eq!(
        <mda_ops::vars::SubsetDescribeRequest as OpMeta>::NAME,
        "vars.subset.describe"
    );
    assert_eq!(
        <mda_ops::vars::SubsetDescribeRequest as OpMeta>::CLASS,
        OpClass::VaultWrite
    );
}

#[test]
fn vars_subset_delete() {
    assert_eq!(
        <mda_ops::vars::SubsetDeleteRequest as OpMeta>::NAME,
        "vars.subset.delete"
    );
    assert_eq!(
        <mda_ops::vars::SubsetDeleteRequest as OpMeta>::CLASS,
        OpClass::VaultWrite
    );
}

#[test]
fn vars_var_add() {
    assert_eq!(
        <mda_ops::vars::VarAddRequest as OpMeta>::NAME,
        "vars.var.add"
    );
    assert_eq!(
        <mda_ops::vars::VarAddRequest as OpMeta>::CLASS,
        OpClass::VaultWrite
    );
}

#[test]
fn vars_var_rename() {
    assert_eq!(
        <mda_ops::vars::VarRenameRequest as OpMeta>::NAME,
        "vars.var.rename"
    );
    assert_eq!(
        <mda_ops::vars::VarRenameRequest as OpMeta>::CLASS,
        OpClass::VaultWrite
    );
}

#[test]
fn vars_var_set() {
    assert_eq!(
        <mda_ops::vars::VarSetRequest as OpMeta>::NAME,
        "vars.var.set"
    );
    assert_eq!(
        <mda_ops::vars::VarSetRequest as OpMeta>::CLASS,
        OpClass::VaultWrite
    );
}

#[test]
fn vars_var_delete() {
    assert_eq!(
        <mda_ops::vars::VarDeleteRequest as OpMeta>::NAME,
        "vars.var.delete"
    );
    assert_eq!(
        <mda_ops::vars::VarDeleteRequest as OpMeta>::CLASS,
        OpClass::VaultWrite
    );
}
