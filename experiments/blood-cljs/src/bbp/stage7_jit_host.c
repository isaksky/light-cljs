#include "blood_bbp_jit.h"

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

static uint64_t now_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ULL + (uint64_t)ts.tv_nsec;
}

static int run_mode(uint32_t mode) {
    uint8_t buf[65536];
    int64_t n = blood_bbp_stage7w_run(mode, buf, sizeof(buf));
    if (n <= 0) {
        if (n == 0 && blood_last_trap_code() != 0) {
            fprintf(stderr, "blood trap %d: %s\n", blood_last_trap_code(),
                    blood_last_trap_msg() ? blood_last_trap_msg() : "unknown");
        } else if (n < 0) {
            fprintf(stderr, "stage7w run(%u) failed\n", mode);
        }
        return 1;
    }
    fwrite(buf, 1, (size_t)n, stdout);
    return 0;
}

static int run_bench(void) {
    static const char *names[5] = {
        "vm-loop-sum",
        "vm-loop-sum-1m",
        "vm-fib-rec",
        "vm-typed-array",
        "vm-ta-read-sum",
    };
    uint8_t gsp[65536];
    uint8_t out[1024];
    uint64_t best_ns[5] = {0};
    char checks[5][64];
    uint64_t tc = 0, tr = 0, ti = 0, tf = 0, tit = 0, te = 0, tre = 0, ts = 0;

    for (uint32_t id = 0; id < 5; id++) {
        int64_t glen = blood_bbp_stage7w_compile(id, gsp, sizeof(gsp));
        if (glen <= 0) {
            fprintf(stderr, "compile failed for %s\n", names[id]);
            return 1;
        }
        uint64_t best = UINT64_MAX;
        checks[id][0] = '\0';
        for (int iter = 0; iter < 5; iter++) {
            uint64_t t0 = now_ns();
            int64_t olen = blood_bbp_stage7w_bench_one(gsp, (size_t)glen, out, sizeof(out) - 1);
            uint64_t dt = now_ns() - t0;
            if (olen <= 0) {
                fprintf(stderr, "bench failed for %s (trap %d: %s)\n", names[id],
                        blood_last_trap_code(),
                        blood_last_trap_msg() ? blood_last_trap_msg() : "none");
                return 1;
            }
            out[olen] = '\0';
            if (dt < best) best = dt;
            if (iter == 0) {
                uint64_t c = 0, r = 0, ip = 0, fp = 0, it = 0, ex = 0, rt = 0, sk = 0;
                if (sscanf((const char *)out, "%63s %llu %llu %llu %llu %llu %llu %llu %llu",
                           checks[id], &c, &r, &ip, &fp, &it, &ex, &rt, &sk) == 9) {
                    tc += c; tr += r; ti += ip; tf += fp;
                    tit += it; te += ex; tre += rt; ts += sk;
                }
            }
        }
        best_ns[id] = best;
    }

    printf("INFO jit_stats compiled=%llu reused=%llu int_plans=%llu float_plans=%llu iters=%llu exits=%llu retries=%llu skipped=%llu\n",
           tc, tr, ti, tf, tit, te, tre, ts);
    for (int id = 0; id < 5; id++) {
        printf("BENCH %s %.3f %s\n", names[id], (double)best_ns[id] / 1000000.0, checks[id]);
    }
    return 0;
}

int main(int argc, char **argv) {
    if (argc < 2) {
        fprintf(stderr, "usage: blood_bbp_jit_host <stage7w-smoke|stage7w-parity|stage7w-bench>\n");
        return 2;
    }
    if (blood_thread_enter() != 0) {
        fprintf(stderr, "blood_thread_enter failed\n");
        return 1;
    }
    int rc = 2;
    if (strcmp(argv[1], "stage7w-parity") == 0) {
        rc = run_mode(0);
    } else if (strcmp(argv[1], "stage7w-smoke") == 0) {
        rc = run_mode(1);
    } else if (strcmp(argv[1], "stage7w-bench") == 0) {
        rc = run_bench();
    } else {
        fprintf(stderr, "unknown command: %s\n", argv[1]);
    }
    blood_thread_leave();
    return rc;
}
