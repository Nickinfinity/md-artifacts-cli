//! `vault.validate` (W6, spec §11.3): every artifact file in the seven type dirs, read and checked;
//! errors and warnings per file. Writes nothing.

use std::collections::BTreeMap;

use mda_core::delivery::DestinationResolver;
use mda_core::document::DocumentParser;
use mda_core::index::{DeliverableFactory, LinkResolver};
use mda_core::leetcode::{self, Discriminator, discriminator, frontmatter_rules};
use mda_core::naming::policy::extension_mismatch;
use mda_core::naming::rules::STEM_RULES;
use mda_core::naming::stem::StemTitle;
use mda_core::parse::decode;
use mda_core::payload::scope::DefaultsRefusal;
use mda_core::registry::{ArtifactType, Format};
use mda_core::variables::{EditError, model_of};

use crate::OpError;
use crate::artifact::artifact_path;
use crate::error::{
    ARTIFACT_DEFAULTS_DUPLICATE, ARTIFACT_DEFAULTS_UNBOUND, ARTIFACT_MARKDOWN_FENCE,
    INDEX_SECOND_CALLOUT, LEETCODE_NOT_EXERCISE, SUGDIR_DUPLICATE, TEMPLATE_EXTENSION_MISMATCH,
    VARS_MIXED_FILE,
};
use crate::services::artifact::TitleCheck;

/// Most issues returned; counts stay exact past it.
pub const MAX_ISSUES: usize = 10_000;

/// `vault.validate` params: none.
///
/// # Examples
///
/// ```
/// let _: mda_ops::validate::ValidateRequest = serde_json::from_value(serde_json::json!({})).unwrap();
/// ```
#[derive(Debug, Default, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValidateRequest {}

/// How bad an issue is: errors make `mda vault validate` exit 1.
///
/// # Examples
///
/// ```
/// assert_eq!(serde_json::to_value(mda_ops::validate::Severity::Warning).unwrap(), "warning");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
}

/// One finding in one file.
///
/// # Examples
///
/// ```
/// use mda_ops::validate::{Issue, Severity};
/// let i = Issue { path: "a".into(), code: "vars.mixed_file", params: Default::default(), severity: Severity::Warning };
/// assert_eq!(serde_json::to_value(&i).unwrap()["severity"], "warning");
/// ```
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct Issue {
    pub path: String,
    pub code: &'static str,
    pub params: BTreeMap<String, String>,
    pub severity: Severity,
}

/// The report: files visited, exact counts, and the first [`MAX_ISSUES`] issues.
///
/// # Examples
///
/// ```
/// let r = mda_ops::validate::ValidateResponse { files: 0, errors: 0, warnings: 0, truncated: false, issues: vec![] };
/// assert_eq!(serde_json::to_value(&r).unwrap()["truncated"], false);
/// ```
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct ValidateResponse {
    pub files: usize,
    pub errors: usize,
    pub warnings: usize,
    pub truncated: bool,
    pub issues: Vec<Issue>,
}

/// `vault.validate`: read and check every artifact file.
///
/// # Examples
///
/// ```
/// let ctx = mda_ops::testing::Fixture::new(None);
/// assert!(ctx.with(|cx| mda_ops::validate::validate(cx, Default::default())).is_err());
/// ```
pub fn validate(
    cx: &ExecutionContext<'_>,
    req: ValidateRequest,
) -> Result<ValidateResponse, OpError> {
    let ValidateRequest {} = req;
    let mut out = ValidateResponse {
        files: 0,
        errors: 0,
        warnings: 0,
        truncated: false,
        issues: Vec::new(),
    };
    crate::scope::scope(cx, |path, bytes| {
        out.files += 1;
        let found = match bytes {
            Ok(b) => issues_of(path, &b),
            Err(e) => {
                vec![issue(path, e.code, e.params, Severity::Error)]
            }
        };
        for i in found {
            push(&mut out, i);
        }
    })?;
    Ok(out)
}

fn issue(
    path: &str,
    code: &'static str,
    params: BTreeMap<String, String>,
    severity: Severity,
) -> Issue {
    Issue {
        path: path.to_owned(),
        code,
        params,
        severity,
    }
}

fn warn(path: &str, code: &'static str, k: &str, v: &str) -> Issue {
    let params = if k.is_empty() {
        BTreeMap::new()
    } else {
        BTreeMap::from([(k.to_owned(), v.to_owned())])
    };
    issue(path, code, params, Severity::Warning)
}

/// Count every issue; keep only the first [`MAX_ISSUES`] (a hostile file can make millions).
fn push(out: &mut ValidateResponse, i: Issue) {
    match i.severity {
        Severity::Error => out.errors += 1,
        Severity::Warning => out.warnings += 1,
    }
    if out.issues.len() < MAX_ISSUES {
        out.issues.push(i);
    } else {
        out.truncated = true;
    }
}

/// A LeetCode file: no generic `vars.*` checks. `Other` is rule 3 from `frontmatter_rules`,
/// `Absent` is not an exercise.
fn leetcode_issues(path: &str, content: &str) -> Vec<Issue> {
    let (mut v, w) = (Vec::new(), |c: &'static str, p| {
        issue(path, c, p, Severity::Warning)
    });
    match discriminator(content) {
        Discriminator::Absent => v.push(w(LEETCODE_NOT_EXERCISE, BTreeMap::new())),
        Discriminator::Other(_) | Discriminator::Exact => {
            for r in frontmatter_rules(content) {
                v.push(issue(path, r.code, r.params, Severity::Error));
            }
            // Q-17: the parser's warnings.
            for r in leetcode::parse(content).warnings {
                v.push(w(r.code, r.params));
            }
        }
    }
    v
}

/// W9 (D-122, D-130): the unbound / duplicate defaults fence of a note, as an error.
fn defaults_issue(path: &str, content: &str, p: &mda_core::model::ParsedArtifact) -> Option<Issue> {
    let code = match DocumentParser::new().defaults_refusal(content, p)? {
        DefaultsRefusal::Unbound => ARTIFACT_DEFAULTS_UNBOUND,
        DefaultsRefusal::Duplicate => ARTIFACT_DEFAULTS_DUPLICATE,
    };
    let params = BTreeMap::from([("path".to_owned(), path.to_owned())]);
    Some(issue(path, code, params, Severity::Error))
}

/// The findings for one file, in the order of spec §11.3: variable errors, then
/// Variables-file warnings.
fn issues_of(path: &str, bytes: &[u8]) -> Vec<Issue> {
    let content = decode(bytes);
    if artifact_path(path).is_ok_and(|t| t.info().format == Format::LeetCode) {
        return leetcode_issues(path, &content);
    }
    let p = DocumentParser::new().parse(&content, path);
    let mut v = Vec::new();
    if let Some(e) = &p.vars_error {
        v.push(issue(path, e.code, e.params.clone(), Severity::Error));
    }
    // The file-level error is block `file_block`'s own; skip that block by position, not by value
    // (two sections can fail identically).
    // Only a file-level error (one lone block, or a WholeFile fence) shares a block's fence (W9).
    let file_block = p
        .vars_error
        .as_ref()
        .and_then(|_| DocumentParser::new().file_fence_block(&content));
    for (n, b) in p.blocks.iter().enumerate() {
        if let Some(e) = b.vars_error.as_ref().filter(|_| Some(n) != file_block) {
            let mut params = e.params.clone();
            params.insert("block".to_owned(), n.to_string());
            v.push(issue(path, e.code, params, Severity::Error));
        }
    }
    if DocumentParser::new().markdown_fence(&p) {
        let params = BTreeMap::from([("path".to_owned(), path.to_owned())]);
        v.push(issue(
            path,
            ARTIFACT_MARKDOWN_FENCE,
            params,
            Severity::Error,
        ));
    }
    v.extend(defaults_issue(path, &content, &p));
    if p.frontmatter.artifact_type == ArtifactType::Variables
        && !DocumentParser::new().is_flagged(&content)
        && model_of(&p) == Err(EditError::Mixed)
    {
        v.push(warn(path, VARS_MIXED_FILE, "", ""));
    }
    if let Some((extension, language)) = extension_mismatch(&p) {
        let params = BTreeMap::from([
            ("extension".to_owned(), extension),
            ("language".to_owned(), language),
        ]);
        v.push(issue(
            path,
            TEMPLATE_EXTENSION_MISMATCH,
            params,
            Severity::Warning,
        ));
    }
    // Only the first member callout counts (spec §8.2); a second one is a mistake worth a warning.
    if DeliverableFactory::new().is_index(&p.frontmatter)
        && LinkResolver::new().members(&p.code).callouts > 1
    {
        v.push(warn(path, INDEX_SECOND_CALLOUT, "path", path));
    }
    let entries = p.frontmatter.sug_dir.as_deref().unwrap_or_default();
    for entry in DestinationResolver::new().duplicate_entries(entries) {
        let params = BTreeMap::from([("entry".to_owned(), entry.to_owned())]);
        v.push(issue(path, SUGDIR_DUPLICATE, params, Severity::Warning));
    }
    // D-99: reads never check the stem rule; validate reports it, and the H1 against the stem.
    let stem = StemTitle::parse(path);
    let mut names = Vec::new();
    names.extend(TitleCheck::warning(path, p.frontmatter.title.as_deref()));
    names.extend(STEM_RULES.judge(stem.as_str()).err().map(OpError::from));
    v.extend(
        names
            .into_iter()
            .map(|e| issue(path, e.code, e.params, Severity::Warning)),
    );
    v
}

use crate::command::{ExecutionContext, OpClass, OpMeta, OpRun, respond};
use serde_json::Value;

/// Pattern: Command (metadata): `vault.validate`.
impl OpMeta for ValidateRequest {
    const NAME: &'static str = "vault.validate";
    const CLASS: OpClass = OpClass::Read;
}

/// Pattern: Command (execution): `vault.validate` runs its handler unchanged.
impl OpRun for ValidateRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<Value, crate::OpError> {
        respond(validate(cx, *self))
    }
}

#[cfg(test)]
mod tests {
    use super::issues_of;

    /// A file-level fence error is the artifact's once, not copied to every block (D-121).
    #[test]
    fn one_bad_whole_file_fence_is_one_issue() {
        let blocks: String = ["A", "B", "C"]
            .iter()
            .map(|h| format!("## {h}\n\n```bash\necho <VK-a>\n```\n\n"))
            .collect();
        let note = format!(
            "---\nMDArtifact_Type: AIAgentsInstructions\n---\n# a\n\n{blocks}```yaml VKs\nVK-a: [\n```\n"
        );
        let n = issues_of("AIAgentsInstructions/a.md", note.as_bytes())
            .iter()
            .filter(|i| i.code.starts_with("vks."))
            .count();
        assert_eq!(n, 1);
    }
}
