//! Core Goose semantic operations: Euclidean modulo, BCE-elided indexing,
//! reference identity, copy, abort/assert, and GlobalCell.

use core::cell::UnsafeCell;

/// Trait for signed integers supporting Goose's §6.2 Euclidean modulo.
pub trait EuclidSigned: Copy {
    fn euclid_mod(self, rhs: Self) -> Self;
}

macro_rules! impl_euclid {
    ($t:ty) => {
        impl EuclidSigned for $t {
            #[inline(always)]
            fn euclid_mod(self, rhs: Self) -> Self {
                if rhs == 0 {
                    goose_abort(b"modulo by zero");
                }
                if rhs == -1 {
                    return 0;
                }
                self.rem_euclid(rhs)
            }
        }
    };
}

impl_euclid!(i8);
impl_euclid!(i16);
impl_euclid!(i32);
impl_euclid!(i64);

#[inline(always)]
pub fn euclid_mod<T: EuclidSigned>(a: T, b: T) -> T {
    a.euclid_mod(b)
}

/// Goose `as!` float-to-int wrap semantics (matching C `gs_f2iwrap`).
#[inline(always)]
pub fn f2i_wrap(x: f64) -> i64 {
    if !x.is_finite() {
        return 0;
    }
    // JavaScript / Goose wrap conversion via truncation to i64/u64 range.
    x as i64
}

/// Bounds-check-elided indexing proven safe by Goose BCE (`nobc`).
/// Checked in debug builds, unchecked in release builds.
#[inline(always)]
pub fn idx_nobc<T: Copy>(slice: &[T], idx: usize) -> T {
    #[cfg(debug_assertions)]
    {
        slice[idx]
    }
    #[cfg(not(debug_assertions))]
    {
        unsafe { *slice.get_unchecked(idx) }
    }
}

/// Reference identity comparison (`.==`).
#[inline(always)]
pub fn ptr_eq<T: ?Sized>(a: &T, b: &T) -> bool {
    core::ptr::eq(a as *const T as *const (), b as *const T as *const ())
}

#[inline(always)]
pub fn goose_copy<T: Clone>(x: &T) -> T {
    x.clone()
}

unsafe extern "C-unwind" {
    fn bbp_rt_abort(msg: *const u8, len: usize) -> !;
}

#[cold]
#[inline(never)]
pub fn goose_abort(msg: &[u8]) -> ! {
    unsafe { bbp_rt_abort(msg.as_ptr(), msg.len()) }
}

#[inline(always)]
pub fn goose_assert(cond: bool, _line: i64) {
    if !cond {
        goose_abort(b"assertion failed");
    }
}

/// Mutable global cell for Goose's 5 `var` globals in `#![no_std]`.
/// (Single-threaded / isolate-scoped; later moved to isolate context for workers.)
#[repr(transparent)]
pub struct GlobalCell<T>(UnsafeCell<T>);

unsafe impl<T> Sync for GlobalCell<T> {}

impl<T> GlobalCell<T> {
    pub const fn new(val: T) -> Self {
        Self(UnsafeCell::new(val))
    }

    #[inline(always)]
    pub fn get(&self) -> T
    where
        T: Copy,
    {
        unsafe { *self.0.get() }
    }

    #[inline(always)]
    pub fn get_mut(&self) -> &mut T {
        unsafe { &mut *self.0.get() }
    }

    #[inline(always)]
    pub fn set(&self, val: T) {
        unsafe {
            *self.0.get() = val;
        }
    }
}
