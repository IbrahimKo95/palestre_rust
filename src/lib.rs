#![forbid(unsafe_code)]

pub mod arena;
pub mod env;
pub mod exec;
pub mod fault;
pub mod pbc;
pub mod vm;

pub const SPEC_VERSION: &str = "1.9.0";
