//! OpMeta of the leetcode / types / vault group (W2a T2.3).
use mda_ops::command::{OpClass, OpMeta};

#[test]
fn leetcode_read() {
    type R = mda_ops::leetcode::ReadRequest;
    assert_eq!(<R as OpMeta>::NAME, "leetcode.read");
    assert_eq!(<R as OpMeta>::CLASS, OpClass::Read);
}

#[test]
fn leetcode_create() {
    type R = mda_ops::leetcode_create::CreateRequest;
    assert_eq!(<R as OpMeta>::NAME, "leetcode.create");
    assert_eq!(<R as OpMeta>::CLASS, OpClass::VaultWrite);
}

#[test]
fn leetcode_record_outcome() {
    type R = mda_ops::leetcode_outcome::RecordOutcomeRequest;
    assert_eq!(<R as OpMeta>::NAME, "leetcode.record_outcome");
    assert_eq!(<R as OpMeta>::CLASS, OpClass::VaultWrite);
}

#[test]
fn leetcode_outcome() {
    type R = mda_ops::leetcode_put::WriteRequest;
    assert_eq!(<R as OpMeta>::NAME, "leetcode.write");
    assert_eq!(<R as OpMeta>::CLASS, OpClass::VaultWrite);
}

#[test]
fn types_list() {
    type R = mda_ops::types::ListTypesRequest;
    assert_eq!(<R as OpMeta>::NAME, "types.list");
    assert_eq!(<R as OpMeta>::CLASS, OpClass::Read);
}

#[test]
fn types_set_enabled() {
    type R = mda_ops::types::SetEnabledRequest;
    assert_eq!(<R as OpMeta>::NAME, "types.set_enabled");
    assert_eq!(<R as OpMeta>::CLASS, OpClass::Config);
}

#[test]
fn types_set_location() {
    type R = mda_ops::types::SetLocationRequest;
    assert_eq!(<R as OpMeta>::NAME, "types.set_location");
    assert_eq!(<R as OpMeta>::CLASS, OpClass::Config);
}

#[test]
fn types_move_plan() {
    type R = mda_ops::types_move::PlanRequest;
    assert_eq!(<R as OpMeta>::NAME, "types.move.plan");
    assert_eq!(<R as OpMeta>::CLASS, OpClass::Read);
}

#[test]
fn types_move_apply() {
    type R = mda_ops::types_move::ApplyRequest;
    assert_eq!(<R as OpMeta>::NAME, "types.move.apply");
    assert_eq!(<R as OpMeta>::CLASS, OpClass::VaultWrite);
}

#[test]
fn config_get() {
    type R = mda_ops::vault::ConfigGetRequest;
    assert_eq!(<R as OpMeta>::NAME, "config.get");
    assert_eq!(<R as OpMeta>::CLASS, OpClass::Read);
}

#[test]
fn vault_inspect() {
    type R = mda_ops::vault::InspectRequest;
    assert_eq!(<R as OpMeta>::NAME, "vault.inspect");
    assert_eq!(<R as OpMeta>::CLASS, OpClass::Read);
}

#[test]
fn vault_list() {
    type R = mda_ops::vault::ListRequest;
    assert_eq!(<R as OpMeta>::NAME, "vault.list");
    assert_eq!(<R as OpMeta>::CLASS, OpClass::Read);
}

#[test]
fn vault_select() {
    type R = mda_ops::vault::SelectRequest;
    assert_eq!(<R as OpMeta>::NAME, "vault.select");
    assert_eq!(<R as OpMeta>::CLASS, OpClass::Config);
}

#[test]
fn vault_use() {
    type R = mda_ops::vault::UseRequest;
    assert_eq!(<R as OpMeta>::NAME, "vault.use");
    assert_eq!(<R as OpMeta>::CLASS, OpClass::Config);
}
