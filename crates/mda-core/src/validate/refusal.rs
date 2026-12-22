//! The load refusals: the one owner (D-169), read by `refuse_no_payload` and by validate.

use crate::document::DocumentParser;
use crate::error;
use crate::model::{ParsedArtifact, PayloadKind};
use crate::payload::scope::DefaultsRefusal;
use crate::registry::ArtifactType;

/// The ordered refusals of a parsed note: `artifact.no_payload` → `artifact.markdown_fence` →
/// `artifact.defaults_unbound` | `artifact.defaults_duplicate`.
///
/// Pattern: Specification (over the parse result).
///
/// # Examples
///
/// ```
/// let _ = mda_core::validate::LoadRefusal::new();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct LoadRefusal;

impl LoadRefusal {
    /// The refusal owner.
    pub const fn new() -> Self {
        Self
    }

    /// Every refusal code the note earns, in order (each predicate evaluated on its own).
    pub fn all(&self, content: &str, a: &ParsedArtifact) -> Vec<&'static str> {
        let p = DocumentParser::new();
        let refusal = p.defaults_refusal(content, a);
        let mut v = Vec::new();
        // D-130: an unbound defaults fence is not "payload-less"; the scope's verdict wins only then.
        if a.frontmatter.artifact_type != ArtifactType::Variables
            && a.frontmatter.index != Some(true)
            && a.layout.payload == PayloadKind::Fence
            && a.blocks.is_empty()
            && !p.has_code_fence(content)
            && refusal != Some(DefaultsRefusal::Unbound)
        {
            v.push(error::ARTIFACT_NO_PAYLOAD);
        }
        if p.markdown_fence(a) {
            v.push(error::ARTIFACT_MARKDOWN_FENCE);
        }
        match refusal {
            Some(DefaultsRefusal::Unbound) => v.push(error::ARTIFACT_DEFAULTS_UNBOUND),
            Some(DefaultsRefusal::Duplicate) => v.push(error::ARTIFACT_DEFAULTS_DUPLICATE),
            None => {}
        }
        v
    }

    /// The refusal a loader reports: the first of [`Self::all`].
    pub fn first(&self, content: &str, a: &ParsedArtifact) -> Option<&'static str> {
        self.all(content, a).into_iter().next()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn codes(content: &str) -> (Vec<&'static str>, Option<&'static str>) {
        let a = DocumentParser::new().parse(content, "Snippets/x.md");
        (
            LoadRefusal::new().all(content, &a),
            LoadRefusal::new().first(content, &a),
        )
    }

    #[test]
    fn payloadless_snippet_is_no_payload() {
        let (all, first) = codes("---\nMDArtifact_Type: Snippet\n---\n# x\n\nprose\n");
        assert_eq!(first, Some(error::ARTIFACT_NO_PAYLOAD));
        assert_eq!(all[0], error::ARTIFACT_NO_PAYLOAD);
    }

    #[test]
    fn clean_note_has_none() {
        let (all, first) =
            codes("---\nMDArtifact_Type: Snippet\n---\n# x\n\n```rust\nfn a() {}\n```\n");
        assert!(all.is_empty() && first.is_none());
    }

    #[test]
    fn markdown_fence_then_unbound_exactly() {
        let note = "---\nMDArtifact_Type: Snippet\n---\n# x\n\n```yaml VKs\nVK-a: x\n```\n\n## One\n\n```markdown\nhi <VK-a>\n```\n\n## Two\n\n```bash\necho two\n```\n";
        let a = DocumentParser::new().parse(note, "Snippets/x.md");
        assert!(DocumentParser::new().markdown_fence(&a));
        assert_eq!(
            DocumentParser::new().defaults_refusal(note, &a),
            Some(DefaultsRefusal::Unbound)
        );
        let r = LoadRefusal::new();
        assert_eq!(
            r.all(note, &a),
            vec![
                error::ARTIFACT_MARKDOWN_FENCE,
                error::ARTIFACT_DEFAULTS_UNBOUND
            ]
        );
        assert_eq!(r.first(note, &a), Some(error::ARTIFACT_MARKDOWN_FENCE));
    }

    #[test]
    fn duplicate_defaults() {
        let note = "---\nMDArtifact_Type: Snippet\n---\n# x\n\n## One\n\n```bash\necho <VK-a>\n```\n\n```yaml VKs\nVK-a: x\n```\n\n```yaml VKs\nVK-a: y\n```\n";
        let a = DocumentParser::new().parse(note, "Snippets/x.md");
        assert_eq!(
            DocumentParser::new().defaults_refusal(note, &a),
            Some(DefaultsRefusal::Duplicate)
        );
        assert_eq!(
            LoadRefusal::new().all(note, &a),
            vec![error::ARTIFACT_DEFAULTS_DUPLICATE]
        );
    }
}
