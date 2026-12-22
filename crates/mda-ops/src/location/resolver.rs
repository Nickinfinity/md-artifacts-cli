//! `LocationResolver` (W4b): virtual `<TypeDir>/<rel>` ⟷ physical, through each type's
//! machine-file location (spec §15). Declared by O4b.0 (with `TypeLocation`, the moved `Place`);
//! the mapping moves here in T4.6; W4c0 made it the one body (`location::{resolve, physical}` delegate).

use std::path::Path;

use mda_core::kinds::KindRegistry;
use mda_core::ports::{ConfigScope, ConfigStore};
use mda_core::registry::{ArtifactType, type_for_dir};
use mda_vault::adapters::{Containment, VaultCheck};
use mda_vault::config::{MACHINE_FILE, MachineConfig};
use mda_vault::{Location, Where, location, set_location};

use super::{Resolved, map};
use crate::artifact::{bad_path, segments};
use crate::error::ErrorTranslator;
use crate::{OpError, Root, error};

/// A type's resolved place: its vault and the base directory inside it (`None` = vault root).
/// Pattern: Value Object.
///
/// # Examples
///
/// ```
/// let root = mda_ops::Root::new(&std::env::temp_dir()).unwrap();
/// let p = mda_ops::location::resolver::TypeLocation { root, base: None };
/// assert!(p.base.is_none());
/// ```
#[derive(Debug, Clone)]
pub struct TypeLocation {
    pub root: Root,
    pub base: Option<String>,
}

/// The default location: the session vault, the registry dir (unpinned).
const DEFAULT: Location = Location {
    vault: None,
    place: Where::Default,
};

/// A type's effective location: its vault and where inside it.
struct Eff {
    root: Root,
    place: Where,
}

impl Eff {
    /// The directory below the vault root, `None` at a root location.
    fn dir(&self, t: ArtifactType) -> Option<&str> {
        match &self.place {
            Where::Default => Some(t.info().dir),
            Where::Dir(d) => Some(d),
            Where::Root => None,
        }
    }
}

/// D-3: two types may not claim one vault+dir, and a root type has its vault alone. Directories
/// compare canonically when both exist, else ASCII-lowercase (case-insensitive file systems).
fn clash(a: &Eff, ta: ArtifactType, b: &Eff, tb: ArtifactType) -> bool {
    if a.root.path() != b.root.path() {
        return false;
    }
    let (Some(da), Some(db)) = (a.dir(ta), b.dir(tb)) else {
        return true;
    };
    match (
        a.root.path().join(da).canonicalize(),
        b.root.path().join(db).canonicalize(),
    ) {
        (Ok(x), Ok(y)) => x == y,
        _ => da.eq_ignore_ascii_case(db),
    }
}

/// D-5 b: after containment, the canonical first component below the root is the pinned dir.
fn pinned(root: &Root, dir: &str) -> bool {
    Containment::new(root.clone())
        .resolve(Path::new(dir))
        .is_ok_and(|full| {
            full.strip_prefix(root.path())
                .ok()
                .and_then(|p| p.components().next())
                .and_then(|c| c.as_os_str().to_str().map(str::to_owned))
                .is_some_and(|c| c.eq_ignore_ascii_case(dir))
        })
}

/// Maps virtual paths to places through the machine config, re-read on every call (as today).
/// Pattern: Service (location resolver over the `ConfigStore` port).
///
/// # Examples
///
/// ```
/// use mda_ops::location::resolver::LocationResolver;
/// let r = LocationResolver::new(None, None);
/// let none = mda_ops::OpError::new("vault.not_selected");
/// let err = r.physical("Snippets/a.md", Err(&none)).unwrap_err();
/// assert_eq!(err.code, "vault.not_selected");
/// ```
pub struct LocationResolver<'a> {
    /// The machine config; `None` = no locations (every type at its default).
    pub cfg: Option<&'a dyn ConfigStore>,
    /// The machine config dir, only to name the file in `config.invalid{path}` (`None`: the path
    /// is the bare `config.toml`).
    pub config_dir: Option<&'a Path>,
}

impl<'a> LocationResolver<'a> {
    /// A resolver over `cfg` (`None` = no machine file: all defaults); `config_dir` names the file
    /// in a corrupt-file error.
    pub fn new(cfg: Option<&'a dyn ConfigStore>, config_dir: Option<&'a Path>) -> Self {
        Self { cfg, config_dir }
    }

    /// The machine file, parsed; absent or no store = defaults, corrupt = `config.invalid`.
    fn machine(&self) -> Result<MachineConfig, OpError> {
        Self::read_machine(self.cfg, self.config_dir)
    }

    /// THE machine-file read (also `vault::machine`): `store`'s bytes parsed, `dir` naming the file
    /// in `config.invalid` (`None`: the bare `config.toml`).
    pub(crate) fn read_machine(
        store: Option<&dyn ConfigStore>,
        dir: Option<&Path>,
    ) -> Result<MachineConfig, OpError> {
        let Some(store) = store else {
            return Ok(MachineConfig::default());
        };
        let errors = ErrorTranslator;
        match store
            .read(ConfigScope::Machine)
            .map_err(|e| errors.rootless(e))?
        {
            None => Ok(MachineConfig::default()),
            Some((bytes, _)) => MachineConfig::parse(
                &bytes,
                &dir.map_or_else(|| MACHINE_FILE.into(), |d| d.join(MACHINE_FILE)),
            )
            .map_err(|e| errors.rootless(e)),
        }
    }

    /// `t`'s effective location from the already-read `cfg` (its table, else the default).
    fn eff(
        cfg: &MachineConfig,
        t: ArtifactType,
        session: Result<&Root, &OpError>,
    ) -> Result<Eff, OpError> {
        Self::eff_of(
            t,
            &location(cfg, t)
                .map_err(|e| ErrorTranslator.rootless(e))?
                .unwrap_or(DEFAULT),
            session,
        )
    }

    /// `t`'s effective location from a (stored or hypothetical) `loc`. An explicit vault must pass
    /// `validate_vault` (canonical: the stored string is untrusted, D-5); else `session` (root or
    /// the stored-default error, as `Session::root` gives) is read.
    fn eff_of(
        t: ArtifactType,
        loc: &Location,
        session: Result<&Root, &OpError>,
    ) -> Result<Eff, OpError> {
        let root = match &loc.vault {
            Some(v) => VaultCheck::validate(&Containment::plain(Path::new(v))).map_err(|_| {
                OpError::new(error::CONFIG_LOCATION_INVALID)
                    .with("type", t.as_str())
                    .with("reason", "vault")
            })?,
            None => session.cloned().map_err(Clone::clone)?,
        };
        Ok(Eff {
            root,
            place: loc.place.clone(),
        })
    }

    /// D-3 for `t` at `mine` against every other type's effective location in `cfg` (defaults
    /// included). An unreadable other type cannot be claimed against; it fails on its own ops.
    fn conflicts(
        cfg: &MachineConfig,
        t: ArtifactType,
        mine: &Eff,
        session: Result<&Root, &OpError>,
    ) -> Result<(), OpError> {
        for o in KindRegistry::all()
            .iter()
            .map(|k| k.descriptor().artifact_type)
            .filter(|o| *o != t)
        {
            if let Ok(theirs) = Self::eff(cfg, o, session)
                && clash(mine, t, &theirs, o)
            {
                return Err(OpError::new(error::CONFIG_LOCATION_CONFLICT)
                    .with("type", t.as_str())
                    .with("other", o.as_str()));
            }
        }
        Ok(())
    }

    /// The D-5 b pin on an explicit `dir`, then the place.
    fn finish(t: ArtifactType, mine: Eff) -> Result<TypeLocation, OpError> {
        if let Where::Dir(d) = &mine.place
            && !pinned(&mine.root, d)
        {
            return Err(bad_path(t.info().dir));
        }
        let base = mine.dir(t).map(str::to_owned);
        Ok(TypeLocation {
            root: mine.root,
            base,
        })
    }

    /// The place of `t` (D-4: explicit vault > `session`), refusing a clash and an unpinned `dir`.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_ops::{ArtifactType, location::resolver::LocationResolver};
    /// let none = mda_ops::OpError::new("vault.not_selected");
    /// let err = LocationResolver::new(None, None).place(ArtifactType::Snippet, Err(&none)).unwrap_err();
    /// assert_eq!(err.code, "vault.not_selected");
    /// ```
    pub fn place(
        &self,
        t: ArtifactType,
        session: Result<&Root, &OpError>,
    ) -> Result<TypeLocation, OpError> {
        let cfg = self.machine()?;
        let mine = Self::eff(&cfg, t, session)?;
        Self::conflicts(&cfg, t, &mine, session)?;
        Self::finish(t, mine)
    }

    /// Would `t` at `loc` (`None` = default) be a valid stored location? The shape (D-14 via
    /// `set_location` on a clone), the vault (`validate_vault`), then D-3 against every other
    /// type's effective location in `cfg`. Nothing is written.
    pub(crate) fn check(
        cfg: &MachineConfig,
        t: ArtifactType,
        loc: Option<&Location>,
        session: Result<&Root, &OpError>,
    ) -> Result<(), OpError> {
        let mut shaped = cfg.clone();
        set_location(&mut shaped, t, loc.cloned()).map_err(|e| ErrorTranslator.rootless(e))?;
        let mine = Self::eff_of(t, loc.unwrap_or(&DEFAULT), session)?;
        Self::conflicts(&shaped, t, &mine, session)
    }

    /// The place `t` would have at `loc` (`None` = default): the D-5 guards on a hypothetical
    /// location (vault validated, an explicit `dir` pinned). A not-yet-created dir passes.
    pub(crate) fn place_at(
        t: ArtifactType,
        loc: Option<&Location>,
        session: Result<&Root, &OpError>,
    ) -> Result<TypeLocation, OpError> {
        Self::finish(t, Self::eff_of(t, loc.unwrap_or(&DEFAULT), session)?)
    }

    /// Resolve the virtual path `virt` (first segment = a type dir) to its physical
    /// vault-relative path; `virt` is echoed as sent (D-15). A root place refuses any
    /// `.`-segment.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_ops::location::resolver::LocationResolver;
    /// assert!(LocationResolver::new(None, None).physical("nope/a.md", Err(&mda_ops::OpError::new("x"))).is_err());
    /// ```
    pub fn physical(
        &self,
        virt: &str,
        session: Result<&Root, &OpError>,
    ) -> Result<Resolved, OpError> {
        let segs = segments(virt).map_err(|()| bad_path(virt))?;
        let ty = segs
            .first()
            .and_then(|d| type_for_dir(d))
            .ok_or_else(|| bad_path(virt))?;
        let place = self.place(ty, session).map_err(|e| {
            if e.code == error::ARTIFACT_BAD_PATH {
                bad_path(virt)
            } else {
                e
            }
        })?;
        let rel = map(ty, &place, virt)?;
        Ok(Resolved {
            ty,
            place,
            rel,
            virt: virt.to_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use mda_vault::adapters::FsConfigStore;

    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("mda-lr-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d.canonicalize().unwrap()
    }

    fn vault(base: &Path, name: &str) -> PathBuf {
        let v = base.join(name);
        std::fs::create_dir_all(v.join(".obsidian")).unwrap();
        v
    }

    /// The resolver's answer for `virt` under machine `table` (`$OTHER` = a second vault).
    fn same(table: &str, virt: &str) -> Result<Resolved, OpError> {
        let base = tmp(&format!("{:x}", table.len() * 31 + virt.len()));
        let v = vault(&base, "v");
        let other = vault(&base, "other");
        let cfg = base.join("cfg");
        std::fs::create_dir_all(&cfg).unwrap();
        let table = table.replace("$OTHER", &other.display().to_string());
        std::fs::write(cfg.join("config.toml"), table).unwrap();
        let root = Root::new(&v).unwrap();
        let store = FsConfigStore::machine(cfg.clone());
        let new = LocationResolver::new(Some(&store), Some(&cfg)).physical(virt, Ok(&root));
        let _ = std::fs::remove_dir_all(&base);
        new
    }

    #[test]
    fn default_no_table() {
        let r = same("", "Snippets/a/b.md").unwrap();
        assert_eq!(r.rel, "Snippets/a/b.md");
        assert_eq!(r.place.base.as_deref(), Some("Snippets"));
    }

    #[test]
    fn vault_form() {
        let r = same("[types.Snippet]\nvault = \"$OTHER\"\n", "Snippets/a.md").unwrap();
        assert!(r.place.root.path().ends_with("other"));
        assert_eq!(r.place.base.as_deref(), Some("Snippets"));
        assert_eq!(r.rel, "Snippets/a.md");
    }

    #[test]
    fn dir_form_pins_and_maps() {
        let base = tmp("dirform");
        let v = vault(&base, "v");
        std::fs::create_dir_all(v.join("Mine")).unwrap();
        let cfg = base.join("cfg");
        std::fs::create_dir_all(&cfg).unwrap();
        std::fs::write(cfg.join("config.toml"), "[types.Snippet]\ndir = \"Mine\"\n").unwrap();
        let root = Root::new(&v).unwrap();
        let store = FsConfigStore::machine(cfg.clone());
        let new = LocationResolver::new(Some(&store), Some(&cfg))
            .physical("Snippets/x/a.md", Ok(&root))
            .unwrap();
        assert_eq!(new.rel, "Mine/x/a.md");
        assert_eq!(new.place.base.as_deref(), Some("Mine"));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn dir_form_absent_dir_allowed() {
        let r = same("[types.Snippet]\ndir = \"Nowhere\"\n", "Snippets/a.md").unwrap();
        assert_eq!(r.rel, "Nowhere/a.md");
    }

    #[test]
    fn root_form_strips_type_dir_and_refuses_dot() {
        let r = same(
            "[types.Snippet]\nvault = \"$OTHER\"\nroot = true\n",
            "Snippets/a/b.md",
        )
        .unwrap();
        assert_eq!((r.rel.as_str(), r.place.base), ("a/b.md", None));
        let e = same(
            "[types.Snippet]\nvault = \"$OTHER\"\nroot = true\n",
            "Snippets/.git/x.md",
        )
        .unwrap_err();
        assert_eq!(e.code, "artifact.bad_path");
    }

    #[test]
    fn clash_invalid_and_corrupt() {
        let e = same("[types.Snippet]\nroot = true\n", "Commands/a.md").unwrap_err();
        assert_eq!(e.code, "config.location_conflict");
        let e = same(
            "[types.Snippet]\nvault = \"/no/such/vault\"\n",
            "Snippets/a.md",
        )
        .unwrap_err();
        assert_eq!(e.code, "config.location_invalid");
        let e = same(
            "[types.Snippet]\nroot = true\ndir = \"X\"\n",
            "Snippets/a.md",
        )
        .unwrap_err();
        assert_eq!(e.code, "config.location_invalid");
    }

    #[test]
    fn corrupt_machine_file_same_error() {
        let e = same("vaults = 1\n", "Snippets/a.md").unwrap_err();
        assert_eq!(e.code, "config.invalid");
        assert!(e.params["path"].ends_with("config.toml") && e.params["path"].len() > 11);
    }

    /// No session vault, a stored-default error: for `t` with / without `vault =`.
    fn no_session(table: &str, virt: &str) -> Result<Resolved, OpError> {
        let base = tmp(&format!("ns{:x}", table.len()));
        let other = vault(&base, "other");
        let cfg = base.join("cfg");
        std::fs::create_dir_all(&cfg).unwrap();
        std::fs::write(
            cfg.join("config.toml"),
            table.replace("$OTHER", &other.display().to_string()),
        )
        .unwrap();
        let err = OpError::new("vault.unavailable").with("path", "/gone");
        let store = FsConfigStore::machine(cfg.clone());
        let new = LocationResolver::new(Some(&store), Some(&cfg)).physical(virt, Err(&err));
        let _ = std::fs::remove_dir_all(&base);
        new
    }

    #[test]
    fn stale_default_error_kept_unless_explicit_vault() {
        let e = no_session("", "Commands/a.md").unwrap_err();
        assert_eq!(e.code, "vault.unavailable");
        // An explicit `vault =` resolves with no session vault.
        let t = "[types.Snippet]\nvault = \"$OTHER\"\n";
        assert!(no_session(t, "Snippets/a.md").is_ok());
    }

    #[test]
    fn no_store_is_defaults_and_no_vault_refuses() {
        let base = tmp("nostore");
        let root = Root::new(&vault(&base, "v")).unwrap();
        let r = LocationResolver::new(None, None)
            .physical("Commands/a.md", Ok(&root))
            .unwrap();
        assert_eq!(r.rel, "Commands/a.md");
        let e = LocationResolver::new(None, None)
            .physical("Commands/a.md", Err(&OpError::new("vault.not_selected")))
            .unwrap_err();
        assert_eq!(e.code, "vault.not_selected");
        let _ = std::fs::remove_dir_all(&base);
    }
}
