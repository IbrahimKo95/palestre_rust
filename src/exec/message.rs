use serde::Deserialize;
use serde_json::{Value, json};

use crate::SPEC_VERSION;
use crate::env::ActKind;
use crate::fault::Fault;
use crate::vm::TurnResult;

pub const PROTO: i64 = 1;
pub const SESSIONS_MAX: usize = 16;

#[derive(Deserialize)]
pub struct Open {
    pub proto: i64,
}

#[derive(Deserialize)]
pub struct Exec {
    pub session: String,
    pub mem: Vec<i64>,
    pub budget: i64,
}

#[derive(Deserialize)]
pub struct Sensed {
    pub value: Option<i64>,
    pub fault: Option<String>,
}

#[derive(Deserialize)]
pub struct Acted {
    pub ok: bool,
}

#[derive(Deserialize)]
pub struct Drew {
    pub value: i64,
}

pub fn ready() -> Vec<u8> {
    let message = json!({
        "proto": PROTO,
        "spec": "PBC1",
        "spec_version": SPEC_VERSION,
        "sessions_max": SESSIONS_MAX,
    });
    message.to_string().into_bytes()
}

pub fn session(session: &str, pbc_sha256: &str, code_len: usize) -> Vec<u8> {
    let message = json!({
        "session": session,
        "pbc_sha256": pbc_sha256,
        "code_len": code_len,
    });
    message.to_string().into_bytes()
}

pub fn sense(k: u8) -> Vec<u8> {
    json!({ "k": k }).to_string().into_bytes()
}

pub fn act(kind: ActKind, arg: i64) -> Vec<u8> {
    json!({ "kind": act_name(kind), "arg": arg })
        .to_string()
        .into_bytes()
}

pub fn rand() -> Vec<u8> {
    json!({}).to_string().into_bytes()
}

pub fn result(mem: &[i64; 256], turn: &TurnResult) -> Vec<u8> {
    let fault = match turn.fault {
        Some(fault) => json!(fault_name(fault)),
        None => Value::Null,
    };
    let act = match &turn.act {
        Some(record) => json!({
            "kind": act_name(record.kind),
            "arg": record.arg,
            "ok": record.ok,
        }),
        None => Value::Null,
    };
    let message = json!({
        "mem": mem.as_slice(),
        "gas_used": turn.gas_used,
        "fault": fault,
        "act": act,
        "trace": turn.trace,
    });
    message.to_string().into_bytes()
}

pub fn error(code: &str, message: &str) -> Vec<u8> {
    json!({ "code": code, "message": message })
        .to_string()
        .into_bytes()
}

pub fn is_valid_session(session: &str) -> bool {
    if session.is_empty() || session.len() > 64 {
        return false;
    }
    for c in session.chars() {
        if !(c.is_ascii_alphanumeric() || c == '_' || c == '-') {
            return false;
        }
    }
    true
}

pub fn act_name(kind: ActKind) -> &'static str {
    match kind {
        ActKind::Move => "MOVE",
        ActKind::Take => "TAKE",
        ActKind::Drop => "DROP",
        ActKind::Eat => "EAT",
    }
}

pub fn fault_name(fault: Fault) -> &'static str {
    match fault {
        Fault::BadHeader => "BadHeader",
        Fault::BadConst => "BadConst",
        Fault::BadOpcode => "BadOpcode",
        Fault::Truncated => "Truncated",
        Fault::PcOutOfRange => "PcOutOfRange",
        Fault::BadJump => "BadJump",
        Fault::StackUnderflow => "StackUnderflow",
        Fault::StackOverflow => "StackOverflow",
        Fault::CallStackOverflow => "CallStackOverflow",
        Fault::CallStackUnderflow => "CallStackUnderflow",
        Fault::OutOfGas => "OutOfGas",
        Fault::DivByZero => "DivByZero",
        Fault::OutOfBounds => "OutOfBounds",
        Fault::BadSensor => "BadSensor",
        Fault::BadAction => "BadAction",
        Fault::AlreadyActed => "AlreadyActed",
    }
}

pub fn runtime_fault_from_name(name: &str) -> Option<Fault> {
    let fault = match name {
        "BadConst" => Fault::BadConst,
        "BadOpcode" => Fault::BadOpcode,
        "Truncated" => Fault::Truncated,
        "PcOutOfRange" => Fault::PcOutOfRange,
        "BadJump" => Fault::BadJump,
        "StackUnderflow" => Fault::StackUnderflow,
        "StackOverflow" => Fault::StackOverflow,
        "CallStackOverflow" => Fault::CallStackOverflow,
        "CallStackUnderflow" => Fault::CallStackUnderflow,
        "OutOfGas" => Fault::OutOfGas,
        "DivByZero" => Fault::DivByZero,
        "OutOfBounds" => Fault::OutOfBounds,
        "BadSensor" => Fault::BadSensor,
        "BadAction" => Fault::BadAction,
        "AlreadyActed" => Fault::AlreadyActed,
        _ => return None,
    };
    Some(fault)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::ActRecord;

    fn parse(bytes: &[u8]) -> Value {
        serde_json::from_slice(bytes).unwrap()
    }

    #[test]
    fn ready_announces_the_spec_version() {
        let message = parse(&ready());
        assert_eq!(message["proto"], 1);
        assert_eq!(message["spec"], "PBC1");
        assert_eq!(message["spec_version"], SPEC_VERSION);
        assert_eq!(message["sessions_max"], 16);
    }

    #[test]
    fn result_without_action_nor_fault_has_nulls() {
        let turn = TurnResult {
            gas_used: 3,
            fault: None,
            act: None,
            trace: vec![1, 7],
        };
        let message = parse(&result(&[0; 256], &turn));
        assert_eq!(message["gas_used"], 3);
        assert_eq!(message["fault"], Value::Null);
        assert_eq!(message["act"], Value::Null);
        assert_eq!(message["trace"], json!([1, 7]));
        assert_eq!(message["mem"].as_array().unwrap().len(), 256);
    }

    #[test]
    fn result_with_action_and_fault() {
        let turn = TurnResult {
            gas_used: 26,
            fault: Some(Fault::AlreadyActed),
            act: Some(ActRecord {
                kind: ActKind::Take,
                arg: 0,
                ok: true,
            }),
            trace: Vec::new(),
        };
        let message = parse(&result(&[0; 256], &turn));
        assert_eq!(message["fault"], "AlreadyActed");
        assert_eq!(
            message["act"],
            json!({ "kind": "TAKE", "arg": 0, "ok": true })
        );
    }

    #[test]
    fn exec_is_read_from_json() {
        let exec: Exec =
            serde_json::from_str(r#"{"session":"1","mem":[0,5],"budget":1000}"#).unwrap();
        assert_eq!(exec.session, "1");
        assert_eq!(exec.mem, [0, 5]);
        assert_eq!(exec.budget, 1000);
    }

    #[test]
    fn sensed_carries_a_value_or_a_fault() {
        let with_value: Sensed = serde_json::from_str(r#"{"value":-1}"#).unwrap();
        assert_eq!(with_value.value, Some(-1));
        assert_eq!(with_value.fault, None);
        let with_fault: Sensed = serde_json::from_str(r#"{"fault":"BadSensor"}"#).unwrap();
        assert_eq!(with_fault.value, None);
        assert_eq!(with_fault.fault.as_deref(), Some("BadSensor"));
    }

    #[test]
    fn invalid_json_is_refused() {
        assert!(serde_json::from_str::<Open>("{").is_err());
        assert!(serde_json::from_str::<Open>(r#"{"proto":"un"}"#).is_err());
        assert!(serde_json::from_str::<Acted>(r#"{}"#).is_err());
    }

    #[test]
    fn session_must_be_1_to_64_allowed_characters() {
        assert!(is_valid_session("1"));
        assert!(is_valid_session("abc_DEF-09"));
        assert!(is_valid_session(&"a".repeat(64)));
        assert!(!is_valid_session(""));
        assert!(!is_valid_session(&"a".repeat(65)));
        assert!(!is_valid_session("a b"));
        assert!(!is_valid_session("é"));
    }

    #[test]
    fn every_runtime_fault_name_is_read_back() {
        let faults = [
            Fault::BadConst,
            Fault::BadOpcode,
            Fault::Truncated,
            Fault::PcOutOfRange,
            Fault::BadJump,
            Fault::StackUnderflow,
            Fault::StackOverflow,
            Fault::CallStackOverflow,
            Fault::CallStackUnderflow,
            Fault::OutOfGas,
            Fault::DivByZero,
            Fault::OutOfBounds,
            Fault::BadSensor,
            Fault::BadAction,
            Fault::AlreadyActed,
        ];
        for fault in faults {
            assert_eq!(runtime_fault_from_name(fault_name(fault)), Some(fault));
        }
    }

    #[test]
    fn load_fault_and_unknown_name_are_not_runtime_faults() {
        assert_eq!(runtime_fault_from_name("BadHeader"), None);
        assert_eq!(runtime_fault_from_name("Nope"), None);
    }
}
