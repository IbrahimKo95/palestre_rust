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

pub fn constant(stack: &mut Stack, constants: &[i64], k: u16) -> Result<(), Fault> {
    let value = constants.get(usize::from(k)).ok_or(Fault::BadConst)?;
    stack.push(*value)
}

pub fn pushi16(stack: &mut Stack, n: i16) -> Result<(), Fault> {
    stack.push(i64::from(n))
}

pub fn drop(stack: &mut Stack) -> Result<(), Fault> {
    stack.pop()?;
    Ok(())
}

pub fn dup(stack: &mut Stack) -> Result<(), Fault> {
    let a = stack.pop()?;
    stack.push(a)?;
    stack.push(a)
}

pub fn swap(stack: &mut Stack) -> Result<(), Fault> {
    let b = stack.pop()?;
    let a = stack.pop()?;
    stack.push(b)?;
    stack.push(a)
}

pub fn over(stack: &mut Stack) -> Result<(), Fault> {
    let b = stack.pop()?;
    let a = stack.pop()?;
    stack.push(a)?;
    stack.push(b)?;
    stack.push(a)
}

pub fn rot(stack: &mut Stack) -> Result<(), Fault> {
    let c = stack.pop()?;
    let b = stack.pop()?;
    let a = stack.pop()?;
    stack.push(b)?;
    stack.push(c)?;
    stack.push(a)
}

pub fn constx(stack: &mut Stack, constants: &[i64]) -> Result<(), Fault> {
    let k = stack.pop()?;
    let index = usize::try_from(k).map_err(|_| Fault::BadConst)?;
    let value = constants.get(index).ok_or(Fault::BadConst)?;
    stack.push(*value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stack_with(values: &[i64]) -> Stack {
        let mut stack = Stack::new();
        for value in values {
            stack.push(*value).unwrap();
        }
        stack
    }

    fn content(mut stack: Stack) -> Vec<i64> {
        let mut values = Vec::new();
        while let Ok(value) = stack.pop() {
            values.push(value);
        }
        values.reverse();
        values
    }

    #[test]
    fn stack_holds_64_values() {
        let mut stack = stack_with(&[1; 64]);
        assert_eq!(stack.push(1), Err(Fault::StackOverflow));
    }

    #[test]
    fn pop_on_empty_stack_underflows() {
        let mut stack = Stack::new();
        assert_eq!(stack.pop(), Err(Fault::StackUnderflow));
    }

    #[test]
    fn constant_reads_the_table() {
        let mut stack = Stack::new();
        constant(&mut stack, &[100, 200], 1).unwrap();
        assert_eq!(content(stack), [200]);
    }

    #[test]
    fn constant_outside_the_table_is_refused() {
        let mut stack = Stack::new();
        assert_eq!(constant(&mut stack, &[100], 1), Err(Fault::BadConst));
    }

    #[test]
    fn pushi16_keeps_the_sign() {
        let mut stack = Stack::new();
        pushi16(&mut stack, -5).unwrap();
        assert_eq!(content(stack), [-5]);
    }

    #[test]
    fn drop_removes_the_top() {
        let mut stack = stack_with(&[1, 2]);
        drop(&mut stack).unwrap();
        assert_eq!(content(stack), [1]);
    }

    #[test]
    fn dup_copies_the_top() {
        let mut stack = stack_with(&[1, 2]);
        dup(&mut stack).unwrap();
        assert_eq!(content(stack), [1, 2, 2]);
    }

    #[test]
    fn dup_on_full_stack_overflows() {
        let mut stack = stack_with(&[1; 64]);
        assert_eq!(dup(&mut stack), Err(Fault::StackOverflow));
    }

    #[test]
    fn swap_exchanges_the_two_top_values() {
        let mut stack = stack_with(&[1, 2]);
        swap(&mut stack).unwrap();
        assert_eq!(content(stack), [2, 1]);
    }

    #[test]
    fn over_copies_the_second_value() {
        let mut stack = stack_with(&[1, 2]);
        over(&mut stack).unwrap();
        assert_eq!(content(stack), [1, 2, 1]);
    }

    #[test]
    fn over_on_one_value_underflows() {
        let mut stack = stack_with(&[1]);
        assert_eq!(over(&mut stack), Err(Fault::StackUnderflow));
    }

    #[test]
    fn rot_moves_the_third_value_to_the_top() {
        let mut stack = stack_with(&[1, 2, 3]);
        rot(&mut stack).unwrap();
        assert_eq!(content(stack), [2, 3, 1]);
    }

    #[test]
    fn rot_on_two_values_underflows() {
        let mut stack = stack_with(&[1, 2]);
        assert_eq!(rot(&mut stack), Err(Fault::StackUnderflow));
    }

    #[test]
    fn constx_takes_the_index_from_the_stack() {
        let mut stack = stack_with(&[1]);
        constx(&mut stack, &[100, 200]).unwrap();
        assert_eq!(content(stack), [200]);
    }

    #[test]
    fn constx_outside_the_table_is_refused() {
        for index in [-1, 1, 65536] {
            let mut stack = stack_with(&[index]);
            assert_eq!(constx(&mut stack, &[100]), Err(Fault::BadConst));
        }
    }

    #[test]
    fn constx_on_empty_stack_underflows() {
        let mut stack = Stack::new();
        assert_eq!(constx(&mut stack, &[100]), Err(Fault::StackUnderflow));
    }
}
