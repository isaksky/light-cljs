# ARM64 baseline after fragment rejection (light-cljs-1302)

Keep the current interpreter. The trial removed 1.81% of remaining AB
switches and 0.76% on Medium. Neither recording showed a consistent
elapsed win. Median paired elapsed time increased by 20 ms on each
(+2.22% and +0.49%). Peak RSS fell 32 KiB on AB and rose 272 KiB on
Medium. Mach-O `__TEXT` grew 48 KiB. These single-process service
replays establish no application result against V8.

## Release measurements

B is `a69febe02`. T adds the narrower baseline below. P and E are
a second comparison in one binary. P publishes the same code as E but
returns zero at the start of `invoke_baseline`. E executes it. P keeps
probing even sites E eventually disables, so this comparison includes
the effect of disabling them.

After one checked warmup per side, run BT, TB, TB, BT, then repeat the
design for PE. Each cell is elapsed/user/system seconds from a fresh
process under Darwin `/usr/bin/time -l`. Maximum resident bytes were
constant per row. The runner had no children. Builds and timings ran
serially.

| Tape | Side | Pair 1 | Pair 2 | Pair 3 | Pair 4 | Peak RSS |
|---|---|---|---|---|---|---:|
| AB | B | .90/.88/.01 | .90/.88/.01 | .89/.87/.01 | .89/.88/.01 | 54,263,808 |
| AB | T | .97/.94/.03 | .94/.92/.01 | .89/.87/.01 | .89/.88/.01 | 54,231,040 |
| Medium | B | 4.12/3.93/.17 | 4.15/3.97/.18 | 4.09/3.92/.16 | 4.17/3.99/.17 | 72,859,648 |
| Medium | T | 4.15/3.97/.17 | 4.12/3.94/.17 | 4.10/3.93/.17 | 4.22/4.01/.18 | 73,138,176 |
| AB | P | .90/.88/.01 | .92/.90/.01 | .91/.89/.01 | .90/.88/.01 | 54,214,656 |
| AB | E | .90/.88/.01 | .91/.89/.01 | .92/.90/.01 | .90/.88/.01 | 54,214,656 |
| Medium | P | 4.16/3.98/.17 | 4.28/4.07/.19 | 4.23/4.04/.18 | 4.19/4.00/.17 | 73,121,792 |
| Medium | E | 4.33/4.12/.21 | 4.35/4.13/.19 | 4.18/4.00/.17 | 4.27/4.06/.18 | 73,121,792 |

With matching work, E tied P at the median on AB and lost three of
four Medium pairs (median +75 ms, +1.77%). These small samples cannot
resolve small effects. All runs passed the saved checker, including
1,143 replies on AB (406 HOST, 58 EXPORT) and 108,989 on Medium
(24,666 HOST). B and T differed in reported usage and Medium DROP IDs.
Output SHA-256 prefixes matched diagnostics on each side, AB / Medium
`19c46f9666b3` / `eb4084376065` for B and `96cea3e2d444` /
`bdfba1c3d8b2` for T, P and E.

## Coverage after existing native paths

The [admission study](post-jit-entry.md) found 65.77M of 69.58M
potential Full joins at activation. Reuse the fragment probe there
and after helpers, adding one route test after closure checks. Only
rejected or disabled fragments yield sites. Following Sparkplug's
compatible frames (`sparkplug51`), lower up to 48 validated rows
directly into 4 KiB, using the live locals and operand stack. Require
fuel for the longest path. Return completed steps and the exact PC
before a failed guard, effect, call or backedge. Share page publication,
grant accounting and invalidation. Snapshots stay unchanged.

The original 128 KiB pilot averaged 6.63 rows on Medium. Only
371,787 of 2,802,415 transfers reached eight. It added eight pages
and changed work on 3,541 jobs. For T require 12 rows on the longest
path, disable sites averaging under eight after 64 transfers and cap
entries plus aligned payload at 32 KiB.

Separate unprofiled `-O1` diagnostics counted `hot_fragment` calls
and visits to the route comparison in `invoke_fragment`. “No baseline”
excludes routed declines and transfers. Release timing includes all
misses, compilation and exits.

| Trial | AB | Medium |
|---|---:|---:|
| Existing probes | 8,819,591 | 36,002,492 |
| Route comparisons / no baseline | 2,620,522 / 2,552,215 | 10,479,586 / 10,283,241 |
| Routed declines / native transfers | 69 / 68,238 | 4,708 / 191,637 |
| Guest rows / rows per transfer | 1,048,131 / 15.36 | 2,458,671 / 12.83 |
| Guard exits / zero rows | 516 / 0 | 153,840 / 64 |
| Field hits / field misses | 81,806 / 402 | 110,834 / 111,630 |
| Exits to call / return | 54,671 / 122 | 1,864 / 230 |
| Attempts / compiled / disabled | 780 / 20 / 14 | 2,024 / 20 / 16 |
| Compile time including refusals | 0.631 ms | 1.687 ms |
| Machine bytes / charged payload | 30,608 / 32,548 | 30,656 / 32,564 |
| Shared pages, base → trial | 21 → 23 | 53 → 54 |
| Switches, base | 37,140,881 | 182,768,939 |
| Switches, publish only | 37,140,881 | 182,789,828 |
| Switches, trial | 36,470,057 | 181,372,727 |

Against publication alone the trial removed 9.83 / 7.39 real switches
per transfer. Yet 80.28% of Medium transfers exited on guards, and
only 0.53% of probes entered the tier. AB's existing fragment and
whole-call steps stayed at 40,720,378 and 2,363,353. Medium changed
from 145,114,491 to 145,079,899 and 5,497,671 to 5,497,844 respectively.
The same changes occurred with publication alone. Numeric iterations
were zero throughout.

AB changed work on one of 736 jobs (+491), with 94,553,612 steps on
both sides. Medium went from 427,163,782 to 427,164,109 steps,
changing steps on 57 of 84,322 jobs (+327) and work
on 2,451 (−244,071). Publication alone reproduced the trial's exact
per-job steps and work on both recordings (150,331,353 / 841,735,805
work). Thus the differences occurred even without baseline execution.
The tests do not isolate collection or cache scheduling as the cause.

## Reproduction

Use `a69febe0281bdd8212a6e0a419115149e314418f` and private
`baseline52` manifest SHA-256
`08a06f2a8c5b818a92ed8e464cc1e979cbca2937073b30306b0da795a8e9d0cd`.
Apply `runtime.patch` only. Change `baseline_limit` to `32 * 1024`,
add trailing `force: bool = false` to `compile_baseline`, reject
`!force && entry.steps < 12` after lowering and disable at
`entry.ran < 8 * entry.transfers` on transfer 64.

For debug, append the second hunk of `tests.patch` and call
`baseline_probes()` first in main. Pass true for force only in direct
test admissions. Extend the automatic test to sum 1 through 8 onto x,
passing null also at cut 8 to reject numeric tracing. Add x plus 1
through 12 as a direct test. Assert zero transfers for first slices
1–24 and one transfer committing 25 steps at 25. Run offline Goose
`build --debug` on `jit_tests.goose` with `BBP_JIT=verify`, calls
and fragments on at execution. Across seven programs and cuts 1–64,
353 transfers committed 4,411 rows. Portable and native heaps agreed
on faults, results, frames, locals, operands, steps and work, including
guard exits, cancellation and resumption after forced reclamation.

Build offline standalone `compiler_session.goose` with Goose 5c0acb3,
thin main `e4ff9f9e705a` and service JS `6ec7de7f9b5c`. Train each
release separately with `scripts/profile.bb` (`c181374faa60`) and use
its own profile with Apple clang 21 on Darwin arm64, `-O2 -ffp-contract=off
-fno-strict-aliasing -Wl,-stack_size,0x4000000 -lm -pthread`.
B/T/PE profile SHA-256 prefixes were `30609ddad544` / `c2c138ba9241` /
`057cee9f8340`, executables `0002bf11dbf8` / `9329bebac6ad` / `c9e145085a1b`.
PE adds a cache boolean set at open by presence of `BBP_PUBLISH_ONLY`
(set only on P) for the return described above.

Replace frame one of AB `697b3313215f` and Medium `70ef3e744335` with
exported service `342d5f9a6605` to obtain `e4e228456ec0` and
`86cab0d1abbd`. Feed each to `BBP_SNAPSHOT_WIRE=1 BBP_JIT=on ./run
--application 67108864 1048576`, calls and fragments on by default.
Run `verify10/check TAPE OUT REF` (`7a17fe07bfe5`) against
`8f5fd7c2258c` and `837533982cb2`.

For diagnostics use PE with `BBP_JIT=stats` and `BBP_JIT_BASELINE` off, on or
publish only. Sum `clock_ns()` deltas around `compile_baseline` and
emitted bytes on successful publication. Count actual dispatches at
`at = pc; ran += 1` for nonportable backends. Compare job steps and
heap work at the application report before encoding each reply.
