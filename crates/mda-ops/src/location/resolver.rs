//! `LocationResolver` (W4b): virtual `<TypeDir>/<rel>` ⟷ physical, through each type's
//! machine-file location (spec §15). Declared by O4b.0 (with `TypeLocation`, the moved `Place`);
//! the mapping moves here in T4.6.

use std::path::Path;

use mda_core::ports::{ConfigScope, ConfigStore};
use mda_core::registry::{ArtifactType, TYPES, type_for_dir};
use mda_vault::config::{MACHINE_FILE, MachineConfig};
use mda_vault::{Where, location, plain_path, validate_vault};

use super::{DEFAULT, Eff, Resolved, clash, pinned};
use crate::artifact::{bad_path, segments};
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
        let Some(store) = self.cfg else {
            return Ok(MachineConfig::default());
        };
        match store.read(ConfigScope::Machine)? {
            None => Ok(MachineConfig::default()),
            Some((bytes, _)) => Ok(MachineConfig::parse(
                &bytes,
                &self
                    .config_dir
                    .map_or_else(|| MACHINE_FILE.into(), |d| d.join(MACHINE_FILE)),
            )?),
        }
    }

    /// `t`'s effective location; `session` (root or the stored-default error, as `root_of` gives)
    /// is read only when the type has no explicit vault.
    fn eff(
        cfg: &MachineConfig,
        t: ArtifactType,
        session: Result<&Root, &OpError>,
    ) -> Result<Eff, OpError> {
        let loc = location(cfg, t)?.unwrap_or(DEFAULT);
        let root = match &loc.vault {
            Some(v) => validate_vault(&plain_path(Path::new(v))).map_err(|_| {
                OpError::new(error::CONFIG_LOCATION_INVALID)
                    .with("type", t.as_str())
                    .with("reason", "vault")
            })?,
            None => session.cloned().map_err(Clone::clone)?,
        };
        Ok(Eff {
            root,
            place: loc.place,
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
        for o in TYPES.iter().map(|i| i.artifact_type).filter(|o| *o != t) {
            // An unreadable other type cannot be claimed against; it fails on its own ops.
            if let Ok(theirs) = Self::eff(&cfg, o, session)
                && clash(&mine, t, &theirs, o)
            {
                return Err(OpError::new(error::CONFIG_LOCATION_CONFLICT)
                    .with("type", t.as_str())
                    .with("other", o.as_str()));
            }
        }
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
        let rel = super::map(ty, &place, virt)?;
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
    use crate::Ctx;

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

    /// New resolver and old `location::physical` agree on `virt` (same fields or same error).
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
        let old_ctx = Ctx::new(Some(root)).with_config_dir(cfg);
        let old = crate::command::with_ctx(&old_ctx, |cx| super::super::physical(cx, virt));
        match (&new, &old) {
            (Ok(n), Ok(o)) => {
                assert_eq!(n.ty, o.ty);
                assert_eq!(n.rel, o.rel);
                assert_eq!(n.virt, o.virt);
                assert_eq!(n.place.base, o.place.base);
                assert_eq!(n.place.root.path(), o.place.root.path());
            }
            (Err(n), Err(o)) => assert_eq!((n.code, &n.params), (o.code, &o.params)),
            _ => panic!("new {new:?} vs old {old:?}"),
        }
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
        let old_ctx = Ctx::new(Some(root)).with_config_dir(cfg);
        let old =
            crate::command::with_ctx(&old_ctx, |cx| super::super::physical(cx, "Snippets/x/a.md"))
                .unwrap();
        assert_eq!(new.rel, "Mine/x/a.md");
        assert_eq!((new.rel, new.place.base), (old.rel, old.place.base));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn dir_form_absent_dir_allowed_same_as_old() {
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
    fn clash_invalid_and_corrupt_match_old() {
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
    fn corrupt_machine_file_same_error_as_old() {
        let e = same("vaults = 1\n", "Snippets/a.md").unwrap_err();
        assert_eq!(e.code, "config.invalid");
        assert!(e.params["path"].ends_with("config.toml") && e.params["path"].len() > 11);
    }

    /// No session vault, a stored-default error: old and new agree for `t` with / without `vault =`.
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
        let ctx = Ctx::new(None).with_config_dir(cfg.clone());
        *ctx.default_error.borrow_mut() = Some(err.clone());
        let store = FsConfigStore::machine(cfg.clone());
        let new = LocationResolver::new(Some(&store), Some(&cfg)).physical(virt, Err(&err));
        let old = crate::command::with_ctx(&ctx, |cx| super::super::physical(cx, virt));
        match (&new, &old) {
            (Ok(n), Ok(o)) => assert_eq!((&n.rel, &n.place.base), (&o.rel, &o.place.base)),
            (Err(n), Err(o)) => assert_eq!((n.code, &n.params), (o.code, &o.params)),
            _ => panic!("new {new:?} vs old {old:?}"),
        }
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
