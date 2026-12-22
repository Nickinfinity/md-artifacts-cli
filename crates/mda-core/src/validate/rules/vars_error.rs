//! R1+R2 (W12): variable errors.

use std::collections::BTreeMap;

use crate::document::DocumentParser;
use crate::validate::{
    AndSpec, Finding, HasParsed, IsRefused, NotSpec, Severity, Subject, ValidationRule,
    ValidationSpec,
};

/// R1+R2: the file's `varsError`, then each block's (param `block`), the file fence's block skipped by position.
///
/// Pattern: Strategy (a [`ValidationRule`]).
///
/// # Examples
///
/// ```
/// let _ = mda_core::validate::rules::VarsErrorRule;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct VarsErrorRule;

impl ValidationRule for VarsErrorRule {
    fn applies(&self) -> &dyn ValidationSpec {
        &AndSpec(HasParsed, NotSpec(IsRefused))
    }

    fn check(&self, s: &Subject<'_>) -> Vec<Finding> {
        let Some(p) = s.parsed else { return vec![] };
        let err = |code, params| Finding {
            code,
            severity: Severity::Error,
            params,
        };
        let mut v = Vec::new();
        if let Some(e) = &p.vars_error {
            v.push(err(e.code, e.params.clone()));
        }
        // The file-level error is block `file_block`'s own; skip that block by position, not by
        // value (two sections can fail identically).
        let file_block = p
            .vars_error
            .as_ref()
            .and_then(|_| DocumentParser::new().file_fence_block(s.content));
        for (n, b) in p.blocks.iter().enumerate() {
            if let Some(e) = b.vars_error.as_ref().filter(|_| Some(n) != file_block) {
                let mut params: BTreeMap<String, String> = e.params.clone();
                params.insert("block".to_owned(), n.to_string());
                v.push(err(e.code, params));
            }
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(path: &str, content: &str) -> Vec<Finding> {
        let p = DocumentParser::new().parse(content, path);
        VarsErrorRule.check(&Subject {
            path,
            content,
            parsed: Some(&p),
        })
    }

    /// A file-level fence error is the artifact's once, not copied to every block (D-121).
    #[test]
    fn one_bad_whole_file_fence_is_one_finding() {
        let blocks: String = ["A", "B", "C"]
            .iter()
            .map(|h| format!("## {h}\n\n```bash\necho <VK-a>\n```\n\n"))
            .collect();
        let note = format!(
            "---\nMDArtifact_Type: AIAgentsInstructions\n---\n# a\n\n{blocks}```yaml VKs\nVK-a: [\n```\n"
        );
        let f = run("AIAgentsInstructions/a.md", &note);
        assert_eq!(f.iter().filter(|f| f.code.starts_with("vks.")).count(), 1);
        assert!(f.iter().all(|f| f.severity == Severity::Error));
    }

    /// A block's own error carries its position; two identical failures both report.
    #[test]
    fn block_errors_carry_their_position() {
        let blk = |h: &str| {
            format!("## {h}\n\n```bash\necho <VK-a>\n```\n\n```yaml VKs\nVK-a: [\n```\n\n")
        };
        let note = format!(
            "---\nMDArtifact_Type: Snippet\n---\n# a\n\n{}{}",
            blk("A"),
            blk("B")
        );
        let f = run("Snippets/a.md", &note);
        let at: Vec<_> = f.iter().map(|f| f.params.get("block").cloned()).collect();
        assert_eq!(at, [Some("0".to_owned()), Some("1".to_owned())]);
    }

    #[test]
    fn clean_note_and_no_parse_are_empty() {
        let note = "---\nMDArtifact_Type: Snippet\n---\n# a\n\n```bash\nls\n```\n";
        assert!(run("Snippets/a.md", note).is_empty());
        let s = Subject {
            path: "Snippets/a.md",
            content: note,
            parsed: None,
        };
        assert!(VarsErrorRule.check(&s).is_empty());
    }
}
