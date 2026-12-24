//! Host OS hooks invoked by `#![no_std]` BBP modules (`print`, `exit`, `os::*`).

unsafe extern "C" {
    fn bbp_rt_write_stdout(ptr: *const u8, len: usize);
    fn bbp_rt_write_stderr(ptr: *const u8, len: usize);
    fn bbp_rt_flush_stdout();
    fn bbp_rt_exit(code: i32) -> !;
}

#[inline]
pub fn write_stdout(bytes: &[u8]) {
    unsafe { bbp_rt_write_stdout(bytes.as_ptr(), bytes.len()) }
}

#[inline]
pub fn write_stderr(bytes: &[u8]) {
    unsafe { bbp_rt_write_stderr(bytes.as_ptr(), bytes.len()) }
}

#[inline]
pub fn flush_stdout() {
    unsafe { bbp_rt_flush_stdout() }
}

#[inline]
pub fn exit(code: i64) -> ! {
    unsafe { bbp_rt_exit(code as i32) }
}
