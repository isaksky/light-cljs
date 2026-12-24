# big-boy-pants-js (BBP)

BBP is the default JavaScript engine for native light-cljs. The parser,
bytecode compiler, interpreter, JIT, built-ins, heap and snapshots are
written in [Goose](https://github.com/aardappel/goose). The same frontend
handles scripts, the compiler's runtime, `eval` and `Function`.

## Run it

Follow the [build instructions](../../README.md#build) from the repository
root. The normal CLI runs macros, custom data readers, `-e`, `-m`, files,
`repl` and `light-cljs test` with BBP. A release binary has no dependency
on an installed Goose compiler or a V8 runtime.

```sh
./target/release/light-cljs --stats -e '(reduce + (range 1000))'
# 499500
```

Native release builds on macOS and Linux can use Clang's profile-guided
optimization. With Clang, Babashka and a matching `llvm-profdata` available,
[the trainer](scripts/profile.bb) builds a temporary copy of the engine.
It installs a synthetic compiler registry, registers reader namespaces
and repeatedly expands a macro that uses records, collections, strings
and regular expressions. Training also exercises environment reuse,
form conversion and garbage collection. The trainer uses its own memory
limit and the default JIT settings even if you disabled a tier for debugging.
Cargo uses the profile to compile the engine it ships and discards the
training binary.
This adds a second C compilation to a clean release build. Training runs
locally and reads no application sources.

Set `LIGHT_CLJS_BBP_PGO=off` for a quicker build, or `LIGHT_CLJS_BBP_PGO=on`
to make a missing tool or a training error fail the build. The default
is `auto` for native releases and `off` for debug builds. Prebuilt engines
keep the settings they were compiled with.

To use just the engine, build the two command-line tools from the same root.
The first takes source or a compiled image. The second writes an image you
can save and run again.

```sh
mkdir -p target/bbp
goose build crates/big-boy-pants-js/src/execute.goose -o target/bbp/execute
goose build crates/big-boy-pants-js/src/js_export.goose -o target/bbp/js-export
echo '(() => [6, 7].reduce((x, y) => x * y))()' > target/bbp/example.js
target/bbp/execute target/bbp/example.js
target/bbp/js-export target/bbp/example.js target/bbp/example.gsp
target/bbp/execute target/bbp/example.gsp
```

Both tools default to strict scripts. `js-export --sloppy` accepts a
non-strict script. Use `execute FILE --outcome` for a typed result.

## Native loops and calls

On ARM64 and x86-64 macOS and Linux, the JIT is on by default in BBP
application sessions and the standalone runner. The runner compiles only
numeric loops. Workers in the immutable form graph session use the interpreter.

To compile a hot numeric loop, BBP first records a path through the bytecode.
[The planner](src/jit_plan.goose) assigns registers and combines comparisons
with branches. If loop inputs exceed the register budget, it retries with
loads at first use for values that stay constant across iterations. [The ARM64](src/jit_arm64.goose) and [x86-64](src/jit_x64.goose)
backends emit code in Goose. A [small OS adapter](../../src/goose/jit.h)
publishes read-only executable pages and calls the compiled function.
Each session caches up to eight loop pages. The code uses a bank of
numbers supplied at entry and contains no heap addresses.

[The JIT](src/jit.goose) handles arithmetic, comparisons, conditional
assignments, bitwise operations and integer remainder. It can keep loop
counters, array indices and sums in integer registers across iterations.
The planner checks that each intermediate sum fits exactly in a
JavaScript number. The entry guard checks current inputs, including the
sign of zero. When a sum outgrows the planned range, the next batch
continues in floating point.

Application sessions can also inline some JS calls, numeric property
updates and indexed reads of dense numeric arrays and numeric typed
arrays. Each activation copies up to 16,384 numbers into its private
input buffer. For a typed array it reads from the current byte offset
and respects the view length. It reloads the values even when reusing
a compiled loop. A hole, a BigInt view, a nonnumeric item or a larger
input keeps the loop in the interpreter.

A failed guard leaves the last complete iteration intact. The interpreter
resumes at the loop header, including when a number exceeds a native
conversion's range. Other paths, platforms without a backend and systems
that deny executable memory keep using the Goose interpreter.

### Ordinary JavaScript calls

In application sessions, including full JavaScript macro expansion and
`-e` evaluation, BBP records hot paths through
[ordinary JavaScript functions](src/jit_calls_plan.goose). After 512
observations it can compile a complete call, including nested calls through
`Function.prototype.call`, captured bindings, branches, numeric expressions,
primitive type tests, object identity, reads through prototypes, and some
array reads. In `f.call(receiver, a)`, it checks for a shadowing property
on `f` and reads the live method from the prototype before entering `f`.
The whole-call planner accepts up to six arguments and six active frames.
It skips async functions, generators and class constructors.

[The emitter](src/jit_calls_emit.goose) generates a read-only path through
the live heap and writes temporary values to a private scratch array. It
checks function identity, table bounds, shapes, prototype links and value
types as required. A changed shape, a getter or a failed check leaves the
original call intact. The interpreter then executes it with the original
arguments. No generated path can call user code with uncommitted state.

When only part of a function can run natively, BBP can compile a
[fragment](src/jit_fragments.goose) at a hot frame entry, after a call,
or at a loop header the numeric tier leaves to the interpreter. For
example, one fragment can compute arguments for a callback. The
interpreter invokes it and another fragment uses the returned value.
If recording stops inside the callback, BBP can still compile the
instructions before the call.

A fragment can inline nested calls, cross one loop backedge, and read
a dense array at a variable index. It checks the index and bounds on
every read. For a named property in an object's dictionary, it rechecks
the key at the recorded position in the live table. It can then read
an updated value even after collection has moved the table. A hole,
an accessor or a different key makes the path miss.

A frequently missed site can record a second path. Neither path commits
locals or operands until all its checks pass. If both miss, the interpreter
resumes at the fragment's first instruction.

[The call cache](src/jit_calls.goose) shares identical machine code across
functions in a single realm, up to 24 pages and 256 entries. A separate
cache packs up to 1,280 fragments into executable pages. Both caches count
against the session's memory grant and can be discarded to free space.
Code and scratch data stay out of snapshots.

Use `BBP_JIT=stats` for per-session counters on stderr. `BBP_JIT=off`
disables all three JIT tiers. `BBP_JIT_CALLS=off` disables whole calls and
fragments, leaving the numeric loop JIT enabled. `BBP_JIT_FRAGMENTS=off`
disables just fragments. Whole calls and fragments also require a matching
[heap layout](src/jit_calls_emit.goose).

`BBP_JIT=verify` reports counters and compares compiled loop slices with
the interpreter and successful native calls with the Goose path recorder.
For a successful fragment it checks the exit, work and every live local
and operand. On a miss it checks that the incoming frame stays intact.
The standalone runner keeps its instruction and work limits in every mode.

In `stats` and `verify` modes, light-cljs gives each application worker up
to 250 ms at shutdown to print its final call and fragment counts. A
cancelled build or an incomplete request can end without those lines.
Macros handled entirely by the form graph interpreter produce no JIT
counters. Leave both modes off when timing builds.

```sh
echo '(() => { let s=0; for(let i=0;i<10000;i++) s+=i; return s; })()' > target/bbp/loop.js
BBP_JIT=verify target/bbp/execute target/bbp/loop.js
bb crates/big-boy-pants-js/scripts/jit.bb target/bbp/execute --require-native
```

The callback probe needs an application session and its compiled services
image. Run `bb crates/big-boy-pants-js/scripts/jit.bb SESSION --fragments SERVICES.gsp --require-native`
to check results and require native hits, nested calls and guard misses.

## Compiler integration

[build.rs](../../build.rs) compiles the engine, prepares the compiler's
JavaScript services and packages them together. On macOS and Linux a native
CLI starts a child copy of itself. Its [entry point](../../src/goose/child.rs)
initializes Goose and passes the prebuilt image and limits to the session.
The library can launch the packaged helper independently.

Rust reads and analyzes ClojureScript, resolves namespaces, emits JavaScript
and manages compilation. [The adapters](../../src/goose/) transfer code,
forms, results, diagnostics and cancellation between the compiler and BBP.
Workers use private heaps. Immutable snapshots and flat messages cross worker
boundaries. The compiler retains ownership of source locations and of forms
that outlive a worker.

The compiler sets `BBP_SNAPSHOT_WIRE=1` on its child process to compact
input snapshots for `importSnapshot`, `importEnvironment` and
`macroArguments`. The reply records every child in order, including
duplicates. The host checks for changes before reusing an immutable form.
Conversion limits apply to the expanded reply. Direct application clients
keep the JSON protocol by default, and `exportForm` always uses it.

**Snapshot version 20.** The loader rejects older snapshots. Rebuild the
engine and compiler services image together. If you use a prebuilt runner,
update `LIGHT_CLJS_BBP_BINARY` first. Regenerate base snapshots, deltas
and application forks with the new engine.

Each heap node occupies 48 bytes and can hold four properties inline.
Short prototype and metadata links share one word. Larger pairs and
oversized property runs use a 16-byte extension owned by the node.
The collector updates both links when it moves a node.

On application heaps with at least 131,072 nodes, the [collector](src/reclaim.goose)
can compact short sparse arrays when the next collection threshold reaches
the memory grant. For eligible arrays of 9 to 32 slots with at least four
holes, it stores a bitmap and the present values. A hole remains distinct
from an explicit `undefined`. Omitted slots still count toward the value
limit and array operations still charge work for the logical slots they
visit. Filling a hole can use extra storage until the next collection.
Only validated [application forks](src/application_fork.goose) can carry
this layout across workers.

Once an application session has retained at least 6 MiB above its initial
charge after collection or restore, it asks Goose to release unused pages
just before the next collection. This happens at most once per session.
The heap grant and collection schedule stay the same.

Before a compile starts, [the compiler](../../src/bbp_forms.rs) checks whether
all source macros and helpers can use BBP's immutable form graph. If they can,
it sends JavaScript and form graphs to [the compiler session](src/compiler_session.goose).
Otherwise BBP runs the emitted JavaScript with the canonical light-cljs runtime
in [application sessions](src/application.goose). This decision applies to
the whole catalog. Retrying a macro could repeat user-visible effects.

For full JavaScript, [eligible parallel CLI builds](../../docs/compiler-concurrency.md#parallel-compilation)
default to 64 MiB for the coordinator plus one 64 MiB share per additional
slot, up to seven worker engines (512 MiB total at `--jobs 8`). An explicit
memory limit sets the total. Sharing a project snapshot between sessions is a
separate opt-in.

Converting a macro's local bindings can call user implementations of core
protocols even when the macro never reads `&env`. The compiler checks both
source halves of every namespace for possible extensions before choosing
the form graph. Simple top-level extensions of application protocols can
still use the graph.

BBP has fast paths for common runtime operations. They check assumptions
such as the receiver type and the current protocol implementation before
using a more direct operation. A failed guard takes the ordinary JavaScript
path in the same engine. The compiler's hooks stay out of application output.

## Source map

| Area | Starting points |
| --- | --- |
| JavaScript syntax, binding and bytecode | [Parser](src/js_parser.goose), [bindings](src/js_bind.goose), [lowering](src/js_lower.goose), [export](src/js_export.goose) |
| Compiled images | [Instruction registry](src/export_schema.goose), [validator](src/program.goose), [runtime compilation](src/runtime_compile.goose) |
| Execution | [VM](src/source_vm.goose), [realm](src/realm.goose), [continuations](src/continuations.goose) |
| Live state | [Snapshots](src/snapshot.goose), [object reclamation](src/reclaim.goose), [service images](src/service_image.goose) |
| Compiler calls | [Form bridge](src/form_bridge.goose), [compiler operations](src/compiler_intrinsics.goose), [session messages](src/session_wire.goose) |
| Reference data | [Corpus](corpus/manifest.edn), [conformance areas](conformance/areas.edn), [licenses](licenses/) |

## Limits

BBP targets JavaScript used by the compiler and its applications. Some
ECMAScript features are incomplete. The standalone tools accept scripts.
They do not load modules. Date operations use UTC. Regular expressions
support lookbehind and [Unicode sets](src/regexp_sets.goose) with the `v`
flag. The parser limits patterns to 1,048,576 UTF-16 code units and also
bounds set expansion and compilation work. Legacy non-strict semantics
and some subclass or species behavior still have gaps. See the
[case inventory](conformance/) for the coverage measured by the harness.

The [evaluator guide](../../docs/evaluator.md) describes process lifetime,
memory limits and callbacks. A BBP executable cannot switch to V8. To compare
with V8, build a second executable with `--no-default-features --features v8-macros`.
WebAssembly uses the engine supplied by its host.

## Verification

Use [the compiler tests](../../docs/testing.md) for integration coverage.
These focused commands run from the repository root. `conformance.bb` compares
separate processes and needs Node and a QuickJS checkout with `qjs` built
(set `QUICKJS_DIR`, default `~/src/quickjs`).

```sh
goose check --stacks crates/big-boy-pants-js/src/compiler_session.goose
bb crates/big-boy-pants-js/scripts/regenerate.bb --check
bb crates/big-boy-pants-js/scripts/conformance.bb --list
bb crates/big-boy-pants-js/scripts/conformance.bb --check
```

To check the heap layout separately, run these two debug tests from the
repository root. The first checks node storage, collection and snapshots.
The second compares plain and compact arrays, checks work and memory limits
and rejects malformed forks. It uses Goose queues and needs a native build.

```sh
goose --offline --debug crates/big-boy-pants-js/src/node_layout_tests.goose
mkdir -p target/bbp
goose build crates/big-boy-pants-js/src/bitmap_array_tests.goose --offline --debug \
  -o target/bbp/bitmap-array-tests && target/bbp/bitmap-array-tests
```

The [generated project](../../benchmarks/generated-project/) measures
full compilations. [compare-eval.bb](../../benchmarks/compare-eval.bb) times
a fresh CLI for each expression, including compilation, startup and shutdown.
The default runs 11 expressions. Use `--large` for 10 larger expressions,
`--jit` for six loops of ten million iterations each or `--all` for all 27.
`--jit` selects workloads and leaves the JIT settings unchanged. Each
invocation checks its answer. Separate runs measure compiler and worker
peak memory.

The [implementation history](docs/implementation-history.md) and
[earlier measurements](evidence/) describe previous versions, including the
retired Rust frontend. For changes to this engine read [AGENTS.md](AGENTS.md).
