/* The session owns each mapping. Only the Goose compiler produces bytes.
   No executable page is writable, shared, patched, or part of a snapshot. */
#include <sys/mman.h>
#include <unistd.h>
#include <string.h>
#include <stdint.h>
#ifdef __APPLE__
#include <libkern/OSCacheControl.h>
#include <pthread.h>
#endif

static gs_i64 bbp_jit_page_size(void) {
#if (defined(__aarch64__) && !defined(__AARCH64EB__)) || defined(__x86_64__)
    return sysconf(_SC_PAGESIZE);
#else
    return 0;
#endif
}
static uint8_t bbp_jit_arm64(void) {
#ifdef __aarch64__
    return 1;
#else
    return 0;
#endif
}

static gs_u64 bbp_jit_publish(r_u8 bytes, gs_i64 size, gs_i64 page_size) {
    if (size <= 0 || size > page_size) return 0;
    void *page = mmap(NULL, page_size, PROT_READ | PROT_WRITE,
                      MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    if (page == MAP_FAILED) return 0;
    memcpy(page, bytes, size);
    if (mprotect(page, page_size, PROT_READ | PROT_EXEC) != 0) {
        munmap(page, page_size);
        return 0;
    }
#ifdef __APPLE__
    sys_icache_invalidate(page, size);
#else
    __builtin___clear_cache((char *)page, (char *)page + size);
#endif
    return (gs_u64)(uintptr_t)page;
}

static gs_i64 bbp_jit_enter(gs_u64 address, r_f64 data, gs_i64 limit) {
    typedef gs_i64 (*loop_fn)(r_f64, gs_i64);
    return ((loop_fn)(uintptr_t)address)(data, limit);
}
/* The generated leaf can write only its scratch bank. The byte views
   and their bounds live for this call and cannot be retained. */
static gs_i64 bbp_jit_call(gs_u64 address, r_u64 bank, r_u8 nodes, r_u8 values,
                           r_u8 constants, gs_i64 node_count, gs_i64 value_count) {
    typedef gs_i64 (*call_fn)(r_u64, const uint8_t *, const uint8_t *,
                              const uint8_t *, gs_i64, gs_i64);
    return ((call_fn)(uintptr_t)address)(bank, nodes, values, constants,
                                        node_count, value_count);
}
static void bbp_jit_drop(gs_u64 address, gs_i64 page_size) {
    munmap((void *)(uintptr_t)address, page_size);
}

/* Live frame pointers are valid only for this call. The generated leaf
   commits locals and operands after its last guard. */
static gs_i64 bbp_jit_fragment(gs_u64 address, r_u64 bank, r_u8 nodes, r_u8 values,
                               r_u8 constants, gs_i64 node_count, gs_i64 value_count,
                               r_u64 locals, r_u64 stack, r_u8 properties, gs_i64 property_count) {
    typedef gs_i64 (*fragment_fn)(r_u64, const uint8_t *, const uint8_t *,
                                  const uint8_t *, gs_i64, gs_i64, r_u64, r_u64,
                                  const uint8_t *, gs_i64);
    return ((fragment_fn)(uintptr_t)address)(bank, nodes, values, constants,
                                            node_count, value_count, locals, stack,
                                            properties, property_count);
}

/* ---- Whole-function ARM64 Method JIT support ---- */

/* W^X executable chunk allocation (MAP_JIT on Apple ARM64; 0 triggers RW->RX fallback). */
static gs_u64 bbp_jit_alloc_chunk(gs_i64 size) {
#if defined(__APPLE__) && defined(__aarch64__)
    if (size <= 0) return 0;
    void *p = mmap(NULL, (size_t)size, PROT_READ | PROT_WRITE | PROT_EXEC,
                   MAP_PRIVATE | MAP_ANONYMOUS | MAP_JIT, -1, 0);
    if (p == MAP_FAILED) return 0;
    return (gs_u64)(uintptr_t)p;
#else
    (void)size;
    return 0;
#endif
}

static uint8_t bbp_jit_write_chunk(gs_u64 chunk, gs_i64 offset, r_u8 bytes, gs_i64 size) {
#if defined(__APPLE__) && defined(__aarch64__)
    if (chunk == 0 || offset < 0 || size <= 0) return 0;
    uint8_t *dst = (uint8_t *)(uintptr_t)chunk + offset;
    pthread_jit_write_protect_np(0);
    memcpy(dst, bytes, (size_t)size);
    pthread_jit_write_protect_np(1);
    sys_icache_invalidate(dst, (size_t)size);
    return 1;
#else
    (void)chunk; (void)offset; (void)bytes; (void)size;
    return 0;
#endif
}

/* Dedicated JIT execution stack with a bottom guard page. */
static gs_u64 bbp_jit_stack_alloc(gs_i64 size, gs_i64 page_size) {
    if (size <= page_size * 2 || page_size <= 0) return 0;
    void *p = mmap(NULL, (size_t)size, PROT_READ | PROT_WRITE,
                   MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    if (p == MAP_FAILED) return 0;
    if (mprotect(p, (size_t)page_size, PROT_NONE) != 0) {
        munmap(p, (size_t)size);
        return 0;
    }
    return (gs_u64)(uintptr_t)p;
}

static void bbp_jit_stack_free(gs_u64 base, gs_i64 size) {
    if (base != 0 && size > 0) munmap((void *)(uintptr_t)base, (size_t)size);
}

/* Pointer extraction and bounded Goose stack binding for MethodCtx. */
static gs_u64 bbp_jit_ptr_u8(r_u8 p) { return (gs_u64)(uintptr_t)p; }
static gs_u64 bbp_jit_ptr_u64(r_u64 p) { return (gs_u64)(uintptr_t)p; }

static gs_u64 bbp_jit_read_u64(gs_u64 addr, gs_i64 index) {
    return ((const uint64_t *)(uintptr_t)addr)[index];
}

static uint8_t bbp_jit_bind_rref(gs_rref r, gs_i64 elem_size, r_u64 out_base, r_u64 out_hdr, r_u64 out_stk) {
    *out_base = (gs_u64)(uintptr_t)r.hdr->base;
    *out_hdr = (gs_u64)(uintptr_t)r.hdr;
    *out_stk = (gs_u64)(uintptr_t)r.stk;
    return (r.stk->top == r.hdr->base + r.hdr->len * elem_size) ? 1 : 0;
}

/* ARM64 stackful coroutine trampolines for MethodCtx (all fields 8-byte aligned):
   off   0: host_sp       off  32: nodes_base     off 224: steps_left
   off   8: jit_sp        off  40: values_base    off 272: yield_op
   off  16: jit_fp        off  48: constants_base off 280..336: arg0..arg7
   off  24: entry_code    off  56: ic_base        off 344: ret_val
   Save frame size on both stacks = 160 bytes:
   [sp+  0] x19, x20   [sp+ 16] x21, x22   [sp+ 32] x23, x24   [sp+ 48] x25, x26
   [sp+ 64] x27, x28   [sp+ 80] x29, x30   [sp+ 96] d8,  d9    [sp+112] d10, d11
   [sp+128] d12, d13   [sp+144] d14, d15 */
#if defined(__aarch64__) && !defined(__AARCH64EB__)
#ifdef __APPLE__
#define BBP_ASM_SYM(name) "_" #name
#else
#define BBP_ASM_SYM(name) #name
#endif

extern gs_i64 bbp_jit_method_start_asm(r_u64 ctx);
extern gs_i64 bbp_jit_method_resume_asm(r_u64 ctx);
extern void bbp_jit_method_yield_asm(void);

__asm__(
    ".text\n"
    ".p2align 4\n"
    ".globl " BBP_ASM_SYM(bbp_jit_method_start_asm) "\n"
    BBP_ASM_SYM(bbp_jit_method_start_asm) ":\n"
    "  sub  sp, sp, #160\n"
    "  stp  x19, x20, [sp, #0]\n"
    "  stp  x21, x22, [sp, #16]\n"
    "  stp  x23, x24, [sp, #32]\n"
    "  stp  x25, x26, [sp, #48]\n"
    "  stp  x27, x28, [sp, #64]\n"
    "  stp  x29, x30, [sp, #80]\n"
    "  stp  d8,  d9,  [sp, #96]\n"
    "  stp  d10, d11, [sp, #112]\n"
    "  stp  d12, d13, [sp, #128]\n"
    "  stp  d14, d15, [sp, #144]\n"
    "  mov  x19, x0\n"
    "  mov  x9,  sp\n"
    "  str  x9,  [x19, #0]\n"
    "  ldr  x9,  [x19, #8]\n"
    "  mov  sp,  x9\n"
    "  ldp  x20, x21, [x19, #32]\n"
    "  ldp  x22, x23, [x19, #48]\n"
    "  movz x27, #0xfff0, lsl #48\n"
    "  movk x27, #0x0001, lsl #32\n"
    "  ldr  x28, [x19, #224]\n"
    "  mov  x24, #0\n"
    "  mov  x25, #0\n"
    "  mov  x26, #0\n"
    "  mov  x29, #0\n"
    "  ldp  x0,  x1,  [x19, #280]\n"
    "  ldp  x2,  x3,  [x19, #296]\n"
    "  ldp  x4,  x5,  [x19, #312]\n"
    "  ldp  x6,  x7,  [x19, #328]\n"
    "  ldr  x16, [x19, #24]\n"
    "  blr  x16\n"
    "  str  x0,  [x19, #344]\n"
    "  str  x28, [x19, #224]\n"
    "  str  xzr, [x19, #272]\n"
    "  mov  x0,  #0\n"
    "  ldr  x9,  [x19, #0]\n"
    "  mov  sp,  x9\n"
    "  ldp  x19, x20, [sp, #0]\n"
    "  ldp  x21, x22, [sp, #16]\n"
    "  ldp  x23, x24, [sp, #32]\n"
    "  ldp  x25, x26, [sp, #48]\n"
    "  ldp  x27, x28, [sp, #64]\n"
    "  ldp  x29, x30, [sp, #80]\n"
    "  ldp  d8,  d9,  [sp, #96]\n"
    "  ldp  d10, d11, [sp, #112]\n"
    "  ldp  d12, d13, [sp, #128]\n"
    "  ldp  d14, d15, [sp, #144]\n"
    "  add  sp, sp, #160\n"
    "  ret\n"

    ".p2align 4\n"
    ".globl " BBP_ASM_SYM(bbp_jit_method_yield_asm) "\n"
    BBP_ASM_SYM(bbp_jit_method_yield_asm) ":\n"
    "  sub  sp, sp, #160\n"
    "  stp  x19, x20, [sp, #0]\n"
    "  stp  x21, x22, [sp, #16]\n"
    "  stp  x23, x24, [sp, #32]\n"
    "  stp  x25, x26, [sp, #48]\n"
    "  stp  x27, x28, [sp, #64]\n"
    "  stp  x29, x30, [sp, #80]\n"
    "  stp  d8,  d9,  [sp, #96]\n"
    "  stp  d10, d11, [sp, #112]\n"
    "  stp  d12, d13, [sp, #128]\n"
    "  stp  d14, d15, [sp, #144]\n"
    "  mov  x9,  sp\n"
    "  str  x9,  [x19, #8]\n"
    "  str  x29, [x19, #16]\n"
    "  str  x28, [x19, #224]\n"
    "  str  x0,  [x19, #272]\n"
    "  ldr  x9,  [x19, #0]\n"
    "  mov  sp,  x9\n"
    "  ldp  x19, x20, [sp, #0]\n"
    "  ldp  x21, x22, [sp, #16]\n"
    "  ldp  x23, x24, [sp, #32]\n"
    "  ldp  x25, x26, [sp, #48]\n"
    "  ldp  x27, x28, [sp, #64]\n"
    "  ldp  x29, x30, [sp, #80]\n"
    "  ldp  d8,  d9,  [sp, #96]\n"
    "  ldp  d10, d11, [sp, #112]\n"
    "  ldp  d12, d13, [sp, #128]\n"
    "  ldp  d14, d15, [sp, #144]\n"
    "  add  sp, sp, #160\n"
    "  ret\n"

    ".p2align 4\n"
    ".globl " BBP_ASM_SYM(bbp_jit_method_resume_asm) "\n"
    BBP_ASM_SYM(bbp_jit_method_resume_asm) ":\n"
    "  sub  sp, sp, #160\n"
    "  stp  x19, x20, [sp, #0]\n"
    "  stp  x21, x22, [sp, #16]\n"
    "  stp  x23, x24, [sp, #32]\n"
    "  stp  x25, x26, [sp, #48]\n"
    "  stp  x27, x28, [sp, #64]\n"
    "  stp  x29, x30, [sp, #80]\n"
    "  stp  d8,  d9,  [sp, #96]\n"
    "  stp  d10, d11, [sp, #112]\n"
    "  stp  d12, d13, [sp, #128]\n"
    "  stp  d14, d15, [sp, #144]\n"
    "  mov  x9,  sp\n"
    "  str  x9,  [x0, #0]\n"
    "  ldr  x9,  [x0, #8]\n"
    "  mov  sp,  x9\n"
    "  ldp  x19, x20, [sp, #0]\n"
    "  ldp  x21, x22, [sp, #16]\n"
    "  ldp  x23, x24, [sp, #32]\n"
    "  ldp  x25, x26, [sp, #48]\n"
    "  ldp  x27, x28, [sp, #64]\n"
    "  ldp  x29, x30, [sp, #80]\n"
    "  ldp  d8,  d9,  [sp, #96]\n"
    "  ldp  d10, d11, [sp, #112]\n"
    "  ldp  d12, d13, [sp, #128]\n"
    "  ldp  d14, d15, [sp, #144]\n"
    "  add  sp, sp, #160\n"
    "  ldp  x20, x21, [x19, #32]\n"
    "  ldp  x22, x23, [x19, #48]\n"
    "  ldr  x28, [x19, #224]\n"
    "  ldr  x0,  [x19, #344]\n"
    "  ret\n"
);

static gs_i64 bbp_jit_method_start(r_u64 ctx) { return bbp_jit_method_start_asm(ctx); }
static gs_i64 bbp_jit_method_resume(r_u64 ctx) { return bbp_jit_method_resume_asm(ctx); }
static gs_u64 bbp_jit_method_yield_addr(void) { return (gs_u64)(uintptr_t)&bbp_jit_method_yield_asm; }
#else
static gs_i64 bbp_jit_method_start(r_u64 ctx) { (void)ctx; return -1; }
static gs_i64 bbp_jit_method_resume(r_u64 ctx) { (void)ctx; return -1; }
static gs_u64 bbp_jit_method_yield_addr(void) { return 0; }
#endif
