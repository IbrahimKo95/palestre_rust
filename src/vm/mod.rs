pub mod arithmetic;
pub mod control;
pub mod host;
pub mod memory;
pub mod stack;

use crate::env::{ActKind, Env};
use crate::fault::Fault;
use crate::pbc::Program;
use crate::vm::control::CallStack;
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

const ADD: u8 = 0x10;
const SUB: u8 = 0x11;
const MUL: u8 = 0x12;
const DIV: u8 = 0x13;
const MOD: u8 = 0x14;
const NEG: u8 = 0x15;

const EQ: u8 = 0x20;
const LT: u8 = 0x21;
const GT: u8 = 0x22;
const NOT: u8 = 0x23;
const AND: u8 = 0x24;
const OR: u8 = 0x25;
const XOR: u8 = 0x26;
const SHL: u8 = 0x27;
const SHR: u8 = 0x28;
const BNOT: u8 = 0x29;
const SAR: u8 = 0x2D;

const LOADX: u8 = 0x30;
const STOREX: u8 = 0x31;
const LOAD: u8 = 0x32;
const STORE: u8 = 0x33;

const JMP: u8 = 0x40;
const JZ: u8 = 0x41;
const JNZ: u8 = 0x42;
const JUMPDEST: u8 = 0x43;
const JMPX: u8 = 0x44;

const CALL: u8 = 0x50;
const RETURN: u8 = 0x51;
const CALLX: u8 = 0x52;

const SENSE: u8 = 0x60;
const ACT: u8 = 0x61;
const RAND: u8 = 0x70;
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
    mem: &mut [i64; 256],
    budget: u16,
    env: &mut dyn Env,
) -> TurnResult {
    let mut result = TurnResult {
        gas_used: 0,
        fault: None,
        act: None,
        trace: Vec::with_capacity(usize::from(budget)),
    };
    result.fault = run_until_halt(program, mem, u32::from(budget), env, &mut result).err();
    result
}

fn run_until_halt(
    program: &Program,
    mem: &mut [i64; 256],
    budget: u32,
    env: &mut dyn Env,
    result: &mut TurnResult,
) -> Result<(), Fault> {
    let code = &program.code;
    let mut stack = Stack::new();
    let mut calls = CallStack::new();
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

            ADD => arithmetic::add(&mut stack)?,
            SUB => arithmetic::sub(&mut stack)?,
            MUL => arithmetic::mul(&mut stack)?,
            DIV => arithmetic::div(&mut stack)?,
            MOD => arithmetic::modulo(&mut stack)?,
            NEG => arithmetic::neg(&mut stack)?,

            EQ => arithmetic::eq(&mut stack)?,
            LT => arithmetic::lt(&mut stack)?,
            GT => arithmetic::gt(&mut stack)?,
            NOT => arithmetic::not(&mut stack)?,
            AND => arithmetic::and(&mut stack)?,
            OR => arithmetic::or(&mut stack)?,
            XOR => arithmetic::xor(&mut stack)?,
            SHL => arithmetic::shl(&mut stack)?,
            SHR => arithmetic::shr(&mut stack)?,
            BNOT => arithmetic::bnot(&mut stack)?,
            SAR => arithmetic::sar(&mut stack)?,

            LOADX => memory::loadx(&mut stack, mem)?,
            STOREX => memory::storex(&mut stack, mem)?,
            LOAD => memory::load(&mut stack, mem, operand as u8)?,
            STORE => memory::store(&mut stack, mem, operand as u8)?,

            JMP => pc = control::jmp(code, pc, operand as i16)?,
            JZ => pc = control::jz(&mut stack, code, pc, operand as i16)?,
            JNZ => pc = control::jnz(&mut stack, code, pc, operand as i16)?,
            JUMPDEST => {}
            JMPX => pc = control::jmpx(&mut stack, code)?,

            CALL => pc = control::call(&mut calls, code, pc, operand as i16)?,
            RETURN => pc = control::ret(&mut calls)?,
            CALLX => pc = control::callx(&mut stack, &mut calls, code, pc)?,

            SENSE => host::sense(&mut stack, env, operand as u8)?,
            ACT => host::act(&mut stack, env, &mut result.act, operand as u8)?,
            RAND => host::rand(&mut stack, env)?,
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

        ADD => 2,
        SUB => 2,
        MUL => 2,
        DIV => 7,
        MOD => 7,
        NEG => 2,

        EQ => 2,
        LT => 2,
        GT => 2,
        NOT => 2,
        AND => 2,
        OR => 2,
        XOR => 4,
        SHL => 3,
        SHR => 6,
        BNOT => 2,
        SAR => 6,

        LOADX => 4,
        STOREX => 5,
        LOAD => 3,
        STORE => 4,

        JMP => 2,
        JZ => 2,
        JNZ => 2,
        JUMPDEST => 1,
        JMPX => 3,

        CALL => 6,
        RETURN => 4,
        CALLX => 7,

        SENSE => 8,
        ACT => 12,
        RAND => 5,
        GAS => 2,
        TRACE => 1,
        _ => return None,
    };
    Some(cost)
}

fn operand_size(opcode: u8) -> usize {
    match opcode {
        CONST | PUSHI16 | JMP | JZ | JNZ | CALL => 2,
        LOAD | STORE | SENSE | ACT => 1,
        _ => 0,
    }
}

fn read_operand(code: &[u8], start: usize, size: usize) -> Result<u16, Fault> {
    match code.get(start..start + size) {
        Some([]) => Ok(0),
        Some([byte]) => Ok(u16::from(*byte)),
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
    fn exactly_43_opcodes_are_known() {
        let known = (0..=255).filter(|opcode| gas_cost(*opcode).is_some());
        assert_eq!(known.count(), 43);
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
    fn jz_and_jnz_skip_the_halt() {
        let code = [
            PUSHI16, 0, 0, JZ, 0, 1, HALT, JUMPDEST, PUSHI16, 0, 1, JNZ, 0, 1, HALT, JUMPDEST,
            PUSHI16, 0, 7, TRACE, HALT,
        ];
        let result = run(&code, 1000);
        assert_eq!(result.fault, None);
        assert_eq!(result.gas_used, 10);
        assert_eq!(result.trace, [7]);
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
    fn case_006_decode_jump_into_operand() {
        let result = run(&[JMP, 0, 2, PUSHI16, 0, JUMPDEST, HALT], 1000);
        assert_eq!(result.fault, None);
        assert_eq!(result.gas_used, 3);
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
    fn case_015_gas_loop_runs_out() {
        let code = [JUMPDEST, PUSHI16, 0, 1, DROP, JMP, 0xFF, 0xF8];
        let result = run(&code, 14);
        assert_eq!(result.fault, Some(Fault::OutOfGas));
        assert_eq!(result.gas_used, 13);
    }

    #[test]
    fn case_023_call_stack_overflow() {
        let code = [CALL, 0, 1, HALT, JUMPDEST, CALL, 0xFF, 0xFC, RETURN];
        let result = run(&code, 1000);
        assert_eq!(result.fault, Some(Fault::CallStackOverflow));
        assert_eq!(result.gas_used, 118);
    }

    #[test]
    fn case_024_call_return_without_a_frame() {
        let code = [CALL, 0, 1, RETURN, JUMPDEST, PUSHI16, 0, 7, TRACE, RETURN];
        let result = run(&code, 1000);
        assert_eq!(result.fault, Some(Fault::CallStackUnderflow));
        assert_eq!(result.gas_used, 17);
        assert_eq!(result.trace, [7]);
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
    fn case_051_jump_jmpx_target_is_absolute() {
        let code = [PUSHI16, 0, 4, JMPX, JUMPDEST, PUSHI16, 0, 7, TRACE, HALT];
        let result = run(&code, 1000);
        assert_eq!(result.fault, None);
        assert_eq!(result.gas_used, 7);
        assert_eq!(result.trace, [7]);
    }

    #[test]
    fn case_054_call_callx_returns_like_call() {
        let code = [
            CONST, 0, 0, CALLX, TRACE, HALT, JUMPDEST, PUSHI16, 0, 42, RETURN,
        ];
        let result = run_with_constants(&[6], &code, 1000);
        assert_eq!(result.fault, None);
        assert_eq!(result.gas_used, 15);
        assert_eq!(result.trace, [42]);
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
