/* In-process BBP session channel: shared memory + adaptive spin + condvar.
   Compiled into bbp-session.o and bbp-runner; Rust calls the non-static
   bbp_chan_* functions directly when light_bbp_linked is enabled. */
#pragma once
#include <pthread.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#define BBP_TAG_NONE   0
#define BBP_TAG_OK     1
#define BBP_TAG_EXPORT 2
#define BBP_TAG_ERROR  3
#define BBP_TAG_HOST   4
#define BBP_TAG_GROW   5
#define BBP_TAG_MEMORY 6
#define BBP_TAG_FAULT  7
#define BBP_TAG_FORK   8
#define BBP_TAG_REFUSE 9
#define BBP_TAG_CLOSED 10

#define BBP_STATE_IDLE      0
#define BBP_STATE_REQ_READY 1
#define BBP_STATE_WORKING   2
#define BBP_STATE_REP_READY 3
#define BBP_STATE_EXITED    4

#define BBP_DEFAULT_SPIN_US 200

static inline void bbp_cpu_relax(void) {
#if defined(__aarch64__)
    /* On Apple Silicon, `yield` is a ~1-cycle NOP; `isb` pauses pipeline
       speculation (~10-15 ns) and avoids cache-line thrashing while spinning. */
    __asm__ __volatile__("isb" ::: "memory");
#elif defined(__x86_64__) || defined(__i386__)
    __asm__ __volatile__("pause" ::: "memory");
#else
    atomic_signal_fence(memory_order_seq_cst);
#endif
}

static inline uint64_t bbp_spin_now(void) {
#if defined(__aarch64__)
    uint64_t v;
    __asm__ __volatile__("mrs %0, cntvct_el0" : "=r"(v));
    return v;
#elif defined(__x86_64__)
    uint32_t lo, hi;
    __asm__ __volatile__("rdtsc" : "=a"(lo), "=d"(hi));
    return ((uint64_t)hi << 32) | lo;
#else
    return 0;
#endif
}

static uint64_t bbp_spin_ticks_default(void) {
    int64_t us = BBP_DEFAULT_SPIN_US;
    const char *env = getenv("BBP_SPIN_US");
    if (env && env[0] != '\0') {
        char *end = NULL;
        long long parsed = strtoll(env, &end, 10);
        if (end && *end == '\0' && parsed >= 0 && parsed <= 10000) {
            us = (int64_t)parsed;
        }
    }
    if (us <= 0) return 0;
#if defined(__aarch64__)
    uint64_t freq = 0;
    __asm__ __volatile__("mrs %0, cntfrq_el0" : "=r"(freq));
    if (freq == 0) freq = 24000000ULL;
    return ((uint64_t)us * freq) / 1000000ULL;
#elif defined(__x86_64__)
    return (uint64_t)us * 2500ULL;
#else
    return 0;
#endif
}

typedef struct BbpChannel {
    /* Hot handoff cache line (isolated from cold mutex/condvar). */
    _Alignas(128) _Atomic int state;
    _Atomic int rust_waiting;
    _Atomic int worker_waiting;
    _Atomic int cancelled;
    _Atomic int closed;
    _Atomic int worker_exited;
    uint64_t spin_ticks;

    /* Cold synchronization & lifecycle line. */
    _Alignas(128) _Atomic int refs;
    pthread_mutex_t mu;
    pthread_cond_t cond_rust;
    pthread_cond_t cond_worker;

    /* Startup parameters (immutable after creation). */
    const uint8_t *image_ptr;
    int64_t image_len;
    int64_t memory_limit;
    int64_t stack_limit;
    int64_t share_grant;
    int64_t wire_mode; /* 0 = compact JSON, 1 = binary BBW1 */

    /* Request buffer (Rust writes while state != REQ_READY, worker reads when REQ_READY). */
    uint8_t *req_buf;
    int64_t req_len;
    int64_t req_cap;

    /* Reply buffer (worker writes while state != REP_READY, Rust reads when REP_READY). */
    uint8_t *rep_buf;
    int64_t rep_len;
    int64_t rep_cap;
    int32_t rep_tag;
    int64_t rep_used;

    /* Dropped provenance token IDs piggybacked before each reply. */
    uint32_t *drop_buf;
    int64_t drop_len;
    int64_t drop_cap;

    /* Contained abort / exit status (abort_buf protected by mu). */
    int aborted;
    uint8_t *abort_buf;
    int64_t abort_len;
} BbpChannel;

static int bbp_grow_buf(uint8_t **buf, int64_t *cap, int64_t need) {
    if (need <= *cap) return 1;
    int64_t next = *cap ? *cap : 4096;
    while (next < need) {
        if (next > (1LL << 28)) { next = need; break; }
        next *= 2;
    }
    uint8_t *p = (uint8_t *)realloc(*buf, (size_t)next);
    if (!p) return 0;
    *buf = p;
    *cap = next;
    return 1;
}

uint64_t bbp_chan_create(const uint8_t *image_ptr, int64_t image_len,
                         int64_t memory_limit, int64_t stack_limit,
                         int64_t share_grant, int64_t wire_mode) {
    BbpChannel *ch = NULL;
    if (posix_memalign((void **)&ch, 128, sizeof(BbpChannel)) != 0 || !ch) return 0;
    memset(ch, 0, sizeof(BbpChannel));
    atomic_init(&ch->state, BBP_STATE_WORKING);
    atomic_init(&ch->rust_waiting, 0);
    atomic_init(&ch->worker_waiting, 0);
    atomic_init(&ch->cancelled, 0);
    atomic_init(&ch->closed, 0);
    atomic_init(&ch->refs, 2); /* 1 Rust handle + 1 Goose reaper */
    atomic_init(&ch->worker_exited, 0);
    ch->spin_ticks = bbp_spin_ticks_default();
    pthread_mutex_init(&ch->mu, NULL);
    pthread_cond_init(&ch->cond_rust, NULL);
    pthread_cond_init(&ch->cond_worker, NULL);
    ch->image_ptr = image_ptr;
    ch->image_len = image_len;
    ch->memory_limit = memory_limit;
    ch->stack_limit = stack_limit;
    ch->share_grant = share_grant;
    ch->wire_mode = wire_mode;
    return (uint64_t)(uintptr_t)ch;
}

void bbp_chan_release(uint64_t handle) {
    if (!handle) return;
    BbpChannel *ch = (BbpChannel *)(uintptr_t)handle;
    if (atomic_fetch_sub_explicit(&ch->refs, 1, memory_order_acq_rel) == 1) {
        pthread_cond_destroy(&ch->cond_rust);
        pthread_cond_destroy(&ch->cond_worker);
        pthread_mutex_destroy(&ch->mu);
        free(ch->req_buf);
        free(ch->rep_buf);
        free(ch->drop_buf);
        free(ch->abort_buf);
        free(ch);
    }
}

void bbp_chan_cancel(uint64_t handle) {
    if (!handle) return;
    BbpChannel *ch = (BbpChannel *)(uintptr_t)handle;
    atomic_store_explicit(&ch->cancelled, 1, memory_order_release);
    atomic_thread_fence(memory_order_seq_cst);
    if (atomic_load_explicit(&ch->worker_waiting, memory_order_acquire)) {
        pthread_mutex_lock(&ch->mu);
        pthread_cond_broadcast(&ch->cond_worker);
        pthread_mutex_unlock(&ch->mu);
    }
}

void bbp_chan_close(uint64_t handle, int32_t wait_ms, int32_t cancel_now) {
    if (!handle) return;
    BbpChannel *ch = (BbpChannel *)(uintptr_t)handle;
    atomic_store_explicit(&ch->closed, 1, memory_order_release);
    if (cancel_now) {
        atomic_store_explicit(&ch->cancelled, 1, memory_order_release);
    }
    pthread_mutex_lock(&ch->mu);
    pthread_cond_broadcast(&ch->cond_worker);
    if (wait_ms > 0 && !atomic_load_explicit(&ch->worker_exited, memory_order_acquire)) {
        struct timespec ts;
        clock_gettime(CLOCK_REALTIME, &ts);
        ts.tv_sec += wait_ms / 1000;
        ts.tv_nsec += (long)(wait_ms % 1000) * 1000000L;
        if (ts.tv_nsec >= 1000000000L) {
            ts.tv_sec += 1;
            ts.tv_nsec -= 1000000000L;
        }
        while (!atomic_load_explicit(&ch->worker_exited, memory_order_acquire)) {
            int rc = pthread_cond_timedwait(&ch->cond_rust, &ch->mu, &ts);
            if (rc != 0) break;
        }
        if (!atomic_load_explicit(&ch->worker_exited, memory_order_acquire)) {
            atomic_store_explicit(&ch->cancelled, 1, memory_order_release);
            pthread_cond_broadcast(&ch->cond_worker);
        }
    }
    pthread_mutex_unlock(&ch->mu);
}

int32_t bbp_chan_post_req(uint64_t handle, const uint8_t *p0, int64_t n0,
                          const uint8_t *p1, int64_t n1,
                          const uint8_t *p2, int64_t n2) {
    BbpChannel *ch = (BbpChannel *)(uintptr_t)handle;
    int64_t total = n0 + n1 + n2;
    if (total < 0) return 0;
    if (!bbp_grow_buf(&ch->req_buf, &ch->req_cap, total > 0 ? total : 1)) return 0;
    uint8_t *dst = ch->req_buf;
    if (n0 > 0) { memcpy(dst, p0, (size_t)n0); dst += n0; }
    if (n1 > 0) { memcpy(dst, p1, (size_t)n1); dst += n1; }
    if (n2 > 0) { memcpy(dst, p2, (size_t)n2); }
    ch->req_len = total;
    atomic_store_explicit(&ch->state, BBP_STATE_REQ_READY, memory_order_release);
    atomic_thread_fence(memory_order_seq_cst);
    if (atomic_load_explicit(&ch->worker_waiting, memory_order_acquire)) {
        pthread_mutex_lock(&ch->mu);
        pthread_cond_signal(&ch->cond_worker);
        pthread_mutex_unlock(&ch->mu);
    }
    return 1;
}

/* Returns: 0 = timeout, 1 = REP_READY, 2 = EXITED. */
int32_t bbp_chan_wait_rep(uint64_t handle, int32_t timeout_ms) {
    BbpChannel *ch = (BbpChannel *)(uintptr_t)handle;
    int st = atomic_load_explicit(&ch->state, memory_order_acquire);
    if (st == BBP_STATE_REP_READY) return 1;
    if (st == BBP_STATE_EXITED || atomic_load_explicit(&ch->worker_exited, memory_order_acquire)) {
        if (atomic_load_explicit(&ch->state, memory_order_acquire) == BBP_STATE_REP_READY) return 1;
        return 2;
    }
    uint64_t spin = ch->spin_ticks;
    if (spin > 0) {
        uint64_t deadline = bbp_spin_now() + spin;
        for (;;) {
            for (int i = 0; i < 16; i++) {
                st = atomic_load_explicit(&ch->state, memory_order_acquire);
                if (st == BBP_STATE_REP_READY) return 1;
                if (st == BBP_STATE_EXITED || atomic_load_explicit(&ch->worker_exited, memory_order_acquire)) {
                    if (atomic_load_explicit(&ch->state, memory_order_acquire) == BBP_STATE_REP_READY) return 1;
                    return 2;
                }
                bbp_cpu_relax();
            }
            if ((int64_t)(bbp_spin_now() - deadline) >= 0) break;
        }
    }
    pthread_mutex_lock(&ch->mu);
    atomic_store_explicit(&ch->rust_waiting, 1, memory_order_release);
    atomic_thread_fence(memory_order_seq_cst);
    st = atomic_load_explicit(&ch->state, memory_order_acquire);
    int res = 0;
    if (st == BBP_STATE_REP_READY) {
        res = 1;
    } else if (st == BBP_STATE_EXITED || atomic_load_explicit(&ch->worker_exited, memory_order_acquire)) {
        res = (atomic_load_explicit(&ch->state, memory_order_acquire) == BBP_STATE_REP_READY) ? 1 : 2;
    } else {
        struct timespec ts;
        clock_gettime(CLOCK_REALTIME, &ts);
        ts.tv_sec += timeout_ms / 1000;
        ts.tv_nsec += (long)(timeout_ms % 1000) * 1000000L;
        if (ts.tv_nsec >= 1000000000L) {
            ts.tv_sec += 1;
            ts.tv_nsec -= 1000000000L;
        }
        while ((st = atomic_load_explicit(&ch->state, memory_order_acquire)) != BBP_STATE_REP_READY &&
               st != BBP_STATE_EXITED &&
               !atomic_load_explicit(&ch->worker_exited, memory_order_acquire)) {
            if (pthread_cond_timedwait(&ch->cond_rust, &ch->mu, &ts) != 0) break;
        }
        st = atomic_load_explicit(&ch->state, memory_order_acquire);
        if (st == BBP_STATE_REP_READY) res = 1;
        else if (st == BBP_STATE_EXITED || atomic_load_explicit(&ch->worker_exited, memory_order_acquire)) res = 2;
    }
    atomic_store_explicit(&ch->rust_waiting, 0, memory_order_release);
    pthread_mutex_unlock(&ch->mu);
    return res;
}

void bbp_chan_read_rep(uint64_t handle, int32_t *out_tag, int64_t *out_used,
                       const uint8_t **out_data, int64_t *out_len,
                       const uint32_t **out_drops, int64_t *out_drop_len) {
    BbpChannel *ch = (BbpChannel *)(uintptr_t)handle;
    *out_tag = ch->rep_tag;
    *out_used = ch->rep_used;
    *out_data = ch->rep_buf;
    *out_len = ch->rep_len;
    *out_drops = ch->drop_buf;
    *out_drop_len = ch->drop_len;
}

void bbp_chan_consume_rep(uint64_t handle) {
    BbpChannel *ch = (BbpChannel *)(uintptr_t)handle;
    ch->drop_len = 0;
    int expected = BBP_STATE_REP_READY;
    atomic_compare_exchange_strong_explicit(
        &ch->state, &expected, BBP_STATE_IDLE,
        memory_order_acq_rel, memory_order_acquire);
    atomic_thread_fence(memory_order_seq_cst);
    if (atomic_load_explicit(&ch->worker_waiting, memory_order_acquire)) {
        pthread_mutex_lock(&ch->mu);
        pthread_cond_signal(&ch->cond_worker);
        pthread_mutex_unlock(&ch->mu);
    }
}

void bbp_chan_read_abort(uint64_t handle, int32_t *out_aborted,
                         const uint8_t **out_data, int64_t *out_len) {
    BbpChannel *ch = (BbpChannel *)(uintptr_t)handle;
    pthread_mutex_lock(&ch->mu);
    *out_aborted = ch->aborted;
    *out_data = ch->abort_buf;
    *out_len = ch->abort_len;
    pthread_mutex_unlock(&ch->mu);
}

/* ---- Goose-side static helpers (called from application.goose / compiler_session.goose) ---- */

static gs_i64 bbp_chan_param(gs_u64 handle, gs_i64 which) {
    BbpChannel *ch = (BbpChannel *)(uintptr_t)handle;
    switch (which) {
        case 0: return ch->memory_limit;
        case 1: return ch->stack_limit;
        case 2: return ch->share_grant;
        case 3: return ch->wire_mode;
        default: return 0;
    }
}

static gs_i64 bbp_chan_image_len(gs_u64 handle) {
    if (!handle) return 0;
    BbpChannel *ch = (BbpChannel *)(uintptr_t)handle;
    return ch->image_ptr ? ch->image_len : 0;
}

static uint8_t bbp_chan_image_read(gs_u64 handle, gs_i64 offset, gs_i64 count, gs_rref out) {
    if (!handle || offset < 0 || count < 0) return 0;
    BbpChannel *ch = (BbpChannel *)(uintptr_t)handle;
    if (!ch->image_ptr || offset > ch->image_len || count > ch->image_len - offset) return 0;
    if (count > 0) gs_bld_append(out, ch->image_ptr + offset, count);
    return 1;
}

static uint8_t bbp_chan_is_cancelled(gs_u64 handle) {
    if (!handle) return 0;
    BbpChannel *ch = (BbpChannel *)(uintptr_t)handle;
    return atomic_load_explicit(&ch->cancelled, memory_order_acquire) != 0 ? 1 : 0;
}

static void bbp_chan_wait_consumed(BbpChannel *ch) {
    if (atomic_load_explicit(&ch->state, memory_order_acquire) != BBP_STATE_REP_READY) return;
    if (atomic_load_explicit(&ch->closed, memory_order_acquire) ||
        atomic_load_explicit(&ch->cancelled, memory_order_acquire)) return;
    uint64_t spin = ch->spin_ticks;
    if (spin > 0) {
        uint64_t deadline = bbp_spin_now() + spin;
        for (;;) {
            for (int i = 0; i < 16; i++) {
                if (atomic_load_explicit(&ch->state, memory_order_acquire) != BBP_STATE_REP_READY) return;
                if (atomic_load_explicit(&ch->closed, memory_order_acquire) ||
                    atomic_load_explicit(&ch->cancelled, memory_order_acquire)) return;
                bbp_cpu_relax();
            }
            if ((int64_t)(bbp_spin_now() - deadline) >= 0) break;
        }
    }
    pthread_mutex_lock(&ch->mu);
    atomic_store_explicit(&ch->worker_waiting, 1, memory_order_release);
    atomic_thread_fence(memory_order_seq_cst);
    while (atomic_load_explicit(&ch->state, memory_order_acquire) == BBP_STATE_REP_READY &&
           !atomic_load_explicit(&ch->closed, memory_order_acquire) &&
           !atomic_load_explicit(&ch->cancelled, memory_order_acquire)) {
        pthread_cond_wait(&ch->cond_worker, &ch->mu);
    }
    atomic_store_explicit(&ch->worker_waiting, 0, memory_order_release);
    pthread_mutex_unlock(&ch->mu);
}

static void bbp_chan_push_drops(gs_u64 handle, sl_u8 raw_u32_bytes) {
    BbpChannel *ch = (BbpChannel *)(uintptr_t)handle;
    int64_t count = raw_u32_bytes.len / 4;
    if (count <= 0) return;
    bbp_chan_wait_consumed(ch);
    if (atomic_load_explicit(&ch->closed, memory_order_acquire) ||
        atomic_load_explicit(&ch->cancelled, memory_order_acquire)) return;
    int64_t need = ch->drop_len + count;
    if (need > ch->drop_cap) {
        int64_t next = ch->drop_cap ? ch->drop_cap : 256;
        while (next < need) next *= 2;
        uint32_t *p = (uint32_t *)realloc(ch->drop_buf, (size_t)next * sizeof(uint32_t));
        if (!p) return;
        ch->drop_buf = p;
        ch->drop_cap = next;
    }
    memcpy(ch->drop_buf + ch->drop_len, raw_u32_bytes.data, (size_t)count * 4);
    ch->drop_len = need;
}

static void bbp_chan_send_rep(gs_u64 handle, gs_i64 tag, sl_u8 data, gs_i64 used) {
    BbpChannel *ch = (BbpChannel *)(uintptr_t)handle;
    bbp_chan_wait_consumed(ch);
    if (atomic_load_explicit(&ch->closed, memory_order_acquire) ||
        atomic_load_explicit(&ch->cancelled, memory_order_acquire)) return;
    if (!bbp_grow_buf(&ch->rep_buf, &ch->rep_cap, data.len > 0 ? data.len : 1)) return;
    if (data.len > 0) memcpy(ch->rep_buf, data.data, (size_t)data.len);
    ch->rep_len = data.len;
    ch->rep_tag = (int32_t)tag;
    ch->rep_used = used;
    atomic_store_explicit(&ch->state, BBP_STATE_REP_READY, memory_order_release);
    atomic_thread_fence(memory_order_seq_cst);
    if (atomic_load_explicit(&ch->rust_waiting, memory_order_acquire)) {
        pthread_mutex_lock(&ch->mu);
        pthread_cond_signal(&ch->cond_rust);
        pthread_mutex_unlock(&ch->mu);
    }
}

/* Wait for next request; returns length (>= 0) or -1 on close/cancel.
   Does NOT copy into Goose yet if caller wants to check size first (RESTORE). */
static gs_i64 bbp_chan_wait_req_len(gs_u64 handle) {
    BbpChannel *ch = (BbpChannel *)(uintptr_t)handle;
    if (atomic_load_explicit(&ch->state, memory_order_acquire) == BBP_STATE_REQ_READY) {
        return ch->req_len;
    }
    if (atomic_load_explicit(&ch->closed, memory_order_acquire) ||
        atomic_load_explicit(&ch->cancelled, memory_order_acquire)) return -1;
    uint64_t spin = ch->spin_ticks;
    if (spin > 0) {
        uint64_t deadline = bbp_spin_now() + spin;
        for (;;) {
            for (int i = 0; i < 16; i++) {
                if (atomic_load_explicit(&ch->state, memory_order_acquire) == BBP_STATE_REQ_READY) {
                    return ch->req_len;
                }
                if (atomic_load_explicit(&ch->closed, memory_order_acquire) ||
                    atomic_load_explicit(&ch->cancelled, memory_order_acquire)) return -1;
                bbp_cpu_relax();
            }
            if ((int64_t)(bbp_spin_now() - deadline) >= 0) break;
        }
    }
    pthread_mutex_lock(&ch->mu);
    atomic_store_explicit(&ch->worker_waiting, 1, memory_order_release);
    atomic_thread_fence(memory_order_seq_cst);
    gs_i64 len = -1;
    while (atomic_load_explicit(&ch->state, memory_order_acquire) != BBP_STATE_REQ_READY) {
        if (atomic_load_explicit(&ch->closed, memory_order_acquire) ||
            atomic_load_explicit(&ch->cancelled, memory_order_acquire)) {
            len = -1;
            goto done;
        }
        pthread_cond_wait(&ch->cond_worker, &ch->mu);
    }
    len = ch->req_len;
done:
    atomic_store_explicit(&ch->worker_waiting, 0, memory_order_release);
    pthread_mutex_unlock(&ch->mu);
    return len;
}

static uint8_t bbp_chan_req_is_restore(gs_u64 handle) {
    BbpChannel *ch = (BbpChannel *)(uintptr_t)handle;
    return (ch->req_len >= 7 && memcmp(ch->req_buf, "RESTORE", 7) == 0) ? 1 : 0;
}

static void bbp_chan_take_req(gs_u64 handle, gs_rref out) {
    BbpChannel *ch = (BbpChannel *)(uintptr_t)handle;
    if (ch->req_len > 0) {
        gs_bld_append(out, ch->req_buf, ch->req_len);
    }
    atomic_store_explicit(&ch->state, BBP_STATE_WORKING, memory_order_release);
}

static void bbp_chan_skip_req(gs_u64 handle) {
    BbpChannel *ch = (BbpChannel *)(uintptr_t)handle;
    atomic_store_explicit(&ch->state, BBP_STATE_WORKING, memory_order_release);
}

static void bbp_chan_worker_exited(gs_u64 handle, uint8_t ok, sl_u8 reason) {
    BbpChannel *ch = (BbpChannel *)(uintptr_t)handle;
    pthread_mutex_lock(&ch->mu);
    if (!ok) {
        ch->aborted = 1;
        if (reason.len > 0) {
            ch->abort_buf = (uint8_t *)malloc((size_t)reason.len);
            if (ch->abort_buf) {
                memcpy(ch->abort_buf, reason.data, (size_t)reason.len);
                ch->abort_len = reason.len;
            }
        }
    }
    atomic_store_explicit(&ch->worker_exited, 1, memory_order_release);
    int st = atomic_load_explicit(&ch->state, memory_order_acquire);
    if (st != BBP_STATE_REP_READY) {
        atomic_store_explicit(&ch->state, BBP_STATE_EXITED, memory_order_release);
    }
    pthread_cond_broadcast(&ch->cond_rust);
    pthread_mutex_unlock(&ch->mu);
    bbp_chan_release(handle);
}
