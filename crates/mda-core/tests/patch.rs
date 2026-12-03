//! Ports `artifact-patcher.test.ts:23-188, 506-738` (15 tests, minus `patchVarDefaults`) plus
//! Rust-only cases for the patcher and `is_flagged`.
mod common;

use mda_core::document::DocumentParser;
use mda_core::document::{CodeTarget, FmField, PatchError, Patcher};
use mda_core::error::Refusal::{Flagged, NoFence, Variables};

const P: &str = "Snippets/x.md";

fn j(lines: &[&str]) -> String {
    lines.join("\n")
}

fn field(content: &str, f: FmField, v: &str) -> Result<String, PatchError> {
    Patcher.field(content, P, f, v)
}

fn multi(index: usize, heading: &str) -> CodeTarget {
    CodeTarget::Block {
        index,
        heading: heading.into(),
    }
}

// ---- title / description: body edits (W7 format, D-55) ----

fn title_of(content: &str) -> Option<String> {
    DocumentParser::new().parse(content, P).frontmatter.title
}

#[test]
fn title_replaced_others_unchanged() {
    let c = j(&[
        "---",
        "MDArtifact_Type: Snippet",
        "---",
        "# Old Title",
        "Some description",
        "",
        "```code",
        "const x = 1;",
        "```",
    ]);
    let want = c.replace("Old Title", "New Title");
    assert_eq!(field(&c, FmField::Title, "New Title"), Ok(want));
}

#[test]
fn description_replaced_others_unchanged() {
    let c = j(&[
        "---",
        "MDArtifact_Type: Template",
        "---",
        "# My Template",
        "Original description",
        "",
        "```ts",
        "x",
        "```",
    ]);
    let want = c.replace("Original description", "Updated\ndescription");
    assert_eq!(
        field(&c, FmField::Description, "Updated\ndescription"),
        Ok(want)
    );
}

#[test]
fn absent_title_is_inserted_right_after_the_frontmatter() {
    let c = j(&[
        "---",
        "MDArtifact_Type: Snippet",
        "tags: [a]",
        "---",
        "",
        "```sh",
        "x",
        "```",
    ]);
    let want = j(&[
        "---",
        "MDArtifact_Type: Snippet",
        "tags: [a]",
        "---",
        "# T",
        "",
        "```sh",
        "x",
        "```",
    ]);
    assert_eq!(field(&c, FmField::Title, "T"), Ok(want));
}

#[test]
fn absent_description_is_inserted_under_the_title() {
    let c = j(&[
        "---",
        "MDArtifact_Type: Snippet",
        "---",
        "# My Snippet",
        "",
        "```sh",
        "x",
        "```",
    ]);
    let want = j(&[
        "---",
        "MDArtifact_Type: Snippet",
        "---",
        "# My Snippet",
        "d",
        "",
        "```sh",
        "x",
        "```",
    ]);
    assert_eq!(field(&c, FmField::Description, "d"), Ok(want));
    // A title that ends the file without a terminator gets one first.
    assert_eq!(
        field(
            "---\nMDArtifact_Type: Snippet\n---\n# T",
            FmField::Description,
            "d"
        ),
        Ok("---\nMDArtifact_Type: Snippet\n---\n# T\nd\n".into())
    );
}

#[test]
fn description_without_a_title_is_refused() {
    let c = "---\nMDArtifact_Type: Snippet\n---\n\n```sh\nx\n```\n";
    assert_eq!(
        field(c, FmField::Description, "d"),
        Err(PatchError::Unrepresentable("description"))
    );
}

#[test]
fn removing_the_title_while_a_description_exists_is_refused() {
    let c = "---\nMDArtifact_Type: Snippet\n---\n# T\nd\n\n```sh\nx\n```\n";
    assert_eq!(
        field(c, FmField::Title, ""),
        Err(PatchError::Unrepresentable("description"))
    );
}

#[test]
fn removing_the_description_keeps_the_title() {
    let c = "---\nMDArtifact_Type: Snippet\n---\n# T\nd1\nd2\n\n```sh\nx\n```\n";
    assert_eq!(
        field(c, FmField::Description, ""),
        Ok("---\nMDArtifact_Type: Snippet\n---\n# T\n\n```sh\nx\n```\n".into())
    );
}

#[test]
fn colon_and_quote_values_are_written_verbatim() {
    let c = j(&["---", "MDArtifact_Type: Snippet", "---", "# My Snippet"]);
    let out = field(&c, FmField::Title, "https://example.com").unwrap();
    assert_eq!(
        out,
        j(&[
            "---",
            "MDArtifact_Type: Snippet",
            "---",
            "# https://example.com",
            ""
        ])
    );
    assert_eq!(title_of(&out).as_deref(), Some("https://example.com"));
    let out = field(&c, FmField::Title, "He said \"hi\"").unwrap();
    assert_eq!(title_of(&out).as_deref(), Some("He said \"hi\""));
}

#[test]
fn no_frontmatter_is_not_refused_the_head_is_a_body_edit() {
    let c = j(&["# Just a heading", "", "Some plain text."]);
    assert_eq!(
        field(&c, FmField::Title, "Anything"),
        Ok(j(&["# Anything", "", "Some plain text."]))
    );
    let c = j(&["```code", "const x = 1;", "```"]);
    assert_eq!(
        field(&c, FmField::Title, "x"),
        Ok(j(&["# x", "```code", "const x = 1;", "```"]))
    );
}

// ---- patchBlockCode (:506-738) ----

#[test]
fn single_replace_keeps_info_string() {
    let c = j(&[
        "---",
        "type: snippet",
        "---",
        "# Counter",
        "",
        "```javascript",
        "const x = 1;",
        "```",
    ]);
    let want = j(&[
        "---",
        "type: snippet",
        "---",
        "# Counter",
        "",
        "```javascript",
        "const y = 2;",
        "const z = 3;",
        "```",
    ]);
    let out = Patcher.code(&c, P, &CodeTarget::Single, "const y = 2;\nconst z = 3;");
    assert_eq!(out, Ok(want));
}

#[test]
fn single_keeps_trailing_vars_section() {
    let c = j(&[
        "---",
        "type: snippet",
        "---",
        "",
        "```code",
        "echo <VK-message>",
        "```",
        "",
        "vars:",
        "VK-message=hello",
    ]);
    let want = c.replace("echo <VK-message>", "printf <VK-message>");
    assert_eq!(
        Patcher.code(&c, P, &CodeTarget::Single, "printf <VK-message>"),
        Ok(want)
    );
}

#[test]
fn multi_patches_only_target() {
    let c = j(&[
        "---",
        "type: snippet",
        "---",
        "# API URLs",
        "",
        "## Development",
        "Local dev server.",
        "```bash",
        "http://localhost:<VK-PORT>",
        "```",
        "",
        "## Production",
        "```bash",
        "https://api.example.com",
        "```",
    ]);
    let want = c.replace("https://api.example.com", "https://api.v2.example.com");
    let out = Patcher.code(&c, P, &multi(1, "Production"), "https://api.v2.example.com");
    assert_eq!(out, Ok(want));
}

#[test]
fn multi_keeps_per_block_vks() {
    let c = j(&[
        "---",
        "type: snippet",
        "---",
        "",
        "## Development",
        "```bash",
        "http://localhost:<VK-PORT>",
        "```",
        "",
        "### VKs:",
        "",
        "```yaml VKs",
        "VK-PORT: 3000",
        "```",
        "",
        "## Production",
        "```bash",
        "https://api.example.com",
        "```",
    ]);
    let want = c.replace("http://localhost:<VK-PORT>", "http://127.0.0.1:<VK-PORT>");
    let out = Patcher.code(
        &c,
        P,
        &multi(0, "Development"),
        "http://127.0.0.1:<VK-PORT>",
    );
    assert_eq!(out, Ok(want));
}

#[test]
fn unknown_heading_is_block_not_found() {
    let c = j(&[
        "---",
        "type: snippet",
        "---",
        "",
        "## Development",
        "```bash",
        "echo dev",
        "```",
    ]);
    assert_eq!(
        Patcher.code(&c, P, &multi(0, "Nope"), "echo changed"),
        Err(PatchError::BlockNotFound(Some(0)))
    );
}

#[test]
fn round_trip_single() {
    let c = j(&[
        "---",
        "MDArtifact_Type: Snippet",
        "---",
        "",
        "```python",
        "print(\"old\")",
        "```",
    ]);
    let new = "print(\"new\")\nprint(\"line2\")";
    let out = Patcher.code(&c, P, &CodeTarget::Single, new).unwrap();
    assert_eq!(DocumentParser::new().parse(&out, P).code, new);
}

#[test]
fn round_trip_multi() {
    let c = j(&[
        "---",
        "---",
        "",
        "## Development",
        "```bash",
        "echo dev",
        "```",
        "",
        "## Production",
        "```bash",
        "echo prod",
        "```",
    ]);
    let out = Patcher
        .code(&c, P, &multi(1, "Production"), "echo production-v2")
        .unwrap();
    let b = DocumentParser::new().parse(&out, P).blocks;
    assert_eq!(
        (b[0].code.as_str(), b[1].code.as_str()),
        ("echo dev", "echo production-v2")
    );
}

// ---- Rust-only ----

#[test]
fn crlf_title_patch_keeps_crlf() {
    let c = "---\r\nMDArtifact_Type: Snippet\r\n---\r\n# a\r\nd\r\n\r\n```js\r\nx\r\n```\r\n";
    let out = field(c, FmField::Title, "b").unwrap();
    assert_eq!(out, c.replace("# a", "# b"));
    // Insert uses the file's terminator too.
    let ins = field(
        "---\r\nMDArtifact_Type: Snippet\r\n---\r\n# a\r\n",
        FmField::Description,
        "d\ne",
    )
    .unwrap();
    assert_eq!(
        ins,
        "---\r\nMDArtifact_Type: Snippet\r\n---\r\n# a\r\nd\r\ne\r\n"
    );
}

#[test]
fn title_patch_replaces_the_h1_the_parser_sees() {
    let c = "---\nMDArtifact_Type: Snippet\n---\n# two\n";
    let out = field(c, FmField::Title, "new").unwrap();
    assert_eq!(out, "---\nMDArtifact_Type: Snippet\n---\n# new\n");
    assert_eq!(title_of(&out).as_deref(), Some("new"));
}

#[test]
fn empty_value_removes_the_h1_line() {
    let c = "---\ntype: x\n---\n# two\n\nbody";
    assert_eq!(
        field(c, FmField::Title, ""),
        Ok("---\ntype: x\n---\n\nbody".into())
    );
    assert_eq!(
        field("---\ntype: x\n---\n# a\n", FmField::Title, ""),
        Ok("---\ntype: x\n---\n".into())
    );
    // No title and no value: nothing to do.
    assert_eq!(
        field("---\nMDArtifact_Type: Snippet\n---\n", FmField::Title, ""),
        Ok("---\nMDArtifact_Type: Snippet\n---\n".into())
    );
}

// 🔒 a title value never injects a sibling line: refused, never flattened.
#[test]
fn title_with_a_line_break_is_refused() {
    let c = "---\nMDArtifact_Type: Snippet\n---\n# a\n";
    assert_eq!(
        field(c, FmField::Title, "x\n## evil"),
        Err(PatchError::Unrepresentable("title"))
    );
    assert_eq!(
        field(c, FmField::Description, "x\n## evil"),
        Err(PatchError::Unrepresentable("description"))
    );
    assert_eq!(
        field(c, FmField::Description, "x\n\ny"),
        Err(PatchError::Unrepresentable("description"))
    );
}

#[test]
fn flagged_file_field_patch_is_byte_surgical_but_code_is_refused() {
    // W7c: a head patch never touches the flagged body; a code patch would, so it is refused.
    let c = "---\nMDArtifact_Type: Snippet\n---\n# a\n\nnote\n%%MD:start%%\nhi\n%%MD:end%%\n";
    assert_eq!(
        field(c, FmField::Title, "b"),
        Ok(
            "---\nMDArtifact_Type: Snippet\n---\n# b\n\nnote\n%%MD:start%%\nhi\n%%MD:end%%\n"
                .to_owned()
        )
    );
    assert_eq!(
        Patcher.code(c, P, &CodeTarget::Single, "x"),
        Err(PatchError::Refused(Flagged))
    );
}

#[test]
fn code_with_backticks_is_written_inside_a_longer_fence() {
    let c = "---\nMDArtifact_Type: Snippet\n---\n```js\nx\n```\n";
    assert_eq!(
        Patcher.code(c, P, &CodeTarget::Single, "a\n```\nb"),
        Ok("---\nMDArtifact_Type: Snippet\n---\n````js\na\n```\nb\n````\n".into())
    );
    let m = "## A\n```js\nx\n```\n## B\n```js\ny\n```\n";
    assert_eq!(
        Patcher.code(m, P, &multi(0, "A"), "q ``` w"),
        Ok("## A\n````js\nq ``` w\n````\n## B\n```js\ny\n```\n".into())
    );
}

#[test]
fn block_code_cannot_smuggle_file_level_vars() {
    // W7e: no unfenced `vars:` section is read any more, so `vars:` lines in code stay code; a
    // defaults fence is code too, inside the longer fence the patch writes (D-80).
    let m = "## A\n```js\nx\n```\n## B\n```js\ny\n```\n";
    let out = Patcher.code(m, P, &multi(1, "B"), "vars:\nA=1").unwrap();
    assert!(
        mda_core::document::DocumentParser::new()
            .parse(&out, P)
            .vars
            .is_empty()
    );
    let out = Patcher
        .code(m, P, &multi(1, "B"), "a\n```yaml VKs\nA: 1")
        .unwrap();
    assert_eq!(
        out,
        "## A\n```js\nx\n```\n## B\n````js\na\n```yaml VKs\nA: 1\n````\n"
    );
    let a = mda_core::document::DocumentParser::new().parse(&out, P);
    assert!(a.vars.is_empty() && a.blocks.len() == 2);
}

#[test]
fn variables_file_is_refused() {
    let c = "---\nMDArtifact_Type: Variables\n---\n```js\nx\n```\n";
    assert_eq!(
        Patcher.code(c, "Variables/v.md", &CodeTarget::Single, "y"),
        Err(PatchError::Refused(Variables))
    );
}

#[test]
fn right_index_wrong_heading_and_bad_index() {
    let m = "## A\n```js\nx\n```\n## B\n```js\ny\n```\n";
    assert_eq!(
        Patcher.code(m, P, &multi(1, "A"), "q"),
        Err(PatchError::BlockNotFound(Some(1)))
    );
    assert_eq!(
        Patcher.code(m, P, &multi(9, "A"), "q"),
        Err(PatchError::BlockNotFound(Some(9)))
    );
}

#[test]
fn single_body_edit_on_multi_block_file() {
    let m = "## A\n```js\nx\n```\n";
    assert_eq!(
        Patcher.code(m, P, &CodeTarget::Single, "q"),
        Err(PatchError::BlockNotFound(None))
    );
}

#[test]
fn bare_body_template_is_no_fence() {
    let c = "---\nMDArtifact_Type: Template\n---\njust text <VK-a>\n";
    assert_eq!(
        Patcher.code(c, "Templates/t.md", &CodeTarget::Single, "q"),
        Err(PatchError::Refused(NoFence))
    );
}

#[test]
fn vks_only_fence_is_no_fence() {
    let c = "---\nMDArtifact_Type: Template\n---\n```yaml VKs\na: 1\n```\n";
    assert_eq!(
        Patcher.code(c, "Templates/t.md", &CodeTarget::Single, "q"),
        Err(PatchError::Refused(NoFence))
    );
    let b = "## A\n```yaml VKs\na: 1\n```\n";
    assert_eq!(
        Patcher.code(b, P, &multi(0, "A"), "q"),
        Err(PatchError::Refused(NoFence))
    );
}

#[test]
fn a_mid_line_run_does_not_close_so_an_unclosed_fence_is_no_fence() {
    // D-80: the closer is a whole line; `x```` never closes, so there is nothing to patch.
    let c = "```js\nx```\nrest\n";
    assert_eq!(
        Patcher.code(c, P, &CodeTarget::Single, "y"),
        Err(PatchError::Refused(NoFence))
    );
}

#[test]
fn is_flagged_cases() {
    assert!(
        DocumentParser::new()
            .is_flagged("---\nMDArtifact_Type: Snippet\n---\n%%MD:start%%\nhi\n%%MD:end%%\n")
    );
    assert!(!DocumentParser::new().is_flagged("```\n%%MD:start%%\nhi\n%%MD:end%%\n```\n"));
    // Flags in the frontmatter do not count: it is stripped first.
    assert!(!DocumentParser::new().is_flagged("---\nnote: %%MD:start%%\n---\nbody"));
    assert!(!DocumentParser::new().is_flagged(""));
}

#[test]
fn fuzz_never_panics_and_ok_outputs_reparse() {
    let strings = common::fuzz_strings(0x9A7C, 5_000, 40);
    for (i, s) in strings.iter().enumerate() {
        let other = &strings[(i + 1) % strings.len()];
        let mut outs = vec![
            Patcher.field(s, P, FmField::Title, other),
            Patcher.field(s, P, FmField::Description, other),
            Patcher.code(s, P, &CodeTarget::Single, other),
            Patcher.code(s, P, &multi(0, "A"), other),
            Patcher.field(other, P, FmField::Title, s),
            Patcher.code(other, P, &CodeTarget::Single, s),
        ];
        for o in outs.drain(..).flatten() {
            let _ = DocumentParser::new().parse(&o, P);
        }
    }
}

#[test]
fn variables_sets_single_is_refused_as_variables() {
    let c = "---\nMDArtifact_Type: Variables\n---\n# v\n\n## Set\n\n```yaml VKs\nVK-a: x\n```\n";
    assert_eq!(
        Patcher.code(c, "Variables/v.md", &CodeTarget::Single, "x"),
        Err(PatchError::Refused(Variables))
    );
}
