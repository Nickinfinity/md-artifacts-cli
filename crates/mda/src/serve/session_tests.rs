use std::cell::Cell;

use super::*;

#[derive(Default)]
struct Fake {
    calls: Cell<usize>,
}

impl EngineClient for Fake {
    fn call(&self, name: &str, _p: Value) -> Result<Value, OpError> {
        self.calls.set(self.calls.get() + 1);
        if name == "no.such" {
            return Err(OpError::new(OP_UNKNOWN));
        }
        Ok(json!({ "engine": "x" }))
    }
}

fn init(s: &mut RpcSession) -> Value {
    let m = format!(r#"{{"id":0,"method":"initialize","params":{{"protocol":"{PROTOCOL}"}}}}"#);
    s.handle(m.as_bytes()).unwrap()
}

fn code(v: &Value) -> (i64, &str) {
    (
        v["error"]["code"].as_i64().unwrap(),
        v["error"]["message"].as_str().unwrap(),
    )
}

#[test]
fn not_initialized_gate_never_dispatches() {
    let f = Fake::default();
    let mut s = RpcSession::new(&f);
    let r = s.handle(br#"{"id":7,"method":"system.version"}"#).unwrap();
    assert_eq!(code(&r), (-32002, "protocol.not_initialized"));
    assert_eq!(r["id"], 7);
    assert_eq!(f.calls.get(), 0);
}

#[test]
fn initialize_reply_shape_and_ready() {
    let f = Fake::default();
    let mut s = RpcSession::new(&f);
    let r = init(&mut s);
    let keys: Vec<_> = r["result"].as_object().unwrap().keys().cloned().collect();
    assert_eq!(keys, ["protocol", "engine", "types"]);
    assert_eq!(r["result"]["protocol"], PROTOCOL);
    assert_eq!(r["result"]["engine"], env!("CARGO_PKG_VERSION"));
    assert_eq!(f.calls.get(), 0);
    let r = s
        .handle(br#"{"id":"a","method":"system.version"}"#)
        .unwrap();
    assert_eq!(r["result"]["engine"], "x");
    assert_eq!(f.calls.get(), 1);
    let r = s.handle(br#"{"id":2,"method":"no.such"}"#).unwrap();
    assert_eq!(code(&r), (-32601, "op.unknown"));
}

#[test]
fn already_initialized_and_bad_initialize() {
    let f = Fake::default();
    let mut s = RpcSession::new(&f);
    let r = s
        .handle(br#"{"id":1,"method":"initialize","params":{}}"#)
        .unwrap();
    assert_eq!(code(&r), (-32000, "op.bad_request"));
    let r = s
        .handle(br#"{"id":1,"method":"initialize","params":{"protocol":"0.1"}}"#)
        .unwrap();
    assert_eq!(code(&r), (-32000, "protocol.version_mismatch"));
    assert_eq!(r["error"]["data"]["params"]["server"], PROTOCOL);
    init(&mut s);
    let r = init(&mut s);
    assert_eq!(code(&r), (-32600, "protocol.already_initialized"));
}

#[test]
fn transport_codes() {
    let f = Fake::default();
    let mut s = RpcSession::new(&f);
    assert_eq!(
        code(&s.handle(b"{nope").unwrap()),
        (-32700, "protocol.parse_error")
    );
    for bad in [
        &b"[]"[..],
        br#"{"id":1}"#,
        br#"{"id":1,"method":5}"#,
        br#"{"method":5}"#,
    ] {
        assert_eq!(
            code(&s.handle(bad).unwrap()),
            (-32600, "protocol.invalid_request")
        );
    }
    assert!(s.handle(br#"{"method":"note"}"#).is_none());
    let r = s.too_long();
    assert_eq!(code(&r), (-32600, "protocol.line_too_long"));
    assert_eq!(r["id"], Value::Null);
    assert_eq!(
        r["error"]["data"]["params"]["max"],
        MAX_LINE_BYTES.to_string()
    );
    assert_eq!(f.calls.get(), 0);
}

#[test]
fn hostile_ids_never_echoed_one_reply() {
    let f = Fake::default();
    let mut s = RpcSession::new(&f);
    let big = format!(r#"{{"id":"{}","method":"initialize"}}"#, "a".repeat(10_240));
    let frames: Vec<Vec<u8>> = vec![
        br#"{"id":{"x":1},"method":"system.version"}"#.to_vec(),
        br#"{"id":1.5,"method":"system.version"}"#.to_vec(),
        br#"{"id":[1],"method":"system.version"}"#.to_vec(),
        br#"{"id":null,"method":"system.version"}"#.to_vec(),
        // a valid id is echoed, but only when it is a string or integer
        br#"{"id":{"a":"b"},"method":5}"#.to_vec(),
    ];
    for fr in &frames {
        let r = s.handle(fr).unwrap();
        assert_eq!(r["id"], Value::Null);
        assert_eq!(code(&r), (-32600, "protocol.invalid_request"));
    }
    // 10 KB string is a valid id: echoed whole, still exactly one reply.
    let r = s.handle(big.as_bytes()).unwrap();
    assert_eq!(r["id"].as_str().unwrap().len(), 10_240);
    // a 10 KB id of the wrong type is not echoed.
    let hostile = format!(r#"{{"id":{{"k":"{}"}},"method":"x"}}"#, "a".repeat(10_240));
    let r = s.handle(hostile.as_bytes()).unwrap();
    assert_eq!(r["id"], Value::Null);
    assert!(r.to_string().len() < 400);
    assert_eq!(f.calls.get(), 0);
}

#[test]
fn initialize_types_rows_are_wire_stable() {
    let f = Fake::default();
    let mut s = RpcSession::new(&f);
    let r = init(&mut s);
    let want = r#"[{"type":"Snippet","dir":"Snippets","contexts":["editor"],"defaultEnabled":true,"writesFile":false,"multiBlock":true,"language":{"mode":"free","default":""},"kind":"fragment","prefix":"Snippet","propertyKeys":["MDArtifact_Type","title","description","MDArtifact_Index","paths","tags"]},{"type":"AIAgentsInstructions","dir":"AIAgentsInstructions","contexts":["explorer"],"defaultEnabled":true,"writesFile":true,"outputNameKey":"target","multiBlock":true,"language":{"mode":"free","default":""},"kind":"wholeFile","prefix":"AIAgentsIns","propertyKeys":["MDArtifact_Type","title","description","AIAgentsIns_Provider","AIAgentsIns_Model","AIAgentsIns_Version","AIAgentsIns_Target","MDArtifact_Index","paths","tags"]},{"type":"Command","dir":"Commands","contexts":["terminal"],"defaultEnabled":false,"writesFile":false,"multiBlock":true,"language":{"mode":"locked","default":"bash"},"kind":"fragment","prefix":"Command","propertyKeys":["MDArtifact_Type","title","description","Command_Env","MDArtifact_Index","paths","tags"]},{"type":"Template","dir":"Templates","contexts":["explorer"],"defaultEnabled":false,"writesFile":true,"outputNameKey":"extension","multiBlock":false,"language":{"mode":"free","default":""},"kind":"wholeFile","prefix":"Template","propertyKeys":["MDArtifact_Type","title","description","Template_Extension","Template_FileName","MDArtifact_Index","paths","tags"]},{"type":"Variables","dir":"Variables","contexts":["all"],"defaultEnabled":false,"writesFile":false,"multiBlock":true,"kind":"data","prefix":"Variables","propertyKeys":["MDArtifact_Type","title","description","MDArtifact_Index","paths","tags"]},{"type":"AIPrompt","dir":"AIPrompts","contexts":["editor","terminal"],"defaultEnabled":true,"writesFile":false,"multiBlock":true,"language":{"mode":"hidden","default":"markdown"},"kind":"fragment","prefix":"AIPrompt","propertyKeys":["MDArtifact_Type","title","description","MDArtifact_Index","paths","tags"]},{"type":"LeetCode","dir":"LeetCode","contexts":[],"defaultEnabled":false,"writesFile":false,"multiBlock":false,"format":"leetcode","kind":"none","prefix":"LeetCode","propertyKeys":["MDArtifact_Type","leetcodeType","title","difficulty","status","algorithm","tags"]}]"#;
    assert_eq!(serde_json::to_string(&r["result"]["types"]).unwrap(), want);
}
