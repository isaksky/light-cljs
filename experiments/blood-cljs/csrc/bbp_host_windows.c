#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stddef.h>
#include <stdint.h>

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

void pthread_jit_write_protect_np(int32_t enabled) {
    (void)enabled;
}

void sys_icache_invalidate(uint64_t start, uint64_t len) {
    if (start != 0 && len > 0) {
        FlushInstructionCache(GetCurrentProcess(), (LPCVOID)(uintptr_t)start, (SIZE_T)len);
    }
}

uint64_t pthread_self(void) {
    return (uint64_t)GetCurrentThreadId();
}

uint64_t pthread_get_stackaddr_np(uint64_t t) {
    (void)t;
    ULONG_PTR low = 0;
    ULONG_PTR high = 0;
    GetCurrentThreadStackLimits(&low, &high);
    return (uint64_t)high;
}

uint64_t pthread_get_stacksize_np(uint64_t t) {
    (void)t;
    ULONG_PTR low = 0;
    ULONG_PTR high = 0;
    GetCurrentThreadStackLimits(&low, &high);
    return (high >= low) ? (uint64_t)(high - low) : 0;
}

uint64_t _dyld_get_image_header(uint32_t index) {
    (void)index;
    return 0;
}

// WatchStartup link stubs (guarded by std.os.macos() in cli.blood; dead at runtime on Windows).
uint64_t *_NSGetArgv(void) {
    return NULL;
}

int32_t setenv(const char *name, const char *value, int32_t overwrite) {
    (void)name;
    (void)value;
    (void)overwrite;
    return -1;
}

int32_t unsetenv(const char *name) {
    (void)name;
    return -1;
}

int32_t execv(const char *path, uint64_t argv) {
    (void)path;
    (void)argv;
    return -1;
}

// UCRT defines hypotf as a static inline wrapper over _hypotf in <math.h>,
// so emit the external symbol needed by BbpLibm on x86_64-pc-windows-msvc.
extern float _hypotf(float x, float y);

float hypotf(float x, float y) {
    return _hypotf(x, y);
}
