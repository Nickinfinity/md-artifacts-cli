//! Source-grep guard: the owned `mda-core` files name frontmatter keys, type names and folders
//! only through `mda_core::names` consts.
//!
//! Pattern: Value Object (source guard). It scans **comment-stripped** source: `//`, `/* */`
//! comments (so `///` docs and the doctests inside them) are removed by a char-state scanner that
//! knows string, raw-string and char literals, and `#[cfg(test)]` modules are skipped. Attribute
//! bodies (`#[...]`) are exempt because attributes cannot take consts. A literal matches only as
//! a whole quoted string. Scope: the five files W2a (T2.6) owns plus the three LeetCode files W6
//! (T6.3) moved onto `names` / `properties` (the other LeetCode literal sites stay until W11, D-59).

const FILES: [&str; 13] = [
    "src/registry.rs",
    "src/leetcode/config/mod.rs",
    "src/leetcode/guard/mod.rs",
    "src/leetcode/skeleton.rs",
    "src/document/mapper.rs",
    "src/document/writer.rs",
    "src/document/guard.rs",
    "src/document/patcher.rs",
    "src/document/parser/mod.rs",
    "src/document/parser/state.rs",
    "src/payload/mod.rs",
    "src/payload/write.rs",
    "src/payload/patch.rs",
];

const LITERALS: &[&str] = &[
    // the 13 frontmatter keys
    "MDArtifact_Type",
    "title",
    "description",
    "language",
    "extension",
    "provider",
    "model",
    "version",
    "env",
    "target",
    "tags",
    "index",
    // the W6 prefixed keys
    "MDArtifact_Index",
    "Template_Extension",
    "Template_FileName",
    "Command_Env",
    "AIAgentsIns_Provider",
    "AIAgentsIns_Model",
    "AIAgentsIns_Version",
    "AIAgentsIns_Target",
    // the LeetCode frontmatter keys (today's values, W6)
    "leetcodeType",
    "difficulty",
    "status",
    "algorithm",
    // the seven type names and folders
    "Snippet",
    "AIAgentsInstructions",
    "Command",
    "Template",
    "Variables",
    "AIPrompt",
    "LeetCode",
    "Snippets",
    "Commands",
    "Templates",
    "AIPrompts",
    "LeetCode",
];

#[path = "../../mda/tests/source_scan/mod.rs"]
mod source_scan;
use source_scan::code_strings;

#[test]
fn scanner_strips_comments_attributes_and_test_modules() {
    let src = r##"
// "title" in a comment
/// ```
/// assert_eq!(x, "tags");
/// ```
#[serde(rename = "model")]
const U: &str = "http://x/title"; // "env"
const A: &str = "title";
const R: &str = r#"tags"#;
const Q: char = '"';
#[cfg(test)]
mod tests { fn t() { let _ = "version"; } }
const B: &str = "paths";
"##;
    let got: Vec<String> = code_strings(src).into_iter().map(|(_, s)| s).collect();
    assert_eq!(got, ["http://x/title", "title", "tags", "paths"]);
}

#[test]
fn owned_files_hold_no_key_type_or_folder_literals() {
    let root = env!("CARGO_MANIFEST_DIR");
    let mut hits = Vec::new();
    for f in FILES {
        let src = std::fs::read_to_string(format!("{root}/{f}")).unwrap();
        for (line, s) in code_strings(&src) {
            if LITERALS.contains(&s.as_str()) {
                hits.push(format!("{f}:{line} \"{s}\""));
            }
        }
    }
    assert!(
        hits.is_empty(),
        "literals instead of names:: consts:\n{}",
        hits.join("\n")
    );
}
