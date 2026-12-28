pub mod arithmetic;
pub mod control;
pub mod host;
pub mod memory;
pub mod stack;

use crate::env::{ActKind, Env};
use crate::fault::Fault;
use crate::pbc::Program;

const JUMPDEST: u8 = 0x43;

pub struct ActRecord {
    pub kind: ActKind,
    pub arg: i64,
    pub ok: bool,
}

pub struct TurnResult {
    pub gas_used: u32,
    pub fault: Option<Fault>,
    pub act: Option<ActRecord>,
    pub trace: Vec<i64>,
}

pub fn run_turn(
    _program: &Program,
    _mem: &mut [i64; 256],
    _budget: u16,
    _env: &mut dyn Env,
) -> TurnResult {
    TurnResult {
        gas_used: 0,
        fault: None,
        act: None,
        trace: Vec::new(),
    }
}
