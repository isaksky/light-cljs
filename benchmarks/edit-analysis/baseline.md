# Edit-analysis compile-time and scaling baseline

- Revision: `c123c6f86c18` (binary `light-cljs`, SHA-256 `4d81b3c347cd8a66...`)
- Machine: Apple M3 Ultra (Virtual) (VirtualMac2,1), 24 CPUs, 32 GiB, Mac OS X 15.7.3 (aarch64), babashka v1.13.230, 2026-12-13
- Flags: `--sizes 512,1024,2048,4096 --runs 5 --jobs 1 --scenarios cold,warm,incremental`
- 1-minute load average before builds: 4.10–5.10

## Cold, warm, and incremental measurements (medians and IQR)

| shape | size | lines | scenario | wall ms (IQR) | analysis ms (IQR) | prepare ms (IQR) | peak RSS MiB (IQR) |
| --- | ---: | ---: | --- | ---: | ---: | ---: | ---: |
| large-no-match | 512 | 1054 | cold | 24.4 (0.3) | 8.3 (0.1) | 2.3 (0.0) | 24.5 (0.1) |
| large-no-match | 1024 | 2078 | cold | 36.5 (0.2) | 17.4 (0.4) | 3.8 (0.1) | 31.5 (0.6) |
| large-no-match | 2048 | 4126 | cold | 67.1 (0.5) | 41.3 (0.6) | 7.2 (0.1) | 48.4 (15.0) |
| large-no-match | 4096 | 8222 | cold | 151.1 (0.9) | 111.3 (0.4) | 14.0 (0.6) | 86.8 (1.1) |
| large-no-match | 512 | 1054 | incremental | 23.1 (0.1) | 4.4 (0.1) | 2.1 (0.0) | 24.5 (0.0) |
| large-no-match | 1024 | 2078 | incremental | 33.3 (0.6) | 9.3 (0.5) | 3.8 (0.1) | 30.6 (0.1) |
| large-no-match | 2048 | 4126 | incremental | 56.0 (0.9) | 22.1 (0.2) | 7.2 (0.1) | 52.8 (0.8) |
| large-no-match | 4096 | 8222 | incremental | 111.4 (1.4) | 58.0 (0.4) | 13.6 (0.6) | 75.7 (0.5) |
| large-no-match | 512 | 1054 | warm | 2.8 (0.2) | 0.2 (0.0) | 0.0 (0.0) | 12.7 (0.1) |
| large-no-match | 1024 | 2078 | warm | 4.3 (0.2) | 0.4 (0.0) | 0.0 (0.0) | 16.9 (0.1) |
| large-no-match | 2048 | 4126 | warm | 7.1 (0.2) | 0.7 (0.0) | 0.0 (0.0) | 22.2 (0.0) |
| large-no-match | 4096 | 8222 | warm | 13.5 (0.1) | 1.4 (0.0) | 0.0 (0.0) | 33.7 (0.1) |
| late-escapes | 512 | 1056 | cold | 26.9 (0.4) | 8.7 (0.1) | 2.3 (0.2) | 28.6 (0.1) |
| late-escapes | 1024 | 2080 | cold | 40.5 (0.2) | 18.1 (0.2) | 3.9 (0.2) | 38.7 (0.0) |
| late-escapes | 2048 | 4128 | cold | 72.7 (1.4) | 41.8 (0.9) | 7.3 (0.1) | 63.0 (0.3) |
| late-escapes | 4096 | 8224 | cold | 173.4 (0.1) | 125.4 (0.6) | 14.3 (0.2) | 96.2 (0.0) |
| late-escapes | 512 | 1056 | incremental | 26.7 (0.4) | 4.6 (0.1) | 2.3 (0.0) | 27.4 (0.0) |
| late-escapes | 1024 | 2080 | incremental | 38.2 (0.6) | 9.5 (0.2) | 4.1 (0.1) | 35.5 (0.2) |
| late-escapes | 2048 | 4128 | incremental | 63.6 (0.5) | 22.0 (0.0) | 7.7 (0.4) | 66.2 (0.2) |
| late-escapes | 4096 | 8224 | incremental | 133.6 (1.0) | 64.6 (1.8) | 15.2 (0.1) | 94.5 (0.5) |
| late-escapes | 512 | 1056 | warm | 3.4 (0.1) | 0.3 (0.0) | 0.0 (0.0) | 14.2 (0.0) |
| late-escapes | 1024 | 2080 | warm | 5.5 (0.2) | 0.5 (0.0) | 0.0 (0.0) | 18.2 (0.0) |
| late-escapes | 2048 | 4128 | warm | 9.2 (0.1) | 0.8 (0.1) | 0.0 (0.0) | 23.7 (0.0) |
| late-escapes | 4096 | 8224 | warm | 17.5 (0.1) | 1.6 (0.0) | 0.0 (0.0) | 37.9 (0.1) |
| let-chains-unrelated-uses | 512 | 2082 | cold | 34.5 (0.3) | 14.0 (0.4) | 3.2 (0.0) | 30.8 (0.1) |
| let-chains-unrelated-uses | 1024 | 4130 | cold | 57.8 (0.8) | 31.2 (0.2) | 5.8 (0.2) | 41.5 (0.5) |
| let-chains-unrelated-uses | 2048 | 8226 | cold | 120.7 (0.4) | 80.9 (0.5) | 11.3 (0.1) | 88.0 (0.0) |
| let-chains-unrelated-uses | 4096 | 16418 | cold | 331.7 (4.2) | 266.0 (4.5) | 22.9 (0.4) | 131.2 (0.1) |
| let-chains-unrelated-uses | 512 | 2082 | incremental | 32.8 (0.6) | 7.4 (0.1) | 3.1 (0.2) | 32.9 (1.5) |
| let-chains-unrelated-uses | 1024 | 4130 | incremental | 52.6 (0.8) | 16.9 (0.4) | 6.0 (0.2) | 46.7 (0.2) |
| let-chains-unrelated-uses | 2048 | 8226 | incremental | 97.1 (0.7) | 42.1 (0.6) | 11.4 (0.2) | 72.3 (0.5) |
| let-chains-unrelated-uses | 4096 | 16418 | incremental | 229.5 (1.2) | 135.8 (1.3) | 22.6 (0.2) | 126.5 (0.9) |
| let-chains-unrelated-uses | 512 | 2082 | warm | 4.6 (0.2) | 0.5 (0.0) | 0.0 (0.0) | 16.9 (0.1) |
| let-chains-unrelated-uses | 1024 | 4130 | warm | 7.6 (0.2) | 0.6 (0.0) | 0.0 (0.0) | 20.8 (0.0) |
| let-chains-unrelated-uses | 2048 | 8226 | warm | 13.9 (0.2) | 1.3 (0.1) | 0.0 (0.0) | 33.4 (0.0) |
| let-chains-unrelated-uses | 4096 | 16418 | warm | 27.4 (0.7) | 2.8 (0.3) | 0.0 (0.0) | 51.9 (0.0) |
| many-independent-chains | 512 | 1438 | cold | 32.5 (0.2) | 12.5 (0.3) | 3.1 (0.1) | 35.3 (0.0) |
| many-independent-chains | 1024 | 2846 | cold | 53.6 (0.3) | 29.0 (0.2) | 5.5 (0.2) | 38.3 (0.1) |
| many-independent-chains | 2048 | 5662 | cold | 111.8 (1.1) | 76.7 (1.0) | 10.3 (0.2) | 72.5 (0.0) |
| many-independent-chains | 4096 | 11294 | cold | 279.9 (1.5) | 223.3 (0.9) | 20.6 (0.2) | 106.0 (0.1) |
| many-independent-chains | 512 | 1438 | incremental | 31.2 (0.3) | 6.6 (0.2) | 3.0 (0.0) | 30.1 (0.0) |
| many-independent-chains | 1024 | 2846 | incremental | 47.6 (0.8) | 15.6 (0.3) | 5.5 (0.0) | 43.1 (0.2) |
| many-independent-chains | 2048 | 5662 | incremental | 88.0 (0.8) | 39.5 (0.2) | 10.4 (0.3) | 63.7 (1.3) |
| many-independent-chains | 4096 | 11294 | incremental | 197.2 (1.5) | 115.4 (0.5) | 20.6 (0.2) | 104.2 (0.0) |
| many-independent-chains | 512 | 1438 | warm | 4.2 (0.2) | 0.4 (0.0) | 0.0 (0.0) | 15.3 (0.1) |
| many-independent-chains | 1024 | 2846 | warm | 6.4 (0.3) | 0.5 (0.0) | 0.0 (0.0) | 19.3 (0.0) |
| many-independent-chains | 2048 | 5662 | warm | 11.9 (0.1) | 1.1 (0.0) | 0.0 (0.0) | 28.0 (0.0) |
| many-independent-chains | 4096 | 11294 | warm | 21.0 (0.5) | 1.7 (0.1) | 0.0 (0.0) | 42.9 (0.1) |
| nested-calls | 512 | 62 | cold | 24.3 (0.3) | 6.5 (0.2) | 2.1 (0.1) | 26.6 (0.1) |
| nested-calls | 1024 | 94 | cold | 33.8 (0.4) | 12.7 (0.3) | 3.8 (0.1) | 33.1 (0.0) |
| nested-calls | 2048 | 158 | cold | 52.9 (0.4) | 24.7 (0.3) | 7.0 (0.0) | 50.5 (0.0) |
| nested-calls | 4096 | 286 | cold | 93.8 (1.7) | 51.1 (0.9) | 13.7 (0.1) | 82.9 (1.1) |
| nested-calls | 512 | 62 | incremental | 25.0 (0.4) | 3.5 (0.0) | 2.2 (0.1) | 27.4 (0.2) |
| nested-calls | 1024 | 94 | incremental | 33.2 (0.3) | 6.6 (0.2) | 3.9 (0.0) | 35.5 (0.1) |
| nested-calls | 2048 | 158 | incremental | 51.0 (0.5) | 13.7 (0.1) | 7.4 (0.1) | 51.7 (0.1) |
| nested-calls | 4096 | 286 | incremental | 84.5 (0.7) | 27.3 (0.3) | 13.7 (0.1) | 81.2 (0.5) |
| nested-calls | 512 | 62 | warm | 3.1 (0.1) | 0.2 (0.0) | 0.0 (0.0) | 12.8 (0.0) |
| nested-calls | 1024 | 94 | warm | 4.8 (0.2) | 0.5 (0.1) | 0.0 (0.0) | 16.8 (0.0) |
| nested-calls | 2048 | 158 | warm | 7.9 (0.2) | 0.7 (0.0) | 0.0 (0.0) | 21.6 (0.1) |
| nested-calls | 4096 | 286 | warm | 14.4 (0.2) | 1.6 (0.1) | 0.0 (0.0) | 33.3 (0.1) |
| repeated-keys | 512 | 1054 | cold | 25.6 (0.3) | 7.8 (0.0) | 2.2 (0.1) | 26.8 (0.0) |
| repeated-keys | 1024 | 2078 | cold | 37.1 (0.2) | 15.7 (0.5) | 3.7 (0.1) | 34.0 (0.1) |
| repeated-keys | 2048 | 4126 | cold | 64.9 (0.2) | 36.2 (0.1) | 7.2 (0.2) | 52.7 (0.5) |
| repeated-keys | 4096 | 8222 | cold | 148.6 (0.7) | 105.9 (0.8) | 13.4 (0.3) | 91.7 (0.1) |
| repeated-keys | 512 | 1054 | incremental | 25.9 (0.2) | 4.3 (0.1) | 2.1 (0.1) | 26.1 (0.0) |
| repeated-keys | 1024 | 2078 | incremental | 35.4 (0.2) | 8.5 (0.2) | 3.8 (0.1) | 34.6 (0.5) |
| repeated-keys | 2048 | 4126 | incremental | 57.6 (0.5) | 19.5 (0.3) | 7.2 (0.1) | 59.2 (0.0) |
| repeated-keys | 4096 | 8222 | incremental | 114.9 (0.7) | 54.5 (0.1) | 13.8 (0.2) | 86.8 (0.1) |
| repeated-keys | 512 | 1054 | warm | 3.5 (0.6) | 0.2 (0.0) | 0.0 (0.0) | 13.1 (0.0) |
| repeated-keys | 1024 | 2078 | warm | 4.9 (0.1) | 0.4 (0.0) | 0.0 (0.0) | 17.1 (0.1) |
| repeated-keys | 2048 | 4126 | warm | 8.5 (0.1) | 0.8 (0.0) | 0.0 (0.0) | 23.0 (0.1) |
| repeated-keys | 4096 | 8222 | warm | 15.7 (0.4) | 1.5 (0.1) | 0.0 (0.0) | 35.0 (0.1) |
| shared-path-prefixes | 512 | 1054 | cold | 31.5 (0.3) | 11.3 (0.1) | 3.2 (0.0) | 31.0 (1.1) |
| shared-path-prefixes | 1024 | 2078 | cold | 50.5 (0.5) | 24.0 (0.2) | 5.7 (0.3) | 50.9 (0.6) |
| shared-path-prefixes | 2048 | 4126 | cold | 94.4 (0.3) | 55.0 (0.2) | 11.2 (0.2) | 82.8 (2.1) |
| shared-path-prefixes | 4096 | 8222 | cold | 202.1 (3.1) | 136.9 (1.4) | 21.6 (0.8) | 118.9 (16.2) |
| shared-path-prefixes | 512 | 1054 | incremental | 31.9 (0.4) | 6.0 (0.1) | 3.2 (0.0) | 31.6 (0.1) |
| shared-path-prefixes | 1024 | 2078 | incremental | 49.5 (0.2) | 13.0 (0.4) | 6.0 (0.1) | 54.5 (0.3) |
| shared-path-prefixes | 2048 | 4126 | incremental | 88.8 (3.9) | 29.4 (1.4) | 11.5 (0.5) | 77.8 (0.1) |
| shared-path-prefixes | 4096 | 8222 | incremental | 170.0 (0.8) | 71.0 (1.0) | 22.2 (0.2) | 120.9 (0.1) |
| shared-path-prefixes | 512 | 1054 | warm | 5.0 (0.0) | 0.4 (0.1) | 0.0 (0.0) | 17.1 (0.0) |
| shared-path-prefixes | 1024 | 2078 | warm | 8.7 (0.5) | 0.7 (0.0) | 0.0 (0.0) | 22.9 (0.1) |
| shared-path-prefixes | 2048 | 4126 | warm | 15.2 (0.2) | 1.3 (0.0) | 0.0 (0.0) | 32.9 (0.0) |
| shared-path-prefixes | 4096 | 8222 | warm | 29.1 (0.1) | 1.9 (0.1) | 0.0 (0.0) | 48.4 (0.1) |

## Scaling exponents across doubled sizes (log-log slope; 1.0 = linear, 2.0 = quadratic)

| shape | scenario | wall exp | analysis exp | prepare exp | RSS exp | max prepare 2x ratio |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| nested-calls | cold | 0.65 | 0.99 | 0.90 | 0.55 | 1.96x |
| nested-calls | warm | 0.74 | 0.95 | - | 0.45 | - |
| nested-calls | incremental | 0.59 | 0.99 | 0.88 | 0.52 | 1.90x |
| let-chains-unrelated-uses | cold | 1.09 | 1.41 | 0.95 | 0.74 | 2.03x |
| let-chains-unrelated-uses | warm | 0.86 | 0.86 | - | 0.56 | - |
| let-chains-unrelated-uses | incremental | 0.93 | 1.39 | 0.95 | 0.65 | 1.98x |
| late-escapes | cold | 0.89 | 1.28 | 0.88 | 0.60 | 1.96x |
| late-escapes | warm | 0.78 | 0.79 | - | 0.46 | - |
| late-escapes | incremental | 0.77 | 1.26 | 0.91 | 0.63 | 1.97x |
| repeated-keys | cold | 0.84 | 1.25 | 0.88 | 0.60 | 1.95x |
| repeated-keys | warm | 0.73 | 0.97 | - | 0.47 | - |
| repeated-keys | incremental | 0.72 | 1.22 | 0.91 | 0.60 | 1.92x |
| shared-path-prefixes | cold | 0.89 | 1.20 | 0.92 | 0.65 | 1.96x |
| shared-path-prefixes | warm | 0.84 | 0.76 | - | 0.50 | - |
| shared-path-prefixes | incremental | 0.81 | 1.19 | 0.93 | 0.63 | 1.93x |
| many-independent-chains | cold | 1.04 | 1.39 | 0.91 | 0.57 | 2.00x |
| many-independent-chains | warm | 0.79 | 0.74 | - | 0.50 | - |
| many-independent-chains | incremental | 0.89 | 1.37 | 0.93 | 0.59 | 1.98x |
| large-no-match | cold | 0.88 | 1.25 | 0.87 | 0.61 | 1.94x |
| large-no-match | warm | 0.75 | 0.92 | - | 0.46 | - |
| large-no-match | incremental | 0.76 | 1.24 | 0.90 | 0.57 | 1.89x |

## Reproduction

```sh
cargo build --locked --release --bin light-cljs
bb benchmarks/edit-analysis/run.bb --sizes 512,1024,2048,4096 --runs 5 --out benchmarks/edit-analysis/baseline
# Compare a new candidate build against the recorded baseline:
bb benchmarks/edit-analysis/run.bb --compare benchmarks/edit-analysis/baseline.edn --out /tmp/edit-analysis-cand
# Interleaved A/B comparison on the same host (eliminates load/thermal drift):
bb benchmarks/edit-analysis/run.bb --baseline-bin /path/to/light-cljs-base --light target/release/light-cljs --out /tmp/edit-analysis-ab
# Deterministic zero-noise work-accounting guards (unit tests):
cargo test --locked --lib edit_analysis_work
```
