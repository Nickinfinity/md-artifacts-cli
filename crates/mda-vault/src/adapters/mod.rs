//! The `Fs…` adapters (W4a): the storage ports of `mda_core::ports` implemented on the real
//! filesystem. Security is a collaborator **inside** each adapter (`Containment`, `ByteLimits`,
//! `HashGuard`), never a decorator a wiring mistake could drop (§2.1 rule 5).

pub mod config;
pub mod containment;
pub mod hash_guard;
pub mod limits;
pub mod provisioner;
pub mod store;
pub mod vault_check;
pub mod walk;
pub mod writer;

pub use config::FsConfigStore;
pub use containment::Containment;
pub use hash_guard::HashGuard;
pub use limits::ByteLimits;
pub use provisioner::FsPathProvisioner;
pub use store::FsArtifactStore;
pub use vault_check::VaultCheck;
pub use walk::FsVaultWalk;
pub use writer::FsFileWriter;
