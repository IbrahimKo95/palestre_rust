use crate::fault::Fault;
use crate::vm::JUMPDEST;
use crate::vm::stack::Stack;

pub struct CallStack {
    addresses: [usize; 16],
    len: usize,
}

impl CallStack {
    pub fn new() -> CallStack {
        CallStack {
            addresses: [0; 16],
            len: 0,
        }
    }

    pub fn push(&mut self, address: usize) -> Result<(), Fault> {
        if self.len == self.addresses.len() {
            return Err(Fault::CallStackOverflow);
        }
        self.addresses[self.len] = address;
        self.len += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Result<usize, Fault> {
        if self.len == 0 {
            return Err(Fault::CallStackUnderflow);
        }
        self.len -= 1;
        Ok(self.addresses[self.len])
    }
}

impl Default for CallStack {
    fn default() -> CallStack {
        CallStack::new()
    }
}

fn check_target(code: &[u8], target: i64) -> Result<usize, Fault> {
    let address = usize::try_from(target).map_err(|_| Fault::BadJump)?;
    if code.get(address) == Some(&JUMPDEST) {
        Ok(address)
    } else {
        Err(Fault::BadJump)
    }
}

pub fn jmp(code: &[u8], next: usize, d: i16) -> Result<usize, Fault> {
    check_target(code, next as i64 + i64::from(d))
}

pub fn jz(stack: &mut Stack, code: &[u8], next: usize, d: i16) -> Result<usize, Fault> {
    if stack.pop()? == 0 {
        jmp(code, next, d)
    } else {
        Ok(next)
    }
}

pub fn jnz(stack: &mut Stack, code: &[u8], next: usize, d: i16) -> Result<usize, Fault> {
    if stack.pop()? != 0 {
        jmp(code, next, d)
    } else {
        Ok(next)
    }
}

pub fn jmpx(stack: &mut Stack, code: &[u8]) -> Result<usize, Fault> {
    let target = stack.pop()?;
    check_target(code, target)
}

pub fn call(calls: &mut CallStack, code: &[u8], next: usize, d: i16) -> Result<usize, Fault> {
    calls.push(next)?;
    jmp(code, next, d)
}

pub fn ret(calls: &mut CallStack) -> Result<usize, Fault> {
    calls.pop()
}

pub fn callx(
    stack: &mut Stack,
    calls: &mut CallStack,
    code: &[u8],
    next: usize,
) -> Result<usize, Fault> {
    let target = stack.pop()?;
    calls.push(next)?;
    check_target(code, target)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CODE: [u8; 6] = [0, 0, JUMPDEST, 0, 0, JUMPDEST];

    fn stack_with(value: i64) -> Stack {
        let mut stack = Stack::new();
        stack.push(value).unwrap();
        stack
    }

    #[test]
    fn jmp_starts_from_the_next_instruction() {
        assert_eq!(jmp(&CODE, 3, 2), Ok(5));
        assert_eq!(jmp(&CODE, 3, -1), Ok(2));
    }

    #[test]
    fn jmp_outside_the_code_is_refused() {
        assert_eq!(jmp(&CODE, 3, 3), Err(Fault::BadJump));
        assert_eq!(jmp(&CODE, 3, -4), Err(Fault::BadJump));
    }

    #[test]
    fn jmp_without_jumpdest_is_refused() {
        assert_eq!(jmp(&CODE, 3, 1), Err(Fault::BadJump));
    }

    #[test]
    fn jz_jumps_only_on_zero() {
        assert_eq!(jz(&mut stack_with(0), &CODE, 3, 2), Ok(5));
        assert_eq!(jz(&mut stack_with(7), &CODE, 3, 2), Ok(3));
    }

    #[test]
    fn jnz_jumps_only_on_non_zero() {
        assert_eq!(jnz(&mut stack_with(7), &CODE, 3, 2), Ok(5));
        assert_eq!(jnz(&mut stack_with(0), &CODE, 3, 2), Ok(3));
    }

    #[test]
    fn target_is_not_checked_when_there_is_no_jump() {
        assert_eq!(jz(&mut stack_with(7), &CODE, 3, 1000), Ok(3));
        assert_eq!(jnz(&mut stack_with(0), &CODE, 3, 1000), Ok(3));
    }

    #[test]
    fn jmpx_target_is_absolute() {
        assert_eq!(jmpx(&mut stack_with(5), &CODE), Ok(5));
    }

    #[test]
    fn jmpx_bad_target_is_refused() {
        for target in [-1, 0, 6, i64::MAX] {
            assert_eq!(jmpx(&mut stack_with(target), &CODE), Err(Fault::BadJump));
        }
    }

    #[test]
    fn ret_goes_back_after_the_call() {
        let mut calls = CallStack::new();
        assert_eq!(call(&mut calls, &CODE, 3, 2), Ok(5));
        assert_eq!(ret(&mut calls), Ok(3));
    }

    #[test]
    fn ret_goes_back_after_callx() {
        let mut calls = CallStack::new();
        assert_eq!(callx(&mut stack_with(5), &mut calls, &CODE, 1), Ok(5));
        assert_eq!(ret(&mut calls), Ok(1));
    }

    #[test]
    fn seventeenth_call_overflows() {
        let mut calls = CallStack::new();
        for _ in 0..16 {
            call(&mut calls, &CODE, 3, 2).unwrap();
        }
        assert_eq!(call(&mut calls, &CODE, 3, 2), Err(Fault::CallStackOverflow));
    }

    #[test]
    fn ret_without_call_underflows() {
        assert_eq!(ret(&mut CallStack::new()), Err(Fault::CallStackUnderflow));
    }
}
