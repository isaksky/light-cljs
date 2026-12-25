//! Single-region bounded `mmap` isolate arena with segregated power-of-two freelists.
//!
//! Design goals (matching Goose's bounded-stack performance & RSS properties):
//! - Zero ambient `malloc`/`free` traffic for VM tables and scratch `ArenaVec`s.
//! - Single `mmap(PROT_READ|PROT_WRITE, MAP_PRIVATE|MAP_ANON)` reservation up to
//!   the isolate's hard byte cap (`cap_bytes`); untouched pages cost 0 RSS.
//! - Segregated power-of-two size classes (32 B .. 64 MiB) with intrusive O(1)
//!   freelist pointers stored inside freed blocks, falling back to bump carving
//!   from the `mmap` cursor.
//! - `realloc` does fast in-place expansion when the block is at the bump frontier
//!   or already fits its power-of-two bucket, avoiding unnecessary copies.
//! - `Drop` executes a single O(1) `munmap(base, cap_bytes)` returning 100% of
//!   isolate RSS to the OS immediately.

use std::cell::Cell;
use std::ptr;

const MIN_CLASS_SHIFT: usize = 5; // 32 bytes
const MAX_CLASS_SHIFT: usize = 30; // 1 GiB
const NUM_CLASSES: usize = MAX_CLASS_SHIFT - MIN_CLASS_SHIFT + 1;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ArenaStats {
    pub cap_bytes: usize,
    pub bumped_bytes: usize,
    pub live_bytes: usize,
    pub peak_live_bytes: usize,
    pub alloc_count: u64,
    pub free_count: u64,
    pub reuse_count: u64,
}

#[repr(C)]
struct FreeNode {
    next: *mut FreeNode,
}

pub struct IsolateArena {
    base: *mut u8,
    cap: usize,
    committed: usize,
    cursor: usize,
    last_alloc: *mut u8,
    last_size: usize,
    freelists: [*mut FreeNode; NUM_CLASSES],
    live_bytes: usize,
    peak_live_bytes: usize,
    alloc_count: u64,
    free_count: u64,
    reuse_count: u64,
}

unsafe impl Send for IsolateArena {}

#[cfg(unix)]
mod sys {
    use std::ffi::c_void;
    use std::ptr;

    const PROT_READ: i32 = 1;
    const PROT_WRITE: i32 = 2;
    const MAP_PRIVATE: i32 = 2;
    #[cfg(target_os = "macos")]
    const MAP_ANON: i32 = 0x1000;
    #[cfg(target_os = "linux")]
    const MAP_ANON: i32 = 0x20;
    const MAP_FAILED: *mut c_void = !0usize as *mut c_void;

    #[cfg(target_os = "macos")]
    const MADV_FREE_REUSABLE: i32 = 7;
    #[cfg(target_os = "linux")]
    const MADV_DONTNEED: i32 = 4;

    unsafe extern "C" {
        fn mmap(
            addr: *mut c_void,
            len: usize,
            prot: i32,
            flags: i32,
            fd: i32,
            offset: isize,
        ) -> *mut c_void;
        fn munmap(addr: *mut c_void, len: usize) -> i32;
        fn madvise(addr: *mut c_void, len: usize, advice: i32) -> i32;
    }

    pub unsafe fn release_pages(base: *mut u8, len: usize) {
        // Keep the first page intact (it holds the intrusive FreeNode pointer)
        // and advise the OS to drop the remaining physical pages.
        let page = 16384usize;
        let start = ((base as usize) + page) & !(page - 1);
        let end = ((base as usize) + len) & !(page - 1);
        if end > start {
            #[cfg(target_os = "macos")]
            let advice = MADV_FREE_REUSABLE;
            #[cfg(target_os = "linux")]
            let advice = MADV_DONTNEED;
            #[cfg(not(any(target_os = "macos", target_os = "linux")))]
            let advice = 0;
            if advice != 0 {
                unsafe {
                    let _ = madvise(start as *mut c_void, end - start, advice);
                }
            }
        }
    }

    pub unsafe fn map_anon(len: usize) -> Option<*mut u8> {
        let p = unsafe {
            mmap(
                ptr::null_mut(),
                len,
                PROT_READ | PROT_WRITE,
                MAP_PRIVATE | MAP_ANON,
                -1,
                0,
            )
        };
        if p == MAP_FAILED || p.is_null() {
            None
        } else {
            Some(p as *mut u8)
        }
    }

    pub unsafe fn unmap_anon(base: *mut u8, len: usize) {
        if !base.is_null() && len > 0 {
            unsafe {
                let _ = munmap(base as *mut c_void, len);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn commit_up_to(
        _base: *mut u8,
        _cap: usize,
        _committed: &mut usize,
        _needed: usize,
    ) -> bool {
        true
    }
}

#[cfg(windows)]
mod sys {
    use std::ffi::c_void;
    use std::ptr;

    const MEM_COMMIT: u32 = 0x1000;
    const MEM_RESERVE: u32 = 0x2000;
    const MEM_RESET: u32 = 0x0008_0000;
    const MEM_RELEASE: u32 = 0x8000;
    const PAGE_NOACCESS: u32 = 0x01;
    const PAGE_READWRITE: u32 = 0x04;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn VirtualAlloc(
            addr: *mut c_void,
            size: usize,
            allocation_type: u32,
            protect: u32,
        ) -> *mut c_void;
        fn VirtualFree(addr: *mut c_void, size: usize, free_type: u32) -> i32;
    }

    pub unsafe fn release_pages(base: *mut u8, len: usize) {
        // Keep the first page intact (it holds the intrusive FreeNode pointer)
        // and tell Windows the remaining physical pages need not be preserved.
        let page = 4096usize;
        let start = ((base as usize) + page) & !(page - 1);
        let end = ((base as usize) + len) & !(page - 1);
        if end > start {
            unsafe {
                let _ = VirtualAlloc(
                    start as *mut c_void,
                    end - start,
                    MEM_RESET,
                    PAGE_READWRITE,
                );
            }
        }
    }

    pub unsafe fn map_anon(len: usize) -> Option<*mut u8> {
        // Reserve virtual address space with zero commit charge, matching Unix
        // demand-paged `mmap`; pages are committed lazily as the cursor grows.
        let p = unsafe { VirtualAlloc(ptr::null_mut(), len, MEM_RESERVE, PAGE_NOACCESS) };
        if p.is_null() {
            None
        } else {
            Some(p as *mut u8)
        }
    }

    pub unsafe fn unmap_anon(base: *mut u8, _len: usize) {
        if !base.is_null() {
            unsafe {
                let _ = VirtualFree(base as *mut c_void, 0, MEM_RELEASE);
            }
        }
    }

    #[inline]
    pub unsafe fn commit_up_to(
        base: *mut u8,
        cap: usize,
        committed: &mut usize,
        needed: usize,
    ) -> bool {
        if needed <= *committed {
            return true;
        }
        let target = needed.next_multiple_of(1 << 20).min(cap);
        let delta = target - *committed;
        let p = unsafe {
            VirtualAlloc(
                base.add(*committed) as *mut c_void,
                delta,
                MEM_COMMIT,
                PAGE_READWRITE,
            )
        };
        if p.is_null() {
            return false;
        }
        *committed = target;
        true
    }
}

#[inline(always)]
fn size_class(bytes: usize, align: usize) -> (usize, usize) {
    let min_size = 1usize << MIN_CLASS_SHIFT;
    let req = bytes.max(align).max(min_size);
    let rounded = req.next_power_of_two();
    let shift = rounded.trailing_zeros() as usize;
    let idx = shift.saturating_sub(MIN_CLASS_SHIFT);
    (idx, rounded)
}

impl IsolateArena {
    /// Reserve a bounded `mmap` arena of `cap_bytes` (rounded up to 64 KiB).
    pub fn new(cap_bytes: usize) -> Result<Self, &'static str> {
        let page = 65536usize;
        let cap = cap_bytes.max(page).next_multiple_of(page);
        let base = unsafe { sys::map_anon(cap) }.ok_or("mmap failed for IsolateArena")?;
        Ok(Self {
            base,
            cap,
            committed: if cfg!(unix) { cap } else { 0 },
            cursor: 0,
            last_alloc: ptr::null_mut(),
            last_size: 0,
            freelists: [ptr::null_mut(); NUM_CLASSES],
            live_bytes: 0,
            peak_live_bytes: 0,
            alloc_count: 0,
            free_count: 0,
            reuse_count: 0,
        })
    }

    pub fn stats(&self) -> ArenaStats {
        ArenaStats {
            cap_bytes: self.cap,
            bumped_bytes: self.cursor,
            live_bytes: self.live_bytes,
            peak_live_bytes: self.peak_live_bytes,
            alloc_count: self.alloc_count,
            free_count: self.free_count,
            reuse_count: self.reuse_count,
        }
    }

    /// Enter this isolate on the current thread; restores previous isolate on drop.
    pub fn enter(&mut self) -> IsolateScope<'_> {
        let prev = ACTIVE_ARENA.with(|c| c.replace(self as *mut IsolateArena));
        IsolateScope {
            prev,
            _marker: std::marker::PhantomData,
        }
    }

    /// Run a closure with this isolate active as the `bbp-rt` backing arena.
    pub fn with<R>(&mut self, f: impl FnOnce() -> R) -> R {
        let _guard = self.enter();
        f()
    }

    #[inline]
    pub fn alloc(&mut self, bytes: usize, align: usize) -> *mut u8 {
        if bytes == 0 {
            return align.max(1) as *mut u8;
        }
        let (cls, rounded) = size_class(bytes, align);
        if cls >= NUM_CLASSES {
            return ptr::null_mut();
        }
        let head = self.freelists[cls];
        if !head.is_null() {
            unsafe {
                self.freelists[cls] = (*head).next;
            }
            self.live_bytes += rounded;
            if self.live_bytes > self.peak_live_bytes {
                self.peak_live_bytes = self.live_bytes;
            }
            self.alloc_count += 1;
            self.reuse_count += 1;
            return head as *mut u8;
        }
        // Align cursor to `rounded.min(4096)` (or `align`) so alignment is always satisfied.
        let eff_align = align.max(1 << MIN_CLASS_SHIFT);
        let aligned = (self.cursor + eff_align - 1) & !(eff_align - 1);
        let Some(next_cursor) = aligned.checked_add(rounded) else {
            return ptr::null_mut();
        };
        if next_cursor > self.cap {
            return ptr::null_mut();
        }
        if !unsafe { sys::commit_up_to(self.base, self.cap, &mut self.committed, next_cursor) } {
            return ptr::null_mut();
        }
        let p = unsafe { self.base.add(aligned) };
        self.cursor = next_cursor;
        self.last_alloc = p;
        self.last_size = rounded;
        self.live_bytes += rounded;
        if self.live_bytes > self.peak_live_bytes {
            self.peak_live_bytes = self.live_bytes;
        }
        self.alloc_count += 1;
        p
    }

    #[inline]
    /// # Safety
    /// A non-null pointer must belong to this arena and match the original layout.
    pub unsafe fn free(&mut self, p: *mut u8, bytes: usize, align: usize) {
        if p.is_null() || bytes == 0 {
            return;
        }
        let (cls, rounded) = size_class(bytes, align);
        if cls >= NUM_CLASSES {
            return;
        }
        self.live_bytes = self.live_bytes.saturating_sub(rounded);
        self.free_count += 1;
        // LIFO bump-frontier pop: if freeing the most recent bump allocation, rewind cursor!
        if p == self.last_alloc && rounded == self.last_size {
            let offset = unsafe { p.offset_from(self.base) as usize };
            if offset + rounded == self.cursor {
                self.cursor = offset;
                self.last_alloc = ptr::null_mut();
                self.last_size = 0;
                return;
            }
        }
        // Immediately return physical pages of huge freed blocks (>= 1 MiB,
        // e.g. power-of-two table growth residue) to the OS; tiny/medium scratch
        // blocks stay warm in the freelist for O(1) reuse.
        if rounded >= (1 << 20) {
            unsafe {
                sys::release_pages(p, rounded);
            }
        }
        unsafe {
            let node = p as *mut FreeNode;
            (*node).next = self.freelists[cls];
            self.freelists[cls] = node;
        }
    }

    /// Advise the OS to reclaim idle physical pages held in large freelist
    /// buckets (`>= 64 KiB`), keeping the first page of each block intact for
    /// its intrusive `FreeNode` pointer.
    pub fn trim(&mut self) {
        for (cls, &head) in self.freelists.iter().enumerate() {
            let rounded = 1usize << (cls + MIN_CLASS_SHIFT);
            if rounded < 65536 {
                continue;
            }
            let mut cur = head;
            while !cur.is_null() {
                let next = unsafe { (*cur).next };
                unsafe {
                    sys::release_pages(cur as *mut u8, rounded);
                }
                cur = next;
            }
        }
    }

    #[inline]
    /// # Safety
    /// A non-null pointer must belong to this arena and match the original layout.
    pub unsafe fn realloc(
        &mut self,
        p: *mut u8,
        old_bytes: usize,
        new_bytes: usize,
        align: usize,
    ) -> *mut u8 {
        if p.is_null() || old_bytes == 0 {
            return self.alloc(new_bytes, align);
        }
        let (old_cls, old_rounded) = size_class(old_bytes, align);
        let (new_cls, new_rounded) = size_class(new_bytes, align);
        // Same power-of-two bucket: zero-copy no-op!
        if old_cls == new_cls {
            return p;
        }
        // In-place frontier expansion if `p` is the latest bump block!
        if p == self.last_alloc && old_rounded == self.last_size && new_rounded > old_rounded {
            let offset = unsafe { p.offset_from(self.base) as usize };
            if offset + old_rounded == self.cursor
                && let Some(next_cursor) = offset.checked_add(new_rounded)
                    && next_cursor <= self.cap
                        && unsafe {
                            sys::commit_up_to(self.base, self.cap, &mut self.committed, next_cursor)
                        }
                    {
                        let delta = new_rounded - old_rounded;
                        self.cursor = next_cursor;
                        self.last_size = new_rounded;
                        self.live_bytes += delta;
                        if self.live_bytes > self.peak_live_bytes {
                            self.peak_live_bytes = self.live_bytes;
                        }
                        return p;
                    }
        }
        let np = self.alloc(new_bytes, align);
        if np.is_null() {
            return ptr::null_mut();
        }
        let copy_len = old_bytes.min(new_bytes);
        unsafe {
            ptr::copy_nonoverlapping(p, np, copy_len);
        }
        unsafe { self.free(p, old_bytes, align) };
        np
    }
}

impl Drop for IsolateArena {
    fn drop(&mut self) {
        unsafe {
            sys::unmap_anon(self.base, self.cap);
        }
        self.base = ptr::null_mut();
        self.cap = 0;
    }
}

thread_local! {
    static ACTIVE_ARENA: Cell<*mut IsolateArena> = const { Cell::new(ptr::null_mut()) };
}

pub struct IsolateScope<'a> {
    prev: *mut IsolateArena,
    _marker: std::marker::PhantomData<&'a mut IsolateArena>,
}

impl Drop for IsolateScope<'_> {
    fn drop(&mut self) {
        ACTIVE_ARENA.with(|c| c.set(self.prev));
    }
}

#[inline(always)]
fn with_active_arena<R>(f: impl FnOnce(&mut IsolateArena) -> R) -> Option<R> {
    ACTIVE_ARENA.with(|c| {
        let p = c.get();
        if p.is_null() {
            None
        } else {
            Some(f(unsafe { &mut *p }))
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_arena_alloc(bytes: usize, align: usize) -> *mut u8 {
    with_active_arena(|a| a.alloc(bytes, align)).unwrap_or(ptr::null_mut())
}

#[unsafe(no_mangle)]
/// # Safety
/// The pointer must be null or a live allocation of the stated layout in the active arena.
pub unsafe extern "C" fn bbp_rt_arena_realloc(
    p: *mut u8,
    old_bytes: usize,
    new_bytes: usize,
    align: usize,
) -> *mut u8 {
    with_active_arena(|a| unsafe { a.realloc(p, old_bytes, new_bytes, align) }).unwrap_or(ptr::null_mut())
}

#[unsafe(no_mangle)]
/// # Safety
/// The pointer must be null or a live allocation of the stated layout in the active arena.
pub unsafe extern "C" fn bbp_rt_arena_free(p: *mut u8, bytes: usize, align: usize) {
    let _ = with_active_arena(|a| unsafe { a.free(p, bytes, align) });
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_os_trim_memory() -> bool {
    with_active_arena(|a| {
        a.trim();
        true
    })
    .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bbp_rt::{ArenaVec, InlineVec, bytes_of, from_bytes, to_bytes};

    #[test]
    fn arena_vec_push_grow_and_drop_reclaims() {
        let mut arena = IsolateArena::new(4 * 1024 * 1024).unwrap();
        arena.with(|| {
            let mut v = ArenaVec::<i64>::new();
            for i in 0..10_000 {
                v.push(i);
            }
            assert_eq!(v.len(), 10_000);
            assert_eq!(v[9_999], 9_999);
            let encoded = to_bytes(&v[..]);
            let (decoded, ok) = from_bytes::<i64>(&encoded[..]);
            assert!(ok);
            assert_eq!(&decoded[..], &v[..]);
            assert_eq!(bytes_of(&v[..]).len(), 80_000);
        });
        let st = arena.stats();
        assert_eq!(st.live_bytes, 0, "all arena allocations must be returned on drop");
        assert!(st.peak_live_bytes > 0);
    }

    #[test]
    fn arena_enforces_hard_cap() {
        let mut arena = IsolateArena::new(128 * 1024).unwrap();
        let p = arena.alloc(256 * 1024, 8);
        assert!(p.is_null(), "allocation exceeding hard cap must fail cleanly");
    }

    #[test]
    fn inline_vec_stack_operations() {
        let mut iv = InlineVec::<u32, 8>::new();
        assert_eq!(iv.cap(), 8);
        iv.push(10);
        iv.push(20);
        iv.append_slice(&[30, 40]);
        assert_eq!(&iv[..], &[10, 20, 30, 40]);
        assert_eq!(iv.pop_checked(), 40);
        let copy = iv; // Copy!
        assert_eq!(&copy[..], &[10, 20, 30]);
    }
}
