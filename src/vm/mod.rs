pub mod arithmetic;
pub mod control;
pub mod host;
pub mod memory;
pub mod stack;

use crate::env::{ActKind, Env};
use crate::fault::Fault;
use crate::pbc::Program;
use crate::vm::stack::Stack;

const HALT: u8 = 0x00;
const CONST: u8 = 0x01;
const PUSHI16: u8 = 0x02;
const DROP: u8 = 0x03;
const DUP: u8 = 0x04;
const SWAP: u8 = 0x05;
const OVER: u8 = 0x06;
const ROT: u8 = 0x07;
const CONSTX: u8 = 0x08;

const JUMPDEST: u8 = 0x43;

const GAS: u8 = 0x71;
const TRACE: u8 = 0xF0;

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
    program: &Program,
    _mem: &mut [i64; 256],
    budget: u16,
    _env: &mut dyn Env,
) -> TurnResult {
    let mut result = TurnResult {
        gas_used: 0,
        fault: None,
        act: None,
        trace: Vec::with_capacity(usize::from(budget)),
    };
    result.fault = run_until_halt(program, u32::from(budget), &mut result).err();
    result
}

fn run_until_halt(program: &Program, budget: u32, result: &mut TurnResult) -> Result<(), Fault> {
    let code = &program.code;
    let mut stack = Stack::new();
    let mut pc = 0;

    loop {
        let opcode = *code.get(pc).ok_or(Fault::PcOutOfRange)?;
        let cost = gas_cost(opcode).ok_or(Fault::BadOpcode)?;
        let size = operand_size(opcode);
        let operand = read_operand(code, pc + 1, size)?;

        let gas_left = budget - result.gas_used;
        if cost > gas_left {
            return Err(Fault::OutOfGas);
        }
        result.gas_used += cost;

        pc += 1 + size;

        match opcode {
            HALT => return Ok(()),
            CONST => stack::constant(&mut stack, &program.constants, operand)?,
            PUSHI16 => stack::pushi16(&mut stack, operand as i16)?,
            DROP => stack::drop(&mut stack)?,
            DUP => stack::dup(&mut stack)?,
            SWAP => stack::swap(&mut stack)?,
            OVER => stack::over(&mut stack)?,
            ROT => stack::rot(&mut stack)?,
            CONSTX => stack::constx(&mut stack, &program.constants)?,
            GAS => stack.push(i64::from(budget - result.gas_used))?,
            TRACE => result.trace.push(stack.pop()?),
            _ => return Err(Fault::BadOpcode),
        }
    }
}

fn gas_cost(opcode: u8) -> Option<u32> {
    let cost = match opcode {
        HALT => 0,
        CONST => 1,
        PUSHI16 => 1,
        DROP => 1,
        DUP => 1,
        SWAP => 1,
        OVER => 1,
        ROT => 1,
        CONSTX => 2,
        GAS => 2,
        TRACE => 1,
        _ => return None,
    };
    Some(cost)
}

fn operand_size(opcode: u8) -> usize {
    match opcode {
        CONST | PUSHI16 => 2,
        _ => 0,
    }
}

fn read_operand(code: &[u8], start: usize, size: usize) -> Result<u16, Fault> {
    match code.get(start..start + size) {
        Some([]) => Ok(0),
        Some([high, low]) => Ok(u16::from_be_bytes([*high, *low])),
        _ => Err(Fault::Truncated),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeEnv;

    impl Env for FakeEnv {
        fn sense(&mut self, _k: u8) -> Result<i64, Fault> {
            Ok(1)
        }

        fn act(&mut self, _kind: ActKind, _arg: i64) -> bool {
            true
        }

        fn rand(&mut self) -> i64 {
            42
        }
    }

    fn run_with_constants(constants: &[i64], code: &[u8], budget: u16) -> TurnResult {
        let program = Program {
            constants: constants.to_vec(),
            code: code.to_vec(),
        };
        run_turn(&program, &mut [0; 256], budget, &mut FakeEnv)
    }

    fn run(code: &[u8], budget: u16) -> TurnResult {
        run_with_constants(&[], code, budget)
    }

    #[test]
    fn stack_instructions_run_in_order() {
        let code = [
            PUSHI16, 0, 2, PUSHI16, 0, 5, OVER, TRACE, SWAP, TRACE, DUP, TRACE, TRACE, HALT,
        ];
        let result = run(&code, 1000);
        assert_eq!(result.fault, None);
        assert_eq!(result.gas_used, 9);
        assert_eq!(result.trace, [2, 2, 5, 5]);
    }

    #[test]
    fn constx_reads_the_constant_table() {
        let code = [PUSHI16, 0, 1, CONSTX, TRACE, HALT];
        let result = run_with_constants(&[100, 200], &code, 1000);
        assert_eq!(result.fault, None);
        assert_eq!(result.gas_used, 4);
        assert_eq!(result.trace, [200]);
    }

    #[test]
    fn halt_is_free_even_without_gas_left() {
        let result = run(&[PUSHI16, 0, 1, HALT], 1);
        assert_eq!(result.fault, None);
        assert_eq!(result.gas_used, 1);
    }

    #[test]
    fn truncated_is_detected_before_the_gas() {
        let result = run(&[PUSHI16, 0, 1, PUSHI16, 0], 1);
        assert_eq!(result.fault, Some(Fault::Truncated));
        assert_eq!(result.gas_used, 1);
    }

    #[test]
    fn case_004_decode_unknown_opcode() {
        let result = run(&[PUSHI16, 0, 1, TRACE, 0x99, HALT], 1000);
        assert_eq!(result.fault, Some(Fault::BadOpcode));
        assert_eq!(result.gas_used, 2);
        assert_eq!(result.trace, [1]);
    }

    #[test]
    fn case_007_decode_pc_past_end() {
        let result = run(&[PUSHI16, 0, 5, TRACE, PUSHI16, 0, 9], 1000);
        assert_eq!(result.fault, Some(Fault::PcOutOfRange));
        assert_eq!(result.gas_used, 3);
        assert_eq!(result.trace, [5]);
    }

    #[test]
    fn case_008_stack_overflow() {
        let result = run(&[PUSHI16, 0, 1].repeat(65), 1000);
        assert_eq!(result.fault, Some(Fault::StackOverflow));
        assert_eq!(result.gas_used, 65);
    }

    #[test]
    fn case_026_fault_gas_before_execution() {
        let result = run(&[PUSHI16, 0, 1].repeat(65), 64);
        assert_eq!(result.fault, Some(Fault::OutOfGas));
        assert_eq!(result.gas_used, 64);
    }

    #[test]
    fn case_046_stack_rot_turns_three_deep() {
        let code = [
            PUSHI16, 0, 1, PUSHI16, 0, 2, PUSHI16, 0, 3, ROT, TRACE, TRACE, TRACE, HALT,
        ];
        let result = run(&code, 1000);
        assert_eq!(result.fault, None);
        assert_eq!(result.gas_used, 7);
        assert_eq!(result.trace, [1, 3, 2]);
    }

    #[test]
    fn case_055_gas_reports_what_is_left_after_its_charge() {
        let code = [
            GAS, TRACE, GAS, TRACE, PUSHI16, 0, 0, DROP, GAS, TRACE, HALT,
        ];
        let result = run(&code, 1000);
        assert_eq!(result.fault, None);
        assert_eq!(result.gas_used, 11);
        assert_eq!(result.trace, [998, 995, 990]);
    }
}
