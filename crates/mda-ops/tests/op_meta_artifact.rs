//! Every request of the artifact group names its op and class (W2a T2.1).

use mda_ops::command::{OpClass, OpMeta};

#[test]
fn artifact_readrequest() {
    assert_eq!(
        <mda_ops::artifact::ReadRequest as OpMeta>::NAME,
        "artifact.read"
    );
    assert_eq!(
        <mda_ops::artifact::ReadRequest as OpMeta>::CLASS,
        OpClass::Read
    );
}

#[test]
fn artifact_treerequest() {
    assert_eq!(
        <mda_ops::artifact::TreeRequest as OpMeta>::NAME,
        "artifact.tree"
    );
    assert_eq!(
        <mda_ops::artifact::TreeRequest as OpMeta>::CLASS,
        OpClass::Read
    );
}

#[test]
fn artifact_write_createrequest() {
    assert_eq!(
        <mda_ops::artifact_write::CreateRequest as OpMeta>::NAME,
        "artifact.create"
    );
    assert_eq!(
        <mda_ops::artifact_write::CreateRequest as OpMeta>::CLASS,
        OpClass::VaultWrite
    );
}

#[test]
fn artifact_write_updaterequest() {
    assert_eq!(
        <mda_ops::artifact_write::UpdateRequest as OpMeta>::NAME,
        "artifact.update"
    );
    assert_eq!(
        <mda_ops::artifact_write::UpdateRequest as OpMeta>::CLASS,
        OpClass::VaultWrite
    );
}

#[test]
fn artifact_write_patchrequest() {
    assert_eq!(
        <mda_ops::artifact_write::PatchRequest as OpMeta>::NAME,
        "artifact.patch"
    );
    assert_eq!(
        <mda_ops::artifact_write::PatchRequest as OpMeta>::CLASS,
        OpClass::VaultWrite
    );
}

#[test]
fn artifact_write_deleterequest() {
    assert_eq!(
        <mda_ops::artifact_write::DeleteRequest as OpMeta>::NAME,
        "artifact.delete"
    );
    assert_eq!(
        <mda_ops::artifact_write::DeleteRequest as OpMeta>::CLASS,
        OpClass::VaultWrite
    );
}

#[test]
fn artifact_rename_renamerequest() {
    assert_eq!(
        <mda_ops::artifact_rename::RenameRequest as OpMeta>::NAME,
        "artifact.rename"
    );
    assert_eq!(
        <mda_ops::artifact_rename::RenameRequest as OpMeta>::CLASS,
        OpClass::VaultWrite
    );
}

#[test]
fn render_renderrequest() {
    assert_eq!(
        <mda_ops::render::RenderRequest as OpMeta>::NAME,
        "artifact.render"
    );
    assert_eq!(
        <mda_ops::render::RenderRequest as OpMeta>::CLASS,
        OpClass::Read
    );
}

#[test]
fn render_textrequest() {
    assert_eq!(
        <mda_ops::render::TextRequest as OpMeta>::NAME,
        "render.text"
    );
    assert_eq!(
        <mda_ops::render::TextRequest as OpMeta>::CLASS,
        OpClass::Read
    );
}

#[test]
fn write_file_writefilerequest() {
    assert_eq!(
        <mda_ops::write_file::WriteFileRequest as OpMeta>::NAME,
        "artifact.write_file"
    );
    assert_eq!(
        <mda_ops::write_file::WriteFileRequest as OpMeta>::CLASS,
        OpClass::WorkspaceWrite
    );
}

#[test]
fn prefill_prefillrequest() {
    assert_eq!(
        <mda_ops::prefill::PrefillRequest as OpMeta>::NAME,
        "artifact.prefill"
    );
    assert_eq!(
        <mda_ops::prefill::PrefillRequest as OpMeta>::CLASS,
        OpClass::Read
    );
}

#[test]
fn naming_checkrequest() {
    assert_eq!(
        <mda_ops::naming::CheckRequest as OpMeta>::NAME,
        "naming.check"
    );
    assert_eq!(
        <mda_ops::naming::CheckRequest as OpMeta>::CLASS,
        OpClass::Read
    );
}

#[test]
fn naming_outputrequest() {
    assert_eq!(
        <mda_ops::naming::OutputRequest as OpMeta>::NAME,
        "naming.output"
    );
    assert_eq!(
        <mda_ops::naming::OutputRequest as OpMeta>::CLASS,
        OpClass::Read
    );
}

#[test]
fn artifact_write_repairtitlerequest() {
    assert_eq!(
        <mda_ops::artifact_write::RepairTitleRequest as OpMeta>::NAME,
        "artifact.repair_title"
    );
    assert_eq!(
        <mda_ops::artifact_write::RepairTitleRequest as OpMeta>::CLASS,
        OpClass::VaultWrite
    );
}
