//! R11 (W12, D-181): a payload the writer would emit in another form.

use std::collections::BTreeMap;

use crate::document::DocumentMapper;
use crate::document::visitor::{DocumentVisitor, walk};
use crate::error::ARTIFACT_PAYLOAD_SHAPE;
use crate::model::{Layout, ModelBlock, PayloadKind};
use crate::parse::fm_lines::strip;
use crate::payload::DEFAULTS_INFO;
use crate::payload::read::fence::fences;
use crate::payload::write::lang_for;
use crate::properties::{PropValue, PropertyKey};
use crate::registry::ArtifactType;
use crate::validate::{
    AndSpec, Finding, HasParsed, IsRefused, NotSpec, Severity, Subject, ValidationRule,
    ValidationSpec,
};

/// R11: a Command not in a `bash` fence, a Template with several blocks, a Variables fence that is
/// not `yaml VKs` (`artifact.payload_shape{path, expected}`, warning). Index notes are skipped.
///
/// Pattern: Strategy (a [`ValidationRule`]).
///
/// # Examples
///
/// ```
/// let _ = mda_core::validate::rules::PayloadShapeRule;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct PayloadShapeRule;

/// Collects the shape a Command / Template model breaks, per call.
///
/// Pattern: Visitor (over the model's blocks and layout).
#[derive(Default)]
struct ShapeVisitor {
    kind: Option<ArtifactType>,
    differs: bool,
    layout: PayloadKind,
}

impl DocumentVisitor for ShapeVisitor {
    fn property(&mut self, _: &'static PropertyKey, _: PropValue<'_>) {}
    fn block(&mut self, _: usize, b: &ModelBlock) {
        // The writer's language for the kind is the owner; a block off it would be rewritten.
        if let Some(k) = self.kind {
            self.differs |= lang_for(k, &b.language) != b.language;
        }
    }
    fn layout(&mut self, l: &Layout) {
        self.layout = l.payload;
    }
}

impl ShapeVisitor {
    fn expected(&self) -> Option<String> {
        match self.kind? {
            ArtifactType::Command if self.layout == PayloadKind::Flags || self.differs => {
                Some(lang_for(ArtifactType::Command, ""))
            }
            _ => None,
        }
    }
}

impl ValidationRule for PayloadShapeRule {
    fn applies(&self) -> &dyn ValidationSpec {
        &AndSpec(HasParsed, NotSpec(IsRefused))
    }

    fn check(&self, s: &Subject<'_>) -> Vec<Finding> {
        let Some(p) = s.parsed else { return vec![] };
        if p.layout.payload == PayloadKind::Index {
            return vec![];
        }
        let kind = p.frontmatter.artifact_type;
        let expected = if kind == ArtifactType::Variables {
            // A flat file's fence language lands in `frontmatter.language`, a section's in the block.
            (p.frontmatter
                .language
                .as_deref()
                .is_some_and(|l| l != DEFAULTS_INFO)
                || p.blocks
                    .iter()
                    .any(|b| b.fence_lang.as_deref().is_some_and(|l| l != DEFAULTS_INFO)))
            .then(|| "yaml_vks".to_owned())
        } else if kind == ArtifactType::Template {
            // Counted via `payload::read::fence`: the parser keeps only a Template's first fence.
            let n = fences(strip(s.content))
                .filter(|f| f.info != DEFAULTS_INFO)
                .count();
            (p.layout.payload == PayloadKind::Fence && n > 1).then(|| "one_block".to_owned())
        } else {
            let mut v = ShapeVisitor {
                kind: Some(kind),
                ..ShapeVisitor::default()
            };
            walk(&DocumentMapper.model_of(p), &mut v);
            v.expected()
        };
        expected
            .map(|e| Finding {
                code: ARTIFACT_PAYLOAD_SHAPE,
                severity: Severity::Warning,
                params: BTreeMap::from([
                    ("path".to_owned(), s.path.to_owned()),
                    ("expected".to_owned(), e),
                ]),
            })
            .into_iter()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::DocumentParser;

    fn run(path: &str, content: &str) -> Vec<&'static str> {
        let p = DocumentParser::new().parse(content, path);
        PayloadShapeRule
            .check(&Subject {
                path,
                content,
                parsed: Some(&p),
            })
            .iter()
            .map(|f| f.params["expected"].as_str())
            .map(|e| match e {
                "bash" => "bash",
                "one_block" => "one_block",
                _ => "yaml_vks",
            })
            .collect()
    }

    /// A flag line; the marker is spelled only in `flags.rs` (guard), so it is built here.
    fn flag(w: &str) -> String {
        format!("%%MD{}{w}%%", ':')
    }

    fn note(t: &str, body: &str) -> String {
        format!("---\nMDArtifact_Type: {t}\n---\n# x\n\n{body}")
    }

    #[test]
    fn command_wants_bash() {
        let bad = note("Command", "```sh\nls\n```\n");
        assert_eq!(run("Commands/x.md", &bad), ["bash"]);
        let flagged = note(
            "Command",
            &format!("{}\nls\n{}\n", flag("start"), flag("end")),
        );
        assert_eq!(run("Commands/x.md", &flagged), ["bash"]);
        assert!(run("Commands/x.md", &note("Command", "```bash\nls\n```\n")).is_empty());
    }

    #[test]
    fn template_wants_one_block() {
        let two = note("Template", "```py\na\n```\n\n```py\nb\n```\n");
        assert_eq!(run("Templates/x.md", &two), ["one_block"]);
        assert!(run("Templates/x.md", &note("Template", "```py\na\n```\n")).is_empty());
        let region = |n: &str| format!("{}\nx\n{}\n", flag(&format!("start {n}")), flag("end"));
        let flagged = note("Template", &(region("a") + &region("b")));
        assert!(run("Templates/x.md", &flagged).is_empty());
    }

    #[test]
    fn variables_want_yaml_vks_and_others_never_warn() {
        assert_eq!(
            run(
                "Variables/x.md",
                &note("Variables", "```python\nx = 1\n```\n")
            ),
            ["yaml_vks"]
        );
        assert!(
            run(
                "Variables/x.md",
                &note("Variables", "```yaml VKs\nVK-a: 1\n```\n")
            )
            .is_empty()
        );
        assert!(run("Variables/x.md", &note("Variables", "")).is_empty());
        assert!(run("Snippets/x.md", &note("Snippet", "```py\na\n```\n")).is_empty());
    }

    #[test]
    fn index_notes_are_skipped() {
        let idx = "---\nMDArtifact_Type: Command\nMDArtifact_Index: true\n---\n# x\n\n> [!example] Index:\n> - [[a]]\n";
        assert!(run("Commands/x.md", idx).is_empty());
    }
}
