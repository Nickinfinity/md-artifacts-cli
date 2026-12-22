//! The `vars.*` request types (split from `vars.rs`): camelCase, `deny_unknown_fields`.

use mda_core::variables::SubsetRef;
use mda_core::vks::VksValue;

fn empty_value() -> VksValue {
    VksValue::Str(String::new())
}

/// `vars.file.new` params: a blank Variables file `<dir>/<stem(title)>.md` (`dir` defaults to
/// `Variables`, must be it or under it).
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::vars::NewFileRequest = serde_json::from_value(serde_json::json!({"title": "Dev"})).unwrap();
/// assert_eq!((r.title.as_str(), r.dir), ("Dev", None));
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NewFileRequest {
    pub title: String,
    #[serde(default)]
    pub dir: Option<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

/// `vars.meta.tags` params: replace the file's tags (`[]` clears them).
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::vars::TagsRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "tags": ["env"]})).unwrap();
/// assert_eq!(r.tags, ["env"]);
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TagsRequest {
    pub path: String,
    pub expected_hash: String,
    pub tags: Vec<String>,
}

/// `vars.subset.add` params: append an empty sub-set `heading`.
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::vars::SubsetAddRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "heading": "Prod"})).unwrap();
/// assert_eq!(r.heading, "Prod");
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SubsetAddRequest {
    pub path: String,
    pub expected_hash: String,
    pub heading: String,
}

/// `vars.subset.rename` params: give `subset` the new `heading`.
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::vars::SubsetRenameRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "subset": {"index": 1, "heading": "Prod"}, "heading": "Live"})).unwrap();
/// assert_eq!(r.subset.index, 1);
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SubsetRenameRequest {
    pub path: String,
    pub expected_hash: String,
    pub subset: SubsetRef,
    pub heading: String,
}

/// `vars.subset.describe` params: set (`""` removes) the description of `subset`.
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::vars::SubsetDescribeRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "subset": {"index": 0, "heading": "Dev"}, "description": ""})).unwrap();
/// assert!(r.description.is_empty());
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SubsetDescribeRequest {
    pub path: String,
    pub expected_hash: String,
    pub subset: SubsetRef,
    pub description: String,
}

/// `vars.subset.delete` params: delete `subset`.
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::vars::SubsetDeleteRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "subset": {"index": 0, "heading": "Dev"}})).unwrap();
/// assert_eq!(r.subset.heading, "Dev");
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SubsetDeleteRequest {
    pub path: String,
    pub expected_hash: String,
    pub subset: SubsetRef,
}

/// `vars.var.add` params: add `name` (value defaults to `""`) to `subset` (absent = untitled block).
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::vars::VarAddRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "name": "VK-a"})).unwrap();
/// assert!(r.subset.is_none());
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VarAddRequest {
    pub path: String,
    pub expected_hash: String,
    #[serde(default)]
    pub subset: Option<SubsetRef>,
    pub name: String,
    #[serde(default = "empty_value")]
    pub value: VksValue,
}

/// `vars.var.rename` params: rename `name` to `newName`, keeping its value.
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::vars::VarRenameRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "name": "VK-a", "newName": "VK-b"})).unwrap();
/// assert_eq!(r.new_name, "VK-b");
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VarRenameRequest {
    pub path: String,
    pub expected_hash: String,
    #[serde(default)]
    pub subset: Option<SubsetRef>,
    pub name: String,
    pub new_name: String,
}

/// `vars.var.set` params: set `name` to `value` (a string, list or record).
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::vars::VarSetRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "name": "VK-a", "value": ["x"]})).unwrap();
/// assert_eq!(r.name, "VK-a");
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VarSetRequest {
    pub path: String,
    pub expected_hash: String,
    #[serde(default)]
    pub subset: Option<SubsetRef>,
    pub name: String,
    pub value: VksValue,
}

/// `vars.var.delete` params: delete every var named `name`.
///
/// Pattern: DTO (request).
///
/// # Examples
///
/// ```
/// let r: mda_ops::vars::VarDeleteRequest = serde_json::from_value(serde_json::json!(
///     {"path": "Variables/a.md", "expectedHash": "h", "name": "VK-a"})).unwrap();
/// assert_eq!(r.name, "VK-a");
/// ```
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VarDeleteRequest {
    pub path: String,
    pub expected_hash: String,
    #[serde(default)]
    pub subset: Option<SubsetRef>,
    pub name: String,
}

use crate::command::{ExecutionContext, OpClass, OpMeta, OpRun, respond};
use serde_json::Value;

/// Pattern: Command (metadata): `vars.file.new`.
impl OpMeta for NewFileRequest {
    const NAME: &'static str = "vars.file.new";
    const CLASS: OpClass = OpClass::VaultWrite;
}

/// Pattern: Command (execution): `vars.file.new` runs its handler unchanged.
impl OpRun for NewFileRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<Value, crate::OpError> {
        respond(super::file_new(cx, *self))
    }
}

/// Pattern: Command (metadata): `vars.meta.tags`.
impl OpMeta for TagsRequest {
    const NAME: &'static str = "vars.meta.tags";
    const CLASS: OpClass = OpClass::VaultWrite;
}

/// Pattern: Command (execution): `vars.meta.tags` runs its handler unchanged.
impl OpRun for TagsRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<Value, crate::OpError> {
        respond(super::meta_tags(cx, *self))
    }
}

/// Pattern: Command (metadata): `vars.subset.add`.
impl OpMeta for SubsetAddRequest {
    const NAME: &'static str = "vars.subset.add";
    const CLASS: OpClass = OpClass::VaultWrite;
}

/// Pattern: Command (execution): `vars.subset.add` runs its handler unchanged.
impl OpRun for SubsetAddRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<Value, crate::OpError> {
        respond(super::subset_add(cx, *self))
    }
}

/// Pattern: Command (metadata): `vars.subset.rename`.
impl OpMeta for SubsetRenameRequest {
    const NAME: &'static str = "vars.subset.rename";
    const CLASS: OpClass = OpClass::VaultWrite;
}

/// Pattern: Command (execution): `vars.subset.rename` runs its handler unchanged.
impl OpRun for SubsetRenameRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<Value, crate::OpError> {
        respond(super::subset_rename(cx, *self))
    }
}

/// Pattern: Command (metadata): `vars.subset.describe`.
impl OpMeta for SubsetDescribeRequest {
    const NAME: &'static str = "vars.subset.describe";
    const CLASS: OpClass = OpClass::VaultWrite;
}

/// Pattern: Command (execution): `vars.subset.describe` runs its handler unchanged.
impl OpRun for SubsetDescribeRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<Value, crate::OpError> {
        respond(super::subset_describe(cx, *self))
    }
}

/// Pattern: Command (metadata): `vars.subset.delete`.
impl OpMeta for SubsetDeleteRequest {
    const NAME: &'static str = "vars.subset.delete";
    const CLASS: OpClass = OpClass::VaultWrite;
}

/// Pattern: Command (execution): `vars.subset.delete` runs its handler unchanged.
impl OpRun for SubsetDeleteRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<Value, crate::OpError> {
        respond(super::subset_delete(cx, *self))
    }
}

/// Pattern: Command (metadata): `vars.var.add`.
impl OpMeta for VarAddRequest {
    const NAME: &'static str = "vars.var.add";
    const CLASS: OpClass = OpClass::VaultWrite;
}

/// Pattern: Command (execution): `vars.var.add` runs its handler unchanged.
impl OpRun for VarAddRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<Value, crate::OpError> {
        respond(super::var_add(cx, *self))
    }
}

/// Pattern: Command (metadata): `vars.var.rename`.
impl OpMeta for VarRenameRequest {
    const NAME: &'static str = "vars.var.rename";
    const CLASS: OpClass = OpClass::VaultWrite;
}

/// Pattern: Command (execution): `vars.var.rename` runs its handler unchanged.
impl OpRun for VarRenameRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<Value, crate::OpError> {
        respond(super::var_rename(cx, *self))
    }
}

/// Pattern: Command (metadata): `vars.var.set`.
impl OpMeta for VarSetRequest {
    const NAME: &'static str = "vars.var.set";
    const CLASS: OpClass = OpClass::VaultWrite;
}

/// Pattern: Command (execution): `vars.var.set` runs its handler unchanged.
impl OpRun for VarSetRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<Value, crate::OpError> {
        respond(super::var_set(cx, *self))
    }
}

/// Pattern: Command (metadata): `vars.var.delete`.
impl OpMeta for VarDeleteRequest {
    const NAME: &'static str = "vars.var.delete";
    const CLASS: OpClass = OpClass::VaultWrite;
}

/// Pattern: Command (execution): `vars.var.delete` runs its handler unchanged.
impl OpRun for VarDeleteRequest {
    fn execute(self: Box<Self>, cx: &ExecutionContext<'_>) -> Result<Value, crate::OpError> {
        respond(super::var_delete(cx, *self))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, from_value, json};

    fn rejects<T: serde::de::DeserializeOwned>(mut v: Value) {
        v["bogus"] = json!(1);
        assert!(from_value::<T>(v).is_err());
    }

    #[test]
    fn every_request_rejects_an_unknown_field() {
        let p = json!({"path": "Variables/a.md", "expectedHash": "h"});
        let with = |extra: Value| {
            let mut v = p.clone();
            for (k, x) in extra.as_object().unwrap() {
                v[k] = x.clone();
            }
            v
        };
        let s = json!({"index": 0, "heading": "A"});
        rejects::<NewFileRequest>(json!({"title": "T"}));
        rejects::<TagsRequest>(with(json!({"tags": []})));
        rejects::<SubsetAddRequest>(with(json!({"heading": "A"})));
        rejects::<SubsetRenameRequest>(with(json!({"subset": s, "heading": "B"})));
        rejects::<SubsetDescribeRequest>(with(json!({"subset": s, "description": ""})));
        rejects::<SubsetDeleteRequest>(with(json!({"subset": s})));
        rejects::<VarAddRequest>(with(json!({"name": "VK-a"})));
        rejects::<VarRenameRequest>(with(json!({"name": "VK-a", "newName": "VK-b"})));
        rejects::<VarSetRequest>(with(json!({"name": "VK-a", "value": "x"})));
        rejects::<VarDeleteRequest>(with(json!({"name": "VK-a"})));
    }

    #[test]
    fn var_add_value_defaults_empty() {
        let r: VarAddRequest =
            from_value(json!({"path": "p", "expectedHash": "h", "name": "VK-a"})).unwrap();
        assert_eq!(r.value, VksValue::Str(String::new()));
    }

    #[test]
    fn var_set_value_is_required() {
        let r =
            from_value::<VarSetRequest>(json!({"path": "p", "expectedHash": "h", "name": "VK-a"}));
        assert!(r.is_err());
    }

    #[test]
    fn subset_ref_rejects_unknown_field() {
        let r = from_value::<SubsetRef>(json!({"index": 0, "heading": "A", "x": 1}));
        assert!(r.is_err());
    }

    #[test]
    fn value_rejects_number() {
        let r = from_value::<VarSetRequest>(
            json!({"path": "p", "expectedHash": "h", "name": "VK-a", "value": 1}),
        );
        assert!(r.is_err());
    }
}
