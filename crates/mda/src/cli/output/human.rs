//! Human rendering: per-op success printers (the English error table lives in `english.rs`).

use mda_ops::OpError;
use serde_json::Value;

use super::OutputFormatter;
use crate::cli::print::{clean, english, s};

/// A row's printer: one op's response to its human text.
type Printer = fn(&Value) -> String;

/// One table row for an op printed by a group printer (`varsets`, `vault`, `types`).
macro_rules! group {
    ($op:literal, $m:ident) => {
        (
            $op,
            (|v| crate::cli::$m::success($op, v).unwrap_or_default()) as Printer,
        )
    };
}

/// A `leetcode.*` row: pretty JSON when the group printer has nothing.
macro_rules! leetcode {
    ($op:literal) => {
        (
            $op,
            (|v| crate::cli::leetcode::success($op, v).unwrap_or_else(|| pretty(v))) as Printer,
        )
    };
}

/// One row per op in `mda_ops::ops()` (guarded by a test); an op missing here prints pretty JSON.
static TABLE: &[(&str, Printer)] = &[
    ("system.version", version),
    ("system.ops", ops_list),
    ("artifact.read", show),
    ("artifact.tree", ls),
    ("artifact.render", output),
    ("render.text", output),
    ("artifact.create", wrote),
    ("artifact.update", wrote),
    ("artifact.patch", wrote),
    ("artifact.repair_title", wrote),
    ("artifact.block.add", wrote),
    ("artifact.block.delete", wrote),
    ("artifact.write_file", wrote),
    ("artifact.prefill", pretty),
    ("artifact.rename", renamed),
    ("artifact.delete", deleted),
    ("naming.output", file_name),
    ("naming.check", name_check),
    ("index.heal", healed),
    ("index.plan", plan),
    ("index.run", batch),
    ("index.create", batch),
    ("vars.file.new", wrote),
    ("vars.meta.tags", wrote),
    ("vars.subset.add", wrote),
    ("vars.subset.delete", wrote),
    ("vars.subset.describe", wrote),
    ("vars.subset.rename", wrote),
    ("vars.var.add", wrote),
    ("vars.var.delete", wrote),
    ("vars.var.rename", wrote),
    ("vars.var.set", wrote),
    ("varsets.save", wrote),
    group!("vars.list", varsets),
    group!("vars.search", varsets),
    group!("varsets.match", varsets),
    group!("varsets.apply", varsets),
    group!("vault.validate", vault),
    group!("vault.inspect", vault),
    group!("vault.select", vault),
    group!("vault.use", vault),
    group!("vault.list", vault),
    group!("config.get", vault),
    group!("types.list", types),
    group!("types.set_enabled", types),
    group!("types.set_location", types),
    group!("types.move.plan", types),
    group!("types.move.apply", types),
    leetcode!("leetcode.read"),
    leetcode!("leetcode.create"),
    leetcode!("leetcode.write"),
    leetcode!("leetcode.record_outcome"),
];

/// Pattern: Strategy (concrete). The human format: English lines, vault text escaped with `clean`.
///
/// # Examples
///
/// ```
/// use mda::cli::output::{OutputFormatter, human::HumanFormatter};
/// assert_eq!(HumanFormatter.success("system.version", &serde_json::json!({"engine": "1", "protocol": "2"})),
///     "mda 1\nprotocol 2");
/// ```
pub struct HumanFormatter;

impl HumanFormatter {
    /// Whether `op` has its own row in the printer table (every registered op must).
    ///
    /// # Examples
    ///
    /// ```
    /// use mda::cli::output::human::HumanFormatter;
    /// assert!(HumanFormatter::has_entry("artifact.delete"));
    /// assert!(!HumanFormatter::has_entry("no.such.op"));
    /// ```
    pub fn has_entry(op: &str) -> bool {
        TABLE.iter().any(|(n, _)| *n == op)
    }
}

impl OutputFormatter for HumanFormatter {
    /// Human text for a successful response of `op`; pretty JSON when no printer exists.
    /// Printers of vault-derived text pass it through `clean` (control characters escaped).
    fn success(&self, op: &str, v: &Value) -> String {
        TABLE
            .iter()
            .find(|(n, _)| *n == op)
            .map_or_else(|| pretty(v), |(_, f)| f(v))
    }

    /// One stderr line per render warning in a response (Debug-escaped params).
    fn warnings(&self, v: &Value) -> Vec<String> {
        let top = v["warnings"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|w| (None, w));
        // Batch responses (index run/create) carry warnings per result, tagged with the result's relPath.
        let per_result = v["results"].as_array().into_iter().flatten().flat_map(|r| {
            let rel = r["relPath"].as_str();
            r["warnings"]
                .as_array()
                .into_iter()
                .flatten()
                .map(move |w| (rel, w))
        });
        top.chain(per_result)
            .map(|(rel, w)| {
                let line =
                    crate::cli::print::coded_value(w["code"].as_str().unwrap_or("?"), &w["params"]);
                match rel {
                    Some(r) => format!("warning: {r:?}: {line}"),
                    None => format!("warning: {line}"),
                }
            })
            .collect()
    }

    /// A refusal of a successful response the human CLI will not print (R-2: rendered output holding
    /// a terminal control, `containsEscape`); `None` to print it.
    fn refuse(&self, op: &str, v: &Value) -> Option<OpError> {
        // write_file output goes to a file, so only render can reach the terminal.
        (matches!(op, "artifact.render" | "render.text") && v["containsEscape"] == true)
            .then(|| OpError::new(mda_ops::error::RENDER_CONTAINS_ESCAPE))
    }

    /// `<code>: <English>` plus params. Values are Debug-escaped: they can echo client text, and a raw
    /// ESC or newline must not reach the terminal.
    fn error_line(&self, e: &OpError) -> String {
        coded_line(e.code, e.params.iter())
    }
}

/// `<code>: <English> k="v" …`, the one shape of errors and warnings.
pub(in crate::cli) fn coded_line<'a>(
    code: &str,
    params: impl Iterator<Item = (&'a String, &'a String)>,
) -> String {
    let mut s = format!("{code}: {}", english(code).unwrap_or("unknown error"));
    for (k, v) in params {
        s.push_str(&format!(" {k}={v:?}"));
    }
    s
}

fn pretty(v: &Value) -> String {
    serde_json::to_string_pretty(v).unwrap_or_default()
}

fn version(v: &Value) -> String {
    format!(
        "mda {}\nprotocol {}",
        v["engine"].as_str().unwrap_or("?"),
        v["protocol"].as_str().unwrap_or("?")
    )
}

fn ops_list(v: &Value) -> String {
    v["ops"]
        .as_array()
        .map(|ops| {
            ops.iter()
                .map(|o| {
                    format!(
                        "{}  {}",
                        o["name"].as_str().unwrap_or("?"),
                        o["summary"].as_str().unwrap_or("")
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default()
}

fn output(v: &Value) -> String {
    v["output"].as_str().unwrap_or("").to_owned()
}

fn wrote(v: &Value) -> String {
    format!("wrote {}  {}", s(v, "path"), s(v, "hash"))
}

fn renamed(v: &Value) -> String {
    let mut out = wrote(v);
    for i in v["updatedIndexes"].as_array().into_iter().flatten() {
        out.push_str(&format!("\nupdated {}  {}", s(i, "path"), s(i, "hash")));
    }
    out
}

fn deleted(v: &Value) -> String {
    format!("deleted {}", s(v, "path"))
}

// The name, then the destination candidates (`.` = the anchor).
fn file_name(v: &Value) -> String {
    let c: Vec<&str> = v["candidates"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(|d| if d.is_empty() { "." } else { d })
                .collect()
        })
        .unwrap_or_default();
    format!("{}\ncandidates: {}", s(v, "fileName"), c.join(", "))
}

// The name is client text: escaped, and a refusal carries its code and English.
fn name_check(v: &Value) -> String {
    match v["error"].as_object() {
        None => s(v, "fileName"),
        Some(e) => format!(
            "{}: {}",
            s(v, "fileName"),
            crate::cli::print::coded_value(e["code"].as_str().unwrap_or("?"), &e["params"])
        ),
    }
}

fn code(v: &Value) -> String {
    clean(v["code"].as_str().unwrap_or(""), true)
}

fn vars(v: &Value) -> String {
    v.as_array()
        .into_iter()
        .flatten()
        .map(|x| format!("{}={}", s(x, "name"), s(x, "defaultValue")))
        .collect::<Vec<_>>()
        .join(" ")
}

fn show(v: &Value) -> String {
    let fm = &v["frontmatter"];
    let title = if fm["title"].is_string() {
        s(fm, "title")
    } else {
        s(v, "fileName")
    };
    let mut out = vec![format!(
        "{title}  [{}]  {}",
        s(fm, "artifactType"),
        s(v, "filePath")
    )];
    if let Some(d) = fm["description"].as_str() {
        out.push(clean(d, false));
    }
    if let Some(t) = fm["tags"].as_array().filter(|t| !t.is_empty()) {
        let t: Vec<String> = t
            .iter()
            .filter_map(Value::as_str)
            .map(|x| clean(x, false))
            .collect();
        out.push(format!("tags: {}", t.join(", ")));
    }
    let vs = vars(&v["vars"]);
    if !vs.is_empty() {
        out.push(format!("vars: {vs}"));
    }
    if let Some(e) = v.get("varsError") {
        out.push(format!(
            "varsError: {} line {}",
            s(e, "code"),
            s(&e["params"], "line")
        ));
    }
    out.push(String::new());
    match v["blocks"].as_array().filter(|b| !b.is_empty()) {
        None => out.push(code(v)),
        Some(bs) => {
            for b in bs {
                out.push(format!("## {}", s(b, "heading")));
                out.push(code(b));
            }
        }
    }
    out.join("\n")
}

// Link text and relPaths are vault-authored: always `{:?}` (escapes ESC).
fn plan(v: &Value) -> String {
    let mut out: Vec<String> = Vec::new();
    for st in v["steps"].as_array().into_iter().flatten() {
        let rel = st["relPath"].as_str().unwrap_or("");
        let dest = st
            .pointer("/candidates/0")
            .and_then(Value::as_str)
            .unwrap_or("");
        let mut line = format!("{rel:?}  -> {dest:?}");
        if let Some(c) = st.pointer("/skip/code").and_then(Value::as_str) {
            line.push_str(&format!("  skip {}", clean(c, false)));
        }
        match st.pointer("/heal/status").and_then(Value::as_str) {
            Some("relocated") => line.push_str(&format!("  moved to {}", s(&st["heal"], "to"))),
            Some(h) => line.push_str(&format!("  {h}")),
            None => {}
        }
        if st.get("conflict").is_some() {
            line.push_str("  conflict");
        }
        out.push(line);
    }
    for r in v["rejected"].as_array().into_iter().flatten() {
        out.push(format!(
            "rejected {:?}  {}",
            r["raw"].as_str().unwrap_or(""),
            s(r, "code")
        ));
    }
    out.join("\n")
}

// `index.heal`: the new hash, then one line per member it moved, left alone or found nowhere.
fn healed(v: &Value) -> String {
    let mut out = vec![format!("{}  {}", s(v, "path"), s(v, "hash"))];
    for r in v["relocated"].as_array().into_iter().flatten() {
        out.push(format!("moved {} -> {}", s(r, "from"), s(r, "to")));
    }
    for a in v["ambiguous"].as_array().into_iter().flatten() {
        out.push(format!("ambiguous {}", s(a, "relPath")));
    }
    for m in v["missing"].as_array().into_iter().flatten() {
        out.push(format!("missing {}", m.as_str().unwrap_or("")));
    }
    out.join("\n")
}

fn batch(v: &Value) -> String {
    let mut out: Vec<String> = Vec::new();
    for r in v["results"].as_array().into_iter().flatten() {
        out.push(if r["status"] == "written" {
            format!("wrote {}  {}", s(r, "path"), s(r, "hash"))
        } else {
            let line =
                crate::cli::print::coded_value(r["code"].as_str().unwrap_or("?"), &r["params"]);
            format!("skipped {:?}  {line}", r["relPath"].as_str().unwrap_or(""))
        });
    }
    out.push(format!(
        "{} written, {} skipped",
        v["written"].as_u64().unwrap_or(0),
        v["skipped"].as_u64().unwrap_or(0)
    ));
    out.join("\n")
}

fn ls(v: &Value) -> String {
    let mut out: Vec<String> = Vec::new();
    for d in v["dirs"].as_array().into_iter().flatten() {
        out.push(format!("{}/", clean(d.as_str().unwrap_or(""), false)));
    }
    for f in v["files"].as_array().into_iter().flatten() {
        out.push(match f.pointer("/error/code").and_then(Value::as_str) {
            Some(c) => format!("{}  ! {}", s(f, "name"), clean(c, false)),
            None => format!("{}  {}", s(f, "name"), s(f, "title")),
        });
    }
    out.join("\n")
}

#[cfg(test)]
#[allow(clippy::unwrap_used)] // reason: tests
mod tests {
    use super::HumanFormatter;
    use crate::cli::output::OutputFormatter;
    use serde_json::json;

    fn success(op: &str, v: &serde_json::Value) -> String {
        HumanFormatter.success(op, v)
    }

    #[test]
    fn vars_write_prints_wrote() {
        let w = json!({"path": "Variables/flat.md", "hash": "h"});
        assert_eq!(success("vars.var.set", &w), "wrote Variables/flat.md  h");
        assert_eq!(success("vars.file.new", &w), "wrote Variables/flat.md  h");
        assert_ne!(success("vars.list", &w), "wrote Variables/flat.md  h");
    }

    #[test]
    fn write_printers() {
        let w = json!({"path": "Templates/n.md", "hash": "abc"});
        for op in ["artifact.create", "artifact.update", "artifact.patch"] {
            assert_eq!(success(op, &w), "wrote Templates/n.md  abc", "{op}");
        }
        assert_eq!(
            success("artifact.delete", &json!({"path": "Templates/n.md"})),
            "deleted Templates/n.md"
        );
    }

    // The only path vault text takes to the terminal on a write.
    #[test]
    fn write_printers_escape_controls() {
        let w = json!({"path": "Templates/e\u{1b}vil.md", "hash": "a\u{1b}b"});
        for op in ["artifact.create", "artifact.delete"] {
            assert!(!success(op, &w).contains('\u{1b}'), "{op}");
        }
    }

    #[test]
    fn varsets_save_prints_wrote() {
        let w = json!({"path": "Variables/local-dev.md", "hash": "h"});
        assert_eq!(
            success("varsets.save", &w),
            "wrote Variables/local-dev.md  h"
        );
    }

    #[test]
    fn render_text_refused_with_esc() {
        let r = json!({"output": "x", "containsEscape": true});
        assert!(HumanFormatter.refuse("render.text", &r).is_some());
        assert!(
            HumanFormatter
                .refuse("render.text", &json!({"containsEscape": false}))
                .is_none()
        );
        assert_eq!(success("render.text", &json!({"output": "hi x"})), "hi x");
    }

    #[test]
    fn list_escapes_vault_text() {
        let v = json!({"files": [{"path": "Variables/e.md", "name": "e", "title": "a\u{1b}[31mb",
            "shape": "sets", "tags": ["t\u{1b}x"],
            "subsets": [{"index": 0, "heading": "h\u{1b}h", "description": "d\u{1b}d",
                "vars": [{"name": "VK-a", "defaultValue": "v\u{1b}v"}]}]}]});
        let out = success("vars.list", &v);
        assert!(out.contains("Variables/e.md"), "{out:?}");
        assert!(!out.contains('\u{1b}'), "{out:?}");
    }

    #[test]
    fn every_op_has_an_entry() {
        for op in mda_ops::ops() {
            assert!(HumanFormatter::has_entry(op.name), "{}", op.name);
        }
    }

    #[test]
    fn unknown_op_prints_pretty_json() {
        assert_eq!(success("nope.x", &json!({"a": 1})), "{\n  \"a\": 1\n}");
    }
}
