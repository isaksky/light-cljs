//! Bounded-arena growable vector (`T[>..]`, `T[>..<]`, `T[]`).
//!
//! Strictly `#![no_std]` with no `extern crate alloc`. All backing memory comes
//! from the active isolate's bounded `mmap` arena via `bbp_rt_arena_*` hooks
//! supplied by `bbp-host`.

use core::marker::PhantomData;
use core::mem::{align_of, size_of};
use core::ops::{Deref, DerefMut};
use core::ptr::{self, NonNull};
use core::slice;

unsafe extern "C" {
    fn bbp_rt_arena_alloc(bytes: usize, align: usize) -> *mut u8;
    fn bbp_rt_arena_realloc(
        ptr: *mut u8,
        old_bytes: usize,
        new_bytes: usize,
        align: usize,
    ) -> *mut u8;
    fn bbp_rt_arena_free(ptr: *mut u8, bytes: usize, align: usize);
}

/// 16-byte growable vector backed by the active isolate's bounded `mmap` arena.
///
/// Hot path (`len < cap`): `push` is a single comparison, pointer write, and
/// increment. Empty `ArenaVec::new()` performs zero arena traffic; its `Drop`
/// checks `self.cap != 0` and exits immediately.
#[repr(C)]
pub struct ArenaVec<T> {
    ptr: NonNull<T>,
    len: u32,
    cap: u32,
    _marker: PhantomData<T>,
}

unsafe impl<T: Send> Send for ArenaVec<T> {}
unsafe impl<T: Sync> Sync for ArenaVec<T> {}

impl<T> ArenaVec<T> {
    #[inline(always)]
    pub const fn new() -> Self {
        Self {
            ptr: NonNull::dangling(),
            len: 0,
            cap: 0,
            _marker: PhantomData,
        }
    }

    /// Borrow an immutable `'static` (or process-lifetime `Arc`-pinned) slice
    /// with zero allocation and zero copy. Uses sentinel `cap == 0 && len > 0`:
    /// `Drop` does nothing, and any growth/push transparently copies-on-write
    /// into the active isolate's arena.
    #[inline(always)]
    pub unsafe fn from_borrowed_static(ptr: *const T, len: usize) -> Self {
        if len == 0 || ptr.is_null() {
            return Self::new();
        }
        Self {
            ptr: unsafe { NonNull::new_unchecked(ptr as *mut T) },
            len: len as u32,
            cap: 0,
            _marker: PhantomData,
        }
    }

    #[inline]
    pub fn with_capacity(cap: usize) -> Self {
        let mut v = Self::new();
        if cap > 0 {
            v.reserve_exact(cap);
        }
        v
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.len as usize
    }

    #[inline(always)]
    pub fn cap(&self) -> usize {
        self.cap as usize
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[inline(always)]
    pub fn as_ptr(&self) -> *const T {
        self.ptr.as_ptr()
    }

    #[inline(always)]
    pub fn as_mut_ptr(&mut self) -> *mut T {
        self.ptr.as_ptr()
    }

    #[inline(always)]
    pub fn as_slice(&self) -> &[T] {
        unsafe { slice::from_raw_parts(self.ptr.as_ptr(), self.len as usize) }
    }

    #[inline(always)]
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        unsafe { slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len as usize) }
    }

    #[inline(always)]
    pub fn push(&mut self, value: T) -> &mut T {
        if self.len >= self.cap {
            self.grow_for(1);
        }
        unsafe {
            let idx = self.len as usize;
            let slot = self.ptr.as_ptr().add(idx);
            slot.write(value);
            self.len += 1;
            &mut *slot
        }
    }

    #[inline(always)]
    pub fn pop_checked(&mut self) -> T {
        if self.len == 0 {
            crate::ops::goose_abort(b"pop from empty array");
        }
        self.len -= 1;
        unsafe { self.ptr.as_ptr().add(self.len as usize).read() }
    }

    #[inline(always)]
    pub fn pop_nobc(&mut self) -> T {
        #[cfg(debug_assertions)]
        {
            self.pop_checked()
        }
        #[cfg(not(debug_assertions))]
        {
            self.len -= 1;
            unsafe { self.ptr.as_ptr().add(self.len as usize).read() }
        }
    }

    #[inline]
    pub fn pop_n(&mut self, n: usize) {
        if n > self.len as usize {
            crate::ops::goose_abort(b"pop_n exceeds array length");
        }
        let new_len = self.len as usize - n;
        self.truncate_checked(new_len);
    }

    #[inline]
    pub fn clear(&mut self) {
        if self.cap == 0 {
            self.ptr = NonNull::dangling();
            self.len = 0;
            return;
        }
        if core::mem::needs_drop::<T>() {
            let n = self.len as usize;
            self.len = 0;
            unsafe {
                ptr::drop_in_place(core::ptr::slice_from_raw_parts_mut(self.ptr.as_ptr(), n));
            }
        } else {
            self.len = 0;
        }
    }

    #[inline]
    pub fn truncate_checked(&mut self, new_len: usize) {
        if new_len > self.len as usize {
            crate::ops::goose_abort(b"resize without fill value cannot grow");
        }
        if self.cap == 0 {
            self.len = new_len as u32;
            if new_len == 0 {
                self.ptr = NonNull::dangling();
            }
            return;
        }
        if core::mem::needs_drop::<T>() {
            let old_len = self.len as usize;
            self.len = new_len as u32;
            unsafe {
                let tail = slice::from_raw_parts_mut(
                    self.ptr.as_ptr().add(new_len),
                    old_len - new_len,
                );
                ptr::drop_in_place(tail);
            }
        } else {
            self.len = new_len as u32;
        }
    }

    #[cold]
    #[inline(never)]
    fn grow_for(&mut self, additional: usize) {
        let needed = (self.len as usize)
            .checked_add(additional)
            .unwrap_or_else(|| crate::ops::goose_abort(b"array length overflow"));
        let min_cap = if size_of::<T>() <= 1 {
            16
        } else if size_of::<T>() <= 8 {
            8
        } else {
            4
        };
        let mut new_cap = if self.cap == 0 {
            min_cap
        } else {
            (self.cap as usize).saturating_mul(2)
        };
        if new_cap < needed {
            new_cap = needed.next_power_of_two().max(needed);
        }
        self.realloc_to(new_cap);
    }

    #[inline]
    pub fn reserve_exact(&mut self, new_cap: usize) {
        if new_cap > self.cap as usize {
            self.realloc_to(new_cap);
        }
    }

    #[cold]
    #[inline(never)]
    fn realloc_to(&mut self, new_cap: usize) {
        let elem_size = size_of::<T>();
        if elem_size == 0 {
            if new_cap > u32::MAX as usize {
                crate::ops::goose_abort(b"array capacity exceeds u32::MAX");
            }
            self.cap = new_cap as u32;
            return;
        }
        let align = align_of::<T>();
        let req_bytes = new_cap
            .checked_mul(elem_size)
            .unwrap_or_else(|| crate::ops::goose_abort(b"array byte size overflow"));
        // Fit capacity to the full power-of-two arena bucket so non-power-of-two
        // element types (e.g., 24B/48B structs) never waste 33-50% of the block.
        let bucket_bytes = req_bytes
            .max(align)
            .max(32)
            .checked_next_power_of_two()
            .unwrap_or(req_bytes);
        let fitted_cap = (bucket_bytes / elem_size).max(new_cap);
        if fitted_cap > u32::MAX as usize {
            crate::ops::goose_abort(b"array capacity exceeds u32::MAX");
        }
        let raw = if self.cap == 0 {
            let p = unsafe { bbp_rt_arena_alloc(bucket_bytes, align) };
            // Copy-on-write transition from a borrowed static slice (`cap == 0 && len > 0`).
            if !p.is_null() && self.len != 0 {
                let copy_bytes = (self.len as usize) * elem_size;
                unsafe {
                    ptr::copy_nonoverlapping(self.ptr.as_ptr() as *const u8, p, copy_bytes);
                }
            }
            p
        } else {
            let old_bytes = (self.cap as usize) * elem_size;
            unsafe { bbp_rt_arena_realloc(self.ptr.as_ptr() as *mut u8, old_bytes, bucket_bytes, align) }
        };
        match NonNull::new(raw as *mut T) {
            Some(p) => {
                self.ptr = p;
                self.cap = fitted_cap as u32;
            }
            None => crate::ops::goose_abort(b"isolate arena out of memory"),
        }
    }

    #[cold]
    #[inline(never)]
    fn drop_slow(&mut self) {
        self.clear();
        let elem_size = size_of::<T>();
        if elem_size != 0 && self.cap != 0 {
            let bytes = (self.cap as usize) * elem_size;
            unsafe {
                bbp_rt_arena_free(self.ptr.as_ptr() as *mut u8, bytes, align_of::<T>());
            }
        }
        self.ptr = NonNull::dangling();
        self.cap = 0;
    }
}

impl<T: Clone> ArenaVec<T> {
    #[inline]
    pub fn from_slice(src: &[T]) -> Self {
        let mut v = Self::new();
        v.append_slice(src);
        v
    }

    #[inline]
    pub fn from_elem(val: T, count: usize) -> Self {
        let mut v = Self::with_capacity(count);
        for _ in 0..count {
            v.push(val.clone());
        }
        v
    }

    #[inline]
    pub fn append_slice(&mut self, src: &[T]) {
        if src.is_empty() {
            return;
        }
        let add = src.len();
        if (self.cap.saturating_sub(self.len)) as usize >= add {
            // Fast path: room already available.
        } else {
            self.grow_for(add);
        }
        if !core::mem::needs_drop::<T>() {
            // Note: T: Clone and !needs_drop (e.g. Copy primitives/PODs).
            // Safe element-wise clone compiles to memcpy for Copy types under LLVM.
        }
        unsafe {
            let mut dst = self.ptr.as_ptr().add(self.len as usize);
            for item in src {
                dst.write(item.clone());
                dst = dst.add(1);
            }
            self.len += add as u32;
        }
    }

    #[inline]
    pub fn resize_with_val(&mut self, new_len: usize, val: T) {
        let cur = self.len as usize;
        if new_len <= cur {
            self.truncate_checked(new_len);
            return;
        }
        let add = new_len - cur;
        if (self.cap.saturating_sub(self.len) as usize) < add {
            self.grow_for(add);
        }
        unsafe {
            let mut dst = self.ptr.as_ptr().add(cur);
            for _ in 0..add {
                dst.write(val.clone());
                dst = dst.add(1);
            }
            self.len = new_len as u32;
        }
    }
}

impl<T> Default for ArenaVec<T> {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone> Clone for ArenaVec<T> {
    #[inline]
    fn clone(&self) -> Self {
        Self::from_slice(self.as_slice())
    }
}

impl<T: PartialEq> PartialEq for ArenaVec<T> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl<T> Deref for ArenaVec<T> {
    type Target = [T];
    #[inline(always)]
    fn deref(&self) -> &[T] {
        self.as_slice()
    }
}

impl<T> DerefMut for ArenaVec<T> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}

impl<T> Drop for ArenaVec<T> {
    #[inline(always)]
    fn drop(&mut self) {
        if self.cap != 0 {
            self.drop_slow();
        }
    }
}
