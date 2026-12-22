//! Contract suite for `ConfigStore`: byte-level reads and hash-checked writes of both scopes.
// A test suite shipped behind a feature: assertions panic by design.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::ports::{ConfigScope, ConfigStore, ContentHash, StoreError};

const SCOPES: [ConfigScope; 2] = [ConfigScope::Machine, ConfigScope::Vault];

/// Run every config-store check, each against a fresh store from `make`; a failure panics with
/// the check's name.
///
/// # Examples
///
/// ```no_run
/// # fn make() -> Box<dyn mda_core::ports::ConfigStore> { unimplemented!() }
/// mda_core::ports::contract::config::run_config(make);
/// ```
pub fn run_config<C: ConfigStore + ?Sized>(make: impl Fn() -> Box<C>) {
    let checks: [fn(&C, ConfigScope); 5] = [
        absent_reads_none,
        write_then_read_returns_bytes_and_hash,
        stale_expected_conflicts,
        expected_none_on_existing_refused,
        expected_some_on_absent_not_found,
    ];
    for scope in SCOPES {
        for check in checks {
            check(&*make(), scope);
        }
    }
}

fn bytes<C: ConfigStore + ?Sized>(c: &C, s: ConfigScope) -> Option<Vec<u8>> {
    c.read(s).expect("read through the port").map(|(b, _)| b)
}

fn absent_reads_none<C: ConfigStore + ?Sized>(c: &C, s: ConfigScope) {
    assert!(
        c.read(s).expect("absent is Ok").is_none(),
        "absent_reads_none: {s:?}"
    );
}

fn write_then_read_returns_bytes_and_hash<C: ConfigStore + ?Sized>(c: &C, s: ConfigScope) {
    const N: &str = "write_then_read_returns_bytes_and_hash";
    c.write(s, b"a = 1\n", None).expect(N);
    let (b, h) = c.read(s).expect(N).expect(N);
    assert_eq!(b, b"a = 1\n", "{N}: {s:?} bytes");
    assert_eq!(h, ContentHash::of(b"a = 1\n"), "{N}: {s:?} hash");
}

fn stale_expected_conflicts<C: ConfigStore + ?Sized>(c: &C, s: ConfigScope) {
    const N: &str = "stale_expected_conflicts";
    c.write(s, b"a = 1\n", None).expect(N);
    let stale = ContentHash::of(b"a = 0\n");
    let r = c.write(s, b"a = 2\n", Some(&stale));
    assert!(
        matches!(r, Err(StoreError::Conflict { .. })),
        "{N}: {s:?} stale hash"
    );
    assert_eq!(
        bytes(c, s).as_deref(),
        Some(&b"a = 1\n"[..]),
        "{N}: {s:?} file kept"
    );
    c.write(s, b"a = 2\n", Some(&ContentHash::of(b"a = 1\n")))
        .expect(N);
    assert_eq!(
        bytes(c, s).as_deref(),
        Some(&b"a = 2\n"[..]),
        "{N}: {s:?} fresh hash writes"
    );
}

fn expected_none_on_existing_refused<C: ConfigStore + ?Sized>(c: &C, s: ConfigScope) {
    const N: &str = "expected_none_on_existing_refused";
    c.write(s, b"a = 1\n", None).expect(N);
    let r = c.write(s, b"a = 2\n", None);
    assert!(
        matches!(&r, Err(StoreError::Conflict { expected, .. }) if expected.is_empty()),
        "{N}: {s:?} must not overwrite: Conflict with an empty expected"
    );
    assert_eq!(
        bytes(c, s).as_deref(),
        Some(&b"a = 1\n"[..]),
        "{N}: {s:?} file kept"
    );
}

fn expected_some_on_absent_not_found<C: ConfigStore + ?Sized>(c: &C, s: ConfigScope) {
    const N: &str = "expected_some_on_absent_not_found";
    let r = c.write(s, b"a = 1\n", Some(&ContentHash::of(b"a = 0\n")));
    assert!(matches!(r, Err(StoreError::NotFound { .. })), "{N}: {s:?}");
    assert!(c.read(s).expect(N).is_none(), "{N}: {s:?} nothing written");
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::HashMap;

    use super::*;

    /// In-test stub; `strict` false makes `write` ignore `expected`.
    struct Stub {
        files: RefCell<HashMap<&'static str, Vec<u8>>>,
        strict: bool,
    }

    fn name(s: ConfigScope) -> &'static str {
        match s {
            ConfigScope::Machine => "machine",
            ConfigScope::Vault => "vault",
        }
    }

    impl ConfigStore for Stub {
        fn read(&self, s: ConfigScope) -> Result<Option<(Vec<u8>, ContentHash)>, StoreError> {
            Ok(self
                .files
                .borrow()
                .get(name(s))
                .map(|b| (b.clone(), ContentHash::of(b))))
        }
        fn write(
            &self,
            s: ConfigScope,
            b: &[u8],
            e: Option<&ContentHash>,
        ) -> Result<(), StoreError> {
            let path = name(s).into();
            if self.strict {
                let cur = self.read(s)?;
                match (cur, e) {
                    (None, None) => {}
                    (Some(_), None) => {
                        return Err(StoreError::Conflict {
                            path,
                            expected: String::new(),
                            actual: String::new(),
                        });
                    }
                    (None, Some(_)) => return Err(StoreError::NotFound { path }),
                    (cur, Some(e)) if cur.as_ref().map(|c| &c.1) != Some(e) => {
                        return Err(StoreError::Conflict {
                            path,
                            expected: e.as_str().into(),
                            actual: cur.map(|c| c.1.as_str().to_owned()).unwrap_or_default(),
                        });
                    }
                    _ => {}
                }
            }
            self.files.borrow_mut().insert(name(s), b.to_vec());
            Ok(())
        }
    }

    fn stub(strict: bool) -> Box<Stub> {
        Box::new(Stub {
            files: RefCell::default(),
            strict,
        })
    }

    #[test]
    #[should_panic(expected = "stale_expected_conflicts")]
    fn lax_write_is_caught() {
        run_config(|| stub(false));
    }

    #[test]
    fn correct_stub_passes() {
        run_config(|| stub(true));
    }
}
