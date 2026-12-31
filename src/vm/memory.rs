use crate::fault::Fault;
use crate::vm::stack::Stack;

pub fn loadx(_stack: &mut Stack, _mem: &[i64; 256]) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}

pub fn storex(_stack: &mut Stack, _mem: &mut [i64; 256]) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}

pub fn load(_stack: &mut Stack, _mem: &[i64; 256], _k: u8) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}

pub fn store(_stack: &mut Stack, _mem: &mut [i64; 256], _k: u8) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}
