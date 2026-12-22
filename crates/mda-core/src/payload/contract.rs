//! The payload contract suite (W7, §4.5): every [`PayloadFormat`] must satisfy it; each format's
//! tests call [`run_all`]. Pattern: Template Method (the fixed check sequence every format runs).
#![cfg(any(test, feature = "test-fakes"))]
#![allow(clippy::panic)] // a failed contract check is a panic, like an assert in a test

use super::PayloadFormat;
use crate::document::DocumentParser;
use crate::document::{CodeTarget, PatchError};
use crate::document::{DocumentMapper, DocumentWriter};
use crate::error::Refusal;
use crate::model::ArtifactModel;
use crate::parse::fm_lines::frontmatter_end;
use crate::parse::text::js_trim_end;

const PATH: &str = "Snippets/contract.md";
const MAX: usize = 1 << 20;

/// The whole note `m` serializes to (the canonical content a format's spans are checked against).
fn note(m: &ArtifactModel) -> String {
    DocumentWriter::new()
        .write(m, MAX)
        .unwrap_or_else(|e| panic!("contract: serialize failed: {e:?}"))
}

/// Run every contract check of `f` over `cases` (canonical models).
///
/// # Examples
///
/// ```
/// mda_core::payload::contract::run_all(&mda_core::payload::SINGLE_FENCE, &[]);
/// ```
pub fn run_all(f: &dyn PayloadFormat, cases: &[ArtifactModel]) {
    for m in cases {
        round_trip(f, m);
        spans_match_read(f, &note(m));
    }
}

/// `read(write(m))` gives back `m`'s blocks and layout.
///
/// # Examples
///
/// ```no_run
/// fn _f(m: &mda_core::model::ArtifactModel) { mda_core::payload::contract::round_trip(&mda_core::payload::SINGLE_FENCE, m) }
/// ```
pub fn round_trip(f: &dyn PayloadFormat, m: &ArtifactModel) {
    let whole = note(m);
    let fm = whole.get(..frontmatter_end(&whole)).unwrap_or_default();
    let body = f
        .write(m)
        .unwrap_or_else(|e| panic!("contract: write failed: {e:?}"));
    let back = DocumentMapper.model_of(&DocumentParser::new().parse(&format!("{fm}{body}"), PATH));
    assert_eq!(back.blocks, m.blocks, "blocks differ after write + read");
    assert_eq!(back.layout, m.layout, "layout differs after write + read");
}

/// The patch span of `content` covers exactly the code `read` reports.
///
/// # Examples
///
/// ```no_run
/// mda_core::payload::contract::spans_match_read(&mda_core::payload::SINGLE_FENCE, "");
/// ```
pub fn spans_match_read(f: &dyn PayloadFormat, content: &str) {
    let parsed = DocumentParser::new().parse(content, PATH);
    // The reader sees the note without its head, as `DocumentParser` feeds it.
    let view = crate::document::head::Head::of(content, parsed.frontmatter.artifact_type)
        .payload_view(content);
    let read = f.read(
        &view,
        parsed.layout.payload,
        crate::kinds::KindRegistry::of(parsed.frontmatter.artifact_type).var_scope(),
    );
    let at =
        |r: std::ops::Range<usize>| js_trim_end(content.get(r).unwrap_or("<bad span>")).to_owned();
    if read.blocks.is_empty() {
        let span = f
            .code_span(content, &CodeTarget::Single)
            .or_else(|_| f.body_span(content, &read.code))
            .unwrap_or_else(|e| panic!("contract: no span for the code: {e:?}"));
        assert_eq!(at(span), js_trim_end(&read.code), "span != read code");
        return;
    }
    for (index, b) in read.blocks.iter().enumerate() {
        let target = CodeTarget::Block {
            index,
            heading: b.heading.clone(),
        };
        // A format that refuses code patches (variable sets) has no span to check.
        match f.code_span(content, &target) {
            Ok(span) => assert_eq!(
                at(span),
                js_trim_end(&b.code),
                "block {index}: span != read code"
            ),
            Err(PatchError::Refused(Refusal::Variables)) => {}
            Err(e) => panic!("contract: block {index}: unexpected refusal {e:?}"),
        }
    }
}

/// `f` refuses to write `m` and to patch `content` (the LeetCode format refuses the generic model).
///
/// # Examples
///
/// ```no_run
/// fn _f(m: &mda_core::model::ArtifactModel) { mda_core::payload::contract::refuses(&mda_core::payload::LEETCODE_SECTIONS, m, "") }
/// ```
pub fn refuses(f: &dyn PayloadFormat, m: &ArtifactModel, content: &str) {
    assert!(f.write(m).is_err(), "write must refuse");
    let c = f.code_span(content, &CodeTarget::Single);
    let b = f.body_span(content, "x");
    assert!(
        matches!(c, Err(PatchError::Unsupported(_)))
            && matches!(b, Err(PatchError::Unsupported(_))),
        "patch must refuse: {c:?} {b:?}"
    );
}

/// `read_exercise ∘ write_exercise` is a fixed point of the LeetCode format: the exercise written
/// from `src`'s parse parses back equal (warnings and `unimplementedKinds` stripped, as
/// `LeetCodeRoundTripGuard::check_write` does) and writes the same bytes again.
///
/// # Examples
///
/// ```no_run
/// fn _f(src: &str) { mda_core::payload::contract::leetcode_fixed_point(src) }
/// ```
pub fn leetcode_fixed_point(src: &str) {
    use super::LEETCODE_SECTIONS as F;
    let strip = |mut e: crate::leetcode::LeetCodeExercise| {
        e.warnings.clear();
        e.unimplemented_kinds.clear();
        e
    };
    let first = strip(F.read_exercise(src));
    let out = F
        .write_exercise(&first, None)
        .unwrap_or_else(|e| panic!("contract: write_exercise refused: {e:?}"));
    let second = strip(F.read_exercise(&out));
    assert_eq!(first, second, "read(write(x)) differs from read(x)");
    let again = F
        .write_exercise(&second, None)
        .unwrap_or_else(|e| panic!("contract: second write refused: {e:?}"));
    assert_eq!(out, again, "write is not a fixed point");
}
