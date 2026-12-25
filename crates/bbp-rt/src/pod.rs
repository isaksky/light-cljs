//! Zero-copy `Pod` byte views (`bytes_of`), framed binary serialization
//! (`to_bytes`/`from_bytes`), overlap-safe `move_from`, and slice offset queries.

use crate::arena::ArenaVec;
use crate::ops::goose_abort;
use core::mem::size_of;
use core::slice;

/// Types whose in-memory byte representation can be safely inspected by `bytes_of`
/// and serialized/deserialized as flat rows (`to_bytes`/`from_bytes`).
pub unsafe trait Pod: Copy + 'static {}

unsafe impl Pod for bool {}
unsafe impl Pod for i8 {}
unsafe impl Pod for i16 {}
unsafe impl Pod for i32 {}
unsafe impl Pod for i64 {}
unsafe impl Pod for u8 {}
unsafe impl Pod for u16 {}
unsafe impl Pod for u32 {}
unsafe impl Pod for u64 {}
unsafe impl Pod for f32 {}
unsafe impl Pod for f64 {}
unsafe impl<T: Pod, const N: usize> Pod for [T; N] {}

#[inline(always)]
pub fn bytes_of<T: Pod>(s: &[T]) -> &[u8] {
    unsafe { slice::from_raw_parts(s.as_ptr() as *const u8, core::mem::size_of_val(s)) }
}

/// Encode unsigned LEB128 varint (matching Goose's `to_bytes` byte-count framing).
#[inline]
fn write_uleb(out: &mut ArenaVec<u8>, mut v: u64) {
    loop {
        let mut b = (v & 0x7f) as u8;
        v >>= 7;
        if v != 0 {
            b |= 0x80;
        }
        out.push(b);
        if v == 0 {
            break;
        }
    }
}

#[inline]
fn read_uleb(data: &[u8]) -> Option<(u64, usize)> {
    let mut val: u64 = 0;
    let mut shift: u32 = 0;
    for (i, &b) in data.iter().enumerate() {
        if shift >= 64 {
            return None;
        }
        val |= ((b & 0x7f) as u64) << shift;
        if (b & 0x80) == 0 {
            return Some((val, i + 1));
        }
        shift += 7;
    }
    None
}

#[inline]
pub fn to_bytes_into<T: Pod>(src: &[T], out: &mut ArenaVec<u8>) {
    let raw = bytes_of(src);
    write_uleb(out, raw.len() as u64);
    out.append_slice(raw);
}

#[inline]
pub fn to_bytes<T: Pod>(src: &[T]) -> ArenaVec<u8> {
    let raw = bytes_of(src);
    let mut out = ArenaVec::with_capacity(raw.len() + 10);
    write_uleb(&mut out, raw.len() as u64);
    out.append_slice(raw);
    out
}

#[inline]
pub fn from_bytes<T: Pod>(data: &[u8]) -> (ArenaVec<T>, bool) {
    let Some((byte_len, hdr_len)) = read_uleb(data) else {
        return (ArenaVec::new(), false);
    };
    let rest = &data[hdr_len..];
    if rest.len() as u64 != byte_len {
        return (ArenaVec::new(), false);
    }
    let elem_size = size_of::<T>();
    if elem_size == 0 {
        return (ArenaVec::new(), true);
    }
    if !rest.len().is_multiple_of(elem_size) {
        return (ArenaVec::new(), false);
    }
    let count = rest.len() / elem_size;
    let mut out = ArenaVec::<T>::with_capacity(count);
    unsafe {
        core::ptr::copy_nonoverlapping(rest.as_ptr(), out.as_mut_ptr() as *mut u8, rest.len());
        // Set length directly since `T: Pod` is initialized from bytes.
        let raw_hdr = &mut out as *mut ArenaVec<T> as *mut (*mut T, u32, u32);
        (*raw_hdr).1 = count as u32;
    }
    (out, true)
}

#[inline]
pub fn move_from<T: Copy>(dst: &mut [T], src: &[T]) {
    if dst.len() != src.len() {
        goose_abort(b"move_from lengths differ");
    }
    unsafe {
        core::ptr::copy(src.as_ptr(), dst.as_mut_ptr(), dst.len());
    }
}

#[inline]
pub fn index_of<T>(base: &[T], elem: &T) -> i64 {
    let sz = size_of::<T>();
    if sz == 0 {
        return 0;
    }
    let b = base.as_ptr() as usize;
    let p = elem as *const T as usize;
    if p < b || p >= b + core::mem::size_of_val(base) || !(p - b).is_multiple_of(sz) {
        goose_abort(b"index_of element not in array");
    }
    ((p - b) / sz) as i64
}

#[inline]
pub fn range_index<T>(base: &[T], sub: &[T]) -> i64 {
    if sub.is_empty() {
        return 0;
    }
    let sz = size_of::<T>();
    if sz == 0 {
        return 0;
    }
    let b = base.as_ptr() as usize;
    let p = sub.as_ptr() as usize;
    let end = p + core::mem::size_of_val(sub);
    let base_end = b + core::mem::size_of_val(base);
    if p < b || end > base_end || !(p - b).is_multiple_of(sz) {
        goose_abort(b"range_index slice not in array");
    }
    ((p - b) / sz) as i64
}
