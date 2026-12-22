//! Joining a rendered Command into one line (spec §4.3, ER-7): the techniques, the line scanner that
//! refuses what it cannot join safely, and the multi-line value check. Never guesses: a line the
//! scanner cannot prove joinable is refused with a reason.

use crate::error::LimitExceeded;
use crate::model::ParsedVar;
use crate::parse::text::{js_lines, js_trim};

mod and;
mod cmd;
mod continuation;
mod pwsh;
mod scanner;
mod seq;

pub use and::AndJoin;
pub use cmd::CmdJoin;
pub use continuation::ContinuationJoin;
pub use pwsh::PwshJoin;
pub use scanner::JoinRefusalScanner;
pub use seq::SeqJoin;

use super::Values;
use super::budget::Budget;

/// How lines are joined: `and` ` && `, `seq` ` ; `, `continuation` ` \` + LF, `pwsh` ` ; `, `cmd` ` & `.
///
/// # Examples
///
/// ```
/// use mda_core::render::JoinTechnique;
/// let t: JoinTechnique = serde_json::from_str(r#""continuation""#).unwrap();
/// assert_eq!(t, JoinTechnique::Continuation);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JoinTechnique {
    And,
    Seq,
    Continuation,
    Pwsh,
    Cmd,
}

impl JoinTechnique {
    /// The shared strategy of this technique.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_core::render::JoinTechnique;
    /// assert_eq!(JoinTechnique::And.strategy().separator(), " && ");
    /// ```
    pub fn strategy(self) -> &'static dyn JoinStrategy {
        match self {
            Self::And => &and::AND,
            Self::Seq => &seq::SEQ,
            Self::Continuation => &continuation::CONTINUATION,
            Self::Pwsh => &pwsh::PWSH,
            Self::Cmd => &cmd::CMD,
        }
    }
}

/// One way of joining lines. Pattern: Strategy (technique); the five structs are Flyweights.
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_core::render::JoinStrategy) {}
/// ```
pub trait JoinStrategy: Sync {
    /// The wire technique this strategy implements.
    fn technique(&self) -> JoinTechnique;

    /// The text placed between two joined lines.
    fn separator(&self) -> &'static str;

    /// Join the non-blank lines of `output`, refusing what the scanner cannot prove joinable.
    fn join(&self, output: &str) -> Result<String, JoinError> {
        let (sep, scanner) = (self.separator(), JoinRefusalScanner::new());
        let mut buf = Budget::default();
        let mut first = true;
        for (i, raw) in js_lines(output).enumerate() {
            let line = js_trim(raw);
            if line.is_empty() {
                continue;
            }
            if let Some(reason) = scanner.line(line) {
                return Err(JoinError::Unjoinable(Unjoinable {
                    line: i + 1,
                    reason,
                    name: None,
                }));
            }
            if !first {
                buf.push(sep).map_err(JoinError::Limit)?;
            }
            buf.push(line).map_err(JoinError::Limit)?;
            first = false;
        }
        Ok(buf.out)
    }
}

/// Why a line cannot be joined (the `reason` param of `render.unjoinable`).
///
/// # Examples
///
/// ```
/// use mda_core::render::UnjoinReason;
/// assert_eq!(UnjoinReason::TrailingOperator.as_str(), "trailing_operator");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnjoinReason {
    Heredoc,
    OpenQuote,
    Comment,
    TrailingOperator,
    BlockKeyword,
    MultilineValue,
}

impl UnjoinReason {
    /// The protocol spelling (snake_case).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Heredoc => "heredoc",
            Self::OpenQuote => "open_quote",
            Self::Comment => "comment",
            Self::TrailingOperator => "trailing_operator",
            Self::BlockKeyword => "block_keyword",
            Self::MultilineValue => "multiline_value",
        }
    }
}

/// A refused join: the 1-based rendered-output line (`0` for a multi-line value), the reason, and
/// the variable for `MultilineValue`.
///
/// Pattern: Value Object (error).
///
/// # Examples
///
/// ```
/// use mda_core::render::{UnjoinReason, Unjoinable};
/// let u = Unjoinable { line: 2, reason: UnjoinReason::Comment, name: None };
/// assert_eq!(u.reason.as_str(), "comment");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unjoinable {
    pub line: usize,
    pub reason: UnjoinReason,
    pub name: Option<String>,
}

/// Why [`join_lines`] produced nothing.
///
/// # Examples
///
/// ```
/// use mda_core::render::{JoinError, UnjoinReason, Unjoinable};
/// let e = JoinError::Unjoinable(Unjoinable { line: 1, reason: UnjoinReason::Heredoc, name: None });
/// assert!(matches!(e, JoinError::Unjoinable(_)));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JoinError {
    Unjoinable(Unjoinable),
    Limit(LimitExceeded),
}

/// Join the non-blank, trimmed lines of a rendered `output` with technique `t`, refusing any line
/// the scanner cannot prove joinable.
///
/// # Examples
///
/// ```
/// use mda_core::render::{JoinTechnique, join_lines};
/// assert_eq!(join_lines("a\n\n b \nc", JoinTechnique::And).unwrap(), "a && b && c");
/// ```
pub fn join_lines(output: &str, t: JoinTechnique) -> Result<String, JoinError> {
    t.strategy().join(output)
}

/// Refuse, before rendering, a used variable whose effective value holds a line feed anywhere
/// (`MultilineValue`, line `0`): joining it would silently make two commands.
///
/// # Examples
///
/// ```
/// use mda_core::model::ParsedVar;
/// use mda_core::render::{Values, check_join_values};
/// let vars = [ParsedVar::text("VK-a", "x\ny")];
/// assert!(check_join_values("echo <VK-b>", &vars, &Values::new()).is_ok());
/// assert!(check_join_values("echo <VK-a>", &vars, &Values::new()).is_err());
/// ```
pub fn check_join_values(
    code: &str,
    vars: &[ParsedVar],
    values: &Values,
) -> Result<(), Unjoinable> {
    JoinRefusalScanner::new().values(code, vars, values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_technique_maps_to_its_struct() {
        for (t, sep) in [
            (JoinTechnique::And, " && "),
            (JoinTechnique::Seq, " ; "),
            (JoinTechnique::Continuation, " \\\n"),
            (JoinTechnique::Pwsh, " ; "),
            (JoinTechnique::Cmd, " & "),
        ] {
            let s = t.strategy();
            assert_eq!((s.technique(), s.separator()), (t, sep));
        }
    }
}
