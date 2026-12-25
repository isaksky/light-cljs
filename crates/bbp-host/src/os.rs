//! Host OS hooks implementing the `extern "C"` symbols imported by `#![no_std]` `bbp-rt`.

use bbp_rt::ArenaVec;
use std::io::{self, BufRead, Read, Write};
use std::slice;
use std::sync::OnceLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static START_INSTANT: OnceLock<Instant> = OnceLock::new();

#[unsafe(no_mangle)]
/// # Safety
/// Each input pointer must be readable for its supplied byte length.
pub unsafe extern "C-unwind" fn bbp_rt_abort(msg: *const u8, len: usize) -> ! {
    let bytes = unsafe { slice::from_raw_parts(msg, len) };
    let text = String::from_utf8_lossy(bytes);
    panic!("bbp_rt abort: {text}");
}

#[unsafe(no_mangle)]
/// # Safety
/// Each input pointer must be readable for its supplied byte length.
pub unsafe extern "C" fn bbp_rt_write_stdout(ptr: *const u8, len: usize) {
    let bytes = unsafe { slice::from_raw_parts(ptr, len) };
    let _ = io::stdout().write_all(bytes);
}

#[unsafe(no_mangle)]
/// # Safety
/// Each input pointer must be readable for its supplied byte length.
pub unsafe extern "C" fn bbp_rt_write_stderr(ptr: *const u8, len: usize) {
    let bytes = unsafe { slice::from_raw_parts(ptr, len) };
    let _ = io::stderr().write_all(bytes);
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_flush_stdout() {
    let _ = io::stdout().flush();
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_exit(code: i32) -> ! {
    std::process::exit(code)
}

#[unsafe(no_mangle)]
/// # Safety
/// Each input pointer must be readable for its supplied byte length.
pub unsafe extern "C" fn bbp_rt_os_read_file(
    path: *const u8,
    path_len: usize,
    out: &mut ArenaVec<u8>,
) -> bool {
    let bytes = unsafe { slice::from_raw_parts(path, path_len) };
    let Ok(p) = std::str::from_utf8(bytes) else {
        return false;
    };
    let Ok(data) = std::fs::read(p) else {
        return false;
    };
    out.append_slice(&data);
    true
}

#[unsafe(no_mangle)]
/// # Safety
/// Each input pointer must be readable for its supplied byte length.
pub unsafe extern "C" fn bbp_rt_os_write_file(
    path: *const u8,
    path_len: usize,
    data: *const u8,
    data_len: usize,
) -> bool {
    let pbytes = unsafe { slice::from_raw_parts(path, path_len) };
    let dbytes = unsafe { slice::from_raw_parts(data, data_len) };
    let Ok(p) = std::str::from_utf8(pbytes) else {
        return false;
    };
    std::fs::write(p, dbytes).is_ok()
}

#[unsafe(no_mangle)]
/// # Safety
/// Each input pointer must be readable for its supplied byte length.
pub unsafe extern "C" fn bbp_rt_os_read_file_range(
    path: *const u8,
    path_len: usize,
    offset: i64,
    max: i64,
    out: &mut ArenaVec<u8>,
) -> i64 {
    let bytes = unsafe { slice::from_raw_parts(path, path_len) };
    let Ok(p) = std::str::from_utf8(bytes) else {
        return -1;
    };
    let Ok(data) = std::fs::read(p) else {
        return -1;
    };
    let start = (offset.max(0) as usize).min(data.len());
    let end = if max < 0 {
        data.len()
    } else {
        start.saturating_add(max as usize).min(data.len())
    };
    out.append_slice(&data[start..end]);
    (end - start) as i64
}

#[unsafe(no_mangle)]
/// # Safety
/// Each input pointer must be readable for its supplied byte length.
pub unsafe extern "C" fn bbp_rt_os_append_file(
    path: *const u8,
    path_len: usize,
    data: *const u8,
    data_len: usize,
) -> bool {
    let pbytes = unsafe { slice::from_raw_parts(path, path_len) };
    let dbytes = unsafe { slice::from_raw_parts(data, data_len) };
    let Ok(p) = std::str::from_utf8(pbytes) else {
        return false;
    };
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(p)
        .and_then(|mut f| f.write_all(dbytes))
        .is_ok()
}

#[unsafe(no_mangle)]
/// # Safety
/// Each input pointer must be readable for its supplied byte length.
pub unsafe extern "C" fn bbp_rt_os_file_exists(path: *const u8, path_len: usize) -> bool {
    let bytes = unsafe { slice::from_raw_parts(path, path_len) };
    std::str::from_utf8(bytes)
        .map(|p| std::path::Path::new(p).is_file())
        .unwrap_or(false)
}

#[unsafe(no_mangle)]
/// # Safety
/// Each input pointer must be readable for its supplied byte length.
pub unsafe extern "C" fn bbp_rt_os_remove_file(path: *const u8, path_len: usize) -> bool {
    let bytes = unsafe { slice::from_raw_parts(path, path_len) };
    std::str::from_utf8(bytes)
        .map(|p| std::fs::remove_file(p).is_ok())
        .unwrap_or(false)
}

#[unsafe(no_mangle)]
/// # Safety
/// Each input pointer must be readable for its supplied byte length.
pub unsafe extern "C" fn bbp_rt_os_rename_file(
    from: *const u8,
    from_len: usize,
    to: *const u8,
    to_len: usize,
) -> bool {
    let fb = unsafe { slice::from_raw_parts(from, from_len) };
    let tb = unsafe { slice::from_raw_parts(to, to_len) };
    match (std::str::from_utf8(fb), std::str::from_utf8(tb)) {
        (Ok(f), Ok(t)) => std::fs::rename(f, t).is_ok(),
        _ => false,
    }
}

#[unsafe(no_mangle)]
/// # Safety
/// Each input pointer must be readable for its supplied byte length.
pub unsafe extern "C" fn bbp_rt_os_make_dir(path: *const u8, path_len: usize) -> bool {
    let bytes = unsafe { slice::from_raw_parts(path, path_len) };
    std::str::from_utf8(bytes)
        .map(|p| std::fs::create_dir_all(p).is_ok())
        .unwrap_or(false)
}

#[unsafe(no_mangle)]
/// # Safety
/// Each input pointer must be readable for its supplied byte length.
pub unsafe extern "C" fn bbp_rt_os_is_dir(path: *const u8, path_len: usize) -> bool {
    let bytes = unsafe { slice::from_raw_parts(path, path_len) };
    std::str::from_utf8(bytes)
        .map(|p| std::path::Path::new(p).is_dir())
        .unwrap_or(false)
}

#[unsafe(no_mangle)]
/// # Safety
/// Each input pointer must be readable for its supplied byte length.
pub unsafe extern "C" fn bbp_rt_os_remove_dir(path: *const u8, path_len: usize) -> bool {
    let bytes = unsafe { slice::from_raw_parts(path, path_len) };
    std::str::from_utf8(bytes)
        .map(|p| std::fs::remove_dir(p).is_ok())
        .unwrap_or(false)
}

#[unsafe(no_mangle)]
/// # Safety
/// Each input pointer must be readable for its supplied byte length.
pub unsafe extern "C" fn bbp_rt_os_list_dir(
    path: *const u8,
    path_len: usize,
    out: &mut ArenaVec<u8>,
) -> bool {
    let bytes = unsafe { slice::from_raw_parts(path, path_len) };
    let Ok(p) = std::str::from_utf8(bytes) else {
        return false;
    };
    let Ok(entries) = std::fs::read_dir(p) else {
        return false;
    };
    for e in entries.flatten() {
        if let Some(name) = e.file_name().to_str() {
            out.append_slice(name.as_bytes());
            out.push(b'\n');
        }
    }
    true
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_os_resource_dir(out: &mut ArenaVec<u8>) -> bool {
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent().and_then(|d| d.to_str())
    {
        out.append_slice(dir.as_bytes());
        return true;
    }
    false
}

#[unsafe(no_mangle)]
/// # Safety
/// The output buffer must be exclusively writable for its supplied length and any input buffer readable for its length.
pub unsafe extern "C" fn bbp_rt_os_random_bytes(out: *mut u8, out_len: usize) -> bool {
    let dst = unsafe { slice::from_raw_parts_mut(out, out_len) };
    let mut s = bbp_rt_os_random_u64();
    for b in dst.iter_mut() {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        *b = (s >> 56) as u8;
    }
    true
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_os_read_line(out: &mut ArenaVec<u8>) -> bool {
    let stdin = io::stdin();
    let mut line = Vec::new();
    match stdin.lock().read_until(b'\n', &mut line) {
        Ok(0) | Err(_) => false,
        Ok(_) => {
            if line.ends_with(b"\n") {
                line.pop();
                if line.ends_with(b"\r") {
                    line.pop();
                }
            }
            out.append_slice(&line);
            true
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_os_read_stdin(out: &mut ArenaVec<u8>) {
    let mut buf = Vec::new();
    if io::stdin().read_to_end(&mut buf).is_ok() {
        out.append_slice(&buf);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_os_read_stdin_max(out: &mut ArenaVec<u8>, max: i64) -> bool {
    if max <= 0 {
        return true;
    }
    let mut buf = vec![0u8; max as usize];
    let mut read = 0usize;
    let stdin = io::stdin();
    let mut lock = stdin.lock();
    while read < buf.len() {
        match lock.read(&mut buf[read..]) {
            Ok(0) => break,
            Ok(n) => read += n,
            Err(_) => return false,
        }
    }
    if read == 0 {
        return false;
    }
    out.append_slice(&buf[..read]);
    true
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_os_arg_count() -> i64 {
    std::env::args_os().len() as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_os_arg(i: i64, out: &mut ArenaVec<u8>) {
    if i < 0 {
        return;
    }
    if let Some(a) = std::env::args().nth(i as usize) {
        out.append_slice(a.as_bytes());
    }
}

#[unsafe(no_mangle)]
/// # Safety
/// Each input pointer must be readable for its supplied byte length.
pub unsafe extern "C" fn bbp_rt_os_getenv(
    name: *const u8,
    name_len: usize,
    out: &mut ArenaVec<u8>,
) -> bool {
    let bytes = unsafe { slice::from_raw_parts(name, name_len) };
    let Ok(k) = std::str::from_utf8(bytes) else {
        return false;
    };
    let Ok(v) = std::env::var(k) else {
        return false;
    };
    out.append_slice(v.as_bytes());
    true
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_os_time_ns() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as i64)
        .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_os_clock_ns() -> i64 {
    let start = START_INSTANT.get_or_init(Instant::now);
    start.elapsed().as_nanos() as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_os_sleep_ms(ms: i64) {
    if ms > 0 {
        std::thread::sleep(Duration::from_millis(ms as u64));
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_os_random_u64() -> u64 {
    let t = bbp_rt_os_time_ns() as u64;
    let c = bbp_rt_os_clock_ns() as u64;
    t.wrapping_mul(0x9e3779b97f4a7c15) ^ c.rotate_left(27)
}

/// Shortest round-trip decimal digits for positive finite `x` (matching `gs_f64_digits`).
/// Writes ASCII digits `'0'..'9'` into `out`, sets `*point` to decimal exponent + 1,
/// and returns digit count.
#[unsafe(no_mangle)]
/// # Safety
/// The output buffer must be exclusively writable for its supplied length and any input buffer readable for its length.
pub unsafe extern "C" fn bbp_rt_f64_digits(
    x: f64,
    out: *mut u8,
    out_len: usize,
    point: &mut i64,
) -> i64 {
    if !x.is_finite() || x == 0.0 || out_len == 0 {
        *point = 0;
        return 0;
    }
    // Rust's built-in Dragonbox/Ryū formatter produces shortest round-trip scientific notation.
    let s = format!("{:e}", x.abs());
    let (mant, exp_str) = match s.split_once('e') {
        Some(pair) => pair,
        None => return 0,
    };
    let exp: i64 = exp_str.parse().unwrap_or(0);
    let dst = unsafe { slice::from_raw_parts_mut(out, out_len) };
    let mut n = 0usize;
    for b in mant.bytes() {
        if b.is_ascii_digit() && n < out_len {
            dst[n] = b;
            n += 1;
        }
    }
    while n > 1 && dst[n - 1] == b'0' {
        n -= 1;
    }
    *point = exp + 1;
    n as i64
}
