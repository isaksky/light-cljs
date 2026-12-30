# Verifying the Blood compiler

Run these commands from the repository root with Blood 0.0.26 and Node on
`PATH`. The lockfile pins Blood's `verify` package as a test-only dependency.

```sh
blood pkg fetch
blood check
blood test --all-reaching
blood lint
blood build light_cljs.cli.main -o target/light-cljs
```

These commands run the verification tests, including the two defined
alongside the code they exercise.

```sh
blood test src/*_spec.blood src/*_property_tests.blood src/bbp/*_property_tests.blood src/inference_join_tests.blood
blood test -k 'cache miss planning keeps' -k 'stage10 bitset ops'
```

Set `BLOOD_NO_VERDICT_CACHE=1` to execute previously passing tests again.
On macOS an isolated development test executable can lack a Mach-O UUID.
If the existing binary identity test encounters that case, run
`blood test --release -k 'batch4e binary build id'` to check the linked image.

## Exhaustive checks

The model checker explores the reachable states of each finite model.
For each transition, the conformance check replays a representative path to
its starting state, applies the action and compares the observed result with
the predicted state. Different histories can reach the same state.

| Check | Domain and guarantee |
| --- | --- |
| [Cache blockers](../src/blocker_reach_spec.blood) | All 64 forward dependency graphs on four namespaces and all 16 blocker subsets. The implementation must agree with an ancestor walk for requires, qualified symbols and aliases, including partial prefixes. |
| [Miss planning](../src/compile_cache.blood) | Three generations and one dependency. Each generation may have different source text, depend on an old key or read the declaration chain. Across 2,048 combinations the planner must keep every viable candidate, including before the dependency settles. |
| [Inference](../src/inference_join_tests.blood) | Fourteen representatives, six masks and 2,744 triples. Joins in the solver must be idempotent, commutative and associative. Projection, element types, filtering and pairwise joins must agree with public values. |
| [Parallel dispatch](../src/parallel_top_level_spec.blood) | Four namespaces, 34 configurations, 7,100 states and 20,309 transitions. Checks prerequisite handling, header refresh, engine limits, retries, returned work and publication. |
| [Watch recovery](../src/watch_recovery_spec.blood) | Two runtime namespaces with dependent reload disabled. Replays all 896 transitions from 56 states through `WatchBuildState.step` on an in-memory filesystem. Checks rollback, output files, publication order and pending retries. |

Scheduler progress assumes that enabled workers eventually return and the
coordinator keeps running. Removing either fairness assumption produces a
counterexample. The caller publishes in order. The model uses coordinator
fallback responses and leaves successful analyzer payloads and real thread
scheduling to integration tests.

The cache also checks its callers with `requires`. Keys and namespace records
must advance together. A batch may only admit records for which it has a
digest and a macro flag, and each individual commit must be next in order.

## Sampled properties

| Test | Seed | Trials | Comparison |
| --- | ---: | ---: | --- |
| [Macro filters](../src/macro_filter_property_tests.blood) | 31 | 512 | Both optimized classifiers against an unfiltered walk of parsed forms, including Unicode, lengths near 64, quoting, aliases and shadowing. |
| [Cache replay](../src/cache_prefix_property_tests.blood) | 42 | 512 | Two to six namespaces with speculative suffixes. Compare replayed edges, all eight key components, digests and declaration chains with fresh batch computation. |
| [Definition snapshots](../src/name_index_property_tests.blood) | 83 | 256 | Branch from earlier roots, overwrite keys with persistent and transient inserts, then check every saved lookup against a copied table. |
| [Incremental release](../src/incremental_release_property_tests.blood) | 1313 | 2 | Each history covers a cold build, unchanged input, leaf changes and reversion, prefix and arity changes, an added dependency and assertions. Check which fast path ran. Execute warm two- or four-worker output and fresh serial output in Node, checking arithmetic, errors, ordered effects and manifest sizes. |
| [BBP NaN-boxing](../src/bbp/vm_value_property_tests.blood) | 101 | 1024 | Round-trip all `bbp.vm.value` constructors, `±0.0`, `±Inf`, `±sNaN`/`±qNaN`, the colliding NaN boundary (`18442240478377148416`), and invalid high words including `HIGH_WORD_UNUSED`, checking agreement among `valid_encoding`, `parts` and `tag`. |
| [Value hashing](../src/value_hash_property_tests.blood) | 202, 203 | 512 | Random `ConstantPart` graphs verifying `same_parts` symmetry/reflexivity, `Equal` hash agreement, and `distinct`/`merge_items` equivalence across `±0.0`, distinct NaN payloads, `WithMeta`, slash names and UUID case folding; plus random `DatumArena` values checking `value_eq` symmetry/reflexivity and `value_eq => value_hash` congruence across `Integer`, `Double`, `Ratio`, `Map`, `Set` and sequences. |

For a failing property, put its `bt1_…` token in the test's `verify` options
as `replay: "…"` and rerun that file. This replays just the failing choices.
Use `regress: ["…"]` to keep a tape alongside new trials, or turn the small
counterexample into a named example. Changing the generator can invalidate
an old tape.

The [bitset test](../src/bitset.blood) also checks disjoint and overlapping
inputs on both sides of the parallel threshold. Eight parts of 65,535 and
65,536 words exercise the serial and parallel branches respectively.
