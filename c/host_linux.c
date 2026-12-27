#define _GNU_SOURCE
#include <elf.h>
#include <link.h>
#include <pthread.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>

uint64_t blood_bbp_host_jit_alloc(uint64_t size) {
    if (size == 0) {
        return 0;
    }
    void *p = mmap(NULL, (size_t)size, PROT_READ | PROT_WRITE,
                   MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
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
    uintptr_t end = start + len;
    long ps_raw = sysconf(_SC_PAGESIZE);
    uintptr_t ps = ps_raw > 0 ? (uintptr_t)ps_raw : 4096u;
    uintptr_t mask = ~(ps - 1u);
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
#if defined(__aarch64__)
    __builtin___clear_cache((char *)start, (char *)end);
#endif
    return 1;
}

void blood_bbp_host_icache_invalidate(uint64_t start, uint64_t len) {
#if defined(__aarch64__)
    if (start != 0 && len > 0) {
        uintptr_t s = (uintptr_t)start;
        uintptr_t e = s + (uintptr_t)len;
        if (e >= s) {
            __builtin___clear_cache((char *)s, (char *)e);
        }
    }
#else
    (void)start;
    (void)len;
#endif
}

uint64_t blood_bbp_host_thread_stack_limit(uint64_t headroom) {
    pthread_attr_t attr;
    if (pthread_getattr_np(pthread_self(), &attr) != 0) {
        return 0;
    }
    void *stack_addr = NULL;
    size_t stack_size = 0;
    int rc = pthread_attr_getstack(&attr, &stack_addr, &stack_size);
    (void)pthread_attr_destroy(&attr);
    if (rc != 0 || stack_addr == NULL || stack_size == 0) {
        return 0;
    }
    uint64_t bottom = (uint64_t)(uintptr_t)stack_addr;
    if (UINT64_MAX - bottom < headroom) {
        return UINT64_MAX;
    }
    return bottom + headroom;
}

struct build_id_ctx {
    uint8_t *out;
    size_t cap;
    int32_t found;
};

static int find_build_id_cb(struct dl_phdr_info *info, size_t size, void *data) {
    (void)size;
    struct build_id_ctx *ctx = (struct build_id_ctx *)data;
    if (info->dlpi_name != NULL && info->dlpi_name[0] != '\0') {
        return 0;
    }
    for (ElfW(Half) i = 0; i < info->dlpi_phnum; i++) {
        const ElfW(Phdr) *ph = &info->dlpi_phdr[i];
        if (ph->p_type != PT_NOTE || ph->p_memsz < sizeof(ElfW(Nhdr))) {
            continue;
        }
        const uint8_t *p = (const uint8_t *)(info->dlpi_addr + ph->p_vaddr);
        const uint8_t *end = p + ph->p_memsz;
        size_t align = (ph->p_align == 8) ? 8u : 4u;
        while ((size_t)(end - p) >= sizeof(ElfW(Nhdr))) {
            ElfW(Nhdr) nh;
            memcpy(&nh, p, sizeof(nh));
            p += sizeof(nh);
            size_t name_padded = ((size_t)nh.n_namesz + align - 1u) & ~(align - 1u);
            if (name_padded > (size_t)(end - p)) {
                break;
            }
            const uint8_t *name = p;
            p += name_padded;
            size_t desc_padded = ((size_t)nh.n_descsz + align - 1u) & ~(align - 1u);
            if ((size_t)nh.n_descsz > (size_t)(end - p)) {
                break;
            }
            if (nh.n_type == NT_GNU_BUILD_ID && nh.n_namesz == 4u &&
                memcmp(name, "GNU\0", 4) == 0 && nh.n_descsz > 0u) {
                size_t n = (size_t)nh.n_descsz < ctx->cap ? (size_t)nh.n_descsz : ctx->cap;
                memcpy(ctx->out, p, n);
                ctx->found = (int32_t)n;
                return 1;
            }
            if (desc_padded > (size_t)(end - p)) {
                break;
            }
            p += desc_padded;
        }
    }
    return 1;
}

int32_t blood_bbp_host_binary_build_id(uint8_t *out, size_t cap) {
    if (out == NULL || cap == 0) {
        return 0;
    }
    struct build_id_ctx ctx;
    ctx.out = out;
    ctx.cap = cap;
    ctx.found = 0;
    (void)dl_iterate_phdr(find_build_id_cb, &ctx);
    return ctx.found;
}

int32_t blood_bbp_host_is_arm64(void) {
#if defined(__aarch64__) || defined(_M_ARM64)
    return 1;
#else
    return 0;
#endif
}

void blood_bbp_host_watch_configure_allocator(const char *self_path) {
    (void)self_path;
}
