use crate::fault::Fault;

pub struct Program {
    pub constants: Vec<i64>,
    pub code: Vec<u8>,
}

pub fn load(_bytes: &[u8]) -> Result<Program, Fault> {
    Ok(Program {
        constants: Vec::new(),
        code: vec![0x00],
    })
}
