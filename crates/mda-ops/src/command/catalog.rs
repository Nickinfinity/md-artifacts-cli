//! `OpCatalog`: the `system.ops` view of the command factory.

use serde::Serialize;

use super::OpClass;
use super::factory::CommandFactory;

/// One catalog row. Internal until the W3b format commit (D-14): `system.ops` output is unchanged.
///
/// Pattern: DTO (catalog row).
///
/// # Examples
///
/// ```
/// use mda_ops::command::{OpClass, catalog::OpInfo};
/// let r = OpInfo { name: "a", summary: "s", class: OpClass::Read };
/// assert_eq!(serde_json::to_value(r).unwrap()["class"], "read");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct OpInfo {
    /// Dotted op name.
    pub name: &'static str,
    /// One-line summary.
    pub summary: &'static str,
    /// What the op may touch.
    pub class: OpClass,
}

/// Lists the registered ops as [`OpInfo`] rows.
///
/// Pattern: Adapter (factory entries to catalog rows).
///
/// # Examples
///
/// ```
/// use mda_ops::command::{catalog::OpCatalog, factory::CommandFactory};
/// let f = CommandFactory::new(&[]);
/// assert!(OpCatalog::new(&f).list().is_empty());
/// ```
pub struct OpCatalog<'a> {
    factory: &'a CommandFactory,
}

impl<'a> OpCatalog<'a> {
    /// A catalog over `factory`.
    pub fn new(factory: &'a CommandFactory) -> Self {
        Self { factory }
    }

    /// One row per registered op, in registration order.
    pub fn list(&self) -> Vec<OpInfo> {
        self.factory
            .entries()
            .iter()
            .map(|e| OpInfo {
                name: e.name,
                summary: e.summary,
                class: e.class,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::factory::entry;
    use crate::command::{ExecutionContext, OpMeta, OpRun};

    #[derive(serde::Deserialize)]
    struct P {}
    impl OpMeta for P {
        const NAME: &'static str = "t.p";
        const CLASS: OpClass = OpClass::Config;
    }
    impl OpRun for P {
        fn execute(
            self: Box<Self>,
            _cx: &ExecutionContext<'_>,
        ) -> Result<serde_json::Value, crate::OpError> {
            Ok(serde_json::Value::Null)
        }
    }

    #[test]
    fn rows_carry_name_summary_class() {
        static F: CommandFactory = CommandFactory::new(&[entry::<P>("sum")]);
        let rows = OpCatalog::new(&F).list();
        assert_eq!(
            rows,
            [OpInfo {
                name: "t.p",
                summary: "sum",
                class: OpClass::Config
            }]
        );
    }
}
