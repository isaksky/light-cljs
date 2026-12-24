//! Host backing for `#![no_std]` `bbp-rt`:
//! - Per-isolate bounded `mmap` arena with segregated power-of-two freelists,
//!   hard byte cap enforcement, and O(1) `munmap` teardown.
//! - Thread-local active isolate guard (`IsolateScope`) so `ArenaVec<T>` stays
//!   16 bytes with zero `&mut Arena` parameter threading across 75k lines.
//! - Host OS hooks (`stdout`/`stderr`, file/stdin I/O, clocks, `f64` shortest digits).

pub mod arena;
pub mod channel;
pub mod direct;
pub mod jit;
pub mod os;

pub use arena::{ArenaStats, IsolateArena, IsolateScope};
pub use bbp_rt;
pub use bbp_vm;
