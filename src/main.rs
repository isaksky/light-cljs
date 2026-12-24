// The CLI benefits from mimalloc; library consumers keep their own allocator.
#[cfg(not(target_arch = "wasm32"))]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

use std::{
    env,
    error::Error,
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::ExitCode,
    time::{Duration, Instant},
};

use light_cljs::analyzer::{AnalysisOptions, AnalysisWarning, analyze_named_with_macro_warnings};
use light_cljs::cache_key::{KeyEnvironment, NamespaceKeys, OutputLayout, SourceMapOutput};
use light_cljs::compile_stats::{CompileStats, PhaseTimes};
use light_cljs::source_map::{SourceFile, data_url};
use light_cljs::{
    ApplicationOptions, Define, LineIndex, MacroHost, OptimizationLevel, PreparedApplication,
    TokenKind, Tokenizer, parse, prepare_owned_application_with_slots,
};

#[cfg(light_bbp_linked)]
#[path = "goose/child.rs"]
mod bbp_child;
mod config_cli;
mod deps_cli;
mod dev_watch;
mod eval_cli;
mod init_cli;
mod packages;
mod repl_connect;
mod test_cli;

const USAGE: &str = "Usage:
  Create a project in the current directory:
    light-cljs init

  Builds (light-cljs.edn):
    light-cljs compile ID [ID ...] [FLAGS] [--print-config]
    light-cljs watch ID [ID ...] [FLAGS] [--print-config]
    light-cljs release ID [ID ...] [FLAGS] [--print-config]
    light-cljs cljs-repl ID [--print-length N] [--print-level N]
    light-cljs test [NAMESPACE ...] [--ns-regexp REGEX] [--source-paths DIR ...] [FLAGS]
    light-cljs deps [ID] [--mode dev|release] [--source-paths DIR ...] [DEPS_FLAGS]

  Builds defined by flags (reads no light-cljs.edn):
    light-cljs compile --entry NAMESPACE --source-paths DIR [...] [--out-dir DIR] [FLAGS]
    light-cljs release --entry NAMESPACE --source-paths DIR [...] [--out-dir DIR] [FLAGS]
    light-cljs watch --entry NAMESPACE --source-paths DIR [...] --out-dir DIR [WATCH_FLAGS]
    light-cljs cljs-repl [ID] --connect HOST:PORT [--print-length N] [--print-level N]

  Running code (embedded JavaScript engine):
    light-cljs [OPTIONS] -e EXPR [-e EXPR ...] [ARG ...]
    light-cljs [OPTIONS] -m NAMESPACE[/FUNCTION] [ARG ...]
    light-cljs [OPTIONS] FILE [ARG ...]
    light-cljs [OPTIONS] - [ARG ...]
    light-cljs repl [OPTIONS]

  Internal pipeline tools (tests, compiler debugging):
    light-cljs debug lex|parse [FILE|-|-e EXPR]
    light-cljs debug analyze|compile [FILE|-|-e EXPR] [FLAGS]

With debug lex, print raw tokens and byte spans from FILE, stdin, or -e EXPR.
With debug parse, print syntax nodes, child IDs, spans, and source text.
With debug analyze, print resolved expressions and binding IDs.
With debug compile, emit a JavaScript expression evaluating to the last form.
With --optimize LEVEL after debug compile, compile --entry (without --out-dir), or release, choose application optimization: none emits every definition as analyzed, prepare (the default for compile --entry) removes unused inert definitions and specializes calls, and advanced is the release mode (the default for release), which also embeds only the runtime units the program reaches.
With --define NS/NAME=VALUE after debug compile, compile --entry (without --out-dir), or release, replace the default of the goog-define NS/NAME at every level: true or false for a boolean, a number for a number, and the text as written for a string; at advanced, code only a define's other value runs is removed.
With --elide-asserts after debug compile, compile, watch, or release, omit every assert and fn :pre/:post check at every level, as upstream's :elide-asserts does; --no-elide-asserts keeps asserts (the default except in release, which elides them unless :compiler-options {:elide-asserts false} or --no-elide-asserts), and the last of the two flags wins; --define names only goog-define Vars.
With --no-load-tests after debug compile, compile, watch, or release, make every cljs.test/deftest expand to nil, as upstream's :load-tests false does, so tests written next to application code define nothing; --load-tests loads them, the default but in release, which omits them unless :compiler-options {:load-tests true} or --load-tests, and the last of the two flags wins.
With --macro-memory-limit N after debug compile, compile, release, or watch (for its startup build and its session), set the aggregate macro memory budget in bytes. The default is 67108864. With multiple jobs and separate persistent BBP application sessions, balanced namespace builds get one extra 64 MiB worker share (134217728 total), including on cache misses. Warning mode, cache blockers and compiler data readers disable the extra share. An explicit limit replaces the entire budget. Compiler data readers still default to 64 MiB each. BBP counts VM data. V8 counts heap and buffer storage. It is the only macro limit: a build has no deadline, and nothing caps how many macro expansions it runs or how many forms they generate.
With --source-map PATH after debug compile, compile --entry (without --out-dir), or release --entry (without --out-dir), also write a Source Map v3 of the output to PATH, at every level, and end the output with a //# sourceMappingURL comment naming the map's file, for JavaScript written next to it; source paths in the map are relative to its directory. With --source-map-inline the comment embeds the map instead, with paths relative to the current directory. With --source-map-include-sources the map also holds the text of every source.
With --stats after compile, release, or watch, also print to stderr what the build did: a light-cljs-stats 1 line, then one key value line per counter (the milliseconds of source resolution and parsing, analysis with macro expansion, deferred units, application preparation, emission and writing; the namespaces compiled, the macro calls executed, the peak of generated form nodes and the deferred units registered, analyzed, prepared and executed), then the trace.* lines of the exclusive-stage trace, then the memory.* lines (peak resident set, parsed trees and queued unit IR, and memory.live.* counting what the process still holds once the build is done: artifacts, engines, engine handles and bridge payloads), then [macro-calls-by-namespace] and the 20 namespaces with the most macro calls, one NAMESPACE COUNT line each. With --stats-file PATH (which implies --stats, not on watch) also write that trace to PATH as tab-separated rows: a light-cljs-trace 2 line, then stage, namespace, unit, execute and read rows (times in microseconds), each kind described by a # header row, for benchmarks/concurrency/dag.bb.
With --config KEY=EDN after debug compile, compile, release, or watch, give light.build/config the value EDN for the keyword KEY, written without its colon: --config app/flavor=:dev --config app/n=3. EDN is keywords, numbers, strings, booleans, nil and collections of them; a malformed value or a key given twice is an error, and an unset key reads as nil.
With compile, release, and watch (whose session starts from it), keep a persistent compiler cache in .light-cljs/cache under the current directory, or in DIR with --cache-dir DIR, created when missing: a namespace whose source, resolution, dependencies' keys, light.build inputs, options, configuration and compiler are unchanged is installed from its artifact instead of analyzed, so its macro calls do not run again, and every other namespace is analyzed and stored; a build whose every namespace has an artifact stores its output too, and a build of the same artifacts and emission options, chunked or one file without a source map or --size-report, writes that output instead of preparing and emitting the application. Output matches an uncached build for macros that follow the cache contract in docs/compiler-cache.md; with --no-cache nothing reads or writes a cache, a fresh uncached build. The directory is disposable and bounded (three artifacts per namespace and three outputs, or N of each with --cache-retention N, a positive integer, and 1 GiB of artifacts), and not for version control; --stats adds cache.* lines (cache.output.* saying whether the output was reused or stored) and a [cache-misses-and-bypasses] table. With --cache-blocker NS (repeatable), NS and every namespace whose compilation depends on it neither read nor write the cache, as do namespaces marked ^:light-cljs/no-cache (that namespace only) or ^:dev/always (with its compilation consumers).
With --jobs N after debug compile, compile, or release (experimental), allow the compilation N CPU work slots, the calling thread's included, so at most N-1 worker threads; the default is 1, since the speedup measured on a large program did not meet the design's gate (docs/compiler-concurrency.md). Sources are read and parsed on that pool, and deferred units are analyzed on it, by workers in isolated JavaScript heaps whose compile-time state the others do not see, as far as --macro-memory-limit allows, and by workers without an engine, which take only units that expand no JavaScript macro. With --stats the report adds pool.* lines on what the pool did: its workers, those with an engine and the units the others analyzed, time and utilization, jobs, claims, steals, parks, peak queue depth and lock contention. Warnings and errors do not depend on N: a failed build reports the first failing unit's error in source order, cancels the workers' other work and writes nothing. BBP shares one 64 MiB default budget across all jobs when the build qualifies for immutable form graphs. For separate BBP application sessions or V8 isolates, the calling thread reserves the first 64 MiB of --macro-memory-limit or the full limit if smaller. Each additional 64 MiB allows another worker engine, up to seven for BBP (three for V8). A memory failure depends on scheduling, so its message may differ between job counts. Output does not depend on N but for a macro effect in one namespace's definitions observed from another; declare its provider with --cache-blocker NS (repeatable, with or without --cache-dir), and NS and every namespace requiring it, transitively, or naming it in a symbol analyze their definitions on the calling thread's isolate in source order, as with one job. ^:light-cljs/no-cache gives no such affinity, and an undeclared provider is treated as pure. Every other phase still runs on the calling thread (docs/compiler-concurrency.md).
With --size-report after debug compile, compile --entry (without --out-dir), or release, also print to stderr which runtime units the output embeds, with their bytes and the source expression that first demanded each.
With --pseudo-names after debug compile, compile --entry (without --out-dir), or release, keep advanced output readable for debugging: the compiler's own names, the keyed protocol and field names whole, the runtime with its comments and the emitter's layout, instead of short names and no whitespace.
With --runtime-key KEY after debug compile, compile --entry (without --out-dir), or release, a nonempty string, derive the output's runtime key from KEY as well as from its text and level, so that two builds of one program keep their values apart on one page and two different outputs whose keys collide can be loaded side by side (docs/value-layout.md, section 1); a dev build refuses it.
Repeat --entry NS to load namespaces. Use --init-fn NS/FN to call a function once on startup.
Repeat --export NAME=NS/VAR to publish ES module bindings, including default. Both --init-fn and --export include their namespaces automatically.
With --bundler esbuild (or :bundler :esbuild in a browser build), bundle packages for dev or write a minified release under bundle/. Install esbuild locally or set ESBUILD.
JavaScript package requires such as [\"react\" :as r] read globalThis.lightCljsPackages[\"react\"], supplied by the host.
With --esm, emit one ES module for a bundler instead: packages become static imports and only explicit exports are published.
With release --entry ... --out-dir DIR, write a chunked build into DIR (created when missing): ES modules as with --esm, the startup chunk NAMESPACE.js, and one chunk per group of namespaces only light.lazy/loadable targets reach, which light.lazy/load imports; and chunks.json, which describes them. Other files in DIR are left alone. It works at every --optimize level; at advanced each chunk embeds the runtime units only its roots need, and --size-report lists per chunk its bytes, definitions, constants and runtime units with what first demanded each; the source map flags are refused; a program without loadables is one file, its --esm output.
With compile --entry ... --out-dir DIR, write a reloadable dev build into DIR: runtime.js (the runtime, once), client.js, one NAMESPACE.js unit with its source map per namespace in dependency order, manifest.json and index.js, which loads them in order. Definitions live in a registry, so a unit evaluated again replaces its namespace for every caller; the build runs at none semantics, with warnings for undeclared Vars and arity conflicts.
With compile, watch or release first and --entry, --init-fn or --export (with no build id), read no light-cljs.edn and take every setting from flags and defaults (relative paths resolve against the current directory): compile without --out-dir writes a single program to stdout with dev defaults (prepare, asserts kept, deftest loaded), accepting --optimize, --esm, --source-map*, --size-report, --pseudo-names, --runtime-key, --define, --elide-asserts, --no-elide-asserts, --load-tests, --no-load-tests, --warnings, --checked-arrays-*, --config, --cache-*, --macro-memory-limit, --jobs, and --stats; compile with --out-dir DIR writes a reloadable dev build into DIR (accepting --warnings, --checked-arrays-* and --no-elide-asserts; refusing --esm, --optimize, --size-report, --pseudo-names, --runtime-key, --define and --source-map*); release writes a chunked release build into DIR with --out-dir DIR (excluding source map flags) or a single-file release program to stdout without --out-dir, with release defaults (advanced, asserts elided, deftest omitted, undoable with --optimize, --no-elide-asserts and --load-tests); watch requires --source-paths DIR and --out-dir DIR and runs the flag-defined watch, starting the HTTP server only with --serve PORT. --config-merge and --print-config are refused on flag-defined builds.
With compile, watch or release first and build IDs (each written with or without its colon), run those builds of light-cljs.edn, the configuration file in the current directory or the nearest parent, whose directory every relative path in the file and in the flags resolves against (docs/build-configuration.md): compile writes each build's dev build, and release its chunked release build at its :optimizations, :advanced by default, with asserts elided as shadow-cljs's release mode does unless :compiler-options {:elide-asserts false} or --no-elide-asserts, one build after another in the order named, stopping at the first failure; watch writes each build's dev build and watches it, each build on a thread of its own in one process, their startup builds one after another in the order named, always serving them, as shadow-cljs does, from one server on :http's host and port (127.0.0.1 and 9630 by default, 0 for any free port; a port in use gives way to the next one upward unless :http {:strict true}), each build under /ID/ and the first also at /, polling the shared :source-paths once for every build and naming the build at the start of its lines on stderr and of its messages in the overlay ([:ID] recompiled ...), answering nREPL there unless :nrepl false, with :nrepl {:port N} as --nrepl N (.nrepl-port goes in the project directory), :fs-watch {:loop-wait N} as --poll-ms N and :devtools {:reload-strategy :full} as --reload-dependents, and writes the bound port into http.port in :cache-root (.light-cljs by default) while it runs; it reads light-cljs.edn again when the file is saved: an invalid file is reported, on stderr and in the overlays, and the builds keep running, a change of a build's settings restarts that build in the same process, a top-level change every build, from the cache, with connected pages reconnecting, and a change of :http, :nrepl or :fs-watch is reported as applying once the watch starts again. Flags after the ids override the file for every build named: --no-elide-asserts and --warnings (and for release --checked-arrays-warn and --checked-arrays-error) apply too; --serve PORT binds that port or fails, and --no-nrepl is :nrepl false; --source-paths replaces :source-paths, --config sets its key of :config, --cache-dir names the store and turns the cache on, --no-cache turns it off, --cache-blocker adds to the file's blockers, and --cache-retention N replaces the top-level :cache-retention N. With --config-merge DATA (repeatable), EDN text starting with { or a file, its map of build keys is deep-merged over each build after its :dev or :release map. With --print-config, print each build's configuration instead of building it, as EDN a light-cljs.edn could hold: the top-level settings the command reads and the build, merged, flags included, each value with its origin in a ; comment (light-cljs.edn:LINE:COLUMN, (:release) for a mode map, from VARIABLE for #light-cljs/env, LIGHT_CLJS:LINE:COLUMN, --config-merge N:LINE:COLUMN, the flag and what it replaced, or default), one block per id headed ;; build :ID, MODE mode, from PATH; nothing compiles, is written or opens the cache. --entry and --out-dir take one build id; --esm and the source map flags are refused, and watch-only flags are refused except by watch.
With cljs-repl ID first, evaluate forms read from stdin in the runtimes of build ID of the running light-cljs watch of light-cljs.edn, found as the commands above find it, connected to 127.0.0.1 on the port the watch wrote into http.port in :cache-root, with its session bound to the build as if its first form were (light.dev/repl :ID), in the build's entry namespace; with --connect HOST:PORT (with an optional ID), read no light-cljs.edn and connect to the watch serving at HOST:PORT instead, binding to its only build when no ID is given (or requiring an ID if the watch runs several builds); it takes --print-length and --print-level, and never starts a watch: without one running for the file, or when the watch runs no build ID, it is an error. A build with :target :node-test or :browser-test takes no :modules: its entry is a cljs.test runner light-cljs generates for the namespaces under :source-paths whose name the JavaScript regular expression :ns-regexp finds a match in (-test$ by default); with :autorun true a :node-test build runs in Node after compile and release, which fail when its tests do, and after each watch step that compiles, and a :browser-test page runs its tests again after each reload (docs/build-configuration.md, Test builds). Flag-defined builds (compile|watch|release --entry), cljs-repl --connect, and debug never read light-cljs.edn.
With test first, discover the cljs.test namespaces of the --source-paths DIRs (or of the :source-paths of light-cljs.edn, found as the commands above find it), those named and those whose name the JavaScript regular expression of --ns-regexp finds a match in (-test$ when neither is given), compile a runner of them with the persistent compiler cache as compile --entry does, and run it in the embedded JavaScript engine with console but no timers, DOM or Node APIs, draining its promise jobs, so synchronous and promise-based tests run; the report goes to stdout, and the exit status is nonzero unless every test passed (light-cljs test --help).
With deps first, inspect resolved source dependencies, selected coordinates, overrides, exclusions, skipped platform coordinates, repeated nodes, and effective source root origins without compiling (light-cljs deps --help).
With --deps (or :deps true / :deps {:aliases [...]} in light-cljs.edn), resolve source roots from deps.edn (next to light-cljs.edn when configured, or in the current directory otherwise) and merge them after project :source-paths / --source-paths; --deps-file PATH names another deps.edn manifest, --deps-alias ALIAS selects a root alias (:extra-paths, :extra-deps, :override-deps; repeatable, in order), and --no-deps disables :deps. An unrelated deps.edn is never read without explicit activation.
Errors cause a nonzero exit status; diagnostics include line/byte-column.";

const DEBUG_USAGE: &str = "Usage: light-cljs debug lex     [FILE|-|-e EXPR]\n       light-cljs debug parse   [FILE|-|-e EXPR]\n       light-cljs debug analyze [FILE|-|-e EXPR] [--warnings] [--checked-arrays-warn|--checked-arrays-error]\n       light-cljs debug compile [FILE|-|-e EXPR] [--warnings] [--checked-arrays-warn|--checked-arrays-error] [COMPILE_FLAGS]\n\nInternal compiler pipeline tools. Read UTF-8 from FILE, stdin (- or omitted), or -e EXPR.\n  lex      Print raw tokens and byte spans.\n  parse    Print syntax nodes, child IDs, spans, and source text.\n  analyze  Print resolved expressions and binding IDs.\n  compile  Emit a JavaScript expression evaluating to the last form.";

fn print_warnings(warnings: &[AnalysisWarning]) {
    print_tagged_warnings("", warnings);
}

/// [`print_warnings`], each line after `tag`: a watched build's `[:ID] `.
fn print_tagged_warnings(tag: &str, warnings: &[AnalysisWarning]) {
    for warning in warnings {
        if let Some(file) = &warning.file {
            let (line, column) = warning.line_column.unwrap_or((1, 1));
            eprintln!(
                "{tag}WARNING: {file}:{line}:{column}: {} [{}] (bytes {}..{})",
                warning.message, warning.kind, warning.span.start, warning.span.end
            );
        } else {
            // Fallback for warnings without a file (only the embedding API
            // `analyze_with_warnings` can produce those).
            eprintln!(
                "{tag}WARNING: {} [{}] (source {}, bytes {}..{})",
                warning.message,
                warning.kind,
                warning.source_index,
                warning.span.start,
                warning.span.end
            );
        }
    }
}

/// The positive integer value of a counting flag such as `--jobs`.
fn count_flag(
    flag: &str,
    args: &mut impl Iterator<Item = std::ffi::OsString>,
) -> Result<u64, Box<dyn Error>> {
    let value = args
        .next()
        .ok_or_else(|| format!("{flag} requires a number"))?;
    let value = value.to_string_lossy();
    value
        .parse::<u64>()
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| format!("{flag} requires a positive integer, got {value}").into())
}

/// The value of `--cache-retention N`, of `compile`, `release` and `watch`: the
/// artifacts the compiler cache keeps per namespace, a positive integer.
fn cache_retention(
    args: &mut impl Iterator<Item = std::ffi::OsString>,
) -> Result<usize, Box<dyn Error>> {
    let flag = "--cache-retention";
    let count = count_flag(flag, args)?;
    usize::try_from(count).map_err(|_| format!("{flag} {count} is too large").into())
}

/// What trimming the store keeps: the default, with `--cache-retention N`'s
/// artifacts per namespace when given.
fn retention(per_namespace: Option<usize>) -> light_cljs::artifact_store::Retention {
    let mut retention = light_cljs::artifact_store::Retention::default();
    if let Some(per_namespace) = per_namespace {
        retention.per_namespace = per_namespace;
    }
    retention
}

fn optimization_level(
    args: &mut impl Iterator<Item = std::ffi::OsString>,
) -> Result<OptimizationLevel, Box<dyn Error>> {
    let level = args
        .next()
        .ok_or("--optimize requires a level: none, prepare or advanced")?;
    Ok(level.to_string_lossy().parse()?)
}

/// The macro limit flag `compile`, `release` and `watch` accept,
/// `--macro-memory-limit`, which keeps its default when not given. It is the
/// only one: a build has no deadline and nothing counts its macro
/// expansions against a limit.
#[derive(Clone, Default)]
pub(crate) struct MacroLimitFlags {
    /// `--macro-memory-limit N`: the macro session heap in bytes.
    memory_limit: Option<usize>,
}

impl MacroLimitFlags {
    /// Consume `flag` and its value when it is one of these flags.
    pub(crate) fn accept(
        &mut self,
        flag: &str,
        args: &mut impl Iterator<Item = std::ffi::OsString>,
    ) -> Result<bool, Box<dyn Error>> {
        match flag {
            "--macro-memory-limit" => self.memory_limit = Some(count_flag(flag, args)? as usize),
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Set the memory limit of `engine`, a macro host's or a session's, to
    /// the value given.
    pub(crate) fn apply(&self, engine: &mut light_cljs::evaluator::EvaluatorOptions) {
        if let Some(bytes) = self.memory_limit {
            engine.memory_limit = bytes;
        }
    }
}

/// The application options `compile`/`release` collect: `--optimize`,
/// `--size-report`, `--pseudo-names`, `--define`, `--elide-asserts` and the
/// source map flags.
#[derive(Default)]
struct CompileFlags {
    /// `--source-map PATH`: where to write the source map.
    source_map: Option<PathBuf>,
    /// `--source-map-inline`: embed the source map in the output.
    source_map_inline: bool,
    /// `--source-map-include-sources`: the map holds the sources' text.
    include_sources: bool,
    level: OptimizationLevel,
    /// Whether `--optimize` was given, which a dev build refuses.
    optimize: bool,
    size_report: bool,
    pseudo_names: bool,
    /// `--runtime-key KEY`: changes the release output's runtime key.
    runtime_key: Option<String>,
    /// `NS/NAME=VALUE` texts, read against the program once it is analyzed.
    defines: Vec<String>,
    /// Omit assertions (`Some(true)` for `--elide-asserts`, `Some(false)` for
    /// `--no-elide-asserts`), a setting of analysis rather than of the
    /// application.
    elide_asserts: Option<bool>,
    /// `--load-tests` (`Some(true)`) or `--no-load-tests` (`Some(false)`),
    /// the last one given: whether `cljs.test/deftest` defines its test.
    load_tests: Option<bool>,
    /// The macro limit flags.
    macro_limits: MacroLimitFlags,
    /// `--stats`: print phase times and macro calls to stderr.
    stats: bool,
    /// `--stats-file PATH`: also write the trace there (`--stats` implied).
    stats_file: Option<PathBuf>,
    /// `--config KEY=EDN`: what `light.build/config` answers.
    configuration: light_cljs::BuildConfiguration,
    /// `--cache-dir DIR`: the persistent compiler cache.
    cache_dir: Option<PathBuf>,
    /// `--no-cache`: neither read nor write the persistent compiler cache.
    no_cache: bool,
    /// `--cache-blocker NS`, repeatable.
    cache_blockers: Vec<String>,
    /// `--cache-retention N`: the artifacts the store keeps per namespace,
    /// three when not given.
    cache_retention: Option<usize>,
    /// `--jobs N`: CPU work slots, the calling thread's included.
    jobs: light_cljs::scheduler::Slots,
}

/// The configuration key `cljs.test/deftest` reads, as upstream's
/// `cljs.analyzer/*load-tests*`: `false` turns every `deftest` into `nil`.
const LOAD_TESTS_KEY: &str = "light-cljs/load-tests";

/// Record whether tests load in `configuration`, which every namespace's
/// cache key covers. Loading is the default, so the key is set only to turn
/// it off, or to override a `light-cljs/load-tests` the configuration
/// already holds: a build that loads tests keeps the configuration, and its
/// cache keys, of a build that never named the option.
fn apply_load_tests(configuration: &mut light_cljs::BuildConfiguration, load: bool) {
    if !load || configuration.get(LOAD_TESTS_KEY).is_some() {
        configuration
            .set(LOAD_TESTS_KEY, if load { "true" } else { "false" })
            .expect("the load-tests key and value are valid EDN");
    }
}

/// The emission options of a `compile --entry` / `release --entry` build, owned.
struct EmissionSettings {
    application: ApplicationOptions,
    layout: OutputLayout,
    source_map: SourceMapOutput,
    include_sources: bool,
}

impl EmissionSettings {
    fn options(&self) -> light_cljs::cache_key::EmissionOptions<'_> {
        light_cljs::cache_key::EmissionOptions {
            application: &self.application,
            layout: self.layout.clone(),
            source_map: self.source_map.clone(),
            include_sources: self.include_sources,
            // The chunk plan exists only once the program is emitted.
            modules: None,
        }
    }
}

impl CompileFlags {
    /// Consume `flag` and its value when it is one of these flags.
    fn accept(
        &mut self,
        flag: &str,
        args: &mut impl Iterator<Item = std::ffi::OsString>,
    ) -> Result<bool, Box<dyn Error>> {
        match flag {
            "--optimize" => {
                self.level = optimization_level(args)?;
                self.optimize = true;
            }
            "--size-report" => self.size_report = true,
            "--stats" => self.stats = true,
            "--stats-file" => {
                self.stats = true;
                self.stats_file = Some(PathBuf::from(
                    args.next().ok_or("--stats-file requires a path")?,
                ));
            }
            "--pseudo-names" => self.pseudo_names = true,
            "--runtime-key" => {
                let key = args
                    .next()
                    .ok_or("--runtime-key requires a string")?
                    .into_string()
                    .map_err(|_| "--runtime-key must be valid UTF-8")?;
                if key.is_empty() {
                    return Err("--runtime-key requires a nonempty string".into());
                }
                self.runtime_key = Some(key);
            }
            "--elide-asserts" => self.elide_asserts = Some(true),
            "--no-elide-asserts" => self.elide_asserts = Some(false),
            "--load-tests" => self.load_tests = Some(true),
            "--no-load-tests" => self.load_tests = Some(false),
            "--source-map" => {
                self.source_map = Some(PathBuf::from(
                    args.next().ok_or("--source-map requires a path")?,
                ));
            }
            "--source-map-inline" => self.source_map_inline = true,
            "--source-map-include-sources" => self.include_sources = true,
            "--define" => self.defines.push(
                args.next()
                    .ok_or("--define requires NS/NAME=VALUE")?
                    .into_string()
                    .map_err(|_| "--define must be valid UTF-8")?,
            ),
            "--config" => {
                let text = args
                    .next()
                    .ok_or("--config requires KEY=EDN")?
                    .into_string()
                    .map_err(|_| "--config must be valid UTF-8")?;
                self.configuration
                    .insert_text(&text)
                    .map_err(|error| format!("--config {text}: {error}"))?;
            }
            "--cache-dir" => {
                self.cache_dir = Some(PathBuf::from(
                    args.next().ok_or("--cache-dir requires a directory")?,
                ));
            }
            "--no-cache" => self.no_cache = true,
            "--cache-retention" => self.cache_retention = Some(cache_retention(args)?),
            "--jobs" => {
                self.jobs = usize::try_from(count_flag(flag, args)?)
                    .ok()
                    .and_then(light_cljs::scheduler::Slots::new)
                    .ok_or("--jobs requires a positive integer")?;
            }
            "--cache-blocker" => self.cache_blockers.push(
                args.next()
                    .ok_or("--cache-blocker requires a namespace")?
                    .into_string()
                    .map_err(|_| "--cache-blocker must be valid UTF-8")?,
            ),
            _ => return self.macro_limits.accept(flag, args),
        }
        Ok(true)
    }

    /// The persistent cache options: in `--cache-dir DIR`, or in
    /// [`light_cljs::compile_cache::DEFAULT_DIR`], or none with `--no-cache`.
    fn cache(&self) -> Option<light_cljs::compile_cache::CacheOptions> {
        if self.no_cache {
            return None;
        }
        Some(light_cljs::compile_cache::CacheOptions {
            dir: self
                .cache_dir
                .clone()
                .unwrap_or_else(|| PathBuf::from(light_cljs::compile_cache::DEFAULT_DIR)),
            blockers: self.cache_blockers.clone(),
            retention: retention(self.cache_retention),
        })
    }

    /// The macro host that analyzes the program.
    fn host(&self) -> MacroHost {
        let mut host = MacroHost::new();
        host.set_assertions(!self.elide_asserts.unwrap_or(false));
        host.opaque_packages = true;
        let mut configuration = self.configuration.clone();
        if let Some(load) = self.load_tests {
            apply_load_tests(&mut configuration, load);
        }
        host.set_build_configuration(configuration);
        self.macro_limits.apply(&mut host.evaluator_options);
        #[cfg(light_bbp)]
        {
            host.enable_bbp_drain_assist();
            if self.macro_limits.memory_limit.is_none() {
                host.enable_default_bbp_worker();
            }
        }
        host
    }

    /// What the emission key of output written as `layout` covers, or
    /// `None` when a define does not parse (the build reports it).
    fn emission(
        &self,
        program: &light_cljs::Program,
        layout: OutputLayout,
    ) -> Option<EmissionSettings> {
        Some(EmissionSettings {
            application: self.options(program).ok()?,
            layout,
            source_map: match (&self.source_map, self.source_map_inline) {
                (Some(path), _) => SourceMapOutput::File(path.to_string_lossy().into_owned()),
                (None, true) => SourceMapOutput::Inline,
                (None, false) => SourceMapOutput::None,
            },
            include_sources: self.include_sources,
        })
    }

    /// The application options for `program`.
    fn options(&self, program: &light_cljs::Program) -> Result<ApplicationOptions, Box<dyn Error>> {
        let mut options = ApplicationOptions::new(self.level);
        options.pseudo_names = self.pseudo_names;
        options.runtime_key = self.runtime_key.clone();
        for text in &self.defines {
            options.defines.push(Define::parse(program, text)?);
        }
        Ok(options)
    }
}

impl CompileFlags {
    /// The output of `prepared`, an ES module with `esm`, and with a source
    /// map flag also its source map: embedded, or with `--source-map PATH`
    /// returned as the text [`Self::write_map`] writes to PATH.
    /// `sources` are the program's source files by source index: each path
    /// as given (or a name such as `<text>.cljc`) and its text.
    fn output(
        &self,
        prepared: &PreparedApplication,
        esm: bool,
        sources: &[(&Path, &str)],
    ) -> Result<(String, Option<String>), Box<dyn Error>> {
        if self.source_map.is_some() && self.source_map_inline {
            return Err("--source-map and --source-map-inline exclude each other".into());
        }
        if self.source_map.is_none() && !self.source_map_inline {
            if self.include_sources {
                return Err(
                    "--source-map-include-sources requires --source-map PATH or --source-map-inline"
                        .into(),
                );
            }
            let code = if esm {
                prepared.emit_esm_with_slots(self.jobs)
            } else {
                prepared.emit_js_with_slots(self.jobs)
            };
            return Ok((code, None));
        }
        let (mut code, mapping) = if esm {
            prepared.emit_esm_mapped_with_slots(self.jobs)
        } else {
            prepared.emit_js_mapped_with_slots(self.jobs)
        };
        // Sources are named relative to the map's directory, or for an
        // embedded map the current directory.
        let base = match self.source_map.as_deref().and_then(Path::parent) {
            Some(directory) if !directory.as_os_str().is_empty() => directory.to_path_buf(),
            _ => env::current_dir()?,
        };
        let base = light_cljs::canonical_path::canonicalize(&base).unwrap_or(base);
        let urls = sources
            .iter()
            .map(|(path, _)| source_url(path, &base))
            .collect::<Vec<_>>();
        let files = urls
            .iter()
            .zip(sources)
            .map(|(url, (_, text))| SourceFile { url, text })
            .collect::<Vec<_>>();
        let name = self
            .source_map
            .as_deref()
            .and_then(Path::file_name)
            .map(|name| name.to_string_lossy());
        let file = name.as_deref().and_then(|name| name.strip_suffix(".map"));
        let json = mapping.to_json(file, &files, self.include_sources);
        let (url, map) = match (&self.source_map, &name) {
            (Some(_), Some(name)) => (url_segment(name), Some(json)),
            (Some(path), None) => {
                return Err(format!("--source-map needs a file name: {}", path.display()).into());
            }
            _ => (data_url(&json), None),
        };
        code.push_str("//# sourceMappingURL=");
        code.push_str(&url);
        code.push('\n');
        Ok((code, map))
    }

    /// Write the source map [`Self::output`] returned to `--source-map PATH`.
    fn write_map(&self, map: Option<String>) -> Result<(), Box<dyn Error>> {
        if let (Some(path), Some(json)) = (&self.source_map, map) {
            fs::write(path, json)
                .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
        }
        Ok(())
    }
}

/// The `sources` entry of the source at `path`: relative to the directory
/// `base` when the file exists, else the name as given (`<text>.cljc`).
fn source_url(path: &Path, base: &Path) -> String {
    let Ok(path) = light_cljs::canonical_path::canonicalize(path) else {
        return path
            .to_string_lossy()
            .split(['/', '\\'])
            .map(url_segment)
            .collect::<Vec<_>>()
            .join("/");
    };
    let parts = path.components().collect::<Vec<_>>();
    let base = base.components().collect::<Vec<_>>();
    let common = parts.iter().zip(&base).take_while(|(a, b)| a == b).count();
    if common == 0 {
        // Another drive: an absolute URL.
        return format!(
            "file:///{}",
            path.to_string_lossy()
                .split(['/', '\\'])
                .filter(|part| !part.is_empty())
                .map(|part| if part.ends_with(':') {
                    part.to_owned()
                } else {
                    url_segment(part)
                })
                .collect::<Vec<_>>()
                .join("/")
        );
    }
    std::iter::repeat_n("..".to_owned(), base.len() - common)
        .chain(
            parts[common..]
                .iter()
                .map(|part| url_segment(&part.as_os_str().to_string_lossy())),
        )
        .collect::<Vec<_>>()
        .join("/")
}

/// `text` as one segment of a URL path, percent-encoded, `:` too, so that
/// a first segment never reads as a scheme.
fn url_segment(text: &str) -> String {
    let mut segment = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~!$&'()*+,;=@".contains(&byte) {
            segment.push(char::from(byte));
        } else {
            segment.push_str(&format!("%{byte:02X}"));
        }
    }
    segment
}

/// Print the retention report of `prepared` to stderr (`--size-report`).
fn print_size_report(prepared: &light_cljs::PreparedApplication) -> io::Result<()> {
    write!(io::stderr().lock(), "{}", prepared.retention())
}

/// Write the dev build of `program` (`compile --entry ... --out-dir`) into `out_dir`.
/// `sources` are the program's source files by source index. `build` is the
/// build of light-cljs.edn it is, if any, part of its identity
/// ([`light_cljs::dev_build::write_dev_build_on`]). With `phases`
/// (`--stats`), add the emission and write times to them.
fn write_dev_build(
    program: &mut light_cljs::Program,
    sources: &[(PathBuf, String)],
    out_dir: &Path,
    build: Option<&str>,
    phases: Option<&mut PhaseTimes>,
) -> Result<(), Box<dyn Error>> {
    write_dev_build_on(
        program,
        sources,
        out_dir,
        build,
        phases,
        light_cljs::scheduler::Slots::ONE,
    )
}

/// [`write_dev_build`] running on `slots` CPU work slots (`--jobs N`),
/// streaming each namespace unit and source map directly to `out_dir`.
fn write_dev_build_on(
    program: &mut light_cljs::Program,
    sources: &[(PathBuf, String)],
    out_dir: &Path,
    build: Option<&str>,
    phases: Option<&mut PhaseTimes>,
    slots: light_cljs::scheduler::Slots,
) -> Result<(), Box<dyn Error>> {
    let started = phases.is_some().then(Instant::now);
    program.flatten_leaves();
    fs::create_dir_all(out_dir)
        .map_err(|error| format!("cannot create {}: {error}", out_dir.display()))?;
    // Source maps name the sources relative to the build directory.
    let base = light_cljs::canonical_path::canonicalize(out_dir)?;
    let urls = sources
        .iter()
        .map(|(path, _)| source_url(path, &base))
        .collect::<Vec<_>>();
    let files = urls
        .iter()
        .zip(sources)
        .map(|(url, (_, text))| SourceFile { url, text })
        .collect::<Vec<_>>();
    let setup = started.map_or(Duration::ZERO, |started| started.elapsed());
    let timing = light_cljs::dev_build::write_dev_build_on(
        program,
        &files,
        build,
        out_dir,
        slots,
        phases.is_some(),
    )?;
    if let Some(phases) = phases {
        phases.emission += setup + timing.emission;
        phases.write += timing.write;
    }
    Ok(())
}

/// Write the files of a chunked build (`release --entry ... --out-dir`)
/// into `out_dir`, created when missing: each chunk file and `chunks.json`,
/// its manifest, as names and texts. Other files in `out_dir` stay as they
/// are.
fn write_files<'a>(
    out_dir: &Path,
    files: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(out_dir)
        .map_err(|error| format!("cannot create {}: {error}", out_dir.display()))?;
    for (name, text) in files {
        // A chunk is named after namespaces, which never hold a path
        // separator; refuse to write anywhere but `out_dir` regardless.
        if Path::new(name).file_name() != Some(name.as_ref()) {
            return Err(format!("chunk file name {name:?} is not a plain file name").into());
        }
        let path = out_dir.join(name);
        fs::write(&path, text)
            .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    }
    Ok(())
}

/// The namespace options of a build: `--entry`, `--source-paths`, `--deps`,
/// `--deps-file`, `--deps-alias`, `--no-deps`, `--esm`, dev-build mode (`reloadable`), and
/// `--out-dir`.
#[derive(Default)]
struct NamespaceFlags {
    module: light_cljs::module::Module,
    roots: Vec<PathBuf>,
    deps: light_cljs::source_deps::DepsFlag,
    esm: bool,
    packages: packages::Packages,
    reloadable: bool,
    out_dir: Option<PathBuf>,
    /// The build of light-cljs.edn being compiled (`compile ID`), no flag's:
    /// a dev build registers it with its entry as its identity.
    build: Option<String>,
}

fn module_flag(
    module: &mut light_cljs::module::Module,
    flag: &str,
    value: std::ffi::OsString,
) -> Result<(), String> {
    let value = value
        .into_string()
        .map_err(|_| format!("{flag} requires valid UTF-8"))?;
    match flag {
        "--entry" => module.entries.push(value),
        "--init-fn" if module.init_fn.is_none() => module.init_fn = Some(value),
        "--init-fn" => return Err("--init-fn may only be specified once".into()),
        "--export" => {
            let (name, var) = value
                .split_once('=')
                .ok_or("--export requires NAME=NS/VAR")?;
            module.exports.push((name.to_owned(), var.to_owned()));
        }
        _ => unreachable!(),
    }
    Ok(())
}

impl NamespaceFlags {
    /// Consume `flag` and its value when it is one of these flags.
    fn accept(
        &mut self,
        flag: &str,
        args: &mut impl Iterator<Item = std::ffi::OsString>,
    ) -> Result<bool, Box<dyn Error>> {
        match flag {
            "--esm" => self.esm = true,
            "--bundler" => {
                self.packages =
                    packages::Packages::from_flag(args.next().ok_or("--bundler requires a value")?)?
            }
            "--out-dir" => {
                self.out_dir = Some(PathBuf::from(
                    args.next().ok_or("--out-dir requires a directory")?,
                ));
            }
            "--entry" | "--init-fn" | "--export" => {
                let value = args.next().ok_or_else(|| {
                    if flag == "--entry" {
                        "--entry requires a namespace".to_owned()
                    } else {
                        format!("{flag} requires a value")
                    }
                })?;
                module_flag(&mut self.module, flag, value)?;
            }
            "--source-paths" => self.roots.push(PathBuf::from(
                args.next().ok_or("--source-paths requires a directory")?,
            )),
            _ if self.deps.accept(flag, args)? => {}
            _ => return Ok(false),
        }
        Ok(true)
    }
}

/// Compile the namespace build `namespace` and `flags` describe: what the
/// `compile` and `release` commands run for each build.
fn build_namespace(
    namespace: NamespaceFlags,
    options: AnalysisOptions,
    flags: CompileFlags,
) -> Result<(), Box<dyn Error>> {
    if matches!(namespace.packages, packages::Packages::Browser(_)) && namespace.out_dir.is_none() {
        return Err("--bundler requires --out-dir DIR".into());
    }
    build_namespace_into(namespace, options, flags, None)
}

/// [`build_namespace`], which writes output that is one file to stdout, or
/// to `capture` when given (`light-cljs test`, which runs it).
fn build_namespace_into(
    namespace: NamespaceFlags,
    mut options: AnalysisOptions,
    flags: CompileFlags,
    mut capture: Option<&mut String>,
) -> Result<(), Box<dyn Error>> {
    let mut write_output = |text: &str| -> io::Result<()> {
        match capture.as_deref_mut() {
            Some(captured) => {
                captured.push_str(text);
                Ok(())
            }
            None => io::stdout().lock().write_all(text.as_bytes()),
        }
    };
    let NamespaceFlags {
        module,
        roots,
        deps: _,
        mut esm,
        packages,
        reloadable,
        out_dir,
        build,
    } = namespace;
    let entry = module.entry()?.to_owned();
    if !module.exports.is_empty() && !esm && out_dir.is_none() {
        return Err("--export requires --esm or --out-dir".into());
    }
    if flags.no_cache && flags.cache_dir.is_some() {
        return Err("--no-cache and --cache-dir exclude each other".into());
    }
    if reloadable && out_dir.is_none() {
        return Err("dev build requires --out-dir DIR".into());
    }
    // Outside dev builds, --out-dir writes a chunked build, ES modules
    // without source maps.
    if !reloadable && out_dir.is_some() {
        if flags.source_map.is_some() || flags.source_map_inline || flags.include_sources {
            return Err("--out-dir writes one ES module per chunk without source maps; it excludes --source-map, --source-map-inline and --source-map-include-sources".into());
        }
        esm = true;
    }
    if reloadable {
        if esm
            || flags.optimize
            || flags.size_report
            || flags.pseudo_names
            || flags.runtime_key.is_some()
            || !flags.defines.is_empty()
            || flags.source_map.is_some()
            || flags.source_map_inline
            || flags.include_sources
        {
            return Err("dev build writes at none semantics with source maps; it excludes --esm, --optimize, --size-report, --pseudo-names, --runtime-key, --define and the --source-map flags".into());
        }
        // Dev compilation reports undeclared Vars and arity conflicts as
        // warnings (docs/dev-workflow.md, "Dev-mode contract").
        options.warning_mode = true;
    }
    let begun = Instant::now();
    let mut stats = flags.stats.then(CompileStats::new);
    let mut warnings = Vec::new();
    let layout = if reloadable {
        OutputLayout::Reloadable
    } else if out_dir.is_some() {
        OutputLayout::Chunks
    } else if esm {
        OutputLayout::Module
    } else {
        OutputLayout::Script
    };
    let cache = flags.cache();
    let mut outputs = None;
    let program = match &cache {
        Some(cache) => light_cljs::compiler::analyze_module_cached_output(
            &module,
            &roots,
            &mut flags.host(),
            options,
            &mut warnings,
            cache,
            stats.as_mut(),
            flags.jobs,
        )
        .map(|(program, files, output)| {
            outputs = Some(output);
            (program, files)
        }),
        None => analyze_entry_on(
            &module,
            &entry,
            &roots,
            &mut flags.host(),
            options,
            &mut warnings,
            stats.as_mut(),
            None,
            &|program| flags.emission(program, layout.clone()),
            flags.jobs,
            &flags.cache_blockers,
        ),
    };
    if options.warning_mode {
        if esm || reloadable {
            warnings.retain(AnalysisWarning::applies_to_module);
        }
        print_warnings(&warnings);
    }
    let (mut program, mut files) = match program {
        Ok(program) => program,
        Err(error) => {
            // The counters up to the failure, then the failure itself.
            if let Err(report_error) = report_stats(stats, begun, flags.stats_file.as_deref()) {
                eprintln!("light-cljs: {report_error}");
            }
            return Err(error.into());
        }
    };
    if let (true, Some(out_dir)) = (reloadable, &out_dir) {
        write_dev_build_on(
            &mut program,
            &files,
            out_dir,
            build.as_deref(),
            stats.as_mut().map(|stats| &mut stats.phases),
            flags.jobs,
        )?;
        let loader = packages.dev(out_dir, program.has_packages())?;
        if loader != light_cljs::dev_build::PackageLoader::Host {
            let key = light_cljs::dev_build::dev_key(build.as_deref(), &entry);
            let manifest = light_cljs::dev_build::DevManifest::new(&program);
            fs::write(
                out_dir.join("index.js"),
                manifest.index_with_packages(&key, loader),
            )?;
        }
        return report_stats(stats, begun, flags.stats_file.as_deref());
    }
    let timer = |on: &Option<CompileStats>| on.is_some().then(Instant::now);
    let elapsed = |started: Option<Instant>| started.map_or(Duration::ZERO, |t| t.elapsed());
    let application = flags.options(&program)?;
    // A chunked build, or one file without a source map, reuses the output
    // a build of the same artifacts and emission options stored
    // (light-cljs-418). A size report needs the prepared application, and
    // a source map names the sources relative to a directory, so those
    // builds emit.
    let output_key = outputs
        .as_ref()
        .filter(|_| {
            !flags.size_report
                && flags.source_map.is_none()
                && !flags.source_map_inline
                && !flags.include_sources
        })
        .and_then(|outputs| {
            outputs.key(&light_cljs::cache_key::EmissionOptions {
                application: &application,
                layout: layout.clone(),
                source_map: SourceMapOutput::None,
                include_sources: false,
                modules: Some(module.fingerprint()),
            })
        });
    if let (Some(outputs), Some(key)) = (outputs.as_mut(), &output_key)
        && let Some(stored) = outputs.load(key)
    {
        let started = timer(&stats);
        let reused = match (&out_dir, stored.as_slice()) {
            (Some(out_dir), files) => {
                write_files(
                    out_dir,
                    files
                        .iter()
                        .map(|(name, text)| (name.as_str(), text.as_str())),
                )?;
                packages.release(out_dir, &entry)?;
                true
            }
            (None, [(_, text)]) => {
                write_output(text)?;
                true
            }
            _ => false,
        };
        if reused {
            if let Some(stats) = &mut stats {
                stats.phases.write += elapsed(started);
                if let Some(cache) = &mut stats.cache {
                    cache.output = Some(outputs.counts());
                }
            }
            return report_stats(stats, begun, flags.stats_file.as_deref());
        }
    }
    // Once the dev and cache paths are done, only a source map can use
    // the input texts. Release them before allocating analysis tables.
    if flags.source_map.is_none() && !flags.source_map_inline {
        files.clear();
    }
    let started = timer(&stats);
    let prepared = prepare_owned_application_with_slots(program, application, flags.jobs);
    let prepare_time = elapsed(started);
    let mut chunk_report = None;
    let (emission, write) = if let Some(out_dir) = out_dir {
        let started = timer(&stats);
        let (chunks, report) = prepared.emit_chunks_reported_with_slots(flags.jobs);
        let emission = elapsed(started);
        let started = timer(&stats);
        let manifest = chunks.manifest();
        let files = chunks
            .files
            .iter()
            .map(|file| (file.name.as_str(), file.source.as_str()))
            .chain([("chunks.json", manifest.as_str())])
            .collect::<Vec<_>>();
        write_files(&out_dir, files.iter().copied())?;
        packages.release(&out_dir, &entry)?;
        let write = elapsed(started);
        if let (Some(outputs), Some(key)) = (outputs.as_mut(), &output_key) {
            outputs.save(key, &files);
        }
        chunk_report = report;
        (emission, write)
    } else {
        let sources = files
            .iter()
            .map(|(path, text)| (path.as_path(), text.as_str()))
            .collect::<Vec<_>>();
        let started = timer(&stats);
        let (output, map) = flags.output(&prepared, esm, &sources)?;
        let emission = elapsed(started);
        let started = timer(&stats);
        flags.write_map(map)?;
        write_output(&output)?;
        let write = elapsed(started);
        if let (Some(outputs), Some(key)) = (outputs.as_mut(), &output_key) {
            outputs.save(key, &[("-", &output)]);
        }
        (emission, write)
    };
    if let Some(stats) = &mut stats {
        stats.phases.prepare_application += prepare_time;
        stats.phases.emission += emission;
        stats.phases.write += write;
        if let (Some(cache), Some(outputs)) = (&mut stats.cache, &outputs) {
            cache.output = Some(outputs.counts());
        }
    }
    if flags.size_report {
        // An `Advanced` build of several chunks reports each chunk's runtime.
        if let Some(report) = chunk_report {
            write!(io::stderr().lock(), "{report}")?;
        } else {
            print_size_report(&prepared)?;
        }
    }
    report_stats(stats, begun, flags.stats_file.as_deref())
}

/// Analyze `entry` from `roots`, recording `stats` when given (`--stats`),
/// and the dependency manifest into `manifest` when given (`watch`).
///
/// Until the cache store exists (docs/compiler-cache.md, "Implementation
/// sequence"), the environment variable `LIGHT_CLJS_CAPTURE_ARTIFACTS`
/// measures namespace artifact capture: `1` captures each namespace and
/// drops its artifact, as a store that writes it would; `keep` keeps every
/// artifact until the compilation ends, as an in-memory one would; `encode`
/// also encodes each artifact and decodes it again, and `--stats` reports
/// the sizes and times (`cache.codec.*`). Each mode also records the
/// dependency manifest, computes every namespace's front-end key and
/// re-validates its inputs, and `--stats` reports that (`cache.keys.*`);
/// `encode` keeps the artifacts until then and encodes each with its keys.
#[allow(clippy::too_many_arguments)]
fn analyze_entry(
    module: &light_cljs::module::Module,
    entry: &str,
    roots: &[PathBuf],
    host: &mut MacroHost,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
    stats: Option<&mut CompileStats>,
    manifest: Option<&mut light_cljs::dependency_manifest::DependencyManifest>,
    emission: &dyn Fn(&light_cljs::Program) -> Option<EmissionSettings>,
) -> Result<(light_cljs::Program, Vec<(PathBuf, String)>), light_cljs::NamespaceCompileError> {
    analyze_entry_on(
        module,
        entry,
        roots,
        host,
        options,
        warnings,
        stats,
        manifest,
        emission,
        light_cljs::scheduler::Slots::ONE,
        &[],
    )
}

/// [`analyze_entry`] with `slots` CPU work slots (`--jobs N`), on which
/// the `blockers` (`--cache-blocker NS`) and their consumers keep their
/// units on the calling thread's isolate.
#[allow(clippy::too_many_arguments)]
fn analyze_entry_on(
    module: &light_cljs::module::Module,
    entry: &str,
    roots: &[PathBuf],
    host: &mut MacroHost,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
    stats: Option<&mut CompileStats>,
    manifest: Option<&mut light_cljs::dependency_manifest::DependencyManifest>,
    emission: &dyn Fn(&light_cljs::Program) -> Option<EmissionSettings>,
    slots: light_cljs::scheduler::Slots,
    blockers: &[String],
) -> Result<(light_cljs::Program, Vec<(PathBuf, String)>), light_cljs::NamespaceCompileError> {
    if let Some(mode) = env::var_os("LIGHT_CLJS_CAPTURE_ARTIFACTS").filter(|mode| !mode.is_empty())
    {
        let encode = mode == "encode";
        let keep = mode == "keep" || encode;
        let mut stats = stats;
        let environment = KeyEnvironment::new(host, options);
        let mut recorded = light_cljs::dependency_manifest::DependencyManifest::default();
        let manifest = manifest.unwrap_or(&mut recorded);
        let mut kept = Vec::new();
        let mut sink = |capture: light_cljs::namespace_artifact::NamespaceCapture| {
            // What capture could not represent, or represented wrongly.
            if let Err(reason) = capture
                .artifact
                .as_ref()
                .map_err(String::clone)
                .and_then(|a| a.validate())
            {
                eprintln!("capture skipped {}: {reason}", capture.namespace);
            } else if keep {
                kept.push(capture);
            }
        };
        let analyzed = light_cljs::compiler::analyze_namespace_entry_recorded(
            entry,
            roots,
            host,
            options,
            warnings,
            light_cljs::compiler::EntryRecorders {
                module: Some(module),
                stats: stats.as_deref_mut(),
                manifest: Some(&mut *manifest),
                capture: Some(&mut sink),
                slots,
                blockers,
                ..Default::default()
            },
        );
        if let Ok((program, files)) = &analyzed {
            let (keys, counts) = measure_keys(&environment, manifest, files, roots);
            let settings = emission(program);
            let mut codec = encode.then(light_cljs::compile_stats::CodecCounts::default);
            if let Some(codec) = codec.as_mut() {
                let metadata = light_cljs::cache_policy::source_metadata(manifest, host);
                for capture in &kept {
                    let (Ok(artifact), Some(id)) =
                        (&capture.artifact, manifest.id(&capture.namespace))
                    else {
                        continue;
                    };
                    let front_end = keys.key(id).clone();
                    let emission_key = settings.as_ref().map_or([0; 32], |settings| {
                        light_cljs::cache_key::emission_key(
                            &environment,
                            &front_end,
                            &settings.options(),
                        )
                    });
                    let fields = light_cljs::artifact_codec::ManifestFields::of(
                        manifest,
                        id,
                        metadata[id.0 as usize],
                        front_end,
                        emission_key,
                    );
                    measure_codec(codec, artifact, &fields);
                }
            }
            if let Some(stats) = stats {
                stats.codec = codec;
                stats.keys = Some(counts);
            }
        }
        // The process ends with the compilation, which keeps them until then.
        std::mem::forget(kept);
        return analyzed;
    }
    if manifest.is_some() {
        return light_cljs::compiler::analyze_namespace_entry_recorded(
            entry,
            roots,
            host,
            options,
            warnings,
            light_cljs::compiler::EntryRecorders {
                module: Some(module),
                stats,
                manifest,
                slots,
                blockers,
                ..Default::default()
            },
        );
    }
    // With `stats` this is `analyze_namespace_entry_with_stats`, without it
    // `analyze_namespace_entry_with_sources`.
    light_cljs::compiler::analyze_namespace_entry_recorded(
        entry,
        roots,
        host,
        options,
        warnings,
        light_cljs::compiler::EntryRecorders {
            module: Some(module),
            stats,
            slots,
            blockers,
            ..Default::default()
        },
    )
}

/// Compute the front-end key of every namespace of `manifest`, then
/// re-validate the inputs of each against `roots`, timing both.
fn measure_keys(
    environment: &KeyEnvironment,
    manifest: &light_cljs::dependency_manifest::DependencyManifest,
    files: &[(PathBuf, String)],
    roots: &[PathBuf],
) -> (NamespaceKeys, light_cljs::compile_stats::KeyCounts) {
    use light_cljs::dependency_manifest::NamespaceId;
    let started = Instant::now();
    let keys = NamespaceKeys::compute(environment, manifest, files, "");
    let time = started.elapsed();
    let mut canonical: Vec<PathBuf> = Vec::new();
    for root in roots
        .iter()
        .filter_map(|root| light_cljs::canonical_path::canonicalize(root).ok())
    {
        if !canonical.contains(&root) {
            canonical.push(root);
        }
    }
    let provider = light_cljs::source_provider::FileSourceProvider::new(canonical);
    let started = Instant::now();
    let mut next_compile_half = manifest.namespaces.len();
    let mut changed = 0;
    for (index, record) in manifest.namespaces.iter().enumerate() {
        let compile_half_text = if record.source.compile_half.is_some() {
            let text = files[next_compile_half].1.as_str();
            next_compile_half += 1;
            Some(text)
        } else {
            None
        };
        if light_cljs::cache_key::revalidate_with_compile_half(
            manifest,
            NamespaceId(index as u32),
            &files[index].1,
            compile_half_text,
            &provider,
        )
        .is_err()
        {
            changed += 1;
        }
    }
    let counts = light_cljs::compile_stats::KeyCounts {
        namespaces: keys.len(),
        source_bytes: files.iter().map(|(_, text)| text.len() as u64).sum(),
        time,
        changed,
        revalidate_time: started.elapsed(),
    };
    (keys, counts)
}

/// Encode `artifact` with `fields`, decode it again and add the sizes and
/// times to `counts`.
fn measure_codec(
    counts: &mut light_cljs::compile_stats::CodecCounts,
    artifact: &light_cljs::namespace_artifact::NamespaceArtifact,
    fields: &light_cljs::artifact_codec::ManifestFields,
) {
    use light_cljs::artifact_codec;
    let started = std::time::Instant::now();
    let encoded = artifact_codec::encode(artifact, fields);
    counts.encode_time += started.elapsed();
    let decoded = encoded.as_ref().map_err(String::clone).and_then(|bytes| {
        let started = std::time::Instant::now();
        let decoded = artifact_codec::decode(bytes, &Default::default(), &|| false);
        counts.decode_time += started.elapsed();
        decoded.map_err(|error| error.to_string())
    });
    let namespace = &artifact.header.namespace;
    match (encoded, decoded) {
        (Ok(bytes), Ok((manifest, artifact))) => {
            counts.ir_depth = counts.ir_depth.max(artifact.ir_depth().unwrap_or(0));
            counts.artifacts += 1;
            counts.bytes += bytes.len() as u64;
            counts.source_bytes += u64::from(artifact.header.source_length);
            if bytes.len() as u64 > counts.largest.0 {
                counts.largest = (bytes.len() as u64, namespace.clone());
            }
            for (total, section) in counts.sections.iter_mut().zip(&manifest.sections) {
                *total += u64::from(section.length);
            }
        }
        (_, Err(reason)) | (Err(reason), _) => {
            counts.failed += 1;
            eprintln!("artifact codec failed {namespace}: {reason}");
        }
    }
}

/// Print the `--stats` report of a compilation begun at `begun` to stderr.
fn print_stats(stats: Option<CompileStats>, begun: Instant) -> Result<(), Box<dyn Error>> {
    report_stats(stats, begun, None)
}

/// Print the `--stats` report, and with `--stats-file PATH` write the trace
/// there too.
fn report_stats(
    stats: Option<CompileStats>,
    begun: Instant,
    file: Option<&Path>,
) -> Result<(), Box<dyn Error>> {
    if let Some(mut stats) = stats {
        stats.wall = begun.elapsed();
        stats.memory.peak_rss = light_cljs::compile_stats::peak_rss();
        stats.memory.live = Some(light_cljs::compile_stats::live_counts());
        // Available counters still reach the user when the trace is absent
        // (an early compilation failure) or its destination cannot be written.
        io::stderr().lock().write_all(stats.report().as_bytes())?;
        #[cfg(light_bbp)]
        if let Some(bytes) = light_cljs::compile_stats::peak_child_rss() {
            eprintln!("memory.child-peak-rss-bytes {bytes}");
            eprintln!(
                "memory.peak-children {}",
                light_cljs::compile_stats::peak_children()
            );
        }
        light_cljs::wait_timeline::finish()?;
        if let Some(path) = file {
            let trace = stats
                .trace_file()
                .ok_or("--stats-file: the compilation recorded no trace")?;
            fs::write(path, trace)
                .map_err(|error| format!("--stats-file {}: {error}", path.display()))?;
        }
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DebugMode {
    Lex,
    Parse,
    Analyze,
    Compile,
}

impl DebugMode {
    fn name(self) -> &'static str {
        match self {
            Self::Lex => "lex",
            Self::Parse => "parse",
            Self::Analyze => "analyze",
            Self::Compile => "compile",
        }
    }
}

enum DebugInput {
    Stdin,
    File(PathBuf),
    Text(String),
}

fn is_compile_only_flag(flag: &str) -> bool {
    matches!(
        flag,
        "--optimize"
            | "--size-report"
            | "--stats"
            | "--stats-file"
            | "--pseudo-names"
            | "--runtime-key"
            | "--define"
            | "--elide-asserts"
            | "--no-elide-asserts"
            | "--load-tests"
            | "--no-load-tests"
            | "--source-map"
            | "--source-map-inline"
            | "--source-map-include-sources"
            | "--config"
            | "--cache-dir"
            | "--no-cache"
            | "--cache-blocker"
            | "--cache-retention"
            | "--jobs"
            | "--macro-memory-limit"
    )
}

fn is_namespace_flag(flag: &str) -> bool {
    matches!(
        flag,
        "--entry"
            | "--init-fn"
            | "--export"
            | "--source-paths"
            | "--deps"
            | "--deps-file"
            | "--deps-alias"
            | "--no-deps"
            | "--esm"
            | "--out-dir"
            | "--bundler"
    )
}

fn run_debug(mut args: impl Iterator<Item = std::ffi::OsString>) -> Result<(), Box<dyn Error>> {
    let subcommand = args.next();
    let mode = match subcommand.as_deref().and_then(|arg| arg.to_str()) {
        Some("--help" | "-h") => {
            println!("{DEBUG_USAGE}");
            return Ok(());
        }
        Some("lex") => DebugMode::Lex,
        Some("parse") => DebugMode::Parse,
        Some("analyze") => DebugMode::Analyze,
        Some("compile") => DebugMode::Compile,
        Some(other) => {
            return Err(format!(
                "unknown debug subcommand {other:?}; expected one of: lex, parse, analyze, compile"
            )
            .into());
        }
        None => {
            return Err(
                "debug requires a subcommand: lex, parse, analyze, compile (see debug --help)"
                    .into(),
            );
        }
    };

    let mut input: Option<DebugInput> = None;
    let mut options = AnalysisOptions::default();
    let mut flags = CompileFlags::default();

    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--help" | "-h") => {
                println!("{DEBUG_USAGE}");
                return Ok(());
            }
            Some("-e") => {
                if input.is_some() {
                    return Err(format!("debug {} accepts at most one input", mode.name()).into());
                }
                let text = args
                    .next()
                    .ok_or("-e requires a source string")?
                    .into_string()
                    .map_err(|_| "source must be valid UTF-8")?;
                input = Some(DebugInput::Text(text));
            }
            Some("-") => {
                if input.is_some() {
                    return Err(format!("debug {} accepts at most one input", mode.name()).into());
                }
                input = Some(DebugInput::Stdin);
            }
            Some("--warnings") if matches!(mode, DebugMode::Analyze | DebugMode::Compile) => {
                options.warning_mode = true;
            }
            Some("--checked-arrays-warn")
                if matches!(mode, DebugMode::Analyze | DebugMode::Compile) =>
            {
                options.warning_mode = true;
                options.checked_arrays = true;
                options.array_checks = light_cljs::analyzer::CheckedArrays::Warn;
            }
            Some("--checked-arrays-error")
                if matches!(mode, DebugMode::Analyze | DebugMode::Compile) =>
            {
                options.warning_mode = true;
                options.checked_arrays = true;
                options.array_checks = light_cljs::analyzer::CheckedArrays::Error;
            }
            Some(flag @ ("--warnings" | "--checked-arrays-warn" | "--checked-arrays-error")) => {
                return Err(format!("{flag} requires debug analyze or debug compile").into());
            }
            Some(flag) if mode == DebugMode::Compile && flags.accept(flag, &mut args)? => {}
            Some(flag) if is_compile_only_flag(flag) => {
                return Err(format!("{flag} requires debug compile").into());
            }
            Some(flag) if is_namespace_flag(flag) => {
                return Err(
                    format!("{flag} is a namespace build flag; use compile --entry ...").into(),
                );
            }
            Some(flag) if flag.starts_with('-') => {
                if let Some(hint) = removed_flag_replacement(flag) {
                    return Err(
                        format!("unknown flag {flag} for debug {} ({hint})", mode.name()).into(),
                    );
                }
                return Err(format!(
                    "unknown flag {flag} for debug {} (see debug --help)",
                    mode.name()
                )
                .into());
            }
            _ => {
                if input.is_some() {
                    return Err(format!("debug {} accepts at most one input", mode.name()).into());
                }
                input = Some(DebugInput::File(PathBuf::from(arg)));
            }
        }
    }

    if flags.stats {
        return Err(
            "--stats reports a namespace compilation; it requires --entry NAMESPACE".into(),
        );
    }
    if flags.cache_dir.is_some() || !flags.cache_blockers.is_empty() {
        return Err(
            "--cache-dir and --cache-blocker cache namespaces; they require --entry NAMESPACE"
                .into(),
        );
    }
    if flags.cache_retention.is_some() {
        return Err(
            "--cache-retention bounds the cache of namespaces; it requires --entry NAMESPACE"
                .into(),
        );
    }

    let (source_name, source) = match input.unwrap_or(DebugInput::Stdin) {
        DebugInput::Text(text) => ("<text>.cljc".to_owned(), text),
        DebugInput::File(path) => (
            path.to_string_lossy().into_owned(),
            fs::read_to_string(&path)?,
        ),
        DebugInput::Stdin => {
            let mut source = String::new();
            io::stdin().read_to_string(&mut source)?;
            ("<stdin>.cljc".to_owned(), source)
        }
    };

    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    if mode == DebugMode::Lex {
        let mut has_errors = false;
        for token in Tokenizer::new(&source) {
            has_errors |= matches!(token.kind, TokenKind::Error(_));
            writeln!(
                out,
                "{:?}\t{}..{}\t{:?}",
                token.kind,
                token.span.start,
                token.span.end,
                &source[token.span.clone()]
            )?;
        }
        out.flush()?;
        if has_errors {
            return Err("lexical errors encountered; see token spans above".into());
        }
        return Ok(());
    }

    let tree = parse(&source).map_err(|error| {
        let lines = LineIndex::new(&source);
        let (line, column) = lines.line_column(error.span.start).unwrap();
        let mut message = format!(
            "{line}:{column}: {error} (bytes {}..{})",
            error.span.start, error.span.end
        );
        if let Some(span) = error.related {
            let (line, column) = lines.line_column(span.start).unwrap();
            message.push_str(&format!(
                "; opened at {line}:{column} (bytes {}..{})",
                span.start, span.end
            ));
        }
        message
    })?;
    if mode == DebugMode::Parse {
        writeln!(out, "roots: {:?}", tree.roots)?;
        for (id, node) in tree.nodes.iter().enumerate() {
            writeln!(
                out,
                "{id}\t{:?}\t{}..{}\t{:?}",
                node.kind,
                node.span.start,
                node.span.end,
                &source[node.span.clone()]
            )?;
        }
        out.flush()?;
        return Ok(());
    }

    let mut warnings = Vec::new();
    let program = analyze_named_with_macro_warnings(
        &source_name,
        &source,
        &tree,
        &mut flags.host(),
        options,
        &mut warnings,
    );
    print_warnings(&warnings);
    let program = program.map_err(|error| {
        let (line, column) = LineIndex::new(&source)
            .line_column(error.span.start)
            .unwrap();
        format!(
            "{line}:{column}: {error} (bytes {}..{})",
            error.span.start, error.span.end
        )
    })?;
    if mode == DebugMode::Compile {
        let options = flags.options(&program)?;
        let prepared = prepare_owned_application_with_slots(program, options, flags.jobs);
        let sources = [(Path::new(&source_name), source.as_str())];
        let (output, map) = flags.output(&prepared, false, &sources)?;
        flags.write_map(map)?;
        write!(out, "{output}")?;
        if flags.size_report {
            out.flush()?;
            print_size_report(&prepared)?;
        }
    } else {
        writeln!(out, "{program:#?}")?;
    }
    out.flush()?;
    Ok(())
}

/// Short replacement hint for CLI flags removed in the subcommand redesign.
pub(crate) fn removed_flag_replacement(flag: &str) -> Option<&'static str> {
    match flag {
        "--eval" => Some("use -e, -m or a FILE"),
        "--repl" => Some("use repl or cljs-repl --connect HOST:PORT"),
        "--text" => Some("use -e EXPR"),
        "--main" => Some("use -m NAMESPACE[/FUNCTION]"),
        "--compile" => Some("use compile, release or debug compile"),
        "--watch" => Some("use watch"),
        "--parse" => Some("use debug parse"),
        "--analyze" => Some("use debug analyze"),
        "--reloadable" => Some("use compile --entry NAMESPACE --source-paths DIR --out-dir DIR"),
        "--source-root" => Some("use --source-paths"),
        "--macro-expansions"
        | "--macro-nodes"
        | "--macro-timeout-ms"
        | "--macro-poll-budget"
        | "--timeout-ms"
        | "--poll-budget" => {
            Some("this limit was removed, so drop the flag: only the memory limit remains")
        }
        _ => None,
    }
}

fn print_help() {
    println!(
        "{USAGE}\n\nPass --warnings as an ordinary flag to -e/-m/FILE/-, repl, debug analyze, debug compile, compile, watch, and release for ClojureScript warning-compatible analysis (undeclared Vars and conflicting arities are warnings).\nPass --checked-arrays-warn or --checked-arrays-error as ordinary flags to debug analyze, debug compile, release, and flag-defined compile for array operand diagnostics and runtime warning/error checks.\n\nRunning code options:\n{}\n\nWatch options:\n{}",
        eval_cli::OPTIONS_HELP,
        dev_watch::OPTIONS_HELP
    );
}

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<std::ffi::OsString> = env::args_os().skip(1).collect();
    let Some(first) = args.first() else {
        return Err(
            "expected a command: init, compile, watch, release, cljs-repl, test, deps, repl, debug, or -e/-m/FILE/- (see --help)"
                .into(),
        );
    };
    if args.len() == 1 && matches!(first.to_str(), Some("--help" | "-h")) {
        print_help();
        return Ok(());
    }
    if let Some(sub) = first.to_str() {
        let rest = args.iter().skip(1).cloned();
        match sub {
            "init" => return init_cli::run(&args[1..]),
            // `compile`, `watch` and `release` run builds of light-cljs.edn, and
            // `cljs-repl` connects to a running watch of one.
            "cljs-repl" => return config_cli::cljs_repl(rest),
            // `test` runs the cljs.test namespaces of the source roots.
            "test" => return test_cli::run(rest),
            // `deps` inspects resolved source dependencies and source root origins.
            "deps" => return deps_cli::run(rest),
            "debug" => return run_debug(rest),
            "repl" => return eval_cli::run(true, rest),
            _ => {
                if let Some(command) = config_cli::Command::named(sub) {
                    return config_cli::run(command, rest);
                }
            }
        }
    }
    let prefix_count = args
        .iter()
        .take_while(|arg| {
            matches!(
                arg.to_str(),
                Some("--warnings" | "--checked-arrays-warn" | "--checked-arrays-error")
            )
        })
        .count();
    if prefix_count > 0
        && let Some(sub) = args
            .get(prefix_count)
            .and_then(|arg| arg.to_str())
            .filter(|arg| {
                matches!(
                    *arg,
                    "debug"
                        | "init"
                        | "compile"
                        | "watch"
                        | "release"
                        | "cljs-repl"
                        | "test"
                        | "deps"
                        | "repl"
                )
            })
    {
        let flag = args[0].to_string_lossy();
        return Err(format!("{flag} belongs after `{sub}`, not before it").into());
    }
    eval_cli::run(false, args.into_iter())
}

fn main() -> ExitCode {
    #[cfg(light_bbp_linked)]
    if let Some(status) = bbp_child::enter() {
        return status;
    }
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        // A command's errors name the command themselves.
        Err(error) if error.is::<config_cli::CommandError>() => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("light-cljs: {error}");
            ExitCode::FAILURE
        }
    }
}
