// Emitted from crates/big-boy-pants-js/src/aot_services.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub fn aot_image_hash() -> u64 {
    0u64
}

pub fn aot_try_enter(cache: &mut crate::jit::Cache, owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, top: i64, fid: i64, allowance: i64, used: i64) -> (bool, i64) {
    return (false, used);
}

pub fn aot_try_call(cache: &mut crate::jit::Cache, owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, top: i64, pc: i64, mut target: crate::value::Value, mut receiver: crate::value::Value, first: i64, base: i64, allowance: i64, ran: i64, used: i64, left: i64) -> (bool, i64, i64, i64) {
    return (false, ran, used, left);
}

