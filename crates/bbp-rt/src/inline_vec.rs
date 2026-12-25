//! Stack-allocated fixed-capacity array (`T[..N]`).
//! Zero arena traffic; `Copy` when `T: Copy`.

use core::mem::MaybeUninit;
use core::ops::{Deref, DerefMut};
use core::slice;

#[repr(C)]
pub struct InlineVec<T, const N: usize> {
    len: u32,
    data: [MaybeUninit<T>; N],
}

impl<T: Copy, const N: usize> Copy for InlineVec<T, N> {}

impl<T: Clone, const N: usize> Clone for InlineVec<T, N> {
    #[inline]
    fn clone(&self) -> Self {
        Self::from_slice(self.as_slice())
    }
}

impl<T, const N: usize> InlineVec<T, N> {
    #[inline(always)]
    pub const fn new() -> Self {
        Self {
            len: 0,
            data: [const { MaybeUninit::uninit() }; N],
        }
    }

    /// Const-evaluable constructor for `Copy` slices (used in `pub const` tables).
    pub const fn from_copy_slice(src: &[T]) -> Self
    where
        T: Copy,
    {
        assert!(src.len() <= N, "limited array capacity exceeded");
        let mut data = [const { MaybeUninit::uninit() }; N];
        let mut i = 0;
        while i < src.len() {
            data[i] = MaybeUninit::new(src[i]);
            i += 1;
        }
        Self {
            len: src.len() as u32,
            data,
        }
    }

    #[inline(always)]
    pub const fn cap(&self) -> usize {
        N
    }

    #[inline(always)]
    pub const fn len(&self) -> usize {
        self.len as usize
    }

    #[inline(always)]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[inline(always)]
    pub fn as_slice(&self) -> &[T] {
        unsafe { slice::from_raw_parts(self.data.as_ptr() as *const T, self.len as usize) }
    }

    #[inline(always)]
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        unsafe { slice::from_raw_parts_mut(self.data.as_mut_ptr() as *mut T, self.len as usize) }
    }

    #[inline(always)]
    pub fn push(&mut self, value: T) -> &mut T {
        let idx = self.len as usize;
        if idx >= N {
            crate::ops::goose_abort(b"limited array capacity exceeded");
        }
        self.data[idx].write(value);
        self.len += 1;
        unsafe { self.data[idx].assume_init_mut() }
    }

    #[inline(always)]
    pub fn pop_checked(&mut self) -> T {
        if self.len == 0 {
            crate::ops::goose_abort(b"pop from empty limited array");
        }
        self.len -= 1;
        unsafe { self.data[self.len as usize].assume_init_read() }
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
            unsafe { self.data[self.len as usize].assume_init_read() }
        }
    }

    #[inline]
    pub fn pop_n(&mut self, n: usize) {
        if n > self.len as usize {
            crate::ops::goose_abort(b"pop_n exceeds limited array length");
        }
        self.truncate_checked(self.len as usize - n);
    }

    #[inline]
    pub fn clear(&mut self) {
        self.len = 0;
    }

    #[inline]
    pub fn truncate_checked(&mut self, new_len: usize) {
        if new_len > self.len as usize {
            crate::ops::goose_abort(b"resize without fill value cannot grow");
        }
        self.len = new_len as u32;
    }
}

impl<T: Clone, const N: usize> InlineVec<T, N> {
    #[inline]
    pub fn from_slice(src: &[T]) -> Self {
        let mut v = Self::new();
        v.append_slice(src);
        v
    }

    #[inline]
    pub fn from_elem(val: T, count: usize) -> Self {
        let mut v = Self::new();
        if count > N {
            crate::ops::goose_abort(b"limited array capacity exceeded");
        }
        for _ in 0..count {
            v.push(val.clone());
        }
        v
    }

    #[inline]
    pub fn append_slice(&mut self, src: &[T]) {
        let cur = self.len as usize;
        if cur + src.len() > N {
            crate::ops::goose_abort(b"limited array capacity exceeded");
        }
        for (i, item) in src.iter().enumerate() {
            self.data[cur + i].write(item.clone());
        }
        self.len = (cur + src.len()) as u32;
    }

    #[inline]
    pub fn resize_with_val(&mut self, new_len: usize, val: T) {
        if new_len > N {
            crate::ops::goose_abort(b"limited array capacity exceeded");
        }
        let cur = self.len as usize;
        if new_len <= cur {
            self.len = new_len as u32;
            return;
        }
        for slot in &mut self.data[cur..new_len] {
            slot.write(val.clone());
        }
        self.len = new_len as u32;
    }
}

impl<T, const N: usize> Default for InlineVec<T, N> {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

/// Zero-allocation stack-backed slice copy for `len <= N` (spilling to
/// `ArenaVec<T>` only when `len > N`). Eliminates isolate arena traffic on hot
/// operand/argument slice snapshots in `source_vm`, `compiler_intrinsics`,
/// `construct_cache`, and `function_calls`.
pub enum SmallSlice<T: Copy, const N: usize> {
    Inline {
        len: usize,
        data: [MaybeUninit<T>; N],
    },
    Heap(crate::arena::ArenaVec<T>),
}

impl<T: Copy, const N: usize> SmallSlice<T, N> {
    #[inline(always)]
    pub fn from_slice(src: &[T]) -> Self {
        let len = src.len();
        if len <= N {
            let mut data: [MaybeUninit<T>; N] = unsafe { MaybeUninit::uninit().assume_init() };
            unsafe {
                core::ptr::copy_nonoverlapping(src.as_ptr(), data.as_mut_ptr() as *mut T, len);
            }
            Self::Inline { len, data }
        } else {
            Self::Heap(crate::arena::ArenaVec::from_slice(src))
        }
    }

    #[inline(always)]
    pub fn as_slice(&self) -> &[T] {
        match self {
            Self::Inline { len, data } => unsafe {
                slice::from_raw_parts(data.as_ptr() as *const T, *len)
            },
            Self::Heap(v) => v.as_slice(),
        }
    }
}

impl<T: Copy, const N: usize> Deref for SmallSlice<T, N> {
    type Target = [T];
    #[inline(always)]
    fn deref(&self) -> &[T] {
        self.as_slice()
    }
}

impl<T: PartialEq, const N: usize> PartialEq for InlineVec<T, N> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl<T, const N: usize> Deref for InlineVec<T, N> {
    type Target = [T];
    #[inline(always)]
    fn deref(&self) -> &[T] {
        self.as_slice()
    }
}

impl<T, const N: usize> DerefMut for InlineVec<T, N> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}
