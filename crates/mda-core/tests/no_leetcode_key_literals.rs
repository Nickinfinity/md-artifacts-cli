//! Source-grep guard (T6.3): the LeetCode config, guard and skeleton files name frontmatter keys
//! only through `names` / `properties` (`PropertyKey.disk|wire`).
//!
//! Pattern: Value Object (source guard). Scans source with `//` comments removed (docs and
//! doctests go with them) and the trailing `#[cfg(test)] mod tests {` / `mod order_tests {` block cut (fixture YAML
//! lives there). A key matches as a whole quoted string, or as a `"key:` / `\nkey:` YAML prefix.

const FILES: [&str; 7] = [
    "src/leetcode/config/mod.rs",
    "src/leetcode/guard/mod.rs",
    "src/leetcode/guard/outcome.rs",
    "src/leetcode/skeleton.rs",
    "src/leetcode/frontmatter/fm.rs",
    "src/leetcode/layout/keys.rs",
    "src/leetcode/emit/assemble/mod.rs",
];

const KEYS: [&str; 13] = [
    "LeetCode_Type",
    "LeetCode_Difficulty",
    "LeetCode_Status",
    "LeetCode_Algorithm",
    "MDArtifact_SugDir",
    "leetcodeType",
    "title",
    "difficulty",
    "status",
    "algorithm",
    "tags",
    "description",
    "MDArtifact_Type",
];

fn strip(src: &str) -> String {
    let live = src
        .split("#[cfg(test)]\nmod tests {")
        .next()
        .and_then(|l| l.split("#[cfg(test)]\nmod order_tests {").next())
        .unwrap_or(src);
    live.lines()
        .map(|l| l.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn leetcode_files_hold_no_key_literals() {
    let root = env!("CARGO_MANIFEST_DIR");
    let mut hits = vec![];
    for f in FILES {
        let src = std::fs::read_to_string(format!("{root}/{f}")).expect("read source");
        let code = strip(&src);
        for k in KEYS {
            for pat in [format!("\"{k}\""), format!("\"{k}:"), format!("\\n{k}:")] {
                if code.contains(&pat) {
                    hits.push(format!("{f}: {pat}"));
                }
            }
        }
    }
    assert!(hits.is_empty(), "key literals: {hits:#?}");
}
