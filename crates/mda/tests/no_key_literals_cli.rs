//! Regression guard: the CLI sources hold no artifact type name or type folder literal outside
//! tests (they come from the engine's registry / `mda_ops` re-exports).
//!
//! Pattern: Value Object (source guard). Scans **comment-stripped** source of
//! `src/cli/**/*.rs`: comments, attributes and `#[cfg(test)]` modules are skipped; a literal
//! matches only as a whole quoted string. The scanner is shared (`source_scan/`, D-170).

const LITERALS: &[&str] = &[
    "Snippet",
    "AIAgentsInstructions",
    "Command",
    "Template",
    "Variables",
    "AIPrompt",
    "LeetCode",
    // `AIAgentsInstructions` is both the type and the folder name (listed once above)
    "Snippets",
    "Commands",
    "Templates",
    "AIPrompts",
];

mod source_scan;
use source_scan::{code_strings, rs_files};

#[test]
fn scanner_strips_comments_and_test_modules() {
    let src = "// \"Snippet\"\nconst A: &str = \"Command\";\n#[cfg(test)]\nmod t { const B: &str = \"Template\"; }\n";
    let got: Vec<String> = code_strings(src).into_iter().map(|(_, s)| s).collect();
    assert_eq!(got, ["Command"]);
}

#[test]
fn cli_sources_hold_no_type_or_folder_literals() {
    let mut files = Vec::new();
    rs_files(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/cli"),
        &mut files,
    );
    assert!(files.len() > 10, "scan found too few files");
    let mut hits = Vec::new();
    for f in files {
        let src = std::fs::read_to_string(&f).unwrap();
        for (line, s) in code_strings(&src) {
            if LITERALS.contains(&s.as_str()) {
                hits.push(format!("{}:{line} \"{s}\"", f.display()));
            }
        }
    }
    assert!(
        hits.is_empty(),
        "type/folder literals in CLI:\n{}",
        hits.join("\n")
    );
}
