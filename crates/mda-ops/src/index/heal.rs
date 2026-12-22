//! `index.heal` (spec §8.6): point an index's broken member links at where the files went, and drop
//! the ones found nowhere when the client confirms it.

use std::collections::HashSet;
use std::path::Path;

use mda_core::edit::HealLinks;
use mda_core::hash::ContentHash;
use mda_core::index::{Heal, LinkForm, LinkHealer, LinkResolver};
use mda_core::ports::StoreError;
use serde_json::Value;

use super::delivery::{check_index, index_files, index_root};
use super::{MAX_LINKS, limit_error};
use crate::OpError;
use crate::artifact::{MAX_ARTIFACT_BYTES, load_at, locate_generic};
use crate::command::{ExecutionContext, OpClass, OpMeta, OpRun, respond};

/// `index.heal` params: the index, the hash last read, and whether members found nowhere lose their
/// line (never by default: a sync in progress must not delete a line).
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::index::HealRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Templates/i.md", "expectedHash": "h"})).unwrap();
/// assert!(!r.remove_missing);
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HealRequest {
    pub path: String,
    pub expected_hash: String,
    #[serde(default)]
    pub remove_missing: bool,
}

/// One relocated member: its old and new `relPath`. Pattern: DTO.
///
/// # Examples
///
/// ```
/// let r = mda_ops::index::Relocated { from: "a.md".into(), to: "sub/a.md".into() };
/// assert_eq!(serde_json::to_string(&r).unwrap(), r#"{"from":"a.md","to":"sub/a.md"}"#);
/// ```
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct Relocated {
    pub from: String,
    pub to: String,
}

/// A member with several same-named files: left alone. Pattern: DTO.
///
/// # Examples
///
/// ```
/// let a = mda_ops::index::Ambiguous { rel_path: "a.md".into(), candidates: vec![] };
/// assert!(serde_json::to_string(&a).unwrap().contains("relPath"));
/// ```
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ambiguous {
    pub rel_path: String,
    pub candidates: Vec<String>,
}

/// `index.heal` response: the index's path and hash (unchanged when nothing healed), what moved,
/// what is ambiguous, and the members found nowhere (their lines gone when `removeMissing`).
///
/// Pattern: DTO (response).
///
/// # Examples
///
/// ```
/// let r = mda_ops::index::HealResponse { path: "p".into(), hash: "h".into(), relocated: vec![], ambiguous: vec![], missing: vec![] };
/// assert!(serde_json::to_string(&r).unwrap().starts_with(r#"{"path":"p","hash":"h""#));
/// ```
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct HealResponse {
    pub path: String,
    pub hash: String,
    pub relocated: Vec<Relocated>,
    pub ambiguous: Vec<Ambiguous>,
    pub missing: Vec<String>,
}

/// `index.heal`: every callout wikilink whose file is missing is looked up by file name under the
/// index's folder ([`LinkHealer`]) and rewritten through the rewriter (hash-checked); the walk runs
/// only when a link misses.
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, index};
/// let req = index::HealRequest { path: "Templates/i.md".into(), expected_hash: "h".into(), remove_missing: false };
/// assert_eq!(Fixture::new(None).with(|cx| index::heal(cx, req)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn heal(cx: &ExecutionContext<'_>, req: HealRequest) -> Result<HealResponse, OpError> {
    let r = locate_generic(cx, &req.path)?;
    let idx = load_at(cx, &r)?.artifact;
    check_index(&idx, &req.path)?;
    let lp = LinkResolver::new().plan_members(&idx.code);
    if lp.steps.len() + lp.rejected.len() > MAX_LINKS {
        return Err(limit_error("links", MAX_LINKS));
    }
    let (ir, _) = index_root(cx, &r)?;
    let store = cx.services.stores.store(&ir);
    let mut seen = HashSet::new();
    let mut files: Option<Vec<String>> = None;
    let mut out = HealResponse {
        path: req.path.clone(),
        hash: String::new(),
        relocated: vec![],
        ambiguous: vec![],
        missing: vec![],
    };
    for s in lp.steps.iter().filter(|s| s.form == LinkForm::Wiki) {
        if !seen.insert(s.rel_path.to_ascii_lowercase()) {
            continue;
        }
        let gone = matches!(
            store.read(Path::new(&s.rel_path), MAX_ARTIFACT_BYTES),
            Err(StoreError::NotFound { .. })
        );
        if !gone {
            continue;
        }
        let files = match &files {
            Some(f) => f,
            None => files.insert(index_files(cx, &ir)?),
        };
        match LinkHealer::new().heal(&s.rel_path, files) {
            Heal::Relocated { to } => out.relocated.push(Relocated {
                from: s.rel_path.clone(),
                to,
            }),
            Heal::Ambiguous { candidates } => out.ambiguous.push(Ambiguous {
                rel_path: s.rel_path.clone(),
                candidates,
            }),
            Heal::Missing => out.missing.push(s.rel_path.clone()),
        }
    }
    let rewriter = cx.services.artifacts.rewriter();
    if out.relocated.is_empty() && (out.missing.is_empty() || !req.remove_missing) {
        // Nothing to write: still answer for the hash the client holds.
        let bytes = rewriter.read_checked(cx, &r, &req.expected_hash)?;
        out.hash = ContentHash::of(&bytes).as_str().to_owned();
        return Ok(out);
    }
    let edit = HealLinks {
        relocations: out
            .relocated
            .iter()
            .map(|m| (m.from.clone(), m.to.clone()))
            .collect(),
        missing: out.missing.clone(),
        remove_missing: req.remove_missing,
    };
    out.hash = rewriter.rewrite(cx, &r, &req.expected_hash, &edit)?.hash;
    Ok(out)
}

/// Pattern: Command (metadata): `index.heal`.
impl OpMeta for HealRequest {
    const NAME: &'static str = "index.heal";
    const CLASS: OpClass = OpClass::VaultWrite;
}

/// Pattern: Command (execution): `index.heal` runs its handler unchanged.
impl OpRun for HealRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<Value, OpError> {
        respond(heal(cx, *self))
    }
}
