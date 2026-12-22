# Persistent collection edit baselines

light-cljs `c24906a7` (`light-cljs`, SHA-256 `bf4393d18bc2cf10...`), shadow-cljs 3.5.3, openjdk 25.0.2, Node v26.12.1, Clojure CLI version 1.12.7.1681, Babashka 1.13.230; Apple M3 Ultra (Virtual) (VirtualMac2,1), 24 CPUs, 32 GiB, macOS 15.7.3, 2026-12-13.
- Options: `--runs 5 --rounds 5 --startup-runs 9 --scale 1.0`
- Load average before timed runs: 6.22-8.55 (unreserved)
- Every timed, startup, and instrumented run verified identical observable checksums.


## Compressed bundle bytes

| build | light raw | light gzip | light brotli | shadow raw | shadow gzip | shadow brotli |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| bench (`:advanced`) | 133,251 | 34,394 | 30,090 | 124,074 | 26,664 | 22,485 |
| no-edits canary (`:advanced`) | 18,692 | 5,244 | 4,723 | 89,792 | 19,169 | 16,322 |

## Startup latency (fresh Node process)

| metric | light ms | light range | shadow ms | shadow range | light/shadow |
| --- | ---: | ---: | ---: | ---: | ---: |
| Node startup + module init | 61.2 | 56.3-69.7 | 62.6 | 55.2-85.4 | 0.98 |

## Steady-state throughput (uninstrumented timed runs)

| case | light ns/op | light range | shadow ns/op | shadow range | light/shadow |
| --- | ---: | ---: | ---: | ---: | ---: |
| amap-assoc-3-chain | 113.5 | 109.6-137.2 | 112.4 | 110.5-122.4 | 1.01 |
| amap-assoc-3-variadic | 102.3 | 98.2-131.1 | 133.9 | 127.8-139.5 | 0.76 |
| amap-assoc-3-transient | 77.2 | 72.3-140.5 | 99.3 | 98.8-107.5 | 0.78 |
| amap-assoc-6-chain | 252.0 | 236.3-300.6 | 224.1 | 222.5-232.1 | 1.12 |
| amap-assoc-6-variadic | 253.5 | 237.7-339.5 | 287.9 | 284.1-558.6 | 0.88 |
| amap-assoc-6-transient | 128.4 | 121.2-165.9 | 173.0 | 170.4-263.9 | 0.74 |
| amap-promote-4-chain | 429.7 | 412.3-567.2 | 649.7 | 646.4-1,048 | 0.66 |
| amap-promote-4-variadic | 424.1 | 415.7-471.9 | 666.4 | 661.3-900.4 | 0.64 |
| amap-promote-4-transient | 327.3 | 323.8-713.2 | 492.3 | 480.2-750.9 | 0.66 |
| amap-dissoc-3-chain | 125.2 | 122.1-144.5 | 194.7 | 190.8-245.2 | 0.64 |
| amap-dissoc-3-variadic | 119.1 | 117.6-142.8 | 212.2 | 208.6-234.8 | 0.56 |
| amap-dissoc-3-transient | 150.5 | 148.0-178.5 | 89.8 | 87.7-91.4 | 1.68 |
| amap-mixed-chain | 137.7 | 135.7-170.6 | 162.2 | 160.1-175.5 | 0.85 |
| amap-let-4-chain | 143.1 | 140.4-154.6 | 144.0 | 143.8-151.3 | 0.99 |
| amap-cond-4-chain | 108.6 | 105.9-116.9 | 109.8 | 109.2-117.4 | 0.99 |
| amap-repeat-key-chain | 82.2 | 78.9-87.3 | 106.7 | 105.1-117.2 | 0.77 |
| hamt-assoc-3-chain | 213.7 | 209.1-239.3 | 225.1 | 220.8-239.6 | 0.95 |
| hamt-assoc-3-variadic | 218.6 | 215.4-226.6 | 259.2 | 252.2-264.5 | 0.84 |
| hamt-assoc-3-transient | 206.7 | 202.8-231.0 | 187.3 | 183.6-189.2 | 1.10 |
| hamt-assoc-8-chain | 524.5 | 508.6-547.2 | 524.6 | 516.6-529.9 | 1.00 |
| hamt-assoc-8-variadic | 553.2 | 536.6-581.5 | 619.7 | 609.0-649.2 | 0.89 |
| hamt-assoc-8-transient | 441.5 | 435.6-463.7 | 388.8 | 367.6-397.7 | 1.14 |
| hamt-dissoc-4-chain | 253.0 | 245.6-259.6 | 301.1 | 293.6-319.5 | 0.84 |
| hamt-dissoc-4-variadic | 263.6 | 259.0-278.1 | 308.0 | 302.1-310.2 | 0.86 |
| hamt-dissoc-4-transient | 381.2 | 377.3-396.8 | 265.1 | 261.1-268.4 | 1.44 |
| hamt-mixed-chain | 254.7 | 253.8-259.0 | 306.4 | 294.8-325.9 | 0.83 |
| assoc-in-sibling-3-chain | 280.2 | 277.9-283.9 | 416.9 | 405.3-436.4 | 0.67 |
| vec-conj-3-chain | 55.0 | 52.8-56.8 | 62.4 | 59.6-63.2 | 0.88 |
| vec-conj-3-variadic | 53.4 | 50.2-54.4 | 73.8 | 70.6-78.8 | 0.72 |
| vec-conj-3-transient | 48.8 | 46.3-50.8 | 164.8 | 162.4-228.1 | 0.30 |
| vec-conj-8-chain | 225.0 | 219.5-231.9 | 206.4 | 203.9-220.9 | 1.09 |
| vec-conj-8-variadic | 219.3 | 214.2-242.3 | 234.7 | 229.5-261.7 | 0.93 |
| vec-conj-8-transient | 112.5 | 109.2-114.9 | 296.0 | 294.0-311.6 | 0.38 |
| vec-assoc-4-chain | 1,763 | 1,746-1,803 | 227.4 | 224.5-234.1 | 7.75 |
| vec-assoc-4-variadic | 1,788 | 1,764-1,826 | 269.2 | 267.2-280.5 | 6.64 |
| vec-assoc-4-transient | 1,899 | 1,883-1,915 | 521.0 | 510.1-533.7 | 3.64 |

## Allocation proxy and structural copy counts (separate un-timed passes)

V8 `B/op` uses `node --expose-gc --min-semi-space-size=64 --max-semi-space-size=64` with finite-difference `(alloc(2K) - alloc(K)) / K` and 0-GC verification on unmodified `:advanced` bundles. Structural counts (`slices`, `amap`, `hmap`, `trie`, `vec`, `trans`) come from a separate instrumented copy of light-cljs `:profile` (`--pseudo-names`).

| case | light B/op | shadow B/op | B ratio | slices | amap | hmap | trie | vec | trans |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| amap-assoc-3-chain | 952 | 552 | 1.73 | 3.00 | 3.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| amap-assoc-3-variadic | 1376 | 1040 | 1.32 | 3.00 | 3.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| amap-assoc-3-transient | 642 | 512 | 1.25 | 1.00 | 1.00 | 0.00 | 0.00 | 0.00 | 1.00 |
| amap-assoc-6-chain | 2666 | 1248 | 2.14 | 6.00 | 6.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| amap-assoc-6-variadic | 2819 | 2352 | 1.20 | 6.00 | 6.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| amap-assoc-6-transient | 816 | 472 | 1.73 | 1.00 | 1.00 | 0.00 | 0.00 | 0.00 | 1.00 |
| amap-promote-4-chain | 4378 | 3478 | 1.26 | 4.00 | 2.00 | 2.00 | 6.00 | 0.00 | 0.00 |
| amap-promote-4-variadic | 4905 | 4153 | 1.18 | 4.00 | 2.00 | 2.00 | 6.00 | 0.00 | 0.00 |
| amap-promote-4-transient | 2765 | 2341 | 1.18 | 1.00 | 0.00 | 1.00 | 4.00 | 0.00 | 2.00 |
| amap-dissoc-3-chain | 696 | 600 | 1.16 | 0.00 | 3.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| amap-dissoc-3-variadic | 1049 | 810 | 1.29 | 0.00 | 3.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| amap-dissoc-3-transient | 639 | 357 | 1.79 | 4.00 | 1.00 | 0.00 | 0.00 | 0.00 | 1.00 |
| amap-mixed-chain | 1520 | 768 | 1.98 | 3.00 | 4.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| amap-let-4-chain | 1617 | 768 | 2.10 | 4.00 | 4.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| amap-cond-4-chain | 1057 | 536 | 1.97 | 2.50 | 3.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| amap-repeat-key-chain | 712 | 736 | 0.97 | 4.00 | 4.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| hamt-assoc-3-chain | 2947 | 1957 | 1.51 | 6.00 | 0.00 | 3.00 | 6.00 | 0.00 | 0.00 |
| hamt-assoc-3-variadic | 2767 | 2436 | 1.14 | 6.00 | 0.00 | 3.00 | 6.00 | 0.00 | 0.00 |
| hamt-assoc-3-transient | 2362 | 1231 | 1.92 | 4.00 | 0.00 | 1.00 | 4.00 | 0.00 | 1.00 |
| hamt-assoc-8-chain | 8477 | 5272 | 1.61 | 16.00 | 0.00 | 8.00 | 16.00 | 0.00 | 0.00 |
| hamt-assoc-8-variadic | 8490 | 6737 | 1.26 | 16.00 | 0.00 | 8.00 | 16.00 | 0.00 | 0.00 |
| hamt-assoc-8-transient | 5169 | 2592 | 1.99 | 8.00 | 0.00 | 1.00 | 8.00 | 0.00 | 1.00 |
| hamt-dissoc-4-chain | 3216 | 2565 | 1.25 | 9.00 | 0.00 | 4.00 | 9.00 | 0.00 | 0.00 |
| hamt-dissoc-4-variadic | 3649 | 2848 | 1.28 | 9.00 | 0.00 | 4.00 | 9.00 | 0.00 | 0.00 |
| hamt-dissoc-4-transient | 2089 | 1432 | 1.46 | 9.00 | 0.00 | 1.00 | 5.00 | 0.00 | 1.00 |
| hamt-mixed-chain | 3595 | 2515 | 1.43 | 7.00 | 0.00 | 4.00 | 8.00 | 0.00 | 0.00 |
| assoc-in-sibling-3-chain | 2214 | 3226 | 0.69 | 9.00 | 9.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| vec-conj-3-chain | 648 | 696 | 0.93 | 0.00 | 0.00 | 0.00 | 0.00 | 3.00 | 0.00 |
| vec-conj-3-variadic | 1000 | 906 | 1.10 | 0.00 | 0.00 | 0.00 | 0.00 | 3.00 | 0.00 |
| vec-conj-3-transient | 736 | 1014 | 0.73 | 1.00 | 0.00 | 0.00 | 0.00 | 1.00 | 1.00 |
| vec-conj-8-chain | 2504 | 2529 | 0.99 | 2.00 | 0.00 | 0.00 | 0.00 | 8.00 | 0.00 |
| vec-conj-8-variadic | 2625 | 3102 | 0.85 | 2.00 | 0.00 | 0.00 | 0.00 | 8.00 | 0.00 |
| vec-conj-8-transient | 1927 | 1294 | 1.49 | 2.00 | 0.00 | 0.00 | 0.00 | 1.00 | 1.00 |
| vec-assoc-4-chain | 1650 | 2337 | 0.71 | 6.00 | 0.00 | 0.00 | 0.00 | 4.00 | 0.00 |
| vec-assoc-4-variadic | 1971 | 3025 | 0.65 | 7.00 | 0.00 | 0.00 | 0.00 | 4.00 | 0.00 |
| vec-assoc-4-transient | 1710 | 2210 | 0.77 | 4.00 | 0.00 | 0.00 | 0.00 | 1.00 | 1.00 |
