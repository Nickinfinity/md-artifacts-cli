//! Literal goldens (D-75): each edit's result on a fixed Variables note, captured from the
//! `variables.rs` mutators before they moved.

use super::*;
use crate::document::{CodeTarget, DocumentParser, DocumentWriter, FmField};
use crate::variables::SubsetRef;
use crate::vks::VksValue;

const FLAT: &str = "---\nMDArtifact_Type: Variables\n---\n# B\n\n```yaml VKs\nVK-a: x\n```\n";
const SETS: &str = "---\nMDArtifact_Type: Variables\n---\n# B\n\n## P\n\nd\n\n```yaml VKs\nVK-a: x\n```\n\n## Q\n\n```yaml VKs\nVK-b: y\n```\n";
const SNIPPET: &str = "---\nMDArtifact_Type: Snippet\n---\n# S\n\n```sh\nls\n```\n";

fn run(e: &dyn DocumentEdit, content: &str, max: usize) -> Result<Edited, EditError> {
    let parsed = DocumentParser::new().parse(content, "Variables/b.md");
    e.apply(&EditContext {
        parsed: &parsed,
        content,
        path: "Variables/b.md",
        max,
    })
}

/// The edited note as text through the writer, so a golden is the bytes a client sees.
fn text(e: &dyn DocumentEdit, content: &str) -> String {
    match run(e, content, 1 << 20) {
        Ok(Edited::Model(m)) => DocumentWriter::new().write(&m, 1 << 20).unwrap(),
        other => format!("{other:?}"),
    }
}

fn at(index: usize, heading: &str) -> SubsetRef {
    SubsetRef {
        index,
        heading: heading.into(),
    }
}

fn s(v: &str) -> VksValue {
    VksValue::Str(v.into())
}

#[test]
fn add_var_appends() {
    let e = AddVar {
        at: None,
        name: "VK-c".into(),
        value: s("z"),
    };
    assert_eq!(
        text(&e, FLAT),
        "---\nMDArtifact_Type: Variables\n---\n# B\n\n```yaml VKs\nVK-a: x\nVK-c: z\n```\n"
    );
    let dup = AddVar {
        at: None,
        name: "VK-a".into(),
        value: s("z"),
    };
    assert!(matches!(run(&dup, FLAT, 1 << 20), Err(EditError::VarExists(n)) if n == "VK-a"));
    let bad = AddVar {
        at: None,
        name: "a".into(),
        value: s("z"),
    };
    assert!(matches!(
        run(&bad, FLAT, 1 << 20),
        Err(EditError::BadName(_))
    ));
}

#[test]
fn rename_set_delete_var() {
    let r = RenameVar {
        at: Some(at(1, "Q")),
        name: "VK-b".into(),
        new_name: "VK-c".into(),
    };
    assert!(text(&r, SETS).contains("VK-c: y"));
    let st = SetVar {
        at: None,
        name: "VK-a".into(),
        value: s("w"),
    };
    assert_eq!(
        text(&st, FLAT),
        "---\nMDArtifact_Type: Variables\n---\n# B\n\n```yaml VKs\nVK-a: w\n```\n"
    );
    let d = DeleteVar {
        at: None,
        name: "VK-a".into(),
    };
    assert!(!text(&d, FLAT).contains("VK-a"));
    let nf = DeleteVar {
        at: None,
        name: "VK-z".into(),
    };
    assert!(matches!(
        run(&nf, FLAT, 1 << 20),
        Err(EditError::VarNotFound(_))
    ));
}

#[test]
fn subset_edits() {
    let out = text(
        &AddSubset {
            heading: " Dev ".into(),
        },
        FLAT,
    );
    assert!(
        out.contains("## Default\n") && out.contains("## Dev\n"),
        "{out}"
    );
    let out = text(
        &RenameSubset {
            at: at(0, "P"),
            heading: "R".into(),
        },
        SETS,
    );
    assert!(out.contains("## R\n") && !out.contains("## P\n"), "{out}");
    let out = text(
        &DescribeSubset {
            at: at(1, "Q"),
            description: " hi ".into(),
        },
        SETS,
    );
    assert!(out.contains("## Q\nhi\n"), "{out}");
    let out = text(&DeleteSubset { at: at(0, "P") }, SETS);
    assert!(!out.contains("## P") && out.contains("## Q"), "{out}");
    assert!(matches!(
        run(&DeleteSubset { at: at(0, "X") }, SETS, 1 << 20),
        Err(EditError::BlockNotFound(Some(0)))
    ));
    assert!(matches!(
        run(
            &AddSubset {
                heading: "P".into()
            },
            SETS,
            1 << 20
        ),
        Err(EditError::SubsetExists(_))
    ));
}

#[test]
fn vars_edits_refuse_other_types() {
    let e = AddSubset {
        heading: "x".into(),
    };
    assert!(matches!(
        run(&e, SNIPPET, 1 << 20),
        Err(EditError::WrongType(_))
    ));
    let t = SetTags { tags: vec![] };
    assert!(matches!(
        run(&t, SNIPPET, 1 << 20),
        Err(EditError::WrongType(_))
    ));
}

#[test]
fn set_tags_replaces() {
    let t = SetTags {
        tags: vec!["a".into(), "b".into()],
    };
    let out = text(&t, FLAT);
    assert!(out.contains("tags:\n  - a\n  - b\n"), "{out}");
}

#[test]
fn update_document_replaces_or_refuses_type() {
    let parsed = DocumentParser::new().parse(FLAT, "Variables/b.md");
    let m = crate::variables::model_of(&parsed).unwrap();
    let ok = UpdateDocument { model: m.clone() };
    assert_eq!(run(&ok, FLAT, 1 << 20), Ok(Edited::Model(m)));
    let other = DocumentParser::new().parse(SNIPPET, "Snippets/s.md");
    let wrong = UpdateDocument {
        model: crate::document::DocumentMapper.model_of(&other),
    };
    assert!(matches!(
        run(&wrong, FLAT, 1 << 20),
        Err(EditError::WrongType(_))
    ));
}

#[test]
fn patch_field_title_code_and_bounds() {
    let p = PatchField {
        target: PatchTarget::Field(FmField::Title),
        value: "T".into(),
    };
    assert_eq!(p.mode(), EditMode::Bytes);
    let got = run(&p, SNIPPET, 1 << 20);
    assert_eq!(
        got,
        Ok(Edited::Bytes(
            "---\nMDArtifact_Type: Snippet\n---\n# T\n\n```sh\nls\n```\n".into()
        ))
    );
    let c = PatchField {
        target: PatchTarget::Code(CodeTarget::Single),
        value: "pwd".into(),
    };
    assert_eq!(
        run(&c, SNIPPET, 1 << 20),
        Ok(Edited::Bytes(
            "---\nMDArtifact_Type: Snippet\n---\n# S\n\n```sh\npwd\n```\n".into()
        ))
    );
    // The work bound runs before patching: size = content + value.
    let big = PatchField {
        target: PatchTarget::Field(FmField::Title),
        value: "x".repeat(100),
    };
    let want = SNIPPET.len() + 100;
    assert_eq!(
        run(&big, SNIPPET, SNIPPET.len() + 50),
        Err(EditError::TooLarge { size: want })
    );
    // The post bound sees what lands.
    let grow = PatchField {
        target: PatchTarget::Code(CodeTarget::Single),
        value: "pwdxx".into(),
    };
    assert!(matches!(
        run(&grow, SNIPPET, SNIPPET.len() + 4),
        Err(EditError::TooLarge { .. })
    ));
}

#[test]
fn update_document_compares_the_path_folder_type() {
    // A Snippet saved under Templates/: the folder's type decides, as `artifact.update` does today.
    let path = "Templates/x.md";
    let parsed = DocumentParser::new().parse(SNIPPET, path);
    let model = crate::document::DocumentMapper.model_of(&parsed);
    let cx = EditContext {
        parsed: &parsed,
        content: SNIPPET,
        path,
        max: 1 << 20,
    };
    let mut tpl = model.clone();
    tpl.artifact_type = crate::registry::ArtifactType::Template;
    assert!(matches!(
        UpdateDocument { model: tpl }.apply(&cx),
        Ok(Edited::Model(_))
    ));
    assert!(matches!(
        UpdateDocument { model }.apply(&cx),
        Err(EditError::WrongType(
            crate::registry::ArtifactType::Template
        ))
    ));
}

#[test]
fn repair_title_replaces_or_inserts_the_h1_and_keeps_the_description() {
    let e = RepairTitle { stem: "b".into() };
    let edited = |c: &str| match run(&e, c, 1 << 20) {
        Ok(Edited::Bytes(t)) => t,
        other => format!("{other:?}"),
    };
    assert_eq!(
        edited("---\nMDArtifact_Type: Snippet\n---\n# B\nKept\n\n```sh\nls\n```\n"),
        "---\nMDArtifact_Type: Snippet\n---\n# b\nKept\n\n```sh\nls\n```\n"
    );
    assert_eq!(
        edited("---\nMDArtifact_Type: Snippet\n---\n\n```sh\nls\n```\n"),
        "---\nMDArtifact_Type: Snippet\n---\n# b\n\n```sh\nls\n```\n"
    );
    let bad = RepairTitle {
        stem: "a\nb".into(),
    };
    assert!(matches!(
        run(&bad, SNIPPET, 1 << 20),
        Err(EditError::Patch(_))
    ));
}
