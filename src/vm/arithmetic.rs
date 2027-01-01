use crate::fault::Fault;
use crate::vm::stack::Stack;

pub fn add(stack: &mut Stack) -> Result<(), Fault> {
    let b = stack.pop()?;
    let a = stack.pop()?;
    stack.push(a.wrapping_add(b))
}

pub fn sub(stack: &mut Stack) -> Result<(), Fault> {
    let b = stack.pop()?;
    let a = stack.pop()?;
    stack.push(a.wrapping_sub(b))
}

pub fn mul(stack: &mut Stack) -> Result<(), Fault> {
    let b = stack.pop()?;
    let a = stack.pop()?;
    stack.push(a.wrapping_mul(b))
}

pub fn div(stack: &mut Stack) -> Result<(), Fault> {
    let b = stack.pop()?;
    let a = stack.pop()?;
    if b == 0 {
        return Err(Fault::DivByZero);
    }
    stack.push(a.wrapping_div(b))
}

pub fn modulo(stack: &mut Stack) -> Result<(), Fault> {
    let b = stack.pop()?;
    let a = stack.pop()?;
    if b == 0 {
        return Err(Fault::DivByZero);
    }
    stack.push(a.wrapping_rem(b))
}

pub fn neg(stack: &mut Stack) -> Result<(), Fault> {
    let a = stack.pop()?;
    stack.push(a.wrapping_neg())
}

pub fn eq(stack: &mut Stack) -> Result<(), Fault> {
    let b = stack.pop()?;
    let a = stack.pop()?;
    if a == b { stack.push(1) } else { stack.push(0) }
}

pub fn lt(stack: &mut Stack) -> Result<(), Fault> {
    let b = stack.pop()?;
    let a = stack.pop()?;
    if a < b { stack.push(1) } else { stack.push(0) }
}

pub fn gt(stack: &mut Stack) -> Result<(), Fault> {
    let b = stack.pop()?;
    let a = stack.pop()?;
    if a > b { stack.push(1) } else { stack.push(0) }
}

pub fn not(stack: &mut Stack) -> Result<(), Fault> {
    let a = stack.pop()?;
    if a == 0 { stack.push(1) } else { stack.push(0) }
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

    #[test]
    fn add_gives_the_sum() {
        let mut stack = stack_with(&[2, 3]);
        add(&mut stack).unwrap();
        assert_eq!(stack.pop(), Ok(5));
        assert_eq!(stack.pop(), Err(Fault::StackUnderflow));
    }

    #[test]
    fn add_wraps_on_overflow() {
        let mut stack = stack_with(&[i64::MAX, 1]);
        add(&mut stack).unwrap();
        assert_eq!(stack.pop(), Ok(i64::MIN));
    }

    #[test]
    fn sub_removes_the_top_from_the_second_value() {
        let mut stack = stack_with(&[10, 3]);
        sub(&mut stack).unwrap();
        assert_eq!(stack.pop(), Ok(7));
        assert_eq!(stack.pop(), Err(Fault::StackUnderflow));
    }

    #[test]
    fn sub_wraps_on_overflow() {
        let mut stack = stack_with(&[i64::MIN, 1]);
        sub(&mut stack).unwrap();
        assert_eq!(stack.pop(), Ok(i64::MAX));
    }

    #[test]
    fn mul_gives_the_product() {
        let mut stack = stack_with(&[-4, 5]);
        mul(&mut stack).unwrap();
        assert_eq!(stack.pop(), Ok(-20));
        assert_eq!(stack.pop(), Err(Fault::StackUnderflow));
    }

    #[test]
    fn mul_wraps_on_overflow() {
        let mut stack = stack_with(&[i64::MAX, 2]);
        mul(&mut stack).unwrap();
        assert_eq!(stack.pop(), Ok(-2));
    }

    #[test]
    fn div_truncates_toward_zero() {
        let mut stack = stack_with(&[-7, 2]);
        div(&mut stack).unwrap();
        assert_eq!(stack.pop(), Ok(-3));
        assert_eq!(stack.pop(), Err(Fault::StackUnderflow));
    }

    #[test]
    fn div_of_the_minimum_by_minus_one_wraps() {
        let mut stack = stack_with(&[i64::MIN, -1]);
        div(&mut stack).unwrap();
        assert_eq!(stack.pop(), Ok(i64::MIN));
    }

    #[test]
    fn modulo_keeps_the_sign_of_the_dividend() {
        let mut stack = stack_with(&[-7, 2]);
        modulo(&mut stack).unwrap();
        assert_eq!(stack.pop(), Ok(-1));
        assert_eq!(stack.pop(), Err(Fault::StackUnderflow));

        let mut stack = stack_with(&[7, -2]);
        modulo(&mut stack).unwrap();
        assert_eq!(stack.pop(), Ok(1));
    }

    #[test]
    fn modulo_of_the_minimum_by_minus_one_is_zero() {
        let mut stack = stack_with(&[i64::MIN, -1]);
        modulo(&mut stack).unwrap();
        assert_eq!(stack.pop(), Ok(0));
    }

    #[test]
    fn dividing_by_zero_is_refused() {
        assert_eq!(div(&mut stack_with(&[5, 0])), Err(Fault::DivByZero));
        assert_eq!(modulo(&mut stack_with(&[5, 0])), Err(Fault::DivByZero));
    }

    #[test]
    fn neg_changes_the_sign() {
        let mut stack = stack_with(&[5]);
        neg(&mut stack).unwrap();
        assert_eq!(stack.pop(), Ok(-5));
        assert_eq!(stack.pop(), Err(Fault::StackUnderflow));
    }

    #[test]
    fn neg_of_the_minimum_wraps() {
        let mut stack = stack_with(&[i64::MIN]);
        neg(&mut stack).unwrap();
        assert_eq!(stack.pop(), Ok(i64::MIN));
    }

    #[test]
    fn eq_gives_1_only_for_equal_values() {
        let mut stack = stack_with(&[4, 4]);
        eq(&mut stack).unwrap();
        assert_eq!(stack.pop(), Ok(1));
        assert_eq!(stack.pop(), Err(Fault::StackUnderflow));

        let mut stack = stack_with(&[4, 5]);
        eq(&mut stack).unwrap();
        assert_eq!(stack.pop(), Ok(0));
    }

    #[test]
    fn lt_compares_the_second_value_with_the_top() {
        for (a, b, expected) in [(-1, 1, 1), (1, -1, 0), (3, 3, 0)] {
            let mut stack = stack_with(&[a, b]);
            lt(&mut stack).unwrap();
            assert_eq!(stack.pop(), Ok(expected));
            assert_eq!(stack.pop(), Err(Fault::StackUnderflow));
        }
    }

    #[test]
    fn gt_compares_the_second_value_with_the_top() {
        for (a, b, expected) in [(1, -1, 1), (-1, 1, 0), (3, 3, 0)] {
            let mut stack = stack_with(&[a, b]);
            gt(&mut stack).unwrap();
            assert_eq!(stack.pop(), Ok(expected));
            assert_eq!(stack.pop(), Err(Fault::StackUnderflow));
        }
    }

    #[test]
    fn not_gives_1_only_for_zero() {
        for (a, expected) in [(0, 1), (1, 0), (5, 0), (-1, 0)] {
            let mut stack = stack_with(&[a]);
            not(&mut stack).unwrap();
            assert_eq!(stack.pop(), Ok(expected));
            assert_eq!(stack.pop(), Err(Fault::StackUnderflow));
        }
    }

    #[test]
    fn missing_values_underflow() {
        assert_eq!(add(&mut stack_with(&[1])), Err(Fault::StackUnderflow));
        assert_eq!(sub(&mut stack_with(&[1])), Err(Fault::StackUnderflow));
        assert_eq!(mul(&mut stack_with(&[1])), Err(Fault::StackUnderflow));
        assert_eq!(div(&mut stack_with(&[1])), Err(Fault::StackUnderflow));
        assert_eq!(modulo(&mut stack_with(&[1])), Err(Fault::StackUnderflow));
        assert_eq!(neg(&mut stack_with(&[])), Err(Fault::StackUnderflow));
        assert_eq!(eq(&mut stack_with(&[1])), Err(Fault::StackUnderflow));
        assert_eq!(lt(&mut stack_with(&[1])), Err(Fault::StackUnderflow));
        assert_eq!(gt(&mut stack_with(&[1])), Err(Fault::StackUnderflow));
        assert_eq!(not(&mut stack_with(&[])), Err(Fault::StackUnderflow));
    }
}
