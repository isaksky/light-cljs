//! Executable W^X page mapping and invocation hooks for BBP's ARM64/x86_64
//! `numeric_loop`, `jit_calls`, and `jit_fragments` JIT engines.
//!
//! Mirrors `src/goose/jit.h` lines 1-70: each published page is mapped `RW`,
//! written once, flipped to `RX` via `mprotect`, icache-flushed, and never
//! writable again.

#[cfg(unix)]
mod sys {
    use std::ffi::c_void;
    use std::ptr;

    const PROT_READ: i32 = 1;
    const PROT_WRITE: i32 = 2;
    const PROT_EXEC: i32 = 4;
    const MAP_PRIVATE: i32 = 2;
    #[cfg(target_os = "macos")]
    const MAP_ANON: i32 = 0x1000;
    #[cfg(target_os = "macos")]
    const MAP_JIT: i32 = 0x0800;
    #[cfg(target_os = "linux")]
    const MAP_ANON: i32 = 0x20;
    const MAP_FAILED: *mut c_void = !0usize as *mut c_void;

    #[cfg(target_os = "macos")]
    const SC_PAGESIZE: i32 = 29;
    #[cfg(target_os = "linux")]
    const SC_PAGESIZE: i32 = 30;

    unsafe extern "C" {
        fn sysconf(name: i32) -> isize;
        fn mmap(
            addr: *mut c_void,
            len: usize,
            prot: i32,
            flags: i32,
            fd: i32,
            offset: isize,
        ) -> *mut c_void;
        fn mprotect(addr: *mut c_void, len: usize, prot: i32) -> i32;
        fn munmap(addr: *mut c_void, len: usize) -> i32;
        #[cfg(target_os = "macos")]
        fn sys_icache_invalidate(start: *mut c_void, len: usize);
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        fn pthread_jit_write_protect_np(enabled: i32);
        #[cfg(target_os = "macos")]
        fn pthread_self() -> *mut c_void;
        #[cfg(target_os = "macos")]
        fn pthread_get_stackaddr_np(t: *mut c_void) -> *mut c_void;
        #[cfg(target_os = "macos")]
        fn pthread_get_stacksize_np(t: *mut c_void) -> usize;
    }

    pub fn alloc_chunk(size: i64) -> u64 {
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        {
            if size <= 0 {
                return 0;
            }
            let p = unsafe {
                mmap(
                    ptr::null_mut(),
                    size as usize,
                    PROT_READ | PROT_WRITE | PROT_EXEC,
                    MAP_PRIVATE | MAP_ANON | MAP_JIT,
                    -1,
                    0,
                )
            };
            if p == MAP_FAILED || p.is_null() {
                return 0;
            }
            p as usize as u64
        }
        #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
        {
            let _ = size;
            0
        }
    }

    pub fn write_chunk(chunk: u64, offset: i64, bytes: *const u8, size: i64) -> bool {
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        {
            if chunk == 0 || offset < 0 || bytes.is_null() || size <= 0 {
                return false;
            }
            let dst = (chunk as usize + offset as usize) as *mut u8;
            unsafe {
                pthread_jit_write_protect_np(0);
                ptr::copy_nonoverlapping(bytes, dst, size as usize);
                pthread_jit_write_protect_np(1);
                sys_icache_invalidate(dst as *mut c_void, size as usize);
            }
            true
        }
        #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
        {
            let _ = (chunk, offset, bytes, size);
            false
        }
    }

    pub fn thread_stack_limit() -> u64 {
        #[cfg(target_os = "macos")]
        {
            let t = unsafe { pthread_self() };
            let top = unsafe { pthread_get_stackaddr_np(t) } as usize;
            let size = unsafe { pthread_get_stacksize_np(t) };
            let bottom = top.saturating_sub(size);
            // Leave 256 KiB headroom below the JIT limit for Rust extern "C" calls.
            (bottom.saturating_add(262_144)) as u64
        }
        #[cfg(not(target_os = "macos"))]
        {
            // Conservative fallback: 1 MiB below current sp.
            current_sp().saturating_sub(1 << 20)
        }
    }

    pub fn current_sp() -> u64 {
        #[cfg(all(target_arch = "aarch64", target_endian = "little"))]
        {
            let sp: u64;
            unsafe {
                std::arch::asm!("mov {}, sp", out(reg) sp, options(nomem, nostack, preserves_flags));
            }
            sp
        }
        #[cfg(not(all(target_arch = "aarch64", target_endian = "little")))]
        {
            let x = 0u64;
            (&x as *const u64) as usize as u64
        }
    }

    pub fn page_size() -> i64 {
        #[cfg(any(
            all(target_arch = "aarch64", target_endian = "little"),
            target_arch = "x86_64"
        ))]
        {
            unsafe { sysconf(SC_PAGESIZE) as i64 }
        }
        #[cfg(not(any(
            all(target_arch = "aarch64", target_endian = "little"),
            target_arch = "x86_64"
        )))]
        {
            0
        }
    }

    pub fn publish(bytes: *const u8, size: i64, page_size: i64) -> u64 {
        if bytes.is_null() || size <= 0 || page_size <= 0 || size > page_size {
            return 0;
        }
        let ps = page_size as usize;
        let sz = size as usize;
        let page = unsafe {
            mmap(
                ptr::null_mut(),
                ps,
                PROT_READ | PROT_WRITE,
                MAP_PRIVATE | MAP_ANON,
                -1,
                0,
            )
        };
        if page == MAP_FAILED || page.is_null() {
            return 0;
        }
        unsafe {
            ptr::copy_nonoverlapping(bytes, page as *mut u8, sz);
            if mprotect(page, ps, PROT_READ | PROT_EXEC) != 0 {
                let _ = munmap(page, ps);
                return 0;
            }
            #[cfg(target_os = "macos")]
            sys_icache_invalidate(page, sz);
            #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
            {
                // Clean data cache to PoU and invalidate icache for Linux ARM64.
                let start = page as usize;
                let end = start + sz;
                let mut p = start & !63;
                while p < end {
                    std::arch::asm!("dc cvau, {}", in(reg) p, options(nostack, preserves_flags));
                    p += 64;
                }
                std::arch::asm!("dsb ish", options(nostack, preserves_flags));
                let mut p = start & !63;
                while p < end {
                    std::arch::asm!("ic ivau, {}", in(reg) p, options(nostack, preserves_flags));
                    p += 64;
                }
                std::arch::asm!("dsb ish", "isb", options(nostack, preserves_flags));
            }
        }
        page as usize as u64
    }

    pub fn drop_page(address: u64, page_size: i64) {
        if address != 0 && page_size > 0 {
            unsafe {
                let _ = munmap(address as usize as *mut c_void, page_size as usize);
            }
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_jit_page_size() -> i64 {
    #[cfg(unix)]
    {
        sys::page_size()
    }
    #[cfg(not(unix))]
    {
        0
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_jit_arm64() -> bool {
    cfg!(all(target_arch = "aarch64", target_endian = "little"))
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_jit_publish(bytes: *const u8, count: i64, capacity: i64) -> u64 {
    #[cfg(unix)]
    {
        sys::publish(bytes, count, capacity)
    }
    #[cfg(not(unix))]
    {
        let _ = (bytes, count, capacity);
        0
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_jit_drop(address: u64, capacity: i64) {
    #[cfg(unix)]
    sys::drop_page(address, capacity);
    #[cfg(not(unix))]
    let _ = (address, capacity);
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_jit_enter(address: u64, data: *mut f64, limit: i64) -> i64 {
    let f: extern "C" fn(*mut f64, i64) -> i64 =
        unsafe { std::mem::transmute(address as usize) };
    f(data, limit)
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_jit_call(
    address: u64,
    bank: *mut u64,
    nodes: *const u8,
    values: *const u8,
    constants: *const u8,
    node_count: i64,
    value_count: i64,
) -> i64 {
    let f: extern "C" fn(*mut u64, *const u8, *const u8, *const u8, i64, i64) -> i64 =
        unsafe { std::mem::transmute(address as usize) };
    f(bank, nodes, values, constants, node_count, value_count)
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_jit_fragment(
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
) -> i64 {
    let f: extern "C" fn(
        *mut u64,
        *const u8,
        *const u8,
        *const u8,
        i64,
        i64,
        *mut u64,
        *mut u64,
        *const u8,
        i64,
    ) -> i64 = unsafe { std::mem::transmute(address as usize) };
    f(
        bank,
        nodes,
        values,
        constants,
        node_count,
        value_count,
        locals,
        operands,
        properties,
        property_count,
    )
}

// ---- Whole-function Direct extern "C" ARM64 Method JIT hooks --------------

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_jit_alloc_chunk(size: i64) -> u64 {
    #[cfg(unix)]
    {
        sys::alloc_chunk(size)
    }
    #[cfg(not(unix))]
    {
        let _ = size;
        0
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_jit_write_chunk(
    chunk: u64,
    offset: i64,
    bytes: *const u8,
    size: i64,
) -> bool {
    #[cfg(unix)]
    {
        sys::write_chunk(chunk, offset, bytes, size)
    }
    #[cfg(not(unix))]
    {
        let _ = (chunk, offset, bytes, size);
        false
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_jit_stack_limit() -> u64 {
    #[cfg(unix)]
    {
        sys::thread_stack_limit()
    }
    #[cfg(not(unix))]
    {
        0
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_jit_current_sp() -> u64 {
    #[cfg(unix)]
    {
        sys::current_sp()
    }
    #[cfg(not(unix))]
    {
        0
    }
}

#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
mod arm64_method {
    macro_rules! define_method_trampolines {
        ($p:literal) => {
            // Direct native-stack ARM64 Method JIT trampolines (zero coroutine stack, zero SP swap!).
            // MethodCtx offsets:
            //   0: host_sp         32: nodes_base       120: direct_yield_fn (values_stk slot)
            //   8: jit_sp          40: values_base      224: steps_left
            //  16: jit_fp          48: constants_base   272: yield_op
            //  24: entry_code      56: ic_base          280..336: arg0..arg7
            //                                           344: ret_val
            std::arch::global_asm!(
                ".text",
                ".p2align 4",
                concat!(".globl ", $p, "bbp_jit_method_start_asm"),
                concat!($p, "bbp_jit_method_start_asm:"),
                "  sub  sp, sp, #96",
                "  stp  x19, x20, [sp, #0]",
                "  stp  x21, x22, [sp, #16]",
                "  stp  x23, x24, [sp, #32]",
                "  stp  x25, x26, [sp, #48]",
                "  stp  x27, x28, [sp, #64]",
                "  stp  x29, x30, [sp, #80]",
                "  mov  x19, x0",
                "  mov  x9,  sp",
                "  str  x9,  [x19, #0]",
                "  ldp  x20, x21, [x19, #32]",
                "  ldp  x22, x23, [x19, #48]",
                "  movz x27, #0xfff0, lsl #48",
                "  movk x27, #0x0001, lsl #32",
                "  ldr  x28, [x19, #224]",
                "  mov  x24, #0",
                "  mov  x25, #0",
                "  mov  x26, #0",
                "  mov  x29, #0",
                "  ldp  x0,  x1,  [x19, #280]",
                "  ldp  x2,  x3,  [x19, #296]",
                "  ldp  x4,  x5,  [x19, #312]",
                "  ldp  x6,  x7,  [x19, #328]",
                "  ldr  x16, [x19, #24]",
                "  blr  x16",
                "  str  x0,  [x19, #344]",
                "  str  x28, [x19, #224]",
                "  str  xzr, [x19, #272]",
                "  mov  x0,  #0",
                "  ldp  x19, x20, [sp, #0]",
                "  ldp  x21, x22, [sp, #16]",
                "  ldp  x23, x24, [sp, #32]",
                "  ldp  x25, x26, [sp, #48]",
                "  ldp  x27, x28, [sp, #64]",
                "  ldp  x29, x30, [sp, #80]",
                "  add  sp, sp, #96",
                "  ret",

                ".p2align 4",
                concat!(".globl ", $p, "bbp_jit_method_direct_yield_asm"),
                concat!($p, "bbp_jit_method_direct_yield_asm:"),
                "  stp  x29, x30, [sp, #-16]!",
                "  mov  x9,  sp",
                "  str  x9,  [x19, #8]",
                "  str  x29, [x19, #16]",
                "  str  x28, [x19, #224]",
                "  mov  x1,  x19",
                "  ldr  x16, [x19, #120]",
                "  blr  x16",
                "  cbnz x0,  1f",
                "  ldp  x20, x21, [x19, #32]",
                "  ldp  x22, x23, [x19, #48]",
                "  ldr  x28, [x19, #224]",
                "  ldr  x0,  [x19, #344]",
                "  ldp  x29, x30, [sp], #16",
                "  ret",
                "1:",
                "  ldr  x9,  [x19, #0]",
                "  mov  sp,  x9",
                "  ldp  x19, x20, [sp, #0]",
                "  ldp  x21, x22, [sp, #16]",
                "  ldp  x23, x24, [sp, #32]",
                "  ldp  x25, x26, [sp, #48]",
                "  ldp  x27, x28, [sp, #64]",
                "  ldp  x29, x30, [sp, #80]",
                "  add  sp, sp, #96",
                "  ret",
            );
        };
    }

    #[cfg(target_os = "macos")]
    define_method_trampolines!("_");
    #[cfg(not(target_os = "macos"))]
    define_method_trampolines!("");

    unsafe extern "C" {
        pub fn bbp_jit_method_start_asm(ctx: *mut u64) -> i64;
        pub fn bbp_jit_method_direct_yield_asm();
    }
}

#[unsafe(no_mangle)]
/// # Safety
/// The context must be a live MethodCtx with valid entry code and callbacks.
pub unsafe extern "C" fn bbp_rt_jit_method_start(ctx: *mut u64) -> i64 {
    #[cfg(all(target_arch = "aarch64", target_endian = "little"))]
    {
        unsafe { arm64_method::bbp_jit_method_start_asm(ctx) }
    }
    #[cfg(not(all(target_arch = "aarch64", target_endian = "little")))]
    {
        let _ = ctx;
        -1
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_jit_method_yield_addr() -> u64 {
    #[cfg(all(target_arch = "aarch64", target_endian = "little"))]
    {
        arm64_method::bbp_jit_method_direct_yield_asm as *const () as usize as u64
    }
    #[cfg(not(all(target_arch = "aarch64", target_endian = "little")))]
    {
        0
    }
}

// ---- Process-shared Arc<SharedMethodJit> across all workers --------------
// Shares immutable ARM64 stubs and compiled service-function MAP_JIT chunks
// across all worker threads, while each worker keeps its own private MethodIC
// table (indexed by the shared monotonic IC IDs 0..SHARED_IC_MAX).

mod shared_method {
    use std::sync::atomic::{AtomicI64, AtomicU64, AtomicUsize, Ordering};
    use std::sync::{Arc, Condvar, Mutex, OnceLock};

    pub const SHARED_FN_MAX: usize = 16_384;
    pub const SHARED_IC_MAX: i64 = 28_672;
    const SHARED_CODE_BUDGET: i64 = 8 * 1024 * 1024;

    struct CompileLock {
        mu: Mutex<bool>,
        cv: Condvar,
    }

    impl CompileLock {
        fn new() -> Self {
            Self {
                mu: Mutex::new(false),
                cv: Condvar::new(),
            }
        }
        fn acquire(&self) {
            let mut busy = self.mu.lock().unwrap();
            while *busy {
                busy = self.cv.wait(busy).unwrap();
            }
            *busy = true;
        }
        fn release(&self) {
            let mut busy = self.mu.lock().unwrap();
            *busy = false;
            self.cv.notify_one();
        }
    }

    struct SharedChunks {
        stubs_offsets: [i64; 15],
        chunks: Vec<(u64, i64, i64)>, // (addr, used, size)
        total_bytes: i64,
        ic_cursor: i64,
    }

    pub struct SharedMethodJit {
        sig: AtomicU64,
        base_fns: AtomicUsize,
        stubs_addr: AtomicU64,
        ic_watermark: AtomicI64,
        fn_ptrs: Box<[AtomicU64]>,
        osr_ptrs: Box<[AtomicU64]>,
        compile_lock: CompileLock,
        state: Mutex<SharedChunks>,
    }

    fn enabled() -> bool {
        static ENABLED: OnceLock<bool> = OnceLock::new();
        *ENABLED.get_or_init(|| {
            !matches!(
                std::env::var("BBP_SHARED_JIT").as_deref(),
                Ok("off" | "0" | "false")
            )
        })
    }

    fn global() -> &'static Arc<SharedMethodJit> {
        static GLOBAL: OnceLock<Arc<SharedMethodJit>> = OnceLock::new();
        GLOBAL.get_or_init(|| {
            let mut fns = Vec::with_capacity(SHARED_FN_MAX);
            let mut osrs = Vec::with_capacity(SHARED_FN_MAX);
            for _ in 0..SHARED_FN_MAX {
                fns.push(AtomicU64::new(0));
                osrs.push(AtomicU64::new(0));
            }
            Arc::new(SharedMethodJit {
                sig: AtomicU64::new(0),
                base_fns: AtomicUsize::new(0),
                stubs_addr: AtomicU64::new(0),
                ic_watermark: AtomicI64::new(0),
                fn_ptrs: fns.into_boxed_slice(),
                osr_ptrs: osrs.into_boxed_slice(),
                compile_lock: CompileLock::new(),
                state: Mutex::new(SharedChunks {
                    stubs_offsets: [0; 15],
                    chunks: Vec::new(),
                    total_bytes: 0,
                    ic_cursor: 0,
                }),
            })
        })
    }

    fn publish_into(st: &mut SharedChunks, bytes: *const u8, len: i64) -> u64 {
        if bytes.is_null() || len <= 0 {
            return 0;
        }
        let page_size = super::bbp_rt_jit_page_size().max(4096);
        if let Some((addr, used, size)) = st.chunks.last_mut() {
            let aligned = (*used + 15) & !15;
            if aligned + len <= *size
                && super::bbp_rt_jit_write_chunk(*addr, aligned, bytes, len) {
                    let out = *addr + aligned as u64;
                    *used = aligned + len;
                    st.total_bytes += len;
                    return out;
                }
        }
        let want = (65536i64).max(((len + page_size - 1) / page_size) * page_size);
        if st.total_bytes + want > SHARED_CODE_BUDGET {
            return 0;
        }
        let chunk = super::bbp_rt_jit_alloc_chunk(want);
        if chunk != 0 {
            if super::bbp_rt_jit_write_chunk(chunk, 0, bytes, len) {
                st.chunks.push((chunk, len, want));
                st.total_bytes += len;
                return chunk;
            }
            super::bbp_rt_jit_drop(chunk, want);
        }
        if len <= page_size && st.total_bytes + page_size <= SHARED_CODE_BUDGET {
            let pg = super::bbp_rt_jit_publish(bytes, len, page_size);
            if pg != 0 {
                st.total_bytes += page_size;
                return pg;
            }
        }
        0
    }

    pub fn init(sig: u64, base_fns: i64) -> bool {
        if !enabled() || sig == 0 || base_fns <= 0 {
            return false;
        }
        let g = global();
        let cur = g.sig.load(Ordering::Acquire);
        if cur == sig {
            return true;
        }
        if cur != 0 {
            return false;
        }
        let clamped = (base_fns as usize).min(SHARED_FN_MAX);
        match g
            .sig
            .compare_exchange(0, sig, Ordering::AcqRel, Ordering::Acquire)
        {
            Ok(_) => {
                g.base_fns.store(clamped, Ordering::Release);
                true
            }
            Err(existing) => existing == sig,
        }
    }

    pub fn stubs_get(out_offsets: *mut i64) -> u64 {
        let g = global();
        let addr = g.stubs_addr.load(Ordering::Acquire);
        if addr == 0 {
            return 0;
        }
        let st = g.state.lock().unwrap();
        if !out_offsets.is_null() {
            unsafe {
                std::ptr::copy_nonoverlapping(st.stubs_offsets.as_ptr(), out_offsets, 15);
            }
        }
        addr
    }

    pub fn stubs_publish(bytes: *const u8, len: i64, offsets: *const i64) -> u64 {
        let g = global();
        let mut st = g.state.lock().unwrap();
        let existing = g.stubs_addr.load(Ordering::Acquire);
        if existing != 0 {
            return existing;
        }
        let addr = publish_into(&mut st, bytes, len);
        if addr == 0 {
            return 0;
        }
        if !offsets.is_null() {
            unsafe {
                std::ptr::copy_nonoverlapping(offsets, st.stubs_offsets.as_mut_ptr(), 15);
            }
        }
        g.stubs_addr.store(addr, Ordering::Release);
        addr
    }

    pub fn fn_get(fid: i64, out_osr: *mut u64, out_ic_end: *mut i64) -> u64 {
        let g = global();
        let limit = g.base_fns.load(Ordering::Acquire);
        if fid < 0 || (fid as usize) >= limit {
            return 0;
        }
        let ptr = g.fn_ptrs[fid as usize].load(Ordering::Acquire);
        if ptr == 0 {
            return 0;
        }
        if !out_osr.is_null() {
            unsafe {
                *out_osr = g.osr_ptrs[fid as usize].load(Ordering::Relaxed);
            }
        }
        if !out_ic_end.is_null() {
            unsafe {
                *out_ic_end = g.ic_watermark.load(Ordering::Acquire);
            }
        }
        ptr
    }

    pub fn snapshot(fn_ptrs_out: *mut u64, osr_ptrs_out: *mut u64, len: i64) -> i64 {
        let g = global();
        let limit = g.base_fns.load(Ordering::Acquire).min(len.max(0) as usize);
        if limit == 0 || fn_ptrs_out.is_null() || osr_ptrs_out.is_null() {
            return 0;
        }
        let wm = g.ic_watermark.load(Ordering::Acquire);
        for i in 0..limit {
            let p = g.fn_ptrs[i].load(Ordering::Acquire);
            if p != 0 {
                unsafe {
                    *fn_ptrs_out.add(i) = p;
                    *osr_ptrs_out.add(i) = g.osr_ptrs[i].load(Ordering::Relaxed);
                }
            }
        }
        wm
    }

    pub fn compile_begin(
        fid: i64,
        out_existing: *mut u64,
        out_osr: *mut u64,
        out_ic_start: *mut i64,
        out_ic_limit: *mut i64,
    ) -> bool {
        let g = global();
        let limit = g.base_fns.load(Ordering::Acquire);
        if fid < 0 || (fid as usize) >= limit {
            unsafe {
                *out_existing = 0;
            }
            return false;
        }
        let cur = g.fn_ptrs[fid as usize].load(Ordering::Acquire);
        if cur != 0 {
            unsafe {
                *out_existing = cur;
                *out_osr = g.osr_ptrs[fid as usize].load(Ordering::Relaxed);
                *out_ic_start = g.ic_watermark.load(Ordering::Acquire);
            }
            return false;
        }
        g.compile_lock.acquire();
        let cur2 = g.fn_ptrs[fid as usize].load(Ordering::Acquire);
        if cur2 != 0 {
            unsafe {
                *out_existing = cur2;
                *out_osr = g.osr_ptrs[fid as usize].load(Ordering::Relaxed);
                *out_ic_start = g.ic_watermark.load(Ordering::Acquire);
            }
            g.compile_lock.release();
            return false;
        }
        let st = g.state.lock().unwrap();
        if st.ic_cursor >= SHARED_IC_MAX {
            drop(st);
            unsafe {
                *out_existing = 0;
            }
            g.compile_lock.release();
            return false;
        }
        unsafe {
            *out_existing = 0;
            *out_osr = 0;
            *out_ic_start = st.ic_cursor;
            *out_ic_limit = SHARED_IC_MAX;
        }
        true
    }

    pub fn compile_finish(
        fid: i64,
        bytes: *const u8,
        len: i64,
        osr_off: i64,
        next_ic: i64,
        rejected: bool,
    ) -> u64 {
        let g = global();
        let mut out_addr = 1u64;
        if !rejected && !bytes.is_null() && len > 0 {
            let mut st = g.state.lock().unwrap();
            let addr = publish_into(&mut st, bytes, len);
            if addr >= 4096 {
                let osr = if osr_off > 0 {
                    addr.wrapping_add(osr_off as u64)
                } else {
                    0
                };
                st.ic_cursor = next_ic.min(SHARED_IC_MAX);
                g.ic_watermark.store(st.ic_cursor, Ordering::Release);
                g.osr_ptrs[fid as usize].store(osr, Ordering::Relaxed);
                g.fn_ptrs[fid as usize].store(addr, Ordering::Release);
                out_addr = addr;
            } else {
                g.fn_ptrs[fid as usize].store(1, Ordering::Release);
            }
        } else if rejected {
            g.fn_ptrs[fid as usize].store(1, Ordering::Release);
        }
        g.compile_lock.release();
        out_addr
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_jit_shared_init(sig: u64, base_fns: i64) -> bool {
    shared_method::init(sig, base_fns)
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_jit_shared_stubs_get(out_offsets: *mut i64) -> u64 {
    shared_method::stubs_get(out_offsets)
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_jit_shared_stubs_publish(
    bytes: *const u8,
    len: i64,
    offsets: *const i64,
) -> u64 {
    shared_method::stubs_publish(bytes, len, offsets)
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_jit_shared_fn_get(
    fid: i64,
    out_osr: *mut u64,
    out_ic_end: *mut i64,
) -> u64 {
    shared_method::fn_get(fid, out_osr, out_ic_end)
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_jit_shared_snapshot(
    fn_ptrs: *mut u64,
    osr_ptrs: *mut u64,
    len: i64,
) -> i64 {
    shared_method::snapshot(fn_ptrs, osr_ptrs, len)
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_jit_shared_compile_begin(
    fid: i64,
    out_existing: *mut u64,
    out_osr: *mut u64,
    out_ic_start: *mut i64,
    out_ic_limit: *mut i64,
) -> bool {
    shared_method::compile_begin(fid, out_existing, out_osr, out_ic_start, out_ic_limit)
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_rt_jit_shared_compile_finish(
    fid: i64,
    bytes: *const u8,
    len: i64,
    osr_off: i64,
    next_ic: i64,
    rejected: bool,
) -> u64 {
    shared_method::compile_finish(fid, bytes, len, osr_off, next_ic, rejected)
}

#[cfg(all(test, target_arch = "aarch64", target_endian = "little"))]
mod tests {
    use super::*;

    #[test]
    fn stack_limit_below_current_sp() {
        let sp = bbp_rt_jit_current_sp();
        let lim = bbp_rt_jit_stack_limit();
        assert!(sp > lim + 65536, "sp={sp:#x} should be well above lim={lim:#x}");
    }

    #[test]
    #[cfg(unix)]
    fn publish_and_direct_yield() {
        // Emit a tiny ARM64 function that calls direct yield op=7 with arg0=41,
        // adds 1 to the returned value, and returns.
        //   stp x29, x30, [sp, #-16]!
        //   mov x29, sp
        //   movz x9, #41
        //   str x9, [x19, #280]       ; ctx.arg0 = 41
        //   movz x0, #7               ; op = 7
        //   ldr x16, [x19, #360]      ; ctx.yield_fn
        //   blr x16                   ; direct extern "C" call!
        //   add x0, x0, #1
        //   ldp x29, x30, [sp], #16
        //   ret
        let insns: [u32; 10] = [
            0xa9bf_7bfd, // stp x29, x30, [sp, #-16]!
            0x9100_03fd, // mov x29, sp
            0xd280_0529, // movz x9, #41
            0xf900_8e69, // str x9, [x19, #280]
            0xd280_00e0, // movz x0, #7
            0xf940_b670, // ldr x16, [x19, #360]
            0xd63f_0200, // blr x16
            0x9100_0400, // add x0, x0, #1
            0xa8c1_7bfd, // ldp x29, x30, [sp], #16
            0xd65f_03c0, // ret
        ];
        let mut bytes = [0u8; 40];
        for (i, w) in insns.iter().enumerate() {
            bytes[i * 4..(i + 1) * 4].copy_from_slice(&w.to_le_bytes());
        }
        // MAP_JIT chunks are macOS-only. Linux publishes a complete RX page.
        let capacity = bbp_rt_jit_page_size();
        #[cfg(target_os = "macos")]
        let chunk = {
            let chunk = bbp_rt_jit_alloc_chunk(capacity);
            assert_ne!(chunk, 0);
            assert!(bbp_rt_jit_write_chunk(chunk, 0, bytes.as_ptr(), bytes.len() as i64));
            chunk
        };
        #[cfg(not(target_os = "macos"))]
        let chunk = bbp_rt_jit_publish(bytes.as_ptr(), bytes.len() as i64, capacity);
        assert_ne!(chunk, 0);

        extern "C" fn mock_yield(op: i64, ctx: *mut u64) -> i64 {
            assert_eq!(op, 7);
            unsafe {
                let arg0 = *ctx.add(280 / 8);
                assert_eq!(arg0, 41);
                // Return arg0 * 2 in ctx.ret_val (offset 344)
                *ctx.add(344 / 8) = arg0 * 2;
            }
            0 // continue
        }

        let mut ctx = [0u64; 85];
        ctx[24 / 8] = chunk; // entry_code
        ctx[120 / 8] = mock_yield as *const () as usize as u64; // direct_yield_fn
        ctx[360 / 8] = bbp_rt_jit_method_yield_addr(); // yield_fn

        let rc = unsafe { bbp_rt_jit_method_start(ctx.as_mut_ptr()) };
        assert_eq!(rc, 0);
        assert_eq!(ctx[344 / 8], 83); // 41 * 2 + 1

        // Also test fast deopt abort unwind (returning 3 directly to bbp_rt_jit_method_start).
        extern "C" fn mock_deopt(op: i64, _ctx: *mut u64) -> i64 {
            assert_eq!(op, 7);
            3
        }
        ctx[120 / 8] = mock_deopt as *const () as usize as u64;
        let rc2 = unsafe { bbp_rt_jit_method_start(ctx.as_mut_ptr()) };
        assert_eq!(rc2, 3);

        bbp_rt_jit_drop(chunk, capacity);
    }
}
