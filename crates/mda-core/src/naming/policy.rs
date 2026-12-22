//! The per-kind output file name (W8): what a whole-file artifact is written as.

use super::rules::OUTPUT_RULES;
use super::{NameError, NameField, check_injection};
use crate::kinds::KindRegistry;
use crate::language::{ext_for_lang, normalize_lang_id};
use crate::model::ParsedArtifact;
use crate::parse::text::js_trim;

/// Last `.` strictly inside the name (index > 0, not the final char): the name already has an
/// extension (`helpers.ts:48-51`).
fn carries_extension(s: &str) -> bool {
    s.rfind('.').is_some_and(|i| i > 0 && i + 1 < s.len())
}

fn strip_trailing_dots(s: &str) -> &str {
    s.trim_end_matches('.')
}

/// The file stem, trimmed: never the H1 (W10 F10.5), and a stem always exists.
fn stem(p: &ParsedArtifact) -> &str {
    js_trim(&p.file_name)
}

/// The `Template_Extension` as written (trimmed, no leading dots) and the payload's language, when the two name different extensions once the language is normalised
/// (`ts` and `typescript` agree). `None` when either is absent or they agree; an extension of `.`
/// (no extension) never mismatches.
///
/// # Examples
///
/// ```
/// use mda_core::{naming::policy::extension_mismatch, document::DocumentParser};
/// let md = |ext: &str, lang: &str| DocumentParser::new().parse(
///     &format!("---\nMDArtifact_Type: Template\nTemplate_Extension: {ext}\n---\n# b\n```{lang}\nx\n```\n"), "Templates/b.md");
/// assert_eq!(extension_mismatch(&md("py", "ts")), Some(("py".into(), "ts".into())));
/// assert_eq!(extension_mismatch(&md("ts", "typescript")), None);
/// ```
pub fn extension_mismatch(p: &ParsedArtifact) -> Option<(String, String)> {
    let ext = js_trim(p.frontmatter.extension.as_deref().unwrap_or("")).trim_start_matches('.');
    let lang = js_trim(p.frontmatter.language.as_deref()?);
    if lang.is_empty() {
        return None;
    }
    let agrees = ext.is_empty() || ext.eq_ignore_ascii_case(ext_for_lang(&normalize_lang_id(lang)));
    (!agrees).then(|| (ext.to_owned(), lang.to_owned()))
}

/// The output file name of a whole-file artifact (`typed` = the name the user typed, if any): the
/// kind's [`OutputNamePolicy`] (the file's own name when it has none), then [`OUTPUT_RULES`]. The
/// one owner of the no-policy fallback.
///
/// Deviations from the TS: the stem fallback is injection-checked too (R-16), a leading dot is
/// allowed (B-3).
///
/// # Examples
///
/// ```
/// use mda_core::{naming::policy::output_name, document::DocumentParser};
/// let p = DocumentParser::new().parse("---\nMDArtifact_Type: Template\nTemplate_Extension: tsx\n---\n# Button\n```tsx\nx\n```\n", "Templates/Button.md");
/// assert_eq!(output_name(&p, None).unwrap(), "Button.tsx");
/// ```
pub fn output_name(p: &ParsedArtifact, typed: Option<&str>) -> Result<String, NameError> {
    let typed = js_trim(typed.unwrap_or(""));
    let name = match KindRegistry::of(p.frontmatter.artifact_type).output_name() {
        Some(policy) => policy.name(p, typed)?,
        None => p.file_name.clone(),
    };
    OUTPUT_RULES.judge(&name)?;
    Ok(name)
}

/// How one kind composes its output file name. Pattern: Strategy (per kind, handed out by
/// `ArtifactKind::output_name`; `Sync` so implementors are `&'static`).
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_core::naming::policy::OutputNamePolicy) {}
/// ```
pub trait OutputNamePolicy: Sync {
    /// The name for `p` (`typed` = what the user typed, trimmed, possibly empty), validated.
    fn name(&self, p: &ParsedArtifact, typed: &str) -> Result<String, NameError>;
}

/// A Template's output name: typed name, `Template_FileName`, or the stem plus the extension. Pattern: Strategy
/// (concrete policy; Flyweight unit struct).
///
/// # Examples
///
/// ```
/// let _p: &dyn mda_core::naming::policy::OutputNamePolicy = &mda_core::naming::policy::TemplateNaming;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct TemplateNaming;

impl OutputNamePolicy for TemplateNaming {
    fn name(&self, p: &ParsedArtifact, typed: &str) -> Result<String, NameError> {
        if !typed.is_empty() {
            check_injection(typed, NameField::FileName)?;
        }
        let ext = js_trim(p.frontmatter.extension.as_deref().unwrap_or(""));
        if !ext.is_empty() {
            check_injection(ext, NameField::Extension)?;
        }
        if !typed.is_empty() && carries_extension(typed) {
            return Ok(typed.to_owned());
        }
        // `Template_FileName` names the output as written (a full name, extension included).
        let file_name = js_trim(p.frontmatter.output_file_name.as_deref().unwrap_or(""));
        if typed.is_empty() && !file_name.is_empty() {
            check_injection(file_name, NameField::FileName)?;
            return Ok(file_name.to_owned());
        }
        let base = strip_trailing_dots(if typed.is_empty() { stem(p) } else { typed });
        if typed.is_empty() {
            // The stem reports as `title`: the wire `field` value predates the stem fallback.
            check_injection(base, NameField::Title)?;
        }
        // `extension: .` leaves "" and suppresses the language fallback (TS resolveExtension).
        let ext = if !ext.is_empty() {
            ext.trim_start_matches('.').to_owned()
        } else {
            let lang = js_trim(p.frontmatter.language.as_deref().unwrap_or(""));
            if lang.is_empty() {
                String::new()
            } else {
                ext_for_lang(&normalize_lang_id(lang)).to_owned()
            }
        };
        Ok(if ext.is_empty() {
            base.to_owned()
        } else {
            format!("{base}.{ext}")
        })
    }
}

/// An agent-instructions output name: the typed name, the `AIAgentsIns_Target`, or the stem.
/// Pattern: Strategy (concrete policy; Flyweight unit struct).
///
/// # Examples
///
/// ```
/// let _p: &dyn mda_core::naming::policy::OutputNamePolicy = &mda_core::naming::policy::AgentTargetNaming;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct AgentTargetNaming;

impl OutputNamePolicy for AgentTargetNaming {
    fn name(&self, p: &ParsedArtifact, typed: &str) -> Result<String, NameError> {
        if !typed.is_empty() {
            check_injection(typed, NameField::FileName)?;
            return Ok(typed.to_owned());
        }
        let target = js_trim(p.frontmatter.target.as_deref().unwrap_or(""));
        if !target.is_empty() {
            check_injection(target, NameField::Target)?;
            return Ok(target.to_owned());
        }
        let base = strip_trailing_dots(stem(p));
        // The stem reports as `title`: the wire `field` value predates the stem fallback.
        check_injection(base, NameField::Title)?;
        Ok(if carries_extension(base) {
            base.to_owned()
        } else {
            format!("{base}.md")
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::DocumentParser;

    fn parsed(fm: &str, path: &str) -> ParsedArtifact {
        DocumentParser::new().parse(&format!("---\n{fm}---\n# Button\n```tsx\nx\n```\n"), path)
    }

    #[test]
    fn template_composes_stem_and_extension() {
        let p = parsed(
            "MDArtifact_Type: Template\nTemplate_Extension: tsx\n",
            "Templates/Button.md",
        );
        assert_eq!(TemplateNaming.name(&p, "").unwrap(), "Button.tsx");
        assert_eq!(TemplateNaming.name(&p, "x.rs").unwrap(), "x.rs");
        assert!(TemplateNaming.name(&p, "a/b").is_err());
    }

    #[test]
    fn agent_prefers_typed_then_target_then_title() {
        let p = parsed(
            "MDArtifact_Type: AIAgentsInstructions\nAIAgentsIns_Target: CLAUDE.md\n",
            "AIAgentsInstructions/a.md",
        );
        assert_eq!(AgentTargetNaming.name(&p, "").unwrap(), "CLAUDE.md");
        assert_eq!(AgentTargetNaming.name(&p, "z.md").unwrap(), "z.md");
    }
}
