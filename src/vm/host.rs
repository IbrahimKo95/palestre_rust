use crate::env::{ActKind, Env};
use crate::fault::Fault;
use crate::vm::ActRecord;
use crate::vm::stack::Stack;

pub fn sense(stack: &mut Stack, env: &mut dyn Env, k: u8) -> Result<(), Fault> {
    let value = env.sense(k)?;
    stack.push(value)
}

pub fn act(
    stack: &mut Stack,
    env: &mut dyn Env,
    act: &mut Option<ActRecord>,
    k: u8,
) -> Result<(), Fault> {
    let arg = stack.pop()?;
    let kind = match k {
        0 => ActKind::Move,
        1 => ActKind::Take,
        2 => ActKind::Drop,
        3 => ActKind::Eat,
        _ => return Err(Fault::BadAction),
    };
    if act.is_some() {
        return Err(Fault::AlreadyActed);
    }
    let ok = env.act(kind, arg);
    *act = Some(ActRecord { kind, arg, ok });
    if ok { stack.push(1) } else { stack.push(0) }
}

pub fn rand(stack: &mut Stack, env: &mut dyn Env) -> Result<(), Fault> {
    let value = env.rand();
    stack.push(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeEnv {
        questions: u32,
    }

    impl Env for FakeEnv {
        fn sense(&mut self, k: u8) -> Result<i64, Fault> {
            self.questions += 1;
            if k == 99 {
                Err(Fault::BadSensor)
            } else {
                Ok(i64::from(k) * 10)
            }
        }

        fn act(&mut self, _kind: ActKind, arg: i64) -> bool {
            self.questions += 1;
            arg == 0
        }

        fn rand(&mut self) -> i64 {
            self.questions += 1;
            42
        }
    }

    fn stack_with(value: i64) -> Stack {
        let mut stack = Stack::new();
        stack.push(value).unwrap();
        stack
    }

    #[test]
    fn sense_pushes_the_value_given_by_env() {
        let mut stack = Stack::new();
        let mut env = FakeEnv { questions: 0 };
        sense(&mut stack, &mut env, 7).unwrap();
        assert_eq!(stack.pop(), Ok(70));
    }

    #[test]
    fn sense_refused_by_env_is_bad_sensor() {
        let mut stack = Stack::new();
        let mut env = FakeEnv { questions: 0 };
        assert_eq!(sense(&mut stack, &mut env, 99), Err(Fault::BadSensor));
    }

    #[test]
    fn act_pushes_1_on_success_and_records_the_action() {
        let mut stack = stack_with(0);
        let mut env = FakeEnv { questions: 0 };
        let mut record = None;
        act(&mut stack, &mut env, &mut record, 1).unwrap();
        assert_eq!(stack.pop(), Ok(1));
        let record = record.unwrap();
        assert_eq!(record.kind, ActKind::Take);
        assert_eq!(record.arg, 0);
        assert!(record.ok);
    }

    #[test]
    fn act_pushes_0_on_failure() {
        let mut stack = stack_with(5);
        let mut env = FakeEnv { questions: 0 };
        let mut record = None;
        act(&mut stack, &mut env, &mut record, 0).unwrap();
        assert_eq!(stack.pop(), Ok(0));
        assert!(!record.unwrap().ok);
    }

    #[test]
    fn act_with_unknown_kind_is_bad_action_and_records_nothing() {
        let mut stack = stack_with(0);
        let mut env = FakeEnv { questions: 0 };
        let mut record = None;
        assert_eq!(
            act(&mut stack, &mut env, &mut record, 4),
            Err(Fault::BadAction)
        );
        assert!(record.is_none());
        assert_eq!(env.questions, 0);
    }

    #[test]
    fn second_act_is_already_acted_without_asking_env() {
        let mut stack = stack_with(0);
        let mut env = FakeEnv { questions: 0 };
        let mut record = None;
        act(&mut stack, &mut env, &mut record, 1).unwrap();
        assert_eq!(
            act(&mut stack, &mut env, &mut record, 1),
            Err(Fault::AlreadyActed)
        );
        assert_eq!(env.questions, 1);
    }

    #[test]
    fn act_on_empty_stack_underflows() {
        let mut stack = Stack::new();
        let mut env = FakeEnv { questions: 0 };
        let mut record = None;
        assert_eq!(
            act(&mut stack, &mut env, &mut record, 1),
            Err(Fault::StackUnderflow)
        );
    }

    #[test]
    fn rand_pushes_the_value_given_by_env() {
        let mut stack = Stack::new();
        let mut env = FakeEnv { questions: 0 };
        rand(&mut stack, &mut env).unwrap();
        assert_eq!(stack.pop(), Ok(42));
    }
}
