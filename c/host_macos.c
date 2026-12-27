#include <crt_externs.h>
#include <libkern/OSCacheControl.h>
#include <mach-o/dyld.h>
#include <mach-o/loader.h>
#include <pthread.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>

uint64_t blood_bbp_host_jit_alloc(uint64_t size) {
    if (size == 0) {
        return 0;
    }
#if defined(__aarch64__)
    void *p = mmap(NULL, (size_t)size, PROT_READ | PROT_WRITE | PROT_EXEC,
                   MAP_PRIVATE | MAP_ANON | MAP_JIT, -1, 0);
#else
    void *p = mmap(NULL, (size_t)size, PROT_READ | PROT_WRITE,
                   MAP_PRIVATE | MAP_ANON, -1, 0);
#endif
    if (p == MAP_FAILED || p == NULL) {
        return 0;
    }
    return (uint64_t)(uintptr_t)p;
}

int32_t blood_bbp_host_jit_write(uint64_t chunk, int64_t offset, const uint8_t *bytes, size_t len) {
    if (chunk == 0 || offset < 0 || bytes == NULL || len == 0) {
        return 0;
    }
    uintptr_t u_chunk = (uintptr_t)chunk;
    uintptr_t u_off = (uintptr_t)offset;
    if (UINTPTR_MAX - u_chunk < u_off) {
        return 0;
    }
    uintptr_t start = u_chunk + u_off;
    if (UINTPTR_MAX - start < len) {
        return 0;
    }
#if defined(__aarch64__)
    uint8_t *dst = (uint8_t *)start;
    pthread_jit_write_protect_np(0);
    memcpy(dst, bytes, len);
    pthread_jit_write_protect_np(1);
    sys_icache_invalidate(dst, len);
    return 1;
#else
    long ps_raw = sysconf(_SC_PAGESIZE);
    uintptr_t ps = ps_raw > 0 ? (uintptr_t)ps_raw : 4096u;
    uintptr_t mask = ~(ps - 1u);
    uintptr_t end = start + len;
    uintptr_t page_start = start & mask;
    uintptr_t page_end = (end + ps - 1u) & mask;
    if (page_end < page_start) {
        return 0;
    }
    size_t page_len = (size_t)(page_end - page_start);
    if (mprotect((void *)page_start, page_len, PROT_READ | PROT_WRITE) != 0) {
        return 0;
    }
    memcpy((void *)start, bytes, len);
    if (mprotect((void *)page_start, page_len, PROT_READ | PROT_EXEC) != 0) {
        return 0;
    }
    sys_icache_invalidate((void *)start, len);
    return 1;
#endif
}

void blood_bbp_host_icache_invalidate(uint64_t start, uint64_t len) {
    if (start != 0 && len > 0) {
        sys_icache_invalidate((void *)(uintptr_t)start, (size_t)len);
    }
}

uint64_t blood_bbp_host_thread_stack_limit(uint64_t headroom) {
    pthread_t t = pthread_self();
    uintptr_t top = (uintptr_t)pthread_get_stackaddr_np(t);
    size_t sz = pthread_get_stacksize_np(t);
    uint64_t bottom = (top >= sz) ? (uint64_t)(top - sz) : 0u;
    if (UINT64_MAX - bottom < headroom) {
        return UINT64_MAX;
    }
    return bottom + headroom;
}

int32_t blood_bbp_host_binary_build_id(uint8_t *out, size_t cap) {
    if (out == NULL || cap < 16) {
        return 0;
    }
    const struct mach_header_64 *hdr = (const struct mach_header_64 *)_dyld_get_image_header(0);
    if (hdr == NULL || hdr->magic != MH_MAGIC_64) {
        return 0;
    }
    const uint8_t *base = (const uint8_t *)hdr;
    uint32_t ncmds = hdr->ncmds > 4096u ? 4096u : hdr->ncmds;
    size_t off = sizeof(struct mach_header_64);
    size_t end = off + (size_t)hdr->sizeofcmds;
    if (end < off) {
        return 0;
    }
    for (uint32_t i = 0; i < ncmds; i++) {
        if (sizeof(struct load_command) > end - off) {
            break;
        }
        struct load_command lc;
        memcpy(&lc, base + off, sizeof(lc));
        if (lc.cmdsize < sizeof(struct load_command) || lc.cmdsize > end - off) {
            break;
        }
        if (lc.cmd == LC_UUID && lc.cmdsize >= sizeof(struct uuid_command)) {
            memcpy(out, base + off + offsetof(struct uuid_command, uuid), 16);
            return 16;
        }
        off += (size_t)lc.cmdsize;
    }
    return 0;
}

int32_t blood_bbp_host_is_arm64(void) {
#if defined(__aarch64__) || defined(_M_ARM64)
    return 1;
#else
    return 0;
#endif
}

static void restore_watch_env(const char *marker) {
    if (marker != NULL) {
        if (strcmp(marker, "both") == 0 || strcmp(marker, "small") == 0) {
            (void)unsetenv("MallocMaxMagazines");
        }
        if (strcmp(marker, "both") == 0 || strcmp(marker, "medium") == 0) {
            (void)unsetenv("MallocMaxMediumMagazines");
        }
    }
    (void)unsetenv("LIGHT_CLJS_WATCH_MALLOC_REEXEC");
}

void blood_bbp_host_watch_configure_allocator(const char *self_path) {
    const char *marker = getenv("LIGHT_CLJS_WATCH_MALLOC_REEXEC");
    if (marker != NULL) {
        restore_watch_env(marker);
        return;
    }
    int small = getenv("MallocMaxMagazines") == NULL;
    int medium = getenv("MallocMaxMediumMagazines") == NULL;
    if (!small && !medium) {
        return;
    }
    if (self_path == NULL || self_path[0] == '\0') {
        return;
    }
    char ***argv_ptr = _NSGetArgv();
    if (argv_ptr == NULL || *argv_ptr == NULL) {
        return;
    }
    const char *flag = (small && medium) ? "both" : (small ? "small" : "medium");
    if (setenv("LIGHT_CLJS_WATCH_MALLOC_REEXEC", flag, 0) != 0) {
        return;
    }
    if ((!small || setenv("MallocMaxMagazines", "1", 0) == 0) &&
        (!medium || setenv("MallocMaxMediumMagazines", "1", 0) == 0)) {
        (void)execv(self_path, *argv_ptr);
    }
    restore_watch_env(flag);
}
