# Compile the Logseq browser frontend with V8 and BBP

Compare two release builds of light-cljs on the same staged Logseq sources.
V8 and big-boy-pants-js (BBP) run the compiler's JavaScript, including macros.
The timer covers the entire compiler invocation. The runner never starts Logseq.

## What each case builds

Logseq's [browser build][modules] starts at [`frontend.core/init`][init] and
[loads the code editor on demand][loader]. The default `main` case emits the
startup call and includes the editor and calculator eagerly in one ES module.
The port uses `light.lazy` to reach the editor. There is no separate chunk.

The focused cases compile `frontend.extensions.code` (`editor`) or
`logseq.outliner.op` (`outliner`) and their dependencies without app startup.
Both overlap `main`, so their times aren't additive. The comparison excludes
separate Electron, mobile, worker and publishing builds.

## Prepare the inputs

Start at the root of a trusted light-cljs checkout. Use one shell with the
[native build tools](../../README.md#build), including Goose, plus curl, ps and
uname. Reference versions are bb 1.13.230, libarchive bsdtar 3.5.3 (macOS tar)
and Node.js 26.12.1. Record the checkout revision for both builds and scripts.

```sh
cargo build --locked --release --target-dir target/bbp
cargo build --locked --release --no-default-features --features v8-macros --target-dir target/v8
bbp="$PWD/target/bbp/release/light-cljs"
v8="$PWD/target/v8/release/light-cljs"
bench="$PWD/benchmarks/logseq"
work=$(mktemp -d "$PWD/target/logseq.XXXXXXXX") || exit 1
config="$work/empty.edn"
printf '{}\n' > "$config"
jar="$work/clojurescript-1.12.134.jar"
curl -qfsS -o "$jar" "https://repo.maven.apache.org/maven2/org/clojure/clojurescript/1.12.134/clojurescript-1.12.134.jar"
bb --config "$config" "$bench/stage.bb" "$work/cache" "$work/app" "$jar" --fetch
```

[Logseq pins ClojureScript 1.12.134][deps]. Supply the JAR separately even
with `--fetch`. Staging reads source helpers and spec from it and checks SHA-256
`d019b73177e4805748f4ee995c4cfcd14ebf28bff685a84059813fbe4e8c878f`.

[inputs.edn](inputs.edn) locks Logseq commit `fa4ec18f5647fafaa75709f6d9c6fc12eb1d5988`
(tarball SHA-256 `b4fde2082ebac6645373bf5a786bcd4d9538f60ebcaf809419fc9f1891fb97c0`)
and 51 library archives. `--fetch` uses curl for missing archives only.
Staging verifies archive hashes and the selected file sets. Repacked downloads
can fail verification. Keep the verified JAR and private cache (`upstream.tar.gz`
and `inputs/`) for offline reuse. Omit `--fetch` and choose a new destination
under an existing private directory. Staging never runs Logseq's build hooks.

## Run the comparison

Give [compare.bb](compare.bb) an unchanged stage, the two binaries, a fresh output
path outside the stage, distinct comma-separated job counts and a positive pair
count. Even counts balance which engine runs first. The defaults are `main` and
`--optimize advanced`. Both builds retain assertions and disable compiler caching.

```sh
bb --config "$config" "$bench/compare.bb" "$work/app" "$v8" "$bbp" "$work/main" 1 4
LOGSEQ_MACRO_BYTES=268435456 bb --config "$config" "$bench/compare.bb" \
  "$work/app" "$v8" "$bbp" "$work/focused" 1,4 4 --optimize none editor outliner
```

By default each compiler uses its usual memory policy. Set
`LOGSEQ_MACRO_BYTES` to give both engines the same aggregate budget in bytes
at every job count. A parallel build can divide that budget across multiple
sessions. Keep the policy, case, job count, optimization and stage fixed
when comparing builds.

## What changes during staging

Staging fixes build metadata, inlines configuration templates and reads all
25 [translation dictionaries][dicts] before timing. The compiler still processes
the dictionary data and translation functions. Staging also discovers Malli
schemas in pinned sources and adapts imports, macro companions and browser exports.

Compilation still expands HSX components, event registrations, DataScript
generators and core.async state machines. The port uses smaller expanders
for core.match patterns and `go` bodies. Promesa emits `fn*` directly for
simple symbol bindings. Macro counts describe this port.

The [spec resolver](validation/resolver.inc) builds the set of public
`cljs.core` names once when the resolver initializes. Each lookup still
uses the caller's aliases, locals and imports. Older stages rebuilt the
set on every unqualified lookup that reached the core check. Restage
both engines together and keep those earlier timings separate.

The [calculator][calc] passes a nested resource macro to Instaparse's
`defparser`, which emits code to build the parser at application runtime.
The optional stress case passes a literal so Instaparse parses the grammar
during compilation. Keep results separate by the stage's `workload.edn` label.

```sh
bb --config "$config" "$bench/stage.bb" "$work/cache" "$work/literal" "$jar" --literal-grammar
LOGSEQ_MACRO_BYTES=134217728 bb --config "$config" "$bench/compare.bb" \
  "$work/literal" "$v8" "$bbp" "$work/stress" 1 4
```

## Read the evidence

Each output directory contains `inputs.edn` with ordered roots and file hashes,
a report such as `main.edn` with binary hashes, flags, paired times and medians,
and raw stats and traces under the case name. Each engine runs once with stats
before the timed pairs at each job count. Sampled process-tree RSS can miss
brief peaks and double-count shared pages. `:peak-sum` is a separate upper bound.

The runner checks the application's 394 local runtime namespaces and 2,718
require edges against pins derived independently from upstream source. The
editor and outliner have their own pins. The runner compares namespace sizes,
macro totals and JavaScript hashes across engines and job counts. Node checks
syntax without resolving imports or running the app.

The runner skips npm installation, JavaScript bundling and CSS processing.
Local JavaScript and npm imports remain external. The compiler processes the
SCI adapter. The interpreter lives outside the timed build in `logseq-sci-host`
([expected exports](ui/exports.edn)). Transit expects `transit-js`.
Browser APIs and global lookups, including Closure globals, remain untested.

Logseq provides an [AGPLv3 license][license]. The lock records dependency license
evidence, including an unknown license for logseq-schema and an unspecified EPL
version for cljs-time. Keep the original archives for their notices and provenance.

[modules]: https://github.com/logseq/logseq/blob/fa4ec18f5647fafaa75709f6d9c6fc12eb1d5988/shadow-cljs.edn#L17-L35
[init]: https://github.com/logseq/logseq/blob/fa4ec18f5647fafaa75709f6d9c6fc12eb1d5988/src/main/frontend/core.cljs#L84-L92
[loader]: https://github.com/logseq/logseq/blob/fa4ec18f5647fafaa75709f6d9c6fc12eb1d5988/src/main/frontend/components/lazy_editor.cljs#L30-L39
[deps]: https://github.com/logseq/logseq/blob/fa4ec18f5647fafaa75709f6d9c6fc12eb1d5988/deps.edn#L4
[dicts]: https://github.com/logseq/logseq/blob/fa4ec18f5647fafaa75709f6d9c6fc12eb1d5988/src/main/frontend/dicts.cljc#L15-L59
[calc]: https://github.com/logseq/logseq/blob/fa4ec18f5647fafaa75709f6d9c6fc12eb1d5988/src/main/frontend/extensions/calc.cljc#L18-L19
[license]: https://github.com/logseq/logseq/blob/fa4ec18f5647fafaa75709f6d9c6fc12eb1d5988/LICENSE.md
