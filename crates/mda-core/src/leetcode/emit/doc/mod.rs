//! Canonical frontmatter and prose items (W7 T7.2). Frontmatter is `SkeletonBuilder`'s form (Q-73).
//!
//! Each item is `\n`-terminated with no leading blank line; the assembler separates items. Every
//! emitter is checked against the engine's own parser (`probe`): text that does not parse back to the
//! model value is refused, never sanitised, so no per-rule scanner can drift from the reader.

use crate::error::NotSerializableReason as Why;
use crate::leetcode::{
    Example, ExerciseSetup, LeetCodeExercise, LeetCodeSolution, LeetCodeStatus, SkeletonBuilder,
    SkeletonInput, insert_solved_meta, parse, validate_scalar, validate_tag,
};
use crate::names;

/// Wrong-reason picker for code-bearing items: a ``` run anywhere closes the fence early.
fn fence_or(text: &str) -> Why {
    if text.contains("```") {
        Why::Fence
    } else {
        Why::Other
    }
}

/// `Ok(text)` when `holds(parse(wrapped))`, else `Err(why)`.
fn probe(
    text: String,
    wrapped: &str,
    why: Why,
    holds: impl Fn(&LeetCodeExercise) -> bool,
) -> Result<String, Why> {
    if holds(&parse(wrapped)) {
        Ok(text)
    } else {
        Err(why)
    }
}

/// The canonical frontmatter (`---` ... `---\n`), spec §2 order, `SkeletonBuilder`'s form (Q-73): the
/// block is cut from `SkeletonBuilder`'s own output, so there is one order authority; only the status is
/// patched (the skeleton always writes `unsolved`). The title is not here (it is the H1, [`title`]).
/// `algorithm` goes raw through `single_line`; a value the parser would read back differently
/// (double spaces, empty, a control char, a bad tag) is refused.
///
/// # Examples
///
/// ```
/// use mda_core::leetcode::{LeetCodeExercise, emit::frontmatter};
/// let x = LeetCodeExercise { title: "Two Sum".into(), ..Default::default() };
/// assert!(frontmatter(&x).unwrap().starts_with("---\nMDArtifact_Type: LeetCode\n"));
/// let bad = LeetCodeExercise { algorithm: Some(" ".into()), ..Default::default() };
/// assert!(frontmatter(&bad).is_err());
/// ```
pub fn frontmatter(x: &LeetCodeExercise) -> Result<String, Why> {
    let bad = |_| Why::Frontmatter;
    x.algorithm
        .as_deref()
        .map_or(Ok(()), validate_scalar)
        .map_err(bad)?;
    x.tags
        .iter()
        .try_for_each(|t| validate_tag(t))
        .map_err(bad)?;
    let sk = SkeletonBuilder::new(SkeletonInput {
        title: "T".into(),
        leetcode_type: x.leetcode_type,
        difficulty: x.difficulty,
        algorithm: x.algorithm.clone(),
        tags: x.tags.clone(),
    })
    .build();
    let end = sk.find("\n---\n").map_or(0, |i| i + "\n---\n".len());
    let status = match x.status {
        LeetCodeStatus::Unsolved => "unsolved",
        LeetCodeStatus::Attempted => "attempted",
        LeetCodeStatus::Solved => "solved",
    };
    let key = names::KEY_STATUS;
    let fm = sk.get(..end).ok_or(Why::Frontmatter)?.replacen(
        &format!("\n{key}: unsolved\n"),
        &format!("\n{key}: {status}\n"),
        1,
    );
    probe(fm.clone(), &fm, Why::Frontmatter, |p| {
        (
            p.leetcode_type,
            p.difficulty,
            p.status,
            &p.algorithm,
            &p.tags,
        ) == (
            x.leetcode_type,
            x.difficulty,
            x.status,
            &x.algorithm,
            &x.tags,
        )
    })
}

/// The H1 under the frontmatter: `# <title>\n`. Refused when it would not read back identical (empty,
/// a control char, a line terminator).
///
/// # Examples
///
/// ```
/// use mda_core::leetcode::{LeetCodeExercise, emit::title};
/// let x = LeetCodeExercise { title: "Two Sum".into(), ..Default::default() };
/// assert_eq!(title(&x).unwrap(), "# Two Sum\n");
/// assert!(title(&LeetCodeExercise::default()).is_err());
/// ```
pub fn title(x: &LeetCodeExercise) -> Result<String, Why> {
    let text = format!("# {}\n", x.title);
    if !crate::document::head::title_ok(&x.title) {
        return Err(Why::Frontmatter);
    }
    probe(
        text.clone(),
        &format!("{HEAD}{text}"),
        Why::Frontmatter,
        |p| p.title == x.title && !x.title.is_empty(),
    )
}

/// A closed, empty frontmatter: what the probes put in front of the text they check.
const HEAD: &str = "---\n\n---\n";
/// The probes' title line (the statement and sections need an H1 above them to be read in place).
const HEAD_H1: &str = "---\n\n---\n# T\n";

/// The statement prose right under the H1 (`""` when empty). Refused when it would not read back
/// identical: surrounding whitespace, a heading line outside a fence, an unclosed fence, a config fence.
///
/// # Examples
///
/// ```
/// use mda_core::leetcode::{LeetCodeExercise, emit::description};
/// let x = LeetCodeExercise { description: "Given nums.".into(), ..Default::default() };
/// assert_eq!(description(&x).unwrap(), "Given nums.\n");
/// let h = LeetCodeExercise { description: "a\n# H".into(), ..Default::default() };
/// assert!(description(&h).is_err());
/// ```
pub fn description(x: &LeetCodeExercise) -> Result<String, Why> {
    let d = &x.description;
    let text = if d.is_empty() {
        String::new()
    } else {
        format!("{d}\n")
    };
    // The trailing `## Examples` makes an unclosed fence swallow it, so the mismatch shows.
    let wrapped = format!("{HEAD_H1}{text}\n## Examples\n");
    probe(text, &wrapped, Why::Other, |p| &p.description == d)
}

/// The `## Rules` section: `## Rules\n\n<text>\n`, kept byte for byte (`### Markup contract` and
/// any other `###` child stay inside). Refused when it would not read back identical: surrounding
/// white space, a `##` heading outside a fence, an unclosed fence.
///
/// # Examples
///
/// ```
/// use mda_core::leetcode::{LeetCodeExercise, emit::rules};
/// let x = LeetCodeExercise { rules: Some("- one".into()), ..Default::default() };
/// assert_eq!(rules(&x).unwrap().unwrap(), "## Rules\n\n- one\n");
/// assert_eq!(rules(&LeetCodeExercise::default()).unwrap(), None);
/// let bad = LeetCodeExercise { rules: Some("a\n## Tests".into()), ..Default::default() };
/// assert!(rules(&bad).is_err());
/// ```
pub fn rules(x: &LeetCodeExercise) -> Result<Option<String>, Why> {
    let Some(r) = &x.rules else { return Ok(None) };
    let text = if r.is_empty() {
        "## Rules\n".to_owned()
    } else {
        format!("## Rules\n\n{r}\n")
    };
    let wrapped = format!("{HEAD_H1}\n{text}\n## Examples\n");
    probe(text, &wrapped, Why::Other, |p| p.rules.as_ref() == Some(r)).map(Some)
}

/// One ```` ```example ```` fence. Refused when a value is empty, multi-line, padded, holds a ``` run
/// or U+2028/U+2029 (the reader takes one trimmed line per key).
///
/// # Examples
///
/// ```
/// use mda_core::leetcode::Example;
/// let e = Example { input: "x = 1".into(), output: "1".into() };
/// assert_eq!(mda_core::leetcode::emit::example(&e).unwrap(), "```example\ninput: x = 1\noutput: 1\n```\n");
/// ```
pub fn example(e: &Example) -> Result<String, Why> {
    let text = format!(
        "```example\ninput: {}\noutput: {}\n```\n",
        e.input, e.output
    );
    let wrapped = format!("{HEAD_H1}\n## Examples\n\n{text}");
    probe(
        text,
        &wrapped,
        fence_or(&format!("{}{}", e.input, e.output)),
        |p| p.examples.len() == 1 && p.examples.first() == Some(e),
    )
}

/// A language fence under a heading: `### <lang>\n` + optional `#### label` + the fence.
fn lang_item(lang: &str, label: Option<&str>, code: &str) -> String {
    let label = label.map(|l| format!("#### {l}\n")).unwrap_or_default();
    format!("### {lang}\n{label}```{lang}\n{code}\n```\n")
}

/// One `## Setup` language item (`### <Lang>` + its fence). Refused when the language is not a
/// lowercase fence id, or the code holds a ``` run or ends in whitespace (the reader trims it).
///
/// # Examples
///
/// ```
/// use mda_core::leetcode::ExerciseSetup;
/// let s = ExerciseSetup { language: "python".into(), code: "pass".into() };
/// assert_eq!(mda_core::leetcode::emit::setup(&s).unwrap(), "### python\n```python\npass\n```\n");
/// ```
pub fn setup(s: &ExerciseSetup) -> Result<String, Why> {
    let text = lang_item(&s.language, None, &s.code);
    let wrapped = format!("{HEAD_H1}\n## Setup\n\n{text}");
    probe(text, &wrapped, fence_or(&s.code), |p| {
        p.setups.len() == 1 && p.setups.first() == Some(s)
    })
}

/// One `## Solutions` item (heading, optional `#### label`, meta comment, fence). The meta comment is
/// never hand-written: `insert_solved_meta` places it. `solved_at` without `duration` (or the
/// reverse) cannot be carried by that patcher and is refused (`Meta`), as is a value that would close
/// the comment.
///
/// # Examples
///
/// ```
/// use mda_core::leetcode::LeetCodeSolution;
/// let s = LeetCodeSolution { language: "python".into(), label: None, code: "pass".into(), solved_at: None, duration: None };
/// assert_eq!(mda_core::leetcode::emit::solution(&s).unwrap(), "### python\n```python\npass\n```\n");
/// ```
pub fn solution(s: &LeetCodeSolution) -> Result<String, Why> {
    let plain = lang_item(&s.language, s.label.as_deref(), &s.code);
    let text = match (&s.solved_at, &s.duration) {
        (None, None) => plain,
        (Some(at), Some(dur)) => {
            let out = insert_solved_meta(&format!("## Solutions\n{plain}"), &s.language, at, dur)?;
            out.strip_prefix("## Solutions\n")
                .filter(|t| t.contains("<!-- meta:"))
                .ok_or(Why::Meta)?
                .to_owned()
        }
        _ => return Err(Why::Meta),
    };
    let wrapped = format!("{HEAD_H1}\n## Solutions\n\n{text}");
    probe(text, &wrapped, fence_or(&s.code), |p| {
        p.solutions.len() == 1 && p.solutions.first() == Some(s)
    })
}

#[cfg(test)]
mod tests;
