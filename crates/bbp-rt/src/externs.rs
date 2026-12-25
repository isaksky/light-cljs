//! Extern functions referenced by Goose stdlib (`math`, `binary`, `std`, `os`,
//! `slice_pool_internal`) and BBP host shims.

use crate::arena::ArenaVec;

mod ffi {
    use super::ArenaVec;

    unsafe extern "C" {
        pub fn sqrt(x: f64) -> f64;
        pub fn sqrtf(x: f32) -> f32;
        pub fn sin(x: f64) -> f64;
        pub fn sinf(x: f32) -> f32;
        pub fn cos(x: f64) -> f64;
        pub fn cosf(x: f32) -> f32;
        pub fn tan(x: f64) -> f64;
        pub fn tanf(x: f32) -> f32;
        pub fn asin(x: f64) -> f64;
        pub fn asinf(x: f32) -> f32;
        pub fn acos(x: f64) -> f64;
        pub fn acosf(x: f32) -> f32;
        pub fn atan(x: f64) -> f64;
        pub fn atanf(x: f32) -> f32;
        pub fn atan2(y: f64, x: f64) -> f64;
        pub fn atan2f(y: f32, x: f32) -> f32;
        pub fn exp(x: f64) -> f64;
        pub fn expf(x: f32) -> f32;
        pub fn exp2(x: f64) -> f64;
        pub fn exp2f(x: f32) -> f32;
        pub fn expm1(x: f64) -> f64;
        pub fn expm1f(x: f32) -> f32;
        pub fn log(x: f64) -> f64;
        pub fn logf(x: f32) -> f32;
        pub fn log2(x: f64) -> f64;
        pub fn log2f(x: f32) -> f32;
        pub fn log10(x: f64) -> f64;
        pub fn log10f(x: f32) -> f32;
        pub fn log1p(x: f64) -> f64;
        pub fn log1pf(x: f32) -> f32;
        pub fn pow(x: f64, y: f64) -> f64;
        pub fn powf(x: f32, y: f32) -> f32;
        pub fn hypot(x: f64, y: f64) -> f64;
        pub fn hypotf(x: f32, y: f32) -> f32;
        pub fn cbrt(x: f64) -> f64;
        pub fn cbrtf(x: f32) -> f32;
        pub fn sinh(x: f64) -> f64;
        pub fn sinhf(x: f32) -> f32;
        pub fn cosh(x: f64) -> f64;
        pub fn coshf(x: f32) -> f32;
        pub fn tanh(x: f64) -> f64;
        pub fn tanhf(x: f32) -> f32;
        pub fn asinh(x: f64) -> f64;
        pub fn asinhf(x: f32) -> f32;
        pub fn acosh(x: f64) -> f64;
        pub fn acoshf(x: f32) -> f32;
        pub fn atanh(x: f64) -> f64;
        pub fn atanhf(x: f32) -> f32;
        pub fn floor(x: f64) -> f64;
        pub fn floorf(x: f32) -> f32;
        pub fn ceil(x: f64) -> f64;
        pub fn ceilf(x: f32) -> f32;
        pub fn round(x: f64) -> f64;
        pub fn roundf(x: f32) -> f32;
        pub fn trunc(x: f64) -> f64;
        pub fn truncf(x: f32) -> f32;
        pub fn copysign(x: f64, y: f64) -> f64;
        pub fn copysignf(x: f32, y: f32) -> f32;
        pub fn frexp(x: f64, exp: *mut i32) -> f64;
        pub fn ldexp(x: f64, exp: i32) -> f64;
        pub fn fmod(x: f64, y: f64) -> f64;
        pub fn fmodf(x: f32, y: f32) -> f32;
        pub fn fma(x: f64, y: f64, z: f64) -> f64;
        pub fn fmaf(x: f32, y: f32, z: f32) -> f32;

        // Host OS shims provided by bbp-host
        pub fn bbp_rt_os_read_file(
            path: *const u8,
            path_len: usize,
            out: &mut ArenaVec<u8>,
        ) -> bool;
        pub fn bbp_rt_os_read_file_range(
            path: *const u8,
            path_len: usize,
            offset: i64,
            max: i64,
            out: &mut ArenaVec<u8>,
        ) -> i64;
        pub fn bbp_rt_os_write_file(
            path: *const u8,
            path_len: usize,
            data: *const u8,
            data_len: usize,
        ) -> bool;
        pub fn bbp_rt_os_append_file(
            path: *const u8,
            path_len: usize,
            data: *const u8,
            data_len: usize,
        ) -> bool;
        pub fn bbp_rt_os_file_exists(path: *const u8, path_len: usize) -> bool;
        pub fn bbp_rt_os_remove_file(path: *const u8, path_len: usize) -> bool;
        pub fn bbp_rt_os_rename_file(
            from: *const u8,
            from_len: usize,
            to: *const u8,
            to_len: usize,
        ) -> bool;
        pub fn bbp_rt_os_make_dir(path: *const u8, path_len: usize) -> bool;
        pub fn bbp_rt_os_is_dir(path: *const u8, path_len: usize) -> bool;
        pub fn bbp_rt_os_remove_dir(path: *const u8, path_len: usize) -> bool;
        pub fn bbp_rt_os_list_dir(
            path: *const u8,
            path_len: usize,
            out: &mut ArenaVec<u8>,
        ) -> bool;
        pub fn bbp_rt_os_resource_dir(out: &mut ArenaVec<u8>) -> bool;
        pub fn bbp_rt_os_random_bytes(out: *mut u8, out_len: usize) -> bool;
        pub fn bbp_rt_os_read_line(out: &mut ArenaVec<u8>) -> bool;
        pub fn bbp_rt_os_read_stdin(out: &mut ArenaVec<u8>);
        pub fn bbp_rt_os_read_stdin_max(out: &mut ArenaVec<u8>, max: i64) -> bool;
        pub fn bbp_rt_os_arg_count() -> i64;
        pub fn bbp_rt_os_arg(i: i64, out: &mut ArenaVec<u8>);
        pub fn bbp_rt_os_getenv(
            name: *const u8,
            name_len: usize,
            out: &mut ArenaVec<u8>,
        ) -> bool;
        pub fn bbp_rt_os_time_ns() -> i64;
        pub fn bbp_rt_os_clock_ns() -> i64;
        pub fn bbp_rt_os_sleep_ms(ms: i64);
        pub fn bbp_rt_os_random_u64() -> u64;
        pub fn bbp_rt_os_trim_memory() -> bool;
        pub fn bbp_rt_f64_digits(x: f64, out: *mut u8, out_len: usize, point: &mut i64) -> i64;

        // In-process BBP session channel hooks provided by bbp-host
        pub fn bbp_rt_chan_param(handle: u64, which: i64) -> i64;
        pub fn bbp_rt_chan_send_rep(handle: u64, tag: i64, data: *const u8, data_len: usize, used: i64);
        pub fn bbp_rt_chan_image_len(handle: u64) -> i64;
        pub fn bbp_rt_chan_image_read(
            handle: u64,
            offset: i64,
            count: i64,
            out: &mut ArenaVec<u8>,
        ) -> bool;
        pub fn bbp_rt_chan_share_code_image(
            handle: u64,
            offset: i64,
            size: i64,
            out: &mut ArenaVec<u8>,
        ) -> bool;
        pub fn bbp_rt_share_code_image_slice(
            img_ptr: *const u8,
            img_len: usize,
            offset: i64,
            size: i64,
            out: &mut ArenaVec<u8>,
        ) -> bool;
        pub fn bbp_rt_chan_share_slice_u8(
            handle: u64,
            offset: i64,
            count: i64,
            out: &mut ArenaVec<u8>,
        ) -> bool;
        pub fn bbp_rt_chan_is_cancelled(handle: u64) -> bool;
        pub fn bbp_rt_chan_wait_req_len(handle: u64) -> i64;
        pub fn bbp_rt_chan_req_is_restore(handle: u64) -> bool;
        pub fn bbp_rt_chan_skip_req(handle: u64);
        pub fn bbp_rt_chan_take_req(handle: u64, out: &mut ArenaVec<u8>);
        pub fn bbp_rt_chan_push_drops(handle: u64, raw: *const u8, raw_len: usize);
        pub fn bbp_rt_chan_worker_exited(handle: u64, ok: bool, reason: *const u8, reason_len: usize);

        // Executable W^X JIT hooks provided by bbp-host
        pub fn bbp_rt_jit_page_size() -> i64;
        pub fn bbp_rt_jit_arm64() -> bool;
        pub fn bbp_rt_jit_publish(bytes: *const u8, count: i64, capacity: i64) -> u64;
        pub fn bbp_rt_jit_drop(address: u64, capacity: i64);
        pub fn bbp_rt_jit_alloc_chunk(size: i64) -> u64;
        pub fn bbp_rt_jit_write_chunk(
            chunk: u64,
            offset: i64,
            bytes: *const u8,
            size: i64,
        ) -> bool;
        pub fn bbp_rt_jit_stack_limit() -> u64;
        pub fn bbp_rt_jit_current_sp() -> u64;
        pub fn bbp_rt_jit_method_start(ctx: *mut u64) -> i64;
        pub fn bbp_rt_jit_method_yield_addr() -> u64;
        pub fn bbp_rt_jit_shared_init(sig: u64, base_fns: i64) -> bool;
        pub fn bbp_rt_jit_shared_stubs_get(out_offsets: *mut i64) -> u64;
        pub fn bbp_rt_jit_shared_stubs_publish(
            bytes: *const u8,
            len: i64,
            offsets: *const i64,
        ) -> u64;
        pub fn bbp_rt_jit_shared_fn_get(
            fid: i64,
            out_osr: *mut u64,
            out_ic_end: *mut i64,
        ) -> u64;
        pub fn bbp_rt_jit_shared_snapshot(
            fn_ptrs: *mut u64,
            osr_ptrs: *mut u64,
            len: i64,
        ) -> i64;
        pub fn bbp_rt_jit_shared_compile_begin(
            fid: i64,
            out_existing: *mut u64,
            out_osr: *mut u64,
            out_ic_start: *mut i64,
            out_ic_limit: *mut i64,
        ) -> bool;
        pub fn bbp_rt_jit_shared_compile_finish(
            fid: i64,
            bytes: *const u8,
            len: i64,
            osr_off: i64,
            next_ic: i64,
            rejected: bool,
        ) -> u64;
        pub fn bbp_rt_jit_enter(address: u64, data: *mut f64, limit: i64) -> i64;
        pub fn bbp_rt_jit_call(
            address: u64,
            bank: *mut u64,
            nodes: *const u8,
            values: *const u8,
            constants: *const u8,
            node_count: i64,
            value_count: i64,
        ) -> i64;
        pub fn bbp_rt_jit_fragment(
            address: u64,
            bank: *mut u64,
            nodes: *const u8,
            values: *const u8,
            constants: *const u8,
            node_count: i64,
            value_count: i64,
            locals: *mut u64,
            operands: *mut u64,
            properties: *const u8,
            property_count: i64,
        ) -> i64;
    }
}

// ---- Float bits (binary.goose) ------------------------------------------
#[inline(always)]
pub fn gs_f32_from_bits(bits: u32) -> f32 {
    f32::from_bits(bits)
}
#[inline(always)]
pub fn gs_f64_from_bits(bits: u64) -> f64 {
    f64::from_bits(bits)
}
#[inline(always)]
pub fn gs_f32_to_bits(v: f32) -> u32 {
    v.to_bits()
}
#[inline(always)]
pub fn gs_f64_to_bits(v: f64) -> u64 {
    v.to_bits()
}

// ---- Bit ops (std.goose) ------------------------------------------------
#[inline(always)]
pub fn fabsf(x: f32) -> f32 {
    x.abs()
}
#[inline(always)]
pub fn fabs(x: f64) -> f64 {
    x.abs()
}
#[inline(always)]
pub fn gs_popcount(x: u64) -> i64 {
    x.count_ones() as i64
}
#[inline(always)]
pub fn gs_clz(x: u64) -> i64 {
    x.leading_zeros() as i64
}
#[inline(always)]
pub fn gs_ctz(x: u64) -> i64 {
    x.trailing_zeros() as i64
}
#[inline(always)]
pub fn gs_mul_hi(a: u64, b: u64) -> u64 {
    (((a as u128) * (b as u128)) >> 64) as u64
}
#[inline(always)]
pub fn gs_mul_wide(a: u64, b: u64, lo: &mut u64) -> u64 {
    let p = (a as u128) * (b as u128);
    *lo = p as u64;
    (p >> 64) as u64
}
#[inline(always)]
pub fn gs_add_carry(a: u64, b: u64, c: u64, k: &mut u64) -> u64 {
    let s = (a as u128) + (b as u128) + (c as u128);
    *k = (s >> 64) as u64;
    s as u64
}
#[inline(always)]
pub fn gs_sub_borrow(a: u64, b: u64, c: u64, k: &mut u64) -> u64 {
    let (d1, b1) = a.overflowing_sub(b);
    let (d2, b2) = d1.overflowing_sub(c);
    *k = (b1 || b2) as u64;
    d2
}
#[inline(always)]
pub fn gs_rotl32(x: u32, n: i64) -> u32 {
    x.rotate_left((n & 31) as u32)
}
#[inline(always)]
pub fn gs_rotl64(x: u64, n: i64) -> u64 {
    x.rotate_left((n & 63) as u32)
}
#[inline(always)]
pub fn gs_rotr32(x: u32, n: i64) -> u32 {
    x.rotate_right((n & 31) as u32)
}
#[inline(always)]
pub fn gs_rotr64(x: u64, n: i64) -> u64 {
    x.rotate_right((n & 63) as u32)
}
#[inline(always)]
pub fn gs_byte_swap16(x: u16) -> u16 {
    x.swap_bytes()
}
#[inline(always)]
pub fn gs_byte_swap32(x: u32) -> u32 {
    x.swap_bytes()
}
#[inline(always)]
pub fn gs_byte_swap64(x: u64) -> u64 {
    x.swap_bytes()
}

// ---- Math wrappers (math.goose) -----------------------------------------
macro_rules! wrap_math1 {
    ($gs:ident, $c:ident, $t:ty) => {
        #[inline(always)]
        pub fn $gs(x: $t) -> $t {
            unsafe { ffi::$c(x) }
        }
    };
}
macro_rules! wrap_math2 {
    ($gs:ident, $c:ident, $t:ty) => {
        #[inline(always)]
        pub fn $gs(x: $t, y: $t) -> $t {
            unsafe { ffi::$c(x, y) }
        }
    };
}

wrap_math1!(gs_sqrt, sqrt, f64);
wrap_math1!(gs_sqrtf, sqrtf, f32);
wrap_math1!(gs_sin, sin, f64);
wrap_math1!(gs_sinf, sinf, f32);
wrap_math1!(gs_cos, cos, f64);
wrap_math1!(gs_cosf, cosf, f32);
wrap_math1!(gs_tan, tan, f64);
wrap_math1!(gs_tanf, tanf, f32);
wrap_math1!(gs_asin, asin, f64);
wrap_math1!(gs_asinf, asinf, f32);
wrap_math1!(gs_acos, acos, f64);
wrap_math1!(gs_acosf, acosf, f32);
wrap_math1!(gs_atan, atan, f64);
wrap_math1!(gs_atanf, atanf, f32);
wrap_math2!(gs_atan2, atan2, f64);
wrap_math2!(gs_atan2f, atan2f, f32);
wrap_math1!(gs_exp, exp, f64);
wrap_math1!(gs_expf, expf, f32);
wrap_math1!(gs_exp2, exp2, f64);
wrap_math1!(gs_exp2f, exp2f, f32);
wrap_math1!(gs_expm1, expm1, f64);
wrap_math1!(gs_expm1f, expm1f, f32);
wrap_math1!(gs_log, log, f64);
wrap_math1!(gs_logf, logf, f32);
wrap_math1!(gs_log2, log2, f64);
wrap_math1!(gs_log2f, log2f, f32);
wrap_math1!(gs_log10, log10, f64);
wrap_math1!(gs_log10f, log10f, f32);
wrap_math1!(gs_log1p, log1p, f64);
wrap_math1!(gs_log1pf, log1pf, f32);
wrap_math2!(gs_pow, pow, f64);
wrap_math2!(gs_powf, powf, f32);
wrap_math2!(gs_hypot, hypot, f64);
wrap_math2!(gs_hypotf, hypotf, f32);
wrap_math1!(gs_cbrt, cbrt, f64);
wrap_math1!(gs_cbrtf, cbrtf, f32);
wrap_math1!(gs_sinh, sinh, f64);
wrap_math1!(gs_sinhf, sinhf, f32);
wrap_math1!(gs_cosh, cosh, f64);
wrap_math1!(gs_coshf, coshf, f32);
wrap_math1!(gs_tanh, tanh, f64);
wrap_math1!(gs_tanhf, tanhf, f32);
wrap_math1!(gs_asinh, asinh, f64);
wrap_math1!(asinh, asinh, f64);
wrap_math1!(gs_asinhf, asinhf, f32);
wrap_math1!(gs_acosh, acosh, f64);
wrap_math1!(acosh, acosh, f64);
wrap_math1!(gs_acoshf, acoshf, f32);
wrap_math1!(gs_atanh, atanh, f64);
wrap_math1!(atanh, atanh, f64);
wrap_math1!(gs_atanhf, atanhf, f32);

wrap_math1!(floor, floor, f64);
wrap_math1!(floorf, floorf, f32);
wrap_math1!(ceil, ceil, f64);
wrap_math1!(ceilf, ceilf, f32);
wrap_math1!(round, round, f64);
wrap_math1!(roundf, roundf, f32);
wrap_math1!(trunc, trunc, f64);
wrap_math1!(truncf, truncf, f32);
wrap_math2!(copysign, copysign, f64);
wrap_math2!(copysignf, copysignf, f32);
wrap_math2!(fmod, fmod, f64);
wrap_math2!(fmodf, fmodf, f32);

#[inline(always)]
pub fn gs_mul_add(x: f64, y: f64, z: f64) -> f64 {
    unsafe { ffi::fma(x, y, z) }
}
#[inline(always)]
pub fn gs_mul_addf(x: f32, y: f32, z: f32) -> f32 {
    unsafe { ffi::fmaf(x, y, z) }
}

#[inline(always)]
pub fn frexp(x: f64, e: &mut i32) -> f64 {
    unsafe { ffi::frexp(x, e as *mut i32) }
}
#[inline(always)]
pub fn ldexp(x: f64, e: i32) -> f64 {
    unsafe { ffi::ldexp(x, e) }
}
#[inline(always)]
pub fn gs_f64_digits(x: f64, out: &mut [u8], point: &mut i64) -> i64 {
    crate::fmt::f64_digits(x, out, point)
}

// ---- OS wrappers (os.goose) ---------------------------------------------
#[inline(always)]
pub fn gs_trim_memory() -> bool {
    unsafe { ffi::bbp_rt_os_trim_memory() }
}
#[inline(always)]
pub fn gs_os_read_file(path: &[u8], out: &mut ArenaVec<u8>) -> bool {
    unsafe { ffi::bbp_rt_os_read_file(path.as_ptr(), path.len(), out) }
}
#[inline(always)]
pub fn gs_os_read_file_range(path: &[u8], offset: i64, max: i64, out: &mut ArenaVec<u8>) -> i64 {
    unsafe { ffi::bbp_rt_os_read_file_range(path.as_ptr(), path.len(), offset, max, out) }
}
#[inline(always)]
pub fn gs_os_write_file(path: &[u8], data: &[u8]) -> bool {
    unsafe { ffi::bbp_rt_os_write_file(path.as_ptr(), path.len(), data.as_ptr(), data.len()) }
}
#[inline(always)]
pub fn gs_os_write_file_atomic(path: &[u8], data: &[u8]) -> bool {
    gs_os_write_file(path, data)
}
#[inline(always)]
pub fn gs_os_append_file(path: &[u8], data: &[u8]) -> bool {
    unsafe { ffi::bbp_rt_os_append_file(path.as_ptr(), path.len(), data.as_ptr(), data.len()) }
}
#[inline(always)]
pub fn gs_os_file_exists(path: &[u8]) -> bool {
    unsafe { ffi::bbp_rt_os_file_exists(path.as_ptr(), path.len()) }
}
#[inline(always)]
pub fn gs_os_remove_file(path: &[u8]) -> bool {
    unsafe { ffi::bbp_rt_os_remove_file(path.as_ptr(), path.len()) }
}
#[inline(always)]
pub fn gs_os_rename_file(from: &[u8], to: &[u8]) -> bool {
    unsafe { ffi::bbp_rt_os_rename_file(from.as_ptr(), from.len(), to.as_ptr(), to.len()) }
}
#[inline(always)]
pub fn gs_os_make_dir(path: &[u8]) -> bool {
    unsafe { ffi::bbp_rt_os_make_dir(path.as_ptr(), path.len()) }
}
#[inline(always)]
pub fn gs_os_is_dir(path: &[u8]) -> bool {
    unsafe { ffi::bbp_rt_os_is_dir(path.as_ptr(), path.len()) }
}
#[inline(always)]
pub fn gs_os_remove_dir(path: &[u8]) -> bool {
    unsafe { ffi::bbp_rt_os_remove_dir(path.as_ptr(), path.len()) }
}
#[inline(always)]
pub fn gs_os_list_dir(path: &[u8], out: &mut ArenaVec<u8>) -> bool {
    unsafe { ffi::bbp_rt_os_list_dir(path.as_ptr(), path.len(), out) }
}
#[inline(always)]
pub fn gs_os_resource_dir(out: &mut ArenaVec<u8>) -> bool {
    unsafe { ffi::bbp_rt_os_resource_dir(out) }
}
#[inline(always)]
pub fn gs_os_random_bytes(out: &mut [u8]) -> bool {
    unsafe { ffi::bbp_rt_os_random_bytes(out.as_mut_ptr(), out.len()) }
}
#[inline(always)]
pub fn gs_os_read_line(out: &mut ArenaVec<u8>) -> bool {
    unsafe { ffi::bbp_rt_os_read_line(out) }
}
#[inline(always)]
pub fn gs_os_read_stdin(out: &mut ArenaVec<u8>) {
    unsafe { ffi::bbp_rt_os_read_stdin(out) }
}
#[inline(always)]
pub fn gs_os_read_stdin_max(out: &mut ArenaVec<u8>, max: i64) -> bool {
    unsafe { ffi::bbp_rt_os_read_stdin_max(out, max) }
}
#[inline(always)]
pub fn gs_os_write_stdout(s: &[u8]) {
    crate::os::write_stdout(s)
}
#[inline(always)]
pub fn gs_os_write_stderr(s: &[u8]) {
    crate::os::write_stderr(s)
}
#[inline(always)]
pub fn gs_os_flush_stdout() {
    crate::os::flush_stdout()
}
#[inline(always)]
pub fn gs_os_arg_count() -> i64 {
    unsafe { ffi::bbp_rt_os_arg_count() }
}
#[inline(always)]
pub fn gs_os_arg(i: i64, out: &mut ArenaVec<u8>) {
    unsafe { ffi::bbp_rt_os_arg(i, out) }
}
#[inline(always)]
pub fn gs_os_getenv(name: &[u8], out: &mut ArenaVec<u8>) -> bool {
    unsafe { ffi::bbp_rt_os_getenv(name.as_ptr(), name.len(), out) }
}
#[inline(always)]
pub fn gs_os_time_ns() -> i64 {
    unsafe { ffi::bbp_rt_os_time_ns() }
}
#[inline(always)]
pub fn gs_os_clock_ns() -> i64 {
    unsafe { ffi::bbp_rt_os_clock_ns() }
}
#[inline(always)]
pub fn gs_os_sleep_ms(ms: i64) {
    unsafe { ffi::bbp_rt_os_sleep_ms(ms) }
}
#[inline(always)]
pub fn gs_os_random_u64() -> u64 {
    unsafe { ffi::bbp_rt_os_random_u64() }
}
#[inline(always)]
pub fn exit(status: i32) -> ! {
    crate::os::exit(status as i64)
}

// ---- ByteSet search (std.goose) -----------------------------------------
#[inline]
pub fn gs_find_any<T>(s: &[u8], set: &T) -> i64 {
    // ByteSet layout in std.goose is `[u64; 4]` (256-bit bitmap).
    let bits: &[u64; 4] = unsafe { &*(set as *const T as *const [u64; 4]) };
    for (i, &b) in s.iter().enumerate() {
        if (bits[(b >> 6) as usize] & (1u64 << (b & 63))) != 0 {
            return i as i64;
        }
    }
    -1
}

#[inline]
pub fn gs_find_pair<T>(s: &[u8], a: &T, d: i64, b: &T) -> i64 {
    if d < 0 || s.len() <= d as usize {
        return -1;
    }
    let ba: &[u64; 4] = unsafe { &*(a as *const T as *const [u64; 4]) };
    let bb: &[u64; 4] = unsafe { &*(b as *const T as *const [u64; 4]) };
    let du = d as usize;
    for i in 0..(s.len() - du) {
        let c1 = s[i];
        let c2 = s[i + du];
        if ((ba[(c1 >> 6) as usize] & (1u64 << (c1 & 63))) != 0)
            && ((bb[(c2 >> 6) as usize] & (1u64 << (c2 & 63))) != 0)
        {
            return i as i64;
        }
    }
    -1
}

// ---- slice_pool_internal stubs (cell_owner multi-worker only) -----------
pub fn gs_slice_pool_place<N, T>(_nodes: &mut ArenaVec<N>, _tree: &mut T, _length: i64, _cnt: i64) -> i64 {
    crate::ops::goose_abort(b"slice_pool_place stub")
}
pub fn gs_slice_pool_free<N, T>(_nodes: &mut ArenaVec<N>, _tree: &mut T, _idx: i64, _cnt: i64) {
    crate::ops::goose_abort(b"slice_pool_free stub")
}
pub fn gs_slice_pool_regrow<N, T>(
    _nodes: &mut ArenaVec<N>,
    _tree: &mut T,
    _length: i64,
    _idx: i64,
    _old: i64,
    _new_len: i64,
) -> i64 {
    crate::ops::goose_abort(b"slice_pool_regrow stub")
}
pub fn gs_slice_pool_trim<N, T>(
    _nodes: &mut ArenaVec<N>,
    _tree: &mut T,
    _items: &mut [u8],
    _elem: i64,
) -> bool {
    false
}

// ---- Native JIT hooks (numeric_loop / jit_calls / jit_fragments) --------
#[inline(always)]
pub fn bbp_jit_page_size() -> i64 {
    unsafe { ffi::bbp_rt_jit_page_size() }
}
#[inline(always)]
pub fn bbp_jit_arm64() -> bool {
    unsafe { ffi::bbp_rt_jit_arm64() }
}
#[inline(always)]
pub fn bbp_jit_publish(bytes: &u8, count: i64, capacity: i64) -> u64 {
    unsafe { ffi::bbp_rt_jit_publish(bytes as *const u8, count, capacity) }
}
#[inline(always)]
pub fn bbp_jit_enter(address: u64, data: &mut f64, limit: i64) -> i64 {
    unsafe { ffi::bbp_rt_jit_enter(address, data as *mut f64, limit) }
}
#[inline(always)]
pub fn bbp_jit_drop(address: u64, capacity: i64) {
    unsafe { ffi::bbp_rt_jit_drop(address, capacity) }
}
#[inline(always)]
pub fn bbp_jit_stack_free(_base: u64, _size: i64) {}
#[inline(always)]
pub fn bbp_jit_stack_alloc(_size: i64, _page_size: i64) -> u64 { 0 }
#[inline(always)]
pub fn bbp_jit_alloc_chunk(size: i64) -> u64 {
    unsafe { ffi::bbp_rt_jit_alloc_chunk(size) }
}
#[inline(always)]
pub fn bbp_jit_write_chunk(chunk: u64, offset: i64, bytes: &u8, size: i64) -> bool {
    unsafe { ffi::bbp_rt_jit_write_chunk(chunk, offset, bytes as *const u8, size) }
}
#[inline(always)]
pub fn bbp_jit_ptr_u8(p: &u8) -> u64 { p as *const u8 as u64 }
#[inline(always)]
pub fn bbp_jit_ptr_u64(p: &u64) -> u64 { p as *const u64 as u64 }
#[inline(always)]
pub fn bbp_jit_read_u64(addr: u64, index: i64) -> u64 {
    unsafe { *((addr as *const u64).offset(index as isize)) }
}
#[inline(always)]
pub fn bbp_jit_bind_rref<T>(
    v: &mut ArenaVec<T>,
    _elem_size: i64,
    out_base: &mut u64,
    out_hdr: &mut u64,
    out_stk: &mut u64,
) -> bool {
    *out_base = v.as_ptr() as u64;
    *out_hdr = (v as *mut ArenaVec<T>) as u64;
    *out_stk = 0;
    v.cap() > 0
}
#[inline(always)]
pub fn bbp_jit_stack_limit() -> u64 {
    unsafe { ffi::bbp_rt_jit_stack_limit() }
}
#[inline(always)]
pub fn bbp_jit_current_sp() -> u64 {
    unsafe { ffi::bbp_rt_jit_current_sp() }
}
#[inline(always)]
pub fn bbp_jit_method_start(ctx: &mut u64) -> i64 {
    unsafe { ffi::bbp_rt_jit_method_start(ctx as *mut u64) }
}
#[inline(always)]
/// # Safety
/// ctx must point to a live MethodCtx with valid entry code and callbacks.
pub unsafe fn bbp_jit_method_start_ptr(ctx: *mut u64) -> i64 {
    unsafe { ffi::bbp_rt_jit_method_start(ctx) }
}
#[inline(always)]
pub fn bbp_jit_method_resume(_ctx: &mut u64) -> i64 { 0 }
#[inline(always)]
pub fn bbp_jit_method_yield_addr() -> u64 {
    unsafe { ffi::bbp_rt_jit_method_yield_addr() }
}
#[inline(always)]
pub fn bbp_jit_shared_init(sig: u64, base_fns: i64) -> bool {
    unsafe { ffi::bbp_rt_jit_shared_init(sig, base_fns) }
}
#[inline(always)]
pub fn bbp_jit_shared_stubs_get(out_offsets: &mut [i64; 15]) -> u64 {
    unsafe { ffi::bbp_rt_jit_shared_stubs_get(out_offsets.as_mut_ptr()) }
}
#[inline(always)]
pub fn bbp_jit_shared_stubs_publish(bytes: &[u8], offsets: &[i64; 15]) -> u64 {
    unsafe {
        ffi::bbp_rt_jit_shared_stubs_publish(bytes.as_ptr(), bytes.len() as i64, offsets.as_ptr())
    }
}
#[inline(always)]
pub fn bbp_jit_shared_fn_get(fid: i64, out_osr: &mut u64, out_ic_end: &mut i64) -> u64 {
    unsafe { ffi::bbp_rt_jit_shared_fn_get(fid, out_osr as *mut u64, out_ic_end as *mut i64) }
}
#[inline(always)]
pub fn bbp_jit_shared_snapshot(fn_ptrs: &mut [u64], osr_ptrs: &mut [u64]) -> i64 {
    let n = fn_ptrs.len().min(osr_ptrs.len()) as i64;
    unsafe { ffi::bbp_rt_jit_shared_snapshot(fn_ptrs.as_mut_ptr(), osr_ptrs.as_mut_ptr(), n) }
}
#[inline(always)]
pub fn bbp_jit_shared_compile_begin(
    fid: i64,
    out_existing: &mut u64,
    out_osr: &mut u64,
    out_ic_start: &mut i64,
    out_ic_limit: &mut i64,
) -> bool {
    unsafe {
        ffi::bbp_rt_jit_shared_compile_begin(
            fid,
            out_existing as *mut u64,
            out_osr as *mut u64,
            out_ic_start as *mut i64,
            out_ic_limit as *mut i64,
        )
    }
}
#[inline(always)]
pub fn bbp_jit_shared_compile_finish(
    fid: i64,
    bytes: &[u8],
    osr_off: i64,
    next_ic: i64,
    rejected: bool,
) -> u64 {
    let ptr = if bytes.is_empty() {
        core::ptr::null()
    } else {
        bytes.as_ptr()
    };
    unsafe {
        ffi::bbp_rt_jit_shared_compile_finish(
            fid,
            ptr,
            bytes.len() as i64,
            osr_off,
            next_ic,
            rejected,
        )
    }
}
#[inline(always)]
pub fn bbp_jit_call(
    addr: u64,
    bank: &mut u64,
    nodes: &u8,
    values: &u8,
    constants: &u8,
    node_count: i64,
    value_count: i64,
) -> i64 {
    unsafe {
        ffi::bbp_rt_jit_call(
            addr,
            bank as *mut u64,
            nodes as *const u8,
            values as *const u8,
            constants as *const u8,
            node_count,
            value_count,
        )
    }
}
#[inline(always)]
pub fn bbp_jit_fragment(
    addr: u64,
    bank: &mut u64,
    nodes: &u8,
    values: &u8,
    constants: &u8,
    node_count: i64,
    value_count: i64,
    locals: &mut u64,
    operands: &mut u64,
    properties: &u8,
    property_count: i64,
) -> i64 {
    unsafe {
        ffi::bbp_rt_jit_fragment(
            addr,
            bank as *mut u64,
            nodes as *const u8,
            values as *const u8,
            constants as *const u8,
            node_count,
            value_count,
            locals as *mut u64,
            operands as *mut u64,
            properties as *const u8,
            property_count,
        )
    }
}

// ---- In-process BBP session channel wrappers (application.goose) --------
#[inline(always)]
pub fn bbp_chan_param(handle: u64, which: i64) -> i64 {
    unsafe { ffi::bbp_rt_chan_param(handle, which) }
}
#[inline(always)]
pub fn bbp_chan_send_rep(handle: u64, tag: i64, data: &[u8], used: i64) {
    unsafe { ffi::bbp_rt_chan_send_rep(handle, tag, data.as_ptr(), data.len(), used) }
}
#[inline(always)]
pub fn bbp_chan_image_len(handle: u64) -> i64 {
    unsafe { ffi::bbp_rt_chan_image_len(handle) }
}
#[inline(always)]
pub fn bbp_chan_image_read(handle: u64, offset: i64, count: i64, out: &mut ArenaVec<u8>) -> bool {
    unsafe { ffi::bbp_rt_chan_image_read(handle, offset, count, out) }
}
#[inline(always)]
pub fn bbp_chan_share_code_image(handle: u64, offset: i64, size: i64, out: &mut ArenaVec<u8>) -> bool {
    unsafe { ffi::bbp_rt_chan_share_code_image(handle, offset, size, out) }
}
#[inline(always)]
pub fn bbp_share_code_image_slice(
    image: &[u8],
    offset: i64,
    size: i64,
    out: &mut ArenaVec<u8>,
) -> bool {
    unsafe { ffi::bbp_rt_share_code_image_slice(image.as_ptr(), image.len(), offset, size, out) }
}
#[inline(always)]
pub fn bbp_chan_share_slice_u8(handle: u64, offset: i64, count: i64, out: &mut ArenaVec<u8>) -> bool {
    unsafe { ffi::bbp_rt_chan_share_slice_u8(handle, offset, count, out) }
}
#[inline(always)]
pub fn bbp_chan_is_cancelled(handle: u64) -> bool {
    unsafe { ffi::bbp_rt_chan_is_cancelled(handle) }
}
#[inline(always)]
pub fn bbp_chan_wait_req_len(handle: u64) -> i64 {
    unsafe { ffi::bbp_rt_chan_wait_req_len(handle) }
}
#[inline(always)]
pub fn bbp_chan_req_is_restore(handle: u64) -> bool {
    unsafe { ffi::bbp_rt_chan_req_is_restore(handle) }
}
#[inline(always)]
pub fn bbp_chan_skip_req(handle: u64) {
    unsafe { ffi::bbp_rt_chan_skip_req(handle) }
}
#[inline(always)]
pub fn bbp_chan_take_req(handle: u64, out: &mut ArenaVec<u8>) {
    unsafe { ffi::bbp_rt_chan_take_req(handle, out) }
}
#[inline(always)]
pub fn bbp_chan_push_drops(handle: u64, raw: &[u8]) {
    unsafe { ffi::bbp_rt_chan_push_drops(handle, raw.as_ptr(), raw.len()) }
}
#[inline(always)]
pub fn bbp_chan_worker_exited(handle: u64, ok: bool, reason: &[u8]) {
    unsafe { ffi::bbp_rt_chan_worker_exited(handle, ok, reason.as_ptr(), reason.len()) }
}
