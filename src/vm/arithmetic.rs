use crate::fault::Fault;
use crate::vm::stack::Stack;

pub fn add(_stack: &mut Stack) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}

pub fn sub(_stack: &mut Stack) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}

pub fn mul(_stack: &mut Stack) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}

pub fn div(_stack: &mut Stack) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}

pub fn modulo(_stack: &mut Stack) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}

pub fn neg(_stack: &mut Stack) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}

pub fn eq(_stack: &mut Stack) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}

pub fn lt(_stack: &mut Stack) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}

pub fn gt(_stack: &mut Stack) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}

pub fn not(_stack: &mut Stack) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}

pub fn and(_stack: &mut Stack) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}

pub fn or(_stack: &mut Stack) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}

pub fn xor(_stack: &mut Stack) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}

pub fn shl(_stack: &mut Stack) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}

pub fn shr(_stack: &mut Stack) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}

pub fn bnot(_stack: &mut Stack) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}

pub fn sar(_stack: &mut Stack) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}
