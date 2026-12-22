//! Contract suites (W4a): one reusable suite per port, run against every implementation (`Fs…`
//! and `MemoryArtifactStore`), so they all honour one contract. Shipped behind `test-fakes`.

pub mod config;
pub mod provisioner;
pub mod store;
pub mod walk;
