//! Applicability specifications and their combinators (D-166).

use super::{LoadRefusal, Subject};
use crate::registry::{ArtifactType, type_for_dir};

/// Whether a rule applies to a subject.
///
/// Pattern: Specification.
///
/// # Examples
///
/// ```
/// use mda_core::validate::{HasParsed, ValidationSpec};
/// fn takes(_: &dyn ValidationSpec) {}
/// takes(&HasParsed);
/// ```
pub trait ValidationSpec {
    /// True when the subject satisfies the specification.
    fn is_satisfied_by(&self, s: &Subject<'_>) -> bool;
}

/// Both specs hold.
///
/// Pattern: Composite (Specification `and`).
///
/// # Examples
///
/// ```
/// use mda_core::validate::{AndSpec, HasParsed, IsLeetCode};
/// let _ = AndSpec(HasParsed, IsLeetCode);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct AndSpec<A, B>(pub A, pub B);

/// Either spec holds.
///
/// Pattern: Composite (Specification `or`).
///
/// # Examples
///
/// ```
/// use mda_core::validate::{HasParsed, IsLeetCode, OrSpec};
/// let _ = OrSpec(HasParsed, IsLeetCode);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct OrSpec<A, B>(pub A, pub B);

/// The spec does not hold.
///
/// Pattern: Composite (Specification `not`).
///
/// # Examples
///
/// ```
/// use mda_core::validate::{IsLeetCode, NotSpec};
/// let _ = NotSpec(IsLeetCode);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct NotSpec<A>(pub A);

/// The subject's parsed type is this one.
///
/// Pattern: Specification (leaf).
///
/// # Examples
///
/// ```
/// use mda_core::{registry::ArtifactType, validate::IsKind};
/// let _ = IsKind(ArtifactType::Variables);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct IsKind(pub ArtifactType);

/// The subject lies in the LeetCode folder: the virtual path's first segment, not the parsed type.
///
/// Pattern: Specification (leaf).
///
/// # Examples
///
/// ```
/// let _ = mda_core::validate::IsLeetCode;
/// ```
#[derive(Debug, Clone, Copy)]
pub struct IsLeetCode;

/// The subject carries a parse.
///
/// Pattern: Specification (leaf).
///
/// # Examples
///
/// ```
/// let _ = mda_core::validate::HasParsed;
/// ```
#[derive(Debug, Clone, Copy)]
pub struct HasParsed;

/// The note earns a load refusal (`LoadRefusal::first`): the one finding a refused file reports.
///
/// Pattern: Specification (leaf).
///
/// # Examples
///
/// ```
/// let _ = mda_core::validate::IsRefused;
/// ```
#[derive(Debug, Clone, Copy)]
pub struct IsRefused;

impl ValidationSpec for IsRefused {
    fn is_satisfied_by(&self, s: &Subject<'_>) -> bool {
        s.parsed
            .is_some_and(|a| LoadRefusal::new().first(s.content, a).is_some())
    }
}

impl<A: ValidationSpec, B: ValidationSpec> ValidationSpec for AndSpec<A, B> {
    fn is_satisfied_by(&self, s: &Subject<'_>) -> bool {
        self.0.is_satisfied_by(s) && self.1.is_satisfied_by(s)
    }
}

impl<A: ValidationSpec, B: ValidationSpec> ValidationSpec for OrSpec<A, B> {
    fn is_satisfied_by(&self, s: &Subject<'_>) -> bool {
        self.0.is_satisfied_by(s) || self.1.is_satisfied_by(s)
    }
}

impl<A: ValidationSpec> ValidationSpec for NotSpec<A> {
    fn is_satisfied_by(&self, s: &Subject<'_>) -> bool {
        !self.0.is_satisfied_by(s)
    }
}

impl ValidationSpec for IsKind {
    fn is_satisfied_by(&self, s: &Subject<'_>) -> bool {
        s.parsed
            .is_some_and(|a| a.frontmatter.artifact_type == self.0)
    }
}

impl ValidationSpec for IsLeetCode {
    fn is_satisfied_by(&self, s: &Subject<'_>) -> bool {
        s.path.split('/').next().and_then(type_for_dir) == Some(ArtifactType::LeetCode)
    }
}

impl ValidationSpec for HasParsed {
    fn is_satisfied_by(&self, s: &Subject<'_>) -> bool {
        s.parsed.is_some()
    }
}

/// The combinators every spec gets: `a.and(b)`, `a.or(b)`, `a.not()`.
///
/// Pattern: Specification (combinators; blanket extension trait).
///
/// # Examples
///
/// ```
/// use mda_core::validate::{HasParsed, IsLeetCode, SpecExt};
/// let _ = HasParsed.and(IsLeetCode.not());
/// ```
pub trait SpecExt: ValidationSpec + Sized {
    /// Both hold.
    fn and<B: ValidationSpec>(self, b: B) -> AndSpec<Self, B> {
        AndSpec(self, b)
    }
    /// Either holds.
    fn or<B: ValidationSpec>(self, b: B) -> OrSpec<Self, B> {
        OrSpec(self, b)
    }
    /// It does not hold.
    fn not(self) -> NotSpec<Self> {
        NotSpec(self)
    }
}

impl<T: ValidationSpec> SpecExt for T {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::DocumentParser;

    struct Const(bool);
    impl ValidationSpec for Const {
        fn is_satisfied_by(&self, _: &Subject<'_>) -> bool {
            self.0
        }
    }

    fn bare(path: &str) -> Subject<'_> {
        Subject {
            path,
            content: "",
            parsed: None,
        }
    }

    #[test]
    fn combinators_truth_table() {
        let s = bare("Snippets/a.md");
        for (a, b) in [(false, false), (false, true), (true, false), (true, true)] {
            assert_eq!(AndSpec(Const(a), Const(b)).is_satisfied_by(&s), a && b);
            assert_eq!(OrSpec(Const(a), Const(b)).is_satisfied_by(&s), a || b);
            assert_eq!(Const(a).and(Const(b)).is_satisfied_by(&s), a && b);
        }
        assert!(NotSpec(Const(false)).is_satisfied_by(&s));
        assert!(!Const(true).not().is_satisfied_by(&s));
    }

    #[test]
    fn leetcode_is_path_not_parse() {
        assert!(IsLeetCode.is_satisfied_by(&bare("LeetCode/x.md")));
        let note = "---\nMDArtifact_Type: LeetCode\n---\n# x\n";
        let a = DocumentParser::new().parse(note, "Snippets/x.md");
        let s = Subject {
            path: "Snippets/x.md",
            content: note,
            parsed: Some(&a),
        };
        assert!(!IsLeetCode.is_satisfied_by(&s));
        assert!(HasParsed.is_satisfied_by(&s));
        assert!(!HasParsed.is_satisfied_by(&bare("Snippets/x.md")));
        assert!(!IsKind(ArtifactType::Snippet).is_satisfied_by(&bare("Snippets/x.md")));
        assert!(IsKind(a.frontmatter.artifact_type).is_satisfied_by(&s));
    }

    #[test]
    fn refused_is_the_first_load_refusal() {
        let run = |note: &str| {
            let a = DocumentParser::new().parse(note, "Snippets/x.md");
            IsRefused.is_satisfied_by(&Subject {
                path: "Snippets/x.md",
                content: note,
                parsed: Some(&a),
            })
        };
        assert!(run("---\nMDArtifact_Type: Snippet\n---\n# x\n"));
        assert!(!run(
            "---\nMDArtifact_Type: Snippet\n---\n# x\n\n```bash\nls\n```\n"
        ));
        assert!(!IsRefused.is_satisfied_by(&bare("Snippets/x.md")));
    }
}
