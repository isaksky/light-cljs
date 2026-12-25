// Emitted from /Users/admin/src/goose/stdlib/os.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub static argv_text: bbp_rt::GlobalCell<bbp_rt::ArenaVec<u8>> = bbp_rt::GlobalCell::new(bbp_rt::ArenaVec::new());

pub fn args<'a>() -> bbp_rt::ArenaVec<&'a mut [u8]> {
    let mut ranges: bbp_rt::ArenaVec<(usize, usize)> = bbp_rt::ArenaVec::new();
    // The command-line entrypoint owns argv_text during argument decoding.
    let buf = unsafe { &mut *argv_text.as_ptr() };
    buf.clear();
    let n = arg_count();
    for i in 0i64..n {
        let start = buf.len();
        arg(i, buf);
        let end = buf.len();
        ranges.push((start, end));
    }
    let ptr = buf.as_mut_ptr();
    let mut out: bbp_rt::ArenaVec<&'a mut [u8]> = bbp_rt::ArenaVec::new();
    for &(start, end) in ranges.iter() {
        let s = unsafe { core::slice::from_raw_parts_mut(ptr.add(start), end - start) };
        out.push(s);
    }
    return out;
}

#[inline(always)]
pub fn arg_count() -> i64 { bbp_rt::externs::gs_os_arg_count() }

#[inline(always)]
pub fn arg(i: i64, out: &mut bbp_rt::ArenaVec<u8>) { bbp_rt::externs::gs_os_arg(i, out) }

#[inline(always)]
pub fn flush_stdout() { bbp_rt::externs::gs_os_flush_stdout() }

#[inline(always)]
pub fn read_file__cslice_u8_ref_vec_u8(path: &[u8], out: &mut bbp_rt::ArenaVec<u8>) -> bool { bbp_rt::externs::gs_os_read_file(path, out) }

#[inline(always)]
pub fn env(name: &[u8], out: &mut bbp_rt::ArenaVec<u8>) -> bool { bbp_rt::externs::gs_os_getenv(name, out) }

#[inline(always)]
pub fn write_stderr(s: &[u8]) { bbp_rt::externs::gs_os_write_stderr(s) }

#[inline(always)]
pub fn time_ns() -> i64 { bbp_rt::externs::gs_os_time_ns() }

#[inline(always)]
pub fn clock_ns() -> i64 { bbp_rt::externs::gs_os_clock_ns() }

#[inline(always)]
pub fn trim_memory() -> bool { bbp_rt::externs::gs_trim_memory() }

#[inline(always)]
pub fn read_file__cslice_u8_i64(path: &[u8], offset: i64, max: i64, out: &mut bbp_rt::ArenaVec<u8>) -> i64 { bbp_rt::externs::gs_os_read_file_range(path, offset, max, out) }

#[inline(always)]
pub fn write_file(path: &[u8], data: &[u8]) -> bool { bbp_rt::externs::gs_os_write_file(path, data) }

#[inline(always)]
pub fn write_file_atomic(path: &[u8], data: &[u8]) -> bool { bbp_rt::externs::gs_os_write_file_atomic(path, data) }

#[inline(always)]
pub fn append_file(path: &[u8], data: &[u8]) -> bool { bbp_rt::externs::gs_os_append_file(path, data) }

#[inline(always)]
pub fn file_exists(path: &[u8]) -> bool { bbp_rt::externs::gs_os_file_exists(path) }

#[inline(always)]
pub fn delete_file(path: &[u8]) -> bool { bbp_rt::externs::gs_os_remove_file(path) }

#[inline(always)]
pub fn rename_file(from: &[u8], to: &[u8]) -> bool { bbp_rt::externs::gs_os_rename_file(from, to) }

#[inline(always)]
pub fn make_dir(path: &[u8]) -> bool { bbp_rt::externs::gs_os_make_dir(path) }

#[inline(always)]
pub fn is_dir(path: &[u8]) -> bool { bbp_rt::externs::gs_os_is_dir(path) }

#[inline(always)]
pub fn delete_dir(path: &[u8]) -> bool { bbp_rt::externs::gs_os_remove_dir(path) }

#[inline(always)]
pub fn list_dir(path: &[u8], out: &mut bbp_rt::ArenaVec<u8>) -> bool { bbp_rt::externs::gs_os_list_dir(path, out) }

#[inline(always)]
pub fn read_line(out: &mut bbp_rt::ArenaVec<u8>) -> bool { bbp_rt::externs::gs_os_read_line(out) }

#[inline(always)]
pub fn read_stdin__ref_vec_u8(out: &mut bbp_rt::ArenaVec<u8>) { bbp_rt::externs::gs_os_read_stdin(out) }

#[inline(always)]
pub fn read_stdin__ref_vec_u8_i64(out: &mut bbp_rt::ArenaVec<u8>, max: i64) -> bool { bbp_rt::externs::gs_os_read_stdin_max(out, max) }

#[inline(always)]
pub fn write_stdout(s: &[u8]) { bbp_rt::externs::gs_os_write_stdout(s) }

#[inline(always)]
pub fn resource_dir(out: &mut bbp_rt::ArenaVec<u8>) -> bool { bbp_rt::externs::gs_os_resource_dir(out) }

#[inline(always)]
pub fn sleep_ms(ms: i64) { bbp_rt::externs::gs_os_sleep_ms(ms) }

#[inline(always)]
pub fn random_seed() -> u64 { bbp_rt::externs::gs_os_random_u64() }

#[inline(always)]
pub fn random_bytes(out: &mut [u8]) -> bool { bbp_rt::externs::gs_os_random_bytes(out) }

