#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>

static DWORD win_prot_from_posix(int32_t prot) {
    int r = (prot & 1) != 0;
    int w = (prot & 2) != 0;
    int x = (prot & 4) != 0;
    if (x) {
        if (w) return PAGE_EXECUTE_READWRITE;
        if (r) return PAGE_EXECUTE_READ;
        return PAGE_EXECUTE;
    }
    if (w) return PAGE_READWRITE;
    if (r) return PAGE_READONLY;
    return PAGE_NOACCESS;
}

uint64_t mmap(uint64_t addr, uint64_t len, int32_t prot, int32_t flags, int32_t fd, int64_t offset) {
    (void)flags;
    if (len == 0 || fd != -1 || offset != 0) {
        return ~(uint64_t)0;
    }
    LPVOID p = VirtualAlloc(
        addr ? (LPVOID)(uintptr_t)addr : NULL,
        (SIZE_T)len,
        MEM_COMMIT | MEM_RESERVE,
        win_prot_from_posix(prot)
    );
    return p ? (uint64_t)(uintptr_t)p : ~(uint64_t)0;
}

int32_t munmap(uint64_t addr, uint64_t len) {
    (void)len;
    if (addr == 0) {
        return -1;
    }
    return VirtualFree((LPVOID)(uintptr_t)addr, 0, MEM_RELEASE) ? 0 : -1;
}

int32_t madvise(uint64_t addr, uint64_t len, int32_t advice) {
    (void)advice;
    if (addr == 0 || len == 0) {
        return 0;
    }
    // Use MEM_RESET (not MEM_DECOMMIT) so freed arena blocks stay committed and writable on reuse.
    return VirtualAlloc((LPVOID)(uintptr_t)addr, (SIZE_T)len, MEM_RESET, PAGE_READWRITE) ? 0 : -1;
}

int32_t mprotect(uint64_t addr, uint64_t len, int32_t prot) {
    if (addr == 0 || len == 0) {
        return -1;
    }
    DWORD old_prot = 0;
    return VirtualProtect((LPVOID)(uintptr_t)addr, (SIZE_T)len, win_prot_from_posix(prot), &old_prot) ? 0 : -1;
}

int64_t sysconf(int32_t name) {
    if (name == 29 || name == 30) {
        SYSTEM_INFO si;
        GetSystemInfo(&si);
        return (int64_t)si.dwPageSize;
    }
    return -1;
}

uint64_t blood_bbp_host_jit_alloc(uint64_t size) {
    if (size == 0) {
        return 0;
    }
    LPVOID p = VirtualAlloc(NULL, (SIZE_T)size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    return p ? (uint64_t)(uintptr_t)p : 0;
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
    SYSTEM_INFO si;
    GetSystemInfo(&si);
    uintptr_t ps = si.dwPageSize > 0 ? (uintptr_t)si.dwPageSize : 4096u;
    uintptr_t mask = ~(ps - 1u);
    uintptr_t page_start = start & mask;
    uintptr_t page_end = (end + ps - 1u) & mask;
    if (page_end < page_start) {
        return 0;
    }
    size_t page_len = (size_t)(page_end - page_start);
    DWORD old_prot = 0;
    if (!VirtualProtect((LPVOID)page_start, page_len, PAGE_READWRITE, &old_prot)) {
        return 0;
    }
    memcpy((void *)start, bytes, len);
    if (!VirtualProtect((LPVOID)page_start, page_len, PAGE_EXECUTE_READ, &old_prot)) {
        return 0;
    }
    FlushInstructionCache(GetCurrentProcess(), (LPCVOID)start, len);
    return 1;
}

void blood_bbp_host_icache_invalidate(uint64_t start, uint64_t len) {
    if (start != 0 && len > 0) {
        FlushInstructionCache(GetCurrentProcess(), (LPCVOID)(uintptr_t)start, (SIZE_T)len);
    }
}

uint64_t blood_bbp_host_thread_stack_limit(uint64_t headroom) {
    ULONG_PTR low = 0;
    ULONG_PTR high = 0;
    GetCurrentThreadStackLimits(&low, &high);
    if (low == 0 || high <= low) {
        return 0;
    }
    uint64_t bottom = (uint64_t)low;
    if (UINT64_MAX - bottom < headroom) {
        return UINT64_MAX;
    }
    return bottom + headroom;
}

int32_t blood_bbp_host_binary_build_id(uint8_t *out, size_t cap) {
    (void)out;
    (void)cap;
    return 0;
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

// UCRT defines hypotf as a static inline wrapper over _hypotf in <math.h>,
// so emit the external symbol needed by BbpLibm on x86_64-pc-windows-msvc.
extern float _hypotf(float x, float y);

float hypotf(float x, float y) {
    return _hypotf(x, y);
}
