//! The type move (W8): `types.move.apply` as a plan plus a command over reversible steps.

mod command;
mod plan;
mod planned;

pub use command::TypeMoveCommand;
pub use plan::MovePlan;
pub use planned::TypeMove;
