use crate::fault::Fault;

pub struct Stack {
    data: [i64; 64],
    len: usize,
}

impl Stack {
    pub fn new() -> Stack {
        Stack {
            data: [0; 64],
            len: 0,
        }
    }

    pub fn push(&mut self, value: i64) -> Result<(), Fault> {
        if self.len == self.data.len() {
            return Err(Fault::StackOverflow);
        }
        self.data[self.len] = value;
        self.len += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Result<i64, Fault> {
        if self.len == 0 {
            return Err(Fault::StackUnderflow);
        }
        self.len -= 1;
        Ok(self.data[self.len])
    }
}

impl Default for Stack {
    fn default() -> Stack {
        Stack::new()
    }
}
