//! The `vks` emitter (spec §9.5, D-7): YAML only, never the legacy `KEY=value` body (D-8), plus
//! [`check_vars`], the model-side semantic checks (§9.1 key grammar, §9.7 limits, C0) a client's
//! values pass before anything is emitted (W-10).

use std::collections::HashSet;

use super::visit::{LimitVisitor, VarValueVisitor, accept};
use super::yaml::{check_key, is_dash, line_construct};
use super::{MAX_MAP_KEYS, VksList, VksRecord, limit_error};
use crate::error::{EmitReason, Limit, Unrepresentable, VKS_DUPLICATE_KEY, VarsError};
use crate::model::ParsedVar;
use crate::parse::text::js_trim;

/// How one string is written; chosen by [`form`], the only place the §9.5 rules live.
enum Form {
    Empty,
    Plain,
    Single,
    Double,
    Block,
}

/// §9.5, first rule that applies. `item`: a list item, where a block scalar does not exist.
fn form(s: &str, item: bool) -> Result<Form, EmitReason> {
    if crate::payload::read::fence::fence_len(s) > 3 {
        return Err(EmitReason::Backticks);
    }
    if s.ends_with("\n\n") {
        return Err(EmitReason::TrailingNewlines);
    }
    if s.is_empty() {
        return Ok(Form::Empty);
    }
    if s.contains('\n') {
        // The reader turns a whitespace-only line into "" and an all-newline string into an empty
        // block, so those go double-quoted, where every character survives.
        let blockable = !item
            && s.chars().any(|c| c != '\n')
            && s.split('\n')
                .all(|l| l.is_empty() || !js_trim(l).is_empty());
        return Ok(if blockable { Form::Block } else { Form::Double });
    }
    Ok(if fits_plain(s, item) && !special(s) {
        Form::Plain
    } else {
        Form::Single
    })
}

/// What `yaml::scalar` accepts and returns unchanged (plus the item checks for a list item).
fn fits_plain(s: &str, item: bool) -> bool {
    let bad_start = s.starts_with(['\'', '"', '#', ']', '}', '%', '@', '`', ',', '?'])
        || s.starts_with("- ")
        || s == "[]"
        || line_construct(s).is_some();
    let bad_edge = s.starts_with([' ', '\t']) || s.ends_with([' ', '\t']);
    let bad_inside = s.contains(": ") || s.contains(" #") || s.ends_with(':');
    let bad_item = item && (is_dash(s) || s.starts_with('#'));
    !(bad_start || bad_edge || bad_inside || bad_item)
}

/// YAML words and numerals a YAML reader would not take for a string; quoted to keep the file portable.
fn special(s: &str) -> bool {
    ["true", "false", "yes", "no", "on", "off", "null", "~"]
        .iter()
        .any(|w| s.eq_ignore_ascii_case(w))
        || s.parse::<f64>().is_ok()
}

fn single(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

fn double(s: &str) -> String {
    let mut out = String::from('"');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Writes the §9.5 YAML text of a value tree. Pattern: Visitor (emit). `cols` holds the column of
/// the children of each open container; `skip` rides the first field of a compact list record on
/// its dash line. Recursion depth is bounded by the value's own depth, which [`check_vars`] limits
/// and serde bounds on the wire.
///
/// # Examples
///
/// ```
/// // `emit_body` is the public entry; this visitor is crate-private.
/// let v = mda_core::model::ParsedVar::text("VK-a", "x");
/// assert_eq!(mda_core::vks::emit_body(&[v]).unwrap(), "VK-a: x\n");
/// ```
#[derive(Default)]
pub(super) struct EmitVisitor {
    pub(super) out: String,
    cols: Vec<usize>,
    skip: bool,
}

impl EmitVisitor {
    fn col(&self) -> usize {
        self.cols.last().copied().unwrap_or(0)
    }

    /// The indent of a key line; none for the first field of a compact record (its dash line has it).
    fn key_pad(&mut self, n: usize) -> String {
        if std::mem::take(&mut self.skip) {
            String::new()
        } else {
            " ".repeat(n)
        }
    }
}

impl<'v> VarValueVisitor<'v> for EmitVisitor {
    type Error = EmitReason;

    fn scalar(
        &mut self,
        key: Option<&'v str>,
        s: &'v str,
        _depth: usize,
    ) -> Result<(), EmitReason> {
        let n = self.col();
        let Some(key) = key else {
            let text = match form(s, true)? {
                Form::Empty => "''".to_owned(),
                Form::Plain => s.to_owned(),
                Form::Single => single(s),
                Form::Double | Form::Block => double(s),
            };
            self.out.push_str(&format!("{}- {text}\n", " ".repeat(n)));
            return Ok(());
        };
        let pad = self.key_pad(n);
        let out = &mut self.out;
        match form(s, false)? {
            Form::Empty => out.push_str(&format!("{pad}{key}:\n")),
            Form::Plain => out.push_str(&format!("{pad}{key}: {s}\n")),
            Form::Single => out.push_str(&format!("{pad}{key}: {}\n", single(s))),
            Form::Double => out.push_str(&format!("{pad}{key}: {}\n", double(s))),
            Form::Block => {
                let keep = s.ends_with('\n');
                out.push_str(&format!("{pad}{key}: {}\n", if keep { "|" } else { "|-" }));
                let text = s.strip_suffix('\n').unwrap_or(s);
                for l in text.split('\n') {
                    if !l.is_empty() {
                        out.push_str(&format!("{}  {l}", " ".repeat(n)));
                    }
                    out.push('\n');
                }
            }
        }
        Ok(())
    }

    fn enter_list(
        &mut self,
        key: &'v str,
        l: &'v VksList,
        _depth: usize,
    ) -> Result<(), EmitReason> {
        let n = self.col();
        let pad = self.key_pad(n);
        let empty = match l {
            VksList::Strings(v) => v.is_empty(),
            VksList::Records(v) => v.is_empty(),
        };
        let tail = if empty { " []" } else { "" };
        self.out.push_str(&format!("{pad}{key}:{tail}\n"));
        self.cols.push(n + 2);
        Ok(())
    }

    fn enter_record(
        &mut self,
        key: Option<&'v str>,
        r: &'v VksRecord,
        _depth: usize,
    ) -> Result<(), EmitReason> {
        if r.0.is_empty() {
            return Err(EmitReason::EmptyRecord);
        }
        let n = self.col();
        match key {
            Some(key) => {
                let pad = self.key_pad(n);
                self.out.push_str(&format!("{pad}{key}:\n"));
            }
            None => {
                self.out.push_str(&format!("{}- ", " ".repeat(n)));
                self.skip = true;
            }
        }
        self.cols.push(n + 2);
        Ok(())
    }

    fn leave(&mut self) -> Result<(), EmitReason> {
        self.cols.pop();
        Ok(())
    }
}

/// Emit a ```` ```yaml VKs ```` fence body (without the fences): one entry per var, key order kept,
/// every line ending `\n`. Call [`check_vars`] first (the serializer does): this assumes valid
/// keys and in-limit values.
///
/// # Examples
///
/// ```
/// use mda_core::{model::ParsedVar, vks::emit_body};
/// assert_eq!(emit_body(&[ParsedVar::text("VK-a", "x")]).unwrap(), "VK-a: x\n");
/// ```
pub fn emit_body(vars: &[ParsedVar]) -> Result<String, Unrepresentable> {
    let mut vis = EmitVisitor::default();
    for v in vars {
        accept(&v.name, &v.value, 1, &mut vis).map_err(|reason| Unrepresentable {
            var: v.name.clone(),
            reason,
        })?;
    }
    Ok(vis.out)
}

/// Check a model's vars before emission: top-level count, key grammar, duplicates, §9.7 limits
/// (each before the descent it bounds), control characters. Errors carry `line = 0` and `var`.
///
/// # Examples
///
/// ```
/// use mda_core::{model::ParsedVar, vks::check_vars};
/// assert!(check_vars(&[ParsedVar::text("VK-a", "x")]).is_ok());
/// assert!(check_vars(&[ParsedVar::text("a.b", "x")]).is_err());
/// ```
pub fn check_vars(vars: &[ParsedVar]) -> Result<(), VarsError> {
    if let Some(over) = vars.get(MAX_MAP_KEYS) {
        return Err(limit_error(Limit::MapKeys, MAX_MAP_KEYS, 0).with("var", &over.name));
    }
    let mut vis = LimitVisitor::default();
    let mut seen = HashSet::new();
    for v in vars {
        let at = |e: VarsError| e.with("var", &v.name);
        check_key(&v.name, true, 0).map_err(at)?;
        if !seen.insert(v.name.as_str()) {
            return Err(at(VarsError::new(VKS_DUPLICATE_KEY, 0).with("key", &v.name)));
        }
        accept(&v.name, &v.value, 1, &mut vis).map_err(at)?;
    }
    Ok(())
}
