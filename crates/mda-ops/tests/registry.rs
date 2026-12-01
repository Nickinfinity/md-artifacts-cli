#![allow(clippy::unwrap_used, clippy::expect_used)] // tests: failure is the signal

use mda_ops::command::factory::{CommandFactory, entry};
use mda_ops::command::{ExecutionContext, OpClass, OpMeta, OpRun, factory, respond};
use mda_ops::{Ctx, OpError, ops, system};
use mda_vault::VaultError;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EchoReq {
    x: u32,
}
impl OpMeta for EchoReq {
    const NAME: &'static str = "t.echo";
    const CLASS: OpClass = OpClass::Read;
}
impl OpRun for EchoReq {
    fn execute(self: Box<Self>, _: &ExecutionContext<'_>) -> Result<Value, OpError> {
        respond(Ok(self.x))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}
impl OpMeta for Empty {
    const NAME: &'static str = "t.empty";
    const CLASS: OpClass = OpClass::Read;
}
impl OpRun for Empty {
    fn execute(self: Box<Self>, _: &ExecutionContext<'_>) -> Result<Value, OpError> {
        respond(Ok(7))
    }
}

static LIST: CommandFactory = CommandFactory::new(&[entry::<EchoReq>(""), entry::<Empty>("")]);

fn ctx() -> Ctx {
    Ctx::new(None)
}

fn run(name: &str, params: Value) -> Result<Value, OpError> {
    let ctx = ctx();
    let (s, sv) = (
        mda_ops::session::Session::from_ctx(&ctx),
        mda_ops::services::Services::for_ctx(&ctx),
    );
    LIST.build(name, params)?.execute(&ExecutionContext {
        ctx: &ctx,
        session: &s,
        services: &sv,
    })
}

#[test]
fn unknown_name() {
    let e = run("nope", json!({})).unwrap_err();
    assert_eq!(e.code, "op.unknown");
    assert_eq!(e.params["name"], "nope");
}

#[test]
fn typed_ok_and_bad_request() {
    assert_eq!(run("t.echo", json!({"x": 1})).unwrap(), json!(1));
    let e = run("t.echo", json!({"x": 1, "y": 2})).unwrap_err();
    assert_eq!(e.code, "op.bad_request");
    assert!(e.params.contains_key("reason"));
    assert_eq!(run("t.empty", Value::Null).unwrap(), json!(7));
}

#[test]
fn names_checked() {
    assert!(LIST.check().is_ok());
    assert!(factory().check().is_ok());
    assert_eq!(ops().len(), factory().entries().len());
}

#[test]
fn error_wire_shape_and_vault_mapping() {
    let e = OpError::new("path.not_found").with("path", "a");
    assert_eq!(
        serde_json::to_value(&e).unwrap(),
        json!({"code":"path.not_found","params":{"path":"a"}})
    );
    let p = || std::path::PathBuf::from("p");
    let code = |v: VaultError| OpError::from(v).code;
    assert_eq!(
        code(VaultError::OutsideRoot { path: p() }),
        "path.outside_root"
    );
    assert_eq!(code(VaultError::NotFound { path: p() }), "path.not_found");
    assert_eq!(
        code(VaultError::TooLarge {
            path: p(),
            size: 2,
            max: 1
        }),
        "file.too_large"
    );
    assert_eq!(
        code(VaultError::NotRegular { path: p() }),
        "file.not_regular"
    );
    assert_eq!(
        code(VaultError::Io {
            path: p(),
            kind: std::io::ErrorKind::Other
        }),
        "io.failed"
    );
}

#[test]
fn system_ops() {
    let v = mda_ops::command::with_ctx(&ctx(), |cx| system::version(cx, system::VersionRequest {}))
        .unwrap();
    assert_eq!(v.protocol, mda_ops::PROTOCOL);
    assert_eq!(v.engine, env!("CARGO_PKG_VERSION"));
    let names: Vec<String> =
        mda_ops::command::with_ctx(&ctx(), |cx| system::list_ops(cx, system::ListOpsRequest {}))
            .unwrap()
            .ops
            .into_iter()
            .map(|o| o.name)
            .collect();
    let want: Vec<&str> = ops().iter().map(|o| o.name).collect();
    assert_eq!(names, want);
}

#[test]
fn array_params_refused() {
    for p in [json!(["x"]), json!([]), json!(5)] {
        let e = run("t.empty", p).unwrap_err();
        assert_eq!(e.code, "op.bad_request");
        assert_eq!(e.params["reason"], "params must be an object");
    }
}
