use crate::env::Env;
use crate::fault::Fault;
use crate::vm::ActRecord;
use crate::vm::stack::Stack;

pub fn sense(_stack: &mut Stack, _env: &mut dyn Env, _k: u8) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}

pub fn act(
    _stack: &mut Stack,
    _env: &mut dyn Env,
    _act: &mut Option<ActRecord>,
    _k: u8,
) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}

pub fn rand(_stack: &mut Stack, _env: &mut dyn Env) -> Result<(), Fault> {
    Err(Fault::BadOpcode)
}
