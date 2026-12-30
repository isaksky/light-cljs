# Katamari

Katamari is the portable compiler code shared by Blood Jolt and light-cljs.
Both packages build without a runtime, host services or FFI. The root
[Blood workspace](../workspace.blood) pins one toolchain and resolves the
libraries by package name. Chez Jolt remains an independent reference.

## Shared boundaries

| Package | Shared code | The caller decides |
| --- | --- | --- |
| [`katamari.syntax`](syntax/src/) | Byte scanner, literal checks, line index, incremental parser, syntax tree and UTF conversions | Reader features, alias resolution, tagged values, diagnostics and runtime representation |
| [`katamari.prims`](prims/src/) | Integer arithmetic, round-trip float formatting, Unicode data and the regex engine | Coercions, equality, Java-pattern translation, JS opcodes, serialized image layout and caches |

### Reading a source file

The [Jolt](https://github.com/jolt-lang/compiler-playground/blob/main/blood-jolt/src/parser.blood) and
[light-cljs](https://github.com/isaksky/light-cljs/blob/master/src/parser.blood) entry points supply the active
features. Jolt selects `:jolt` and `:clj`. light-cljs selects `:lcljs` and
`:cljs`. Jolt's `read-string` can replace its defaults with a custom set,
including qualified names. The parser and semantic readers use the same
[feature matcher](syntax/src/features.blood). Source order wins, including
`:default`. A nested conditional in an inactive branch cannot reject an
otherwise valid file because of its reserved features.

Keep the source alongside its tree. Spans are UTF-8 byte ranges, and the
tree retains the exact numeric kind and token spelling. Decoding escaped
strings to UTF-16 preserves lone surrogates. Convert to UTF-8 only after
choosing strict or replacement behavior. After a failed incremental read,
the parser rolls back nodes, child IDs, decoded units and retained discards
for that form and stops.
Jolt owns its optional digit-separator retry.

### Using the primitives

The integer type keeps its `bbp.vm.integer` namespace so existing VM values
and Jolt image code can keep referring to it. Its implementation has no VM
dependency. The JS adapter translates opcodes to typed operations.

`katamari.regex.compile` returns a directly executable program. Image
writers can instead call `emit` with their existing operation and UTF-16
unit counts and stream the same operations into a packed representation.
The matcher reports UTF-16 positions. Jolt maps those positions back to
its own string indices. See [source and license details](THIRD_PARTY_NOTICES.md).

## Checking changes

Run `blood test katamari/syntax/src/ katamari/prims/src/` from the
light-cljs root. In [compiler-playground](https://github.com/jolt-lang/compiler-playground#blood-workspace),
run `make katamari-test` and `make katamari-smoke` from the playground root
to test the libraries and exercise both native CLIs on the same input.

## Next extraction steps

Preserve source bytes and exact numeric kinds until a dialect chooses a
representation. Source spans use UTF-8 byte offsets. Escaped unpaired
surrogates must survive until the target chooses how to handle them.
Keep numeric equality, string indexing, aliases, tagged literals and
diagnostic policy in the consumers.

The next shared representation needs immutable datums, source origins and
metadata. Start from light-cljs's arena and flat high-level IR, separating
JS-only literals and operations first. Macro evaluation needs a host
interface that works in Wasm and in a Jolt VM. Script and REPL compilation
must be able to skip whole-program analysis. Dialect operations need
conservative effect and escape information before optimizers can move them.

For the [Jolt optimizer roadmap](https://github.com/jolt-lang/compiler-playground/issues/11),
keep shared analysis above the bytecode boundary.

| Future shared information | Consumer responsibilities |
| --- | --- |
| Namespace keys, dependency fingerprints and indexed slices ([#14](https://github.com/jolt-lang/compiler-playground/issues/14)) | Source precedence, reloads, validation and initialization order |
| Independently readable per-arity facts about effects, loops, captures and symbolic callees ([#15](https://github.com/jolt-lang/compiler-playground/issues/15)) | Validate live bindings and fall back when facts are stale or absent |
| Immutable captures and known, nonescaping call sites ([#16](https://github.com/jolt-lang/compiler-playground/issues/16)) | Choose calling conventions and recover closure identity on exits |

Jolt owns JBC1 bytecode, JBL1 bundles, JOS1 sidecars, JIMG, native caches,
Sparkplug, SSA and deoptimization at bytecode boundaries. A valid sealed hit
should still bypass reading source. light-cljs owns JS emission and its VM.
Neither consumer should have to initialize the other to read a file.
