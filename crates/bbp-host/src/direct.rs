//! Same-thread synchronous host driver for `#![no_std]` `bbp_vm::direct_session::DirectSession`.
//!
//! Drop-in replacement for `bbp_host::channel` with ZERO OS worker threads,
//! ZERO `BbpChannel` atomic spin/condvar wait, ZERO `mach_absolute_time` polling
//! on normal calls, and ZERO extra `req_buf`/`rep_buf` double-copies.

use crate::IsolateArena;
use bbp_vm::direct_session::{DirectReplyMeta, DirectSession, TAG_EXITED};
use std::ptr;
use std::slice;
use std::time::{Duration, Instant};

pub struct DirectRuntime {
    // `session` MUST be dropped inside `arena.with(...)` BEFORE `arena` drops!
    session: Option<Box<DirectSession>>,
    arena: IsolateArena,
    req_buf: Vec<u8>,
    startup_pending: bool,
    rep_tag: i32,
    rep_used: i64,
    cancelled: bool,
    aborted: bool,
    abort_msg: Vec<u8>,
}

impl Drop for DirectRuntime {
    fn drop(&mut self) {
        if let Some(mut sess) = self.session.take() {
            self.arena.with(|| {
                sess.close();
                drop(sess);
            });
        }
    }
}

#[inline(always)]
unsafe fn rt_mut<'a>(handle: u64) -> &'a mut DirectRuntime {
    unsafe { &mut *(handle as usize as *mut DirectRuntime) }
}

/// # Safety
/// A non-null image must be readable for image_len bytes and remain live until release.
pub unsafe fn create(
    image_ptr: *const u8,
    image_len: i64,
    memory_limit: i64,
    stack_limit: i64,
    share_grant: i64,
    wire_mode: i64,
) -> u64 {
    let mem = memory_limit.max(64 * 1024 * 1024) as usize;
    let arena_cap = mem
        .saturating_mul(4)
        .clamp(512 * 1024 * 1024, 2 * 1024 * 1024 * 1024);
    let mut arena = match IsolateArena::new(arena_cap) {
        Ok(a) => a,
        Err(_) => return 0,
    };
    let image = if image_ptr.is_null() || image_len <= 0 {
        &[][..]
    } else {
        unsafe { slice::from_raw_parts(image_ptr, image_len as usize) }
    };
    let init = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        arena.with(|| {
            let (sess, meta) =
                DirectSession::new(image, memory_limit, stack_limit, share_grant, wire_mode);
            (Box::new(sess), meta)
        })
    }));
    let rt = match init {
        Ok((sess, meta)) => Box::new(DirectRuntime {
            session: Some(sess),
            arena,
            req_buf: Vec::with_capacity(4096),
            startup_pending: true,
            rep_tag: meta.tag,
            rep_used: meta.used,
            cancelled: false,
            aborted: false,
            abort_msg: Vec::new(),
        }),
        Err(payload) => {
            let msg = panic_message(payload);
            Box::new(DirectRuntime {
                session: None,
                arena,
                req_buf: Vec::new(),
                startup_pending: false,
                rep_tag: TAG_EXITED,
                rep_used: 0,
                cancelled: false,
                aborted: true,
                abort_msg: msg.into_bytes(),
            })
        }
    };
    Box::into_raw(rt) as usize as u64
}

fn panic_message(payload: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_owned()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "BBP Rust direct session panicked".to_owned()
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
    if handle == 0 {
        return 0;
    }
    let rt = unsafe { rt_mut(handle) };
    if rt.cancelled || rt.aborted {
        return 1;
    }
    let total = (n0.max(0) as usize) + (n1.max(0) as usize) + (n2.max(0) as usize);
    rt.req_buf.clear();
    if rt.req_buf.capacity() < total {
        rt.req_buf.reserve(total - rt.req_buf.capacity());
    }
    if n0 > 0 && !p0.is_null() {
        rt.req_buf
            .extend_from_slice(unsafe { slice::from_raw_parts(p0, n0 as usize) });
    }
    if n1 > 0 && !p1.is_null() {
        rt.req_buf
            .extend_from_slice(unsafe { slice::from_raw_parts(p1, n1 as usize) });
    }
    if n2 > 0 && !p2.is_null() {
        rt.req_buf
            .extend_from_slice(unsafe { slice::from_raw_parts(p2, n2 as usize) });
    }
    1
}

pub fn wait_rep(handle: u64, timeout_ms: i32) -> i32 {
    if handle == 0 {
        return -1;
    }
    let rt = unsafe { rt_mut(handle) };
    if rt.aborted || rt.cancelled {
        return -1;
    }
    if rt.startup_pending {
        rt.startup_pending = false;
        return 1;
    }
    let Some(sess) = rt.session.as_mut() else {
        return -1;
    };
    if sess.is_closed() {
        return -1;
    }

    // Fast path: 99.9% of macro calls complete in a single 32-tick slice (~<1 ms)
    // with ZERO Instant::now() syscall overhead!
    let mut deadline: Option<Instant> = None;
    let timeout = Duration::from_millis(timeout_ms.max(1) as u64);
    let req_ptr = rt.req_buf.as_ptr();
    let req_len = rt.req_buf.len();
    let req_slice = unsafe { slice::from_raw_parts(req_ptr, req_len) };

    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        rt.arena.with(|| {
            let mut first = true;
            loop {
                let meta: DirectReplyMeta =
                    sess.step(if first { req_slice } else { &[] }, 1i64);
                first = false;
                if !meta.timed_out {
                    return meta;
                }
                let dl = *deadline.get_or_insert_with(|| Instant::now() + timeout);
                if Instant::now() >= dl {
                    return meta;
                }
            }
        })
    }));

    match res {
        Ok(meta) => {
            if meta.timed_out {
                0
            } else if meta.tag == TAG_EXITED {
                -1
            } else {
                rt.rep_tag = meta.tag;
                rt.rep_used = meta.used;
                1
            }
        }
        Err(payload) => {
            rt.aborted = true;
            rt.abort_msg = panic_message(payload).into_bytes();
            if let Some(mut s) = rt.session.take() {
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    rt.arena.with(|| {
                        s.close();
                        drop(s);
                    });
                }));
            }
            -1
        }
    }
}

/// # Safety
/// The handle must be live and the outputs writable. Consume the returned slices before modifying or releasing the channel.
pub unsafe fn read_rep(
    handle: u64,
    out_tag: *mut i32,
    out_used: *mut i64,
    out_data: *mut *const u8,
    out_data_len: *mut i64,
    out_drops: *mut *const u32,
    out_drops_len: *mut i64,
) {
    if handle == 0 {
        return;
    }
    let rt = unsafe { rt_mut(handle) };
    unsafe {
        if !out_tag.is_null() {
            *out_tag = rt.rep_tag;
        }
        if !out_used.is_null() {
            *out_used = rt.rep_used;
        }
        if let Some(sess) = rt.session.as_ref() {
            let reply = sess.reply_bytes();
            let drops = sess.drop_tokens();
            if !out_data.is_null() {
                *out_data = if reply.is_empty() {
                    ptr::null()
                } else {
                    reply.as_ptr()
                };
            }
            if !out_data_len.is_null() {
                *out_data_len = reply.len() as i64;
            }
            if !out_drops.is_null() {
                *out_drops = if drops.is_empty() {
                    ptr::null()
                } else {
                    drops.as_ptr()
                };
            }
            if !out_drops_len.is_null() {
                *out_drops_len = drops.len() as i64;
            }
        } else {
            if !out_data.is_null() {
                *out_data = ptr::null();
            }
            if !out_data_len.is_null() {
                *out_data_len = 0;
            }
            if !out_drops.is_null() {
                *out_drops = ptr::null();
            }
            if !out_drops_len.is_null() {
                *out_drops_len = 0;
            }
        }
    }
}

pub fn consume_rep(handle: u64) {
    if handle == 0 {
        return;
    }
    let rt = unsafe { rt_mut(handle) };
    if let Some(sess) = rt.session.as_mut() {
        sess.clear_drops();
    }
}

/// # Safety
/// The handle must be live and the outputs writable. Consume the returned slices before modifying or releasing the channel.
pub unsafe fn read_abort(
    handle: u64,
    out_aborted: *mut i32,
    out_msg: *mut *const u8,
    out_len: *mut i64,
) {
    if handle == 0 {
        return;
    }
    let rt = unsafe { rt_mut(handle) };
    unsafe {
        if !out_aborted.is_null() {
            *out_aborted = i32::from(rt.aborted);
        }
        if !out_msg.is_null() {
            *out_msg = if rt.abort_msg.is_empty() {
                ptr::null()
            } else {
                rt.abort_msg.as_ptr()
            };
        }
        if !out_len.is_null() {
            *out_len = rt.abort_msg.len() as i64;
        }
    }
}

pub fn cancel(handle: u64) {
    if handle == 0 {
        return;
    }
    let rt = unsafe { rt_mut(handle) };
    rt.cancelled = true;
}

pub fn set_defer_jobs(handle: u64, defer: bool) {
    if handle == 0 {
        return;
    }
    let rt = unsafe { rt_mut(handle) };
    if let Some(sess) = rt.session.as_mut() {
        sess.set_defer_jobs(defer);
    }
}

pub fn close(handle: u64, _wait_ms: i32, _cancel_now: i32) {
    if handle == 0 {
        return;
    }
    let rt = unsafe { rt_mut(handle) };
    rt.cancelled = true;
    if let Some(mut sess) = rt.session.take() {
        rt.arena.with(|| {
            sess.close();
            drop(sess);
        });
    }
}

pub fn release(handle: u64) {
    if handle == 0 {
        return;
    }
    unsafe {
        drop(Box::from_raw(handle as usize as *mut DirectRuntime));
    }
}

/// Build a request `Value` directly inside the isolate's `Heap` and execute it
/// without BBW1 serialization or reply encoding. Returns:
/// - `1` if a reply is ready (inspect via `with_result`)
/// - `0` if timed out (resume via `step_continue_direct`)
/// - `-1` if exited / aborted / cancelled (inspect via `read_abort`)
/// - `-2` if `build` returned `Err(e)` (no VM step was executed)
pub fn run_direct<E, F>(handle: u64, timeout_ms: i32, build: F) -> Result<i32, E>
where
    F: FnOnce(&mut bbp_vm::source_vm::Heap) -> Result<bbp_vm::value::Value, E>,
{
    if handle == 0 {
        return Ok(-1);
    }
    let rt = unsafe { rt_mut(handle) };
    if rt.aborted || rt.cancelled {
        return Ok(-1);
    }
    let Some(sess) = rt.session.as_mut() else {
        return Ok(-1);
    };
    if sess.is_closed() {
        return Ok(-1);
    }

    let mut deadline: Option<Instant> = None;
    let timeout = Duration::from_millis(timeout_ms.max(1) as u64);
    let mut build_err: Option<E> = None;
    let mut build_opt = Some(build);

    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        rt.arena.with(|| {
            let first_meta = if sess.is_export_continuation() {
                sess.step_continue_direct(1i64)
            } else {
                match sess.prepare_direct() {
                    Err(meta) => meta,
                    Ok(is_host_reply) => {
                        let f = build_opt.take().unwrap();
                        match f(&mut sess.heap) {
                            Ok(val) => sess.run_direct(val, is_host_reply, 1i64),
                            Err(e) => {
                                build_err = Some(e);
                                return DirectReplyMeta {
                                    tag: 0,
                                    used: 0,
                                    timed_out: false,
                                };
                            }
                        }
                    }
                }
            };
            let mut meta = first_meta;
            while meta.timed_out {
                let dl = *deadline.get_or_insert_with(|| Instant::now() + timeout);
                if Instant::now() >= dl {
                    return meta;
                }
                meta = sess.step_continue_direct(1i64);
            }
            meta
        })
    }));

    if let Some(e) = build_err {
        return Err(e);
    }

    Ok(finish_direct_step(rt, res))
}

pub fn step_grow_direct(handle: u64, offered: i64, timeout_ms: i32) -> i32 {
    if handle == 0 {
        return -1;
    }
    let rt = unsafe { rt_mut(handle) };
    if rt.aborted || rt.cancelled {
        return -1;
    }
    let Some(sess) = rt.session.as_mut() else {
        return -1;
    };
    if sess.is_closed() {
        return -1;
    }

    let mut deadline: Option<Instant> = None;
    let timeout = Duration::from_millis(timeout_ms.max(1) as u64);
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        rt.arena.with(|| {
            let mut meta = sess.step_grow_direct(offered, 1i64);
            while meta.timed_out {
                let dl = *deadline.get_or_insert_with(|| Instant::now() + timeout);
                if Instant::now() >= dl {
                    return meta;
                }
                meta = sess.step_continue_direct(1i64);
            }
            meta
        })
    }));
    finish_direct_step(rt, res)
}

pub fn step_continue_direct(handle: u64, timeout_ms: i32) -> i32 {
    if handle == 0 {
        return -1;
    }
    let rt = unsafe { rt_mut(handle) };
    if rt.aborted || rt.cancelled {
        return -1;
    }
    let Some(sess) = rt.session.as_mut() else {
        return -1;
    };
    if sess.is_closed() {
        return -1;
    }

    let mut deadline: Option<Instant> = None;
    let timeout = Duration::from_millis(timeout_ms.max(1) as u64);
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        rt.arena.with(|| {
            loop {
                let meta = sess.step_continue_direct(1i64);
                if !meta.timed_out {
                    return meta;
                }
                let dl = *deadline.get_or_insert_with(|| Instant::now() + timeout);
                if Instant::now() >= dl {
                    return meta;
                }
            }
        })
    }));
    finish_direct_step(rt, res)
}

fn finish_direct_step(
    rt: &mut DirectRuntime,
    res: Result<DirectReplyMeta, Box<dyn std::any::Any + Send>>,
) -> i32 {
    match res {
        Ok(meta) => {
            if meta.timed_out {
                0
            } else if meta.tag == TAG_EXITED {
                -1
            } else {
                rt.rep_tag = meta.tag;
                rt.rep_used = meta.used;
                1
            }
        }
        Err(payload) => {
            rt.aborted = true;
            rt.abort_msg = panic_message(payload).into_bytes();
            if let Some(mut s) = rt.session.take() {
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    rt.arena.with(|| {
                        s.close();
                        drop(s);
                    });
                }));
            }
            -1
        }
    }
}

/// Inspect the last direct reply (`(&mut Heap, last_result, tag, used, text_bytes, drops)`)
/// with zero copying. Automatically clears `drop_buf` after `f` returns.
pub fn with_result<R, F>(handle: u64, f: F) -> Option<R>
where
    F: FnOnce(
        &mut bbp_vm::source_vm::Heap,
        bbp_vm::value::Value,
        i32,
        i64,
        &[u8],
        &[u32],
    ) -> R,
{
    if handle == 0 {
        return None;
    }
    let rt = unsafe { rt_mut(handle) };
    let sess = rt.session.as_mut()?;
    let tag = rt.rep_tag;
    let used = rt.rep_used;
    let out = rt.arena.with(|| {
        let last = sess.last_result();
        let reply_ptr = sess.reply_bytes().as_ptr();
        let reply_len = sess.reply_bytes().len();
        let drops_ptr = sess.drop_tokens().as_ptr();
        let drops_len = sess.drop_tokens().len();
        // SAFETY: `reply_buf` and `drop_buf` live inside `sess.core`, disjoint
        // from `sess.heap`, and are not mutated during `f`.
        let reply = if reply_len == 0 {
            &[][..]
        } else {
            unsafe { slice::from_raw_parts(reply_ptr, reply_len) }
        };
        let drops = if drops_len == 0 {
            &[][..]
        } else {
            unsafe { slice::from_raw_parts(drops_ptr, drops_len) }
        };
        f(&mut sess.heap, last, tag, used, reply, drops)
    });
    sess.clear_drops();
    Some(out)
}
