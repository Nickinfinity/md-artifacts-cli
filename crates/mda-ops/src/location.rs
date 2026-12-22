//! THE type-location resolver (spec §15, D-1…D-5): a virtual path `<TypeDir>/<rel>` → the vault
//! and physical vault-relative path its type's location gives. Every type-scoped op resolves here.
//!
//! Order per op (D-4, D-12, D-3, D-5): read the machine file once (`config_dir == None` = no
//! locations; corrupt = `config.invalid`), pick the type's vault (explicit, validated, else the
//! session vault), refuse a clash with any other type's effective location, pin an explicit `dir`.
//! A root place has `base: None`; a walk start built from it is exactly `""`, never `"."`.

use crate::command::ExecutionContext;

use mda_core::registry::ArtifactType;

use crate::OpError;
use crate::artifact::{bad_path, segments};

pub mod resolver;
use resolver::LocationResolver;
mod set;
pub use set::{LocationSpec, LocationView};
pub(crate) use set::{check_location, persist_location, place_for};

// `Place` moved to `resolver::TypeLocation` (W4b); the alias keeps its 13 importers compiling until
// W4c moves them onto `LocationResolver`.
pub use resolver::TypeLocation as Place;

/// One virtual path resolved: its type, place, physical vault-relative path and the virtual path
/// as the client sent it (D-15).
///
/// Pattern: Value Object.
///
/// # Examples
///
/// ```
/// use mda_ops::{ArtifactType, location::{Place, Resolved}};
/// let root = mda_ops::Root::new(&std::env::temp_dir()).unwrap();
/// let r = Resolved { ty: ArtifactType::Snippet, place: Place { root, base: None },
///     rel: "a.md".into(), virt: "Snippets/a.md".into() };
/// assert_eq!(r.rel, "a.md");
/// ```
#[derive(Debug, Clone)]
pub struct Resolved {
    pub ty: ArtifactType,
    pub place: Place,
    pub rel: String,
    pub virt: String,
}

/// The place of type `t` for this op (D-4: explicit vault > session vault).
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, ArtifactType, location::resolve};
/// assert_eq!(Fixture::new(None).with(|cx| resolve(cx, ArtifactType::Snippet)).unwrap_err().code, "vault.not_selected");
/// ```
pub fn resolve(cx: &ExecutionContext<'_>, t: ArtifactType) -> Result<Place, OpError> {
    let session = cx.session.root();
    resolver(cx).place(t, session.as_ref())
}

/// The one resolver over the services' machine store and the session's config dir.
pub(crate) fn resolver<'a>(cx: &'a ExecutionContext<'_>) -> LocationResolver<'a> {
    LocationResolver::new(cx.services.machine.as_deref(), cx.session.config_dir())
}

/// Resolve the virtual path `virt` (first segment = a type dir). `rel` is the physical
/// vault-relative path; `virt` is echoed as sent (D-15). At a root location any `.`-segment is
/// refused (`.obsidian/`, `.mda/`, `.git/`).
///
/// # Examples
///
/// ```
/// use mda_ops::{testing::Fixture, location::physical};
/// assert_eq!(Fixture::new(None).with(|cx| physical(cx, "Snippets/a.md")).unwrap_err().code, "vault.not_selected");
/// ```
pub fn physical(cx: &ExecutionContext<'_>, virt: &str) -> Result<Resolved, OpError> {
    let session = cx.session.root();
    resolver(cx).physical(virt, session.as_ref())
}

/// THE virtual → physical mapping inside an already resolved `place` (one `resolve` serves many
/// paths): D-15 identity for a default layout, the configured base for a `dir`, the remaining
/// segments for a root place, which refuses any `.`-segment (D-5 a). String-level only; callers
/// still run the canonical checks before I/O.
///
/// # Examples
///
/// ```ignore
/// // crate-private; see `physical`.
/// ```
pub(crate) fn map(ty: ArtifactType, place: &Place, virt: &str) -> Result<String, OpError> {
    let segs = segments(virt).map_err(|()| bad_path(virt))?;
    let rest = segs.get(1..).unwrap_or_default();
    Ok(match place.base.as_deref() {
        Some(b) if b == ty.info().dir => virt.to_owned(),
        Some(b) => std::iter::once(b)
            .chain(rest.iter().copied())
            .collect::<Vec<_>>()
            .join("/"),
        None if rest.iter().any(|s| s.starts_with('.')) => return Err(bad_path(virt)),
        None => rest.join("/"),
    })
}
