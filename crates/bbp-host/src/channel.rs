//! Pure-Rust in-process BBP session channel (`bbp_chan_*` ABI), worker thread
//! launcher with per-worker bounded `mmap` `IsolateArena`, and in-memory
//! `bbp-services.js` -> frozen `bbp-services.img` compiler.
//!
//! Mirrors `src/goose/channel.h` (128-byte isolated hot atomic cache line,
//! adaptive spin with `isb`/`pause`, condvar fallback, drop-queue piggybacking,
//! and contained panic/abort reporting) so `src/goose/application.rs` drives
//! `#![no_std]` `bbp-vm` workers with zero protocol changes.

use crate::IsolateArena;
use bbp_rt::ArenaVec;
use std::cell::UnsafeCell;
use std::ptr;
use std::slice;
use std::sync::atomic::{AtomicI32, AtomicUsize, Ordering, fence};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const STATE_IDLE: i32 = 0;
const STATE_REQ_READY: i32 = 1;
const STATE_WORKING: i32 = 2;
const STATE_REP_READY: i32 = 3;
const STATE_EXITED: i32 = 4;

const DEFAULT_SPIN_US: u64 = 200;

#[inline(always)]
fn cpu_relax() {
    #[cfg(target_arch = "aarch64")]
    unsafe {
        std::arch::asm!("isb", options(nostack, preserves_flags));
    }
    #[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
    {
        std::hint::spin_loop();
    }
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64", target_arch = "x86")))]
    {
        std::hint::spin_loop();
    }
}

fn spin_duration_default() -> Duration {
    let mut us = DEFAULT_SPIN_US;
    if let Ok(env) = std::env::var("BBP_SPIN_US")
        && let Ok(parsed) = env.trim().parse::<u64>()
            && parsed <= 10_000 {
                us = parsed;
            }
    Duration::from_micros(us)
}

#[repr(align(128))]
struct HotLine {
    state: AtomicI32,
    rust_waiting: AtomicI32,
    worker_waiting: AtomicI32,
    cancelled: AtomicI32,
    closed: AtomicI32,
    worker_exited: AtomicI32,
    spin_dur: Duration,
}

struct Payloads {
    req_buf: Vec<u8>,
    rep_buf: Vec<u8>,
    rep_tag: i32,
    rep_used: i64,
    drop_buf: Vec<u32>,
}

struct AbortState {
    aborted: i32,
    abort_buf: Vec<u8>,
}

#[repr(align(128))]
pub struct BbpChannel {
    hot: HotLine,
    refs: AtomicUsize,
    mu: Mutex<AbortState>,
    cond_rust: Condvar,
    cond_worker: Condvar,

    // Startup parameters (immutable after creation).
    image_ptr: *const u8,
    image_len: i64,
    memory_limit: i64,
    stack_limit: i64,
    share_grant: i64,
    wire_mode: i64,

    // Synchronized strictly by `hot.state` Acquire/Release transitions.
    payloads: UnsafeCell<Payloads>,
}

unsafe impl Send for BbpChannel {}
unsafe impl Sync for BbpChannel {}

#[inline(always)]
unsafe fn chan_ref<'a>(handle: u64) -> &'a BbpChannel {
    unsafe { &*(handle as usize as *const BbpChannel) }
}

/// Create a new channel with refcount = 2 (1 host handle + 1 worker handle).
pub fn create(
    image_ptr: *const u8,
    image_len: i64,
    memory_limit: i64,
    stack_limit: i64,
    share_grant: i64,
    wire_mode: i64,
) -> u64 {
    let ch = Box::new(BbpChannel {
        hot: HotLine {
            state: AtomicI32::new(STATE_WORKING),
            rust_waiting: AtomicI32::new(0),
            worker_waiting: AtomicI32::new(0),
            cancelled: AtomicI32::new(0),
            closed: AtomicI32::new(0),
            worker_exited: AtomicI32::new(0),
            spin_dur: spin_duration_default(),
        },
        refs: AtomicUsize::new(2),
        mu: Mutex::new(AbortState {
            aborted: 0,
            abort_buf: Vec::new(),
        }),
        cond_rust: Condvar::new(),
        cond_worker: Condvar::new(),
        image_ptr,
        image_len,
        memory_limit,
        stack_limit,
        share_grant,
        wire_mode,
        payloads: UnsafeCell::new(Payloads {
            req_buf: Vec::with_capacity(4096),
            rep_buf: Vec::with_capacity(4096),
            rep_tag: 0,
            rep_used: 0,
            drop_buf: Vec::with_capacity(256),
        }),
    });
    Box::into_raw(ch) as usize as u64
}

pub fn release(handle: u64) {
    if handle == 0 {
        return;
    }
    let ptr = handle as usize as *mut BbpChannel;
    let prev = unsafe { (*ptr).refs.fetch_sub(1, Ordering::AcqRel) };
    if prev == 1 {
        unsafe {
            drop(Box::from_raw(ptr));
        }
    }
}

pub fn cancel(handle: u64) {
    if handle == 0 {
        return;
    }
    let ch = unsafe { chan_ref(handle) };
    ch.hot.cancelled.store(1, Ordering::Release);
    fence(Ordering::SeqCst);
    if ch.hot.worker_waiting.load(Ordering::Acquire) != 0 {
        let _g = ch.mu.lock().unwrap();
        ch.cond_worker.notify_all();
    }
}

pub fn close(handle: u64, wait_ms: i32, cancel_now: i32) {
    if handle == 0 {
        return;
    }
    let ch = unsafe { chan_ref(handle) };
    ch.hot.closed.store(1, Ordering::Release);
    if cancel_now != 0 {
        ch.hot.cancelled.store(1, Ordering::Release);
    }
    let mut guard = ch.mu.lock().unwrap();
    ch.cond_worker.notify_all();
    if wait_ms > 0 && ch.hot.worker_exited.load(Ordering::Acquire) == 0 {
        let deadline = Instant::now() + Duration::from_millis(wait_ms as u64);
        while ch.hot.worker_exited.load(Ordering::Acquire) == 0 {
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            let (g, res) = ch.cond_rust.wait_timeout(guard, deadline - now).unwrap();
            guard = g;
            if res.timed_out() {
                break;
            }
        }
        if ch.hot.worker_exited.load(Ordering::Acquire) == 0 {
            ch.hot.cancelled.store(1, Ordering::Release);
            ch.cond_worker.notify_all();
        }
    }
}

/// # Safety
/// The channel must be live and the input buffers readable for their supplied lengths.
pub unsafe fn post_req(
    handle: u64,
    p0: *const u8,
    n0: i64,
    p1: *const u8,
    n1: i64,
    p2: *const u8,
    n2: i64,
) -> i32 {
    if handle == 0 || n0 < 0 || n1 < 0 || n2 < 0 {
        return 0;
    }
    let ch = unsafe { chan_ref(handle) };
    let total = (n0 + n1 + n2) as usize;
    let payloads = unsafe { &mut *ch.payloads.get() };
    payloads.req_buf.clear();
    payloads.req_buf.reserve(total);
    unsafe {
        if n0 > 0 {
            payloads
                .req_buf
                .extend_from_slice(slice::from_raw_parts(p0, n0 as usize));
        }
        if n1 > 0 {
            payloads
                .req_buf
                .extend_from_slice(slice::from_raw_parts(p1, n1 as usize));
        }
        if n2 > 0 {
            payloads
                .req_buf
                .extend_from_slice(slice::from_raw_parts(p2, n2 as usize));
        }
    }
    ch.hot.state.store(STATE_REQ_READY, Ordering::Release);
    fence(Ordering::SeqCst);
    if ch.hot.worker_waiting.load(Ordering::Acquire) != 0 {
        let _g = ch.mu.lock().unwrap();
        ch.cond_worker.notify_one();
    }
    1
}

/// Returns: 0 = timeout, 1 = REP_READY, 2 = EXITED.
pub fn wait_rep(handle: u64, timeout_ms: i32) -> i32 {
    let ch = unsafe { chan_ref(handle) };
    let st = ch.hot.state.load(Ordering::Acquire);
    if st == STATE_REP_READY {
        return 1;
    }
    if st == STATE_EXITED || ch.hot.worker_exited.load(Ordering::Acquire) != 0 {
        return if ch.hot.state.load(Ordering::Acquire) == STATE_REP_READY {
            1
        } else {
            2
        };
    }
    if !ch.hot.spin_dur.is_zero() {
        let deadline = Instant::now() + ch.hot.spin_dur;
        loop {
            for _ in 0..16 {
                let s = ch.hot.state.load(Ordering::Acquire);
                if s == STATE_REP_READY {
                    return 1;
                }
                if s == STATE_EXITED || ch.hot.worker_exited.load(Ordering::Acquire) != 0 {
                    return if ch.hot.state.load(Ordering::Acquire) == STATE_REP_READY {
                        1
                    } else {
                        2
                    };
                }
                cpu_relax();
            }
            if Instant::now() >= deadline {
                break;
            }
        }
    }
    let mut guard = ch.mu.lock().unwrap();
    ch.hot.rust_waiting.store(1, Ordering::Release);
    fence(Ordering::SeqCst);
    let mut st = ch.hot.state.load(Ordering::Acquire);
    let res = if st == STATE_REP_READY {
        1
    } else if st == STATE_EXITED || ch.hot.worker_exited.load(Ordering::Acquire) != 0 {
        if ch.hot.state.load(Ordering::Acquire) == STATE_REP_READY {
            1
        } else {
            2
        }
    } else {
        let deadline = Instant::now() + Duration::from_millis(timeout_ms.max(0) as u64);
        while {
            st = ch.hot.state.load(Ordering::Acquire);
            st != STATE_REP_READY
                && st != STATE_EXITED
                && ch.hot.worker_exited.load(Ordering::Acquire) == 0
        } {
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            let (g, wait_res) = ch.cond_rust.wait_timeout(guard, deadline - now).unwrap();
            guard = g;
            if wait_res.timed_out() {
                break;
            }
        }
        st = ch.hot.state.load(Ordering::Acquire);
        if st == STATE_REP_READY {
            1
        } else if st == STATE_EXITED || ch.hot.worker_exited.load(Ordering::Acquire) != 0 {
            2
        } else {
            0
        }
    };
    ch.hot.rust_waiting.store(0, Ordering::Release);
    drop(guard);
    res
}

/// # Safety
/// The handle must be live and outputs writable. Read the reply before consuming it.
pub unsafe fn read_rep(
    handle: u64,
    out_tag: *mut i32,
    out_used: *mut i64,
    out_data: *mut *const u8,
    out_len: *mut i64,
    out_drops: *mut *const u32,
    out_drop_len: *mut i64,
) {
    let ch = unsafe { chan_ref(handle) };
    let payloads = unsafe { &*ch.payloads.get() };
    unsafe {
        *out_tag = payloads.rep_tag;
        *out_used = payloads.rep_used;
        *out_data = payloads.rep_buf.as_ptr();
        *out_len = payloads.rep_buf.len() as i64;
        *out_drops = payloads.drop_buf.as_ptr();
        *out_drop_len = payloads.drop_buf.len() as i64;
    }
}

pub fn consume_rep(handle: u64) {
    let ch = unsafe { chan_ref(handle) };
    let payloads = unsafe { &mut *ch.payloads.get() };
    payloads.drop_buf.clear();
    let _ = ch.hot.state.compare_exchange(
        STATE_REP_READY,
        STATE_IDLE,
        Ordering::AcqRel,
        Ordering::Acquire,
    );
    fence(Ordering::SeqCst);
    if ch.hot.worker_waiting.load(Ordering::Acquire) != 0 {
        let _g = ch.mu.lock().unwrap();
        ch.cond_worker.notify_one();
    }
}

/// # Safety
/// The handle must be live and outputs writable. Read the message before release.
pub unsafe fn read_abort(
    handle: u64,
    out_aborted: *mut i32,
    out_data: *mut *const u8,
    out_len: *mut i64,
) {
    let ch = unsafe { chan_ref(handle) };
    let guard = ch.mu.lock().unwrap();
    unsafe {
        *out_aborted = guard.aborted;
        *out_data = if guard.abort_buf.is_empty() {
            ptr::null()
        } else {
            guard.abort_buf.as_ptr()
        };
        *out_len = guard.abort_buf.len() as i64;
    }
}

fn wait_consumed(ch: &BbpChannel) {
    if ch.hot.state.load(Ordering::Acquire) != STATE_REP_READY {
        return;
    }
    if ch.hot.closed.load(Ordering::Acquire) != 0 || ch.hot.cancelled.load(Ordering::Acquire) != 0 {
        return;
    }
    if !ch.hot.spin_dur.is_zero() {
        let deadline = Instant::now() + ch.hot.spin_dur;
        loop {
            for _ in 0..16 {
                if ch.hot.state.load(Ordering::Acquire) != STATE_REP_READY {
                    return;
                }
                if ch.hot.closed.load(Ordering::Acquire) != 0
                    || ch.hot.cancelled.load(Ordering::Acquire) != 0
                {
                    return;
                }
                cpu_relax();
            }
            if Instant::now() >= deadline {
                break;
            }
        }
    }
    let mut guard = ch.mu.lock().unwrap();
    ch.hot.worker_waiting.store(1, Ordering::Release);
    fence(Ordering::SeqCst);
    while ch.hot.state.load(Ordering::Acquire) == STATE_REP_READY
        && ch.hot.closed.load(Ordering::Acquire) == 0
        && ch.hot.cancelled.load(Ordering::Acquire) == 0
    {
        guard = ch.cond_worker.wait(guard).unwrap();
    }
    ch.hot.worker_waiting.store(0, Ordering::Release);
    drop(guard);
}

// ---- Worker-side extern "C" hooks imported by `#![no_std]` `bbp-rt` ------

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_chan_param(handle: u64, which: i64) -> i64 {
    if handle == 0 {
        return 0;
    }
    let ch = unsafe { chan_ref(handle) };
    match which {
        0 => ch.memory_limit,
        1 => ch.stack_limit,
        2 => ch.share_grant,
        3 => ch.wire_mode,
        _ => 0,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_chan_image_len(handle: u64) -> i64 {
    if handle == 0 {
        return 0;
    }
    let ch = unsafe { chan_ref(handle) };
    if ch.image_ptr.is_null() {
        0
    } else {
        ch.image_len
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_chan_image_read(
    handle: u64,
    offset: i64,
    count: i64,
    out: &mut ArenaVec<u8>,
) -> bool {
    if handle == 0 || offset < 0 || count < 0 {
        return false;
    }
    let ch = unsafe { chan_ref(handle) };
    if ch.image_ptr.is_null() || offset > ch.image_len || count > ch.image_len - offset {
        return false;
    }
    if count > 0 {
        let src = unsafe { slice::from_raw_parts(ch.image_ptr.add(offset as usize), count as usize) };
        out.append_slice(src);
    }
    true
}

fn share_code_image_from_raw(
    img_ptr: *const u8,
    img_len: usize,
    offset: i64,
    size: i64,
    out: &mut ArenaVec<u8>,
) -> bool {
    if img_ptr.is_null() || offset < 0 || size < 4096 {
        return false;
    }
    let off = offset as usize;
    let sz = size as usize;
    if off > img_len || sz > img_len - off {
        return false;
    }
    let src = unsafe { slice::from_raw_parts(img_ptr.add(off), sz) };
    // Fast content fingerprint so even transient stack slices at the same address can't collide.
    let mut fp: u64 = 0xcbf29ce484222325;
    for &b in &src[..64.min(sz)] {
        fp ^= b as u64;
        fp = fp.wrapping_mul(0x100000001b3);
    }
    for &b in &src[sz.saturating_sub(64)..] {
        fp ^= b as u64;
        fp = fp.wrapping_mul(0x100000001b3);
    }
    type SharedImgEntry = ((usize, i64, i64, u64), Arc<Vec<u8>>);
    static SHARED_CODE_IMG: OnceLock<Mutex<Option<SharedImgEntry>>> = OnceLock::new();
    let cache = SHARED_CODE_IMG.get_or_init(|| Mutex::new(None));
    let key = (img_ptr as usize, offset, size, fp);
    let mut guard = cache.lock().unwrap();
    let arc_ref: &Arc<Vec<u8>> = match guard.as_ref() {
        Some((k, v)) if *k == key => v,
        _ => {
            let mut v = Vec::with_capacity(sz + 1);
            v.push(0u8);
            v.extend_from_slice(src);
            *guard = Some((key, Arc::new(v)));
            &guard.as_ref().unwrap().1
        }
    };
    let ptr = arc_ref.as_ptr();
    let len = arc_ref.len();
    drop(guard);
    *out = unsafe { ArenaVec::from_borrowed_static(ptr, len) };
    true
}

/// Share the frozen cold-bytecode `code.image` section (`[0u8] + image[offset..offset+size]`)
/// across all worker isolates via a single process-wide `Arc<Vec<u8>>` with zero per-worker
/// arena allocation or copy.
#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_chan_share_code_image(
    handle: u64,
    offset: i64,
    size: i64,
    out: &mut ArenaVec<u8>,
) -> bool {
    if handle == 0 {
        return false;
    }
    let ch = unsafe { chan_ref(handle) };
    share_code_image_from_raw(ch.image_ptr, ch.image_len.max(0) as usize, offset, size, out)
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_share_code_image_slice(
    img_ptr: *const u8,
    img_len: usize,
    offset: i64,
    size: i64,
    out: &mut ArenaVec<u8>,
) -> bool {
    share_code_image_from_raw(img_ptr, img_len, offset, size, out)
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_chan_share_slice_u8(
    handle: u64,
    offset: i64,
    count: i64,
    out: &mut ArenaVec<u8>,
) -> bool {
    if handle == 0 || offset < 0 || count < 0 {
        return false;
    }
    let ch = unsafe { chan_ref(handle) };
    if ch.image_ptr.is_null() || offset > ch.image_len || count > ch.image_len - offset {
        return false;
    }
    if count == 0 {
        out.clear();
        return true;
    }
    let ptr = unsafe { ch.image_ptr.add(offset as usize) };
    *out = unsafe { ArenaVec::from_borrowed_static(ptr, count as usize) };
    true
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_chan_is_cancelled(handle: u64) -> bool {
    if handle == 0 {
        return false;
    }
    let ch = unsafe { chan_ref(handle) };
    ch.hot.cancelled.load(Ordering::Acquire) != 0
}

#[unsafe(no_mangle)]
/// # Safety
/// The channel must be live and the input buffers readable for their supplied lengths.
pub unsafe extern "C" fn bbp_rt_chan_push_drops(handle: u64, raw: *const u8, raw_len: usize) {
    let count = raw_len / 4;
    if handle == 0 || count == 0 {
        return;
    }
    let ch = unsafe { chan_ref(handle) };
    wait_consumed(ch);
    if ch.hot.closed.load(Ordering::Acquire) != 0 || ch.hot.cancelled.load(Ordering::Acquire) != 0 {
        return;
    }
    let payloads = unsafe { &mut *ch.payloads.get() };
    let bytes = unsafe { slice::from_raw_parts(raw, count * 4) };
    for chunk in bytes.as_chunks::<4>().0 {
        payloads
            .drop_buf
            .push(u32::from_ne_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
    }
}

#[unsafe(no_mangle)]
/// # Safety
/// The channel must be live and the input buffers readable for their supplied lengths.
pub unsafe extern "C" fn bbp_rt_chan_send_rep(
    handle: u64,
    tag: i64,
    data: *const u8,
    data_len: usize,
    used: i64,
) {
    if handle == 0 {
        return;
    }
    let ch = unsafe { chan_ref(handle) };
    wait_consumed(ch);
    if ch.hot.closed.load(Ordering::Acquire) != 0 || ch.hot.cancelled.load(Ordering::Acquire) != 0 {
        return;
    }
    let payloads = unsafe { &mut *ch.payloads.get() };
    payloads.rep_buf.clear();
    if data_len > 0 {
        let src = unsafe { slice::from_raw_parts(data, data_len) };
        payloads.rep_buf.extend_from_slice(src);
    }
    payloads.rep_tag = tag as i32;
    payloads.rep_used = used;
    ch.hot.state.store(STATE_REP_READY, Ordering::Release);
    fence(Ordering::SeqCst);
    if ch.hot.rust_waiting.load(Ordering::Acquire) != 0 {
        let _g = ch.mu.lock().unwrap();
        ch.cond_rust.notify_one();
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_chan_wait_req_len(handle: u64) -> i64 {
    if handle == 0 {
        return -1;
    }
    let ch = unsafe { chan_ref(handle) };
    if ch.hot.state.load(Ordering::Acquire) == STATE_REQ_READY {
        return unsafe { (*ch.payloads.get()).req_buf.len() as i64 };
    }
    if ch.hot.closed.load(Ordering::Acquire) != 0 || ch.hot.cancelled.load(Ordering::Acquire) != 0 {
        return -1;
    }
    if !ch.hot.spin_dur.is_zero() {
        let deadline = Instant::now() + ch.hot.spin_dur;
        loop {
            for _ in 0..16 {
                if ch.hot.state.load(Ordering::Acquire) == STATE_REQ_READY {
                    return unsafe { (*ch.payloads.get()).req_buf.len() as i64 };
                }
                if ch.hot.closed.load(Ordering::Acquire) != 0
                    || ch.hot.cancelled.load(Ordering::Acquire) != 0
                {
                    return -1;
                }
                cpu_relax();
            }
            if Instant::now() >= deadline {
                break;
            }
        }
    }
    let mut guard = ch.mu.lock().unwrap();
    ch.hot.worker_waiting.store(1, Ordering::Release);
    fence(Ordering::SeqCst);
    let len = loop {
        if ch.hot.state.load(Ordering::Acquire) == STATE_REQ_READY {
            break unsafe { (*ch.payloads.get()).req_buf.len() as i64 };
        }
        if ch.hot.closed.load(Ordering::Acquire) != 0 || ch.hot.cancelled.load(Ordering::Acquire) != 0
        {
            break -1;
        }
        guard = ch.cond_worker.wait(guard).unwrap();
    };
    ch.hot.worker_waiting.store(0, Ordering::Release);
    drop(guard);
    len
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_chan_req_is_restore(handle: u64) -> bool {
    if handle == 0 {
        return false;
    }
    let ch = unsafe { chan_ref(handle) };
    let payloads = unsafe { &*ch.payloads.get() };
    payloads.req_buf.starts_with(b"RESTORE")
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_chan_take_req(handle: u64, out: &mut ArenaVec<u8>) {
    if handle == 0 {
        return;
    }
    let ch = unsafe { chan_ref(handle) };
    let payloads = unsafe { &*ch.payloads.get() };
    if !payloads.req_buf.is_empty() {
        out.append_slice(&payloads.req_buf);
    }
    ch.hot.state.store(STATE_WORKING, Ordering::Release);
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_chan_skip_req(handle: u64) {
    if handle == 0 {
        return;
    }
    let ch = unsafe { chan_ref(handle) };
    ch.hot.state.store(STATE_WORKING, Ordering::Release);
}

#[unsafe(no_mangle)]
/// # Safety
/// The channel must be live and the input buffers readable for their supplied lengths.
pub unsafe extern "C" fn bbp_rt_chan_worker_exited(
    handle: u64,
    ok: bool,
    reason: *const u8,
    reason_len: usize,
) {
    if handle == 0 {
        return;
    }
    let ch = unsafe { chan_ref(handle) };
    {
        let mut guard = ch.mu.lock().unwrap();
        if !ok {
            guard.aborted = 1;
            if reason_len > 0 && !reason.is_null() {
                let bytes = unsafe { slice::from_raw_parts(reason, reason_len) };
                guard.abort_buf = bytes.to_vec();
            }
        }
        ch.hot.worker_exited.store(1, Ordering::Release);
        if ch.hot.state.load(Ordering::Acquire) != STATE_REP_READY {
            ch.hot.state.store(STATE_EXITED, Ordering::Release);
        }
        ch.cond_rust.notify_all();
    }
    release(handle);
}

// ---- Worker launcher + in-memory service image freezing ------------------

/// Spawn an isolated Rust `#![no_std]` BBP worker thread backed by its own
/// bounded `mmap` `IsolateArena`. Returns an opaque handle to pass to `reap_worker`.
pub fn spawn_worker(chan: u64) -> Result<i64, String> {
    let mem_limit = bbp_rt_chan_param(chan, 0).max(64 * 1024 * 1024) as usize;
    // Reserve generous virtual address space (demand-paged via mmap; untouched
    // pages cost 0 RSS) while bounding the isolate cleanly.
    let arena_cap = mem_limit
        .saturating_mul(4)
        .clamp(512 * 1024 * 1024, 2 * 1024 * 1024 * 1024);

    let handle: JoinHandle<()> = std::thread::Builder::new()
        .name("bbp-rust-worker".into())
        .stack_size(16 << 20)
        .spawn(move || {
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut arena = IsolateArena::new(arena_cap)
                    .expect("bbp-rust-worker: mmap IsolateArena failed");
                arena.with(|| {
                    bbp_vm::application::embedded_inprocess(chan);
                });
            }));
            match outcome {
                Ok(()) => {
                    unsafe { bbp_rt_chan_worker_exited(chan, true, ptr::null(), 0) };
                }
                Err(payload) => {
                    let msg = if let Some(s) = payload.downcast_ref::<&str>() {
                        (*s).to_owned()
                    } else if let Some(s) = payload.downcast_ref::<String>() {
                        s.clone()
                    } else {
                        "BBP Rust worker panicked".to_owned()
                    };
                    unsafe { bbp_rt_chan_worker_exited(chan, false, msg.as_ptr(), msg.len()) };
                }
            }
        })
        .map_err(|e| format!("spawn BBP Rust worker: {e}"))?;

    Ok(Box::into_raw(Box::new(handle)) as usize as i64)
}

pub fn reap_worker(reaper: i64) {
    if reaper == 0 {
        return;
    }
    let handle = unsafe { Box::from_raw(reaper as usize as *mut JoinHandle<()>) };
    let _ = handle.join();
}

/// Compile `bbp-services.js` to validated GSP and freeze its initialized heap
/// snapshot (`bbp-services.img`) completely in memory inside a disposable
/// `IsolateArena` (zero RSS retained after return).
pub fn freeze_service_js(js_source: &[u8]) -> Result<Vec<u8>, String> {
    let mut arena = IsolateArena::new(512 * 1024 * 1024)
        .map_err(|e| format!("freeze_service_js arena: {e}"))?;
    arena.with(|| {
        let mut tree = bbp_vm::js_syntax::Tree {
            inherited_strict: false,
            ..Default::default()
        };
        let mut gsp = ArenaVec::<u8>::new();
        if !bbp_vm::js_lower::compile(&mut tree, js_source, &mut gsp) {
            return Err(format!(
                "BBP services JS compile failed at {}: {}",
                tree.error_at,
                String::from_utf8_lossy(&tree.message[..])
            ));
        }
        let status = bbp_vm::program::validate(&gsp[..]);
        if status != bbp_vm::program::Error::None {
            return Err("BBP services GSP validation failed".to_owned());
        }
        let mut out = ArenaVec::<u8>::new();
        if !bbp_vm::application::freeze_gsp_bytes(&gsp[..], &mut out) {
            return Err("BBP services bootstrap/freeze failed".to_owned());
        }
        Ok(out.as_slice().to_vec())
    })
}
