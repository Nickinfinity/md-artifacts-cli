//! The state one render runs over.

use super::super::budget::{Budget, Warnings};
use super::super::resolve::Table;
use super::super::{Rendered, TerminalSafety, Values};
use crate::error::LimitExceeded;

/// Values, defaults, the four limits and the warnings of one render, plus the cursor into the
/// template text. Pattern: Interpreter (context).
pub(in crate::render) struct RenderContext<'a, 'v> {
    pub(in crate::render) code: &'a str,
    pub(in crate::render) table: Table<'v>,
    pub(in crate::render) budget: Budget,
    pub(in crate::render) warnings: Warnings,
    /// Where the next literal text gap starts. A loop decides at run time whether its marker lines
    /// are cut out whole, so the cursor is state, not a number fixed when the tree is built.
    pub(in crate::render) pos: usize,
}

impl<'a, 'v> RenderContext<'a, 'v> {
    /// The context of one render of `code`.
    pub(in crate::render) fn new(
        code: &'a str,
        vars: &'v [crate::model::ParsedVar],
        values: &'v Values,
    ) -> Self {
        Self {
            code,
            table: Table::new(vars, code, values),
            budget: Budget::default(),
            warnings: Warnings::default(),
            pos: 0,
        }
    }

    /// The literal text of `from..to`, or `""` off a char boundary (never panics).
    pub(in crate::render) fn slice(&self, from: usize, to: usize) -> &'a str {
        self.code.get(from..to).unwrap_or("")
    }

    /// Emit the template text between the cursor and `to` (one step per non-empty gap).
    pub(in crate::render) fn gap(&mut self, to: usize) -> Result<(), LimitExceeded> {
        let gap = self.slice(self.pos, to);
        if gap.is_empty() {
            return Ok(());
        }
        self.budget.step()?;
        self.budget.push(gap)
    }

    /// The finished render.
    pub(in crate::render) fn finish(self) -> Rendered {
        let output = self.budget.out;
        Rendered {
            contains_escape: TerminalSafety::new().contains_control(&output),
            output,
            warnings: self.warnings.into_sorted(),
            joined: false,
        }
    }
}
