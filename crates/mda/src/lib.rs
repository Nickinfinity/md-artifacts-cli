//! The `mda` front-ends: the command line ([`cli`]), the JSON-RPC server ([`serve`]) and the one
//! logger ([`debug`]). Every operation runs through one client stack,
//! `LoggingClient(InProcessClient)`; this crate only parses, frames and prints.

pub mod cli;
pub mod debug;
pub mod engine;
pub mod serve;
