// Emitted from crates/big-boy-pants-js/src/readiness.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Wake {
    pub ready: bool,
}
unsafe impl bbp_rt::Pod for Wake {}
impl Default for Wake {
    fn default() -> Self {
        Self {
            ready: true,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct InputCredit {
    pub ready: bool,
}
unsafe impl bbp_rt::Pod for InputCredit {}
impl Default for InputCredit {
    fn default() -> Self {
        Self {
            ready: true,
        }
    }
}

