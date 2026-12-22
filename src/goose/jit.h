/* The session owns each mapping. Only the Goose compiler produces bytes.
   No executable page is writable, shared, patched, or part of a snapshot. */
#include <sys/mman.h>
#include <unistd.h>
#include <string.h>
#ifdef __APPLE__
#include <libkern/OSCacheControl.h>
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
