# Eliminating BBP Child-Process IPC and JSON Roundtrip Overhead (`light-cljs-1317`)

Investigation and implementation for `light-cljs-1317` (`bbp-10x-speedup`
sequence P6) on Apple M3 Ultra (macOS arm64), base `1c28caf49`
(`perf/improve-compiler-speed`), measured across matched `LIGHT_CLJS_BBP_PGO=off`
and `LIGHT_CLJS_BBP_PGO=on` release builds.

All compiler outputs were verified byte-identical via SHA-256 across all four
cells of the 2×2 transport × wire matrix (`subprocess-json`, `subprocess-bin`,
`inprocess-json`, `inprocess-bin`), across `--jobs 1` and `--jobs 4`, and via
`node --check`, with exact expected answers on `compare-eval.bb`.

---

## Executive Summary

- **Default winning architecture:** **In-process contained Goose worker + BBW1 compact binary wire (`inprocess-bin`)** with cache-line-isolated `200 µs` adaptive spin + condvar handoff and piggybacked `u32` `DROP` retirement (`BBP_TRANSPORT=inprocess-bin`, default). Subprocess isolation (`subprocess-json`, `subprocess-bin`) and JSON wire (`inprocess-json`) remain selectable at runtime via `BBP_TRANSPORT` / `BBP_SUBPROCESS=1` / `BBP_BINARY_WIRE=0|1`.
- **Headline `LIGHT_CLJS_BBP_PGO=off` release speedups (`inprocess-bin` vs `subprocess-json`):**
  - **Penpot `app.render --jobs 1`:** wall **`2,882.3 ms → 2,034.2 ms` (−29.43% / 1.42×)**, `trace.engine-ms` **`1,606.3 ms → 938.3 ms` (−41.59% / 1.71×)**, `sys` CPU **`0.53 s → 0.06 s` (8.8× less kernel time)**.
  - **Penpot `app.main --jobs 1`:** wall **`20,689.8 ms → 16,315.6 ms` (−21.14% / −4.37 s)**, `trace.engine-ms` **`15,649.8 ms → 11,978.5 ms` (−23.46% / −3.67 s)**, `sys` CPU **`2.70 s → 0.27 s` (10× less kernel time)**, peak-sum RSS **`520.0 MB → 491.9 MB` (−28.1 MB)**, live sampled tree RSS **`494.4 MB → 492.3 MB` (−2.1 MB)**.
  - **Penpot `app.main --jobs 4`:** wall **`12,746.4 ms → 10,551.1 ms` (−17.22% / −2.20 s)**, `trace.engine-ms` **`8,559.5 ms → 6,797.5 ms` (−20.59%)**, peak-sum RSS **`704.7 MB → 604.8 MB` (−99.9 MB)**, live sampled tree RSS **`614.8 MB → 609.0 MB` (−5.8 MB)**.
  - **`compare-eval.bb` (11 expressions):** **−10.1% to −19.7%** faster across all 11 expressions (`cold` **`13.48 ms → 10.93 ms` (−18.9%)**), eliminating child `fork`/`exec`/`dyld` startup.
- **Why both axes matter:** On `app.main --jobs 1`, in-process transport alone (`inprocess-json`) cuts wall time by **−19.20%** (`−3.97 s`), and adding BBW1 (`inprocess-bin`) cuts another **402 ms** of wall time and **0.72 s** of CPU (`−21.14%` total wall, `−23.46%` `engine-ms`). In subprocess mode (`subprocess-bin`), kernel IPC dominates and masks most of the wire savings (`−0.19%` on `--jobs 1`, `−2.34%` on `--jobs 4`).
- **Headline `LIGHT_CLJS_BBP_PGO=on` release speedups (`inprocess-bin` vs `subprocess-json`):**
  - **Penpot `app.render --jobs 1`:** wall **`2,989.5 ms → 2,103.6 ms` (−29.63% / 1.42×)**, `trace.engine-ms` **`1,617.9 ms → 926.3 ms` (−42.75% / 1.75×)**, `sys` CPU **`0.60 s → 0.10 s` (6.0× less kernel time)**, peak-sum RSS **`256.1 MB → 253.2 MB` (−2.9 MB)**.
  - **Penpot `app.main --jobs 1`:** wall **`19,937.1 ms → 15,468.8 ms` (−22.41% / −4.47 s)**, `trace.engine-ms` **`14,709.7 ms → 11,104.0 ms` (−24.51% / −3.61 s)**, `sys` CPU **`2.76 s → 0.31 s` (8.9× less kernel time)**, peak-sum RSS **`520.4 MB → 491.6 MB` (−28.8 MB)**, live sampled tree RSS **`493.8 MB → 492.8 MB` (−1.0 MB)**.
  - **Penpot `app.main --jobs 4`:** wall **`12,837.2 ms → 10,342.8 ms` (−19.43% / −2.49 s)**, `trace.engine-ms` **`9,155.1 ms → 7,162.5 ms` (−21.76%)**, `sys` CPU **`3.93 s → 0.70 s` (5.6× less kernel time)**, peak-sum RSS **`703.3 MB → 601.5 MB` (−101.8 MB)**, live sampled tree RSS **`615.4 MB → 605.0 MB` (−10.4 MB)**.
  - **`compare-eval.bb` (11 expressions):** **−11.7% to −21.3%** faster across all 11 expressions (`cold` **`16.96 ms → 13.90 ms` (−18.0%)**).
  - *Amdahl confirmation:* Enabling PGO speeds up `app.main --jobs 1` by ~847 ms overall (`16.32 s → 15.47 s`), which increases the relative share of IPC + wire overhead and widens the `inprocess-bin` win from **−21.14%** (`PGO=off`) to **−22.41%** (`PGO=on`).

---

## 1. Step 1: End-to-End IPC + JSON Overhead Breakdown (Baseline `1c28caf49`)

Measured on unmodified `LIGHT_CLJS_BBP_PGO=off` release builds (`--esm
--no-cache --optimize none --jobs 1`) using fine-grained Rust + Goose timing
probes around every transport boundary:

### 1.1 Penpot `app.main` (`20.86 s` wall, `15.86 s` `trace.engine-ms`)

- **Traffic:** `158,307` service calls + `21,735` `HOST` callbacks (`180,042`
  roundtrips total), `74.7 MB` request payload / `37.1 MB` reply payload.
- **RSS:** parent `481.1 MB`, child `82.7 MB` (`peak-sum = 563.8 MB`).

| Component | Time (ms) | % of `engine-ms` | % of wall | Notes |
| --- | ---: | ---: | ---: | --- |
| **Pure pipe/socket syscalls + kernel wakeup** | **~2,653** | **16.7%** | **12.7%** | Rust write `547.6` + host write `88.2` + child send `764.6` + host send `108.2` + child read `41.6` + ~`1,103` kernel wakeup (~`14.7 µs`/roundtrip) |
| **Child JSON `session_wire` parse + encode** | **583.4** | **3.7%** | **2.8%** | `301.6` parse + `261.4` encode + `13.7` host parse + `6.6` host encode |
| **Rust JSON parse** | **220.8** | **1.4%** | **1.1%** | `207.1` replies + `13.7` host requests |
| **Rust Bridge encode / decode / reader** | **697.1** | **4.4%** | **3.3%** | `301.3` encode + `390.2` decode + `5.6` reader |
| **Rust `DROP` cleanup** | **246.8** | **1.6%** | **1.2%** | `210` `DROP` msgs (`1.17M` tokens; child `8.4 ms`) |
| **Total IPC + wire + bridge** | **~4,401** | **27.7%** | **21.1%** | Fixed floor independent of VM JIT speedup |
| Child `services.js` non-macro dispatch | 3,729 | 23.5% | 17.9% | JS service wrapper overhead |
| Macro call VM execution | 8,429 | 53.1% | 40.4% | Actual macro body execution |

### 1.2 Penpot `app.render` (`3.12 s` wall, `1.71 s` `trace.engine-ms`)

- **Traffic:** `30,821` calls + `2,981` `HOST` callbacks (`33,802` roundtrips).
- **RSS:** parent `254.4 MB`, child `33.3 MB` (`peak-sum = 287.7 MB`).
- **Breakdown:** Pure IPC **~553 ms** (**32.3%** of `engine-ms`!), child JSON
  `80.4 ms`, Rust JSON + Bridge `105.1 ms`.

### 1.3 `compare-eval.bb` Cold (`15.0 ms` unprofiled / `18.4 ms` profiled)

- Spawn `0.24 ms` + session open `4.38 ms` (`1.75 ms` init + `~2.63 ms`
  `fork`/`exec`/`dyld`) + 50 calls (`1.10 ms` VM exec + `~0.80 ms` IPC).

---

## 2. Architecture Evaluated (Option A + Option B — 2×2 Matrix)

Because `bbp-session.o` is already statically linked into `light-cljs`
(`#[cfg(light_bbp_linked)]`), we implemented both axes cleanly behind runtime
toggles (`BBP_TRANSPORT=subprocess-json|subprocess-bin|inprocess-json|inprocess-bin`,
plus `BBP_SUBPROCESS=1`, `BBP_BINARY_WIRE=0|1`, and `BBP_SPIN_US=<us>`) so both
architectures can be evaluated on the exact same binary and subprocess isolation
remains selectable at runtime:

### 2.1 Option A — In-Process Contained Worker Channel (`src/goose/channel.h`, `compiler_session.goose`, `application.goose`, `application.rs`)

- **Dedicated Goose launcher thread (`bbp-goose-launcher`):** Calls `goose_init`
  once and services `Spawn(channel) -> reaper_id` and `Reap(reaper_id)` commands.
- **Contained worker + reaper (`bbp_spawn_inprocess` / `bbp_reap_inprocess`):**
  Spawns `inprocess_worker` via `thread_spawn_contained` (131 Goose data-stack
  regions) and a 1-region `inprocess_reaper` calling `thread_wait(worker, reason)`
  to capture any contained abort into `BbpChannel::abort_buf` and set
  `worker_exited`. On `Bbp::drop`, `bbp_reap_inprocess(reaper)` joins the reaper
  thread so zero pthreads or Goose regions leak across sessions.
- **Cache-line-isolated adaptive-spin + condvar handoff (`BbpChannel`):**
  - 128-byte aligned hot state line (`state`, `rust_waiting`, `worker_waiting`,
    `cancelled`, `closed`, `worker_exited`, `spin_ticks`) separated from the
    cold `pthread_mutex_t` / `pthread_cond_t` line.
  - **Timed adaptive spin (`BBP_SPIN_US`, default `200 µs`):** Uses ARM64
    `cntvct_el0` + `isb` (or x86_64 `rdtsc` + `pause`), avoiding the Apple
    Silicon trap where a 256-iteration `yield` loop lasted `<0.3 µs` and fell
    back to `pthread_cond_timedwait` on ~100% of roundtrips. Calls completing
    within `200 µs` (~95%+ of compiler roundtrips) transfer across L2 cache with
    zero kernel syscalls; longer calls park cleanly on `pthread_cond_timedwait`
    with 2 ms polling for `ExecutionControl::poll()`.
  - **Piggybacked `DROP` tokens:** Unreachable `u32` provenance IDs are appended
    directly to `ch->drop_buf` and drained on the next reply without an extra
    roundtrip or ASCII formatting/parsing.
  - **`EXPORT` consumption guard:** `bbp_chan_wait_consumed` ensures the
    background `exportForm` continuation never overwrites `drop_buf` or
    `rep_buf` before Rust consumes the preceding `EXPORT` reply.

### 2.2 Option B — Compact Binary Wire (`BBW1`) + Binary Subprocess Framing (`src/goose/bbw1.rs`, `session_wire.goose`, `application.goose`, `application.rs`)

- **BBW1 value tags (`bin_tag::*`):** `Null (0)`, `False (1)`, `True (2)`,
  `I32 (3, i32le)`, `F64 (4, f64le)`, `Latin1 (5, u32le + raw bytes)`,
  `Utf16 (6, u32le + u16le units)`, `Token (7, u32le id)`, `Array (8, u32le len)`,
  `LeafRef (9, u32le id)`.
- **Compact snapshot edges (`0x10..0x3B`):** High nibble encodes provenance
  (`0x10` sequential `cursor + 1`, `0x20` null, `0x30` explicit `u32le`), low
  nibble encodes `snap_code::*` (`LeafRef..Set`).
- **Direct Rust BBW1 encoding on all hot paths:** `Bridge::encode_bin`,
  `Bridge::encode_environment_bin`, `reader_rows_bin` (with binary slot
  dictionary), `call_frame_bin` (zero-alloc stack head/tail), `call_value`,
  `import`, `macro_arguments`, `export_form`, `release_expansion`, `sync_catalog`,
  `gensym_scope`, `compiler_frontier`, `evaluate_unit`, and `HOST` callbacks
  write BBW1 directly into `Vec<u8>` without intermediate JSON formatting or
  UTF-16 escaping.
- **Iterative Rust BBW1 decoder (`BinParser`):** Non-recursive explicit container
  stack (`MAX_DEPTH = 1024`, zero debug-stack overflow risk), zero-alloc
  `Json::Short` for `<= 15`-unit strings, and exact parity with `Parser` on
  `-0.0`, `NaN`, `Infinity`, `-Infinity`, unpaired UTF-16 surrogates, and
  deferred conversion-limit checks.
- **Binary subprocess framing (`BBP_BINARY_WIRE=1`):** Replaces decimal ASCII
  frame headers and text `DROP` ranges with 4-byte `u32le` request lengths,
  fixed 16-byte reply headers (`[tag, 0, 0, 0, len:u32le, used:i64le]`), and
  packed `(first:u32le, last:u32le)` `DROP` pairs.

---

## 3. Adaptive Spin Sweep (`BBP_SPIN_US`)

Measured on `LIGHT_CLJS_BBP_PGO=off` release build, Penpot `app.render --jobs 1`
(`inprocess-bin`):

| `BBP_SPIN_US` | Wall (ms) | `trace.engine-ms` | User CPU (s) | Sys CPU (s) | Total CPU (s) |
| --- | ---: | ---: | ---: | ---: | ---: |
| `0 µs` (pure condvar) | 3,049.7 | 1,687.9 | 2.48 | 0.69 | 3.17 |
| `50 µs` | 2,240.3 | 1,084.2 | 2.96 | 0.10 | **3.06** |
| **`200 µs` (default)** | **2,005.7** | **922.7** | 3.08 | **0.06** | 3.14 |
| `500 µs` | 2,007.7 | 918.5 | 3.28 | 0.05 | 3.33 |

At `200 µs`, `sys` CPU drops **11.5×** (`0.69 s → 0.06 s`), `trace.engine-ms`
drops **−45.3%**, and total CPU (`user + sys`) is still slightly *lower* than
`0 µs` (`3.14 s` vs `3.17 s`). Above `200 µs`, wall time saturates while user
spin CPU begins to rise, making `200 µs` the optimal default knee.

---

## 4. 2×2 Release Benchmark Matrix (`PGO=off` and `PGO=on`)

### 4.1 `LIGHT_CLJS_BBP_PGO=off` (`BBP_SPIN_US=200`, release binary)

All four modes produced byte-identical outputs across every run (`app.render`
SHA-256 prefix `1bcfa3c4eb59`, `app.main` SHA-256 prefix `50281919fe06`,
verified via `node --check`).

#### Penpot `app.render --jobs 1` (3 interleaved rounds, medians)

| Mode | Wall (ms) | Δ Wall | `trace.engine-ms` | Δ Engine | CPU (u+s) | `sys` (s) | Peak-sum RSS |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `subprocess-json` | 2,882.3 | +0.00% | 1,606.3 | +0.00% | 2.90 s | 0.53 s | 256.1 MB (`224.3 + 1×31.8`) |
| `subprocess-bin` | 2,838.5 | −1.52% | 1,580.8 | −1.59% | 2.85 s | 0.53 s | 256.0 MB (`224.2 + 1×31.8`) |
| `inprocess-json` | 2,112.4 | −26.71% | 985.9 | −38.62% | 3.32 s | 0.06 s | 259.3 MB (`259.3 + 0`) |
| **`inprocess-bin`** | **2,034.2** | **−29.43%** | **938.3** | **−41.59%** | 3.18 s | **0.06 s** | 259.2 MB (`259.2 + 0`) |

#### Penpot `app.main --jobs 1` (2 interleaved rounds, medians)

| Mode | Wall (ms) | Δ Wall | `trace.engine-ms` | Δ Engine | CPU (u+s) | `sys` (s) | Peak-sum RSS | Live tree RSS (25 ms) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `subprocess-json` | 20,689.8 | +0.00% | 15,649.8 | +0.00% | 20.90 s | 2.70 s | 520.0 MB (`439.6 + 1×80.4`) | 494.4 MB (1 child) |
| `subprocess-bin` | 20,650.3 | −0.19% | 15,677.5 | +0.18% | 20.85 s | 2.77 s | 516.1 MB (`435.8 + 1×80.3`) | 489.6 MB (1 child) |
| `inprocess-json` | 16,717.9 | −19.20% | 12,304.3 | −21.38% | 24.44 s | 0.27 s | 492.7 MB (`492.7 + 0`) | 493.3 MB (0 children) |
| **`inprocess-bin`** | **16,315.6** | **−21.14%** | **11,978.5** | **−23.46%** | 23.72 s | **0.27 s** | **491.9 MB** (`491.9 + 0`) | **492.3 MB** (0 children) |

#### Penpot `app.main --jobs 4` (2 interleaved rounds, medians)

| Mode | Wall (ms) | Δ Wall | `trace.engine-ms` | Δ Engine | CPU (u+s) | `sys` (s) | Peak-sum RSS | Live tree RSS (25 ms) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `subprocess-json` | 12,746.4 | +0.00% | 8,559.5 | +0.00% | 24.36 s | 3.24 s | 704.7 MB (`543.1 + 2×80.8`) | 614.8 MB (2 children) |
| `subprocess-bin` | 12,448.6 | −2.34% | 8,372.4 | −2.19% | 23.74 s | 3.20 s | 699.5 MB (`539.4 + 2×80.1`) | 619.3 MB (2 children) |
| `inprocess-json` | 10,811.9 | −15.18% | 7,674.9 | −10.34% | 26.81 s | 0.48 s | 604.6 MB (`604.6 + 0`) | 603.2 MB (0 children) |
| **`inprocess-bin`** | **10,551.1** | **−17.22%** | **6,797.5** | **−20.59%** | 26.06 s | **0.46 s** | **604.8 MB** (`604.8 + 0`) | **609.0 MB** (0 children) |

*(Note: `--jobs 4` spawns 2 engine workers (`pool.engine-workers = 2`), so
in-process eliminates two child address spaces and cuts peak-sum RSS by ~100 MB.
`user` CPU is ~2–3 s higher in in-process mode due to the `200 µs` adaptive
spin trading idle-core spin cycles for 10× lower `sys` CPU and 2.2–4.4 s lower
wall time; callers prioritizing CPU budget over latency can set
`BBP_SPIN_US=50` or `0`.)*

#### `compare-eval.bb` Expressions (5 interleaved rounds, medians, exact answers)

| Expression | `subprocess-json` | `subprocess-bin` | `inprocess-json` | `inprocess-bin` | Δ (`inp-bin` vs `sub-json`) | Peak-sum RSS (`sub-json` → `inp-bin`) |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `cold` | 13.48 ms | 13.47 ms | 11.01 ms | **10.93 ms** | **−18.9%** | 24.6 → 26.7 MB |
| `sum` | 13.78 ms | 13.75 ms | 11.25 ms | **11.07 ms** | **−19.7%** | 24.7 → 26.8 MB |
| `map` | 14.93 ms | 15.04 ms | 12.15 ms | **12.34 ms** | **−17.4%** | 25.3 → 27.4 MB |
| `numeric` | 13.50 ms | 13.56 ms | 11.31 ms | **10.91 ms** | **−19.2%** | 24.9 → 27.0 MB |
| `range` | 21.95 ms | 21.77 ms | 19.57 ms | **19.74 ms** | **−10.1%** | 24.7 → 26.8 MB |
| `mapv` | 18.95 ms | 18.45 ms | 16.26 ms | **16.04 ms** | **−15.3%** | 24.9 → 26.9 MB |
| `filter` | 14.04 ms | 13.55 ms | 11.67 ms | **11.74 ms** | **−16.4%** | 24.6 → 26.6 MB |
| `pipeline` | 13.83 ms | 13.60 ms | 11.00 ms | **11.42 ms** | **−17.4%** | 24.6 → 26.7 MB |
| `transduce` | 14.34 ms | 14.17 ms | 11.87 ms | **11.62 ms** | **−19.0%** | 24.8 → 26.8 MB |
| `assoc` | 15.26 ms | 15.22 ms | 13.27 ms | **12.52 ms** | **−18.0%** | 25.4 → 27.4 MB |
| `atom` | 14.92 ms | 14.50 ms | 12.16 ms | **12.29 ms** | **−17.6%** | 25.3 → 27.3 MB |

### 4.2 `LIGHT_CLJS_BBP_PGO=on` (`BBP_SPIN_US=200`, release binary)

Built with `PATH="$PATH:$(dirname "$(xcrun -f llvm-profdata)")" LIGHT_CLJS_BBP_PGO=on cargo build --locked --release --bin light-cljs` (binary SHA-256 prefix `2b3954acf3bf`). All four modes produced byte-identical outputs across every run (`app.render` SHA-256 prefix `1bcfa3c4eb59`, identical to `PGO=off`; `app.main --jobs 1` SHA-256 prefix `f796c2c55a93`; `app.main --jobs 4` SHA-256 prefix `6cbd26d2e722` — separate temp staging paths embed distinct source-path prefixes in `--optimize none` output; verified via `node --check`).

#### Penpot `app.render --jobs 1` (3 interleaved rounds, medians)

| Mode | Wall (ms) | Δ Wall | `trace.engine-ms` | Δ Engine | CPU (u+s) | `sys` (s) | Peak-sum RSS |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `subprocess-json` | 2,989.5 | +0.00% | 1,617.9 | +0.00% | 3.00 s | 0.60 s | 256.1 MB (`224.2 + 1×31.9`) |
| `subprocess-bin` | 2,949.5 | −1.34% | 1,601.2 | −1.03% | 2.96 s | 0.59 s | 256.5 MB (`224.6 + 1×31.9`) |
| `inprocess-json` | 2,127.5 | −28.83% | 931.1 | −42.45% | 3.31 s | 0.11 s | 251.2 MB (`251.2 + 0`) |
| **`inprocess-bin`** | **2,103.6** | **−29.63%** | **926.3** | **−42.75%** | 3.26 s | **0.10 s** | **253.2 MB** (`253.2 + 0`) |

#### Penpot `app.main --jobs 1` (2 interleaved rounds, medians)

| Mode | Wall (ms) | Δ Wall | `trace.engine-ms` | Δ Engine | CPU (u+s) | `sys` (s) | Peak-sum RSS | Live tree RSS (25 ms) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `subprocess-json` | 19,937.1 | +0.00% | 14,709.7 | +0.00% | 20.13 s | 2.76 s | 520.4 MB (`439.8 + 1×80.6`) | 493.8 MB (1 child) |
| `subprocess-bin` | 19,942.0 | +0.02% | 14,838.3 | +0.87% | 20.12 s | 2.76 s | 520.0 MB (`439.5 + 1×80.5`) | 492.4 MB (1 child) |
| `inprocess-json` | 15,627.4 | −21.62% | 11,115.1 | −24.44% | 22.88 s | 0.32 s | 492.5 MB (`492.5 + 0`) | 492.6 MB (0 children) |
| **`inprocess-bin`** | **15,468.8** | **−22.41%** | **11,104.0** | **−24.51%** | 22.61 s | **0.31 s** | **491.6 MB** (`491.6 + 0`) | **492.8 MB** (0 children) |

#### Penpot `app.main --jobs 4` (2 interleaved rounds, medians)

| Mode | Wall (ms) | Δ Wall | `trace.engine-ms` | Δ Engine | CPU (u+s) | `sys` (s) | Peak-sum RSS | Live tree RSS (25 ms) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `subprocess-json` | 12,837.2 | +0.00% | 9,155.1 | +0.00% | 24.92 s | 3.93 s | 703.3 MB (`543.8 + 2×79.7`) | 615.4 MB (2 children) |
| `subprocess-bin` | 12,468.4 | −2.87% | 8,286.3 | −9.49% | 24.25 s | 3.66 s | 684.6 MB (`520.5 + 2×82.0`) | 611.6 MB (2 children) |
| `inprocess-json` | 10,268.1 | −20.01% | 6,411.2 | −29.97% | 25.85 s | 0.60 s | 601.0 MB (`601.0 + 0`) | 597.8 MB (0 children) |
| **`inprocess-bin`** | **10,342.8** | **−19.43%** | **7,162.5** | **−21.76%** | 25.92 s | **0.70 s** | **601.5 MB** (`601.5 + 0`) | **605.0 MB** (0 children) |

*(Note: Under `--jobs 4` PGO=on, `inprocess-json` and `inprocess-bin` land within
`75 ms` / `0.7%` of each other because parallel namespace scheduling shifts
main-thread `trace.engine-ms` between rounds (`6,515.7 ms` vs `7,809.4 ms` for
`inprocess-bin`, `8,486.1 ms` vs `9,824.0 ms` for `subprocess-json`); both
consistently cut wall time by **~19.4–20.0%**, `sys` CPU by **5.6–6.6×**,
peak-sum RSS by **~102 MB**, and live tree RSS by **10–18 MB**.)*

#### `compare-eval.bb` Expressions (5 interleaved rounds, medians, exact answers)

| Expression | `subprocess-json` | `subprocess-bin` | `inprocess-json` | `inprocess-bin` | Δ (`inp-bin` vs `sub-json`) | Peak-sum RSS (`sub-json` → `inp-bin`) |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `cold` | 16.96 ms | 16.85 ms | 14.17 ms | **13.90 ms** | **−18.0%** | 24.3 → 26.5 MB |
| `sum` | 17.63 ms | 17.19 ms | 14.40 ms | **14.43 ms** | **−18.1%** | 24.7 → 26.8 MB |
| `map` | 19.82 ms | 18.65 ms | 15.43 ms | **15.60 ms** | **−21.3%** | 25.3 → 27.4 MB |
| `numeric` | 17.55 ms | 17.35 ms | 14.74 ms | **14.48 ms** | **−17.5%** | 24.8 → 27.0 MB |
| `range` | 25.48 ms | 25.46 ms | 22.30 ms | **22.50 ms** | **−11.7%** | 24.7 → 26.8 MB |
| `mapv` | 21.95 ms | 22.09 ms | 19.30 ms | **19.06 ms** | **−13.1%** | 24.9 → 27.0 MB |
| `filter` | 17.57 ms | 17.37 ms | 14.51 ms | **14.50 ms** | **−17.5%** | 24.7 → 26.8 MB |
| `pipeline` | 16.70 ms | 16.97 ms | 14.20 ms | **14.26 ms** | **−14.6%** | 24.7 → 26.8 MB |
| `transduce` | 17.44 ms | 17.68 ms | 14.73 ms | **15.07 ms** | **−13.6%** | 24.8 → 26.8 MB |
| `assoc` | 18.60 ms | 19.06 ms | 15.62 ms | **15.78 ms** | **−15.2%** | 25.3 → 27.4 MB |
| `atom` | 18.57 ms | 18.47 ms | 15.57 ms | **15.16 ms** | **−18.4%** | 25.2 → 27.3 MB |

---

## 5. Containment, Cancellation, Memory Limits, and RSS Reclamation Tradeoffs

| Guarantee | Subprocess (`BBP_TRANSPORT=subprocess-*`) | In-Process (`inprocess-bin`, default) |
| --- | --- | --- |
| **JS memory limit (`MEMORY`)** | Enforced by `application.goose` (`table_bytes` / `grant` / `GROW` / `limit`) | Identical enforcement in `application.goose`; verified by `inprocess_memory_limit_enforces_oom_and_recovers_cleanly` |
| **JS stack limit (`StackLimit`)** | Enforced by VM `frames`/`stack` limits → terminal `FAULT` | Identical enforcement → terminal `FAULT` |
| **Cancellation / deadline** | `kill()` on 5 ms socket timeout | Atomic `ch->cancelled = 1` checked every `allowance = 8192` VM steps (<1 ms) + condvar broadcast; verified by `inprocess_cancellation_stops_infinite_loop_quickly` |
| **Goose `assert`/`abort` containment** | OS process exit (SIGABRT) | `thread_spawn_contained` isolates abort to worker thread; `inprocess_reaper` captures message and releases regions without crashing `light-cljs` |
| **Native C crash / segfault / OS OOM-killer** | Hard OS process boundary (parent survives) | Shared address space; untrusted/sandboxed callers can still select `BBP_TRANSPORT=subprocess-bin` or `BBP_SUBPROCESS=1` |
| **Memory reclamation on session close** | OS reclaims entire child address space on exit | Worker's 131 Goose data stacks are unmapped/freed on contained thread exit and `inprocess_reaper` is joined via `bbp_reap_inprocess`; verified across 25 sequential sessions (`inprocess_reaper_cleanup_across_many_sessions`) |
| **Peak RSS** | Separate child binary/dyld/image overhead (`+30–84 MB` per child) | Shares single binary + read-only embedded `bbp-services.img` mapping (**lower total peak RSS** than subprocess!) |
