# Persistent collection edit benchmarks

Repeatable Node benchmarks for persistent collection edit chains (short and long)
against handwritten variadics, transients, and `shadow-cljs` (`light-cljs-1264`,
`collection-edit-fusion` group).

One portable ClojureScript source, `src/persistent_edits/main.cljs`, defines 46
cases across:
- **Array maps (`<= 8` entries):** 3-step and 6-step `assoc` chains, 6->10 key
  promotion, 3-key `dissoc`, mixed `assoc`/`dissoc`/`update` (rotating input
  and inline literal), single-use `let` chains, `cond->` (mixed, mostly-taken,
  and mostly-skipped), and repeated-key updates. Use `--cases amap-repeat-key`
  for the rotating input and four increments on a private literal alongside
  equivalent variadic and transient edits.
- **Persistent HAMTs (64 keys):** 3-pair and 8-pair `assoc`, 4-key `dissoc`,
  and mixed `assoc`/`dissoc`/`update`.
- **Nested maps:** sibling `assoc-in` paths on rotating inputs, an inline
  literal, a single-use `let` chain with intervening bindings, and conditional
  `cond->` `assoc-in` (mostly-taken and mostly-skipped). Use
  `--cases assoc-in-sibling-3` or `--cases assoc-in-cond-3`.
- **Persistent vectors:** 3-item (in-tail) and 8-item (crossing 32-element tail)
  `conj`, plus 4-index `assoc` across trie and tail.

A companion canary, `src/persistent_edits/no_edits.cljs`, contains no eligible
edit chains so runtime slicing overhead is tracked directly in raw, gzip, and
Brotli bytes.

For conditional edits, `amap-cond-4-chain` rotates through existing maps and
serves as a control. The mostly-taken and mostly-skipped cases construct a
fresh input per iteration. All guards pass on seven of eight iterations or
one of eight, respectively. The flat cases use a map literal with dynamic
values. The nested cases use `array-map` at every level so a skipped result
cannot expose a pooled ancestor to a later iteration.

## Commands

```sh
# Build release binary first
cargo build --locked --release --bin light-cljs

# Full head-to-head run (light-cljs vs shadow-cljs + separate instrumentation)
bb benchmarks/persistent-edits/run.bb --light target/release/light-cljs

# Compare a branch binary against the recorded baseline
bb benchmarks/persistent-edits/run.bb --light target/release/light-cljs \
  --baseline benchmarks/persistent-edits/baseline.edn

# Quick subset check (light-only, scaled iterations)
bb benchmarks/persistent-edits/run.bb --light target/release/light-cljs \
  --cases amap-assoc-3,hamt-assoc-8 --runs 3 --rounds 3 --scale 0.25 --skip-shadow

# Runner unit tests (no builds)
bb benchmarks/persistent-edits/test.bb
```

## Method

- **Observable results:** every case folds edited values and counts into a
  numeric checksum. `run.bb` fails if any run, compiler, or instrumentation pass
  disagrees on a checksum.
- **Separation of timing and instrumentation:** timed runs execute unmodified
  `:advanced` outputs (`run-light.mjs` / `out/shadow.js`) with zero hooks.
  Allocation bytes/op (`measure-alloc.mjs` under `node --expose-gc
  --max-semi-space-size=128`) and structural copy counts (`measure-copies.mjs`
  on a temporary copy of light-cljs `:profile`) run in separate Node processes
  using finite differences `(M(2K) - M(K)) / K` so outside-the-loop fixture setup
  cancels out.
- **Recorded baseline:** see [`baseline.md`](baseline.md) and [`baseline.edn`](baseline.edn).

## Repeated-key updates (light-cljs-1274)

On December 16, 2026, we compared release builds of `323eb2ad1` and
`a723d2121` on a virtual Apple M3 Ultra with 24 CPUs and 32 GiB of RAM,
macOS 15.7.3, Node 26.12.1 and shadow-cljs 3.5.3. Both compilers used
the same 46-case source. Build each with `cargo build --locked --release`,
save the binaries as `$BASE` and `$NEW`, then run from the newer checkout.

```sh
bb benchmarks/persistent-edits/run.bb --light "$BASE" --light-commit 323eb2ad1 \
  --cases amap-repeat-key --skip-shadow --out target/repeat-base
bb benchmarks/persistent-edits/run.bb --light "$NEW" --light-commit a723d2121 \
  --cases amap-repeat-key --baseline target/repeat-base.edn --out target/repeat-fast
bb benchmarks/edit-analysis/run.bb --baseline-bin "$BASE" --light "$NEW" \
  --shapes repeated-keys,large-no-match --sizes 1024,2048,4096 --runs 5 --out target/edit-fast
```

Four increments on a private literal took 13.9 ns/op (13.3–14.4) versus
108.5 (102.4–112.8) before fusion. The handwritten variadic and transient
versions took 79.9 and 56.7 ns/op. The shadow-cljs chain took 110.8 ns/op.
All checksums matched across five runs of five rounds. The allocation proxy
fell from 640 to 128 B/op. The instrumented build counted one array map
and zero backing slices, down from five maps and four slices. The rotating
input retained all four slices and took 89.5 vs 91.0 ns/op. Median startup
over nine processes was 60.3 vs 59.5 ms with overlapping ranges.

The compile benchmark alternates binaries and checks cache reuse. None of
the 18 series showed a systematic regression. Its repeated-key fixture
starts from an unknown receiver, so we also measured 7,200 eligible functions
in a 50,401-line namespace. Generate that input with Babashka.

```sh
mkdir -p target/eligible
bb -e '(println "(ns eligible)")
       (doseq [i (range 7200)]
         (println (str "(defn f" i " [x]\n  (-> {:a x :b " i "}"
                       (apply str (repeat 4 "\n      (update :a inc)"))
                       "))\n(set! (.-f" i " js/globalThis) f" i ")")))' \
  > target/eligible/eligible.cljs
echo '(ns runner (:require [eligible])) (js/console.log 0)' > target/eligible/runner.cljs
"$NEW" compile --esm --entry runner --source-paths target/eligible --optimize advanced \
  --elide-asserts --stats --cache-dir target/new-cache > target/runner.js
```

Use separate caches for each binary. Prime each cache once, then alternate
order for five rounds. Each round runs cold (`--no-cache`), warm and after
changing only the number in `runner.cljs`. All warm builds reused output
and each incremental build had one cache miss.

| Median, base → candidate | Wall ms (IQR) | Preparation ms | Peak MiB |
| --- | ---: | ---: | ---: |
| Cold | 3528 (187) → 3448 (235) | 86 → 99 | 401 → 410 |
| Warm | 93 (3) → 92 (4) | 0 → 0 | 151 → 151 |
| Incremental | 247 (11) → 231 (12) | 74 → 86 | 171 → 189 |

On this dense fixture, preparation and peak memory increased even though
incremental wall time fell. The first version with a local per increment
took 282 ms vs 236 ms for incremental builds. Emitting individual arithmetic
operations for short runs of private `inc` and `dec` removed that slowdown.
The separate repeated-key compile benchmark flagged noisy cold RSS at
4,096 steps. Nine further interleaved cold runs measured a 0.5% decrease.

| Advanced output | gzip bytes, base → candidate | Brotli bytes, base → candidate |
| --- | ---: | ---: |
| Penpot port | 2,110,761 → 2,110,761 | 1,602,811 → 1,602,811 |
| Generated 200k | 587,172 → 587,172 | 312,973 → 312,973 |
| Eligible 50k | 95,688 → 81,216 | 46,305 → 36,335 |
| Persistent edits | 35,507 → 35,514 | 31,117 → 31,101 |
| No edits | 5,244 → 5,244 | 4,723 → 4,723 |
| Total | 2,834,372 → 2,819,907 | 1,997,929 → 1,987,943 |

For the first three rows, use `compile --esm --optimize advanced --elide-asserts
--no-cache --stats` and compress stdout with `gzip -9nc` and `brotli -q 11 -c`.
Use `--entry eligible --source-paths target/eligible` for the synthetic case.
For the other two add `--macro-memory-limit 4000000000` and one
`--source-paths` per root. The generated project uses seed 42, 200,000 lines,
`workload.main` and roots `src` and `macros`. Penpot uses `app.main` and
`research/penpot-port/{src,vendor,compat}` with `--warnings` on both builds
because of undeclared Vars in vendored libraries. Both applications produced
byte-identical output. These two comparisons measure size only.
