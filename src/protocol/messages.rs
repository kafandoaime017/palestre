//! Charges JSON de l'annexe K ; la trame SUBMIT reste en octets bruts.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::execution::{ActionAttempt, ActionKind, ExecutionResult, MEMORY_SIZE};
use crate::pbc::Fault;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    BadFrame,
    BadProto,
    BadProgram,
    TooManySessions,
    NoSuchSession,
    BadMemory,
    BadBudget,
    UnexpectedMessage,
}

impl ErrorCode {
    pub fn closes_connection(self) -> bool {
        !matches!(self, Self::TooManySessions | Self::NoSuchSession)
    }
}

#[derive(Debug, Serialize)]
pub struct ErrorPayload {
    pub code: ErrorCode,
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct Open {
    pub proto: u64,
    pub client: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Ready {
    pub proto: u8,
    pub spec: &'static str,
    pub spec_version: &'static str,
    pub sessions_max: usize,
}

#[derive(Debug, Serialize)]
pub struct Session {
    pub session: String,
    pub pbc_sha256: String,
    pub code_len: usize,
}

#[derive(Debug, Deserialize)]
pub struct Exec {
    pub session: String,
    pub mem: Value,
    pub budget: Value,
}

impl Exec {
    pub fn validate(&self) -> Result<([i64; MEMORY_SIZE], u16), ErrorCode> {
        if !valid_session(&self.session) {
            return Err(ErrorCode::BadFrame);
        }
        let array = self.mem.as_array().ok_or(ErrorCode::BadMemory)?;
        if array.len() != MEMORY_SIZE {
            return Err(ErrorCode::BadMemory);
        }
        let mut mem = [0; MEMORY_SIZE];
        for (destination, value) in mem.iter_mut().zip(array) {
            *destination = value.as_i64().ok_or(ErrorCode::BadMemory)?;
        }
        let budget = self.budget.as_u64().ok_or(ErrorCode::BadBudget)?;
        let budget = u16::try_from(budget).map_err(|_| ErrorCode::BadBudget)?;
        if budget == 0 {
            return Err(ErrorCode::BadBudget);
        }
        Ok((mem, budget))
    }
}

pub fn valid_session(value: &str) -> bool {
    (1..=64).contains(&value.len())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

#[derive(Debug, Serialize)]
pub struct Sense {
    pub k: u8,
}

#[derive(Debug, Serialize)]
pub struct Act {
    pub kind: ActionKind,
    pub arg: i64,
}

#[derive(Debug, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum Sensed {
    Value { value: i64 },
    Fault { fault: String },
}

impl Sensed {
    pub fn validate(self) -> Result<Result<i64, Fault>, ErrorCode> {
        match self {
            Self::Value { value } => Ok(Ok(value)),
            Self::Fault { fault } => execution_fault(&fault).map(Err).ok_or(ErrorCode::BadFrame),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct Acted {
    pub ok: bool,
}

#[derive(Debug, Deserialize)]
pub struct Drew {
    pub value: i64,
}

#[derive(Debug, Serialize)]
pub struct ResultPayload {
    pub mem: Vec<i64>,
    pub gas_used: u16,
    pub fault: Option<String>,
    pub act: Option<ActionAttempt>,
    pub trace: Vec<i64>,
}

impl From<ExecutionResult> for ResultPayload {
    fn from(result: ExecutionResult) -> Self {
        Self {
            mem: result.mem.to_vec(),
            gas_used: result.gas_used,
            fault: result.fault.map(|fault| fault.to_string()),
            act: result.act,
            trace: result.trace,
        }
    }
}

fn execution_fault(name: &str) -> Option<Fault> {
    match name {
        "BadConst" => Some(Fault::BadConst),
        "BadOpcode" => Some(Fault::BadOpcode),
        "Truncated" => Some(Fault::Truncated),
        "PcOutOfRange" => Some(Fault::PcOutOfRange),
        "BadJump" => Some(Fault::BadJump),
        "StackUnderflow" => Some(Fault::StackUnderflow),
        "StackOverflow" => Some(Fault::StackOverflow),
        "CallStackOverflow" => Some(Fault::CallStackOverflow),
        "CallStackUnderflow" => Some(Fault::CallStackUnderflow),
        "OutOfGas" => Some(Fault::OutOfGas),
        "DivByZero" => Some(Fault::DivByZero),
        "OutOfBounds" => Some(Fault::OutOfBounds),
        "BadSensor" => Some(Fault::BadSensor),
        "BadAction" => Some(Fault::BadAction),
        "AlreadyActed" => Some(Fault::AlreadyActed),
        _ => None,
    }
}
