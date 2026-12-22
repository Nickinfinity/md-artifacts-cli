//! `vault.validate` (W6, spec §11.3): every artifact file in the seven type dirs, read and checked;
//! errors and warnings per file. Writes nothing. W12: the checks move behind
//! `mda_core::validate` (`RuleSet`) and the ops rules in [`rules`].

pub mod rules;

use std::collections::BTreeMap;

use mda_core::document::DocumentParser;
use mda_core::parse::decode;
use mda_core::validate::rules::{
    IndexCalloutRule, LoadRefusalRule, MixedVariablesRule, PayloadShapeRule, SugDirDuplicateRule,
    TemplateExtensionRule, TypeFolderRule, UnknownTypeRule, VarsErrorRule,
};
use mda_core::validate::{IsLeetCode, RuleSet, Subject, ValidationSpec};

use self::rules::{LeetCodeRule, StemRule, TitleRule};
use crate::OpError;
use crate::services::leetcode::LeetCodeService;

/// Most issues returned; counts stay exact past it.
pub const MAX_ISSUES: usize = 10_000;

/// `vault.validate` params: none.
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let _: mda_ops::validate::ValidateRequest = serde_json::from_value(serde_json::json!({})).unwrap();
/// ```
#[derive(Debug, Default, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValidateRequest {}

pub use mda_core::validate::Severity;

/// One finding in one file.
///
/// Pattern: DTO (response).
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
/// Pattern: DTO (response).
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
    let rules = rule_set(&cx.services.leetcode);
    crate::scope::scope(cx, |path, bytes| {
        out.files += 1;
        let found = match bytes {
            Ok(b) => check(&rules, path, &decode(&b)),
            Err(e) => vec![issue(path, e.code, e.params, Severity::Error)],
        };
        for i in found {
            push(&mut out, i);
        }
    })?;
    Ok(out)
}

/// The rules in report order (spec §11.3): one set per call.
fn rule_set(lc: &LeetCodeService) -> RuleSet<'_> {
    RuleSet::new(vec![
        Box::new(VarsErrorRule),
        Box::new(LoadRefusalRule),
        Box::new(MixedVariablesRule),
        Box::new(TemplateExtensionRule),
        Box::new(IndexCalloutRule),
        Box::new(SugDirDuplicateRule),
        Box::new(PayloadShapeRule),
        Box::new(TypeFolderRule),
        Box::new(UnknownTypeRule),
        Box::new(TitleRule),
        Box::new(StemRule),
        Box::new(LeetCodeRule::new(lc)),
    ])
}

/// One file's issues; a LeetCode exercise is not parsed (it gets only L1–L4).
fn check(rules: &RuleSet<'_>, path: &str, content: &str) -> Vec<Issue> {
    let mut s = Subject {
        path,
        content,
        parsed: None,
    };
    let parsed =
        (!IsLeetCode.is_satisfied_by(&s)).then(|| DocumentParser::new().parse(content, path));
    s.parsed = parsed.as_ref();
    rules
        .check(&s)
        .into_iter()
        .map(|f| issue(path, f.code, f.params, f.severity))
        .collect()
}

pub(crate) fn issue(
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
    use super::*;

    fn codes(path: &str, note: &str) -> Vec<&'static str> {
        let lc = LeetCodeService::new();
        check(&rule_set(&lc), path, note)
            .iter()
            .map(|i| i.code)
            .collect()
    }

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
        let n = codes("AIAgentsInstructions/a.md", &note)
            .iter()
            .filter(|c| c.starts_with("vks."))
            .count();
        assert_eq!(n, 1);
    }

    /// Registration order is the report order: R1 (vks) → R5 (mixed) → R9 (title).
    #[test]
    fn registration_order_is_report_order() {
        let note = "---\nMDArtifact_Type: Variables\n---\n# x\n\n```yaml VKs\nVK-a: 1\n```\n\n## s\n\n```yaml VKs\nVK-b: [\n```\n";
        let c = codes("Variables/v.md", note);
        let pos = |p: fn(&&str) -> bool| c.iter().position(p);
        let (a, b, t) = (
            pos(|c| c.starts_with("vks.")),
            pos(|c| *c == "vars.mixed_file"),
            pos(|c| *c == "artifact.title_mismatch"),
        );
        assert!(a.is_some() && b.is_some() && t.is_some(), "{c:?}");
        assert!(a < b && b < t, "{c:?}");
    }

    /// A LeetCode file gets only L1–L4: no generic rule runs on it (it is never parsed).
    #[test]
    fn leetcode_file_gets_no_generic_findings() {
        let note = "---\nMDArtifact_Type: LeetCode\n---\n# a\n\n```yaml VKs\nVK-a: [\n```\n";
        // A bad stem (`a b`) would earn `naming.*` from StemRule if its HasParsed gate were gone.
        let c = codes("LeetCode/a b.md", note);
        assert!(
            !c.iter()
                .any(|c| c.starts_with("vks.") || c.starts_with("naming.")),
            "{c:?}"
        );
    }
}
