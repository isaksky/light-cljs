#![no_std]
#![allow(
    dead_code,
    non_snake_case,
    non_camel_case_types,
    clippy::missing_safety_doc,
    clippy::too_many_arguments
)]

pub mod arena;
pub mod externs;
pub mod fmt;
pub mod inline_vec;
pub mod ops;
pub mod os;
pub mod pod;
pub mod queue;

pub use arena::ArenaVec;
pub use fmt::{GooseDisplay, fmt_write};
pub use inline_vec::{InlineVec, SmallSlice};
pub use ops::{
    GlobalCell, euclid_mod, f2i_wrap, goose_abort, goose_assert, goose_copy, idx_nobc, ptr_eq,
};
pub use pod::{Pod, bytes_of, from_bytes, index_of, move_from, range_index, to_bytes, to_bytes_into};
