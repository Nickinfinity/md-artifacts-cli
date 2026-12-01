//! The in-memory test fakes of every storage port (T4.3), passing the same contract suites as
//! the `Fs…` adapters. Pure: no filesystem, no clock.

mod config;
mod store;
#[cfg(test)]
mod tests;
mod walk;

pub use config::MemoryConfigStore;
pub use store::MemoryArtifactStore;
pub use walk::MemoryVaultWalk;
