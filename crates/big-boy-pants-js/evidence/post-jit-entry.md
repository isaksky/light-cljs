# Register bytecode and baseline entry after BBP's JIT

**Reject a second dispatch at every eligible probe for these 68 service entries.**
One transition per lookup costs more than the potential joins on Penpot Full
(−3.61%) and leaves only +2.80% on Logseq. Both miss the 5% net threshold
in `blocks51/IMPLEMENT.md` despite clearing eight joins per attempt. The single-worker
observer counted opportunities. It ran no new tier and measured no speed
or memory benefit.

## What survives the native tiers

R counts physical interpreter switches after fusion, including dynamic code.
After memo handling and the normal fragment probe, count a selector S at
frame activation (including caller resumption) or a completion probe below.
Use the actual PC even after a fragment hit. Backedges never start runs.
A probe miss that continues a run needs no new selector. Subtract misses
outside the 49 owners and then at other PCs to get exact head attempts A.

Count a row in C only while the same frame continues through selected words
of the full charged width, with live closure, mode, stack, handler and fuel
checks. Native wins, transfers, failures and backward edges earn no credit.
The length columns count attempts by matched rows. Zero includes the initial
screen rejects (16, 57, 130, 128 respectively).

| Recording | R | S | Owner misses | PC misses | A | Zero | One | ≥8 | C | Joins J |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| AB | 36,713,577 | 8,246,801 | 7,384,995 | 456,566 | 405,240 | 7,478 | 78 | 280,752 | 4,642,750 | 4,244,988 |
| Medium | 180,075,479 | 32,861,203 | 27,277,972 | 3,874,727 | 1,708,504 | 9,439 | 30,566 | 1,233,926 | 28,024,968 | 26,325,903 |
| Full | 453,927,283 | 85,973,008 | 68,315,627 | 12,662,350 | 4,995,031 | 13,079 | 136,491 | 3,610,980 | 74,561,448 | 69,579,496 |
| Logseq | 192,892,721 | 30,372,306 | 21,065,673 | 7,142,183 | 2,164,450 | 8,919 | 1,033 | 1,883,029 | 37,933,291 | 35,777,760 |

There are E = A − zero nonempty runs. Replacing each with one dispatch
could eliminate J = C − E transitions, called joins.
Net is (J − S)/R. Long credits only joins within runs of ≥8 rows at the
same selector cost. Exit debits another transition per nonempty run,
(J − S − E)/R. Both variants assume free guards and internal helpers.

| Recording | C/E | J/A | J/S | Gross J/R | Net | Long | Exit |
|---|---:|---:|---:|---:|---:|---:|---:|
| AB | 11.67 | 10.48 | 0.515 | +11.56% | -10.90% | -12.06% | -11.98% |
| Medium | 16.49 | 15.41 | 0.801 | +14.62% | -3.63% | -4.35% | -4.57% |
| Full | 14.97 | 13.93 | 0.809 | +15.33% | -3.61% | -4.35% | -4.71% |
| Logseq | 17.60 | 16.53 | 1.178 | +18.55% | +2.80% | +2.34% | +1.68% |

On Full, 4,271,275 attempts ended at a gap in selected code, 455,996 at a
fragment hit, 165,637 at a frame transfer, 89,487 at a width mismatch,
12,592 at fuel exhaustion and 44 at a named miss. Only 4,995,031 of 85,973,008 lookups
even reached a head. A selector on every original switch would cost R,
leaving −84.67% on Full and −81.45% on Logseq.

## Where entry pays

Counts in millions, with selector/join pairs by origin across service and
dynamic code. Indexed combines slow numeric reads (zero joins) and indexed writes.
After hit is the subset of activation joins starting at a fragment exit.
The last column charges only activation selectors and credits only their runs.

| Scope | R | Activation | After Call | After CallMethod | Indexed | After hit | Net | Activation net |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| AB | 36.714 | 4.862/4.070 | 1.039/0.003 | 2.069/0.171 | 0.277/0.001 | 0.907 | -10.90% | -2.16% |
| Medium | 180.075 | 21.372/25.390 | 5.060/0.178 | 5.688/0.664 | 0.741/0.095 | 6.387 | -3.63% | +2.23% |
| Full | 453.927 | 56.077/65.770 | 15.663/1.241 | 12.754/2.112 | 1.479/0.457 | 21.382 | -3.61% | +2.14% |
| Full top | 160.371 | 24.718/18.293 | 5.496/0.247 | 3.706/0.597 | 0.622/0.314 | 3.734 | -9.41% | -4.01% |
| Full bridge | 22.894 | 1.227/5.528 | 1.332/0.239 | 0.704/0.253 | 0.012/0.000 | 3.932 | +11.99% | +18.79% |
| Logseq | 192.893 | 17.805/34.457 | 6.211/0.365 | 5.571/0.877 | 0.785/0.078 | 13.292 | +2.80% | +8.63% |
| Logseq top | 6.131 | 0.853/1.024 | 0.313/0.000 | 0.127/0.006 | 0.008/0.008 | 0.154 | -4.29% | +2.79% |
| Logseq bridge | 14.999 | 0.783/3.352 | 1.005/0.124 | 0.473/0.196 | 0.006/0.000 | 2.310 | +9.36% | +17.12% |

Top covers 1,033 Rumext and 720 HSX outer calls respectively. Bridge covers
their five adjacent snapshot, environment, argument, export and release jobs.
These are tagged subsets of each recording. Bridge density would overstate
the return on top calls. The tags have no role in selection.

Activation alone retains 94.5% of Full and 96.3% of Logseq joins. Full
still misses 5%. One candidate is an immutable bit per service function
(366 bytes for 2,925 functions before alignment). After validating image
identity, test the bit at activation and check the exact relative PC only
for marked functions. Charging
one transition per such lookup and per nonempty exit leaves at most
(65.770 − 10.043 − 4.568 − 0.05 × 453.927)/56.077 = **0.508 transitions**
per first test on Full. Logseq allows **1.017** with 4.696M owner matches
and 2.012M nonempty exits. These ceilings assume unchanged paths. Selecting
only after activation fragment hits costs 14.829M and 4.499M lookups,
leaving +1.44% and +4.56% respectively even before exit costs.

## Register and frame costs

[Ignition bytecodes][ops] use an implicit accumulator. Its [register optimizer][reg]
preserves live aliases and materializes required inputs. Within this pilot,
joining only adjacent pure rows (local and constant operations, stack moves
and simple control without extra charges) gives 41,239,371 rows minus
20,659,489 spans on Full (4.53%) and 19,848,563 minus 11,511,221 on
Logseq (4.32%) before entry cost. Publishing the entire operand stack at
each span exit would expose 40.262M and 20.538M words respectively.
Runs continuing past both a call and a test account for 23.552M and
12.699M joins, so the wider opportunity depends on handling observable state.

A separate packed-register model in `ignition51/census.txt` matches retained
Medium paths. Its `:packed` rows minus register instructions give
16,788,728 − 9,119,564 = 7,669,164 potential joins. Charging one dispatch
for each of 6,911,946 group visits leaves 757,218. Calls still publish 5,016,868 of
5,080,219 operand writes. This estimate overlaps the pilot.

[Sparkplug][spark] emits templates with [compatible frames][frame] and
[a PC map][map]. The separate `sparkplug51/analysis.txt` model prices Full's
300 hottest sampled service functions at 492–763 KiB of code plus 125 KiB
of yield tables. BBP must charge code and metadata to its budget. Registers
can be transient only between observable boundaries. Publish live roots,
receiver and arguments in Goose-owned frames before callbacks, collection
or suspension. Preserve the exact PC, operand depth, step and work charges,
faults and cancellation on exit. Snapshots cannot retain native addresses.

## Offline reproduction

Under the retained evidence root, verify each study's `SHA256SUMS`.
From `admission51`, `bb --config empty.edn plan.bb` matched the staged
`build-a51a` plan ignoring whitespace. `blocks51/pilot.edn` (SHA-256 prefix
`4d7326f11ff6`) has 72 seeds with 68 distinct first (function, relative PC) pairs and
1,627 distinct positions after expanding widths on service `342d5f9a6605`.

Under `coord/paired-`, pair `av52{ab,m,full,blog}` in order with
`{t47vab,t47vm,t52statfull,t47vlog}`. Observer `86e7d15ac39a` at
`ed07c9a6a` and trim47a control `d84379c81de9` used matching input, reference,
image, JIT stats and snapshot wire settings per pair. Both checks passed
in each pair. Raw reply SHA-256 prefixes in `verified.edn` matched
(`ec608805a68b`, `460011f55d0e`, `e0fb8403921d`, `60284884d007`), as did
all stock fragment, JS and JIT lines in `0*.time`.

Run `bb --config empty.edn read.bb ../coord/paired-av52full/0*.time --detail`
from `admission51` for each observed label. All four confirmed stock counters
and matched `parsed.edn`. For each `:groups` scope sum both `:routes` sides by
origin. Check J independently by summing rows minus nonempty runs from
`:exits` and rows minus attempts in positive `:lengths` bins. Subtract
the first from the second count in `:reach :both` for call-and-test joins.

[ops]: https://chromium.googlesource.com/v8/v8/+/cc92c24b1e3f6357eb34d3d471be1b366b3a11ab/src/interpreter/bytecodes.h#87
[reg]: https://chromium.googlesource.com/v8/v8/+/cc92c24b1e3f6357eb34d3d471be1b366b3a11ab/src/interpreter/bytecode-register-optimizer.cc#449
[spark]: https://v8.dev/blog/sparkplug
[frame]: https://github.com/v8/v8/blob/227469891e23cf4ab031f89216fa7ba6ca994408/src/execution/frame-constants.h#L786-L837
[map]: https://github.com/v8/v8/blob/227469891e23cf4ab031f89216fa7ba6ca994408/src/baseline/bytecode-offset-iterator.cc#L15-L61
