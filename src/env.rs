use crate::fault::Fault;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActKind {
    Move,
    Take,
    Drop,
    Eat,
}

pub trait Env {
    fn sense(&mut self, k: u8) -> Result<i64, Fault>;
    fn act(&mut self, kind: ActKind, arg: i64) -> bool;
    fn rand(&mut self) -> i64;
}
