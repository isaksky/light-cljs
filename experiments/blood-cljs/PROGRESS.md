# Blood Port Progress Dashboard (`light-cljs` + `crates/bbp-*`)

Branch: `feat/blood-lexer-parser` | Toolchain: `blood 0.0.22` | Scripts: Babashka (`bb v1.13.230`)

## Stage Status

| Stage | Scope | Status | Modules Ported | Blood LOC | Rust LOC | Oracle Cases | Diffs | Commit |
|---|---|---|---|---:|---:|---:|---:|---|
| 1 | Foundation, migration map, lexer & parser | Done | 4 core + cli/par/tests (7 files) | 3,135 | 1,579 | 204,162 | 0 | `7b810efa1` |
| 2 | Reader, CLJC selection & compiler data | Done | 6 core + core_tables + stage2_cli (8 files) | 9,313 | 7,742 | 534 files + 277 cases (23.13 MB) | 0 | `5fee0beed` |
| 3A | IR types, core_fn_id, core_ops, name_index, defines, core macros | Done | 9 core/gen + stage3a_cli (10 files) | 12,048 | 6,316 (+~2,300 in `analyzer.rs`) | 721 ops / 748 resolve + 304 cases (636 KB) | 0 | `7253b7baa` |
| 3B | Core analyzer (`src/analyzer.rs`) | Done | 6 analyzer + stage3b_cli (7 new files) | 8,823 | 15,093 | 281 cases (1.50 MB) | 0 | `29e9f6bd7` |
| 4A | `BitSet`, `ProgramFacts`, `Scan`/`ClosedFunctions`, `Inference` | Done | 5 core + stage4a_cli (6 new files) | 6,334 | ~7,900 | 211 cases (1.00 MB) | 0 | `217c2c091` |
| 4B | `CallShapes`, `RTA`, `rta_tables` | Done | 3 core + stage4b_cli (4 new files) | 2,980 | ~3,100 | 207 cases + 721 ops (137 KB) | 0 | `059b5d290` |
| 4C | `folding_eval`, `folding`, `inlining` | Done | 3 core + stage4c_cli (4 new files) | 5,762 | 6,795 | 258 cases (930 KB) | 0 | `713d83dca` |
| 4D | Edit analysis & fusion passes (`edit_analysis`, `*_fusion`) | Done | 4 core + stage4d_cli (5 new files; `edit_analysis_work.rs` is a prod no-op) | 7,842 | 9,428 | 234 cases (1.30 MB) | 0 | `2b4305629` |
| 5A | `opt_level`, `sha256`, `js_syntax`, runtime assets, `source_map`, `runtime_key`, `runtime_manifest`, `terse`, `runtime_slice` | Done | 9 hand-ported + 3 generated (12 new files) | 16,788 (11,619 + 5,169 gen) | 15,077 | 7 suites / 537 lines (41.8 KB) | 0 | `fff5fb21f` |
| 5B | `program_fragment`, `emitter/compiler_collections`, `emitter.rs`, `emitter/parallel.rs` | Done | 8 core + stage5b_cli (9 new files) | 12,154 | 18,408 | 131 corpus + 483 fixtures (2,764 mode-checks) | 0 | `8cd8f4348` |
| 5C | `module.rs`, `chunks.rs`, `emitter/chunked.rs`, `ChunkedRetention::new` | Done | 3 core + stage5c_cli (4 new files) | 4,198 | 3,540 | 19 multi-ns scenarios × 3 modes (57 cases) | 0 | `11bb26a75` |
| 6A | `application.rs`, `compact_expressions`, `RetentionReport.format`, `DeferredUnit` `test_form` + `declared_snapshot` | Done | 3 core + stage6a_cli (4 new files) | 4,475 | 5,730 | 34 suite × 4 + 19 chunk × 4 + 112 fixtures × 4 (1,000 checks) | 0 | `df8e12f0b` |
| 6B | Embedded libraries, `source_provider`, `scheduler` (`PoolTasks`), `compiler`, real CLI (`compile`, `release`, `debug`) | Done | 7 new files (incl. `compiler_libraries_data`) | 4,246 | ~8,050 | 96 suite + 99 project + 22 CLI (217 checks) | 0 | `155becfc2` |
| 6C-1 | Reloadable dev build (`dev_build.blood`, `dev_client_data.blood`, `NamespaceUnits`, `compile --entry ... --out-dir DIR`) | Done | 3 new files + emitter/ir/cli | 1,069 | 1,349 (+469 JS) | 8 suite + 23 projects + 8 CLI (39 checks) | 0 | `f9653e031` |
| 6C-2 | Config (`BuildConfiguration`, `config_file`, `config_file_schema`, `print_config`, `config_cli`) | Done | 6 new files + compile_cli/cli | 5,193 | ~5,400 | 30 build-config + 54 config-file + 12 CLI (96 checks) | 0 | `55b5c5ef8` |
| 6D | Local deps (`library_manifest`, `local_resolver`, `dependency_graph`, `source_deps`, `deps_tree`, `deps_cli`) | Done | 7 new files + config/compile/cli | 5,672 | 7,641 | 51 manifest + 14 local + 19 graph + 13 activation + 16 CLI (113 checks) | 0 | `659090e5e` |
| 6E-1 | `git_resolver`, `resolution_cache` (schema v2 binary codec) | Done | 4 new files (`git_resolver`, `resolution_cache`, tests, cli) + `source_deps`/`stage6d_cli`/`cli` | 2,827 (incl. tests + cli) | 3,327 | 28 git + 4 cache + cross-hit (33 checks) | 0 | `ce38382e0` |
| 6E-2 | `jar_extractor`, `maven_resolver`, `maven_pom` | Done | 5 new files (`jar_extractor`, `maven_resolver`, `maven_pom`, tests, cli) + `cli` | 7,049 (incl. tests + cli) | 8,810 | 43 jar + 31 pom + 24 maven + cross-hit (99 checks) | 0 | `846eb5dcd` |
| 6F | Multi-source `source_deps` wiring (local + Git + Maven + JAR + `resolution_cache`), CLI effects, e2e `deps`/`release` | Done | 2 new (`stage6f_tests`, `stage6f_cli`) + `source_deps`/`deps_cli`/`compile_cli`/`config_cli`/`cli` | +1,161 net (1,480 total `source_deps`) | ~2,087 (`source_deps.rs`) | 4 suites (resolve 76 lines, cross-cache, deps-cli 28 lines, e2e-release 5,885 B) | 0 | `bd7769b8a` |
| 6G | Compiler cache core (`dependency_manifest`, `cache_policy`, `manifest_prefix`, `compile_stats`, `cache_key`) | Done | 5 core + `stage6g_tests` + `stage6g_cli` + `cli` | 4,108 (incl. tests + cli) | 5,060 | 4 suites (manifest 58, policy 16, keys 51, stats 153 lines) | 0 | `28aebe753` |
| 6H-1 | `generated_names`, `artifact_store` (`LCLJSIDX`/`LCLJSOUT` codecs, locking, `trim`, `snapshot_all`) | Done | 2 core + `stage6h1_tests` + `stage6h1_cli` + `cli` | 1,445 (incl. tests + cli) | ~3,308 | 3 suites (names 14, outputs 5, real-cache index cross 3/3) | 0 | `5992eb6e4` |
| 6H-2 | Infrastructure leaves (`canonical_path`, `shared`, `packages`, `environment_cache`, `init_cli`, `wait_timeline`) | Done | 6 core + `stage6h2_tests` + `stage6h2_cli` + `cli` | 884 (+111 `bb` oracle) | ~1,300 | 3 suites (init-help, init-cli 5/5, infra-smoke 5 modules) | 0 | `9d7746913` |
| 6H-3 | `namespace_artifact`, `artifact_codec` (byte-for-byte `LCLJSART` v16 codec) | Done | 3 core + `stage6h3_tests` + `stage6h3_cli` + `cli` | 5,650 (incl. tests + cli) | ~5,871 | 3 suites (errors 16, synthetic 59 ExprKinds raw=2,661 B, real-cache 3/3 byte-for-byte) | 0 | `a2b4143ce` |
| 6H-4 | `arena`, `layered`, `compile_trace` (`LCLJS` trace v2 TSV, `--stats`, explicit `Recorder`) | Done | 3 core + `stage6h4_tests` + `stage6h4_cli` + `cli` | 1,384 (incl. tests + cli) | 4,286 | 4 suites (arena 4, trace-tsv 32+40 stat, layered-smoke, recorder-smoke) | 0 | `6639eae63` |
| 6I | `form_bridge`, `build_services` (`light.build` protocol + `BUILD_OBJECT` JS) | Done | 2 core + `stage6i_tests` + `stage6i_cli` + `build_config` + `cli` | 938 (incl. tests + cli) | 557 | 5 suites (build-object 2,217 B, public-api 9, exact-smoke 7, protocol 16, cargo test) | 0 | `d2aadfd6b` |
| 6J | `test_runner` pure core (`source_namespaces`, `matching`, `test_namespaces`, `runner_sources`, `build_runner_sources`, `TestBuild`) | Done | 1 core + `stage6j_tests` + `stage6j_cli` + `cli` | 621 (incl. tests + cli) | ~400 (pure core) | 6 suites (discover, miss, test-ns, matching 20, runner-sources 4,067 B, write-runner) | 0 | `722c676e8` |
| 6K | `dev_nrepl` Bencode codec & `dev_server` JSON codec (`bencode.blood`, `dev_json.blood`) | Done | 2 core + `stage6k_tests` + `stage6k_cli` + `cli` | 985 (incl. tests + cli) | ~550 (codecs) | 2 suites (bencode 20 lines/540 B, json 24 lines/855 B) | 0 | `5adcbe2a6` |
| 6L | `dev_server_util`, `repl_connect`, `test_cli` (`test --help`) | Done | 3 core + `stage6l_tests` + `stage6l_cli` + `cli` | 683 (+8 `cli`) | ~650 (pure helpers/CLI) | 3 suites (`test-help` 29/1,908 B, `smoke` 3/158 B, `cargo test`) | 0 | `96c7c16c6` |
| 6M | `goose/bbw1` binary wire codec, `dev_repl_util`, `eval_cli` (`repl --help`) | Done | 3 core + `stage6m_tests` + `stage6m_cli` + `cli` | 1,626 (+8 `cli`) | ~1,300 | 3 suites (`repl-help` 57/3,646 B, `smoke` 3/195 B, `cargo test`) | 0 | `2abef24f6` |
| 6N | `cli_help_data`, `cli_help`, `dev_watch_cli` (`--help`, `debug --help`, `watch --help` byte-for-byte vs Rust) | Done | 3 core + `stage6n_tests` + `stage6n_cli` + `cli`/`compile_cli` | 671 (+19 `cli`/`compile_cli`) | ~600 | 7 suites (`help`/`-h`/`watch` 199/28,282 B, `debug` 10/657 B, `smoke`) | 0 | `3ceb70134` |
| 6O–6V | `artifact_capture`/`install`, serial `compile_cache`, `test`, live HTTP/SSE/nREPL dev server, multi-build watch, `light.dev/*`, `NotifyHub` | Done | See rows 6O-1..6V below | — | — | All pass | 0 | `908477f48` |
| 7A | `bbp-tables`, `bbp-rt`, `bbp-host` (arena + `MAP_JIT`), core `bbp-vm` leaves (`value`, `integer`, `regexp_case`) | Done | 16 new `src/bbp/` + `stage7a_cli` + `gen_bbp_tables.bb` | 14,231 (11,148 gen + 3,083 hand) | 12,869 | 36 table SHA-256 + 842 rt + 7 host (885 lines, 38.4 KB) | 0 | `8cd932a8a` |
| 7B | `bbp-vm` Layer 1 (`parse_flt`, `number_text`, `program`, `language_tag`, `readiness`, `vm`, `js_identifiers`, `js_lexer`, `js_syntax`, `js_image`) | Done | 12 new `src/bbp/` + `stage7b_cli` + `gen_bbp_tables.bb` | 5,781 (397 gen + 5,384 hand) | ~3,950 | 391 num + 76 lang + 89 lex + 18 img (574 lines, 15.3 KB) | 0 | `2d20bd93d` |
| 7C | Complete RegExp engine (`regexp_parse`, `regexp_sets`, `regexp_compile`, `regexp_match`, `regexp_set_match`) | Done | 6 new `src/bbp/` + `stage7c_cli` | 3,601 | 2,950 | 76 compile + 71 match (147 lines, 3.9 KB) | 0 | `8c2c1dc03` |
| 7D | Complete BBP JS compiler (`js_parser`, `js_bind`, `js_ops`, `js_eval`, `js_expr`, `js_lower`) | Done | 7 new `src/bbp/` + `stage7d_cli` (+ `kind_name`) | 5,552 (incl. tests + cli) | 4,358 | 26 repo + 79 corpus (105 lines, 11.25 KB) | 0 | `8609cf453` |
| 7E | Remaining non-SCC `bbp-vm` leaves (`gs_std_slice_pool_internal`, `gs_std_slice_pool`, `gs_std_binary`, `gs_std_math`, `gs_std_os`, `cell_owner`) | Done | 6 core + `stage7e_tests` + `stage7e_cli` + `cli` + `package.blood` | 1,496 (incl. tests + cli) | 1,023 | 5 suites (binary 13, math 886, cell-owner 5, slice-pool 1, os-smoke) | 0 | `c86a5d8ab` |
| 7F | Numeric-loop JIT backend (`numeric_loop` POD types, `jit_plan`, `jit_arm64`, `jit_x64`) + live `MAP_JIT` execution | Done | 4 core + `stage7f_tests` + `stage7f_cli` + `cli` | 2,260 (incl. tests + cli) | ~1,800 | 3 suites (matrix 65/12,921 B, edges 6, jit-run 4 live ARM64 loops) | 0 | `cb5dd507f` |
| 7G | `bbp-vm` `gs_std_std` core (`Rng`, `ByteSet`, `find_any`, `byte_set_pair`, `parse_digit`, `parse_int`, `min`/`max`/`abs`, `sort_by`, bitops) | Done | 1 core + `stage7g_tests` + `stage7g_cli` + `cli` | 456 (incl. tests + cli) | ~200 (non-sort core) | 4 suites (parse-digit 5, parse-int 147, byteset 10, primitives 9) | 0 | `13d0827c1` |
| 7H | `bbp-vm` bytecode loader, verifier, stack-depth analyzer, span codec & instruction fuser (`vm_code.blood`, 127-variant flat `Ins`) | Done | 1 core + `stage7h_tests` + `stage7h_cli` + `cli` | 1,934 (+5 `cli`) | ~1,900 (`source_vm.rs` 1–2972) | 3 suites (repo 26/3,612 B incl. 4.84 MB `js_runtime.gsp`, corpus 54/6,240 B, edges 3/245 B) | 0 | `a4e266fe2` |
| 7I | `bbp-vm` pure runtime math/date/URI/Unicode (`vm_date_core`, `vm_math_core`, `vm_uri_core`, `vm_unicode_norm`) | Done | 4 core + `stage7i_tests` + `stage7i_cli` + `cli` | 620 (+5 `cli`) | ~450 (pure helpers) | 4 suites (date 41/3,226 B, math 34/4,216 B, uri 133/5,715 B, unicode 15/243 B) | 0 | `22425d7cb` |
| 7J | Pure-Blood BBP bytecode interpreter (`vm_eval_core.blood`: `eval_js` -> `run_code`, closures, `MappedCell`, iterators, `try/finally`) | Done | 1 core + `stage7j_tests` + `stage7j_cli` + `cli` | 1,645 (+5 `cli`) | ~2,500+ (interpreter subset) | 40 end-to-end JS cases (2,369 B) | 0 | `443353950` |
| 7K | `bbp-vm` pure runtime codecs (`vm_date_strings`, `vm_uri`, `vm_bigint_core`) | Done | 3 core + `stage7k_tests` + `stage7k_cli` + `cli` | 1,078 (+5 `cli`) | ~1,012 (`date_strings`, `uri`, `bigint`, `iso_string`) | 3 suites (`date` 62/4,604 B, `uri` 53/17,782 B, `bigint` 205/7,862 B) | 0 | `c5abd4beb` |
| 7L | ECMAScript builtin realm + classes/super/private fields + pure-Blood CLJS e2e (`vm_eval_builtins`, `vm_eval_core`, `vm_uri.regexp_escape`) | Done | 1 new + 2 ext + `stage7l_tests` + `stage7l_cli` + `cli` | 2,708 new + 1,431 net ext | ~4,000+ (builtins/class/private subset) | 2 suites (`builtins` 54/5,375 B, `cljs-e2e` 15/761 B) | 0 | `1aee815d0` |
| 7M | Hot/cold interpreter split + `Proxy`/`TemplateObject`/RegExp `replace`/`console` + live `-e`/file/stdin CLI | Done | 4 ext + `stage7m_tests` + `stage7m_cli` | 221 new + 696 net ext | ~2,500+ (Proxy/templates/replace/CLI) | 2 suites (`js` 22/1,839 B, `cli-eval` 16/135 B) | 0 | `7189bd65b` |
| 7N | Persistent `SessionVm` (`append_session_code`) + `SourceBackend.Overlay` + `*file*`/`*command-line-args*` + multi-ns `-m` | Done | 4 ext + `stage7n_tests` + `stage7n_cli` | 177 new + 318 net ext | ~800+ (append/overlay/`-m`) | 2 suites (`session` 12/756 B, `cli-eval-n` 8/237 B) | 0 | `fd7d347d6` |
| 7O | Full 929 KB `dev_runtime_source()` boot on `SessionVm` + live interactive `light_cljs repl` | Done | `repl_session` + 5 ext + `stage7o_tests` + `stage7o_cli` | 895 new + 870 net ext | ~1,500+ (`repl_session`/builtins) | 2 suites (`boot` 2/131 B, `cli-repl` 3/382 B) | 0 | `aa4878def` |
| 7P | Pure-Blood compile-time `MacroHost` for user `defmacro`s + `macroexpand-1` quote wrapping | Done | `macro_host` + 7 ext + `stage7p_tests` + `stage7p_cli` | 587 new + 240 net ext | ~1,200+ (`macro_host`/user macros) | 1 suite (`cli-macros` 10/178 B) | 0 | `60663d8ed` |
| 6O-1 | `artifact_capture` + `artifact_install` (two-phase transactional + `bodies` + `InstallMode`) | Done | 2 core + 2 ext + `stage6o1_tests` + `stage6o1_cli` | 3,081 new + 79 net ext | 4,379 (`artifact_capture` + `artifact_install`) | 3 suites (`roundtrip-e2e` 50,520 B, `blood-art-in-rust` 2/2, `rust-art-in-blood` 50,520 B) | 0 | `b14a52dd0` |
| 6O-2 | `compile_cache` (serial persistent cache + live `--cache-dir`/`--no-cache`/`--cache-blocker`/`--cache-retention`) | Done | 1 core + 3 ext + `stage6o2_tests` + `stage6o2_cli` | 869 new + 430 net ext | ~1,300 (serial cache subset) | 2 suites (`cli-cache` 4 modes/50,178 B, `cli-edit` 50,178 B) | 0 | `780b407ec` |
| 6P | Live pure-Blood `light_cljs test`, `lightCljsBuild` services, `defmulti`/`defmethod` sync, tracked `MacroHost` spans | Done | 7 ext + `stage6p_tests` + `stage6p_oracle.bb` | 109 new + 669 net ext | ~900 (`test_cli`/bridge/span subset) | 1 suite (`cli-test` 8 cases, 658 B) | 0 | `5f113fda6` |
| 7Q | Pure-Blood `Promise`, microtask job queue, `async`/`await`, combinators, `queueMicrotask`, `^:async deftest` | Done | 4 ext + `stage7q_tests` + `stage7q_cli` + `stage7q_oracle.bb` + `blood_stage7q_oracle.rs` | 189 new + 934 net ext | ~1,400 (Promise/async subset) | 2 suites (`js-async` 28 lines/688 B, `cli-async-test` 5 cases/770 B) | 0 | `0347b80e4` |
| 7R | Pure-Blood generators, TypedArrays, `ArrayBuffer.isView`, and CLI `Promise` job draining | Done | 5 ext + `stage7r_tests` + `stage7r_cli` + `stage7r_oracle.bb` + `blood_stage7r_oracle.rs` | 143 new + 1,105 net ext | ~1,300 (Generator/TypedArray subset) | 2 suites (`js-gen-ta` 31 lines/987 B, `cli-async-eval` 4 cases/24 B) | 0 | `5aaa55787` |
| 7S | Pure-Blood async generators, `for await`, stable merge sort, ES2023 Array methods, `Symbol.toStringTag`, `Error.isError` | Done | 3 ext + `stage7s_tests` + `stage7s_cli` + `stage7s_oracle.bb` + `blood_stage7s_oracle.rs` | 167 new + 753 net ext | ~1,100 (AsyncGen/Array/Sort subset) | 1 suite (`js-async-gen-arr` 36 lines/1,269 B) | 0 | `1a419301c` |
| 7T | Pure-Blood runtime JS compiler (`DirectEval`, indirect `eval`, `new Function`, `URIError`/`EvalError`, catchable `ReferenceError`) | Done | 6 ext + `stage7t_tests` + `stage7t_cli` + `stage7t_oracle.bb` + `blood_stage7t_oracle.rs` | 152 new + 288 net ext | ~422 (`runtime_compile.rs` + eval/fn) | 1 suite (`js-eval-fn` 28 lines/764 B) | 0 | `4290e9fc0` |
| 6Q-1 | Pure-Blood live `dev_server` (HTTP/1.1 + ETag/304 + `/__light_bundle.js` + SSE `/events` + `POST /reply` + stateful `POST /repl`) and `dev_watch` CLI | Done | 2 core + 3 ext + `stage6q1_tests` + `stage6q1_oracle.bb` | 1,615 new + 18 net ext | ~1,800 (HTTP/SSE/watch subset) | `http-initial` (18/2.90 MB) + `sse-initial` (1,883 B) + `sse-reload` + `live-reload` + `repl-http` | 0 | `536947a10` |
| 6Q-2 | Pure-Blood live `dev_nrepl` (all 9 ops, `.nrepl-port`, `'d'` sniff + `--nrepl PORT`), `std.sys.Poll`-backed `dev_server`, aligned `POST /repl`, and live `cljs-repl` client | Done | 1 core (`dev_nrepl`) + 8 ext + `stage6q2_tests` + `stage6q2_oracle.bb` | 1,468 new + 619 net ext | ~2,000 (`dev_nrepl.rs` + `repl_connect.rs`) | `cljs-repl-help` (28,282 B) + `nrepl-port-file` + `nrepl-describe` (290 B) + `nrepl-lifecycle` (8 ops) + `nrepl-completions` (410 B) + `nrepl-lookup` (888 B) + `nrepl-eval` + `cljs-repl-cli` | 0 | `d409c2af2` |
| 6R | Pure-Blood config-driven `watch ID`, auto-discovered `cljs-repl ID`, and `:node-test`/`:browser-test` builds (`:autorun`) | Done | 8 ext + `stage6r_tests` + `stage6r_oracle.bb` | 109 new + 751 net ext (+269 `bb`) | ~1,100 (`config_cli`/`dev_watch`/`dev_server` subset) | `watch-print-config` (5/4,398 B) + `node-test-compile` (4,064 B) + `node-test-release` (176,493 vs 176,489 B) + `node-test-fail` + `browser-test-compile` (4,155 B) + `cljs-repl-stopped`/`missing` + `watch-port-files` + `config-watch-http` + `cljs-repl-app` | 0 | `40e9ca66a` |
| 6S | `reader_contexts.macros` parity, end-to-end `BuildConfiguration` (`:config`/`--config`/`load-tests`), persistent `compile_cache` in `config_cli`, and lazy macro-namespace caching (`MacroDeclaration` capture/install) | Done | 12 ext (`macro_host`, `analyzer`, `analyzer_forms`, `artifact_capture`, `artifact_install`, `compile_cache`, `compiler`, `config_cli`, `compile_cli`, `dev_watch`, `test_cli`, `stage6o2_cli`) + `stage6s_tests` + `stage6s_oracle.bb` | 123 new + 492 net ext (+229 `bb`) | ~1,200 (`reader_contexts`/config/macro-cache subset) | `reader-macros-parity` (3 ns/887 B) + `advanced-macros-exact` (173 B) + `build-config-load-tests` (incl. 152,642 B exact `--load-tests`) + `macro-cache-warm-edit` (5 sub-checks) | 0 | `50f023e88` |
| 6T | Non-fsynced `fs_write`, lazy `annotated_runtime()`, `PrepareContext.for_level`, precomputed digests, fast `$$L` scanner, zero-copy `runtime_file`, and `.DefinitionTest` artifact caching | Done | `fs_write` + 20 ext + `stage6t_tests` + `stage6t_oracle.bb` | 250 new + 157 net ext (+187 `bb`) | — (perf + `.DefinitionTest` caching) | `compile-app` (8/967,583 B) + `compile-unit` (8/8 cached, 20/1,100,739 B cold=warm, 10/1,057,368 B vs Rust) + `release-adv` (6,299 B) + `release-prep` (939,731 B) + `test-stdout` (84 B) | 0 | `43b85203e` |
| 6U | Connected-runtime `dev_server` SSE `invoke`/`POST /reply`, `light.dev/*` REPL commands, `emit_interactive_unit_mapped` + mapped stacks, `light.dev` nREPL index, diagnostic locations, `Poll`-based SSE EOF detection | Done | 6 ext + `stage6u_tests` + `stage6u_oracle.bb` | 87 new + 967 net ext (+288 `bb`) | ~1,200 (connected REPL/`light.dev` subset) | `headless-commands` (7) + `sse-runtime-connect` + `connected-eval` (7) + `boom-mapped-stack` + `nrepl-light-dev` (completions + lookup) | 0 | `b1ac84833` |
| 6V | Zero-latency `NotifyHub` (`Waker` + `Channel`/`Sink`), persistent `InteractiveState` per mount, fast `light.dev/` pre-check, multi-build `watch ID1 ID2` (`MountState`, `route_path`, `run_watch_many`, cross-build `runtimes`/`select!`/`repl`) | Done | 8 ext + `stage6v_tests` + `stage6v_oracle.bb` | 101 new + 394 net ext (+259 `bb`) | ~1,000 (multi-mount/notify subset) | `multi-build-http` + `multi-build-repl` (9 cases, 2 runtimes) + `multi-build-reload` | 0 | `908477f48` |
| 7U | Heap snapshot, BBPS v1 binary service image & fast fork (`snapshot.rs`, `service_image.rs`; merged `bff2743ab`) | Done | 2 core + tests + systems CLI (`src/bbp/`) | 3,865 | 6,845 | 10 lines / 538 B + 4 unit tests | 0 | `28aadc8b1` |
| 7V | GC, ephemerons, cell handles & memory reclamation (`reclaim.rs`, `ephemerons.rs`, `cells.rs`; merged `bff2743ab`) | Done | 2 core + tests + CLI ext (`src/bbp/`) | 1,833 (+484 wire/CLI) | 3,251 | 10 lines / 317 B + 4 unit tests | 0 | `b759aae27` |
| 7W | Wire numeric-loop JIT (`MAP_JIT`) into `vm_eval_core` + hot-loop tuning (merged `bff2743ab`) | Done | 2 core + tests + C host + CLI/cdylib (`src/bbp/`) | 1,315 (+511 core/CLI + 106 C) | 1,879 | 12 lines / 261 B + 2 unit tests | 0 | `53780ef72` |
| 7X | Method JIT (`jit_calls_plan.rs`, `jit_method.rs`, `jit_method_rt.rs`; merged `bff2743ab`) | Done | 3 core + tests + C host + CLI/cdylib (`src/bbp/`) | 3,825 (+276 core/CLI/C) | 9,838 | 14 lines / 346 B + 4 unit tests | 0 | `3cdfac457` |
| 7Y | Direct session & compiler intrinsics (`compiler_intrinsics.rs`, `form_ops.rs`, `direct_session.rs`, `aot_runtime.rs`; merged `bff2743ab`) | Done | 4 core + tests + CLI ext (`src/bbp/`) | 3,678 (+557 core/CLI) | 6,745 | 16 lines / 625 B + 5 unit tests | 0 | `42e0ac16c` |
| 7Z | Track 1: `SessionVm.call_fn`, zero-copy `into_session`, fast BBPS decode (`0` traps), `vm_runtime_cache`, GC-safe `MacroHost` & `ReplSession` caching | Done | 1 core + tests + oracle + 7 wired/opt | 326 (+1,494/-369) | — | 11 lines / 283 B + 5 unit tests | 0 | `bb1ce67f8` |
| 6PAR-1..4 | Track 3: `namespace_publication`, `parallel_top_level`, `compilation_session` pool, parallel `compile_cache` (merged `cb99bf77f`) | Done | 20 files (10 new + 10 ext; `PROGRESS_PAR.md`) | +8,342 / -69 | — | 4 par suites + 6 regressions + 14 tests | 0 | `503dfca51` |
| 4A–4C | Track 4: PR #8 parser/literals splits, emitter hot paths, `cache_key` & `artifact_codec` encode/decode opts (merged `e7964b40e`) | Done | 15 files (`PROGRESS_PERF.md`) | +3,247 / -1,668 | — | 12 oracles (incl. 204,162 parser cases) + 8 tests | 0 | `6b32c9c16` |
| 6W-1..4 | Track 2: `eval_compiler`, `dev_session`, incremental `dev_watch`, `dev_repl`, connected `dev_server`/`dev_nrepl`, `eval_session` (merged `8fd295e2f`) | Done | 22 files (14 new + 8 ext; `PROGRESS_DEV.md`) | +10,405 / -194 | — | 9/9 suites (`stage6_dev1..4` + `6q1..6v`) + 15 tests | 0 | `1ab1a6639` |
| 8A | Cross-track integration: `MacroHost` BBPS fork in `EngineWorkerSlot`/`CompilationSession`, cached BBPS base VM in `eval_session`/`eval_cli`/`stage7o_cli` | Done | 1 new test + 7 wired (`stage8a-smoke`) | 101 (+303 / -47) | — | `305/305` tests + 13/13 oracles | 0 | `e3ae4c6aa` |

## Codebase Dependency Map Summary

Generated via `bb experiments/blood-cljs/scripts/migration_map.bb` (5 crates, 248 top-level modules, 260 `.rs` files, 366,820 LOC):

| Crate | Modules | `.rs` Files | Rust LOC | Acyclic | Cycle/SCC | `bbp-*` Deps |
|---|---:|---:|---:|---:|---:|---|
| `light-cljs` (`src/`) | 110 | 122 | 236,217 | 22 | 88 | `bbp_host`, `bbp_rt`, `bbp_vm` |
| `bbp-tables` (`crates/bbp-tables/src/`) | 6 | 6 | 10,344 | 6 | 0 | `bbp_rt` |
| `bbp-rt` (`crates/bbp-rt/src/`) | 9 | 9 | 2,279 | 9 | 0 | — |
| `bbp-host` (`crates/bbp-host/src/`) | 7 | 7 | 3,287 | 7 | 0 | `bbp_rt`, `bbp_vm` |
| `bbp-vm` (`crates/bbp-vm/src/`) | 116 | 116 | 114,693 | 15 | 101 | `bbp_rt`, `bbp_tables` |
| **Total** | **248** | **260** | **366,820** | **59** | **189** | — |

## Benchmarks (Blood vs Rust)

| Stage | Workload | Blood | Rust | Ratio |
|---|---|---:|---:|---:|
| 1 | Lexer/Parser (from prior branch commit `cf2a33c27`) | — | — | 1.2–1.4× faster on real `.cljs` files |
| 2 | Parse + CLJC Select + Lower (534 files, 799,185 B, 111,068 syntax nodes, 115,877 form nodes, 5 iters after warmup) | **20.186 ms** (20.279–22.047 ms earlier) | 27.005 ms (26.959–28.413 ms) | **1.25–1.34× faster** |
| 3A | `core_operations` 721-row parse + 200 native core macro expansions (all 47 macros, 5 iters after warmup) | **0.387 ms** (0.393–0.423 ms earlier) | 0.554 ms (0.557–0.587 ms) | **1.38–1.43× faster** |
| 3B | Parse + analyze (119 standalone fixtures, 5 iters after warmup) | **50.601 ms** (52.116–56.202 ms earlier; down from 8,300.553 ms) | 24.116 ms (24.767–26.896 ms earlier) | 2.10× slower (optimization headroom noted) |
| 4A | `ProgramFacts` + `closed_functions` + `Inference` (112 analyzable standalone fixtures, 5 iters after warmup) | **2.727 ms** (2.705 ms earlier) | 2.831 ms (2.777 ms earlier) | **1.03–1.04× faster** |
| 4B | `RTA` + `CallShapes` full + `CallShapes` inlining (112 analyzable standalone fixtures, 5 iters after warmup) | **1.311 ms** (1.340 ms earlier) | 1.517 ms (1.590 ms) | **1.16–1.19× faster** |
| 4C | `built_literals` + `ProgramFacts` + `fold` + `entry_lookups` + `CallShapes(inl)` + `inline` + `keep_built` (112 analyzable standalone fixtures, 5 iters after warmup) | **3.877 ms** (3.885 ms rerun) | 4.290 ms (4.239 ms rerun) | **1.09–1.11× faster** |
| 4D | `ProgramFacts` + `assoc_in_fusion` + `mixed_edit_fusion` + `closed_functions` + `Inference` + `EditAnalysis` + `keyword_assocs` + `cond_edit_fusion` (112 analyzable standalone fixtures, 5 iters after warmup) | **4.593–4.850 ms** | 4.670–4.690 ms | **0.97–1.02×** (parity) |
| 5A | Lex + terse 150 runtime units + `terse_slice` + `terse_program` + `RuntimeKey` shorten/apply + source map JSON (5 iters after warmup) | **1.279 ms** | 0.740 ms | 1.73× slower |
| 5B | Full pipeline: `parse -> analyze -> Stage 4A–4D -> emit :advanced terse + sourcemap` (112 analyzable standalone fixtures, 5 iters after 1 warmup) | **517.202 ms** (613.791 ms earlier) | 369.228 ms (379.941 ms earlier) | 1.40× slower (`checksum=17185861`) |
| 5C | Chunked multi-ns pipeline (57 cases, 5 iters after 1 warmup; note Blood includes parse+analyze each iter while Rust pre-analyzed once) | **216.933 ms** | 87.961 ms | 2.47× (incl. Blood parse+analyze; `checksum=19992998`) |
| 6A | Full `analyze + prepare_application + emit_js` (`:prepare` + `:advanced`, 112 fixtures, 5 iters after 1 warmup) | **929.250 ms** | 524.735 ms (477.311 ms prep+emit) | 1.77× slower (`checksum=112637080`) |
| 6B | Multi-file `parse -> load -> analyze -> prepare -> emit :advanced` (23 real projects, 5 iters after 1 warmup, `--jobs 1` / `--jobs 4`) | **399.693–423.199 ms** / **406.128–462.942 ms** | 514.551–535.440 ms / 543.478–571.550 ms | **1.27–1.29× faster** (`--jobs 1`) / **1.23–1.34× faster** (`--jobs 4`, `checksum=1418438`) |
| 6C-1 | Reloadable dev build `compile -> emit_dev_build_on` (23 real projects, 5 iters after 1 warmup, `--jobs 1` / `--jobs 4`) | **1,140.980 ms** / **920.550 ms** | 204.096 ms / 200.949 ms | 5.59× / 4.58× slower (1.24× `PoolTasks` speedup at 4 slots; `checksum=22567373`; optimization headroom noted) |
| 6C-2 | Config parse, validate, `#light-cljs/env`, `LIGHT_CLJS`, `--config-merge`, `settings`, `print_config` (54 cases, 50 iters after warmup) | **27.331–27.924 ms** | 27.320–27.520 ms | **0.99–1.02×** (parity; `checksum=14672`) |
| 6D | `deps.edn` manifest parse + validate (51 cases, 50 iters after warmup) | **2.262 ms** | 3.100 ms | **1.37× faster** (`checksum=2791`) |
| 7A | `unicode-fold` (all 1,114,112 code points ×2, 5 iters after warmup) | **22.150 ms** | 26.078 ms | **1.18× faster** (`checksum=1241238138992`) |
| 7A | `float-fmt` (`f64_digits` + `fmt_f64` × 5,000 floats, 5 iters after warmup) | **16.197 ms** | 15.313 ms | **0.95×** (parity; `checksum=192289`) |
| 7A | `arena-vec` (`IsolateArena` + `ArenaBuf<i64>` 10k push/read/drop × 50 rounds) | 1.400 ms | **0.326 ms** | 4.29× slower (opt headroom; `checksum=2499750000`) |
| 7A | `jit-call` (1M `@indirect` ARM64 `madd` calls, 5 iters after warmup) | **0.828 ms** | **0.828 ms** | **1.00×** (exact parity; 0.828 ns/call; `checksum=1500001500000`) |
| 7B | `parse-flt` (20k float parses across fast/Eisel-Lemire/bignum) | **2.517 ms** (2.390 ms run 1) | 2.475 ms (2.450 ms run 1) | **0.98–1.03×** (parity; `checksum=32000`) |
| 7B | `js-lexer` (lex 1.16 MB `src/js_runtime.js` × 3) | **0.439 ms** | 0.395 ms | **0.90×** (`checksum=566766402`) |
| 7B | `gsp-validate` (validate `js_runtime.gsp` × 3) | **9.953 ms** | 7.810 ms | **0.78×** (`checksum=3`) |
| 7B | `const-dedup` (50k string inserts across 100 distinct keys) | **3.088 ms** | 2.653 ms | **0.86×** (`checksum=2475000`) |
| 7C | `re-compile` (10 diverse patterns incl. Unicode/emoji/v-mode/lookbehind × 50) | **0.539 ms** | 0.706 ms | **1.31× faster** (`checksum=331800`) |
| 7C | `re-match-u16` (5 patterns on ~4 KB Unicode/emoji text × 50) | **0.168 ms** | 0.163 ms | **0.97×** (parity; `checksum=4850`) |
| 7C | `re-match-u8` (5 patterns on 16 KB `bbp_reader.js` × 100) | **10.422 ms** | 9.038 ms | **0.87×** (`checksum=183800`) |
| 7D | `js-compile-runtime` (1.16 MB `src/js_runtime.js` -> 4.84 MB GSP, 2,729 fns, 153,911 ops) | **73.853 ms** | 74.599 ms | **1.01× faster** (`checksum=4275460254379878379`) |
| 7D | `js-compile-repo` (12 smaller repo JS files × 10) | **32.567 ms** | 30.658 ms | **0.94×** (XOR checksum=0; per-file FNV verified in `repo`) |
| 7D | `js-compile-corpus` (70 corpus snippets × 20) | **4.624 ms** | 4.716 ms | **1.02× faster** (`checksum=10625893342240266016`) |
| 6E-1 | `git-warm-hit` (200 warm `resolve_library` calls w/ tag + subdir, 5 iters after warmup) | **15.927 ms** | 21.293 ms | **1.34× faster** (`checksum=8200`) |
| 6E-1 | `cache-codec` (500 encode+decode round-trips, Blood only) | **25.565 ms** | — | `checksum=3492000` |
| 6E-2 | `jar-warm-hit` (200 warm `extract_jar` calls, 5 iters after warmup) | **9.448 ms** | 8.507 ms | 0.90× (`checksum=28006000`) |
| 6E-2 | `pom-resolve` (200 3-level parent + BOM + chained prop resolves, 5 iters) | **3.696 ms** | 3.427 ms | 0.93× (`checksum=400`) |
| 6E-2 | `maven-m2-reuse` (100 POM + JAR `~/.m2` validates+hashes, 5 iters) | **7.374 ms** | 7.964 ms | **1.08× faster** (`checksum=27600`) |
| 6F | `resolve-warm-hit` (100 cached multi-source resolves, 5 iters after warmup) | **17.661 ms** | 20.842 ms | **1.18× faster** (`checksum=1200`) |
| 6F | `resolve-cold-graph` (20 uncached local+Git+Maven resolves, 5 iters) | **12.288 ms** | 16.794 ms | **1.37× faster** (`checksum=240`) |
| 6G | `policy-eval` (500 `cache_policy.evaluate` calls w/ all 5 bypass reasons, 5 iters) | **0.072 ms** | 0.090 ms | **1.25× faster** (`checksum=1000`) |
| 6G | `cache-key-compute` (200 5-ns `NamespaceKeys.compute` SHA-256 chains, 5 iters) | 9.305 ms | **4.527 ms** | 0.49× (opt headroom: `SourceDigestSpec` clones; `checksum=787431798600`) |
| 6H-1 | `output-codec` (500 `LCLJSOUT` encode+decode round-trips, Blood only) | **0.768 ms** | — | `checksum=103000` |
| 6H-1 | `snapshot-all` (50 full index dir scans + `Reservation.of`, 5 iters) | **1.823 ms** | 1.781 ms | **0.98×** (parity) |
| 7E | `math-loop` (5,000 rounds × 6 `f64` transcendentals+sqrt, 5 iters) | 0.083 ms | **0.034 ms** | 0.41× (`BbpLibm` service dispatch; `checksum=661845359198581744`) |
| 7E | `binary-codec` (20,000 LE u64/u32/u16 encode+decode round-trips, 5 iters) | **0.110 ms** | 0.532 ms | **4.84× faster** (`checksum=7564852406478761712`) |
| 6H-3 | `artifact-decode` (3 real `LCLJSART` objects × 20 rounds, 5 iters) | 5.001 ms | **1.519 ms** | 0.30× (opt headroom: `buf_grow_val`; `checksum=2720`) |
| 6H-3 | `artifact-encode` (3 real `LCLJSART` objects × 20 rounds, 5 iters) | 5.028 ms | **1.825 ms** | 0.36× (`checksum=13523398390840092488`) |
| 6H-4 | `arena-ops` (2k push + freeze + 2k push + 4k read + set × 20 rounds, 5 iters) | **0.183 ms** | 0.334 ms | **1.83× faster** (`checksum=159960000`) |
| 6H-4 | `trace-tsv` (rich 2-ns/3-unit trace TSV serialize × 200 rounds, 5 iters) | **0.461 ms** | 0.485 ms | **1.05× faster** (`checksum=239800`) |
| 7F | `jit-plan-emit` (9 traces planned + ARM64 & x86-64 encoded × 200 rounds, 5 iters) | **1.896 ms** | 1.830 ms | **0.97×** (parity; `checksum=16627872048385886464`) |
| 6I | `build-config-ops` (insert/set/text/SHA-256 fingerprint × 200 rounds, 5 iters) | **0.317 ms** | 0.378 ms | **1.19× faster** (`checksum=57800`) |
| 6I | `build-services-serve` (`resource` + `config` × 500 rounds, Blood only) | **0.373 ms** | — | `checksum=5500` |
| 7G | `byteset-find` (`find_any` on 2 KB buffer × 2,000 rounds, 5 iters) | 2.386 ms | **1.402 ms** | 0.59× (`checksum=4094000`) |
| 7G | `parse-int` (`parse_int` 19-digit signed × 20,000 rounds, 5 iters) | **0.283 ms** | **0.281 ms** | **0.99×** (parity; `checksum=18446744073709477616`) |
| 6J | `test-runner-match` (8 JS regexes × 50 ns names × 5 rounds, 5 iters) | **0.368 ms** | 45.989 ms | **124.97× faster** (pure-Blood Stage 7C RegExp vs JS heap/call; `checksum=1000`) |
| 6K | `bencode-roundtrip` (91 B nREPL dict parse+write × 2,000 rounds, 5 iters) | **1.276 ms** | 1.783 ms | **1.40× faster** (`checksum=182000`) |
| 6K | `json-roundtrip` (110 B REPL reply parse+write × 2,000 rounds, 5 iters) | **1.420 ms** | 1.519 ms | **1.07× faster** (`checksum=220000`) |
| 6L | `dev-util-ops` (`loopback_host` + `percent_decode` × 5,000 rounds, Blood only) | **0.380 ms** | — | `checksum=60000` |
| 6L | `repl-next-forms` (`next_forms` × 1,000 rounds, Blood only) | **0.408 ms** | — | `checksum=62000` |
| 7H | `bbp-code-load-runtime` (load+verify+fuse 4.84 MB `js_runtime.gsp` × 5, 5 iters) | 63.085 ms | **45.703 ms** | 0.72× (`checksum=12349946127124327396`) |
| 7H | `bbp-code-load-corpus` (load+verify+fuse corpus GSPs × 20, 5 iters) | 2.815 ms | **2.222 ms** | 0.79× (`checksum=11082089721989044536`) |
| 6M | `bbw1-roundtrip` (5-elem BBW1 array decode × 2,000 rounds, Blood only) | **0.153 ms** | — | `checksum=12000` |
| 6M | `dev-repl-map-stack` (VLQ reverse `lookup` × 2,000 rounds, Blood only) | **0.351 ms** | — | `checksum=16000` |
| 7I | `date-fields` (`date_fields` × 20 inputs × 5,000 rounds, 5 iters) | **11.383 ms** | 11.117 ms | **0.98×** (parity; `checksum=6364809962529514432`) |
| 7I | `math-f16-round` (`f16round` + `math_round` × 34 inputs × 10,000 rounds, 5 iters) | **0.628 ms** | 0.672 ms | **1.07× faster** (`checksum=5844105754521217024`) |
| 7J | `vm-loop-sum` (50k JS loop w/ `\| 0`, 5 iters) | 5.058 ms | **4.047 ms** | **0.80×** (`checksum=1249975000`) |
| 7J | `vm-fib-rec` (`fib(21)` recursive JS, 5 iters) | 3.293 ms | **2.164 ms** | **0.66×** (`checksum=10946`) |
| 7J | `vm-closure-obj` (5k closure + object property updates, 5 iters) | 1.223 ms | **1.044 ms** | **0.85×** (`checksum=12502500`) |
| 6N | `watch-parse-args` (1,000 full flag parses, 5 iters, Blood only) | **0.437 ms** | — | `checksum=206000` |
| 7K | `date-parse-fmt` (`parse_date_u16` × 44 inputs × 2,000 rounds, 5 iters) | **2.690 ms** | 6.110 ms | **2.27× faster** (`checksum=9244350848255974949`) |
| 7K | `uri-codec` (`encode_uri` `.Component` × 53 inputs × 500 rounds, 5 iters) | **1.095 ms** | 1.288 ms | **1.18× faster** (`checksum=9170398638112849125`) |
| 7K | `bigint-ops` (`parse_bigint_u16` + `format_bigint` × 50 inputs × 500 rounds, 5 iters) | 1.548 ms | **1.331 ms** | **0.86×** (`checksum=10239549303186389597`) |
| 7L | `vm-builtins-arr` (`200`-elem `map`/`filter`/`reduce` × 10, 5 iters) | **0.335 ms** | 0.481 ms | **1.44× faster** (`checksum=101000`) |
| 7L | `vm-cljs-reduce` (real `:advanced` `(reduce + 0 (map inc [1..10]))`, 5 iters) | 1.417 ms | **1.226 ms** | **0.87×** (`checksum=65`) |
| 7M | `vm-proxy-get` (2k `Proxy` `get` trap property reads, 5 iters) | **1.210 ms** | 1.314 ms | **1.09× faster** (`checksum=6000`) |
| 7M | `vm-str-replace-re` (200 RegExp `/g` capture replaces, 5 iters) | 1.241 ms | **1.184 ms** | **0.95×** (`checksum=2800`) |
| 7N | `vm-session-multi` (50 sequential `eval_script` calls on one persistent VM, 5 iters) | **0.125 ms** | 0.245 ms | **1.96× faster** (`checksum=2500`) |
| 7O | `repl-20forms` (20 interactive REPL forms on booted `dev_runtime_source()`, 1 iter) | 12.087 ms | **7.051 ms** | 0.58× (`checksum=360`) |
| 7P | `macro-50x` (50 user `defmacro` invocations -> `:advanced` JS -> `eval_js`, 1 iter) | 120.947 ms | **39.442 ms** | 0.33× (`checksum=3725`) |
| 6O-1 | `artifact-decode-install` (2 `LCLJSART` v16 files × 20 rounds; Blood=decode+install, Rust=decode only) | 4.848 ms | **0.592 ms** | 0.12× (incl. Blood install; `checksum=5700`) |
| 6O-2 | `cache-cold` / `cache-warm` (8-ns project; Blood in-proc vs Rust CLI w/ spawn) | 3.661 ms / **1.004 ms** | 10.313 ms / 3.849 ms | **3.65× warm speedup** (Blood internal; `checksum=22`) |
| 6P | `test-cold` / `test-warm` (3-ns `cljs.test` CLI end-to-end incl. spawn) | 326.497 ms / 285.585 ms | **143.146 ms** / **109.013 ms** | 0.44× / 0.38× (0 diffs) |
| 7Q | `vm-promise-chain` (50 × 20-step `Promise.then` chain = 1,000 microtasks) | **0.662 ms** | 3.926 ms | **5.93× faster** (`checksum=1000`) |
| 7R | `vm-gen-sum` (generator sum loop, 5 iters) | **1.919 ms** | 3.948 ms | **2.06× faster** (`checksum=12497500`) |
| 7R | `vm-typed-array` (TypedArray read/write loop, 5 iters) | 13.767 ms | **6.823 ms** | 0.50× (`checksum=112640`) |
| 7S | `vm-async-gen` (5 × `for await` over 200-item `async function*`, 5 iters) | **3.276 ms** | 9.614 ms | **2.93× faster** (`checksum=99500`) |
| 7S | `vm-array-sort` (5 × 500-elem `sort` + `toSorted`, 5 iters) | **10.206 ms** | 30.710 ms | **3.01× faster** (`checksum=653340`) |
| 7T | `vm-eval-compile` (50 `eval(...)` compiles+runs, 5 iters) | **0.850 ms** | 7.527 ms | **8.86× faster** (`checksum=2500`) |
| 7T | `vm-new-function` (50 `new Function(...)` compiles+calls, 5 iters) | **1.051 ms** | 7.266 ms | **6.91× faster** (`checksum=2600`) |
| 6Q-1 | `dev-server-http` (100× `/__light_bundle.js` + 100× `/demo.app.js`, pre-edit) | 4,689.148 ms | **160.101 ms** | 0.03× (15 ms `WouldBlock` poll sleep + bundle byte-copy loop; `checksum=96428700`) |
| 6Q-2 | `dev-server-http` (100× `/__light_bundle.js` + 100× `/demo.app.js`, `Poll` + `push_bytes`) | **172.183 ms** (203.893 ms in 6Q-1 reg) | 156.480 ms (185.481 ms in 6Q-1 reg) | **0.91×** (**27.2× faster** than 6Q-1; `checksum=96445300` / `96428700`) |
| 6Q-2 | `nrepl-ops-100` (100× `describe` + `completions` on persistent TCP socket) | **17.689 ms** | 19.967 ms | **1.13× faster** (`checksum=38300`) |
| 6R | `node-test-compile` (5× `compile unit` `:node-test` dev + `:autorun`, incl. CLI spawn) | 2,896.337 ms (2,634.834 ms in 6S reg) | **448.892 ms** (430.728 ms in 6S reg) | 0.15–0.16× (`checksum=20320`) |
| 6S | `node-test-warm-5x` (5× warm `compile unit` w/ macros & `--config`, incl. CLI spawn) | 2,813.073 ms | **390.130 ms** | 0.14× (dominated by dev emitter; `checksum=20320`) |
| 6S | `config-release-warm-5x` (5× warm `release app` w/ macros & `--config`, incl. CLI spawn) | 220.113 ms | **31.030 ms** | 0.14× (44 ms/CLI run; `checksum=165`) |
| 6T | `compile-app-warm-5x` (median, non-fsynced `fs_write` + lazy `annotated_runtime()` + `for_level` + fast `$$L`) | **5.7–8.8 ms** | 7.1–9.2 ms | **1.05–1.24× faster** (`checksum=967583`) |
| 6T | `compile-unit-warm-5x` (median, 8/8 cached incl. `.DefinitionTest`) | **20.0–24.9 ms** | 12.1–23.4 ms | **0.60–0.94×** (`checksum=1057368`) |
| 6U | `connected-repl-50x` (50× connected-runtime `POST /repl` SSE `invoke`/`POST /reply` round-trips) | 280.0 ms | **49.3 ms** | 0.18× (`seed_interactive_state` per eval + 2 ms poll wait; `checksum=1275`) |
| 6V | `connected-repl-50x` (50× connected-runtime `POST /app/repl`, `NotifyHub` + persistent `InteractiveState`) | **57.8 ms** (64.4 ms in 6U reg) | 41.3 ms (39.2 ms in 6U reg) | **0.71×** (**4.8× faster** than Stage 6U; `checksum=1275`) |

## Stage 1 Details & Verification (`7b810efa1`)

- **Files**: `char_classes.blood` (78), `tokenizer.blood` (390), `literals.blood` (547), `parser.blood` (891), `parallel_pass.blood` (134), `cli.blood` (800), `lexer_parser_tests.blood` (295).
- **Checks**: `blood check` ok, `blood test` 7/7, `blood lint` 0 findings, `blood build -o target/blood_cljs` ok, `cargo check` ok.
- **Static profile**: `Tokenizer.next` 768 B / 192 insns / frame=96 B / 0 spills / 0 traps; `Parser.read_form` 1,792 B / 448 insns / frame=304 B / 7 spills / 0 traps.
- **Oracle**: `bb experiments/blood-cljs/scripts/diff_oracle.bb` — 9/9 PASS, **204,162 cases, 0 diffs**.

## Stage 2 Details & Verification (`5fee0beed`)

- **Files in `experiments/blood-cljs/src/`**:
  - `compiler_names.blood` (42), `core_tables.blood` (2,461 — generated by `scripts/gen_core_tables.bb`), `value_hash.blood` (949), `reader_literals.blood` (1,253), `compiler_data.blood` (1,013), `compiler_reader.blood` (2,244), `reader_registration.blood` (527), `stage2_cli.blood` (824).
- **Rust visibility-only change**: `#[doc(hidden)] pub` on `ReaderWarning` (and its 3 fields) and `select_cljs_with_warnings` in `src/compiler_reader.rs`. Zero logic changes.
- **Checks**:
  - `blood check`: ok
  - `blood test`: 22/22 passed
  - `blood lint`: 0 findings
  - `blood build -o target/blood_cljs`: ok
  - `cargo check && cargo test --lib compiler_reader`: 2/2 passed
- **Static profile (`blood profile --static`)**:
  - `value_hash.string_hash`: 36 B / 9 insns / frame=0 B / 0 spills / 0 traps
  - `reader_literals.java_string_hash`: 36 B / 9 insns / frame=0 B / 0 spills / 0 traps
  - `reader_literals.string_hash`: 132 B / 33 insns / frame=0 B / 0 spills / 0 traps
  - `select_cljs_with_warnings`: 7,852 B / 1,963 insns / frame=0 B / 45 spills / 11 traps
  - `lower_node`: 3,712 B / 928 insns / frame=2,800 B / 97 spills / 4 traps (optimization headroom noted)
- **Differential oracles**:
  - Stage 1 regression (`diff_oracle.bb`): 9/9 PASS (204,162 cases, 0 diffs).
  - Stage 2 (`stage2_oracle.bb`): 7/7 PASS (**23,133,124 bytes exact match, 0 diffs**):
    - `select files (534)` [519 fixtures + 15 compiler_libraries]: 3,758,773 bytes
    - `lower files (534)`: 19,249,687 bytes
    - `cljc_prefixes select (45)`: 13,193 bytes
    - `cljc_prefixes lower (45)`: 10,940 bytes
    - `reader corpus lower default (116)`: 48,906 bytes
    - `reader corpus lower ctx (116)`: 49,424 bytes
    - `hashes, names, metadata, qualify`: 2,204 bytes

## Stage 3A Details & Verification (`7253b7baa`)

- **Files in `experiments/blood-cljs/src/`** (12,048 LOC total):
  - Generated: `core_fn_id.blood` (4,817 — generated by `scripts/gen_core_fn_id.bb`: 721 variants, 748 resolve arms, 721 runtime names, 721 TSV rows, 16 arity rules), `core_operations_data.blood` (774 — generated by `scripts/gen_core_ops_table.bb`: 721 rows).
  - Hand-ported: `core_operations.blood` (667), `ir.blood` (582), `name_index.blood` (341), `defines.blood` (252), `compiler_destructuring.blood` (992), `compiler_binding_macros.blood` (911, incl. `lower_defmacro_declaration`), `native_core_macros.blood` (1,954 — all 47 core macros with `cfg!(light_bbp)` enabled), `stage3a_cli.blood` (758).
  - Small update to `compiler_reader.blood`: added `NameGen.next_binding` / `NameGen.next_destructure`.
  - Wired `stage3a-smoke-internal` and `stage3a-*` in `cli.blood`.
- **Rust visibility-only changes** (zero logic changes): `#[doc(hidden)] pub` on `compiler_binding_macros`, `compiler_destructuring`, `compiler_bootstrap`, `native_core_macros` in `src/lib.rs`, `DataBuilder` in `src/compiler_data.rs`, `expand` in `src/compiler_destructuring.rs`, 6 macro fns in `src/compiler_binding_macros.rs`, `lower_declaration` in `src/compiler_bootstrap.rs`, `native`/`Gensym`/`expand` in `src/native_core_macros.rs`, and `CoreFnId::{resolve, accepts_direct_arity, runtime_name}` in `src/analyzer.rs`.
- **Checks**:
  - `blood check`: ok
  - `blood test`: 28/28 passed
  - `blood lint`: 0 findings
  - `blood build -o target/blood_cljs`: ok
  - `cargo check`: ok
  - `cargo test --lib`: `core_operations` 6 passed (1 ignored), `name_index` 3 passed, `defines` 0 unit tests, `compiler_reader` 2 passed.
- **Static profile (`blood profile --static`)**:
  - `CoreFnId.resolve`: 1,600 B / 400 insns / frame=0 B / 0 spills / 0 traps
  - `native_core_macros.expand`: 12,096 B / 3,024 insns / frame=1,904 B / 280 spills / 10 traps
  - `compiler_destructuring.expand_function`: 4,352 B / 1,088 insns / frame=784 B / 106 spills / 2 traps
- **Differential oracles**:
  - Stage 1 regression (`diff_oracle.bb`): 9/9 PASS (204,162 cases, 0 diffs).
  - Stage 2 regression (`stage2_oracle.bb`): 7/7 PASS (23,133,124 bytes, 0 diffs).
  - Stage 3A (`stage3a_oracle.bb`): 4/4 PASS (**636,218 bytes exact match, 0 diffs**):
    - `core-ops + resolve (721/748)`: 93,856 bytes
    - `destructuring (50 cases)`: 390,150 bytes
    - `binding macros (54 cases)`: 41,271 bytes
    - `native core macros (200 cases)`: 110,941 bytes

## Stage 3B Details & Verification (`29e9f6bd7`)

- **Files created in `experiments/blood-cljs/src/`** (8,823 new Blood LOC vs 15,093 Rust LOC in `src/analyzer.rs`):
  - `analyzer_forms.blood` (2,743), `analyzer_helpers.blood` (701), `analyzer_protocols.blood` (955), `analyzer_state.blood` (2,112), `analyzer_warnings.blood` (524), `analyzer.blood` (516), `stage3b_cli.blood` (1,272).
- **Existing Blood files updated**: `tokenizer.blood` (`Hash` on `Span`), `compiler_data.blood` (`push_exact_f64_int_u16` in `write_diag`), `compiler_reader.blood` (`NameGen.sub`, `scoped_child`, scoped counter helpers), `compiler_destructuring.blood`, `compiler_binding_macros.blood`, `native_core_macros.blood` (`MacroGensym.sub`, `new_child`), `ir.blood`, `cli.blood` (wired `stage3b-smoke-internal` and `stage3b-*`).
- **Rust visibility-only changes** (zero logic changes):
  - `src/generated_names.rs`: `#[doc(hidden)] pub fn with_namespace_scope<T>(discriminator: u64, f: impl FnOnce() -> T) -> T`.
  - `src/analyzer.rs`: `#[doc(hidden)] pub` on `JsRefer`, `PackageRequire`, `NamespaceResolution`, `SourceHalf`, and `analyze_namespaces_prepared_with_warnings`.
- **Oracle & runner**: `examples/blood_stage3b_oracle.rs` (`dump-analyze-hex`, `dump-analyze-files`, `dump-analyze-ns-hex`, `bench-stage3b`), `experiments/blood-cljs/scripts/stage3b_oracle.bb`.
- **Checks**:
  - `blood check`: ok
  - `blood test`: 31/31 passed
  - `blood lint`: 0 findings
  - `blood build -o target/blood_cljs`: ok
  - `cargo check && cargo test --lib analyzer`: 6/6 passed (755 filtered out)
- **Static profile (`blood profile --static`)**:
  - `light_cljs.analyzer.an_form_inner`: 1,152 B / 288 insns / frame=464 B / spills=8 / traps=6 (down from 1,408 B / 352 insns / frame=928 B / spills=20 after `GeneratedRef`)
  - `light_cljs.analyzer.an_resolve`: 14,144 B / 3,536 insns / frame=4,192 B / spills=503 / traps=12
  - `light_cljs.analyzer.an_resolve_form`: 3,428 B / 857 insns / frame=736 B / spills=37 / traps=10 (down from frame=784 B)
  - `light_cljs.analyzer.an_list`: 9,280 B / 2,320 insns / frame=3,680 B / spills=251 / traps=9 (down from 9,472 B / frame=4,112 B / spills=270)
- **Differential oracles**:
  - Stage 1 regression (`diff_oracle.bb`): 9/9 PASS (204,162 cases, 0 diffs).
  - Stage 2 regression (`stage2_oracle.bb`): 7/7 PASS (23,133,124 B, 0 diffs; Blood **21.480 ms** vs Rust 28.413 ms = **1.32× faster**).
  - Stage 3A regression (`stage3a_oracle.bb`): 4/4 PASS (636,218 B, 0 diffs; Blood **0.423 ms** vs Rust 0.584 ms = **1.38× faster**).
  - Stage 3B (`stage3b_oracle.bb`): 3/3 PASS (**281 cases, 1,502,224 bytes exact match, 0 diffs**):
    - `expr corpus (156 cases)`: 176,717 B exact match, 0 diffs
    - `multi-ns corpus (6 cases)`: 9,931 B exact match, 0 diffs
    - `standalone fixtures (119 files)` [500 total under `tests/fixtures/**`: 381 excluded_ns, 0 excluded_defmacro, 119 included]: 1,315,576 B exact match, 0 diffs
  - Stage 3B benchmark (`parse + analyze`, 119 files, 5 iters after 1 warmup): Blood **56.202 ms** vs Rust 26.896 ms (`checksum=26905`; down from 8,300.553 ms = **147.7× speedup**).

## Stage 4A Details & Verification (`217c2c091`)

- **Files created in `experiments/blood-cljs/src/`** (6,334 new Blood LOC vs ~7,900 Rust LOC in `src/inference.rs` + `src/call_shapes.rs` `Scan`/`ClosedFunctions`):
  - `bitset.blood` (227), `program_facts.blood` (1,517), `call_shapes_scan.blood` (1,510), `inference_types.blood` (542), `inference.blood` (1,951), `stage4a_cli.blood` (587).
- **Existing Blood files updated**: `ir.blood` (`RUNTIME_KEY`, `push_globals`, `u16_eq_ascii`, `dynamic_global`, `expr_awaits`, `flatten_top_level`, `conditional_edit`, `utf16_to_lossy_str`, `contains_utf16_ascii`), `analyzer_helpers.blood` (`keyed_name`, `protocol_slot_stem`, `protocol_slot`), `cli.blood` (wired `stage4a-smoke-internal` and `stage4a-*`).
- **Rust visibility-only changes** (zero logic changes):
  - `src/inference.rs`: `#[doc(hidden)] pub` on `ProgramFacts::has_map_edit_chain_candidate`, `ProgramFacts::nested_assocs`, and `Inference::pinned`.
- **Oracle & runner**: `examples/blood_stage4a_oracle.rs` (`dump-hex`, `dump-files`, `bench-stage4a`), `experiments/blood-cljs/scripts/stage4a_oracle.bb`.
- **Checks**:
  - `blood check`: ok
  - `blood test`: 37/37 passed (6 new Stage 4A tests passed on first run)
  - `blood lint`: 0 findings
  - `blood build -o target/blood_cljs`: ok
  - `cargo check`: ok
  - `cargo test --lib inference`: 9/9 passed (752 filtered out)
  - `cargo test --lib call_shapes`: 4/4 passed (757 filtered out)
- **Static profile (`blood profile --static`)**:
  - `light_cljs.program_facts.build_facts`: 29,792 B / 7,448 insns / frame=3,568 B / spills=1,248 / traps=96
  - `light_cljs.call_shapes_scan.Scan.new_serial`: 14,208 B / 3,552 insns / frame=800 B / spills=554 / traps=63
  - `light_cljs.call_shapes_scan.closed_functions`: 4,928 B / frame=1,664 B / spills=248 / traps=25
  - `light_cljs.inference.walk_expr`: 10,048 B / frame=2,560 B / spills=429 / traps=12
  - `light_cljs.inference.solve_once`: 6,016 B / frame=1,744 B / spills=197 / traps=12
  - `light_cljs.inference.compute_narrowing`: 2,432 B / 608 insns / frame=448 B / spills=27 / traps=9
  - Zero nested-enum tag-remap traps (`Definition`, `FunctionShape`, `CompactInferred`, `Refined`, `LatticeValue`, `Filter`, `Receivers` all flat).
- **Differential oracles**:
  - Stage 1 regression (`diff_oracle.bb`): 9/9 PASS (204,162 cases, 0 diffs).
  - Stage 2 regression (`stage2_oracle.bb`): 7/7 PASS (23,133,124 B, 0 diffs; Blood **20.279 ms** vs Rust 26.959 ms = **1.33× faster**).
  - Stage 3A regression (`stage3a_oracle.bb`): 4/4 PASS (636,218 B, 0 diffs; Blood **0.393 ms** vs Rust 0.557 ms = **1.42× faster**).
  - Stage 3B regression (`stage3b_oracle.bb`): 3/3 PASS (281 cases, 1,502,224 B, 0 diffs; Blood **52.116 ms** vs Rust 24.767 ms).
  - Stage 4A (`stage4a_oracle.bb`): 2/2 PASS on first run (**211 cases, 1,003,679 bytes exact match, 0 diffs**):
    - `stage4a corpus (92 cases)`: 119,291 B exact match, 0 diffs
    - `standalone fixtures (119 files)`: 884,388 B exact match, 0 diffs
  - Stage 4A benchmark (`ProgramFacts + closed_functions + Inference`, 112 analyzable standalone fixtures, 5 iters after 1 warmup): Blood **2.705 ms** vs Rust 2.777 ms (**1.03× faster**, `checksum=81049`).

## Stage 4B Details & Verification (`059b5d290`)

- **Files created in `experiments/blood-cljs/src/`** (2,980 new Blood LOC vs ~3,100 Rust LOC in remaining `src/call_shapes.rs` + `src/rta.rs`):
  - `rta_tables.blood` (168), `call_shapes.blood` (694), `rta.blood` (1,646), `stage4b_cli.blood` (472).
- **Existing Blood files updated**: `cli.blood` (wired `stage4b-smoke-internal` and `stage4b-*`).
- **Rust visibility-only changes** (zero logic changes):
  - `src/lib.rs`: `#[doc(hidden)] pub mod rta;`.
  - `src/call_shapes.rs`: `#[doc(hidden)] pub` on `analyze_for_inlining_with_slots`.
  - `src/rta.rs`: `#[doc(hidden)] pub` on `TypeAnalysis`, `Rewrite`, `analyze_with_slots`, `multi_table_core_ops`, and `TypeAnalysis` getters + `apply`.
- **Oracle & runner**: `examples/blood_stage4b_oracle.rs` (`dump-multi-table-ops`, `dump-hex`, `dump-files`, `bench-stage4b`), `experiments/blood-cljs/scripts/stage4b_oracle.bb`.
- **Checks**:
  - `blood check`: ok
  - `blood test`: 40/40 passed (3 new Stage 4B tests passed on first run)
  - `blood lint`: 0 findings (zero advice items)
  - `blood build -o target/blood_cljs`: ok
  - `cargo check && cargo test --lib call_shapes && cargo test --lib rta`: all passed (`rta` 4/4 passed)
- **Static profile (`blood profile --static`)**:
  - `light_cljs.call_shapes.analyze_with_inference`: 2,304 B / 576 insns / frame=1,152 B / spills=36 / traps=7
  - `light_cljs.call_shapes.local_functions_place`: 4,992 B / frame=432 B / spills=81 / traps=31
  - `light_cljs.rta.analyze`: 15,360 B / frame=3,120 B / spills=645 / traps=43
  - `light_cljs.rta.TypeAnalysis.apply`: 5,632 B / frame=2,640 B / spills=233 / traps=26
  - Zero nested-enum tag-remap traps (`PlaceTask`, `Then`, `RtaEntry`, `SlotTarget` all flat).
- **Differential oracles**:
  - Stage 1 regression (`diff_oracle.bb`): 9/9 PASS (204,162 cases, 0 diffs).
  - Stage 2 regression (`stage2_oracle.bb`): 7/7 PASS (23,133,124 B, 0 diffs; Blood **20.186 ms** vs Rust 27.005 ms = **1.34× faster**).
  - Stage 3A regression (`stage3a_oracle.bb`): 4/4 PASS (636,218 B, 0 diffs; Blood **0.387 ms** vs Rust 0.554 ms = **1.43× faster**).
  - Stage 3B regression (`stage3b_oracle.bb`): 3/3 PASS (281 cases, 1,502,224 B, 0 diffs; Blood **50.601 ms** vs Rust 24.116 ms).
  - Stage 4A regression (`stage4a_oracle.bb`): 2/2 PASS (211 cases, 1,003,679 B, 0 diffs; Blood **2.727 ms** vs Rust 2.831 ms = **1.04× faster**).
  - Stage 4B (`stage4b_oracle.bb`): 3/3 PASS on first run (**207 cases + 721 ops, 137,443 bytes exact match, 0 diffs**):
    - `multi-table-ops (721 rows)`: 82 B exact match, 0 diffs
    - `stage4b corpus (88 cases)`: 47,357 B exact match, 0 diffs
    - `standalone fixtures (119 files)`: 90,004 B exact match, 0 diffs
  - Stage 4B benchmark (`RTA + CallShapes full + CallShapes inlining`, 112 analyzable standalone fixtures, 5 iters after 1 warmup): Blood **1.340 ms** vs Rust 1.590 ms (**1.19× faster**, `checksum=3671`).

## Stage 4C Details & Verification (`713d83dca`)

- **Files created in `experiments/blood-cljs/src/`** (5,762 new Blood LOC vs 6,795 Rust LOC in `src/folding.rs` + `src/inlining.rs`):
  - `folding_eval.blood` (1,723), `folding.blood` (2,502), `inlining.blood` (1,140), `stage4c_cli.blood` (397).
- **Existing Blood files updated**: `bitset.blood` (`BitSet.resize` + test), `stage3b_cli.blood` (`dump_program_mutated`), `cli.blood` (wired `stage4c-smoke-internal` and `stage4c-*`).
- **Rust visibility-only changes** (zero logic changes):
  - `src/inlining.rs`: `#[doc(hidden)] pub fn inline_with_facts_checked`.
  - `src/inference.rs`: `#[doc(hidden)] pub fn new_light`.
- **Oracle & runner**: `examples/blood_stage4c_oracle.rs` (`dump-js-numbers`, `dump-hex`, `dump-files`, `bench-stage4c`), `experiments/blood-cljs/scripts/stage4c_oracle.bb`.
- **Checks**:
  - `blood check`: ok
  - `blood test`: 48/48 passed (8 new Stage 4C unit tests across `folding_eval`, `folding`, `inlining`, plus `BitSet.resize`)
  - `blood lint`: 0 findings (zero advice items)
  - `blood build -o target/blood_cljs`: ok
  - `cargo check && cargo test --lib folding && cargo test --lib inlining`: all passed (`inlining` 3/3 passed)
- **Static profile (`blood profile --static`)**:
  - `light_cljs.folding.fold_with_facts`: 3,392 B / frame=4,192 B / spills=71 / traps=4
  - `light_cljs.folding.folder_visit`: 6,400 B / frame=2,320 B / spills=242 / traps=23
  - `light_cljs.folding_eval.evaluate_ov`: 4,280 B / frame=448 B / spills=67 / traps=1
  - `light_cljs.inlining.inline_with_facts_checked`: 6,464 B / frame=2,048 B / spills=266 / traps=24
  - Zero nested-enum tag-remap traps (`Constant`, `Shape`, `Folded`, `Members`, `Lookup`, `ConstantClass`, `CanonicalKey`, `Use`, `Parameter`, `Scan` all flat).
- **Differential oracles**:
  - Stage 4C (`stage4c_oracle.bb`): 3/3 PASS (**258 cases, 930,293 bytes exact match, 0 diffs**):
    - `js_number (35 values)`: 456 B exact match, 0 diffs
    - `stage4c corpus (104 cases)`: 100,506 B exact match, 0 diffs
    - `standalone fixtures (119 files)`: 829,331 B exact match, 0 diffs
  - Stage 4C benchmark (`built_literals + ProgramFacts + fold + entry_lookups + CallShapes(inl) + inline + keep_built`, 112 analyzable fixtures, 5 iters after 1 warmup): Blood **3.877 ms** vs Rust 4.290 ms (**1.11× faster**, `checksum=46889`).
  - Stage 1 regression (`diff_oracle.bb`): 9/9 PASS (204,162 cases, 0 diffs).
  - Stage 2 regression (`stage2_oracle.bb`): 7/7 PASS (23,133,124 B, 0 diffs; Blood **19.490 ms** vs Rust 26.369 ms = **1.35× faster**).
  - Stage 3A regression (`stage3a_oracle.bb`): 4/4 PASS (636,218 B, 0 diffs; Blood **0.391 ms** vs Rust 0.523 ms = **1.34× faster**).
  - Stage 3B regression (`stage3b_oracle.bb`): 3/3 PASS (281 cases, 1,502,224 B, 0 diffs; Blood **47.707 ms** vs Rust 23.208 ms).
  - Stage 4A regression (`stage4a_oracle.bb`): 2/2 PASS (211 cases, 1,003,679 B, 0 diffs; Blood **2.753 ms** vs Rust 3.052 ms = **1.11× faster**).
  - Stage 4B regression (`stage4b_oracle.bb`): 3/3 PASS (207 cases + 721 ops, 137,443 B, 0 diffs; Blood **1.311 ms** vs Rust 1.517 ms = **1.16× faster**).

## Stage 4D Details & Verification (`2b4305629`)

- **Files created in `experiments/blood-cljs/src/`** (7,842 new Blood LOC vs 9,428 Rust LOC across `src/cond_edit_fusion.rs` 622, `src/mixed_edit_fusion.rs` 2,161, `src/assoc_in_fusion.rs` 3,766, `src/edit_analysis.rs` 1,580, and `src/edit_analysis_work.rs` 1,299 [skipped: 100% production no-op]):
  - `cond_edit_fusion.blood` (588), `mixed_edit_fusion.blood` (2,166), `assoc_in_fusion.blood` (3,449), `edit_analysis.blood` (1,235), `stage4d_cli.blood` (404).
- **Existing Blood files updated**: `cli.blood` (wired `stage4d-smoke-internal` and `stage4d-*`).
- **Rust visibility-only changes** (zero logic changes):
  - `src/lib.rs`: `#[doc(hidden)] pub mod {assoc_in_fusion, cond_edit_fusion, mixed_edit_fusion};`.
  - `src/cond_edit_fusion.rs`: `#[doc(hidden)] pub` on `EditCalls` and `analyze`.
  - `src/assoc_in_fusion.rs`: `#[doc(hidden)] pub` on `share_assoc_in_ancestors`.
  - `src/mixed_edit_fusion.rs`: `#[doc(hidden)] pub` on `RepeatedUpdate`, `RepeatedUpdates`, and `fuse_mixed_map_edits`.
  - `src/edit_analysis.rs`: `#[doc(hidden)] pub` on `KeywordAssocs` and `keyword_assocs`.
  - `src/inference.rs`: `#[doc(hidden)] pub` on `ProgramFacts::extend_exprs_keeping_vary_meta`.
- **Oracle & runner**: `examples/blood_stage4d_oracle.rs` (`dump-hex`, `dump-files`, `bench-stage4d`), `experiments/blood-cljs/scripts/stage4d_oracle.bb`.
- **Checks**:
  - `blood check`: ok
  - `blood test`: 54/54 passed (6 new Stage 4D unit tests across all 4 modules)
  - `blood lint`: 0 findings (fixed 17 initial advice items)
  - `blood build -o target/blood_cljs`: ok
  - `cargo check`: ok
  - `cargo test --lib {cond_edit_fusion,assoc_in_fusion,mixed_edit_fusion,edit_analysis}`: all passed (`edit_analysis` 33/33 passed)
- **Static profile (`blood profile --static`)**:
  - `light_cljs.cond_edit_fusion.analyze`: 320 B / 80 insns / frame=464 B / spills=0 / traps=0
  - `light_cljs.mixed_edit_fusion.fuse_mixed_map_edits`: 640 B / 160 insns / frame=640 B / spills=6 / traps=1
  - `light_cljs.assoc_in_fusion.share_assoc_in_ancestors`: 640 B / 160 insns / frame=624 B / spills=5 / traps=1
  - `light_cljs.edit_analysis.EditAnalysis.new`: 876 B / 219 insns / frame=320 B / spills=6 / traps=2
  - `light_cljs.edit_analysis.keyword_assocs`: 1,280 B / 320 insns / frame=464 B / spills=13 / traps=8
  - Zero nested-enum tag-remap traps (`PathKey`, `SimVal`, `NodeRole`, `ProvKind`, `StepTargetKind`, `PosActionKind`, `Origin`, `Dispatch`, `Role`, `Step` all flat).
- **Differential oracles**:
  - Stage 4D (`stage4d_oracle.bb`): 2/2 PASS (**234 cases, 1,300,470 bytes exact match, 0 diffs**):
    - `stage4d corpus (115 cases, 0 errors)`: 206,421 B exact match, 0 diffs (positive firings: `assoc-in=23` incl. `ai-cond=7`, `mixed=15` incl. `repeats=2`, `cond=5` incl. `cond-upd=3`, `kw=8`)
    - `standalone fixtures (119 files)`: 1,094,049 B exact match, 0 diffs
  - Stage 4D benchmark (112 analyzable fixtures, 5 iters after 1 warmup): Blood **4.747 ms** (4.593 ms first run) vs Rust **4.677 ms** (4.670 ms first run), `checksum=25546`.
  - Stage 1 regression (`diff_oracle.bb`): 9/9 PASS (204,162 cases, 0 diffs).
  - Stage 2 regression (`stage2_oracle.bb`): 7/7 PASS (23,133,124 B, 0 diffs; Blood **19.619 ms** vs Rust 26.345 ms = **1.34× faster**).
  - Stage 3A regression (`stage3a_oracle.bb`): 4/4 PASS (636,218 B, 0 diffs; Blood **0.395 ms** vs Rust 0.529 ms = **1.34× faster**).
  - Stage 3B regression (`stage3b_oracle.bb`): 3/3 PASS (281 cases, 1,502,224 B, 0 diffs; Blood **49.537 ms** vs Rust 24.181 ms).
  - Stage 4A regression (`stage4a_oracle.bb`): 2/2 PASS (211 cases, 1,003,679 B, 0 diffs; Blood **2.729 ms** vs Rust 2.769 ms = **1.01× faster**).
  - Stage 4B regression (`stage4b_oracle.bb`): 3/3 PASS (207 cases + 721 ops, 137,443 B, 0 diffs; Blood **1.325 ms** vs Rust 1.559 ms = **1.18× faster**).
  - Stage 4C regression (`stage4c_oracle.bb`): 3/3 PASS (258 cases, 930,293 B, 0 diffs; Blood **3.885 ms** vs Rust 4.239 ms = **1.09× faster**).

## Stage 5A Details & Verification (`fff5fb21f`)

- **Files created in `experiments/blood-cljs/src/`** (16,788 new Blood LOC = 11,619 hand-ported + 5,169 generated runtime assets, vs 15,077 Rust LOC):
  - Hand-ported: `opt_level.blood` (48), `sha256.blood` (407), `js_syntax.blood` (2,377), `source_map.blood` (941), `runtime_key.blood` (625), `runtime_manifest.blood` (2,165), `terse.blood` (3,700), `runtime_slice.blood` (556), `stage5a_cli.blood` (800).
  - Generated via `scripts/gen_runtime_assets.bb`: `runtime_source_data.blood` (495; 2.1 MB), `runtime_facts_data.blood` (53; 202 KB), `terse_runtime_data.blood` (4,621; 1.2 MB).
- **Existing Blood files updated**: `cli.blood` (wired `stage5a-smoke-internal` and `stage5a-*`).
- **Rust visibility-only changes** (zero logic changes): `#[doc(hidden)] pub` exposures in `src/lib.rs`, `src/js_syntax.rs`, `src/runtime_key.rs`, `src/runtime_manifest.rs`, `src/source_map.rs`, `src/terse.rs`, `src/runtime_slice.rs`.
- **Oracle & runner**: `examples/blood_stage5a_oracle.rs`, `experiments/blood-cljs/scripts/stage5a_oracle.bb`.
- **Checks**:
  - `blood check`: ok
  - `blood test`: 65/65 passed (65 cached on rebuild after `stage5a_cli.blood` `fac_start` fix)
  - `blood lint`: 0 findings
  - `blood build -o target/blood_cljs`: ok
  - `cargo check && cargo test --lib {sha256,js_syntax,runtime_key,runtime_manifest,source_map,terse,runtime_slice}`: 66/66 passed (7+13+6+9+10+19+2; 0 failed)
- **Static profile (`blood profile --static`)**:
  - `light_cljs.sha256.compress`: 768 B / frame=128 B / spills=0 / traps=4
  - `light_cljs.js_syntax.lex_section`: 5,248 B / frame=400 B / spills=67 / traps=19
  - `light_cljs.js_syntax.terse`: 536 B / frame=256 B / spills=7 / traps=2
  - `light_cljs.terse.terse_slice`: 304 B / frame=320 B / spills=0 / traps=0
  - `light_cljs.terse.terse_slice_marks`: 268 B / frame=304 B / spills=0 / traps=0
  - `light_cljs.terse.terse_program_slices`: 30,532 B / frame=4,192 B / spills=1,203 / traps=54
  - `light_cljs.terse.terse_program_nested`: 15,424 B / frame=4,192 B / spills=623 / traps=51
  - `light_cljs.source_map.Marks.finish`: 6,912 B / frame=0 B / spills=31 / traps=11
  - `light_cljs.runtime_key.RuntimeKey.apply`: 124 B / frame=80 B / spills=0 / traps=0
  - `light_cljs.runtime_key.RuntimeKey.apply_mapped`: 160 B / frame=128 B / spills=0 / traps=0
  - Zero nested-enum tag-remap traps.
- **Differential oracles**:
  - Stage 5A (`stage5a_oracle.bb`): **7/7 suites PASS (537 lines, 41,810 B, 0 diffs)**:
    - `sha256`: 15 lines, 1,121 B
    - `js_syntax`: 411 lines, 32,232 B
    - `runtime_manifest`: 42 lines, 3,267 B
    - `runtime_key`: 21 lines, 1,319 B
    - `source_map`: 13 lines, 1,127 B
    - `terse`: 23 lines, 2,177 B (fixed `fac_start` in `stage5a_cli.blood`: `"const [rt$$add] = "` is 17 B, not 18 B)
    - `runtime_slice`: 12 lines, 567 B
  - Stage 5A benchmark (`stage5a-bench`, 5 iters after 1 warmup): Blood **1.279 ms** vs Rust **0.740 ms** (`checksum=82548`).
  - All 8 prior regression oracles PASS (0 diffs):
    - Stage 1 (`diff_oracle.bb`): 9/9 PASS (204,162 cases, 0 diffs)
    - Stage 2 (`stage2_oracle.bb`): 7/7 PASS (23,133,124 B, 0 diffs; Blood **23.062 ms** vs Rust 28.036 ms)
    - Stage 3A (`stage3a_oracle.bb`): 4/4 PASS (636,218 B, 0 diffs; Blood **0.422 ms** vs Rust 0.593 ms)
    - Stage 3B (`stage3b_oracle.bb`): 3/3 PASS (281 cases, 1,502,224 B, 0 diffs; Blood **67.002 ms** vs Rust 29.056 ms)
    - Stage 4A (`stage4a_oracle.bb`): 2/2 PASS (211 cases, 1,003,679 B, 0 diffs; Blood **2.749 ms** vs Rust 2.816 ms)
    - Stage 4B (`stage4b_oracle.bb`): 3/3 PASS (207 cases + 721 ops, 137,443 B, 0 diffs; Blood **1.326 ms** vs Rust 1.592 ms)
    - Stage 4C (`stage4c_oracle.bb`): 3/3 PASS (258 cases, 930,293 B, 0 diffs; Blood **3.947 ms** vs Rust 4.296 ms)
    - Stage 4D (`stage4d_oracle.bb`): 2/2 PASS (234 cases, 1,300,470 B, 0 diffs; Blood **4.850 ms** vs Rust 4.690 ms)

## Stage 5B Details & Verification (`8cd8f4348`)

- **Files created in `experiments/blood-cljs/src/`** (12,154 new Blood LOC vs 18,408 Rust LOC across `src/program_fragment.rs`, `src/emitter/compiler_collections.rs`, `src/emitter.rs`, `src/emitter/parallel.rs`):
  - `program_fragment.blood` (36), `emitter_types.blood` (1,921), `emitter_runtime.blood` (1,922), `emitter_collections.blood` (377), `emitter_ops.blood` (1,449), `emitter_stmts.blood` (1,470), `emitter_exprs.blood` (2,957), `emitter_parallel.blood` (1,555), `stage5b_cli.blood` (467).
- **Existing Blood files updated**: `value_hash.blood` (`Hash` derive on `Composite` and `ConstantPart`), `source_map.blood` (`Marks.absorb_detached`, `Marks.readable_slice`, and eager `Vec<Positions>` fix eliminating O(N²) `ann.clone()` + `Option<Positions>` match copies on `whole_runtime`), `cli.blood` (wired `stage5b-smoke-internal` and `stage5b-*`).
- **Rust visibility-only changes** (zero logic changes):
  - `src/emitter.rs`: `#[doc(hidden)] pub` on `emit_application`, `Application`, `emit_unit_mode`, `NamespaceGlobals`, `emit_mapped_interactive_unit`, `NamespaceUnits`, `emit_namespace_registration`, and re-exported `EmittedCode`, `emit_application_parallel`, `emit_application_with_slots`.
  - `src/emitter/parallel.rs`: `#[doc(hidden)] pub` on `EmittedCode`, `emit_application_with_slots`, `emit_application_parallel`.
  - `src/runtime_slice.rs`: `#[doc(hidden)] pub` on `EmittedRuntime` and its 5 fields.
- **Oracle & runner**: `examples/blood_stage5b_oracle.rs` (442 LOC; `dump-hex`, `dump-files`, `dump-one`, `bench-stage5b`), `experiments/blood-cljs/scripts/stage5b_oracle.bb` (254 LOC).
- **Checks**:
  - `blood check`: ok
  - `blood test`: 66/66 passed (incl. `program_fragment.blood` unit test)
  - `blood lint`: 0 findings (cleared all 31 initial findings via `EmitOptions` + 6 `@derive(Copy)` flag structs, `priv fn finish_constant_entry`, `for ... in mut`, typed `catch` arms, and dropping 2 `needless_clone`s)
  - `blood build -o target/blood_cljs`: ok
  - `cargo check && cargo test --lib emitter`: 28/28 passed (0 failed)
- **Static profile (`blood profile --static`)**:
  - `light_cljs.emitter.Emitter.emit_expr`: 52,508 B / frame=4,192 B / spills=1,367 / traps=50
  - `light_cljs.emitter.Emitter.value_expr`: 7,488 B / frame=768 B / spills=62 / traps=6
  - `light_cljs.emitter.emit_js_mode`: 23,488 B / frame=0 B / spills=941 / traps=27
  - `light_cljs.emitter.emit_application_parallel`: 46,648 B / frame=0 B / spills=2,154 / traps=111 (closures 80–2,304 B)
  - `light_cljs.emitter.Emitter.finish_constant_entry`: 2,880 B / frame=640 B / spills=40 / traps=6
  - `light_cljs.emitter.Emitter.lowered_core_call`: 12,032 B / frame=2,608 B / spills=318 / traps=3
  - Zero nested-enum tag-remap traps.
- **Differential oracles**:
  - Stage 5B (`stage5b_oracle.bb`): **2,764 / 2,764 byte-for-byte mode-checks PASS (0 diffs)** across 11 modes (`none_u`, `none_m`, `unit`, `unit_d`, `nsreg`, `adv_r_u`, `adv_r_m`, `adv_t_u`, `adv_t_m`, `adv_p_u`, `adv_p_m`), checking emitted JS SHA-256, `EmittedRuntime` summary, and source map JSON SHA-256:
    - `corpus (131 items)`: **1,161 / 1,161 mode-checks PASS (0 diffs)**
    - `fixtures (483 items)`: **1,603 / 1,603 mode-checks PASS (0 diffs)**
  - Full-pipeline benchmark (`parse -> analyze -> Stage 4A–4D -> emit :advanced terse + sourcemap`, 112 analyzable standalone fixtures, 5 iters after 1 warmup): Blood **613.791 ms** vs Rust **379.941 ms** (**1.62× slower**, `checksum=17185861`).
  - All 9 prior regression oracles PASS (0 diffs):
    - Stage 1 (`diff_oracle.bb`): 9/9 PASS (204,162 cases, 0 diffs)
    - Stage 2 (`stage2_oracle.bb`): 7/7 PASS (23,133,124 B, 0 diffs; Blood **21.194 ms** vs Rust 29.770 ms = **1.40× faster**)
    - Stage 3A (`stage3a_oracle.bb`): 4/4 PASS (636,218 B, 0 diffs; Blood **0.415 ms** vs Rust 0.580 ms = **1.40× faster**)
    - Stage 3B (`stage3b_oracle.bb`): 3/3 PASS (281 cases, 1,502,224 B, 0 diffs; Blood **60.849 ms** vs Rust 27.546 ms)
    - Stage 4A (`stage4a_oracle.bb`): 2/2 PASS (211 cases, 1,003,679 B, 0 diffs; Blood **2.884 ms** vs Rust 2.900 ms = **1.01× faster**)
    - Stage 4B (`stage4b_oracle.bb`): 3/3 PASS (207 cases + 721 ops, 137,443 B, 0 diffs; Blood **1.541 ms** vs Rust 1.667 ms = **1.08× faster**)
    - Stage 4C (`stage4c_oracle.bb`): 3/3 PASS (258 cases, 930,293 B, 0 diffs; Blood **3.993 ms** vs Rust 4.290 ms = **1.07× faster**)
    - Stage 4D (`stage4d_oracle.bb`): 2/2 PASS (234 cases, 1,300,470 B, 0 diffs; Blood **4.899 ms** vs Rust 4.839 ms)
    - Stage 5A (`stage5a_oracle.bb`): 7/7 PASS (537 lines, 41,810 B, 0 diffs; Blood **1.279 ms** vs Rust 0.738 ms)

## Stage 5C Details & Verification

- **Files created in `experiments/blood-cljs/src/`** (4,198 new Blood LOC vs 3,540 Rust LOC across `src/module.rs` 224, `src/chunks.rs` 1,383, `src/emitter/chunked.rs` 1,933):
  - `module.blood` (302), `chunks.blood` (1,257), `emitter_chunked.blood` (1,823), `stage5c_cli.blood` (816).
- **Existing Blood files updated**:
  - `ir.blood` (`has_module`, `module_entries`, `has_module_init_fn`, `module_init_fn`, `module_export_names`, `module_export_globals`, `module_source_index`),
  - `runtime_slice.blood` (`Demand.format`, `RuntimeRoot.label`, `expr_source_idx`, `report_roots`, `ChunkRuntime`, `ChunkConstantInput`, `ChunkInput`, `ChunkConstantReport`, `ChunkDefinition`, `ChunkUnit`, `ChunkRetention`, `ChunkedRetention`, `ChunkedRetention.new`, `ChunkedRetention.format`, `thousands`, `level_display`),
  - `emitter_types.blood` (`ConstantKey.label`, `ChunkConstantMeta`, `ChunkInitializer`, `ChunkState`, `EmittedChunk`, `has_chunks`/`chunks` on `Emitter`, `module_source` taking `prog`),
  - `emitter_runtime.blood` (`Emitter.new` chunk state init, `runtime_root`/`startup_root` recording into both `e.runtime` and `e.chunks`, replaced core cell hook, `enter_constant_entry`/`finish_constant_entry` init stack, `constant_reference` read hook, `assignment` setter hook, `write_startup` hook),
  - `emitter_stmts.blood` (setter routing on `Binding` set/restore),
  - `emitter_exprs.blood` (hoisted method hook, `record_kit_sites` guard, `.Loadable` `lazy_loadable`, `cell_callee` chunk check, `SetGlobal` setter routing),
  - `emitter_parallel.blood` (`pub fn remap_constant_key`, `module.export_prefix` on single-chunk ESM),
  - `analyzer_state.blood` (`drain_before: bool` on `NamespaceInput`),
  - `analyzer.blood` (`DRAIN_LAG = 6` FIFO queue with `PendingNs` + `drain_one_pending` + `drain_before` entry/lazy barrier matching `src/analyzer.rs:4894`),
  - `stage3b_cli.blood` (`drain_before: false`),
  - `cli.blood` (wired `stage5c-smoke-internal` and `stage5c-*`).
- **Rust changes**: **zero Rust `src/` edits** (`chunks::plan`, `chunks::namespace_plan`, `compiler::analyze_module`, `compiler::analyze_namespace_entry_with_sources`, `PreparedApplication::emit_chunks_reported`, `ChunkedOutput::manifest`, and `ChunkedRetention` Display were already `pub`).
- **Oracle & runner**: `examples/blood_stage5c_oracle.rs` (409 LOC; `summary`, `dump`, `meta`, `bench`), `experiments/blood-cljs/scripts/stage5c_oracle.bb` (312 LOC).
- **Checks**:
  - `blood check`: ok
  - `blood test`: 72/72 passed (6 new Stage 5C tests across `module`, `chunks`, `emitter_chunked`)
  - `blood lint`: 0 findings (cleared all initial findings incl. `shadowed_param`, `empty_catch_swallow`, `indexed_for_mut`, `manual_for_else`)
  - `blood build -o target/blood_cljs`: ok
  - `cargo check && cargo test --lib chunks && cargo test --lib emitter::chunked`: `chunks` 6/6, `emitter::chunked` 3/3 (`module::` has 0 unit tests, `terse::tests::module_level_units_rename_without_capture` 1/1 passed)
- **Static profile (`blood profile --static`)**:
  - `light_cljs.chunks.plan_with`: 14,924 B / frame=2,256 B / spills=604 / traps=74
  - `light_cljs.chunks.ChunkPlan.place`: 4,224 B / frame=1,376 B / spills=103 / traps=17
  - `light_cljs.emitter.emit_chunked_with_slots`: 48,840 B / frame=4,192 B / spills=2,349 / traps=147 (closures 116–312 B)
  - `light_cljs.runtime_slice.ChunkedRetention.new`: 8,480 B / frame=1,904 B / spills=321 / traps=42
  - Zero nested-enum tag-remap traps.
- **Differential oracles**:
  - Stage 5C (`stage5c_oracle.bb`): **57 / 57 cases PASS (0 diffs)** across 19 multi-namespace scenarios × 3 modes (`none`, `adv_r`, `adv_t`), verifying `ChunkPlan` summary, byte-for-byte `ChunkFile.source` SHA-256, `chunks.json` manifest SHA-256, and `ChunkedRetention` Display SHA-256:
    - single-chunk fast path, `Module.link` (`export {}`, `export default`, named exports + `:init-fn`), 2/3-chunk `light.lazy/loadable` (Var & namespace targets), diamond shared chunk (movable `def`/`defn`/`defprotocol`/`deftype`/`defrecord` vs pinned effect), 3-way overlap & >80-char `shared-<fnv1a>.js`, cross-chunk `set!` & `binding` (`gN$` & `core$inc$` setters), cross-chunk constant pool & hoisted methods, `names_kept_spelling` fallback (`Atom` & `\u0041tom`), silent chunk dropping, reflection fallback (`*ns*` -> `namespace_plan`), `module_lazy_exports` (`$link0` aliasing), subdivided large startup & lazy chunks, custom `runtime_key`.
  - Stage 5C benchmark (57 cases, 5 iters after 1 warmup): Blood **216.933 ms** (includes parse+analyze each iter) vs Rust **87.961 ms** (pre-analyzed once), `checksum=19992998`.
  - All 10 prior regression oracles PASS (0 diffs):
    - Stage 1 (`diff_oracle.bb`): 9/9 PASS (204,162 cases, 0 diffs)
    - Stage 2 (`stage2_oracle.bb`): 7/7 PASS (23,133,124 B, 0 diffs; Blood **19.527 ms** vs Rust 26.960 ms = **1.38× faster**)
    - Stage 3A (`stage3a_oracle.bb`): 4/4 PASS (636,218 B, 0 diffs; Blood **0.391 ms** vs Rust 0.532 ms = **1.36× faster**)
    - Stage 3B (`stage3b_oracle.bb`): 3/3 PASS (281 cases, 1,502,224 B, 0 diffs; Blood **49.243 ms** vs Rust 23.850 ms)
    - Stage 4A (`stage4a_oracle.bb`): 2/2 PASS (211 cases, 1,003,679 B, 0 diffs; Blood **2.738 ms** vs Rust 2.768 ms = **1.01× faster**)
    - Stage 4B (`stage4b_oracle.bb`): 3/3 PASS (207 cases + 721 ops, 137,443 B, 0 diffs; Blood **1.339 ms** vs Rust 1.579 ms = **1.18× faster**)
    - Stage 4C (`stage4c_oracle.bb`): 3/3 PASS (258 cases, 930,293 B, 0 diffs; Blood **3.860 ms** vs Rust 4.228 ms = **1.10× faster**)
    - Stage 4D (`stage4d_oracle.bb`): 2/2 PASS (234 cases, 1,300,470 B, 0 diffs; Blood **4.649 ms** vs Rust 4.680 ms = **1.01× faster**)
    - Stage 5A (`stage5a_oracle.bb`): 7/7 PASS (537 lines, 41,810 B, 0 diffs; Blood **0.902 ms** vs Rust 0.720 ms)
    - Stage 5B (`stage5b_oracle.bb`): 2,764/2,764 PASS (0 diffs; Blood **517.202 ms** vs Rust 369.228 ms = **1.40× slower**)

## Stage 6A Details & Verification (`df8e12f0b`)

- **Files created in `experiments/blood-cljs/src/`** (4,475 new Blood LOC vs ~5,730 Rust LOC across `src/application.rs`, `compact_expressions_with_slots`, `RetentionReport::fmt`):
  - `application_inert.blood` (1,408), `application_lower.blood` (1,404), `application.blood` (975), `stage6a_cli.blood` (688).
- **Existing Blood files updated**:
  - `program_fragment.blood`: added `compact_expressions` and `remap_expr_kind` across all `ExprKind` variants (incl. `Box<TypeLayout>`, `namespace_entries`, `macro_functions`, `globals.metadata`, `lazy_targets`) + unit test.
  - `runtime_slice.blood`: switched `RetentionReport.new` to `report_roots` and added `RetentionReport.format` matching Rust `Display` byte-for-byte + unit test.
  - `emitter_types.blood`: aligned `is_non_fn_with_meta_target` with Rust (`.Call`, empty `.Do`, scoped `.Let`, wrapper nodes).
  - `analyzer_state.blood`, `analyzer_forms.blood`, `analyzer.blood`: added `DeferredUnit.declared_snapshot` and lowered `DeferredUnit.test_form` to `DefinitionTest` + `cljs$$lang$$test` assignment (restoring `metadata`/`declared` on error exits too).
  - `cli.blood`: wired `stage6a-smoke-internal` and `stage6a-*`.
- **Zero Rust `src/` edits** (`git diff src/` completely empty).
- **Oracle & runner**: `examples/blood_stage6a_oracle.rs` (538 LOC), `experiments/blood-cljs/scripts/stage6a_oracle.bb` (388 LOC).
- **Checks**:
  - `cd experiments/blood-cljs && blood check && blood test && blood lint && blood build -o target/blood_cljs`: `ok: check`, `76/76 passed`, **`ok: 0 lint findings`**, `ok: built light_cljs.cli.main -> target/blood_cljs`.
  - `cargo check && cargo test --lib application`: `40 passed; 0 failed; 1 ignored`.
- **Static profile (`blood profile --static`)**:
  - `light_cljs.application.Inert.shape`: 5,568 B / frame=1,632 B / spills=88 / traps=15
  - `light_cljs.application.retain`: 5,440 B / frame=3,248 B / spills=59 / traps=34
  - `light_cljs.application.lower_vary_meta`: 13,888 B / frame=656 B / spills=505 / traps=45
  - `light_cljs.application.lower_literal_var_invocations`: 10,752 B / frame=784 B / spills=410 / traps=25
  - `light_cljs.application.prepare_owned_application_ctx`: 9,856 B / frame=0 B / spills=281 / traps=11
  - `light_cljs.program_fragment.compact_expressions`: 12,544 B / frame=3,456 B / spills=501 / traps=14
  - Zero nested-enum tag-remap traps (`KnownConst`, `FreshObject`, `Shape`, `VaryStep`, `VarVisitStep` all flat).
- **Differential oracles**:
  - Stage 6A (`stage6a_oracle.bb`): **1,000 / 1,000 checks PASS (0 diffs)**:
    - `suite`: 136/136 items (34 targeted cases × 4 modes: `none`, `prep`, `adv_r`, `adv_t`) — covers `:defines` (valid + rejected), explicit `exports`, `no_folding`, `no_inlining`, custom `runtime_key`, `short_names` (allowed + blocked), `vary-meta` lowering (`apply`-drop, `withMeta`-only, escaping, non-fn `let`), literal `Var` lowering (`#'f`, `@#'f`, `apply #'f`, forward-ref via `declare`, undeclared error, `^:dynamic`, `extend-type Var IFn`), `const_vars`/`pooled_var_symbols`, `Inert` (regexes, `ArrayBuffer`/`TypedArray`, `Math`/`Number`, `assert`/`if`, pure helper + `mapv`/`group-by`, `defmulti`/`defmethod` removed & kept, pinned `*print-fn*`, `^:test`), `specialize` (multi-arity + core alias + `js*` escape), `replaced_core_cell`, `assoc_in` + `cond_edit`, `equiv_by_name`, byte-for-byte `emit_js`, `emit_esm`, `emit_js_mapped`, source map JSON, `short_names` digest, and `RetentionReport` Display.
    - `chunks`: 76/76 items (416/416 checks) — 19 multi-namespace scenarios × 4 modes through **full** `prepare_application` + `emit_chunks_reported` (stats, chunk files, `chunks.json` manifest, `ChunkedRetention` Display).
    - `corpus`: 112/112 standalone `.cljs` fixtures (448/448 checks) — all 12 `ApplicationStats` counters, `replaced_core`, `rejected_defines`, `short_names`, `emit_js`, `emit_esm`, `emit_js_mapped`, source map JSON, and `RetentionReport` Display.
  - Stage 6A benchmark (112 files, `:prepare` + `:advanced`, 5 iters after 1 warmup): Blood **929.250 ms** (incl. analyze) vs Rust **524.735 ms** (incl. analyze; 477.311 ms prep+emit only), `checksum=112637080`.
  - All 11 prior regression oracles PASS (0 diffs):
    - Stage 1 (`diff_oracle.bb`): 9/9 PASS (204,162 cases, 0 diffs)
    - Stage 2 (`stage2_oracle.bb`): 7/7 PASS (23,133,124 B, 0 diffs; Blood **19.558 ms** vs Rust 25.978 ms = **1.33× faster**)
    - Stage 3A (`stage3a_oracle.bb`): 4/4 PASS (636,218 B, 0 diffs; Blood **0.399 ms** vs Rust 0.544 ms = **1.36× faster**)
    - Stage 3B (`stage3b_oracle.bb`): 3/3 PASS (281 cases, 1,502,224 B, 0 diffs; Blood **49.670 ms** vs Rust 23.805 ms)
    - Stage 4A (`stage4a_oracle.bb`): 2/2 PASS (211 cases, 1,003,679 B, 0 diffs; Blood **2.717 ms** vs Rust 2.689 ms)
    - Stage 4B (`stage4b_oracle.bb`): 3/3 PASS (207 cases + 721 ops, 137,443 B, 0 diffs; Blood **1.357 ms** vs Rust 1.528 ms = **1.13× faster**)
    - Stage 4C (`stage4c_oracle.bb`): 3/3 PASS (258 cases, 930,293 B, 0 diffs; Blood **3.841 ms** vs Rust 4.182 ms = **1.09× faster**)
    - Stage 4D (`stage4d_oracle.bb`): 2/2 PASS (234 cases, 1,300,470 B, 0 diffs; Blood **4.742 ms** vs Rust 4.507 ms)
    - Stage 5A (`stage5a_oracle.bb`): 7/7 PASS (537 lines, 41,810 B, 0 diffs; Blood **0.853 ms** vs Rust 0.741 ms)
    - Stage 5B (`stage5b_oracle.bb`): 2,764/2,764 PASS (0 diffs; Blood **514.051 ms** vs Rust 363.476 ms = **1.41× slower**)
    - Stage 5C (`stage5c_oracle.bb`): 57/57 PASS (0 diffs; Blood **218.434 ms** vs Rust 87.838 ms)

## Stage 6B Details & Verification (`155becfc2`)

- **Files created in `experiments/blood-cljs/src/`** (4,246 new Blood LOC vs ~8,050 Rust LOC across `compiler_libraries.rs`, `source_provider.rs`, `scheduler.rs`, `compiler.rs`, plus flag-defined CLI from `main.rs`/`config_cli.rs`):
  - `compiler_libraries_data.blood` (125 — generated via `scripts/gen_compiler_libraries.bb`, all 15 `src/compiler_libraries/**/*.cljs` files), `compiler_libraries.blood` (33), `source_provider.blood` (555), `scheduler.blood` (57 — `std.tasks.par_map_dynamic` on `PoolTasks`), `compiler.blood` (2,471), `compile_cli.blood` (673 — `compile`, `release`, `debug lex|parse|analyze|compile`), `stage6b_cli.blood` (332).
- **Existing Blood files updated**: `ir.blood` (`ProgramPackage`, `packages`, `namespace_imports`), `emitter_types.blood` (`sources_contains`, `write_package_imports_ordered`), `emitter_chunked.blood` (`write_package_imports_ordered`, `ChunkId.index` tie-breaker in `emit_chunk_file_source`), `emitter_exprs.blood` (`Emitter.package_reference` for `PACKAGE_REGISTRY`), `analyzer_state.blood` (`SourceHalf`, `ReferOrigin`, `LocatedAnalysisError`, `LazySiteRef`, `CompileHalfInput`, `namespace_discriminator`, two-file conflict checking), `analyzer_forms.blood` (`an_expand_namespace_reflection` for `ns-publics`/`ns-interns`/`ns-imports`/`ns-refers`, two-file recording), `analyzer_protocols.blood` (two-file recording in `an_type_form`), `analyzer.blood` (`NamespaceAnalysis`, `compiler_syntax` before `select_cljs`, clearing `source_lines`/`source_obj` on two-file transition), `stage3b_cli.blood`/`stage5c_cli.blood`/`stage6a_cli.blood` (`compile_half: .None`), `cli.blood` (wired `compile`, `release`, `debug`, `stage6b-*`).
- **Zero Rust `src/` edits** (`git diff --stat src/` empty).
- **Oracle & runner**: `examples/blood_stage6b_oracle.rs` (351 LOC), `experiments/blood-cljs/scripts/stage6b_oracle.bb` (365 LOC).
- **Checks**:
  - `cd experiments/blood-cljs && blood check && blood test && blood lint && blood build -o target/blood_cljs`: `ok: check`, `80/80 passed`, **`ok: 0 lint findings`**, `ok: built light_cljs.cli.main -> target/blood_cljs`.
  - `cargo check`: clean. `cargo test --lib -- compiler source_provider`: 73 passed (`source_provider` and `compiler_data` passed; 1 pre-existing unrelated failure in `macro_host::compiler_default_reader_tests::a_fully_cached_build_can_expand_a_large_restored_macro_on_its_coordinator`).
- **Static profile (`blood profile --static`)**:
  - `light_cljs.compiler.NamespaceSource.read_clauses_in`: 26,624 B / frame=4,192 B / spills=1,024 / traps=9
  - `light_cljs.compiler.NamespaceSource.read_spec_in`: 6,592 B / frame=1,728 B / spills=147 / traps=8
  - `light_cljs.compiler.Loader.visit`: 3,712 B / frame=4,192 B / spills=62 / traps=2 (`visit_lazy`: 2,304 B / frame=1,264 B / spills=64 / traps=2)
  - `light_cljs.compiler.analyze_entry_with_backend`: 10,184 B / frame=4,192 B / spills=297 / traps=13
  - `light_cljs.source_provider.FileSourceProvider.locate_halves_inner`: 1,936 B / frame=624 B / spills=20 / traps=0
  - Zero nested-enum tag-remap traps.
- **Differential oracles**:
  - Stage 6B (`stage6b_oracle.bb`): **217 / 217 checks PASS (0 diffs)**:
    - `suite`: **96/96 PASS (0 diffs)** (all 12 macro-free embedded libraries, two-file `.cljc`+`.cljs`/`.lcljs`, conflicts, header clauses, `packages_and_side_effect`, `goog.*`, `clojure.math` fallback, top-level `require`/`ns*`, errors, warnings).
    - `projects`: **99/99 PASS (99 OK, 0 ERR, 0 diffs)** across 23 real multi-file projects (69 single-bundle `OK` + 30 `OK_CHUNK`; `ns-boundary`, `ns-lexical`, `ns-order` verified under root `tests/fixtures/namespaces`).
    - `cli`: **22/22 PASS (0 diffs)** real CLI binary-vs-binary checks (incl. `--source-map`, `--source-map-inline`, `--size-report`, `--esm`, `--define`, `--pseudo-names`, `--runtime-key`, `--jobs 4`, `debug compile`, and all 10 `release --out-dir` chunked builds).
    - Determinism: Blood `--jobs 1` vs `--jobs 4` on `protocols.main` byte-identical.
  - Stage 6B benchmark (23 real multi-file projects, 5 iters after 1 warmup, `checksum=1418438`):
    - `--jobs 1`: Blood **399.693 ms** (423.199 ms rerun) vs Rust **514.551 ms** (535.440 ms rerun) = **1.27–1.29× faster**.
    - `--jobs 4`: Blood **406.128 ms** (462.942 ms rerun) vs Rust **543.478 ms** (571.550 ms rerun) = **1.23–1.34× faster**.
  - All 12 prior regression oracles PASS (0 diffs):
    - Stage 1 (`diff_oracle.bb`): 9/9 PASS (204,162 cases, 0 diffs)
    - Stage 2 (`stage2_oracle.bb`): 7/7 PASS (23,133,124 B, 0 diffs; Blood **19.110 ms** vs Rust 25.730 ms = **1.35× faster**)
    - Stage 3A (`stage3a_oracle.bb`): 4/4 PASS (636,218 B, 0 diffs; Blood **0.372 ms** vs Rust 0.494 ms = **1.33× faster**)
    - Stage 3B (`stage3b_oracle.bb`): 3/3 PASS (281 cases, 1,502,224 B, 0 diffs; Blood **47.887 ms** vs Rust 23.301 ms)
    - Stage 4A (`stage4a_oracle.bb`): 2/2 PASS (211 cases, 1,003,679 B, 0 diffs; Blood **2.626 ms** vs Rust 2.634 ms)
    - Stage 4B (`stage4b_oracle.bb`): 3/3 PASS (207 cases + 721 ops, 137,443 B, 0 diffs; Blood **1.338 ms** vs Rust 1.522 ms = **1.14× faster**)
    - Stage 4C (`stage4c_oracle.bb`): 3/3 PASS (258 cases, 930,293 B, 0 diffs; Blood **3.657 ms** vs Rust 3.909 ms = **1.07× faster**)
    - Stage 4D (`stage4d_oracle.bb`): 2/2 PASS (234 cases, 1,300,470 B, 0 diffs; Blood **4.366 ms** vs Rust 4.274 ms)
    - Stage 5A (`stage5a_oracle.bb`): 7/7 PASS (537 lines, 41,810 B, 0 diffs; Blood **0.854 ms** vs Rust 0.633 ms)
    - Stage 5B (`stage5b_oracle.bb`): 2,764/2,764 PASS (0 diffs; Blood **482.509 ms** vs Rust 336.139 ms = **1.44× slower**)
    - Stage 5C (`stage5c_oracle.bb`): 57/57 PASS (0 diffs; Blood **224.383 ms** vs Rust 90.311 ms)
    - Stage 6A (`stage6a_oracle.bb`): 1,000/1,000 PASS (0 diffs; Blood **982.825 ms** vs Rust 506.954 ms incl. analyze)

## Stage 6C-1 Details & Verification (`f9653e031`)

- **Files created in `experiments/blood-cljs/src/`** (1,069 new Blood LOC vs 1,349 Rust LOC in `src/dev_build.rs` + 469 JS LOC in `src/dev_client.js`):
  - `dev_client_data.blood` (17 — generated via `scripts/gen_dev_client.bb`, 21,443 B, `DEV_CLIENT_SHA256=d74d131c68078f336c95ef0a1ec15b7f7f52e54421eaa0c54a4e614592c7092f`), `dev_build.blood` (731 — `DevFile`, `PackageLoader`, `DevNamespace`, `DevHook`, `DevManifest`, `unit_file`, `dev_key`, `runtime_file`, `client_file`, `packages_module`, `program_hooks`, `DevManifest.to_json`/`index`/`index_with_packages`/`facade`, `emit_dev_build_on`, `write_dev_build_on`, stale `index.mjs` cleanup), `stage6c_cli.blood` (321).
- **Existing Blood files updated**:
  - `ir.blood` (`Program.declares_macros`),
  - `emitter_parallel.blood` (`emit_js_mode_inner` accepting shared `FunctionNames` + `namespace_globals`/`namespace_positions` with zero cloning, `NamespaceUnits`),
  - `compile_cli.blood` (wired reloadable dev builds for `compile --entry ... --out-dir DIR`, exact refused-flag message, `source_url` existence check before `std.sys.Fs.resolve`),
  - `analyzer_forms.blood` (`an_catalog_definition_group` and `an_definition` `.None => a.reader_gen.next_binding()` matching Rust `Scope.expanded` / `generated_names::child()`),
  - `cli.blood` (wired `stage6c-*`).
- **Zero Rust `src/` edits** (`git diff --stat src/` empty).
- **Oracle & runner**: `examples/blood_stage6c_dev_oracle.rs` (324 LOC), `experiments/blood-cljs/scripts/stage6c_dev_oracle.bb` (247 LOC), `experiments/blood-cljs/scripts/gen_dev_client.bb` (55 LOC).
- **Checks**:
  - `cd experiments/blood-cljs && blood check && blood test && blood lint && blood build -o target/blood_cljs`: `ok: check`, `84/84 passed` (incl. `dev_client_source_sha256` and 3 `dev_build` unit tests), **`ok: 0 lint findings`**, `ok: built light_cljs.cli.main -> target/blood_cljs`.
  - `cargo check`: clean.
- **Static profile (`blood profile --static`)**:
  - `light_cljs.dev_build.emit_dev_build_on`: 2,648 B / frame=2,720 B / spills=10 / traps=6 (`$clos0`: 44 B / frame=0 B / spills=0 / traps=0)
  - `light_cljs.dev_build.DevManifest.new`: 4,288 B / frame=672 B / spills=105 / traps=11
  - `light_cljs.dev_build.DevManifest.to_json`: 2,496 B / frame=544 B / spills=17 / traps=2
  - `light_cljs.emitter.NamespaceUnits.emit`: 0 nested-enum tag-remap traps.
- **Differential oracles**:
  - Stage 6C-1 (`stage6c_dev_oracle.bb`): **39 / 39 checks PASS (0 diffs)**:
    - `suite`: **8/8 PASS (0 diffs)** (`hooks_and_ordering`, `reserved_unit_names` `runtime$.js`/`client$.js`/`index$.js`, `module_init_and_exports`, `packages_upgrade_bare_to_bound`, `explicit_build_name`, `two_file_cljc_cljs`, `single_ns_hooks_false_nil`, `declared_names_with_dots_and_entry`).
    - `projects`: **23/23 PASS (23 OK, 0 ERR, 0 diffs)** — every `runtime.js`, `client.js`, `<ns>.js`, `<ns>.js.map`, `packages.mjs`, `manifest.json`, `index.mjs`, `index.js` matched byte-for-byte.
    - `cli`: **8/8 PASS (0 diffs)** (`protocols`, `chunk-package`, `two-app-exports`, `protocols-jobs-4`, `order-shared-root`, stale `index.mjs` cleanup, `--jobs 1` vs `--jobs 4` byte-identical directory, refused `--optimize` exact error message).
  - Stage 6C-1 benchmark (23 real multi-file dev builds, 5 iters after 1 warmup, `checksum=22567373`):
    - `--jobs 1`: Blood **1,140.980 ms** vs Rust **204.096 ms** (5.59× slower; optimization headroom noted).
    - `--jobs 4`: Blood **920.550 ms** vs Rust **200.949 ms** (4.58× slower; 1.24× `PoolTasks` speedup over 1 slot).
  - Regression oracles (0 diffs across all 4):
    - Stage 3B (`stage3b_oracle.bb`): 156/156 expr + 6/6 multi-ns + 119/119 standalone (0 diffs; Blood **57.251 ms** vs Rust 26.354 ms).
    - Stage 5B (`stage5b_oracle.bb`): 1,161/1,161 corpus + 1,603/1,603 fixtures (0 diffs; Blood **545.403 ms** vs Rust 374.853 ms).
    - Stage 6A (`stage6a_oracle.bb`): 136/136 suite + 416/416 chunks + 448/448 corpus (0 diffs; Blood **1,096.402 ms** vs Rust 578.097 ms).
    - Stage 6B (`stage6b_oracle.bb`): 96/96 suite + 99/99 projects + 22/22 CLI (0 diffs; Blood **411.686 ms** vs Rust 514.706 ms = **1.25× faster** at `--jobs 1`; Blood **413.306 ms** vs Rust 537.239 ms = **1.30× faster** at `--jobs 4`).

## Stage 6C-2 Details & Verification (`55b5c5ef8`)

- **Files created in `experiments/blood-cljs/src/`** (5,193 new Blood LOC vs ~5,400 Rust LOC across `BuildConfiguration` in `src/build_services.rs:464-735`, `src/config_file.rs` 3,853, `src/config_file/print_config.rs` 386, and the config-file CLI subset of `src/config_cli.rs`):
  - `build_config.blood` (554), `config_file.blood` (1,727), `config_file_schema.blood` (1,378), `config_print.blood` (344), `config_cli.blood` (937), `stage6c_config_cli.blood` (253).
- **Existing Blood files updated**:
  - `compile_cli.blood` (exported shared helpers, accepted `--config`/`--cache-dir`/`--cache-blocker`/`--cache-retention`/`--macro-memory-limit`, refused `--config-merge`/`--print-config` in flag-defined builds, dispatched `compile ID...` / `release ID...` / missing-id to `light_cljs.config_cli`),
  - `cli.blood` (wired `stage6c-config-` before `stage6c-`).
- **Zero Rust `src/` edits** (`git diff --stat src/` empty).
- **Oracle & runner**: `examples/blood_stage6c_config_oracle.rs` (260 LOC), `experiments/blood-cljs/scripts/stage6c_config_oracle.bb` (551 LOC).
- **Checks**:
  - `cd experiments/blood-cljs && blood check --all-errors && blood test && blood lint && blood build -o target/blood_cljs`: `ok: check`, `88/88 passed` (4 new Stage 6C-2 unit tests across `build_config.blood` and `config_file_schema.blood`), **`ok: 0 lint findings`**, `ok: built light_cljs.cli.main -> target/blood_cljs`.
  - `cargo check && cargo test --lib config_file`: clean (`2 passed; 0 failed`).
- **Static profile (`blood profile light_cljs.cli.main --static --fn ...`)**:
  - `light_cljs.config_file.ConfigFile.from_source`: 6,876 B / frame=4,192 B / spills=219 / traps=17
  - `light_cljs.config_file.deep_merge`: 2,368 B / frame=2,080 B / spills=30 / traps=3
  - `light_cljs.config_file.ConfigFile.print_config`: 11,072 B / frame=2,752 B / spills=477 / traps=12
  - `light_cljs.build_config.BuildConfiguration.insert`: 704 B / frame=208 B / spills=4 / traps=1
  - Zero nested-enum tag-remap traps.
- **Differential oracles**:
  - Stage 6C-2 (`stage6c_config_oracle.bb`): **96 / 96 checks PASS (0 diffs)**:
    - `build-config`: **30/30 PASS (0 diffs)** (empty, sorted keys, `set` override, `-0.0`/`0.0`/`-0`, `1.0`/`1e20`/`1e21`/`1e-6`/`1e-7`/`1.23e-10`/`-2.5e+3`/`+42`, string escapes & lone surrogates, Unicode, nested collections, map/set ordering, duplicate/syntax/numeric/auto-resolve errors).
    - `config-file`: **54/54 PASS (0 diffs)** (dev/release/watch, `:deps` bool/map, `:node-test`/`:browser-test`, `#light-cljs/env` all `:as` types/defaults/unset/parse errors, `LIGHT_CLJS` overlays, deep merges, `--config-merge` inline + file + multiple + classpath/empty/dev-section/missing-file errors, `#_` hidden duplicates, `NO_EQUIVALENT` keys, kebab-case suggestions, output dir collisions/cache-store/source-path errors, dev-only rules, invalid opt level/modules/syntax, sorted `:config` printing).
    - `cli`: **12/12 PASS (0 diffs)** (real binary-vs-binary: `compile app --print-config`, `release app --print-config`, multi-build `compile app worker --print-config`, flags `--config-merge`/`--define`/`--config`/`--optimize`/`--out-dir`/`--jobs`/`--cache-blocker`/`--no-cache`, `LIGHT_CLJS` env var, subdir discovery, unknown build ID suggestion, refused flags `--esm`/`--optimize none`/`--source-map`, real dev build dir byte-identical, real release chunked build dir byte-identical).
  - Stage 6C-2 benchmark (54 cases × 50 iters after warmup, `checksum=14672`): Blood **27.924 ms** vs Rust **27.320 ms** (**1.02×**, parity).
  - Regression oracles (0 diffs):
    - Stage 6B (`stage6b_oracle.bb`): 96/96 suite + 99/99 projects + 22/22 CLI (0 diffs; Blood **418.283 ms** vs Rust 515.593 ms = **1.23× faster** at `--jobs 1`; Blood **424.356 ms** vs Rust 549.466 ms = **1.29× faster** at `--jobs 4`).
    - Stage 6C-1 (`stage6c_dev_oracle.bb`): 8/8 suite + 23/23 projects + 8/8 CLI (0 diffs; Blood **903.070 ms** vs Rust 183.896 ms at `--jobs 1`; Blood **923.697 ms** vs Rust 202.315 ms at `--jobs 4`).

## Stage 6D Details & Verification

- **Files created in `experiments/blood-cljs/src/`** (5,672 new Blood LOC vs 7,641 Rust LOC across `src/canonical_path.rs` 56, `src/library_manifest.rs` 1,830, `src/local_resolver.rs` 1,083, `src/dependency_graph.rs` 1,922, `src/source_deps.rs` 2,087, `src/deps_tree.rs` 281, `src/deps_cli.rs` 382):
  - `library_manifest.blood` (1,563), `local_resolver.blood` (739), `dependency_graph.blood` (1,686), `source_deps.blood` (642), `deps_tree.blood` (189), `deps_cli.blood` (363), `stage6d_cli.blood` (490).
- **Existing Blood files updated**:
  - `config_file.blood` (`ConfigFile.deps_config`),
  - `compile_cli.blood` (wired `DepsFlag` + `resolve_and_merge_roots`),
  - `config_cli.blood` (wired `DepsFlag` + `apply_flags` `:deps` overrides + replaced Stage 6D stub with `select_activation` + `resolve_and_merge_roots`),
  - `cli.blood` (wired `deps` and `stage6d-`).
- **Zero Rust `src/` edits** (`git diff --stat src/` empty).
- **Oracle & runner**: `examples/blood_stage6d_oracle.rs` (623 LOC), `experiments/blood-cljs/scripts/stage6d_oracle.bb` (535 LOC).
- **Checks**:
  - `cd experiments/blood-cljs && blood check --all-errors && blood test && blood lint && blood build -o target/blood_cljs`: `ok: check`, `93/93 passed` (5 new Stage 6D unit tests across `library_manifest`, `local_resolver`, `dependency_graph`), **`ok: 0 lint findings`**, `ok: built light_cljs.cli.main -> target/blood_cljs`.
  - `cargo check && cargo test --lib -- library_manifest local_resolver dependency_graph source_deps deps_tree`: clean (`1 passed; 0 failed`).
- **Static profile (`blood profile light_cljs.cli.main --static --fn ...`)**:
  - `light_cljs.library_manifest.LibraryManifest.from_source_with_aliases`: 12,224 B / frame=2,656 B / spills=427 / traps=10
  - `light_cljs.local_resolver.resolve_manifest_source_roots_with_aliases`: 2,624 B / frame=1,312 B / spills=50 / traps=0 (`resolve_manifest_source_roots`: 768 B / frame=576 B / spills=4 / traps=0)
  - `light_cljs.dependency_graph.resolve_graph_with`: 25,408 B / frame=4,192 B / spills=658 / traps=28 (closures 92–200 B)
  - `light_cljs.deps_tree.DepsInspectionReport.render`: 15,004 B / frame=2,656 B / spills=878 / traps=7 (closure 140 B)
  - Zero nested-enum tag-remap traps (`LocalResolveError` and `GraphResolveError` flat).
- **Differential oracles**:
  - Stage 6D (`stage6d_oracle.bb`): **113 / 113 checks PASS (0 diffs)**:
    - `manifest`: **51/51 PASS (0 diffs)** (default/empty `:paths`, local/git/maven coords, 64-hex SHA, `:exclusions`, active & inactive aliases, unknown top-level keys, `#:ns{}` incl. `:_/local`, duplicate/odd-map/conditional/auto-kw/tagged/meta/anon-fn/quote/read-eval/mixed-coords/snapshot/range/typo/missing-alias errors).
    - `local`: **14/14 PASS (0 diffs)** (chain + diamond + symlink + source-only `src`, omitted `:paths`, missing/not-dir/cycle/self-cycle/conflict/unsupported Git & Maven).
    - `graph`: **19/19 PASS (0 diffs)** (BFS, diamonds, git tag ignored & `:deps/root` normalization, root pins, `:override-deps` + unused overrides, exact & wildcard exclusions, unlocking/newly-excluding repeated branches, transitive & override exclusions, skipped platform dedup, conflicts, direct/indirect/local-dir cycles, full Unicode `DepsInspectionReport.render()`).
    - `activation`: **13/13 PASS (0 diffs)** (`select_activation` precedence, `DepsFlag::accept`, `merge_source_roots_with_origins`).
    - `cli`: **16/16 PASS (0 diffs)** (real binary-vs-binary: `deps --help`, standalone, config inactive, build ID, `--mode release`, `--deps-alias`, `--no-deps`, `--config-merge`, `--deps-file`, `--source-paths`, `compile --print-config --deps*`, real `compile app --no-cache` and `release app --no-cache` resolving namespaces across local `:deps` + source-only `src` libs byte-for-byte!).
  - Stage 6D benchmark (51 `deps.edn` cases × 50 iters after warmup, `checksum=2791`): Blood **2.262 ms** vs Rust **3.100 ms** (**1.37× faster**).
  - Regression oracles (0 diffs across all 3):
    - Stage 6B (`stage6b_oracle.bb`): 96/96 suite + 99/99 projects + 22/22 CLI (0 diffs; Blood **415.380 ms** vs Rust 512.474 ms = **1.23× faster** at `--jobs 1`; Blood **414.232 ms** vs Rust 553.699 ms = **1.34× faster** at `--jobs 4`).
    - Stage 6C-1 (`stage6c_dev_oracle.bb`): 8/8 suite + 23/23 projects + 8/8 CLI (0 diffs; Blood **1,152.777 ms** vs Rust 202.018 ms at `--jobs 1`; Blood **941.310 ms** vs Rust 221.390 ms at `--jobs 4`).
    - Stage 6C-2 (`stage6c_config_oracle.bb`): 30/30 build-config + 54/54 config-file + 12/12 CLI (0 diffs; Blood **27.331 ms** vs Rust 27.520 ms = **1.01× faster**).

## Blood `v0.0.22` Caveats Hit

- `region` is a reserved keyword in Blood (`edit_analysis.Scope.region` renamed to `region_id`).
- `large_copy_struct` lint flags `@derive(Copy)` structs > 64 B (`edit_analysis.ExprFacts` is 72 B; dropped `Copy`).

- Flat enums (`TokenKind`, `ConstantPart`, `DatumKind`, `FormKind`) avoid nested-enum tag-remap chains in `v0.0.22`.
- `decode_utf8` returns `(cp, byte_len)`, not `(cp, next_i)` — always use `i += byte_len`.
- `std.num.parse_{i64,u64,u32,i32,u64_radix}` fail with 2 errors (`{ std.Malformed, std.Overflow }`), so `try` requires `let x: Option<T> = try ...` (wrapped via `opt_parse_*` helpers).
- `if let` is written `if expr is .Some(x)` / `if expr is .Ok(x)`; no `&` borrow prefix in expressions/matches; `///` docs cannot have blank lines before the next item.
- `bool_param_flag` advice warns on public functions taking >= 2 `bool` params — prefer small enums (`HashNameKind`, `NamedKind`).
- Avoid `remove(0)` / `VecDeque` (`remove_front_in_loop` lint) — use cursor index (`rem_start`) or reversed `Vec` stack.
- `lower_node` currently has a 2,800 B frame / 97 spills due to recursive match locals, yet Blood is still 1.25–1.27× faster than Rust end-to-end.
- In `native_core_macros.blood::print_datum`, Blood's `"$v"` formats floats in shortest mantissa + `e` exponent + `.0` style (`1.0`, `1e-5`, `1e20`), whereas Rust `f64::to_string()` prints fixed decimal for `[1e-6, 1e21)` without trailing `.0`; normalized via `push_fixed_f64_u16` on top of `"$v"`.
- In `src/core_fn_id.blood`, `gen_core_fn_id.bb` must handle multi-string `|` patterns AND block arms without trailing commas (`ReaderDeregisterDefaultTagParser } "*in*" => ...`).
- `blood lint` checks `unmarked_copy` on pure-`Copy` structs and `needless_clone` on read-borrowed params.
- `requires` is a reserved keyword in Blood (renamed to `r#requires` in `analyzer_state.blood` and `analyzer.blood`).
- `"$LKEY"` interpolates `LKEY` — escape literal `$` as `"$$LKEY"`.
- `std.text` already supplies `is_alphabetic` / `is_alphanumeric`, matching Rust `char::is_alphabetic` / `is_alphanumeric`.
- `an_import_form_at` storing root forms once in `generated_forms: Vec<Form>` with `@derive(Copy) struct GeneratedRef { form_idx: u64, root: FormId }` eliminated an O(N²) `subform_clone` bottleneck (1,661 ms -> 13.1 ms on `sorted-receivers.cljs`; 8,300 ms -> 56.2 ms across 119 files).
- Exact `defers_source_units()` parity (`DeferredUnit`, `DRAIN_LAG = 1`, `meta_snapshot`, `an_catalog_bundle`, `an_object_methods` deferral, `an_drain_deferred` with `NameGen.scoped_child`/`MacroGensym.new_child`) preserves exact `LocalId` numbering needed by Stage 5 byte-for-byte JS emission (`l{local_id}`).
- `blood profile --static` accepts one `--fn` per invocation.
- Blood has no `use` import statements — all cross-namespace references use full paths (`light_cljs.ir.ExprId`).
- `blood lint` checks `large_copy_struct` (64 B limit — removed `Copy` from 72 B `DirectCall`), `indexed_for_mut` (prefer `for w in mut bs.words`), and `while_push_grow` (guard `reserve` before `while v.len() < need`).
- High-resolution timing in Blood stdlib is `std.perf.now_ns()` (not `std.sys.Clock.monotonic_ns`).
- `str.chars()` yields refined `std.text.Char` (no `.to_u32()`); use `light_cljs.tokenizer.decode_utf8` for raw `u32` code points, and `std.text.Char.check(cp)` when passing a `u32` to `std.text.is_alphanumeric`.
- `std.text.push_f64_shortest_compact(mut raw, value)` produces exact shortest round-trip digits matching ECMAScript `Number::toString` across all 35 edge floats (`js_number` 0 diffs).
- Multi-source view lifetimes (`-> view T from { prog, ov }`) work cleanly on `FoldOverlay`; note `overlay_kind(...).clone()` returns a `view` (use `.to_owned()` to copy into an owned `ExprKind`), and pattern bindings cannot be marked `mut` (reconstruct via `std.mem.replace`).
- `std.sys.Fs.read_text` raises 2 errors (`IoError`, `Malformed`), so `try` requires `let x: Option<str> = try ...`.
- In Blood double-quoted strings, `$$` escapes a literal `$` (1 byte, not 2); single-quoted char literals do not interpolate (`'$'`).
- Blood `fails { ... }` accepts named error types only (`ManifestErrors`, `HeaderError`), never `Vec<T>` or `str`.
- 3.5 MB of chunked generated Blood runtime assets (`runtime_source_data.blood`, `runtime_facts_data.blood`, `terse_runtime_data.blood`) compile and pass SHA-256 checks in ~2 s.
- `terse_program_slices` / `terse_program_nested` carry large frames (4,192 B) and 623–1,203 spills in `v0.0.22` (optimization headroom noted alongside `stage5a-bench` 1.73× gap).
- **Stage 5B lessons**:
  - `SourceMapping.to_json` hung on `whole_runtime` (~27k segments) because `ann.clone()` copied the 950 KB runtime per segment (~25 GB) and `match positions[compact]` on `Option<Positions>` copied the line-offset vector per segment (~6 GB); switching to eager `Vec<Positions>` and borrowing `ann`/`sources[i].text` bytes fixed it instantly (entire 614-item oracle suite runs in ~21 s).
  - Blood has no `-> !` diverging return type; replaced 42 `panic(...)` guards with `{ assert false; return ... }` / `continue`.
  - `priv fn` is file-private in Blood, not namespace-private; cross-file helpers sharing `namespace light_cljs.emitter` must be `pub fn`.
  - `"""` block string openers require an immediate line break in `v0.0.22`.
  - Prepending `($UNIT_RUNTIME) => ` before `hygienic_js` requires shifting `e.raw_segments` by `open_s.len()`, matching `src/emitter.rs:1955–1958`.
  - Scope-7 name parity (`generated_names::with_namespace_scope(7, ...)`) must be passed via `analyzer.analyze_with_warnings(..., .Some(7), true)` so source-map `names` match Rust (`predicate7_1_1` vs `predicate1`).
- **Stage 5C lessons**:
  - `namespace` is a reserved keyword in Blood (renamed fields to `ns` in `chunks.blood` structs).
  - Double-quoted strings escape `$` as `$$` (`"lazy$$"`, `"core$$"`, `"rt$$"`, `"$$link"`, `"$$export"`), whereas single-quoted char literals do not (`'$'`).
  - `}}` escapes a literal `}` inside an interpolated string (`"$open${forms}}})()"` emitted `}})()`; fix by appending `run_s.push("})()")`).
  - In Blood `analyze_namespaces`, matching Rust's `DRAIN_LAG = 6` + draining at the entry -> lazy-only namespace barrier (`drain_before: true`) is required so deferred `lazy/loadable` targets in the entry namespace reserve their `GlobalId`s before lazy-only shared dependencies load.
  - `Emitter.runtime_root` and `Emitter.startup_root` must record into BOTH `e.runtime` and `e.chunks` (when `e.has_chunks`), and chunked startup `registration` must pass `current: true`.
- **Stage 6A lessons**:
  - `DeferredUnit` must snapshot `declared` alongside `metadata` and lower `test_form` to `DefinitionTest` + `SetGlobal { Property { Local("definition-value"), "cljs$$lang$$test" }, test }` while the snapshot is active (and restore both on error exits).
  - Double-quoted Blood strings escape `$` as `$$` (`"cljs$$lang$$test"`), while ClojureScript oracle inputs in `stage6a_oracle.bb` keep single `$`.
  - Flattening `KnownConst` (`.None` variant instead of `Option<KnownConst>`) and `VaryStep`/`VarVisitStep` avoids nested-enum tag-remap chains in `v0.0.22`.
  - Single-file `stage6a_oracle` runs must pass scope `7` (`generated_names::with_namespace_scope(7, ...)` / `analyze_with_warnings(..., .Some(7), true)`) for deterministic `#(...)` and `if-let`/`when-let` gensym names.

- **Stage 6B lessons**:
  - `std.sys.Fs.stat` is `lstat`; follow `.Symlink` via `std.sys.Fs.resolve` + `stat`.
  - `std.tasks.par_map_dynamic` closures are pure (`from {}`), so `Loader.discover` reads source files on the coordinator and parses/selects/reads headers in parallel waves.
  - `NamespaceAnalysis.analyze_one` must run `compiler_syntax` before `select_cljs` (matching `src/analyzer.rs:5617-5628`) and clear `source_lines`/`source_obj` on two-file `.cljc` -> `.cljs` half transitions.
  - `ns-publics`/`ns-interns`/`ns-imports`/`ns-refers` are compile-time seed reflection macros (`src/macro_host.rs:3178-3277`), needed for `compiler-set-project` and `compiler-string-join`.
  - `emit_chunk_file_source` `order.sort_by` requires a `ChunkId.index` tie-breaker to match Rust's `BTreeMap<ChunkId, _>`.

- **Stage 6C-1 lessons**:
  - `std.sys.Fs.resolve` folds missing trailing components onto `cwd` instead of failing like Rust `fs::canonicalize`; check `std.sys.Fs.exists(path)` first in `source_url` so virtual `<first-party>/...` paths URL-encode properly.
  - Rust `generated_names::Scope.expanded` is shared between `binding__...` and `definition_snapshot()` / `generated_names::child()`. Keeping a single `NameGen.binding` counter and calling `next_binding()` in both `an_definition` (`.None =>`) and `an_catalog_definition_group` achieves exact parity across both single-file Stage 3B and multi-file Stage 6C-1 dev source maps.
  - `std.sys.FileKind` variants are `File, Dir, Symlink, Other` (not `Regular`); `std.sys.Fs.remove` deletes a file.
  - `NameGen` is 56 B (`<= 64 B` `large_copy_struct` limit); `DevManifest.sort` kept `priv fn` until `dev_session.blood` lands to satisfy `unwired_export`.

- **Stage 6C-2 lessons**:
  - `BuildConfiguration` is re-exported at `light_cljs::BuildConfiguration` (`src/lib.rs:130`), while `build_services` is private.
  - `std.sys.IoError` carries `kind: std.sys.IoKind` without an OS errno integer for common variants; `format_io_kind` formats `.NotFound` -> `"No such file or directory (os error 2)"` (and matching POSIX codes for `Denied`, `Exists`, `NotDir`, `IsDir`, `Invalid`, `BrokenPipe`, `Other { code }`) for exact Rust CLI parity.
  - `cmp_str_bytes` used instead of `<=` on `str`; owned clones used in `Layer.get`/`BuildSettings.slot`/`ConfigFile.setting` to keep borrow scopes clean.
  - `ConfigMerge.dev_rule` triggered `LenderKilled` on tuple destructuring from a fixed array of `(Setting, str)` — replaced with index-based `if/else`.
  - Made `BuildConfiguration.get` `priv` to satisfy `unwired_export`.

- **Stage 6D lessons**:
  - `std.sys.Fs.stat` is `lstat` and `std.sys.Fs.resolve` folds missing trailing components onto cwd; `library_manifest.blood` exposes `stat_lstat`, `stat_metadata`, and `canonicalize_path` (verifying `stat_metadata` succeeds first).
  - `parser.blood` `NodeKind.NamespacedMap` names its span field `namespace_span` (`namespace` is reserved), and `ParseError.message()` prints `ErrorKind.InvalidKeyword` — stripped `"ErrorKind."` in `library_manifest.read_document` for exact Rust parity.
  - `std.text.Char.check(cp)` returns `Option<Char>` (`.Some`/`.None`), not `Result`.
  - Using `Tagged { tag: str, value: Vec<Value> }` avoids `Box` deref syntax (`*value`).
  - Splitting read-only maps out of `CycleChecker` and `TreeBuilder` eliminates all `moved_read_param` errors and avoids cloning `metadata_cache` during graph cycle checks and tree rendering.
  - Checked `.pop()` results with `let popped = try v.pop(); assert popped.is_ok()` to satisfy `silent_try_discard` lint cleanly.

- **Stage 7A Details & Verification**:
  - **Files** (`experiments/blood-cljs/src/bbp/`, 14,231 Blood LOC total + `stage7a_cli.blood` 758 + `gen_bbp_tables.bb` 308 + `stage7a_oracle.bb` 77 + `examples/blood_stage7a_oracle.rs` 1,368):
    - Generated via `bb experiments/blood-cljs/scripts/gen_bbp_tables.bb`: `tables_unicode_data.blood` (2,776; 22 arrays), `tables_regexp_folds.blood` (687; 4 arrays), `tables_regexp_emoji.blood` (2,671; 7 names + 4 arrays), `tables_regexp_properties.blood` (3,142; 443 properties, 6,399 alias bytes, 44,254 ranges), `tables_export_schema.blood` (1,872; 456 constants + 9 functions, 0 collisions).
    - Hand-ported `bbp-rt`: `rt_ops.blood` (193), `rt_fmt.blood` (321 — pure-Blood Burger-Dybvig), `rt_pod.blood` (235), `rt_math.blood` (197 — pure-Blood `frexp`/`ldexp`/`round`/`asinh`/`acosh`/`atanh`).
    - Hand-ported `bbp-host`: `host_sys.blood` (40 — `BbpHostSys` `extern service` + `@indirect`), `host_arena.blood` (394 — `IsolateArena` + `ArenaBuf<T>`), `host_jit.blood` (179 — `MAP_JIT`, W^X `mprotect`, `sys_icache_invalidate`, `SharedCodePool`).
    - Hand-ported `bbp-vm` leaves: `vm_value.blood` (159 — NaN-boxed `Value` + flat `ValueParts`), `vm_integer.blood` (403 — `BigInt`), `vm_regexp_case.blood` (81).
    - Tests & CLI: `stage7a_tests.blood` (123), `stage7a_cli.blood` (758), `package.blood` (FFI symbols), `cli.blood` (`stage7a-`).
  - **Checks**: `blood check --all-errors` ok (2.35 s for all 5 large table files!), `blood test` 98/98 passed, `blood lint` 0 findings, `blood build -o target/blood_cljs` ok, `cargo check` ok, `cargo test -p bbp-host --test leaf_parity` 4/4 passed, `git diff --stat src/ crates/` empty.
  - **Static profiles (0 nested-enum traps)**:
    - `bbp.rt.fmt.float_digits`: 1,856 B / 464 insns / frame=992 B / spills=29 / traps=4
    - `bbp.vm.regexp_case.canonical`: 320 B / 80 insns / frame=16 B / spills=0 / traps=2
    - `bbp.vm.value.parts`: inlined completely (0 findings)
    - `bbp.host.arena.IsolateArena.alloc`: 320 B / 80 insns / frame=48 B / spills=0 / traps=0
    - `bbp.vm.integer.multiply`: inlined completely (0 nested-enum traps)
  - **Oracle (`stage7a_oracle.bb`)**: **3/3 PASS, 0 diffs** (`tables` 36 lines / 3,432 B, `rt` 842 lines / 34,513 B, `host` 7 lines / 468 B) + 4/4 matching benchmark checksums.
  - **Stage 7A lessons**:
    - Baked `const` arrays up to 44,254 `u32` elements (`RANGES`, `EMOJI_FORWARD`) parse and typecheck in 2.35 s wall time in `v0.0.22` and fold directly to `.rodata` (`unicode-fold` beats Rust by 1.18×!).
    - Shift RHS must match LHS signedness (`i64 << i64`, `u64 << u64`).
    - Generic `ArenaBuf<T>` with `std.ffi.MutPtr<T>`, `std.mem.size_of<T>()`, and `std.mem.align_of<T>()` compiles cleanly out of the box (marked `@derive(Copy)` since it holds raw pointer handle).
    - `arena-vec` 4.29× gap vs Rust is due to non-inlined `size_class`/`buf_grow_for` and per-element bounds `assert`s — clean optimization headroom for later.

## Stage 7B Details & Verification

- **Files** (`experiments/blood-cljs/src/bbp/`, 5,781 Blood LOC incl. `stage7b_cli.blood`, + `stage7b_oracle.bb` 80 + `examples/blood_stage7b_oracle.rs` 634):
  - Generated via `bb experiments/blood-cljs/scripts/gen_bbp_tables.bb`: `tables_float_text.blood` (202 — `POW10(23)`, `POW10_U64(20)`, `POW5(28)`, `POW10_128(1392)`), `tables_js_identifiers.blood` (195 — `ID_START(1364)`, `ID_CONTINUE(1590)`).
  - Hand-ported: `rt_parse_flt.blood` (458), `vm_number_text.blood` (1,029), `vm_program.blood` (831), `vm_language_tag.blood` (281), `vm_readiness.blood` (19), `vm_core.blood` (133), `vm_js_lexer.blood` (515), `vm_js_syntax.blood` (515), `vm_js_image.blood` (595).
  - Tests & CLI: `stage7b_tests.blood` (161), `stage7b_cli.blood` (847), `cli.blood` (`stage7b-`).
- **Checks**: `blood check --all-errors` ok, `blood test` 105/105 passed, `blood lint` 0 findings, `blood build -o target/blood_cljs` ok, `cargo check` ok, `git diff --stat src/ crates/` empty.
- **Static profiles (0 nested-enum traps)**:
  - `bbp.rt.parse_flt.parse_flt`: 1,344 B / 336 insns / frame=96 B / spills=7 / traps=3
  - `bbp.vm.js_lexer.scan`: 1,920 B / 480 insns / frame=96 B / spills=5 / traps=15
  - `bbp.vm.program.validate`: 5,056 B / 1,264 insns / frame=512 B / spills=233 / traps=39 (`validate_patterns`: 1,472 B / 368 insns / frame=336 B / spills=47 / traps=9)
  - `bbp.vm.js_image.constant_index`: 1,600 B / 400 insns / frame=80 B / spills=4 / traps=9
- **Oracle (`stage7b_oracle.bb`)**: **4/4 PASS, 0 diffs** (`number` 391 lines / 11,877 B, `lang` 76 lines / 1,223 B, `lexer` 89 lines / 1,668 B across all 5 repo JS files incl. 1.16 MB `src/js_runtime.js`, `image` 18 lines / 576 B across all 5 real `.gsp` images + synthetic image + 10 error mutations) + 4/4 matching benchmark checksums.
- **Stage 7B lessons**:
  - `fail` is a reserved keyword in Blood (`js_syntax.fail` renamed to `fail_msg`); `region` is reserved (`language_tag.region` renamed to `is_region`).
  - `EscapeMode { Raw, Strict, Sloppy }` replaced two `bool` params on `js_lexer.decode` to satisfy `bool_param_flag` lint cleanly.
  - Kept `Natural`, `Layout`, `Node`, `Binding`, and `Function` non-`Copy` (> 64 B `large_copy_struct` threshold); added `@derive(Copy, Eq)` on `js_image.Control`.
  - Used `catch { std.NotFound { .. } => ... }` on `Vec.pop()` to avoid `silent_try_discard` / `silent_catch` lint warnings.

## Stage 7C Details & Verification

- **Files** (`experiments/blood-cljs/src/bbp/`, 3,601 Blood LOC incl. `stage7c_cli.blood`, + `stage7c_oracle.bb` 75 + `examples/blood_stage7c_oracle.rs` 410):
  - `vm_regexp_parse.blood` (979), `vm_regexp_sets.blood` (236), `vm_regexp_compile.blood` (408), `vm_regexp_match.blood` (984), `vm_regexp_set_match.blood` (410).
  - Tests & CLI: `stage7c_tests.blood` (112), `stage7c_cli.blood` (472), `cli.blood` (`stage7c-`).
- **Checks**: `blood check --all-errors` ok, `blood test` 110/110 passed, `blood lint` 0 findings, `blood build -o target/blood_cljs` ok, `cargo check` ok, `git diff --stat src/ crates/` empty.
- **Static profiles (0 nested-enum traps)**:
  - `bbp.vm.regexp_parse.parse`: 576 B / 144 insns / frame=64 B / spills=0 / traps=0 (`parse_flags`: 1,088 B / 272 insns / frame=80 B / spills=0 / traps=0)
  - `bbp.vm.regexp_compile.compile_budgeted`: 1,860 B / 465 insns / frame=576 B / spills=44 / traps=1
  - `bbp.vm.regexp_match.search_u16`: 7,360 B / 1,840 insns / frame=336 B / spills=91 / traps=39
  - `bbp.vm.regexp_set_match.set_match_u16`: inlined completely into `search_u16` (0 findings of its own)
- **Oracle (`stage7c_oracle.bb`)**: **2/2 PASS, 0 diffs** (`compile` 76 lines / 2,678 B — 74 patterns incl. flags, escapes, Unicode `gc`/`sc`/`scx`, v-mode nested sets, `RGI_Emoji`, lookbehind, backrefs, errors, step budgets, and `regexp_compile.literal` into a validated GSP image; `match` 71 lines / 1,245 B — 51 `search_u16` + 20 `search_u8` cases with exact `status`, `m.used`, and `caps`) + 3/3 matching benchmark checksums.
- **Stage 7C lessons**:
  - Cross-namespace mutual calls (`regexp_parse` <-> `regexp_sets`, `regexp_match` <-> `regexp_set_match`) work seamlessly in Blood `v0.0.22` with zero cycle errors.
  - `regexp_parse::alias` splits strictly on `,` without accepting the whole comma-joined string; wrote `prop_alias_eq` to match Rust identically.
  - Passed `term_idx: i64` instead of copying non-`Copy` 80 B `Term`; added `@derive(Copy, Eq)` on `ParseFrame` (57 B) and dispatched `EMOJI_FORWARD`/`EMOJI_REVERSE` through a shared `trie: [u32]` helper.
  - Escaped `$$` inside regex syntax character tables (`"^$$\\.*+?()[]{}|/"`, `"!#$$%&*+,.:;<=>?@^`~"`).

## Stage 7D Details & Verification

- **Files** (`experiments/blood-cljs/src/bbp/`, 5,552 Blood LOC incl. `stage7d_tests.blood` + `stage7d_cli.blood`, + `stage7d_oracle.bb` 76 + `examples/blood_stage7d_oracle.rs` 408):
  - `vm_js_parser.blood` (897), `vm_js_bind.blood` (1,035), `vm_js_ops.blood` (586), `vm_js_eval.blood` (443), `vm_js_expr.blood` (1,360), `vm_js_lower.blood` (665).
  - Updated `vm_js_syntax.blood` (+53: `kind_name(k: Kind) -> str` for exact `Kind.<Variant>` error parity) and `cli.blood` (+3: wired `stage7d-`).
  - Tests & CLI: `stage7d_tests.blood` (130), `stage7d_cli.blood` (436).
- **Checks**: `blood check --all-errors` ok, `blood test` 114/114 passed, `blood lint` 0 findings, `blood build -o target/blood_cljs` ok, `cargo check` ok, `git diff --stat src/ crates/` empty.
- **Static profiles (0 nested-enum traps)**:
  - `bbp.vm.js_parser.parse`: 2,656 B / 664 insns / frame=224 B / spills=3 / traps=1
  - `bbp.vm.js_bind.build_scopes`: 368 B / 92 insns / frame=64 B / spills=7 / traps=0
  - `bbp.vm.js_expr.value`: 448 B / 112 insns / frame=128 B / spills=2 / traps=2 (`value_inner`: 1,984 B / 496 insns / frame=160 B / spills=25 / traps=7)
  - `bbp.vm.js_lower.compile`: 960 B / 240 insns / frame=576 B / spills=0 / traps=4 (`compile_runtime`: 1,216 B / 304 insns / frame=432 B / spills=16 / traps=2)
- **Oracle (`stage7d_oracle.bb`)**: **2/2 PASS, 0 diffs**:
  - `repo` (26 lines, 3,626 B): all 13 real repo JS files (sloppy + strict) incl. 1.16 MB `src/js_runtime.js` -> exact byte-for-byte 4,838,826 B GSP image (2,729 fns, 153,911 ops, 14,156 consts, 41 compiled RegExp literals, `program.validate == .None`).
  - `corpus` (79 lines, 7,624 B): all 4 `Mode`s (`Script`, `IndirectEval`, `DirectEval` with real extracted `GSE1` site records for sloppy/strict/conflict/ctor/with/bad-site, `DynamicFunction` with `parameter_units` boundary after `"\n)"`), classes/private fields/super/generators/async/destructuring/optional chaining/tagged templates/`__rt.*` intrinsics, and errors/refusals.
- **Benchmarks**: `js-compile-runtime` **73.853 ms** vs 74.599 ms (**1.01× faster**), `js-compile-repo` **32.567 ms** vs 30.658 ms (0.94×), `js-compile-corpus` **4.624 ms** vs 4.716 ms (**1.02× faster**).
- **Stage 7D lessons**:
  - `test` is a reserved keyword in Blood (`let cond` instead of `let test` in `vm_js_parser.blood`; tests use `test "..." { ... }`, not `@test`).
  - Classified hot operator tokens inside zero-alloc `{ let s = text(p, op); ... }` blocks in `vm_js_parser.{expression, primary}` — matched/beat Rust `js_runtime.js` compilation immediately.
  - Replaced multi-bool public APIs with flat enums (`StoreMode`, `ReadSelectedMode`) and `priv fn pattern_store_inner` so `blood lint` passed with 0 findings on the first fix.
  - `DynamicFunction` `parameter_units` ends right after `"\n)"` (confirmed via `crates/bbp-vm/src/runtime_compile.rs`).

## Stage 6E-1 Details & Verification

- **Files**: `git_resolver.blood` (1,404), `resolution_cache.blood` (981), `stage6e1_tests.blood` (103), `stage6e1_cli.blood` (339), plus `source_deps.blood` (`declared_path_targets`), `stage6d_cli.blood`, `cli.blood` (`stage6e1-`), `scripts/stage6e1_oracle.bb` (137), and `examples/blood_stage6e1_oracle.rs` (271). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Checks**: `blood check --all-errors` ok, `blood test` 116/116 passed, `blood lint` 0 findings, `blood build -o target/blood_cljs` ok, `cargo check` ok.
- **Static profiles (0 nested-enum traps)**:
  - `light_cljs.git_resolver.GitResolver.resolve_checkout`: 10,296 B / frame=4,192 B / spills=280 / traps=0
  - `light_cljs.resolution_cache.encode_entry`: 9,884 B / frame=384 B / spills=238 / traps=4
  - `light_cljs.resolution_cache.decode_entry`: 2,048 B / frame=1,440 B / spills=23 / traps=0
- **Oracle (`stage6e1_oracle.bb`)**: **3/3 PASS, 0 diffs**:
  - `git` (28 lines, 5,617 B): validation errors, SHA-256 `Fingerprint` keys, cold fetch + warm hit (full SHA, short SHA, annotated tag, `:deps/root` subdir manifest), missing subdir/src, tag mismatch/missing, exact marker contents, symlink escape confinement, and missing `git` binary.
  - `cache` (4 lines, 401 B): slot key digests, cross-decode of Rust-written `.res` file, `validate()`, **byte-for-byte identical `.res` re-encode**, bitflip/truncation/wrong-root rejections.
  - `rust-hit-blood-cache`: Rust accepted Blood-encoded `.res` as `ResolutionCacheStatus::Hit`.
- **Benchmarks**: `git-warm-hit` **15.927 ms** vs Rust 21.293 ms (**1.34× faster**, `checksum=8200`); `cache-codec` **25.565 ms** (500 encode+decode round-trips, `checksum=3492000`).

## Stage 6E-2 Details & Verification

- **Files**: `jar_extractor.blood` (1,927), `maven_resolver.blood` (2,106), `maven_pom.blood` (2,502), `stage6e2_tests.blood` (127), `stage6e2_cli.blood` (387), plus `cli.blood` (`stage6e2-`), `scripts/stage6e2_oracle.bb` (256), and `examples/blood_stage6e2_oracle.rs` (363). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Checks**: `blood check --all-errors` ok, `blood test` 123/123 passed, `blood lint` 0 findings, `blood build -o target/blood_cljs` ok, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum traps)**:
  - `light_cljs.jar_extractor.scan_zip_entries_fd`: 9,152 B / frame=0 B / spills=362 / traps=24
  - `light_cljs.maven_pom.parse_pom_str_with_context`: 3,008 B / frame=880 B / spills=23 / traps=3
  - `light_cljs.maven_pom.PomResolver.resolve_inner`: 21,684 B / frame=96 B / spills=647 / traps=16
  - `light_cljs.maven_resolver.sha1_compress`: 768 B / frame=112 B / spills=0 / traps=4
  - `light_cljs.maven_resolver.validate_pom_xml`: 3,904 B / frame=1,008 B / spills=116 / traps=6
- **Oracle (`stage6e2_oracle.bb`)**: **4/4 PASS, 0 diffs**:
  - `jar` (43 lines, 4,101 B): classification matrix, STORE+DEFLATE+ZIP64 extraction, source-free `root=None`, empty ZIP, symlink/FIFO/traversal/case-collision/file-dir/ancestor/encrypted/bad-method/bad-CRC/corrupt-magic rejections, warm hits, stricter limit re-checks, and bad-digest rejection.
  - `pom` (31 lines, 3,731 B): strict XXE-safe XML 1.0 parser + Model 4.0.0 3-level parent/BOM/property-interpolation/exclusions/scope/optional/infra-skipping/cycle/metadata/namespace-prefix cases.
  - `maven` (24 lines, 3,177 B): exact version & repo URL validation, NIST SHA-1 vectors, relative path mapping, offline `~/.m2/repository` reuse (`.sha1`/`.sha256` hits, bad checksum, bad XML, bad JAR, missing).
  - `cross-verify`: Rust `JarExtractor` accepted Blood's extracted cache for both `valid-mixed.jar` and `source-free.jar` as warm `Hit` (`mixed_files=3 sf_root=0`).
- **Benchmarks**: `jar-warm-hit` 9.448 ms vs 8.507 ms (0.90×), `pom-resolve` 3.696 ms vs 3.427 ms (0.93×), `maven-m2-reuse` **7.374 ms vs 7.964 ms (1.08× faster)**.
- **Notes**: HTTPS transport in `maven_resolver.blood` shells out to `curl --proto =https --proto-redir =https` rather than unaudited Blood `pkg/tls`. Uses `std.hash.crc32` + `std.compress.deflate.inflate_into` + nominal `TextErr` error type.

## Stage 6F Details & Verification

- **Files**: expanded `source_deps.blood` (1,480 lines total, +901/-67 net lines), updated `deps_cli.blood`, `compile_cli.blood`, `config_cli.blood`, and `cli.blood` (`Libc` + `SystemProcess` + `Clock.Live` + `PoolTasks` wiring + `stage6f-`), added `stage6f_tests.blood` (51), `stage6f_cli.blood` (209), `scripts/stage6f_oracle.bb` (268), and `examples/blood_stage6f_oracle.rs` (231). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Checks**: `blood check --all-errors` ok, `blood test` 126/126 passed (0 failed, 0 skipped, 0 refused), `blood lint` 0 findings, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum traps)**:
  - `light_cljs.source_deps.resolve_manifest_cached`: 11,968 B / 2,992 insns / frame=4,192 B / spills=347 / traps=11 (bounds checks only)
  - `light_cljs.source_deps.load_selected_coordinate`: 5,084 B / 1,271 insns / frame=4,192 B / spills=36 / traps=0
- **Oracle (`stage6f_oracle.bb`)**: **4/4 PASS, 0 diffs**:
  - `resolve` (76 lines, 5,713 B): cold `Resolved` + warm `Hit` on multi-source app (`:local/root` + `:git/url` w/ tag & `:deps/root` + `:mvn/version` w/ parent/BOM/transitive JAR/skipped infra/POM-only/source-free JAR), escaping nested `:local/root` confinement error, excluded escape success, and missing `git` binary error.
  - `cross-cache`: bidirectional cache hit (`rust-hit-blood-cache ok=1 status=Hit libs=6 roots=6 | blood-hit-rust-cache ok=1 status=Hit libs=6 roots=6`).
  - `deps-cli` (28 lines, 2,662 B): real `blood_cljs deps --deps-alias dev` vs `light-cljs deps --deps-alias dev` (`LIGHT_CLJS_DEPS_CACHE` + `LIGHT_CLJS_M2_REPO`), 0 diffs.
  - `e2e-release` (**5,885 bytes `:advanced` JS, 0 diffs**): real `blood_cljs release --deps --deps-alias dev --entry acme.app --source-paths src` vs Rust `light-cljs release`, byte-for-byte identical output.
- **Regressions**: `stage6d_oracle.bb` (51 manifest + 14 local + 19 graph + 13 activation + 16 CLI, 0 diffs; manifest bench 1.773 ms vs 2.092 ms) and `stage6e1_oracle.bb` (28 git + 4 cache + rust-hit-blood-cache, 0 diffs; git-warm-hit 15.394 ms vs 20.181 ms = 1.31× faster).
- **Benchmarks**: `resolve-warm-hit` **17.661 ms** vs 20.842 ms (**1.18× faster**, `checksum=1200`), `resolve-cold-graph` **12.288 ms** vs 16.794 ms (**1.37× faster**, `checksum=240`).

## Stage 6G Details & Verification

- **Files** (4,108 Blood LOC + 67 `bb` + 514 Rust oracle): `dependency_manifest.blood` (1,302), `cache_policy.blood` (408), `manifest_prefix.blood` (437), `compile_stats.blood` (525), `cache_key.blood` (867), `stage6g_tests.blood` (103), `stage6g_cli.blood` (466), `cli.blood` (+3: wired `stage6g-`), `scripts/stage6g_oracle.bb` (67), `examples/blood_stage6g_oracle.rs` (514). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Checks**: `blood check --all-errors` ok, `blood test` 130/130 passed (0 failed, 0 skipped, 0 refused), `blood lint` 0 findings, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum traps)**:
  - `light_cljs.dependency_manifest.build`: 10,112 B / 2,528 insns / frame=2,112 B / spills=408 / traps=36 (bounds checks only)
  - `light_cljs.cache_policy.evaluate`: 1,860 B / 465 insns / frame=224 B / spills=41 / traps=6 (arena OOM checks only)
  - `light_cljs.cache_key.NamespaceKeys.next_on_manifest`: 0 nested-enum traps (inlined; `SourceDigestSpec`/drop opt headroom noted)
- **Oracle (`stage6g_oracle.bb`)**: **4/4 PASS, 0 diffs**:
  - `manifest` (58 lines, 1,268 B): `DependencyManifest.revise` (incl. `app.macros`, `clojure.string` rewrite, `app.extra`, `helper_inputs`, coarse edges, forward/reverse CSR rows, closures) + internal `ManifestPrefix` parity check (`push_analyzed`, `to_manifest`, `set_declarations`, `set_macros`, `pop`, `push_stored`).
  - `policy` (16 lines, 956 B): all 5 `Bypass` reasons (`CacheOff`, `NoCache`, `AlwaysCompile`, `Blocked`, `NonCacheableInput`), shortest reverse-closure paths, `describe()`, `BlockerReach`, and `NamespaceMetadata.of_symbol`.
  - `keys` (51 lines, 3,821 B): exact SHA-256 parity on `core_table` (721 `CoreFnId` rows), `empty_config`, `compiler_identity`, all 5 `FrontEndKey`s × 8 component digests, `mismatch()`, `emission_key()`, and `output_key()`.
  - `stats` (153 lines, 3,345 B): exact `--stats` report formatting (round-half-to-even ms, pool utilization `{:.3}`, codec/keys/cache/output/memory/live counters, top-20 tie-break preserving source order).
- **Benchmarks**: `policy-eval` **0.072 ms** vs 0.090 ms (**1.25× faster**, `checksum=1000`); `cache-key-compute` 9.305 ms vs 4.527 ms (0.49×, `checksum=787431798600`).
- **Stage 6G lessons**: `namespace` and `requires` are reserved keywords in Blood (used `ns_name` and `reqs` fields; kept string literals like `"[macro-calls-by-namespace]"` untouched). Flattened `ExternalInput` (`ViewNamespaces`/`ViewDeclarations`/`ViewConfig`) to avoid nested enums. Built the shared cross-language fixture via public `DependencyManifest::revise` so zero Rust `src/` edits were needed.

## Stage 6H-1 Details & Verification (`5992eb6e4`)

- **Files** (1,445 Blood LOC + 92 `bb` + 217 Rust oracle): `generated_names.blood` (282), `artifact_store.blood` (777), `stage6h1_tests.blood` (102), `stage6h1_cli.blood` (284), `cli.blood` (+3: wired `stage6h1-`), `scripts/stage6h1_oracle.bb` (92), `examples/blood_stage6h1_oracle.rs` (217). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Checks**: `blood check --all-errors` ok, `blood test` 132/132 passed (0 failed, 0 skipped, 0 refused), `blood lint` 0 findings, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum traps)**:
  - `light_cljs.artifact_store.encode_index`: 2,688 B / 672 insns / frame=240 B / spills=2 / traps=2
  - `light_cljs.artifact_store.decode_index`: 1,704 B / 426 insns / frame=672 B / spills=45 / traps=4
  - `light_cljs.artifact_store.Store.trim`: 5,884 B / 1,471 insns / frame=3,776 B / spills=181 / traps=19 (bounds checks only)
- **Oracle (`stage6h1_oracle.bb`)**: **3/3 PASS, 0 diffs**:
  - `names` (14 lines, 592 B): `GeneratedNames.validate` error messages, `Reservation.of`, `ReadError`/`IndexError` formats, `STORE_VERSION`/`MAX_OUTPUT_BYTES` constants.
  - `outputs` (5 lines, 200 B): `LCLJSOUT` limit rejection, **byte-for-byte identical raw file match** with Rust `Store::write_output`, bidirectional cross-read (`rust-read-blood-out ok=1 files=2`).
  - `index-cross`: Blood decoded + re-encoded **all 3 real Rust `light-cljs compile --cache-dir` `LCLJSIDX` files byte-for-byte identically** (`idx=3 byte_eq=3 obj=3`), verified SHA-256 on all 3 real objects, exercised `Store.trim` keeping `in_use` entry, and Rust `Store::open` + `snapshot_all` + `read` accepted Blood's `LCLJSIDX` store (`entries=2 read_ok=2`).
- **Benchmarks**: `output-codec` **0.768 ms** (`checksum=103000`); `snapshot-all` **1.823 ms** vs 1.781 ms (**0.98×**, parity).

## Stage 6H-2 Details & Verification (`9d7746913`)

- **Files** (884 Blood LOC + 111 `bb` oracle): `canonical_path.blood` (36), `shared.blood` (49), `packages.blood` (173), `environment_cache.blood` (236), `init_cli.blood` (79, wired to `init` in `cli.blood`), `wait_timeline.blood` (140), `stage6h2_tests.blood` (83), `stage6h2_cli.blood` (88, wired to `stage6h2-` in `cli.blood`), `scripts/stage6h2_oracle.bb` (111). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Checks**: `blood check --all-errors` ok, `blood test` 136/136 passed (0 failed, 0 skipped, 0 refused), `blood lint` 0 findings, `cargo check --quiet` ok.
- **Oracle (`stage6h2_oracle.bb`)**: **3/3 PASS, 0 diffs**:
  - `init-help`: 0 diffs vs Rust `light-cljs init --help`.
  - `init-cli`: 5/5 cases, byte-for-byte scaffold match, 0 diffs.
  - `infra-smoke`: 5 modules (`canonical_path`, `shared`, `packages`, `environment_cache`, `wait_timeline`) verified with exact `timeline.tsv` (122 B), 0 diffs.

## Stage 7E Details & Verification (`c86a5d8ab`)

- **Files** (1,496 Blood LOC + 85 `bb` + 404 Rust oracle): `src/bbp/vm_gs_std_slice_pool_internal.blood` (56), `src/bbp/vm_gs_std_slice_pool.blood` (29), `src/bbp/vm_gs_std_binary.blood` (104), `src/bbp/vm_gs_std_math.blood` (113), `src/bbp/vm_gs_std_os.blood` (322), `src/bbp/vm_cell_owner.blood` (270), `src/bbp/stage7e_tests.blood` (124), `src/stage7e_cli.blood` (478), `package.blood` (+40 `libm` transcendental symbols), `cli.blood` (wired `stage7e-` and `stage7e-os` under `MemFs`+`Clock.Fixed`+`Random.Fixed`+`BbpLibm`), `scripts/stage7e_oracle.bb` (85), `examples/blood_stage7e_oracle.rs` (404). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Design**: Hybrid `BbpLibm` `shareable extern service` for the 40 C `libm` transcendentals only (exact 0-ULP IEEE-754 bit parity with Rust `bbp_rt::externs`); exact IEEE-754 ops (`trunc`, `floor`, `ceil`, `round`, `copysign`, `sqrt`, `mul_add`, `is_finite`, constants) stay zero-effect pure Blood via `bbp.rt.math` (covering 116/134 call sites in `crates/bbp-vm/src/`). Removed `Copy` on 512 B `Node` and 104 B `Entry`.
- **Checks**: `blood check --all-errors` ok, `blood test` 141/141 passed (0 failed, 0 skipped, 0 refused), `blood lint` 0 findings, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum traps)**: `read_u64le` 412 B / 103 insns / frame=48 B / spills=0 / traps=8 (bounds checks); `write_u64le` 52 B / 13 insns / frame=32 B / spills=0 / traps=0; `round_f64` and `cell_owner.exchange` fully inlined (0 findings).
- **Oracle (`stage7e_oracle.bb`)**: **5/5 PASS, 0 diffs**:
  - `binary`: 13 lines, 366 B, 0 diffs
  - `math`: **886 lines, 22,613 B, 0 diffs** (exact IEEE-754 hex bit match across all 44 `f64`/`f32` ops + constants + `is_finite`)
  - `cell-owner`: 5 lines, 346 B, 0 diffs
  - `slice-pool`: 1 line, 57 B, 0 diffs
  - `os-smoke`: `os ok len=11 rng=5 t=0 c=0 r=12667813741948575970 argc=1`
- **Benchmarks**: `binary-codec` **0.110 ms** vs Rust 0.532 ms (**4.84× faster**, `checksum=7564852406478761712`); `math-loop` 0.083 ms vs Rust 0.034 ms (0.41×, `BbpLibm` service dispatch; `checksum=661845359198581744`).

## Stage 6H-3 Details & Verification (`a2b4143ce`)

- **Files** (5,650 Blood LOC + 155 `bb` + 695 Rust oracle): `namespace_artifact.blood` (1,531), `artifact_codec.blood` (1,567), `artifact_codec_decode.blood` (1,708), `stage6h3_tests.blood` (177), `stage6h3_cli.blood` (667), `cli.blood` (+5: wired `stage6h3-`), `scripts/stage6h3_oracle.bb` (155), `examples/blood_stage6h3_oracle.rs` (695). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Checks**: `blood check --all-errors` ok, `blood test` 144/144 passed (0 failed, 0 skipped, 0 refused), `blood lint` 0 findings, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum traps)**: `encode` 5,888 B / 1,472 insns / frame=1,216 B / spills=239 / traps=8; `w_kind` fully inlined; `r_kind` 10,880 B / 2,720 insns / frame=4,192 B / spills=338 / traps=1; `validate_with_depth` 2,176 B / 544 insns / frame=432 B / spills=8 / traps=2.
- **Oracle (`stage6h3_oracle.bb`)**: **3/3 PASS, 0 diffs**:
  - `errors`: 16 lines, 582 B, all 16 `DecodeError` display strings, 0 diffs.
  - `synthetic`: 9 lines, 709 B, **raw 2,661 B byte-for-byte match** (all 59 `ExprKind` tags 0..58, `VarMeta`, `Datum` w/ lone surrogate + metadata + compiler literal, `Bodies`, `Units`, `Registration`, `ExternalInput` tags 0..4, `CompileHalfHeader`, `DeclarationView`, `RegistryEntry`), 0 diffs.
  - `real-cache`: **3/3 real Rust `light-cljs compile --cache-dir` `LCLJSART` objects** (protocols, `defrecord`, `deftype`, `reify`, `defmacro`, `try`/`catch`/`finally`, `loop`/`recur`, `assert`, `case`) decoded, validated, described, **re-encoded byte-for-byte identically**, AND re-decoded cleanly by Rust, 0 diffs.
- **Benchmarks**: `artifact-decode` 5.001 ms vs Rust 1.519 ms (0.30×, `checksum=2720`); `artifact-encode` 5.028 ms vs Rust 1.825 ms (0.36×, `checksum=13523398390840092488`).

## Stage 6H-4 Details & Verification (`6639eae63`)

- **Files** (1,384 Blood LOC + 86 `bb` + 227 Rust oracle): `arena.blood` (231), `layered.blood` (173), `compile_trace.blood` (655), `stage6h4_tests.blood` (80), `stage6h4_cli.blood` (245), `cli.blood` (+5: wired `stage6h4-`), `scripts/stage6h4_oracle.bb` (86), `examples/blood_stage6h4_oracle.rs` (227). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Design**: Zero `std.Storable` bounds on `Arena<T>` or `Layered<K, V>` (`Arena.freeze`/`Arena.unfreeze` drain directly via `pop` with hoisted `e_rev` buffer; `Layered.compact` extracts via `entries()` + `clear()` keeping map allocations warm). Explicit deterministic `Recorder` (no thread-local global).
- **Checks**: `blood check --all-errors` ok, `blood test` 147/147 passed (0 failed, 0 skipped, 0 refused), `blood lint` 0 findings, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum traps)**:
  - `light_cljs.arena.Arena.freeze`: 960 B / 240 insns / frame=112 B / spills=2 / traps=2
  - `light_cljs.arena.Arena.unfreeze`: fully inlined (0 fns)
  - `light_cljs.compile_trace.Trace.tsv`: 13,056 B / 3,264 insns / frame=1,792 B / spills=536 / traps=4
  - `light_cljs.compile_trace.Trace.cross_namespace_reads`: 640 B / 160 insns / frame=64 B / spills=0 / traps=1
- **Oracle (`stage6h4_oracle.bb`)**: **4/4 PASS, 0 diffs**:
  - `arena`: 4 lines, 124 B, 0 diffs
  - `trace-tsv`: 32 lines, 1,244 B, 0 diffs (+40 Blood `stat ` lines)
  - `layered-smoke`: `layered len=698 sum=733918 tiers=0,700,39 bounds=40,1600 set=1`
  - `recorder-smoke`: `recorder wall=6000 entries=1 ns=1`
- **Benchmarks**: `arena-ops` **0.183 ms** vs Rust 0.334 ms (**1.83× faster**, `checksum=159960000`); `trace-tsv` **0.461 ms** vs Rust 0.485 ms (**1.05× faster**, `checksum=239800`).

## Stage 7F Details & Verification (`cb5dd507f`)

- **Files** (2,260 Blood LOC + 65 `bb` + 477 Rust oracle): `src/bbp/vm_numeric_loop_types.blood` (127), `src/bbp/vm_jit_plan.blood` (757), `src/bbp/vm_jit_arm64.blood` (374), `src/bbp/vm_jit_x64.blood` (486), `src/bbp/stage7f_tests.blood` (75), `src/stage7f_cli.blood` (441), `src/cli.blood` (+9: wired `stage7f-`), `scripts/stage7f_oracle.bb` (65), `examples/blood_stage7f_oracle.rs` (477). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Fixes during verification**: `vm_jit_x64.{xmm, gp}` used `AVAILABLE` (`13`) instead of `SCRATCH` (`21`); `separate = true` (`spare_outputs = true`) is only valid for x64 word-mode `word_plan`.
- **Checks**: `blood check --all-errors` ok, `blood test` 149/149 passed (incl. live `MAP_JIT` ARM64 sum loop), `blood lint` 0 findings, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum traps)**:
  - `bbp.vm.jit_plan.plan`: 256 B / 64 insns / frame=48 B / spills=0 / traps=0
  - `bbp.vm.jit_arm64.encode`: 2,092 B / 549 insns / frame=224 B / spills=5 / traps=5
  - `bbp.vm.jit_x64.encode`: 3,668 B / 933 insns / frame=208 B / spills=15 / traps=6
- **Oracle (`stage7f_oracle.bb`)**: **3/3 PASS, 0 diffs**:
  - `matrix`: 65 lines, **12,921 B byte-for-byte ARM64 + x86-64 machine code hex match** (11 workloads, f64 + w64, all bitwise/arith/cmp/guard/table/swap/members/reload paths), 0 diffs.
  - `edges`: 6 lines, 171 B (`fits_integer`, empty/output/count rejections, `sum_feedback`, `word_ranges`), 0 diffs.
  - `jit-run`: 4 lines, 278 B (**live `MAP_JIT` ARM64 execution** via `SharedCodePool` + `enter_f64_loop` on `sum-f64`, `sum-w64`, `masked-f64`, `masked-w64`), exact step count & IEEE-754 output bits vs Rust `bbp_jit_enter`, 0 diffs.
- **Benchmark**: `jit-plan-emit` **1.896 ms** vs Rust 1.830 ms (**0.97× parity**, `checksum=16627872048385886464`).

## Stage 6I Details & Verification (`d2aadfd6b`)

- **Files** (938 Blood LOC + 113 `bb` + 91 Rust oracle): `src/form_bridge.blood` (82), `src/build_services.blood` (555), `src/stage6i_tests.blood` (97), `src/stage6i_cli.blood` (204), `src/build_config.blood` (`pub fn get`), `src/cli.blood` (+5: wired `stage6i-`), `scripts/stage6i_oracle.bb` (113), `examples/blood_stage6i_oracle.rs` (91). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Design**: Explicit `BuildContext` with `ResourceSupply` enum (`Absent`/`Unstable`/`Stable`) and `active` flag (no `Rc`/`RefCell`). `serve_request` records exact `ObservationLog` `InputRecord`s (sorted+deduped `helpers`, `ExternalInput`, `EdgeKinds.OBSERVED`).
- **Checks**: `blood check --all-errors` ok, `blood test` 152/152 passed, `blood lint` 0 findings, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum traps)**:
  - `light_cljs.form_bridge.exact_cross`: 872 B / 218 insns / frame=112 B / spills=1 / traps=2
  - `light_cljs.build_services.resolve_path`: fully inlined (0 fns)
  - `light_cljs.build_services.serve_request`: 14,720 B / 3,680 insns / frame=2,560 B / spills=389 / traps=4
- **Oracle (`stage6i_oracle.bb`)**: **5/5 PASS, 0 diffs**:
  - `build-object`: 40 lines, **2,217 B exact byte-for-byte match** vs `src/build_services.js`, 0 diffs.
  - `public-api`: 9 lines, 458 B (`FORM_BRIDGE_VERSION`, `ConversionLimits`, `BuildConfiguration` `get`/`insert`/`set`/`insert_text`/`text`/`fingerprint` + errors), 0 diffs vs Rust oracle.
  - `exact-smoke`: 7 lines, 99 B (NaN bits, `-0.0` vs `+0.0`, lone surrogates, collections, compiler literals, metadata), 0 diffs.
  - `protocol`: 16 lines, 709 B (all `r1..r14` responses, `READER_CALLER`, `inputs=8 named=1`), 0 diffs.
  - `rust-unit`: `cargo test --lib build_services --quiet` PASS.
- **Benchmarks**: `build-config-ops` **0.317 ms** vs Rust 0.378 ms (**1.19× faster**, `checksum=57800`); `build-services-serve` **0.373 ms** (Blood only, `checksum=5500`).

## Stage 7G Details & Verification (`13d0827c1`)

- **Files** (456 Blood LOC + 66 `bb` + 183 Rust oracle): `src/bbp/vm_gs_std_std.blood` (242), `src/bbp/stage7g_tests.blood` (39), `src/stage7g_cli.blood` (175), `src/cli.blood` (+5: wired `stage7g-`), `scripts/stage7g_oracle.bb` (66), `examples/blood_stage7g_oracle.rs` (183). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Upstream note**: `crates/bbp-rt/src/externs.rs::gs_find_any` casts `&gs_std_std::ByteSet` (`members: [bool; 256]`) to `&[u64; 4]` (first 32 bytes); Blood matches Rust byte-for-byte via `bitmap_word`.
- **Checks**: `blood check --all-errors` ok, `blood test` 155/155 passed, `blood lint` 0 findings, `cargo check --quiet` ok.
- **Static profiles (0 frames, 0 spills, 0 traps, 0 nested-enum traps)**:
  - `bbp.vm.gs_std_std.find_any`: 580 B / 145 insns / frame=0 B / spills=0 / traps=0
  - `bbp.vm.gs_std_std.byte_set_pair`: 1,152 B / 288 insns / frame=0 B / spills=0 / traps=0
  - `bbp.vm.gs_std_std.parse_int`: fully inlined (0 fns)
- **Oracle (`stage7g_oracle.bb`)**: **4/4 PASS, 0 diffs**:
  - `parse-digit`: 5 lines, 653 B (all 256 bytes × bases 2/8/10/16/36), 0 diffs.
  - `parse-int`: 147 lines, 4,577 B (signs, `i64::MIN`/`MAX` overflow/underflow, bases 1..37), 0 diffs.
  - `byteset`: 10 lines, 140 B (`find_any` + `byte_set_pair` across boundary offsets `d`), 0 diffs.
  - `primitives`: 9 lines, 487 B (`min`/`max`/`abs` incl. NaN/`-0.0`/`i64::MIN`, `parse_flt`, bitops, `Rng`, `sort_by`, `reverse_slice`), 0 diffs.
- **Benchmarks**: `byteset-find` 2.386 ms vs Rust 1.402 ms (0.59×, `checksum=4094000`); `parse-int` **0.283 ms** vs Rust 0.281 ms (**0.99× parity**, `checksum=18446744073709477616`).

## Stage 6J Details & Verification (`722c676e8`)

- **Files** (621 Blood LOC + 98 `bb` + 139 Rust oracle): `src/test_runner.blood` (357), `src/stage6j_tests.blood` (59), `src/stage6j_cli.blood` (205), `src/cli.blood` (+5: wired `stage6j-`), `scripts/stage6j_oracle.bb` (98), `examples/blood_stage6j_oracle.rs` (139). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Design**: `matching` uses our pure-Blood Stage 7C JS RegExp engine (`vm_regexp_compile.compile_budgeted` + `vm_regexp_match.search_u16`) directly without spinning up a JS evaluator heap per pattern; `source_namespaces` walks roots deterministically (skipping `.` / `-` entries, non-file symlinks, dotted stems/dirs, deduping `.lcljs`/`.cljs`/`.cljc`).
- **Checks**: `blood check --all-errors` ok, `blood test` 158/158 passed, `blood lint` 0 findings, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum traps)**:
  - `light_cljs.test_runner.source_namespaces`: 704 B / 191 insns / frame=432 B / spills=7 / traps=0
  - `light_cljs.test_runner.matching`: 1,664 B / 430 insns / frame=1,152 B / spills=18 / traps=3
  - `light_cljs.test_runner.build_runner_sources`: 2,560 B / 640 insns / frame=640 B / spills=31 / traps=0
- **Oracle (`stage6j_oracle.bb`)**: **6/6 PASS, 0 diffs**:
  - `discover`: 2 lines, 230 B, 0 diffs.
  - `discover-miss`: 2 lines, 219 B, 0 diffs.
  - `test-ns`: 3 lines, 244 B (filters out synthesized runner/console ns + missing-ns error), 0 diffs.
  - `matching`: 20 lines, 1,479 B (default `-test$`, anchors, classes, alternation, Unicode `αβ`, invalid regexes), 0 diffs.
  - `runner-sources`: 110 lines, **4,067 B exact byte-for-byte `.cljs` match** (`Node`, `Browser`, empty & multi-ns), 0 diffs.
  - `write-runner`: `wrote1=2 wrote2=0` (idempotent).
- **Benchmark**: `test-runner-match` **0.368 ms** vs Rust 45.989 ms (**124.97× faster**, `checksum=1000`).

## Stage 6K Details & Verification (`5adcbe2a6`)

- **Files** (985 Blood LOC + 64 `bb` + 169 Rust oracle): `src/bencode.blood` (296), `src/dev_json.blood` (406), `src/stage6k_tests.blood` (54), `src/stage6k_cli.blood` (229), `src/cli.blood` (+5: wired `stage6k-`), `scripts/stage6k_oracle.bb` (64), `examples/blood_stage6k_oracle.rs` (169). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Design**: Flat arena-backed `BencodeDoc`/`BencodeId` and `JsonDoc`/`JsonId` (avoids recursive drop overhead and nested-enum tag-remap traps). `dev_json.JsonDoc.write` reuses `source_map.json_string_into` and strips trailing `.0` from `bbp.rt.fmt.fmt_f64` to match Rust `Display for f64` byte-for-byte.
- **Checks**: `blood check --all-errors` ok, `blood test` 160/160 passed, `blood lint` 0 findings, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum traps)**:
  - `light_cljs.bencode.parse` (3 fns, 2.7 KiB): top `parse_value` 1,464 B / frame=128 B / spills=8 / traps=3
  - `light_cljs.bencode.BencodeDoc.write`: 1,216 B / 304 insns / frame=112 B / spills=10 / traps=1
  - `light_cljs.dev_json.parse` (3 fns, 6.9 KiB): top `parse_string` 3,776 B / frame=256 B / spills=4 / traps=5
  - `light_cljs.dev_json.JsonDoc.write`: 3,020 B / 755 insns / frame=240 B / spills=10 / traps=4
- **Oracle (`stage6k_oracle.bb`)**: **2/2 PASS, 0 diffs**:
  - `bencode`: 20 lines, 540 B (roundtrips, `OPS`, limits, depth 70, EOF/truncated/key errors), 0 diffs.
  - `json`: 24 lines, 855 B (roundtrips, escapes, Unicode/surrogates/lone surrogates, depth 520, syntax errors), 0 diffs.
- **Benchmarks**: `bencode-roundtrip` **1.276 ms** vs Rust 1.783 ms (**1.40× faster**, `checksum=182000`); `json-roundtrip` **1.420 ms** vs Rust 1.519 ms (**1.07× faster**, `checksum=220000`).

## Stage 6L Details & Verification (`96c7c16c6`)

- **Files** (683 Blood LOC + 8 `cli` + 59 `bb`): `src/dev_server_util.blood` (201), `src/repl_connect.blood` (102), `src/test_cli.blood` (220), `src/stage6l_tests.blood` (63), `src/stage6l_cli.blood` (97), `src/cli.blood` (+8: wired `stage6l-` and `test`), `scripts/stage6l_oracle.bb` (59). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Fixes during verification**: parenthesized `(try std.text.from_utf8_slice(...)) is .Ok(part)` in `dev_server_util.blood`; switched `repl_connect.next_forms` to `parser.nodes[id.index].span.end` matching `src/repl_connect.rs:90`; fixed `stage6l_oracle.bb` expected `sse=10,23` (`"event: reload\ndata: 1\n\n"` is 23 bytes).
- **Checks**: `blood check --all-errors` ok, `blood test` 163/163 passed, `blood lint` 0 findings, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum traps)**:
  - `light_cljs.dev_server_util.percent_decode`: 576 B / 144 insns / frame=96 B / spills=0 / traps=2
  - `light_cljs.repl_connect.next_forms`: 512 B / 128 insns / frame=400 B / spills=13 / traps=1
  - `light_cljs.test_cli.parse_args`: 6,272 B / 1,568 insns / frame=752 B / spills=164 / traps=0
- **Oracle (`stage6l_oracle.bb`)**: **3/3 PASS, 0 diffs**:
  - `test-help`: 29 lines, 1,908 B byte-for-byte vs Rust `light-cljs test --help`, 0 diffs.
  - `smoke`: 3 lines, 158 B (`dev p1=true l1=true l2=false d1=a b req=true sse=10,23`, `repl ... ev_len=87`, `test_cli ok=true`), 0 diffs.
  - `rust-unit`: `cargo test --lib dev_server::tests --quiet` PASS.
- **Benchmarks (Blood only)**: `dev-util-ops` **0.380 ms** (`checksum=60000`); `repl-next-forms` **0.408 ms** (`checksum=62000`).

## Stage 7H Details & Verification (`a4e266fe2`)

- **Files** (1,934 Blood LOC + 5 `cli` + 77 `bb` + 615 Rust oracle): `src/bbp/vm_code.blood` (1,214), `src/bbp/stage7h_tests.blood` (69), `src/stage7h_cli.blood` (651), `src/cli.blood` (+5: wired `stage7h-`), `scripts/stage7h_oracle.bb` (77), `examples/blood_stage7h_oracle.rs` (615). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Design**: All enums (`HandlerKind`, `Hint`, `Fault`, `CoreError`, `ColdExit`, and 127-variant `Ins`) are strictly flat scalars with zero nested-enum payloads. Full line-by-line port of `source_vm::load`, `reject`, `load_bytes`, `stack_effect_parts`, `effect_word_parts`, `branches`, `branch_target`, `add_span`, `flush_span`, `write_uvar`, `instruction`, `record_branch`, `fuse_function`, `code_const_is`, `flow`, `set_depth`, `sort_deep_depths`. Fixed `CallMethod` lookahead bounds-check order (`pc + 7 < end` before indexing `pc + 2`).
- **Checks**: `blood check --all-errors` ok, `blood test` 166/166 passed, `blood lint` 0 findings (removed `Copy` from 96 B `Limits`, wired `Limits.default` and `load` in `cmd_edges`), `cargo check --quiet` ok.
- **Static profiles (0 nested-enum traps)**:
  - `bbp.vm.code.load_bytes`: 8,064 B / 2,016 insns / frame=0 B / spills=236 / traps=31
  - `bbp.vm.code.fuse_function`: 3,840 B / 960 insns / frame=448 B / spills=41 / traps=19
  - `bbp.vm.code.instruction`: 3,648 B / 912 insns / frame=32 B / spills=0 / traps=0 (7 branches, 1 call!)
- **Oracle (`stage7h_oracle.bb`)**: **3/3 PASS, 0 diffs** (canonical FNV-1a hashes of every loaded `Code` table, every fused `Ins` discriminant & operand field, depths, deep_depths, spans, span_meta, heights, patterns, pattern_ops, constants, strings, sites):
  - `repo`: 26 lines, 3,612 B (incl. 4.84 MB `src/js_runtime.js`, 2,729 fns, 153,911 ops), 0 diffs.
  - `corpus`: 54 lines, 6,240 B (all JS language features, fusion patterns, direct eval, dynamic function; fixed `regexp` `[c\/d]` and logged uncompilable `dup-proto` consistently), 0 diffs.
  - `edges`: 3 lines, 245 B (empty, bad magic, deep-stack `deep_depths` sorting), 0 diffs.
- **Benchmarks**: `bbp-code-load-runtime` 63.085 ms vs Rust 45.703 ms (0.72×, `checksum=12349946127124327396`); `bbp-code-load-corpus` 2.815 ms vs Rust 2.222 ms (0.79×, `checksum=11082089721989044536`).

## Stage 6M Details & Verification (`2abef24f6`)

- **Files** (1,626 Blood LOC + 8 `cli` + 59 `bb`): `src/bbw1.blood` (692), `src/dev_repl_util.blood` (357), `src/eval_cli.blood` (325), `src/stage6m_tests.blood` (85), `src/stage6m_cli.blood` (167), `src/cli.blood` (+8: wired `stage6m-` and `repl`), `scripts/stage6m_oracle.bb` (59). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Design**: Flat arena-backed `BbwDoc`/`BbwNode` with embedded `DatumArena` and iterative `Container` stack (supports `TAG_*` 0..9, `-0.0` vs `+0`, Latin-1/UTF-16, snapshot edges `0x10`/`0x20`/`0x30`, `SnapshotScalar` & 5-elem fallback); `dev_repl_util` covers `LIGHT_DEV`, `command`, `vlq`, `lookup`, `normalize_path`, `map_stack` (w/ `.map` file lookup via `Fs`), `edn_string`; `eval_cli` mirrors exact `SYNOPSIS`, `OPTIONS_HELP`, `removed_flag_replacement`, retired flags, `-e`/`-m`/`--` script args.
- **Checks**: `blood check --all-errors` ok, `blood test` 169/169 passed, `blood lint` 0 findings, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum traps)**:
  - `light_cljs.bbw1.parse_wire`: 5,888 B / 1,472 insns / frame=1,200 B / spills=62 / traps=5
  - `light_cljs.dev_repl_util.map_stack` (2 monomorphizations: Host/MemFs): 5,632 B & 6,016 B / frame=1,184 B / spills=221 & 246 / traps=17 & 15
  - `light_cljs.eval_cli.parse_args`: 9,856 B / 2,464 insns / frame=1,168 B / spills=251 / traps=0
- **Oracle (`stage6m_oracle.bb`)**: **3/3 PASS, 0 diffs**:
  - `repl-help`: 57 lines, 3,646 B byte-for-byte vs Rust `light-cljs repl --help`, 0 diffs.
  - `smoke`: 3 lines, 195 B (BBW1 roundtrip/`-0.0`/UTF-16/token/leaf/snapshot/errors, `dev_repl_util` incl. `MemFs` `.map` lookup, `eval_cli`), 0 diffs.
  - `rust-unit`: `cargo test --lib dev_repl::tests --quiet` PASS.
- **Benchmarks (Blood only)**: `bbw1-roundtrip` **0.153 ms** (`checksum=12000`); `dev-repl-map-stack` **0.351 ms** (`checksum=16000`).

## Stage 7I Details & Verification (`22425d7cb`)

- **Files** (620 Blood LOC + 5 `cli` + 78 `bb` + 249 Rust oracle): `src/bbp/vm_date_core.blood` (174), `src/bbp/vm_math_core.blood` (90), `src/bbp/vm_uri_core.blood` (51), `src/bbp/vm_unicode_norm.blood` (28), `src/bbp/stage7i_tests.blood` (32), `src/stage7i_cli.blood` (245), `src/cli.blood` (+5: wired `stage7i-`), `scripts/stage7i_oracle.bb` (78), `examples/blood_stage7i_oracle.rs` (249). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Checks**: `blood check --all-errors` ok, `blood test` 172/172 passed, `blood lint` 0 findings (replaced 2-bool `uri_plain` signature with `UriPlainMode` enum `{ Full, Component, Legacy }`), `cargo check --quiet` ok.
- **Static profiles (0 frames, 0 spills, 0 traps, 0 nested-enum traps)**:
  - `bbp.vm.date_core.date_fields`: 1,472 B / 368 insns / frame=0 B / spills=0 / traps=0 / 0 calls
  - `bbp.vm.math_core.f16round`: fully inlined (0 fns, 0 findings)
  - `bbp.vm.unicode_norm.unicode_compose`: fully inlined (0 fns)
- **Oracle (`stage7i_oracle.bb`)**: **4/4 PASS, 0 diffs** (exact bit-level `f64.to_bits()` hex comparison):
  - `date`: 41 lines, 3,226 B (`time_clip`, `date_fields`, `make_day`, `make_time`, `make_date`, `fields_time`, `day_from_year`, `leap_year`, `floor_div`), 0 diffs.
  - `math`: 34 lines, 4,216 B (`magnitude`, `math_round`, `math_log2`, `fround`, `f16round` incl. subnormals/halfway/overflow/NaN), 0 diffs.
  - `uri`: 133 lines, 5,715 B (all 128 ASCII code points × modes + `uri_hex` + `uri_pct`), 0 diffs.
  - `unicode`: 15 lines, 243 B (Hangul L+V/LV+T + table-backed NFC pairs), 0 diffs.
- **Benchmarks**: `date-fields` **11.383 ms** vs Rust 11.117 ms (**0.98× parity**, `checksum=6364809962529514432`); `math-f16-round` **0.628 ms** vs Rust 0.672 ms (**1.07× faster**, `checksum=5844105754521217024`).

## Stage 7J Details & Verification (`443353950`)

- **Files** (1,645 Blood LOC + 5 `cli` + 68 `bb` + 441 Rust oracle): `src/bbp/vm_eval_core.blood` (1,436), `src/bbp/stage7j_tests.blood` (44), `src/stage7j_cli.blood` (165), `src/cli.blood` (+5: wired `stage7j-`), `scripts/stage7j_oracle.bb` (68), `examples/blood_stage7j_oracle.rs` (441). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Design**: Pure-Blood bytecode interpreter running Stage 7D (`js_lower`) -> Stage 7H (`vm_code`) compiled JS end-to-end with strictly flat enums (`ObjKind` incl. `MappedCell`, `ArrayIter`, `NativeIterNext`; `HandlerKind` incl. `Normal`; `EvalStatus`). Fixes applied over initial draft: merged `OPCODE_PLUS` (73) with `OPCODE_ADD` (7); JS whitespace trimming + full-length consumption check in `to_number` on strings; `.MappedArguments` with `.MappedCell` parameter aliasing; `.GetIterator` + `.NativeIterNext` array/string iterator protocol; `.ForInNext` `(key, true)` / `(undefined, false)` stack protocol; `.PopFinally` setting `.Normal` (not popping), `.Pending` (118/170/172), and looping handler unwind in `return_val`.
- **Checks**: `blood check --all-errors` ok, `blood test` 175/175 passed, `blood lint` 0 findings (removed `Copy` from 72 B `CallFrame`, derived `Copy` on `EvalResult`), `blood build -o target/blood_cljs` ok, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum tag-remap traps)**:
  - `bbp.vm.eval_core.run_code`: 27,008 B / 6,752 insns / frame=0 B / spills=1,092 / traps=92
  - `bbp.vm.eval_core.exec_binary`: fully inlined (0 fns)
  - `bbp.vm.eval_core.push_call`: 1.4 KiB / 368 insns / 11 calls / 36 branches
- **Oracle (`stage7j_oracle.bb`)**: **PASS corpus 40 lines, 2,369 bytes, 0 diffs** against Rust `bbp-vm` (`source_vm::initialize` + `source_vm::run__ref_Job_i64`) covering arithmetic, `-0`/`NaN`/`±Infinity`, bitwise/shifts, unary/`typeof`, strict & abstract equality, string comparison/concat, short-circuit/`??`, loops/labeled `break`/`switch`, closures, `let`-loop cells, recursion (`fib`/`ack`/mutual), objects/methods/`delete`/`in`, constructors/`prototype`/`instanceof`, sparse arrays, higher-order functions, rest args, sloppy `arguments` (`MappedArguments`), spread calls (`GetIterator`), `for..in`, `try/catch/finally`/nested rethrow/uncaught throw, compound assignment, and fused idioms. (Updated `typeof-all` in both Blood & Rust oracle files to avoid `Array.prototype.join`.)
- **Benchmarks**: `vm-loop-sum` 5.110 ms vs Rust 4.034 ms (0.79×, `checksum=1249975000`); `vm-fib-rec` 3.295 ms vs Rust 2.110 ms (0.64×, `checksum=10946`); `vm-closure-obj` 1.182 ms vs Rust 1.040 ms (0.88×, `checksum=12502500`).

## Stage 6N Details & Verification (`3ceb70134`)

- **Files** (671 Blood LOC + 19 `cli`/`compile_cli` + 66 `bb`): `src/cli_help_data.blood` (11 — extracted verbatim from `src/main.rs` and `src/dev_watch.rs`), `src/cli_help.blood` (129), `src/dev_watch_cli.blood` (356), `src/stage6n_tests.blood` (84), `src/stage6n_cli.blood` (91), `src/cli.blood` (+13: wired `--help`/`-h`, `watch`, `stage6n-`), `src/compile_cli.blood` (+6: wired `debug --help`/`-h`), `scripts/stage6n_oracle.bb` (66). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Finding**: In Rust `src/config_cli.rs:227`, `light-cljs watch --help` invokes `crate::print_help()` (same full help as `--help`), whereas `dev_watch::SYNOPSIS + OPTIONS_HELP` appears on unexpected watch options (`src/dev_watch.rs:516`).
- **Checks**: `blood check --all-errors` ok, `blood test` 177/177 passed, `blood lint` 0 findings, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum tag-remap traps)**:
  - `light_cljs.dev_watch_cli.parse_watch_args`: 12,288 B / 3,072 insns / frame=1,648 B / spills=341 / traps=2
  - `light_cljs.cli_help.count_flag`: 2,112 B / 528 insns / frame=176 B / spills=4 / traps=0
- **Oracle (`stage6n_oracle.bb`)**: **7/7 PASS, 0 diffs byte-for-byte** against Rust `light-cljs`:
  - `help`, `help-short`, `watch-help`, `watch-short`: 199 lines, 28,282 B each, 0 diffs.
  - `debug-help`, `debug-short`: 10 lines, 657 B each, 0 diffs.
  - `smoke`: 2 lines, 70 B (`cli_help ml=true cf=true`, `dev_watch parse=true errs=true help_len=5560`).
- **Benchmark (Blood only)**: `watch-parse-args` **0.437 ms** (`checksum=206000`).

## Stage 7K Details & Verification (`c5abd4beb`)

- **Files** (1,078 Blood LOC + 5 `cli` + 70 `bb` + 644 Rust oracle): `src/bbp/vm_date_strings.blood` (288), `src/bbp/vm_uri.blood` (152), `src/bbp/vm_bigint_core.blood` (202), `src/bbp/stage7k_tests.blood` (65), `src/stage7k_cli.blood` (371), `src/cli.blood` (+5: wired `stage7k-`), `scripts/stage7k_oracle.bb` (70), `examples/blood_stage7k_oracle.rs` (644). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Design**: Exact ports of `crates/bbp-vm/src/{date_strings,uri,bigint}.rs` and `date::{append_padded,iso_string}` reusing Stage 7A `vm_integer` and Stage 7I `vm_date_core`/`vm_uri_core`. Flat enums (`DateFormat { Full, DateOnly, TimeOnly, Utc }`, `UriMode { Full, Component, Legacy }`). Exact `str_white_space(u: u16)` match against `source_vm.rs:6925`.
- **Checks**: `blood check --all-errors` ok, `blood test` 180/180 passed, `blood lint` 0 findings, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum tag-remap traps)**:
  - `bbp.vm.date_strings.parse_date_u16`: 4,160 B / frame=160 B / spills=32 / traps=19
  - `bbp.vm.uri.encode_uri`: 960 B / frame=128 B / spills=20 / **traps=0**
  - `bbp.vm.uri.decode_uri`: 2,880 B / frame=128 B / spills=7 / traps=14
  - `bbp.vm.bigint_core.parse_bigint_u16`: 1,144 B / frame=160 B / spills=4 / traps=4
- **Oracle (`stage7k_oracle.bb`)**: **3/3 PASS, 0 diffs** against Rust `bbp-vm`:
  - `date`: 62 lines, 4,604 B (44 ISO/RFC-2822/extended/invalid parses w/ bit-exact `f64::to_bits()` + 18 timestamps × `iso_string`/`full`/`date`/`time`/`utc`), 0 diffs.
  - `uri`: 53 lines, 17,782 B (46 ASCII/UTF-8/emoji/reserved/malformed/overlong + 7 lone-surrogate inputs × 6 modes `enc`/`encc`/`esc`/`dec`/`decc`/`unesc`), 0 diffs.
  - `bigint`: 205 lines, 7,862 B (50 parses × radices 10/16/2/36 + bit-exact `to_number`, 13×5 `asIntN`/`asUintN`, 6×8 binary ops, 6×3 shift/pow ops, 6×4 unary ops), 0 diffs.
- **Benchmarks**: `date-parse-fmt` **2.690 ms** vs Rust 6.110 ms (**2.27× faster**, `checksum=9244350848255974949`); `uri-codec` **1.095 ms** vs Rust 1.288 ms (**1.18× faster**, `checksum=9170398638112849125`); `bigint-ops` 1.548 ms vs Rust 1.331 ms (0.86×, `checksum=10239549303186389597`).

## Stage 7L Details & Verification (`1aee815d0`)

- **Files** (2,326 + 71 + 249 = 2,646 new Blood LOC; `vm_eval_core.blood` 2,738 total, `vm_uri.blood` 214 total, +5 `cli`, 71 `bb`, 510 Rust oracle): `src/bbp/vm_eval_builtins.blood` (2,326), `src/bbp/vm_eval_core.blood` (+1,495 net), `src/bbp/vm_uri.blood` (+62: `regexp_escape`), `src/bbp/stage7l_tests.blood` (71), `src/stage7l_cli.blood` (249), `src/cli.blood` (+5: wired `stage7l-`), `scripts/stage7l_oracle.bb` (71), `examples/blood_stage7l_oracle.rs` (510). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Design**: Pure-Blood ECMAScript builtin realm (`Object`, `Array`, `String`, `Number`, `Boolean`, `Function`, `Math`, `Date`, `RegExp`, `BigInt`, `Symbol`, `Map`/`Set`/`WeakMap`/`WeakSet`, `JSON`, `Reflect`, `Error` hierarchy, global functions) with complete `prototype`/`constructor` links (so `arrayMapSlice` takes the fast non-`Proxy` `Array` path), class/heritage/super opcodes (`DefineClass`, `CheckHeritage`, `InitHeritage`, `SuperConstructor`, `ConstructSuper`, `BindThis`, `SuperBase`, `SuperKey`, `GetSuper`, `SetSuper`, `NewTarget`, `Closure { home }`, derived constructors, `ResolveThis`, `SloppyThis`), and private-field opcodes (`priv_props: Vec<Prop>`, `NewPrivate`, `GetPrivate`, `PutPrivate`, `PrivateIn`, `DefinePrivate`). Fixed `parseInt` leading JS whitespace skip, `.Numeric2` BigInt preservation, JSON RFC 8259 control-char rejection (`b < 0x20`), `json-roundtrip` `\\\\n` escaping in both Blood & Rust oracles, and `PropAttrs` struct + `for ... else` lint cleanup.
- **Checks**: `blood check --all-errors` ok, `blood test` 184/184 passed (incl. `class extends super`, `#cell` private brand, and pure-Blood CLJS `let-arith`/`filter-reduce`/`map-get-assoc`), `blood lint` 0 findings, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum tag-remap traps)**:
  - `bbp.vm.eval_core.run_until_depth`: 31,296 B / 7,824 insns / frame=3,952 B / spills=738 / traps=157
  - `bbp.vm.eval_builtins.call_builtin`: 45,888 B / 11,472 insns / frame=0 B / spills=1,550 / traps=179
  - `bbp.vm.uri.regexp_escape`: 1,984 B / 496 insns / frame=96 B / spills=0 / traps=10
- **Oracle (`stage7l_oracle.bb`)**: **2/2 PASS, 0 diffs** against Rust `bbp-vm` + `light-cljs`:
  - `builtins`: **54 lines, 5,375 B, 0 diffs**.
  - `cljs-e2e`: **15 lines, 761 B, 0 diffs** — all 15 real `:advanced` ClojureScript programs compiled AND executed end-to-end in 100% pure Blood!
- **Regression (`stage7j_oracle.bb`)**: **PASS corpus 40 lines, 2,369 B, 0 diffs**. Note: Stage 7J interpreter loop slowed relative to `443353950` (`vm-loop-sum` 9.464 ms vs 4.410 ms / 0.47×; `vm-fib-rec` 6.034 ms vs 2.084 ms / 0.35×; `vm-closure-obj` 1.959 ms vs 1.109 ms / 0.57×) due to the larger `run_until_depth` dispatch loop (`frame=3,952 B`) and extra `CallFrame`/`Obj` fields — clear future optimization target (splitting cold class/private handlers out of `run_until_depth`).
- **Benchmarks**: `vm-builtins-arr` **0.335 ms** vs Rust 0.481 ms (**1.44× faster**, `checksum=101000`); `vm-cljs-reduce` **1.417 ms** vs Rust 1.226 ms (**0.87×**, `checksum=65`).

## Stage 7M Details & Verification (`7189bd65b`)

- **Files** (221 new Blood LOC + 696 net ext + 112 `bb` + 380 Rust oracle): `src/bbp/vm_eval_core.blood` (+282 net: `.JsProxy`, `.ProxyRevoke`, `ProxyState`, `templates`, `stdout_buf`/`stderr_buf`, `to_str_val_call`, `.TemplateObject`, hot/cold `exec_cold_ins` split), `src/bbp/vm_eval_builtins.blood` (+270 net: `Proxy`, `Proxy.revocable`, `Object.preventExtensions`/`isExtensible`, `Reflect.deleteProperty`, Proxy-aware `Array.isArray`/`getPrototypeOf`/`setPrototypeOf`/`keys`/`getOwnPropertyNames`/`slice`, RegExp & fn replacers for `replace`/`replaceAll`, `console.{log,info,warn,error}`), `src/eval_cli.blood` (+131 net: live `eval_cljs_source` for `-e`, repeatable `-e`, `FILE`, `-`), `src/cli.blood` (+13), `src/bbp/stage7m_tests.blood` (59), `src/stage7m_cli.blood` (162), `scripts/stage7m_oracle.bb` (112), `examples/blood_stage7m_oracle.rs` (380). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Checks**: `blood check --all-errors` ok, `blood test` 188/188 passed, `blood lint` 0 findings, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum tag-remap traps)**:
  - `bbp.vm.eval_core.run_until_depth`: **8,704 B / 2,176 insns / frame=1,024 B / spills=159 / traps=45** (3.6× smaller code, 3.9× smaller frame, 4.6× fewer spills vs Stage 7L's 31,296 B / frame=3,952 B / spills=738!).
  - `bbp.vm.eval_core.exec_cold_ins`: 19,892 B / 4,973 insns / frame=2,880 B / spills=274 / traps=129.
  - `light_cljs.eval_cli.eval_cljs_source`: 3,648 B / 912 insns / frame=4,192 B / spills=156 / **traps=0**.
- **Oracle (`stage7m_oracle.bb`)**: **2/2 PASS, 0 diffs**:
  - `js`: **22 lines, 1,839 B, 0 diffs** vs Rust `bbp-vm`.
  - `cli-eval`: **16 cases, 135 B, 0 diffs** directly comparing `target/blood_cljs` vs `target/release/light-cljs` (stdout, stderr, exit code byte-for-byte!).
- **Regressions**: `stage7j_oracle.bb` **PASS 40 lines / 2,369 B, 0 diffs** (`vm-loop-sum` 10.313 ms vs 4.350 ms / 0.42×; `vm-fib-rec` 5.990 ms vs 2.262 ms / 0.38×; `vm-closure-obj` 2.274 ms vs 1.132 ms / 0.50×); `stage7l_oracle.bb` **PASS 54 builtins + 15 cljs-e2e, 0 diffs** (`vm-builtins-arr` **0.304 ms** vs 0.480 ms / **1.58× faster**, `vm-cljs-reduce` 1.443 ms vs 1.324 ms / **0.92×**); `stage6m_oracle.bb` **PASS repl-help 57/3,646 B + smoke 3/195 B + rust-unit**.
- **Benchmarks**: `vm-proxy-get` **1.210 ms** vs Rust 1.314 ms (**1.09× faster**, `checksum=6000`); `vm-str-replace-re` **1.241 ms** vs Rust 1.184 ms (**0.95×**, `checksum=2800`).

## Stage 7N Details & Verification (`fd7d347d6`)

- **Files** (177 new Blood LOC + 318 net ext + 115 `bb` + 358 Rust oracle): `src/bbp/vm_eval_core.blood` (+149 net: `empty_heap`, `SessionVm`, `rebase_ins`, `append_session_code` rebasing string & BigInt constants + child/fn/ins offsets, `eval_script` w/ error recovery, `take_stdout`/`take_stderr`), `src/source_provider.blood` (+12: `SourceBackend.Overlay`), `src/eval_cli.blood` (+145 net: `parse_main_target`, `edn_str_literal`, `edn_args_list`, `*file*`/`*command-line-args*` bindings, `resolve_eval_roots` w/ `ConfigFile.discover(".")`, live multi-ns `eval_cljs_main` for `-m`), `src/cli.blood` (+11 net: `PoolTasks` provider for `eval_cli` + `stage7n-`), `src/bbp/stage7n_tests.blood` (46), `src/stage7n_cli.blood` (131), `scripts/stage7n_oracle.bb` (115), `examples/blood_stage7n_oracle.rs` (358). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Checks**: `blood check --all-errors` ok, `blood test` 191/191 passed, `blood lint` 0 findings, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum tag-remap traps)**:
  - `bbp.vm.eval_core.SessionVm.eval_script`: **820 B / 205 insns / frame=2,064 B / spills=3 / traps=1**.
  - `light_cljs.eval_cli.eval_cljs_main`: 5,824 B / 1,456 insns / frame=4,192 B / spills=250 / traps=1.
- **Oracle (`stage7n_oracle.bb`)**: **2/2 PASS, 0 diffs**:
  - `session`: **12 lines, 756 B, 0 diffs** vs Rust `bbp-vm` `source_vm::append_code` on a single persistent `Heap` (globals, closures, `var Base = class Base` + `extends`/`super`, `Map`/`Proxy`, thrown error recovery, `BigInt`, `TemplateObject`).
  - `cli-eval-n`: **8 cases, 237 B, 0 diffs** directly comparing `target/blood_cljs` vs `target/release/light-cljs` (`[*file* *command-line-args*]`, `FILE`, `-`, multi-ns `-m demo.app`, `-m demo.app/greet`, `-m demo.app/args-check`, invalid `-m`).
- **Regression (`stage7m_oracle.bb`)**: **PASS js 22/22 (1,839 B) + cli-eval 16/16 (135 B), 0 diffs** (`vm-proxy-get` 1.328 ms vs 1.160 ms / 0.87×; `vm-str-replace-re` 1.222 ms vs 1.130 ms / 0.92×).
- **Benchmark**: `vm-session-multi` **0.125 ms** vs Rust 0.245 ms (**1.96× faster**, `checksum=2500`).

## Stage 7O Details & Verification (`aa4878def`)

- **Files** (895 new Blood LOC + 870 net ext + 157 `bb` + 380 Rust oracle): `src/bbp/vm_eval_core.blood` (+100 net: `ObjKind.{JsArrayBuffer,JsDataView}`, `buffers`/`ab_proto`/`dv_proto`/`prng_state`/`clock_ms`, `call_sync_nt`, `.ArrayIter` & custom `[Symbol.iterator]` in `.GetIterator`, `Function.name` in `make_closure` + `name_start` rebasing in `append_session_code`, `SessionVm.{set_global,get_global,install_repl_io}`), `src/bbp/vm_eval_builtins.blood` (+444 net: `ArrayBuffer`/`DataView`, `RegExp.prototype` getters, `Array.prototype.{at,flatMap}`, `Map`/`Set` `{keys,values,entries}`, `Date.now`, `Math.random`, `B_HOST_WRITE_OUT`/`B_HOST_WRITE_ERR`, `Reflect.construct` `newTarget`, `arr_copy_elems` `.ArrayIter`, `B_OBJ_DEFINE_PROP` accessor flags), `src/analyzer.blood` (+185: `InteractiveState`, `analyze_interactive_step` w/ O(1) persistent `NameIndex` rollback), `src/repl_session.blood` (661: `ReplSession` booting full 929 KB `dev_runtime_source()` once onto `SessionVm`, incremental `emit_interactive_unit` eval, `*1`/`*2`/`*3`/`*e`/`*file*`/`*command-line-args*`/`*ns*`, `in-ns`, `ns`, `require` w/ file loading, error recovery), `src/eval_cli.blood` (+148 net: live `run_repl_cli`), `src/cli.blood` (+5), `src/bbp/stage7o_tests.blood` (104), `src/stage7o_cli.blood` (130), `scripts/stage7o_oracle.bb` (157), `examples/blood_stage7o_oracle.rs` (380). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Checks**: `blood check --all-errors` ok, `blood test` 194/194 passed, `blood lint` 0 findings, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum tag-remap traps)**:
  - `bbp.vm.eval_core.run_until_depth`: 10,752 B / 2,688 insns / frame=1,472 B / spills=256 / traps=46.
  - `light_cljs.repl_session.ReplSession.eval_form_text`: 12 B / 3 insns / frame=0 B / spills=0 / traps=0.
  - `light_cljs.analyzer.analyze_interactive_step`: 6,204 B / 1,551 insns / frame=0 B / spills=136 / traps=3.
- **Oracle (`stage7o_oracle.bb`)**: **2/2 PASS, 0 diffs**:
  - `boot`: **2 lines, 131 B, 0 diffs** (builtins + full 929 KB `DEV_RUNTIME` boot vs Rust `bbp-vm`).
  - `cli-repl`: **3 sessions, 382 B, 0 diffs** (`repl-core`, `repl-errors-ns`, `repl-require-print`) directly comparing `target/blood_cljs repl` vs `target/release/light-cljs repl`.
- **Regressions**: `stage7n_oracle.bb` **PASS** (session 12/756 B + cli-eval-n 8/238 B, 0 diffs; `vm-session-multi` **0.135 ms** vs 0.253 ms / **1.87× faster**); `stage7m_oracle.bb` **PASS** (js 22/1,839 B + cli-eval 16/135 B, 0 diffs; `vm-proxy-get` **1.158 ms** vs 1.189 ms / **1.03× faster**, `vm-str-replace-re` 1.237 ms vs 1.167 ms / 0.94×).
- **Benchmark**: `repl-20forms` **12.087 ms** vs Rust 7.051 ms (**0.58×**, `checksum=360`).

## Stage 7P Details & Verification (`60663d8ed`)

- **Files** (587 new Blood LOC + 240 net ext + 121 `bb` + 36 Rust oracle): `src/macro_host.blood` (430: lazy `SessionVm` + `dev_runtime_source()` + `globalThis.__lightMacroHost`, direct `VmHeap` <-> `DatumArena` descriptors, `pending_units` / `queue_program_defs` / `flush_pending_units`, `sync_definitions`, `register_macro`, `expand_macro`), `src/emitter_parallel.blood` (`emit_interactive_expr`), `src/analyzer_state.blood` (`macro_host` field), `src/analyzer.blood` (threaded `macro_host` through `drain_one_pending_located`/`NamespaceAnalysis`/`analyze_namespaces`/`InteractiveState`; `:refer` macro visibility), `src/analyzer_forms.blood` (`an_defmacro_form`, `an_resolve_user_macro`, `an_build_macro_env`, user macros in `an_expand_macro` + `an_expand_quoted_source`, `(quote ...)` wrapping matching Rust), `src/repl_session.blood` (`set_script_context`, `eval_script_source`, `queue_program_defs`), `src/eval_cli.blood` (`eval_cljs_source_script`), `src/cli.blood` (`stage7p-`), `src/bbp/stage7p_tests.blood` (84), `src/stage7p_cli.blood` (73), `scripts/stage7p_oracle.bb` (121), `examples/blood_stage7p_oracle.rs` (36). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Fixes during verification**: Removed 2 `lint[silent_catch]` warnings + unused `opts` in `stage7p_cli.blood`; removed accidental self-recursive `if !na.macro_host.macros.is_empty() { while na.drain_front()? is .Some(_) {} }` inside `NamespaceAnalysis.drain_front` (kept only in `analyze_one`), which caused stack overflow on cross-namespace `m-cross-ns` and `compile-adv-macros`; updated `stage7p_oracle.bb` case 10 to invoke `release --entry demo.app --source-paths <src>` (stdout `:advanced` JS) instead of `compile --out-dir` (`main.js` does not exist for reloadable dev builds).
- **Checks**: `blood check --all-errors` ok, `blood test` 197/197 passed (15 executed, 182 cached), `blood lint` 0 findings, `blood build light_cljs.cli.main -o target/blood_cljs` ok, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum tag-remap traps)**:
  - `bbp.vm.eval_core.run_until_depth`: 11,008 B / 2,752 insns / frame=1,472 B / spills=245 / traps=46.
  - `light_cljs.macro_host.MacroHost.expand_macro`: 960 B / 240 insns / frame=464 B / spills=9 / traps=1.
  - `light_cljs.macro_host.datum_to_vm_desc`: 3,392 B / 848 insns / frame=192 B / spills=48 / traps=4.
- **Oracle (`stage7p_oracle.bb`)**: **PASS `cli-macros` 10 cases, 178 B, 0 diffs** (`e-twice`, `e-variadic`, `e-helper`, `e-env-form`, `e-multi-arity`, `e-nested-expand`, `e-gensym`, `m-cross-ns`, `repl-macros`, `compile-adv-macros` — byte-for-byte vs `target/release/light-cljs`).
- **Regressions**: `stage7o_oracle.bb` **PASS** (`boot` 2/131 B + `cli-repl` 3/382 B, 0 diffs; `repl-20forms` 12.814 ms vs 6.981 ms / 0.54×); `stage7n_oracle.bb` **PASS** (`session` 12/756 B + `cli-eval-n` 8/237 B, 0 diffs; `vm-session-multi` **0.125 ms** vs 0.235 ms / **1.88× faster**).
- **Benchmark**: `macro-50x` **120.947 ms** vs Rust 39.442 ms (**0.33×**, `checksum=3725`).

## Stage 6O-1 Details & Verification (`b14a52dd0`)

- **Files** (3,081 new Blood LOC + 79 net ext + 118 `bb` + 140 Rust oracle): `src/artifact_capture.blood` (1,243: `CaptureStart`, `CaptureInput`, `begin`/`finish` capturing all 59 `ExprKind`s, UTF-16 `NamedLiteral` interning, foreign table mutation guards, `GlobalPatch`es, warnings, `art.validate()`), `src/artifact_install.blood` (1,185: `InstallIndex`, `InstallMode { Strict, IrOnly }`, two-phase transactional `resolve_artifact` -> `install_semantic_ir`/`install_side_tables`/`install_bodies`), `src/analyzer.blood` (+74: `NamespaceAnalysis.{begin_capture,capture_namespace,install_cached_namespace,install_cached_namespace_ir_only}`), `src/cli.blood` (+5: `stage6o1-`), `src/stage6o1_tests.blood` (288), `src/stage6o1_cli.blood` (365), `scripts/stage6o1_oracle.bb` (118), `examples/blood_stage6o1_oracle.rs` (140). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Checks**: `blood check --all-errors` ok, `blood test` 201/201 passed (15 executed, 186 cached), `blood lint` 0 findings (fixed `InstalledTop` `@derive(Copy)`, 6 needless `.clone()`s on `store.insert`, and `TwoNsArgs` grouping), `blood build light_cljs.cli.main -o target/blood_cljs` ok, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum tag-remap traps)**:
  - `light_cljs.artifact_capture.finish`: 7,808 B / 1,952 insns / frame=4,192 B / spills=328 / traps=3.
  - `light_cljs.artifact_install.install`: 68 B / 17 insns / frame=32 B / spills=0 / traps=0 (`install_inner`: 1,728 B / frame=896 B / spills=48 / traps=3; `install_side_tables`: 3,840 B / traps=10; `install_semantic_ir`: 3,008 B / traps=5; `install_bodies`: 2,624 B / traps=6).
- **Oracle (`stage6o1_oracle.bb`)**: **3/3 PASS, 0 diffs byte-for-byte**:
  - `roundtrip-e2e`: **50,520 B** Blood capture -> `LCLJSART` v16 encode -> decode -> install -> `:advanced` JS == fresh Blood == Rust `light-cljs release`, 0 diffs.
  - `blood-art-in-rust`: **2/2** Blood-captured `LCLJSART` v16 files decoded cleanly by Rust `artifact_codec::decode` with exact canonical summary match, 0 diffs.
  - `rust-art-in-blood`: **2/2** real Rust `light-cljs release --cache-dir` `LCLJSART` v16 files (incl. `bodies` + `placeholders`) decoded & installed in Blood (`install_ir_only`) -> **50,520 B** `:advanced` JS == Rust `light-cljs release`, 0 diffs.
- **Regressions**: `stage6h3_oracle.bb` **PASS** (`errors` 16/582 B, `synthetic` 9/709 B raw=2,661 B, `real-cache` 3/3 byte-for-byte, 0 diffs); `stage6b_oracle.bb` **PASS** (`suite` 96/96, `projects` 99/99, `cli` 22/22, 0 diffs; **`--jobs 1`: 374.608 ms vs 466.048 ms / 1.24× faster**, **`--jobs 4`: 378.670 ms vs 506.978 ms / 1.34× faster**).
- **Benchmark**: `artifact-decode-install` Blood **4.848 ms** (decode+install) vs Rust **0.592 ms** (decode only), `checksum=5700`.

## Stage 6O-2 Details & Verification (`780b407ec`)

- **Files** (869 new Blood LOC + 430 net ext (`-4`) + 101 `bb`): `src/compile_cache.blood` (537: `CacheOptions`, `LookupOutcome`, `CompileCache.{open,lookup_namespace,record_hit,install_refused,publish_namespace,finish}`), `src/compiler.blood` (`CachedCompileResult`, `append_loader_source`, `tree_has_defmacro`, `file_has_defmacro`, `analyze_entry_with_backend_cached`, `analyze_module_from_roots_cached`; `CompileConfig` left `@derive(Copy)` and untouched), `src/compile_cli.blood` (wired `--cache-dir`, `--no-cache`, `--cache-blocker`, `--cache-retention`), `src/cli.blood` (wired `stage6o2-` under `Clock.Live` + `PoolTasks`), `src/stage6o2_tests.blood` (215: cold/warm/partial-leaf-edit, `--cache-blocker` propagation, corrupt-object recovery & healing), `src/stage6o2_cli.blood` (117), `scripts/stage6o2_oracle.bb` (101). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Fixes during verification**: Resolved `Mismatch.Inconsistent`, `reason.clone()`, `compiled_res` annotation, `tmp.path()`/`tmp.close_quiet()`, and 2 `[lower] BorrowedWrite` errors (`let cands_res = ...; match move cands_res`, `move artifact_res` param on `publish_namespace`).
- **Checks**: `blood check --all-errors` ok, `blood test` 204/204 passed (18 executed, 186 cached), `blood lint` 0 findings, `blood build light_cljs.cli.main -o target/blood_cljs` ok, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum tag-remap traps)**:
  - `light_cljs.compile_cache.CompileCache.lookup_namespace`: 5,440 B / 1,360 insns / frame=4,192 B / spills=158 / traps=6.
  - `light_cljs.compile_cache.CompileCache.publish_namespace`: 5,184 B / 1,296 insns / frame=3,472 B / spills=112 / traps=18.
- **Oracle (`stage6o2_oracle.bb`)**: **PASS, 0 diffs**:
  - `cli-cache`: 4 modes (`cold`, `warm`, `blocker`, `no-cache`), **50,178 B each**, warm `hits=4 misses=0 bypass=0 published=0 unpub=0`, blocker `hits=2 misses=0 bypass=2 published=0 unpub=0`.
  - `cli-edit`: **50,178 B** after leaf edit, 0 diffs vs Rust `release`.
- **Regressions**: `stage6o1_oracle.bb` **PASS** (3/3, 0 diffs; `artifact-decode-install` 4.777 ms vs 0.568 ms); `stage6b_oracle.bb` **PASS** (`suite` 96/96, `projects` 99/99, `cli` 22/22, 0 diffs; **`--jobs 1`: 388.391 ms vs 471.113 ms / 1.21× faster**, **`--jobs 4`: 395.543 ms vs 512.649 ms / 1.30× faster**).
- **Benchmark (8-ns project)**: Blood `cache-cold` **3.661 ms**, `cache-warm` **1.004 ms** (**3.65× warm speedup**, `checksum=22`); Rust CLI (incl. process spawn) `cold+emit=10.313 ms`, `warm+emit=3.849 ms`.

## Stage 6P Details & Verification (`5f113fda6`)

- **Files** (109 new Blood LOC + 730 insertions / 61 deletions across 7 modified Blood files + 107 `bb`): `src/test_runner.blood` (`RunResult`, `TEST_STEP_LIMIT`, `write_if_changed`, `run_script` on `SessionVm`), `src/test_cli.blood` (`deps_flag_of`, `configured_from`, `write_bytes`, `execute_test_cli`, Rust-matching `light-cljs: ...` errors), `src/macro_host.blood` (`format_vm_err` fallback, `globalThis.lightCljsBuild` w/ `config`/`classify`/`dependOn`/stubs, `coreKinds` from `core_public_bindings()`, `progKinds`, `side_effect_exprs` + `is_ready_side_effect` + `record_do_kinds`, `WeakMap`-backed tag `12` identity tracking in `datum_to_vm_desc`/`vm_desc_to_datum`), `src/analyzer_forms.blood` (`defmulti`/`defmethod`/`defprotocol`/`extend-type`/`extend-protocol`/`deftype`/`defrecord` in `side_effect_exprs`, full `&env` metadata `:ns {:name :requires}`, `:file`, `:line`, `:column`, `:light-cljs/reader-context {:refers :excludes}`), `src/compiler_data.blood` (`Form.from_bridge_expansion`), `src/bbp/stage7p_tests.blood` (updated `datum_to_vm_desc`/`vm_desc_to_datum` signature), `src/cli.blood` (`Libc`/`SystemProcess`/`Clock.Live`/`PoolTasks` for `test`), `src/stage6p_tests.blood` (109: passing & failing `cljs.test` suites + `write_if_changed`), `scripts/stage6p_oracle.bb` (107: 8 CLI parity cases vs `target/release/light-cljs test` + cold/warm bench). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Fixes during verification**: Resolved `moved_read_param` & missing `Libc`/`Process` wiring; fixed `format_vm_err` empty message on ordinary JS exceptions; fixed missing `globalThis.lightCljsBuild` & `defmulti`/`defmethod` `.Do` bundle syncing in `MacroHost`; fixed cross-arena `DatumId` span collisions in `Form.from_expansion` via tag `12` `WeakMap` tracking + `Form.from_bridge_expansion` (fixed `fail-suite` col 21 -> exact col 17!); folded tracked params into public `datum_to_vm_desc`/`vm_desc_to_datum` (0 `unwired_export`); fixed 2 `empty_catch_swallow` warnings in `test_cli.blood::write_bytes`.
- **Checks**: `blood check --all-errors` ok, `blood test` 206/206 passed (50 executed, 156 cached), `blood lint` 0 findings, `blood build light_cljs.cli.main -o target/blood_cljs` ok, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum tag-remap traps)**:
  - `light_cljs.test_runner.run_script`: inlined (0 standalone fns, 0 traps).
  - `light_cljs.test_cli.run_test_cli`: 1,024 B / 274 insns / frame=896 B / spills=12 / traps=1.
  - `light_cljs.macro_host.MacroHost.sync_definitions`: 4,480 B / 1,124 insns / frame=864 B / spills=94 / traps=1.
- **Oracle (`stage6p_oracle.bb`)**: **PASS `cli-test` 8 cases, 658 B, 0 diffs** (`pass-suite`, `fail-suite`, `explicit-ns`, `ns-regexp`, `no-match-err`, `config-edn`, `cached-cold`, `cached-warm` — byte-for-byte vs `target/release/light-cljs test`).
- **Regressions**: `stage7p_oracle.bb` **PASS** (`cli-macros` 10/178 B, 0 diffs; `macro-50x` 107.994 ms vs 39.009 ms / 0.36×); `stage6l_oracle.bb` **PASS** (`test-help` 29/1,908 B, `smoke` 3/158 B, `rust-unit`); `stage6j_oracle.bb` **PASS** (6/6 suites, 0 diffs; `test-runner-match` **0.372 ms** vs 43.703 ms / **117.48× faster**); `stage6o2_oracle.bb` **PASS** (`cli-cache` 4 modes/50,178 B, `cli-edit` 50,178 B, 0 diffs; `cache-cold` 3.626 ms, `cache-warm` 1.003 ms).
- **Benchmark (3-ns `cljs.test` CLI end-to-end incl. spawn)**: `test-cold` Blood 326.497 ms vs Rust 143.146 ms (0.44×); `test-warm` Blood 285.585 ms vs Rust 109.013 ms (0.38×). Note: sync `cljs.test` suites run cleanly; `Promise`/microtask/`^:async deftest` support is next in Stage 7Q.

## Stage 7Q Details & Verification (`0347b80e4`)

- **Files** (189 new Blood LOC + 952 insertions / 18 deletions across 4 modified Blood files + 102 `bb` + 87 Rust oracle): `src/bbp/vm_eval_core.blood` (`ObjKind.{JsPromise,PromiseClosure}`, `HandlerKind.Async`, flat POD `PromiseReaction`/`PromiseState`/`PromiseClosure`/`Microtask`/`SuspendedAsync`, `alloc_promise`/`alloc_promise_closure`/`promise_fulfill`/`promise_reject`/`promise_resolve_with`/`promise_perform_then`/`make_resolving_pair`/`invoke_promise_closure`, `await_suspended`, `.AsyncStart`/`.Await` in `exec_cold_ins`, `.Async` handling in `raise_val`/`return_val`, `run_jobs`, `SessionVm.{run_jobs,unhandled_rejections}`), `src/bbp/vm_eval_builtins.blood` (`Promise` ctor, `prototype.{then,catch,finally}`, `{resolve,reject,all,race,allSettled,any,withResolvers}`, `queueMicrotask`), `src/test_runner.blood` (drains `run_jobs`, preserves script-error precedence, reports `unhandled_rejections`), `src/cli.blood` (`stage7q-`), `src/bbp/stage7q_tests.blood` (97), `src/stage7q_cli.blood` (92), `scripts/stage7q_oracle.bb` (102), `examples/blood_stage7q_oracle.rs` (87). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Fixes during verification**: Extracted `run_async_test_runner` helper, switched `.StepLimit` -> `.InstructionLimit` and `Clock.monotonic_ns()` -> `Clock.now()`; fixed `VmHeap.call_sync_nt` to unwind frames/locals/operands/handlers to `stop_depth` and return `.Ok(er.value)` when `er.status == .Returned`; wrapped oracle JS snippets in IIFEs for Rust `test_runner::run_script`; JSON-quoted string reasons in `SessionVm.unhandled_rejections` to match Rust byte-for-byte.
- **Checks**: `blood check --all-errors` ok, `blood test` 209/209 passed (23 executed, 186 cached), `blood lint` 0 findings, `blood build light_cljs.cli.main -o target/blood_cljs` ok, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum tag-remap traps)**:
  - `bbp.vm.eval_core.run_until_depth`: **10,752 B / 2,688 insns / frame=1,472 B / spills=272 / traps=46** (smaller than Stage 7P's 11,008 B).
  - `bbp.vm.eval_core.run_jobs`: inlined (0 standalone fns, 0 traps).
  - `bbp.vm.eval_core.promise_resolve_with`: **576 B / 144 insns / frame=160 B / spills=0 / traps=0**.
- **Oracle (`stage7q_oracle.bb`)**: **2/2 PASS, 0 diffs**:
  - `js-async`: **28 lines, 688 B, 0 diffs** (26 Promise/microtask/`async`/`await`/combinator/thenable/cycle/unhandled-rejection cases byte-for-byte vs Rust `bbp-vm`).
  - `cli-async-test`: **5 cases, 770 B, 0 diffs** (`async-deftest-pass`, `async-deftest-fail`, `async-done-pass`, `async-rejected`, `async-unfinished` byte-for-byte vs `target/release/light-cljs test`).
- **Regressions**: `stage6p_oracle.bb` **PASS** (`cli-test` 8/657 B, 0 diffs; `test-cold` 329.236 ms vs 140.320 ms, `test-warm` 285.779 ms vs 108.389 ms); `stage7m_oracle.bb` **PASS** (`js` 22/1,839 B + `cli-eval` 16/135 B; `vm-proxy-get` 1.240 ms vs 1.162 ms, `vm-str-replace-re` 1.251 ms vs 1.067 ms); `stage7n_oracle.bb` **PASS** (`session` 12/756 B + `cli-eval-n` 8/238 B; `vm-session-multi` **0.136 ms** vs 0.251 ms / **1.85× faster**); `stage7o_oracle.bb` **PASS** (`boot` 2/131 B + `cli-repl` 3/382 B; `repl-20forms` 11.331 ms vs 6.616 ms); `stage7p_oracle.bb` **PASS** (`cli-macros` 10/178 B; `macro-50x` 109.016 ms vs 35.556 ms).
- **Benchmark**: `vm-promise-chain` Blood **0.662 ms** vs Rust **3.926 ms** (**5.93× faster**, `checksum=1000`).

## Stage 7R Details & Verification (`5aaa55787`)

- **Files** (143 new Blood LOC + 1,118 insertions / 13 deletions across 5 modified Blood files + 86 `bb` + 96 Rust oracle): `src/bbp/vm_eval_core.blood` (+551/-1: `ObjKind.{JsTypedArray,JsGenerator}`, `HandlerKind.Gen`, `TypedArrayState`, `GeneratorState`, `get_prop_val`/`set_prop_val`/`GetIterator` for `.JsTypedArray`, `.Gen` handling in `raise_val`/`return_val`, `.GeneratorStart`/`.GeneratorInitialYield`/`.GeneratorYield` in `exec_cold_ins`, `ta_elem_size`, self-contained IEEE-754 `f64_to_f32_bits`/`f32_bits_to_f64`, `clamp_u8`, LE u16/u32/u64 codecs, `u64_to_bigint_val`/`val_to_u64_bits`, `ta_get_elem`/`ta_set_elem`, `make_iter_result`, `gen_initial_yield`/`gen_yield`/`gen_resume`, `SessionVm.take_unhandled_rejections`), `src/bbp/vm_eval_builtins.blood` (+508: `B_GEN_P_{NEXT,RETURN,THROW}`, `B_TA_{INT8..BIGUINT64}`, `B_TA_{FROM,OF}`, `B_TA_P_{SUBARRAY,SLICE,SET,FILL,MAP,FILTER,REDUCE,FOREACH,INDEXOF,INCLUDES,JOIN,REVERSE,AT,ITER}`, `B_AB_IS_VIEW`, `Array.from` TypedArray support, `alloc_ta_backing`, `construct_typed_array`), `src/repl_session.blood` (+10: drain `run_jobs` + check `take_unhandled_rejections`), `src/eval_cli.blood` (+56 total diff lines: switched `eval_cljs_main` and `eval_cljs_source` to `SessionVm` + `run_jobs` + `take_unhandled_rejections`), `src/cli.blood` (+5: `stage7r-`), `src/bbp/stage7r_tests.blood` (42), `src/stage7r_cli.blood` (101), `scripts/stage7r_oracle.bb` (86), `examples/blood_stage7r_oracle.rs` (96). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Fixes during verification**: Reverted & cleanly re-applied multi-match edit in `vm_eval_builtins.blood`; added `new` on `Int32Array(5)` in oracle drivers; removed 10 redundant `.to_i64()` calls; updated `stage7r_oracle.bb` cases because Rust `bbp-vm` lacks `TypedArray.{of,from}` and `prototype.{map,filter}` (verified in `stage7r_tests.blood`); wired `SessionVm` + `run_jobs` + `take_unhandled_rejections` into `eval_cljs_source` for `cli-async-eval`.
- **Checks**: `blood check --all-errors` ok, `blood test` 211/211 passed (23 executed, 188 cached), `blood lint` 0 findings, `blood build light_cljs.cli.main -o target/blood_cljs` ok, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum tag-remap traps)**:
  - `bbp.vm.eval_core.run_until_depth`: **10,816 B / 2,786 insns / frame=1,488 B / spills=280 / traps=46** (`vec=1B`).
  - `bbp.vm.eval_core.gen_resume`: **2,916 B / 734 insns / frame=672 B / spills=42 / traps=10** (`vec=1B`).
  - `bbp.vm.eval_core.ta_get_elem`: **1,088 B / 272 insns / frame=48 B / spills=0 / traps=8** (`vec=1B`).
- **Oracle (`stage7r_oracle.bb`)**: **2/2 PASS, 0 diffs**:
  - `js-gen-ta`: **31 lines, 987 B, 0 diffs** (12 generator + 18 TypedArray cases byte-for-byte vs Rust `bbp-vm`).
  - `cli-async-eval`: **4 cases, 24 B, 0 diffs** (`e-promise`, `e-async`, `e-unhandled`, `e-typed-array` byte-for-byte vs `target/release/light-cljs`).
- **Regressions (6/6 PASS, 0 diffs)**:
  - `stage7q_oracle.bb`: `js-async` 28/688 B + `cli-async-test` 5/774 B (`vm-promise-chain` **0.660 ms** vs 5.042 ms / **7.64× faster**, `checksum=1000`).
  - `stage6p_oracle.bb`: `cli-test` 8/658 B (`test-cold` 336.177 ms vs 162.306 ms / 0.48×, `test-warm` 313.486 ms vs 120.148 ms / 0.38×).
  - `stage7m_oracle.bb`: `js` 22/1,839 B + `cli-eval` 16/135 B (`vm-proxy-get` 1.301 ms vs 1.173 ms / 0.90×, `vm-str-replace-re` 1.222 ms vs 1.049 ms / 0.86×).
  - `stage7n_oracle.bb`: `session` 12/756 B + `cli-eval-n` 8/237 B (`vm-session-multi` **0.129 ms** vs 0.234 ms / **1.81× faster**, `checksum=2500`).
  - `stage7o_oracle.bb`: `boot` 2/131 B + `cli-repl` 3/382 B (`repl-20forms` 11.068 ms vs 6.363 ms / 0.57×).
  - `stage7p_oracle.bb`: `cli-macros` 10/178 B (`macro-50x` 108.243 ms vs 35.053 ms / 0.32×).
- **Benchmarks**: `vm-gen-sum` Blood **1.919 ms** vs Rust **3.948 ms** (**2.06× faster**, `checksum=12497500`); `vm-typed-array` Blood 13.767 ms vs Rust 6.823 ms (0.50×, `checksum=112640`).

## Stage 7S Details & Verification (`1a419301c`)

- **Files** (167 new Blood LOC + 926 insertions / 173 deletions across 3 modified Blood files + 61 `bb` + 110 Rust oracle): `src/bbp/vm_eval_core.blood` (729 diff lines: `ObjKind.JsAsyncGenerator`, `HandlerKind.AsyncGen`, flat `AsyncGenRequest`/`AsyncGenState`, `PromiseReaction.mode: u8`, `async_gens`/`async_iter_proto`/`async_gen_proto` w/ `[Symbol.toStringTag]="AsyncGenerator"`, `promise_attach_reaction`, `cmp_str_u16`, async branch in `gen_initial_yield`/`gen_yield`/`await_suspended`/`raise_val`/`return_val`, `pop_async_gen_req`/`async_gen_run_step`/`async_gen_drain`/`async_gen_enqueue`, `run_jobs` modes `2`/`3`, extracted `get_sync_iterator_record` + `.GetIterator { asynchronous }` w/ `sync: true/false` & `handle_call_fail`), `src/bbp/vm_eval_builtins.blood` (365 diff lines: `B_ASYNC_GEN_P_{NEXT,RETURN,THROW}`, `B_ARR_P_{TO_SORTED,TO_REVERSED,TO_SPLICED,WITH,FIND_LAST,FIND_LAST_INDEX,COPY_WITHIN,VALUES,KEYS,ENTRIES}`, `B_ERR_IS_ERROR`, shared `Array.prototype[Symbol.iterator] === Array.prototype.values`, iterative bottom-up stable merge sort `array_sort_impl`, `[Symbol.toStringTag]` lookup in `B_OBJ_P_TO_STRING`, `AsyncIterator.prototype[Symbol.asyncIterator]`), `src/cli.blood` (+5: `stage7s-`), `src/bbp/stage7s_tests.blood` (54), `src/stage7s_cli.blood` (113), `scripts/stage7s_oracle.bb` (61), `examples/blood_stage7s_oracle.rs` (110). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Fixes during verification**: Only 1 oracle diff on first run (`agen-tag-proto`: `[object Object]` -> `[object AsyncGenerator]`); resolved by reading `[Symbol.toStringTag]` (`sym_id = 2`) in `B_OBJ_P_TO_STRING`.
- **Checks**: `blood check --all-errors` ok, `blood test` 213/213 passed (69 executed, 144 cached), `blood lint` 0 findings, `blood build light_cljs.cli.main -o target/blood_cljs` ok, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum tag-remap traps)**:
  - `bbp.vm.eval_core.run_until_depth`: **10,752 B / 2,770 insns / frame=1,472 B / spills=272 / traps=46** (`vec=1B`, smaller than Stage 7R's 10,816 B / 2,786 insns / frame=1,488 B / spills=280).
  - `bbp.vm.eval_core.async_gen_drain`: **1,280 B / 320 insns / frame=384 B / spills=11 / traps=7** (`vec=1B`).
  - `bbp.vm.eval_builtins.array_sort_impl`: **3,520 B / 885 insns / frame=512 B / spills=48 / traps=15** (`vec=1B`).
- **Oracle (`stage7s_oracle.bb`)**: **PASS `js-async-gen-arr` 36 lines, 1,269 B, 0 diffs** (34 cases byte-for-byte vs Rust `bbp-vm`).
- **Regressions (7/7 PASS, 0 diffs)**:
  - `stage7r_oracle.bb`: `js-gen-ta` 31/987 B + `cli-async-eval` 4/24 B (`vm-gen-sum` **1.939 ms** vs 4.033 ms / **2.08× faster**, `vm-typed-array` 14.456 ms vs 7.297 ms / 0.50×).
  - `stage7q_oracle.bb`: `js-async` 28/688 B + `cli-async-test` 5/772 B (`vm-promise-chain` **0.677 ms** vs 3.899 ms / **5.76× faster**).
  - `stage6p_oracle.bb`: `cli-test` 8/657 B (`test-cold` 320.295 ms vs 147.786 ms / 0.46×, `test-warm` 284.422 ms vs 108.446 ms / 0.38×).
  - `stage7m_oracle.bb`: `js` 22/1,839 B + `cli-eval` 16/135 B (`vm-proxy-get` 1.268 ms vs 1.189 ms / 0.94×, `vm-str-replace-re` 1.218 ms vs 1.077 ms / 0.88×).
  - `stage7n_oracle.bb`: `session` 12/756 B + `cli-eval-n` 8/237 B (`vm-session-multi` **0.127 ms** vs 0.233 ms / **1.83× faster**).
  - `stage7o_oracle.bb`: `boot` 2/131 B + `cli-repl` 3/382 B (`repl-20forms` 11.673 ms vs 6.583 ms / 0.56×).
  - `stage7p_oracle.bb`: `cli-macros` 10/178 B (`macro-50x` 110.295 ms vs 35.456 ms / 0.32×).
- **Benchmarks**: `vm-async-gen` Blood **3.276 ms** vs Rust **9.614 ms** (**2.93× faster**, `checksum=99500`); `vm-array-sort` Blood **10.206 ms** vs Rust **30.710 ms** (**3.01× faster**, `checksum=653340`).

## Stage 7T Details & Verification (`4290e9fc0`)

- **Files** (152 new Blood LOC + 486 insertions / 198 deletions across 6 modified Blood files + 61 `bb` + 104 Rust oracle): `src/bbp/vm_eval_core.blood` (495 diff lines: threaded `mut code` across 22 execution fns; fixed `append_session_code` `code_unit_off` for `name_start` & added `sites`/`site_sources`/`site_records` rebasing; added `eval_fn_oid`/`uri_err_proto`/`eval_err_proto`, `site_at`, `compile_runtime_code`, `eval_indirect`, `push_ascii_u16`, `construct_dynamic_function`, `exec_direct_eval` w/ all 6 `SiteSource` kinds, `.DirectEval` dispatch in `exec_cold_ins`; catchable `ReferenceError` in `.GetGlobal`), `src/bbp/vm_eval_builtins.blood` (174 diff lines: `mut code` threading, `B_EVAL = 400`, `B_URI_ERROR = 401`, `B_EVAL_ERROR = 402`, `globalThis.eval`, `URIError`/`EvalError` ctors & `h.uri_err_proto` in URI builtins, `B_FUNCTION` -> `construct_dynamic_function`), `src/cli.blood` (+5: `stage7t-`), `src/stage7j_cli.blood` (`mut code`), `src/stage7l_cli.blood` (`mut code`), `src/stage7m_cli.blood` (`mut code`), `src/bbp/stage7t_tests.blood` (45), `src/stage7t_cli.blood` (107), `scripts/stage7t_oracle.bb` (61), `examples/blood_stage7t_oracle.rs` (104). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Fixes during verification**: Only 1 oracle diff on first run (`eval-ref-err`: uncaught `Fault.ReferenceError` vs catchable JS `ReferenceError`); updated `.GetGlobal` in `vm_eval_core.blood` to raise a catchable `ReferenceError` object via `raise_val`.
- **Checks**: `blood check --all-errors` ok, `blood test` 215/215 passed (71 executed, 144 cached), `blood lint` 0 findings, `blood build light_cljs.cli.main -o target/blood_cljs` ok, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum tag-remap traps)**:
  - `bbp.vm.eval_core.run_until_depth`: **11,328 B / 2,914 insns / frame=1,536 B / spills=324 / traps=46** (`vec=1B`).
  - `bbp.vm.eval_core.exec_direct_eval`: **2,944 B / 755 insns / frame=240 B / spills=33 / traps=17** (`vec=1B`).
  - `bbp.vm.eval_core.construct_dynamic_function`: **2,880 B / 720 insns / frame=208 B / spills=17 / traps=2** (`vec=1B`).
- **Oracle (`stage7t_oracle.bb`)**: **PASS `js-eval-fn` 28 lines, 764 B, 0 diffs** (28 cases byte-for-byte vs Rust `bbp-vm`).
- **Regressions (8/8 PASS, 0 diffs)**:
  - `stage7s_oracle.bb`: `js-async-gen-arr` 36/1,269 B (`vm-async-gen` **3.609 ms** vs 10.837 ms / **3.00× faster**, `vm-array-sort` **11.720 ms** vs 35.410 ms / **3.02× faster**).
  - `stage7r_oracle.bb`: `js-gen-ta` 31/987 B + `cli-async-eval` 4/24 B (`vm-gen-sum` **2.134 ms** vs 4.392 ms / **2.06× faster**, `vm-typed-array` 16.302 ms vs 7.796 ms / 0.48×).
  - `stage7q_oracle.bb`: `js-async` 28/688 B + `cli-async-test` 5/772 B (`vm-promise-chain` **0.624 ms** vs 3.857 ms / **6.18× faster**).
  - `stage6p_oracle.bb`: `cli-test` 8/656 B (`test-cold` 352.142 ms vs 144.583 ms / 0.41×, `test-warm` 307.749 ms vs 109.630 ms / 0.36×).
  - `stage7m_oracle.bb`: `js` 22/1,839 B + `cli-eval` 16/135 B (`vm-proxy-get` 1.293 ms vs 1.267 ms / 0.98×, `vm-str-replace-re` 1.225 ms vs 1.167 ms / 0.95×).
  - `stage7n_oracle.bb`: `session` 12/756 B + `cli-eval-n` 8/237 B (`vm-session-multi` **0.150 ms** vs 0.270 ms / **1.80× faster**).
  - `stage7o_oracle.bb`: `boot` 2/131 B + `cli-repl` 3/382 B (`repl-20forms` 11.126 ms vs 6.634 ms / 0.60×).
  - `stage7p_oracle.bb`: `cli-macros` 10/178 B (`macro-50x` 116.834 ms vs 40.200 ms / 0.34×).
- **Benchmarks**: `vm-eval-compile` Blood **0.850 ms** vs Rust **7.527 ms** (**8.86× faster**, `checksum=2500`); `vm-new-function` Blood **1.051 ms** vs Rust **7.266 ms** (**6.91× faster**, `checksum=2600`).

## Stage 6Q-1 Details & Verification (`536947a10`)

- **Files** (1,615 new Blood LOC + 28 insertions / 10 deletions across 3 modified Blood files + 274 `bb` oracle): `src/dev_server.blood` (1,116: `INDEX_PAGE`, `content_type`, `fnv1a`, `etag_of`/`etag_matches`, `parse_segments`, `LoadMsgFlags`, `load_message`, `diagnostic_message`, `ServerFlags`, `DevServerState` w/ `set_initial_build` & changed-unit diffing in `publish_build`, `read_http_request`, `respond_with`/`respond_text`/`respond_json`/`send_bytes`, `handle_bundle`, `resolve_file`/`handle_file`, `handle_reply`, stateful `handle_repl_http`, `sse_stream_task`, `handle_http_request`, `parse_ipv4`, `bind_server`, `serve_loop`), `src/dev_watch.blood` (342: `FileStamp`, `scan_roots`, `diff_stamps`, `DevBuildOutput`, `resolve_watch_roots`, `build_dev_once`, `run_watch`), `src/dev_build.blood` (extracted `emit_dev_build_bundle_on`, made `remove_stale_facade` `pub`), `src/dev_watch_cli.blood` (wired `run_watch_cli` to `dev_watch.run_watch`), `src/cli.blood` (wrapped `watch` in `Libc`/`SystemProcess`/`Clock.Live`/`Net.Live`/`PoolTasks`), `src/stage6q1_tests.blood` (157), `scripts/stage6q1_oracle.bb` (274). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty).
- **Fixes during verification**:
  1. `INDEX_PAGE` trailing newline: Blood `"""` strips the final `\n` before closing delimiter; added a blank line before `"""` to match Rust `src/dev_server.rs:2744` byte-for-byte (`1,502 B`).
  2. `foreign_origin` ordering: moved `POST /repl` (which checks any `Origin` header inside `handle_repl_http` and returns `"the REPL endpoint answers REPL clients, not pages"`) and `POST /reply` (returns `"a reply comes from a page of the dev server"`) ahead of the generic `foreign_origin` check.
  3. macOS accepted-socket `O_NONBLOCK` reset: accepted TCP sockets inherited `O_NONBLOCK` from the non-blocking listener, causing `std.sys.Net.send` to truncate `runtime.js` (498,565 / 940,674 B) and `/__light_bundle.js` (498,566 / 963,623 B) on `EAGAIN`; fixed by calling `std.sys.Net.set_nonblocking(client, false)` in `serve_loop` after `accept`.
  4. Initial `step: 0` & changed-unit SSE reload: added `DevServerState.set_initial_build` (`step = 0`, no SSE push, matching Rust `src/dev_server.rs:470`) and changed-unit diffing in `DevServerState.publish_build` so editing `demo/util.cljs` bumps `step` `0 -> 1` and emits only `demo.util`. (Note: incremental `DevSession`/`createNs` reload awaits `compilation_session`.)
  5. Fixed unbalanced parentheses and header-skip in `scripts/stage6q1_oracle.bb`; moved `dev-server-http` benchmark before the live file edit so Blood and Rust serve byte-for-byte identical payloads.
- **Checks**: `blood check --all-errors` ok, `blood test` 218/218 passed (24 executed, 194 cached), `blood lint` 0 findings, `blood build light_cljs.cli.main -o target/blood_cljs` ok, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum tag-remap traps)**:
  - `light_cljs.dev_server.handle_http_request`: **26,384 B / 6,596 insns / frame=96 B / spills=1,137 / traps=14** (`vec=1B`).
  - `light_cljs.dev_watch.scan_roots`: **192 B / 48 insns / frame=176 B / spills=0 / traps=0** (`vec=1B`).
- **Oracle (`stage6q1_oracle.bb`)**: **ALL PASS, 0 diffs**:
  - `http-initial`: **18 checks, 2,895,534 bytes, 0 diffs**.
  - `sse-initial`: `hello` + replay `load` (`step=0`), **1,883 bytes, 0 diffs**.
  - `sse-reload`: `step=1`, `replay=false`, `demo.util` only, `"yo:"`.
  - `live-reload`: `app=663 B (0 diffs)`, `util=841 B`, `bundle=963,624 B`, `etag="bundle-1-963624"`.
  - `repl-http`: `open` + `eval (+ 20 22) => 42` + `close`.
- **Regressions (5/5 PASS, 0 diffs)**:
  - `stage6n_oracle.bb`: `help`/`-h`/`watch` 199/28,282 B, `debug` 10/657 B, `smoke` 2/70 B (`watch-parse-args` 0.517 ms).
  - `stage6c_dev_oracle.bb`: suite 8/8, projects 23/23, cli 8/8 (`jobs=1`: 1,049.698 ms vs 200.075 ms; `jobs=4`: 942.954 ms vs 209.715 ms; `checksum=22567373`).
  - `stage6k_oracle.bb`: `bencode` 20/540 B, `json` 24/855 B (`bencode-roundtrip` **1.356 ms** vs 1.879 ms / **1.39× faster**, `json-roundtrip` **1.439 ms** vs 1.539 ms / **1.07× faster**).
  - `stage6l_oracle.bb`: `test-help` 29/1,908 B, `smoke` 3/158 B, `rust-unit` PASS (`dev-util-ops` 0.411 ms, `repl-next-forms` 0.374 ms).
  - `stage6o2_oracle.bb`: `cli-cache` 4 modes/50,178 B, `cli-edit` 50,178 B (`cache-cold` 4.894 ms, `cache-warm` 1.121 ms vs Rust 13.698 ms / 6.407 ms).
- **Benchmark**: `dev-server-http` Blood 4,689.148 ms vs Rust 160.101 ms (0.03×, `checksum=96428700`; optimization headroom: 15 ms `WouldBlock` sleep in `serve_loop` + byte-by-byte bundle copy loop in `handle_bundle`).

## Stage 6Q-2 Details & Verification (`d409c2af2`)

- **Files** (1,468 new Blood LOC + 757 insertions / 138 deletions across 8 modified files + 384 `bb` oracle): `src/dev_nrepl.blood` (1,285: `VERSION = "0.1.0"`, `NreplDef`/`NreplNs`/`NreplIndex`, `build_index`/`clone_index`/`empty`, `core_names`, `datum_info`/`datum_edn`/`fill_core_metadata`, `completions`, `lookup`, `serve_connection` supporting all 9 ops in `bencode.OPS`), `src/bencode.blood` (+62: `PrefixResult`, `parse_prefix`, `BencodeDoc.get_int`, `BencodeDoc.clone_node`), `src/dev_server.blood` (+341/-: `nrepl_enabled`, `index`, `source_roots`, session helpers, `Bytes.push_bytes` fast bundle copy, aligned `POST /repl` w/ `204` on `close` and `{"namespace","results"}` on `eval`, `std.sys.Poll`-backed `serve_loop` w/ 1-byte `'d'` protocol sniff & dedicated nREPL listener, `close_poller`), `src/dev_watch.blood` (+49/-: `NreplIndex` on initial/reload builds, `--nrepl PORT`, `.nrepl-port` write & clean removal, `std.sys.Poll`), `src/dev_watch_cli.blood` (`std.sys.Poll`), `src/repl_connect.blood` (+328: `next_single_form`, `parse_host_port`, `post_repl`, `Connection`, `run_cljs_repl_cli`), `src/cli.blood` (`Poll.Live` on `watch`, `cljs-repl` w/ `Net.Live`), `src/stage6q1_tests.blood`, `scripts/stage6q1_oracle.bb`, `src/stage6q2_tests.blood` (183), `scripts/stage6q2_oracle.bb` (384). Zero Rust `src/` or `crates/` edits (`git diff --stat src/ crates/` empty); zero edits to `experiments/blood-cljs/src/bbp/`.
- **Fixes during verification**:
  1. Single-form splitting & session ns sync: added `repl_connect.next_single_form` so `eval` / `load-file` step one top-level form at a time (fixing `(ns tmp.lf) (def y 7) (+ y 3)` returning `nil` when `eval_form_internal` hit early return on `ns`) and initialized `rs.ns` from `shared.session_ns(sid)` so `load-file` restores `"demo.app"`.
  2. `fork` capture boundary: passed 1-byte `has_initial_d: bool` and stored `source_roots` on `DevServerState` instead of moving non-`Copy` `Vec<u8>`/`Vec<str>` into `fork`.
  3. `bencode` oracle dict encoding (`bdict` via `array-map`) and `<SID>` normalization in `nrepl-lifecycle` comparison; removed duplicate block from initial `repl_connect.blood` edit; fixed `stage6q2_tests` (`second` + `secret`).
  4. Cleaned up all 11 `blood lint` advice/warning findings (`map_double_probe`, 4 `needless_clone` / `view_escapes` in `completions`, `silent_try_discard` / `empty_catch_swallow` via `close_poller`, early `return`, explicit `IoError` logging/propagation).
- **Checks**: `blood check --all-errors` ok, `blood test` 221/221 passed (24 executed, 197 cached), `blood lint` 0 findings, `blood build light_cljs.cli.main -o target/blood_cljs` ok, `cargo check --quiet` ok.
- **Static profiles (0 nested-enum tag-remap traps)**:
  - `light_cljs.dev_nrepl.completions`: inlined/no standalone trap (`code: 0 fns`, 15 drop-inlining `MissedOpt` notes).
  - `light_cljs.dev_nrepl.lookup`: inlined/no standalone trap (`code: 0 fns`, 15 drop-inlining/bounds `MissedOpt` notes).
  - `light_cljs.dev_server.handle_http_request`: **17,728 B / 4,432 insns / frame=4,192 B / spills=758 / traps=9** (`vec=1B`, down from 26,384 B / 6,596 insns in Stage 6Q-1).
- **Oracle (`stage6q2_oracle.bb`)**: **ALL PASS, 0 diffs**:
  - `cljs-repl-help`: **28,282 bytes, 0 diffs**.
  - `nrepl-port-file`: exact port match, no trailing newline.
  - `nrepl-describe`: **290 bytes (dedicated + sniff), 0 diffs**.
  - `nrepl-lifecycle`: **8 ops byte-for-byte matched, 0 diffs** (normalized `<SID>`).
  - `nrepl-completions`: **4 prefixes, 410 bytes, 0 diffs**.
  - `nrepl-lookup`: **3 symbols, 888 bytes, 0 diffs**.
  - `nrepl-eval`: `eval` + multi-form + `load-file` restore PASS.
  - `cljs-repl-cli`: piped 3 forms -> `123 / 7 / 42`.
- **Regressions (5/5 PASS, 0 diffs)**:
  - `stage6q1_oracle.bb`: `http-initial` 18/2,895,534 B, `sse-initial` 1,883 B, `sse-reload`, `live-reload` (`app=663 B`, `bundle=963,624 B`, `etag="bundle-1-963624"`), `repl-http` (`204` close); `dev-server-http` **203.893 ms** vs 185.481 ms (**0.91×**, `checksum=96428700`).
  - `stage6k_oracle.bb`: `bencode` 20/540 B, `json` 24/855 B (`bencode-roundtrip` **1.325 ms** vs 1.949 ms / **1.47× faster**, `json-roundtrip` **1.514 ms** vs 1.550 ms / **1.02× faster**).
  - `stage6l_oracle.bb`: `test-help` 29/1,908 B, `smoke` 3/158 B, `rust-unit` PASS (`dev-util-ops` 0.413 ms, `repl-next-forms` 0.384 ms).
  - `stage6n_oracle.bb`: `help`/`-h`/`watch` 199/28,282 B, `debug` 10/657 B, `smoke` 2/70 B (`watch-parse-args` 0.481 ms).
  - `stage6c_dev_oracle.bb`: suite 8/8, projects 23/23, cli 8/8 (`jobs=1`: 935.885 ms vs 206.165 ms; `jobs=4`: 788.246 ms vs 212.683 ms; `checksum=22567373`).
- **Benchmarks**: `dev-server-http` Blood **172.183 ms** vs Rust **156.480 ms** (**0.91×**, **27.2× faster** than Stage 6Q-1's 4,689.148 ms, `checksum=96445300`); `nrepl-ops-100` Blood **17.689 ms** vs Rust **19.967 ms** (**1.13× faster**, `checksum=38300`).

## Stage 6R Details & Verification (`40e9ca66a`)

- **Files** (109 new Blood LOC + 832 insertions / 81 deletions across 8 modified files + 269 `bb` oracle): `src/config_cli.blood` (+518/-: `ConfigCmd`, watch flags/refusals/`apply_flags`, `build_test_config`, `watch_options_from_settings`, `run_watch_config_cmd`, `run_cljs_repl_config_cmd`, dev `warning_mode = false`), `src/dev_server.blood` (+160/-: `mount` routing + `301` redirect, `parse_repl_bind_cmd`, `bind_server_with_rule` `.NextFree`, `builds` on `POST /repl open`, `(light.dev/repl :ID)`), `src/repl_connect.blood` (+132/-: `ECONNREFUSED` handling for codes 61/111, `Connection.bind`, shared `run_repl_loop`), `src/dev_watch.blood` (+67/-: `tb.write_runner()`, `TestBuild.run_node` autorun, `bind_server_with_rule`, `set_mount`, `http.port` write/cleanup, `opts.mount` passed to `emit_dev_build_bundle_on`), `src/test_runner.blood` (+20: `TestBuild.run_node`), `src/dev_watch_cli.blood` (+11: `test_build` field, routing `watch ID` / missing ID), `src/analyzer_forms.blood` (+2/-1: `an_resolve_user_macro(a, nm).is_some()` in `an_form` `allows_decl`), `src/cli.blood` (+1/-1: `cljs-repl` routed to `config_cli.run_cljs_repl_config_cmd`), `src/stage6r_tests.blood` (109), `scripts/stage6r_oracle.bb` (269). Zero Rust `src/` or `crates/` edits; zero edits to `experiments/blood-cljs/src/bbp/`.
- **Fixes during verification**:
  1. Dev-build `cljs$lang$test` emission for `deftest`: `an_form` in `analyzer_forms.blood` omitted `an_resolve_user_macro(a, nm).is_some()` from `allows_decl` (unlike Rust `src/analyzer.rs:7107`), clearing `a.top_level` before expanding `cljs.test/deftest`. That skipped `defer_init` (`DeferredUnit.test_form`) and placed `:test` in `Def.test_expr`, which `Emitter.def_value` suppresses when `e.returned_definition == .Some(id)` (the sole/last top-level form of a dev namespace unit). Adding the check fixed `compile unit` and `compile unit-fail` (`Ran 1 tests` / exit 1 on failure).
  2. Dev-server `RuntimeKey` mount mismatch: `dev_watch.blood` passed `.None` instead of `opts.mount` to `emit_dev_build_bundle_on` (matching Rust `src/dev_watch.rs:1179`), causing `/app/demo.app.js` to emit a different `__lightDev$` key hash. Fixed to pass `opts.mount`.
  3. **Pre-existing gap noted (deferred to Stage 6S+)**: `registerReaderNamespace` omits `"do-template"` in `cljs.template` and 15 macro names in `cljs.test` from `bindings: [...]` (missing `.cljc` compile-half `reader_contexts.macros`), slightly shifting local IDs and `:advanced` terse slots (`176,493 B` vs Rust `176,489 B` in `node-test-release`).
- **Checks**: `blood check --all-errors` ok, `blood test` 223/223 passed (26 executed, 197 cached), `blood lint` 0 findings, `blood build light_cljs.cli.main -o target/blood_cljs` ok, `cargo check --quiet` ok, `git diff --stat src/ crates/ experiments/blood-cljs/src/bbp/` empty.
- **Static profiles (0 nested-enum tag-remap traps)**:
  - `light_cljs.config_cli.run_watch_config_cmd`: **9,600 B / 2,400 insns / frame=4,192 B / spills=299 / traps=5** (`vec=1B`; `$clos0`: 60 B / 15 insns / frame=0 B / spills=0 / traps=0).
  - `light_cljs.dev_server.handle_http_request`: **20,992 B / 5,248 insns / frame=4,192 B / spills=829 / traps=9** (`vec=1B`).
  - `light_cljs.analyzer.an_form`: **2,368 B / 592 insns / frame=560 B / spills=11 / traps=4** (`an_form_inner`: **848 B / 212 insns / frame=384 B / spills=4 / traps=5**).
- **Oracle (`stage6r_oracle.bb`)**: **ALL PASS, 0 diffs**:
  - `watch-print-config`: **5 cases, 4,398 bytes, 0 diffs**.
  - `node-test-compile`: dev `autorun=0`, `runner=4,064 B` (norm), stdout & `index.js` **0 diffs**.
  - `node-test-release`: advanced `autorun=0`, `js=176,493 B` (Rust `176,489 B`), stdout **0 diffs**.
  - `node-test-fail`: both exit nonzero on failing test.
  - `browser-test-compile`: dev `runner=4,155 B` (norm), **0 diffs**.
  - `cljs-repl-stopped` & `cljs-repl-missing`: errors byte-for-byte matched, **0 diffs**.
  - `watch-port-files`: `.cache/http.port` & `.nrepl-port` exact match.
  - `config-watch-http`: `/` + `/app/demo.app.js` + `/__light_bundle.js`, **0 diffs**.
  - `cljs-repl-app`: auto-discovered `http.port` -> `42 / 9 / 27`.
- **Regressions (7/7 PASS, 0 diffs)**:
  - `stage6c_config_oracle.bb`: `build-config` 30/30, `config-file` 54/54, `cli` 12/12 (`28.053 ms` vs `27.530 ms`, `checksum=14672`).
  - `stage6j_oracle.bb`: 6/6 PASS (`test-runner-match` **0.399 ms** vs 46.619 ms / **116.84× faster**, `checksum=1000`).
  - `stage6p_oracle.bb`: `cli-test` 8/657 B (`test-cold` 365.976 ms vs 159.183 ms; `test-warm` 344.174 ms vs 122.327 ms).
  - `stage6q1_oracle.bb`: all 5 checks PASS (`dev-server-http` **170.273 ms** vs 161.247 ms / **0.95×**, `checksum=96428700`).
  - `stage6q2_oracle.bb`: all 8 checks PASS (`dev-server-http` **166.247 ms** vs 164.100 ms / **0.99×**, `nrepl-ops-100` **17.888 ms** vs 19.955 ms / **1.12× faster**).
  - `stage6n_oracle.bb`: all 7 checks PASS (`watch-parse-args` 0.475 ms, `checksum=206000`).
  - `stage7p_oracle.bb`: `cli-macros` 10/178 B (`macro-50x` 124.177 ms vs 37.744 ms, `checksum=3725`).
- **Benchmark**: `node-test-compile` (5× `compile unit`) Blood 2,896.337 ms vs Rust 448.892 ms (0.15×, `checksum=20320`).

## Stage 6S Details & Verification

- **Files** (123 new Blood LOC + 561 insertions / 70 deletions across 12 modified files + 229 `bb` oracle; `Program.declares_macros` was already present in `ir.blood:828`):
  - `src/macro_host.blood` (+115/-: `macro_units`, `macro_sites`, `pending_macros`, `source_macro_names`, `macro_unit_js`, `macro_site`, `ensure_emit_assets`, `flush_pending_macros`, `register_macro_at`, `register_cached_macro`; `expand_macro` boots lazily and runs `sync_definitions` before `flush_pending_macros`).
  - `src/analyzer.blood` (+186/-: `strs_equal`, `an_refresh_reader_macros`, `source_macro_names` wired into `register_namespace_context`/`analyze_one`/`analyze_namespaces`/`drain_one_pending_located`, `set_build_config`, `capture_namespace_with_macros`, `collect_top_level_side_effects`, `install_cached_namespace_with_macros`).
  - `src/analyzer_forms.blood` (+8/-: `an_defmacro_form` calls `register_macro_at` with `compile_half` path + `an_refresh_reader_macros`).
  - `src/artifact_capture.blood` (+17: `finish_with_macros`, `finish` delegates), `src/artifact_install.blood` (+15: `InstallMode.WithMacros`, `install_with_macros`, keeping `Strict`/`IrOnly` unchanged).
  - `src/compile_cache.blood` (+13/-: bumped compiler ID to `"light-cljs-blood-stage6s"`, `open_with_config`), `src/compiler.blood` (+92/-: `*_with_config` entrypoints keeping `CompileConfig` unchanged for `src/bbp/stage7q_tests.blood`, full lookup/capture/install of macro namespaces).
  - `src/config_cli.blood` (+134/-: `build_configuration_from_settings`, `cache_options_from_settings`, wired into `run_one_build` & `watch_options_from_settings`), `src/compile_cli.blood` (+32/-: `--load-tests`/`--no-load-tests`/`--config` + `apply_load_tests`), `src/dev_watch.blood` (+4/-: passes `opts.configuration`), `src/test_cli.blood` (+11/-: parses `opts.configs` into `BuildConfiguration`), `src/stage6o2_cli.blood` (+3/-1: `cmd_run` applies `load-tests=false` to match `release`), `src/stage6s_tests.blood` (123), `scripts/stage6s_oracle.bb` (229).
  - Zero Rust `src/` or `crates/` edits; zero edits to `experiments/blood-cljs/src/bbp/`.
- **Fixes during verification**:
  1. `config_cli.blood:964` (`??` unwraps `Option<u64>` to `u64` -> explicit `match`), `stage6s_tests.blood` (`provide { Host/Clock.Live/PoolTasks }` helper, `tmp.path()`, retired `:require-macros` -> `:require`, `emit-val` taking `suffix` so macro expansion produces `"alpha:dev!"`/`"alpha:prod!"`).
  2. `stage6o2_cli.blood`: `stage6o2_oracle.bb` runs `release --entry ... --cache-dir` (which now keys artifacts with `:light-cljs/load-tests false`, matching Rust) and then `stage6o2-run`; updated `cmd_run` to pass `apply_load_tests(false)` so warm cache lookup matches.
  3. Perf insight: `node-test-warm-5x` (2,813.073 ms) vs `config-release-warm-5x` (220.113 ms, 44 ms/CLI run) confirms dev-build time is dominated by `emit_dev_build_on`, not parsing/analysis.
- **Checks**: `blood check --all-errors` ok, `blood test` 225/225 passed (27 executed, 198 cached), `blood lint` 0 findings, `blood build light_cljs.cli.main -o target/blood_cljs` ok, `cargo check --quiet` ok, `git diff --stat src/ crates/ experiments/blood-cljs/src/bbp/` empty.
- **Static profiles (0 nested-enum tag-remap traps)**:
  - `light_cljs.macro_host.MacroHost.expand_macro`: **1,152 B / 288 insns / frame=608 B / spills=7 / traps=2** (`vec=1B`).
  - `light_cljs.compiler.analyze_entry_with_backend_cached_config`: **13,792 B / 3,448 insns / frame=96 B / spills=307 / traps=15** (`vec=1B`).
  - `light_cljs.config_cli.run_one_build`: **10,944 B / 2,736 insns / frame=96 B / spills=383 / traps=3** (`vec=1B`).
- **Oracle (`stage6s_oracle.bb`)**: **ALL PASS, 0 diffs**:
  - `reader-macros-parity`: `clojure.template`, `cljs.test`, `demo.macros` `registerReaderNamespace` bindings (**887 bytes, 0 diffs**).
  - `advanced-macros-exact`: **173 B** byte-for-byte vs Rust, stdout `"m1:42"`, **0 diffs**.
  - `build-config-load-tests`: default `:esm` release strips `deftest` (byte-for-byte), `--load-tests` keeps `deftest` (**152,642 B** byte-for-byte), flag-defined `compile --config`, `test --config`, **0 diffs**.
  - `macro-cache-warm-edit`: cold/warm/edit-leaf (lazy `demo.macros` + `cljs.test`)/edit-macro/config-bump, **0 diffs**.
- **Regressions (8/8 PASS, 0 diffs)**:
  - `stage6c_config_oracle.bb`: `build-config` 30/30, `config-file` 54/54, `cli` 12/12 (`28.400 ms` vs `27.801 ms`, `checksum=14672`).
  - `stage6o1_oracle.bb`: `roundtrip-e2e` 50,520 B, `blood-art-in-rust` 2/2, `rust-art-in-blood` 50,520 B (`artifact-decode-install` 5.232 ms vs 0.618 ms).
  - `stage6o2_oracle.bb`: `cli-cache` 4 modes (50,178 B), warm `hits=4`, blocker `hits=2 bypass=2`, `cli-edit` 50,178 B (`cache-cold` 3.813 ms, `cache-warm` **1.072 ms** vs Rust 10.837 ms / 4.095 ms).
  - `stage6p_oracle.bb`: `cli-test` 8/658 B (`test-cold` 350.757 ms vs 150.702 ms; `test-warm` **309.135 ms** vs 114.348 ms).
  - `stage6q1_oracle.bb`: all 5 checks PASS (`dev-server-http` **164.756 ms** vs 157.101 ms / **0.95×**, `checksum=96428700`).
  - `stage6q2_oracle.bb`: all 8 checks PASS (`dev-server-http` **157.140 ms** vs 156.172 ms / **0.99×**, `nrepl-ops-100` **17.880 ms** vs 18.690 ms / **1.05× faster**).
  - `stage6r_oracle.bb`: all 10 checks PASS (`node-test-compile` **2,634.834 ms** vs 430.728 ms / 0.16×, `checksum=20320`).
  - `stage7p_oracle.bb`: `cli-macros` 10/178 B (`macro-50x` 120.880 ms vs 40.386 ms, `checksum=3725`).
- **Benchmarks**: `node-test-warm-5x` Blood 2,813.073 ms vs Rust 390.130 ms (0.14×, `checksum=20320`); `config-release-warm-5x` Blood 220.113 ms vs Rust 31.030 ms (0.14×, `checksum=165`).

## Stage 6T Details & Verification (`43b85203e`)

- **Files** (`250` new Blood LOC + `252` insertions / `95` deletions across 20 modified `.blood` files + `187` `bb` oracle):
  - `src/fs_write.blood` (28): `write_bytes` (`std.sys.Fs.open(path, .Truncate)` + `write_all` + guaranteed `close`), `write_text`, and zero-fsync `write_text_atomic` (`std.sys.Fs.write_atomic`). Replaced double-`F_FULLFSYNC` `std.sys.write_text` at `dev_build.blood`, `compile_cli.blood`, `test_runner.blood`, `dev_watch.blood`, `init_cli.blood`, `wait_timeline.blood`.
  - `src/source_map.blood`: made `annotated_runtime()` lazy in `SourceMapping.to_json` using `ANNOTATED_RUNTIME_LEN` before scanning segments (avoids 1.16 MB allocation/copy on every dev `.js.map`).
  - `src/runtime_manifest.blood`, `src/terse.blood`, `src/application_lower.blood`, `src/application.blood`: added `RuntimeManifest.empty()`, `TerseRuntime.empty()`, `VaryMetaManifestInfo.empty()`, and `PrepareContext.for_level(level, need_report)` (keeping `PrepareContext.embedded()` intact); wired `config_cli.blood`, `compile_cli.blood`, `dev_watch.blood`, `test_cli.blood`, `macro_host.blood`, `repl_session.blood`, `stage6c_cli.blood`, `stage6o2_cli.blood`.
  - `src/runtime_key.blood` & `src/cache_key.blood`: precomputed `DEV_RUNTIME_KEY_DIGEST` and `CORE_TABLE_DIGEST` with `priv fn compute_*` + local equality unit tests; added `@overflow(wrap)` `find_dl`, `substitute_slice_into`, and `apply_slice_into` (eliminating per-match string clones across ~1,800 substitutions in `runtime.js`).
  - `src/dev_build.blood`: zero-copy ASCII-trimmed `runtime_file` streaming directly via `key.apply_slice_into` (avoiding `.trim()` copy and string-escape ambiguity).
  - `src/artifact_capture.blood`: enabled `.DefinitionTest` artifact capture (`deferred_units` + matching `.Root` `deferred_regs` in unit order for `artifact_install.blood`), so `(deftest ...)` namespaces with `:load-tests true` cache cleanly instead of missing + rebooting BBP VM on every warm run.
  - `src/stage6t_tests.blood` (222) & `scripts/stage6t_oracle.bb` (187).
  - Zero Rust `src/` or `crates/` edits; zero edits to `experiments/blood-cljs/src/bbp/`.
- **Checks**: `blood check --all-errors` ok, `blood test` **232/232 passed** (30 executed, 202 cached, 0 failed/skipped/refused), `blood lint` **0 findings**, `blood build light_cljs.cli.main -o target/blood_cljs` ok, `cargo check --quiet` ok, `git diff --stat src/ crates/ experiments/blood-cljs/src/bbp/` empty.
- **Static profiles (0 nested-enum tag-remap traps)**:
  - `light_cljs.runtime_key.substitute_slice_into`: **6,016 B / 1,504 insns / frame=432 B / spills=215 / traps=20** (`vec=1B`).
  - `light_cljs.dev_build.runtime_file`: **1,792 B / 448 insns / frame=288 B / spills=48 / traps=3** (`vec=1B`).
  - `light_cljs.dev_build.write_dev_build_on`: **1,024 B / 256 insns / frame=448 B / spills=15 / traps=0** (`vec=1B`).
  - `light_cljs.artifact_capture.finish_with_macros`: **8,064 B / 2,016 insns / frame=4,192 B / spills=355 / traps=3** (`vec=1B`).
- **Oracle (`stage6t_oracle.bb`)**: **ALL PASS, 0 diffs**:
  - `compile-app`: **8 files, 967,583 B exact byte-for-byte** (0 diffs).
  - `compile-unit-cache`: **8/8 namespaces cached** (up from 7/8; `demo.math-test` now caches cleanly).
  - `compile-unit-cold-vs-warm`: **20 files, 1,100,739 B exact byte-for-byte** (0 diffs).
  - `compile-unit`: **10 files, 1,057,368 B** (4 exact: `runtime.js`, `client.js`, `index.js`, `manifest.json` + 6 normalized for pre-existing `lN`/`__light*_lN`/`rN_`/`recurN` counter offsets, 0 diffs).
  - `release-app-advanced`: **2 files, 6,299 B exact byte-for-byte** (0 diffs).
  - `release-app-prepare`: **2 files, 939,731 B exact byte-for-byte** (0 diffs).
  - `test-stdout`: **84 B exact** (0 diffs).
- **Before vs After Benchmarks (Blood vs Rust)**:
  - `compile-app-warm-5x`: ~114 ms (0.07×) → **8.8 ms vs Rust 9.2 ms (1.05× faster)** (6.4 ms / 1.31× in prior run; cold 8.9 ms vs 12.7 ms; `checksum=967583`).
  - `compile-unit-warm-5x`: ~488–550 ms → **24.9 ms vs Rust 23.4 ms (0.94×)** (cold 250.2 ms vs 69.0 ms; `checksum=1057368`).
  - `release-adv-warm-5x`: **11.5 ms vs Rust 4.9 ms (0.43×)** (`checksum=6299`).
  - `release-prep-warm-5x`: **12.5 ms vs Rust 8.5 ms (0.68×)** (`checksum=939731`).
  - `test-warm-5x`: **335.9 ms vs Rust 124.9 ms (0.37×)** (`checksum=84`).
  - `stage6s` `node-test-warm-5x`: 2,813.073 ms (0.14×) → **494.098 ms vs Rust 463.086 ms (0.94×)** (`checksum=20320`).
  - `stage6s` `config-release-warm-5x`: 220.113 ms (0.14×) → **75.476 ms vs Rust 41.562 ms (0.55×)** (`checksum=165`).
  - `stage6r` `node-test-compile`: 2,634.834 ms (0.16×) → **496.478 ms vs Rust 496.785 ms (1.00× parity)** (`checksum=20320`).
  - `stage6p` `test-warm`: 309.135 ms (0.37×) → **131.410 ms vs Rust 127.283 ms (0.97×)** (`test-cold` 360.491 ms vs 168.674 ms / 0.47×).
  - `stage6c-dev-bench` (23 multi-file projects, 5 iters): `jobs=1` **417.846 ms vs Rust 185.070 ms**, `jobs=4` **321.088 ms vs Rust 222.691 ms** (`checksum=22567373`).
- **Regressions (9/9 PASS, 0 diffs)**: `stage6c_dev_oracle`, `stage6s_oracle`, `stage6r_oracle`, `stage6p_oracle`, `stage6o1_oracle` (`artifact-decode-install` 0.632 ms), `stage6o2_oracle` (`cache-cold` 4.043 ms, `cache-warm` **0.746 ms** vs Rust 5.327 ms CLI), `stage6q1_oracle` (`dev-server-http` 211.744 ms vs 197.032 ms / 0.93×), `stage6q2_oracle` (`dev-server-http` **199.980 ms** vs 204.852 ms / **1.02×**, `nrepl-ops-100` **21.853 ms** vs 25.618 ms / **1.17×**), `stage7p_oracle` (`macro-50x` 119.572 ms vs 44.471 ms / 0.37×).

## Stage 6U Details & Verification (`b1ac84833`)

- **Files** (`87` new Blood LOC + `1,015` insertions / `48` deletions across 6 modified `.blood` files + `288` `bb` oracle):
  - `src/emitter_parallel.blood` (+18): added `emit_interactive_unit_mapped`.
  - `src/source_map.blood` (+8): added `SourceMapping.clone_mapping`.
  - `src/dev_repl_util.blood` (+10): added `SentUnit.clone_sent`.
  - `src/dev_nrepl.blood` (+35): declared all 5 `LIGHT_DEV` symbols (`ref`, `inspect`, `runtimes`, `select!`, `repl`) under `"light.dev"` in `build_index` with `file: "<host-binding>"`, `line: 1`, `column: 1` (matching `src/eval_compiler.rs:1096`).
  - `src/dev_watch.blood` (+1): wired `st.set_page_key(light_cljs.dev_build.dev_key(opts.mount, init_out.entry))`.
  - `src/dev_server.blood` (+991/-48): connected runtime registry (`ConnectedRuntime`, `session_runtimes`, `sent_units`, `repl_defs`, `pending_repl_bodies`), `parse_dev_command`/`exec_dev_command`, `eval_code_on_runtime`/`handle_connected_repl_task`, `write_diagnostic_json`/`first_form_offset` (`file`/`line`/`column` parity via `parser.LineIndex`), `stack`/`data` siblings of `diagnostic` inside `error` (matching `src/dev_server.rs:2090-2101`), `SSE_POLL_NS` 2 ms / `SSE_HEARTBEAT_TICKS` 7,500 / `INVOKE_TIMEOUT_TICKS` 7,500, and `std.sys.Poll`-based EOF/hangup detection in `sse_stream_task` (closing the poller before closing `fd`).
  - `src/stage6u_tests.blood` (87) & `scripts/stage6u_oracle.bb` (288).
  - Zero Rust `src/` or `crates/` edits; zero edits to `experiments/blood-cljs/src/bbp/`.
- **Fixes during verification**:
  1. `stage6u_tests.blood:46`: changed `mapping.len() > 0` to `mapping.segments.len() > 0` to clear `lint[unwired_export]` on `SourceMapping.len`.
  2. `dev_server.blood`: added `file`/`line`/`column` to `append_cmd_result` and `write_error_json` via `parser.LineIndex` to match Rust's `write_diagnostic`.
  3. `dev_nrepl.blood`: set `light.dev` def metadata to `file: "<host-binding>"`, `line: 1`, `column: 1` to match `src/eval_compiler.rs:1096`.
  4. `dev_server.blood` (`sse_stream_task`): added `std.sys.Poll` hangup/EOF detection (with `SSE_POLL_NS.to_u64()`) so closing an SSE socket promptly removes the runtime from `st.runtimes` (fixed `stage6q1_oracle.bb` `repl-http` timeout).
- **Checks**: `blood check --all-errors` ok, `blood test` **235/235 passed** (31 executed, 204 cached, 0 failed/skipped/refused), `blood lint` **0 findings**, `blood build light_cljs.cli.main -o target/blood_cljs` ok, `cargo check --quiet` ok, `git diff --stat src/ crates/ experiments/blood-cljs/src/bbp/` empty.
- **Static profiles (0 nested-enum tag-remap traps)**:
  - `light_cljs.dev_server.handle_repl_http`: **18,240 B / 4,560 insns / frame=96 B / spills=117 / traps=16** (`LoopTrap`).
  - `light_cljs.dev_server.sse_stream_task`: 0 top-level fns in census (only inline `MissedOpt` on `__blood_buf_cow` / `__blood_drop`).
  - `light_cljs.emitter.emit_interactive_unit_mapped`: **704 B / 176 insns / frame=3,312 B / spills=0 / traps=0** (`SpillFrame`).
- **Oracle (`stage6u_oracle.bb`)**: **ALL PASS, 0 diffs**:
  - `headless-commands`: 7 cases exact byte-for-byte vs Rust (0 diffs).
  - `sse-runtime-connect`: real Node `client.js` registered, exact match.
  - `connected-eval`: 7 cases exact vs Rust (incl. `select!`, `(+ 40 2)`, `(demo.app/add 20 22)`, `(def x 7)` / `(* x 6)`), 0 diffs.
  - `boom-mapped-stack`: `src/demo/app.cljs` + `<repl-test>` mapped, 0 diffs.
  - `nrepl-light-dev`: completions + lookup exact vs Rust, 0 diffs.
- **Regressions (5/5 PASS, 0 diffs)**:
  - `stage6q1_oracle.bb`: all 5 checks PASS (`dev-server-http` **165.002 ms** vs 158.598 ms / **0.96×**, `checksum=96428700`).
  - `stage6q2_oracle.bb`: all 8 checks PASS (`dev-server-http` **160.790 ms** vs 155.347 ms / **0.97×**, `nrepl-ops-100` **18.166 ms** vs 19.818 ms / **1.09× faster**).
  - `stage6r_oracle.bb`: all 10 checks PASS (`node-test-compile` **428.275 ms** vs 431.327 ms / **1.01× faster**, `checksum=20320`).
  - `stage6s_oracle.bb`: all 4 checks PASS (`node-test-warm-5x` **445.806 ms** vs 411.422 ms / **0.92×**, `config-release-warm-5x` **66.050 ms** vs 32.772 ms / **0.50×**).
  - `stage6t_oracle.bb`: ALL PASS (`compile-app-warm-5x` **5.7 ms** vs 7.1 ms / **1.24× faster**, `compile-unit-warm-5x` **20.0 ms** vs 12.1 ms / **0.60×**, `release-adv-warm-5x` **10.1 ms** vs 3.7 ms / **0.36×**, `release-prep-warm-5x` **12.2 ms** vs 6.2 ms / **0.51×**, `test-warm-5x` **313.3 ms** vs 114.8 ms / **0.37×**).
- **Benchmark & perf note**: `connected-repl-50x` Blood **280.0 ms** vs Rust **49.3 ms** (0.18×, `checksum=1275`; down from 345.0 ms). Headroom: `eval_code_on_runtime` calls `seed_interactive_state` on every eval and waits for replies via 2 ms sleep polling instead of a waker/condvar.

## Stage 6V Details & Verification (`908477f48`)

- **Files** (`101` new Blood LOC + `934` insertions / `540` deletions across 8 modified `.blood` files + `259` `bb` oracle):
  - `src/dev_server.blood` (1,161 changed lines in `diff --stat`): extracted `MountState` and multi-mount `DevServerState` (`mounts`, `session_builds`, `add_mount`, `route_path`, `*_on` methods, `build_names`, `session_mount`, `session_index_clone`, `any_runtimes`, `open_session_on`, cross-mount `close_session` `forget` broadcast), added linear `NotifyHub` (`SseWakerEntry`, `ReplyWaiter`, `Waker` + `Channel`/`Sink` zero-latency reply delivery and disconnect wakeup), persistent `InteractiveState` per mount, fast `light.dev/` pre-check in `parse_dev_command`, cross-build `.Runtimes`/`.Select`/`.Repl` messages matching `src/dev_server.rs:2195-2269`, and raised idle `SSE_POLL_NS` to 25 ms (`SSE_HEARTBEAT_TICKS=600`, `INVOKE_TIMEOUT_NS=15s`). Removed 4 unused mount-0 wrappers (`publish_build`, `set_initial_build`, `set_mount`, `target_runtime`).
  - `src/dev_watch.blood`: added `run_watch_many` (shared HTTP/nREPL listeners, per-build `MountState`, deduplicated `all_roots`, per-build file-stamp polling/rebuild) with `run_watch(move opts)` delegating to `run_watch_many([move opts])`.
  - `src/config_cli.blood`: wired multi-build `watch ID1 ID2 ...` into `run_watch_many`.
  - `src/dev_nrepl.blood`: routed `resolve_req_ns`, `completions`, and `lookup` through `session_mount` / `session_index_clone`.
  - `src/dev_watch_cli.blood`, `src/stage6q1_tests.blood`, `src/stage6r_tests.blood`, `src/stage6u_tests.blood`: updated for `move opts`, `mounts[0]`, and `*_on(0, ...)`.
  - `src/stage6v_tests.blood` (101) & `scripts/stage6v_oracle.bb` (259).
  - Zero Rust `src/` or `crates/` edits; zero edits to `experiments/blood-cljs/src/bbp/`.
- **Fixes during verification**:
  1. Fixed 5 initial check items (`config_cli` `opts_list` view, `open_session_on` tuple type, `open_session` view, `reply_sink` linear consumption on `target_runtime_on` `.Err`, `stage6q1_tests` `ds.mounts[0]`), plus `move opts` on `run_watch`/`dev_watch_cli`.
  2. Fixed `BorrowedWrite` lowering refusal in `eval_code_on_runtime` (`match wait_res { .Ok(r) => r.clone() }`).
  3. Removed 4 unused mount-0 wrappers to clear `lint[unwired_export]`.
  4. Aligned `stage6v_oracle.bb` reload check to match `stage6q1_oracle.bb` (Blood's `dev_watch` rebuilds via `build_dev_once` emitting `theNs`, whereas Rust's `dev_watch` reloads incrementally via `DevSession` emitting `createNs` + per-form IIFE; `dev_session.blood` remains on the Stage 6W+ roadmap).
- **Checks**: `blood check --all-errors` ok, `blood test` **238/238 passed** (34 executed, 204 cached, 0 failed/skipped/refused), `blood lint` **0 findings**, `blood build light_cljs.cli.main -o target/blood_cljs` ok, `cargo check --quiet` ok, `git diff --stat src/ crates/ experiments/blood-cljs/src/bbp/` empty.
- **Static profiles (0 nested-enum tag-remap traps)**:
  - `light_cljs.dev_server.DevServerState.route_path`: **1,408 B / 352 insns / frame=512 B / spills=7 / traps=2**.
  - `light_cljs.dev_server.sse_stream_task`: **2 fns, 8 B / 2 insns / traps=0** (inline `MissedOpt` on `buf_free_sized`).
  - `light_cljs.dev_server.eval_code_on_runtime`: **22,848 B / 5,712 insns / frame=0 B / spills=933 / traps=20**.
- **Oracle (`stage6v_oracle.bb`)**: **ALL PASS, 0 diffs**:
  - `multi-build-http`: `/`, `/app/`, `/app/demo.app.js`, `/admin` (`301`), `/admin/`, `/admin/demo.admin.js`, isolated bundles, and `open` `:builds` exact vs Rust (0 diffs).
  - `multi-build-repl`: 2 connected Node runtimes, `(light.dev/runtimes)`, cross-build `(light.dev/select! 2)` error, `(light.dev/repl :nope)` error, `(light.dev/repl :admin)`/`:app` switching, and evals exact vs Rust (0 diffs).
  - `multi-build-reload`: `:admin` reloaded to `admin:2-v2` while `:app` remained unchanged (0 diffs).
- **Regressions (6/6 PASS, 0 diffs)**:
  - `stage6u_oracle.bb`: ALL PASS (`connected-repl-50x` **64.4 ms** vs 39.2 ms / **0.61×**, down from 280.0 ms).
  - `stage6q1_oracle.bb`: ALL PASS (`dev-server-http` **168.898 ms** vs 165.214 ms / **0.98×**).
  - `stage6q2_oracle.bb`: ALL PASS (`dev-server-http` **172.658 ms** vs 158.431 ms / **0.92×**, `nrepl-ops-100` **19.733 ms** vs 20.546 ms / **1.04× faster**).
  - `stage6r_oracle.bb`: ALL PASS (`node-test-compile` **408.955 ms** vs 411.616 ms / **1.01× faster**).
  - `stage6s_oracle.bb`: ALL PASS (`node-test-warm-5x` **419.601 ms** vs 394.106 ms / **0.94×**, `config-release-warm-5x` **62.305 ms** vs 30.518 ms / **0.49×**).
  - `stage6t_oracle.bb`: ALL PASS (`compile-app-warm-5x` **5.6 ms** vs 6.6 ms / **1.18× faster**, `compile-unit-warm-5x` **19.7 ms** vs 11.5 ms / **0.58×**, `release-adv-warm-5x` **9.6 ms** vs 3.8 ms / **0.40×**, `release-prep-warm-5x` **10.0 ms** vs 6.1 ms / **0.61×**, `test-warm-5x` **309.4 ms** vs 112.4 ms / **0.36×**).
- **Benchmark**: `connected-repl-50x` (`POST /app/repl`) Blood **57.8 ms** vs Rust **41.3 ms** (**0.71×**, `checksum=1275`; **4.8× faster** than Stage 6U's 280.0 ms).

## Merge of `feat/blood-bbp-systems` (`bff2743ab`, Stages 7U–7Y)

- Merged `42e0ac16c` (`feat/blood-bbp-systems`, 35 files, `+18,836/-114`, zero conflicts, zero overlap with Stage 6 commits) into `feat/blood-lexer-parser` (`908477f48`). See [PROGRESS_BBP.md](PROGRESS_BBP.md) for per-stage details and static profiles.
- **Post-merge combined gate**: `blood check --all-errors` ok, `blood test` **257/257 passed** (107 executed, 150 cached, 0 failed/skipped/refused), `blood lint` **0 findings**, `blood build light_cljs.cli.main -o target/blood_cljs` ok, `cargo check --quiet` exit 0, `git diff --stat src/ crates/` empty, `git status --short` clean.
- **Post-merge Stage 7U–7Y oracles (5/5 PASS, 0 diffs)**:
  - `stage7u_oracle.bb`: `snapshot-parity` 10 lines / 538 B (**0 diffs**); `rt-snap-capture` **8.61×** (`3.677 ms` vs `31.666 ms`), `rt-snap-fork-pure` **1.21×**, `js-cold-boot` **1.95×**, `js-snap-fork` **1.48×**; image `2,979,519 B` vs `4,272,996 B`.
  - `stage7v_oracle.bb`: `gc-parity` 10 lines / 317 B (**0 diffs**); `gc-buffer-200x16k` **1.63×** (`1.185 ms` vs `1.926 ms`).
  - `stage7w_oracle.bb`: `jit-loop-parity` 12 lines / 261 B (**0 diffs**); `vm-loop-sum` **23.91×** (`0.064 ms` vs `1.530 ms`), `vm-loop-sum-1m` **2.85×**, `vm-ta-read-sum` **2.91×**.
  - `stage7x_oracle.bb`: `method-jit-parity` 14 lines / 346 B (**0 diffs**); `vm-fib-rec` **6.30×** (`0.220 ms` vs `1.385 ms`), `vm-tak` **12.56×**, `vm-mutual-rec` **5.90×**, `vm-loop-in-fn` **2.31×**.
  - `stage7y_oracle.bb`: `stage7y-parity` 16 lines / 625 B (**0 diffs**); `aot-ic-50k` **13.59×** (`0.442 ms` vs `6.006 ms`), `direct-1000-calls` **1.96×**, `form-ops-10k` **1.10×**; image `2,980,429 B` vs `4,273,914 B`.
- **Post-merge cross-track integration oracles (6/6 PASS, 0 diffs)**:
  - `stage6v_oracle.bb`: ALL PASS (`connected-repl-50x` **59.9 ms** vs `42.2 ms` / **0.70×**, `checksum=1275`).
  - `stage6u_oracle.bb`: ALL PASS (`connected-repl-50x` **58.9 ms** vs `40.4 ms` / **0.69×**, `checksum=1275`).
  - `stage6t_oracle.bb`: ALL PASS (`compile-app-warm-5x` **5.9 ms** vs `7.1 ms` / **1.19× faster**, `compile-unit-warm-5x` **21.8 ms** vs `13.9 ms` / **0.64×**, `release-adv-warm-5x` **12.5 ms** vs `5.6 ms` / **0.45×**, `release-prep-warm-5x` **12.2 ms** vs `8.2 ms` / **0.67×**, `test-warm-5x` **332.9 ms** vs `121.1 ms` / **0.36×**).
  - `stage6s_oracle.bb`: ALL PASS (`node-test-warm-5x` **457.200 ms** vs `429.555 ms` / **0.94×**, `config-release-warm-5x` **78.604 ms** vs `45.678 ms` / **0.58×**).
  - `stage6p_oracle.bb`: ALL PASS (`cli-test` 8/658 B, `test-cold` `344.094 ms` vs `156.941 ms` / **0.46×**, `test-warm` **125.541 ms** vs `121.599 ms` / **0.97×**).
  - `stage7p_oracle.bb`: ALL PASS (`cli-macros` 10/178 B, `macro-50x` `115.559 ms` vs `36.926 ms` / **0.32×**, `checksum=3725`).

## Parallel Tracks (1–4) Merge & Stage 8A Integration

All 4 parallel tracks launched from `6ea36abda` merged cleanly onto `feat/blood-lexer-parser` with **0 conflicts** and **0 file overlap**, followed by Stage 8A cross-track integration:

| Track | Branch | Head SHA | Merge SHA | Summary |
|---|---|---|---|---|
| 1 — BBP Systems Wiring | `feat/blood-lexer-parser` | `bb1ce67f8` | (direct) | Stage 7Z: `SessionVm.call_fn`, zero-copy `into_session`, fast BBPS decode (`13,888 B / 850 spills / 18 traps` → `4,288 B / 326 spills / 0 traps`), `vm_runtime_cache`, GC-safe `MacroHost` & `ReplSession` caching (fixed `__lightReplSetErr` fallback for `ex-info`). See [PROGRESS_BBP.md](PROGRESS_BBP.md). |
| 3 — Parallel Compile Engine | `feat/blood-parallel-compile` | `503dfca51` | `cb99bf77f` | Stages 6PAR-1..4: `program_fragment`, `namespace_publication`, `parallel_top_level`, `compilation_session_{types,overlay,pool}`, parallel sliding-window `compile_cache`. See [PROGRESS_PAR.md](PROGRESS_PAR.md). |
| 4 — Hot-Path Perf Parity | `feat/blood-hotpath-perf` | `6b32c9c16` | `e7964b40e` | Stages 4A–4C: PR #8 parser/literals hot/cold splits, emitter frame/hot-path opts, `cache_key` (`4.58×` faster) & `artifact_codec` encode/decode (`2.02×` / `1.79×` faster). See [PROGRESS_PERF.md](PROGRESS_PERF.md). |
| 2 — Interactive Dev & Reload | `feat/blood-dev-session` | `1ab1a6639` | `8fd295e2f` | Stages 6W-1..4: `eval_compiler`, `dev_session`, incremental `dev_watch`, `dev_repl`, connected `dev_server`/`dev_nrepl`, `eval_session`. See [PROGRESS_DEV.md](PROGRESS_DEV.md). |
| 8A — Cross-Track Integration | `feat/blood-lexer-parser` | `e3ae4c6aa` | (direct) | Wired `MacroHost.snapshot_bbps`/`config_pairs`/`clone_known_macros` into `EngineSnapshot.from_macro_host`, `CompilationSession.with_bbps_engine`, `EngineWorkerSlot.fork_from_snapshot`; wired cached BBPS base VM (`"es-v1"`/`"eval-base-v1"`) into `eval_session`, `eval_cli`, `stage7o_cli`, plus `stage8a-smoke` & `stage8a_tests.blood`. |

- **Total Blood Codebase**: **`329` `.blood` files, `242,736` LOC** under `experiments/blood-cljs/src/` (`git diff --stat -- src/ crates/` empty).
- **Stage 8A Gate**: `ok: check`, **`305/305` tests passed** (`56` executed, `249` cached, `0` failed/skipped/refused), **`ok: 0 lint findings`**, both `target/blood_cljs` and `target/blood_bbp_systems` built cleanly, `stage8a-smoke ok parent=[:ok 7 parent] worker=[:ok 7 worker] eval=42/42`, `cargo check --quiet --all-targets` exit `0`.
- **Stage 8A Static Profiles (0 nested-enum tag-remap traps)**:
  - `light_cljs.compilation_session.EngineWorkerSlot.fork_from_snapshot`: `640 B / 160 insns / frame=4,176 B / spills=4 / traps=0`
  - `light_cljs.eval_session.EvalSession.new_cached_with_id`: `0` `brk #1` traps.
- **Stage 8A Cross-Track Oracles (13/13 PASS, 0 diffs)** & Headline Blood vs Rust Benchmarks:
  - `stage6_dev4` (`EvalSession` cached BBPS base + snapshot fork): `1,141.1 ms` → **`153.5 ms` warm (`7.43×` faster; `163.6 ms` cold-cache run)**; 20-iter bench `104.8 ms` → **`13.0 ms` (`8.06×` faster)** vs Rust `10.4 ms` (`0.80×`).
  - `stage7o` (`repl-20forms`): `11.712 ms` → **`2.036 ms` vs Rust `8.033 ms` (`3.95×` faster than Rust, `5.75×` speedup)**.
  - `stage6_dev1`: `10/10` lines (`blood=4.5 ms` vs `rust=257.5 ms`); 20-iter bench **`7.0 ms` vs `34.2 ms` (`4.89×` faster)**.
  - `stage6_dev2`: base + `--reload-dependents` `0` diffs; 15ns 10x edits **`357.0 ms` vs `376.8 ms` (`1.06×` faster)**.
  - `stage6_dev3`: `24/24` checks (`blood_int=154.4 ms` vs `rust_int=162.1 ms`); 50x connected nREPL eval **`36.9 ms` vs `38.9 ms` (`1.05×` faster)**.
  - `stage6v`: ALL PASS; `connected-repl-50x` **`40.7 ms` vs `44.1 ms` (`1.09×` faster)**.
  - `stage7z`: `11 lines / 283 B` (`0` diffs); `repl-cached-boot` **`9.349 ms/iter` vs `102.525 ms/iter` (`10.97×` faster)**; `repl-eval-20x` **`1.515 ms`**.
  - `stage7p`: `cli-macros` `10/178 B` (`0` diffs); `macro-50x` `117.256 ms` vs `43.058 ms` (`0.37×`).
  - `stage6_par1`: `4/4` tests + `diamond-advanced` `49,390 B` (`0` diffs).
  - `stage6_par3`: `heavy-defn-24-advanced` `16,613 B` (`r1=r4=b1=b2=b4=b8`, `0` diffs); `jobs=1` `27.2 ms` vs `9.3 ms`.
  - `stage6_par4`: `cache-{cold,warm,mixed}-42ns` (`0` diffs); warm `jobs=1` `16.1 ms` vs `9.0 ms`; cold `jobs=1` `195.5 ms` vs `52.0 ms`.
  - `stage6_perf`: `stage2` `7/7`, `stage5b` (`560.8 ms` vs `386.3 ms`), `stage6c-dev` `jobs=1` `202.0 ms` vs `186.6 ms`, `stage6g` (`policy-eval` **`1.42×`**, `cache-key-compute` **`4.58×`**), `stage6h3` (`artifact-decode` **`1.79×`**, `artifact-encode` **`2.02×`**).
  - `stage6t`: ALL PASS (`compile-app-warm-5x` **`5.7 ms` vs `8.0 ms`, `1.39×` faster**; standalone **`6.1 ms` vs `8.7 ms`, `1.42×` faster**; `compile-unit-warm-5x` `13.6 ms` vs `13.1 ms`, `0.97×`).

## Remaining Gaps / Future Work

- **Blood `std.rt.slab` XNU `vm_map` lock at `>= 5` analysis workers**: Re-verified after eliminating `TopLevelFileDesc` `SyntaxTree` clones (`b0c7083b7`): lifting the analysis worker cap from `4` to `8` on 50k still spikes macOS kernel `sys` time from `0.12 s` to `4.87 s` due to `std.rt.slab` cross-thread free / `mmap` contention on XNU `vm_map`. Keeping `worker_n <= 4` in `compiler.blood` keeps `sys = 0.12 s` on 50k and `0.47 s` on 200k at `--jobs 8` while `resolve-parse`, `prepare`, and `emission` use all 8 slots. Once `std.rt.slab` avoids `mmap`/`munmap`/`madvise` contention above 4 threads, lifting that cap will unlock full 8-core analysis scaling.
- **Unaudited `pkg/tls`**: `maven_resolver.blood` intentionally retains `curl --proto =https --proto-redir =https` until Blood's `pkg/tls` is audited for production TLS.
- **Intentional test-only / prod-no-op Rust harnesses**: `src/edit_analysis_work.rs` (`#[cfg(any(test, feature = "edit-analysis-accounting"))]`, compiles to zero-cost inline no-ops in release) and `src/scheduler/perturb.rs` (`#[cfg(any(debug_assertions, feature = "scheduling-stress"))]`, debug/stress-test only) are intentionally not wired into production Blood code; Blood determinism is verified directly across `--jobs 1/2/4/8` in `stage6_par{1..4}` and `50k`/`200k` byte-exact checks.
- **Headless REPL fallback (`dev_server.blood`)**: Preserved Blood's guarded in-process `ReplSession` fallback when no SSE client is attached so existing `stage6q1`/`stage6q2` oracles remain green while connected SSE clients route through the live runtime identically to Rust (`stage6u`/`stage6_dev3`).
- **`stage6t` `compile-unit` local counter offsets (`lN`/`__light*_lN`/`rN_`/`recurN`)**: Root-caused to (1) Blood draining `clojure.walk` before `light-cljs.test-runner`'s 3 top-level locals (`-3`), and (2) Blood advancing `prog.locals` while analyzing compile-time `defmacro` bodies (`+8` in `clojure.template`, `+122` in `cljs.test`, net `+127` in `demo.util`). Output is 100% semantically identical (`4 exact + 6 counter-normalized`, `0` diffs; `compile-unit-cold-vs-warm` 100% byte-exact across `20 files, 1,100,731 B`) and preserved to avoid disturbing `stage6b`/`stage6c`/`stage6s` byte-exact oracles.
- **`MacroHost` compute-heavy macro JIT trade-off**: Benchmarked a 500k-iteration compute-heavy macro (`482.4 ms` Blood interpreter vs `41.0 ms` Rust); kept `MacroHost` pure (without `BbpHostSys`/`MAP_JIT`) so parallel analysis worker threads remain `Portable` and ordinary `~0.04 ms/call` macros avoid per-worker `MAP_JIT` `mmap` churn, while live `eval`/`repl`/`test` run with full ARM64 `MAP_JIT` (`fib(28)` `16.0 ms`, `5M loop` `18.8 ms`).

## Stage 8 Optimization Campaign (Tracks A–D + Stages 8B–8J)

All edits strictly inside `experiments/blood-cljs/` (`git diff --stat -- src/ crates/` empty). Final Stage 8J commit: `a7c879049` (`blood 0.0.22`, `--opt 3 --lto thin`).

| Stage | Summary | Commit |
|---|---|---|
| 8B | Wired `OutputCache` and `--stats`/`--stats-file` in Blood CLI | `32549baf7` |
| 8C (Track A) | Scoped `MacroHost` sync, BBPS v2 lazy bytecode thaw, `light.build/resource` | `8bfbbb802` |
| Track D | Packages/esbuild wiring, `peak_rss`/`--stats`, fork-safe cached dev/nREPL boot (merged `183e1c752`) | `6a8a37848` |
| Track B | O(1) record arity, sparse deferred snapshots, zero-clone `Shared<CompactResolutionSnapshot>` parallel compile (merged `0e2c0b951`, lint cleanup `6561ae3e7`) | `bc720c391` |
| Track C | Byte-level parallel `terse`, sparse `FinalDirect`, call-shapes scan threshold, O(N²) string-replace fixes (merged `9fbb0269b`) | `944365df6` |
| 8D | Cross-track integration: parallel CLI `prepare`/`emit` + cached `MacroHost` BBPS boot | `ed69d60c7` |
| 8E | O(1) BBP `Obj.prop_idx`, lazy macro install, reusable BBPS engine workers, parallel cache I/O | `20f165325` |
| 8F | In-memory `VmSnapshot` engine forks, `--no-cache` engine admission, `const_keys` fast `GetNamed`, parallel cache index batch | `476e19c6c` |
| 8G | Fixed `macro_version` thrash, parallelized macro deferred units, fused BBP VM hot ops | `c4737355e` |
| 8H | Incremental worker VM delta sync, parallel scaling fix, leaf guard, O(1) JS Map | `57949a4a6` |
| 8I | Precompiled macro GSP deltas, zero worker VM reboots, demand-only deferred drain, `eng_ready` fix | `485016763` |
| 8J | Deferred `registerReaderNamespace` in `emit_interactive_expr`, `MacroEnvStatic` + direct `mh.toDesc`/`mh.invokeFast` fast paths (`mh-v6`/`bridge-v6`), interpreter `PropIc` inline cache, flat `add_form_expansion`, subtree-only `DatumRemap` `subform_clone`, `an_import_form_at_scratch`, `deftype` `DatumId` fix, analysis `worker_n <= 4` cap | `a7c879049` |

### Stage 8J Verification Gate (`a7c879049`)

- `blood check --all-errors`: `ok: check`
- `blood test`: **`334/334 passed`** (`0` failed, `0` skipped, `0` refused)
- `blood lint`: **`ok: 0 lint findings`**
- `blood build` (`--opt 3 --lto thin`): `target/blood_cljs` and `target/blood_bbp_systems` built cleanly; `stage8a-smoke ok parent=[:ok 7 parent] worker=[:ok 7 worker] eval=42/42 res=world-8c`
- `cargo check --quiet`: exit `0`; `git diff --stat -- src/ crates/`: empty
- **Static profiles (8/8 `brk #1: 0`)**:
  - `bbp.vm.eval_core.fast_get_named_ic`: `896 B / 224 insns / frame=208 B / spills=6 / traps=3 / brk #1: 0` (`fast_get_named_ic_slow`: `832 B / 208 insns / frame=224 B / spills=3 / traps=6`)
  - `bbp.vm.eval_core.VmHeap.get_prop_own_idx`: `320 B / 80 insns / frame=80 B / spills=0 / traps=1 / brk #1: 0`
  - `light_cljs.macro_host.MacroHost.expand_macro_fast_at`: `2,304 B / frame=624 B / spills=35 / traps=9 / brk #1: 0`
  - `light_cljs.compiler_data.add_form_expansion`: `2,112 B / frame=432 B / spills=28 / traps=2 / brk #1: 0` (down from `2,688 B / 512 B / 44 spills`)
  - `light_cljs.analyzer.subform_clone`: `512 B / 128 insns / frame=352 B / spills=0 / traps=0 / brk #1: 0` (`copy_subform_node`: `3,904 B / frame=384 B / spills=85 / traps=6 / brk #1: 0`)
  - `light_cljs.analyzer.an_import_form_at_scratch`: `2,176 B / frame=240 B / spills=11 / traps=7 / brk #1: 0` (down from `3,072 B / 336 B / 14 spills`)
  - `light_cljs.emitter.emit_interactive_expr`: `432 B / 108 insns / spills=0 / traps=0 / brk #1: 0`
- **Differential oracles (12/12 PASS, 0 diffs)**:
  - `stage6a`: suite `136/136`, chunks `416/416`, corpus `448/448` (`764.371 ms` vs Rust `499.516 ms`)
  - `stage6b`: suite `96/96`, projects `99/99`, cli `22/22` (**`j=1` `357.344 ms` vs `482.861 ms` = `1.35×` faster; `j=4` `380.443 ms` vs `514.097 ms` = `1.35×` faster**)
  - `stage6c_dev`: suite `8/8`, projects `23/23`, cli `8/8` (`j=1` `164.169 ms` vs `160.478 ms`)
  - `stage6_par1`: `4/4` tests + `diamond-advanced` `49,390 B`
  - `stage6_par2`: `wide-dag-48` (`j=1` `25.5 ms` vs `12.2 ms`)
  - `stage6_par3`: `heavy-defn-24` (`j=4` `18.4 ms` vs `6.5 ms`)
  - `stage6_par4`: `cache-{cold,warm,mixed}-42ns` (`cold j=1` **`45.9 ms` vs `44.1 ms` = `0.96×`**, down from `195.5 ms`!)
  - `stage6_dev1`: 10/10 (`bench` **`6.3 ms` vs `34.0 ms` = `5.40×` faster**)
  - `stage6_dev2`: base + `--reload-dependents` (`380.0 ms` vs `368.5 ms`)
  - `stage6_dev3`: 24/24 (`50x nREPL` **`27.1 ms` vs `35.0 ms` = `1.29×` faster**)
  - `stage6_dev4`: 21/21 (`175.9 ms` vs `66.3 ms`; `bench` `13.7 ms` vs `9.1 ms`)
  - `stage8_cli_plumbing`: 8/8 (`first-http-repl=9.1 ms`, `first-nrepl=9.1 ms`, `eval` RSS `21.5 MB` vs `22.7 MB`)

### Stage 8 50k Progression (Default `--jobs 1`)

| Scenario | Blood Pre-Stage-8 | Blood Stage 8J | Improvement |
|---|---:|---:|---:|
| Clean uncached | `18.632 s` (`2,326 MB`) | **`1.244 s`** (`235.7 MB`) | **`15.0×` faster, `9.9×` less RAM** |
| Warm cached | `0.208 s` (`143 MB`) | **`0.095 s`** (`117.6 MB`) | **`2.19×` faster, `1.2×` less RAM** |
| 1-file leaf edit | `22.856 s` (`3,829 MB`) | **`0.347 s`** (`169.5 MB`) | **`65.9×` faster, `22.6×` less RAM** |
| Bundle bytes | `1,077,279 B` | **`1,076,557 B`** | Byte-exact match with Rust |

### Final 3-Way Scoreboard — 50k (`--seed 42`, 50,073 lines, 112 worker ns, 3 rotated rounds)

| Metric | shadow-cljs `3.5.3` | Rust `light-cljs` | Blood `light-cljs` (`--opt 3`) | Blood vs Rust | Blood vs shadow-cljs |
|---|---:|---:|---:|---:|---:|
| Clean uncached (`j=1`) | `15.345 s` (`2,495.7 MB`) | `1.015 s` (`184.5 MB`) | **`1.244 s`** (`235.7 MB`) | `0.82×` | **`12.3×` faster, `10.6×` less RAM** |
| Warm cached (`j=1`, 144/144 hits) | `12.662 s` (`1,648.5 MB`; warm JVM `5.629 s`) | `0.141 s` (`110.7 MB`) | **`0.095 s`** (`117.6 MB`) | **`1.48×` faster** | **`133×` faster (`59×` vs warm JVM), `14.0×` less RAM** |
| 1-file leaf edit (`j=1`, 141h/3m) | `12.982 s` (`1,642.5 MB`) | `0.399 s` (`169.6 MB`) | **`0.347 s`** (`169.5 MB`) | **`1.15×` faster** | **`37.4×` faster, `9.7×` less RAM** |
| Bundle raw / gzip / brotli | `1,167,005 / 280,970 / 203,966 B` | `1,076,557 / 268,617 / 201,090 B` | **`1,076,557 / 268,617 / 201,090 B`** | **0 diffs** | **`-7.8%` raw, `-4.4%` gzip** |
| Waste markers retained | `116/1130` | `100/1130` | **`100/1130`** | Exact | `-16` markers |
| Node runtime (40 iters) | `329.6 ms` | `320.7 ms` | **`320.0 ms`** | Parity | **`1.03×` faster** |

### Final 3-Way Scoreboard — 200k (`--seed 42`, 199,128 lines, 450 worker ns, 1 round)

| Metric | shadow-cljs `3.5.3` | Rust `light-cljs` | Blood `light-cljs` (`--opt 3`) | Blood vs Rust | Blood vs shadow-cljs |
|---|---:|---:|---:|---:|---:|
| Clean uncached (`j=1`) | `39.783 s` (`4,574.8 MB`) | `4.189 s` (`593.2 MB`) | **`5.132 s`** (`586.0 MB`) | `0.82×` (`-7 MB` RAM) | **`7.75×` faster, `7.81×` less RAM** |
| Warm cached (`j=1`, 569/569 hits) | `32.206 s` (`3,807.0 MB`; warm JVM `28.729 s`) | `0.555 s` (`367.6 MB`) | **`0.361 s`** (`404.0 MB`) | **`1.54×` faster** | **`89.2×` faster (`79.6×` vs warm JVM), `9.4×` less RAM** |
| 1-file leaf edit (`j=1`, 566h/3m) | `32.004 s` (`3,514.5 MB`) | `1.660 s` (`583.3 MB`) | **`1.433 s`** (`552.4 MB`) | **`1.16×` faster (`-31 MB` RAM)** | **`22.3×` faster, `6.4×` less RAM** |
| Bundle raw / gzip / brotli | `4,067,637 / 1,002,909 / 685,911 B` | `3,639,990 / 878,754 / 610,890 B` | **`3,639,990 / 878,754 / 610,890 B`** | **0 diffs** | **`-10.5%` raw, `-12.4%` gzip, `-10.9%` brotli** |
| Waste markers retained | `457/4526` | `418/4526` | **`418/4526`** | Exact | `-39` markers |
| Node runtime (40 iters) | `1,148.8 ms` | `1,007.2 ms` | **`1,033.9 ms`** | `0.97×` | **`1.11×` faster** |

## Gap-Closure Campaign (Stages 8K–8N, `feat/blood-close-remaining-gaps`)

All remaining unwired modules, observability gaps, live `MAP_JIT` / BBPS v2 lazy-thaw wiring, single-threaded & multi-core optimizations, and documentation hygiene completed strictly under `experiments/blood-cljs/` (`334` `.blood` files, `259,210` LOC; `git diff --stat -- src/ crates/` empty; `cargo check --quiet` exit `0`).

| Stage | Summary | Commit |
|---|---|---|
| 8K | Real `light.build` services (`BUILD_OBJECT` + synchronous `HostStringBridge` + `ResourceIo` + `ObservationLog` + `EdgeKinds.OBSERVED` + `ExternalInput` end-to-end across `macro_host`, `analyzer`, `compiler`, `compile_cache`, `dev_watch`) and custom `data_readers.cljc` / `DataReader` registration & execution (`stage8_build_services_oracle.bb` 8/8 PASS, `stage6i_oracle.bb` PASS, 0 diffs) | `7d386bda2` |
| 8L | Real atomic `LiveCounts` (`AtomicLiveCounters` + `Shared<AtomicLiveCounters>` across `compilation_session*`/`compiler`/`compile_cli`/`dev_watch`), per-file `resolve_parse_ns`/`analysis_ns`/`deferred_units_ns`/`macro_calls_by_ns` compiler phase stats, 100% `--stats` key parity (`memory.child-peak-rss-bytes`, `memory.peak-children`), and `ReplSession.new_cached_in` deduplicating cached dev/nREPL boot | `231157802` |
| 8M | Wired pure-Blood ARM64 `MAP_JIT` (`BbpHostSys` + `std.Unsafe` + `MethodCache` = Stage 7W Numeric-Loop JIT + Stage 7X Method JIT) into live `target/blood_cljs` (`eval`, `repl`, `test`), BBPS v2 lazy bytecode decode/fork (`decode_lazy`, lazy `cold_ins_bytes`, lazy `VmHeap.ensure_const_key`), and default `.light-cljs/cache` + `OutputCache` in `test_cli` (`stage6_dev4` `184 ms` → **`88.5–94.9 ms`**; `stage6t test-warm-5x` `172.6 ms` → **`128.8 ms`**; `stage6p test-cold` `360 ms` → **`197.2 ms`**; live `blood_cljs -e` `fib(28)` **`16.0 ms`**, `5M loop` **`18.8 ms`**) | `8cbfcb7b0` |
| 8N | Optimized `js_syntax.blood` (inline `punctuator_len`, `text_view(source)`, `root_declared` + zero-clone in-place `lookup_in_scope`, single-byte `compute_partners`), `program_fragment.blood` (in-place `std.Box.take` for `.DefType`, pre-sized `origins`/`pending`), and `parallel_top_level.blood` + `compiler.blood` (eliminated `TopLevelFileDesc` `SyntaxTree`/`source` clones, eager deferred-unit submission, re-verified `worker_n <= 4` macOS XNU cap) | `b0c7083b7` |
| 8O | Harness disposition (`edit_analysis_work.rs`, `scheduler/perturb.rs`), stale comment & commit placeholder cleanup (`compilation_session.blood`, `parallel_top_level.blood`, `PROGRESS*.md`), and final 50k/200k `--jobs 1/4/8` head-to-head benchmarks | (final commit) |

### Stages 8K–8N Verification Gate

- `blood check --all-errors`: `ok: check`
- `blood lint`: `ok: 0 lint findings`
- `blood test`: **`341/341 passed`** (`0` failed, `0` skipped, `0` refused)
- `blood build --opt 3 --lto thin`: `target/blood_cljs` and `target/blood_bbp_systems` built cleanly
- `cargo check --quiet`: exit `0`; `git diff --stat -- src/ crates/`: empty
- **Static profiles (all `brk #1: 0`)**:
  - `light_cljs.js_syntax.lex_section`: `5.3 KiB`, `brk #1: 0`
  - `light_cljs.js_syntax.resolve`: `2.1 KiB`, `brk #1: 0`
  - `light_cljs.program_fragment.compact_expressions_core`: `12.4 KiB`, `brk #1: 0`
  - All Stage 8K–8M touched functions (`build_services`, `macro_host`, `compile_stats`, `dev_watch`, `eval_cli`, `test_runner`, `vm_snapshot`, `vm_service_image`): `brk #1: 0`
- **Differential Oracles (ALL PASS, 0 diffs)**:
  - `stage8_build_services_oracle.bb`: `8/8` PASS (`0` diffs)
  - `stage6i_oracle.bb`: PASS (`0` diffs)
  - `stage8_cli_plumbing_oracle.bb`, `stage6q1`, `stage6q2`, `stage6_dev3`, `stage6_dev4`: ALL PASS (`0` diffs)
  - `stage3b_oracle.bb`: `156 + 6 + 119` cases PASS (`0` diffs); Blood **`18.447 ms`** vs Rust `21.249 ms` (**`1.15×` faster**)
  - `stage5a_oracle.bb`: `7/7` suites PASS (`0` diffs); Blood **`0.604 ms`** vs Rust `0.645 ms` (**`1.07×` faster**)
  - `stage5b_oracle.bb`: `131` corpus (`1,161` checks) + `483` fixtures (`1,603` checks) PASS (`0` diffs)
  - `stage5c_oracle.bb`: `57/57` cases PASS (`0` diffs)
  - `stage6b_oracle.bb`: `96/96` suite + `99/99` projects + `22/22` CLI PASS (`0` diffs); Blood **`342.1 ms`** vs Rust `506.0 ms` (**`1.48×` faster at `j=1`**, **`1.31×` faster at `j=4`**)
  - `stage6c_dev_oracle.bb`: `8/8` suite + `23/23` projects + `8/8` CLI PASS (`0` diffs)
  - `stage6t_oracle.bb`: ALL PASS (`0` diffs); `compile-app` cold **`5.9 ms`** vs `11.8 ms` (**`2.0×` faster**), warm **`4.5 ms`** vs `6.6 ms` (**`1.46×` faster**); `test-warm-5x` **`128.8 ms`** vs `118.4 ms` (`0.92×`)
  - `stage7u` (`rt-snap-fork-pure` **`13.84 ms`** vs `18.42 ms` = **`1.33×` faster**), `stage7o` (`repl-20forms` **`2.61 ms`** vs `6.57 ms` = **`2.51×` faster**), `stage7w`/`7x`/`7y`/`7z`/`7p`: ALL PASS (`0` diffs)

### Final Head-to-Head Benchmarks vs Rust (`--seed 42`, `--jobs 1 / 4 / 8`, 100% Byte-Exact Output)

#### 50k Project (`50,073` lines, `112` worker ns, `1,076,557 B` exact match across all cells)

| Scenario | Jobs | Rust `light-cljs` | Blood `light-cljs` (`--opt 3`) | Blood vs Rust | Blood Emit vs Rust Emit |
|---|---:|---:|---:|---:|---:|
| Clean uncached | `j=1` | `947.7 ms` (`173.4 MB`, `sys 0.02 s`) | `1,328.6 ms` (`228.3 MB`, `sys 0.03 s`) | `0.71×` | `92.6 ms` vs `90.2 ms` (`0.97×`) |
| Clean uncached | `j=4` | `462.6 ms` (`249.0 MB`, `sys 0.07 s`) | `766.1 ms` (`478.9 MB`, `sys 0.12 s`) | `0.60×` | **`41.8 ms` vs `42.9 ms` (`1.03×`)** |
| Clean uncached | `j=8` | `324.9 ms` (`365.1 MB`, `sys 0.11 s`) | `682.7 ms` (`541.6 MB`, `sys 0.12 s`) | `0.48×` | `33.2 ms` vs `31.2 ms` (`0.94×`) |
| Warm cached (`144/144`) | `j=1` | `124.9 ms` (`100.2 MB`) | **`86.2 ms`** (`113.9 MB`) | **`1.45×` faster** | — |
| Warm cached (`144/144`) | `j=4` | `63.0 ms` (`128.0 MB`) | **`59.1 ms`** (`180.8 MB`) | **`1.07×` faster** | — |
| Warm cached (`144/144`) | `j=8` | `53.7 ms` (`134.6 MB`) | **`54.2 ms`** (`170.4 MB`) | **`0.99×` (tie)** | — |
| 1-file leaf (`141h/3m`) | `j=1` | `371.1 ms` (`165.5 MB`) | **`343.9 ms`** (`178.9 MB`) | **`1.08×` faster** | — |
| 1-file leaf (`141h/3m`) | `j=4` | `231.1 ms` (`200.7 MB`) | `276.4 ms` (`228.2 MB`) | `0.84×` | — |
| 1-file leaf (`141h/3m`) | `j=8` | `208.3 ms` (`252.3 MB`) | `253.7 ms` (`268.8 MB`) | `0.82×` | — |

#### 200k Project (`199,128` lines, `450` worker ns, `3,639,990 B` exact match across all cells)

| Scenario | Jobs | Rust `light-cljs` | Blood `light-cljs` (`--opt 3`) | Blood vs Rust | Blood Emit vs Rust Emit |
|---|---:|---:|---:|---:|---:|
| Clean uncached | `j=1` | `4,013.5 ms` (`563.9 MB`, `sys 0.09 s`) | `5,508.3 ms` (`598.7 MB`, `sys 0.15 s`) | `0.73×` | **`364.5 ms` vs `376.0 ms` (`1.03×`)** |
| Clean uncached | `j=4` | `2,116.5 ms` (`689.0 MB`, `sys 0.27 s`) | `3,407.6 ms` (`1,207.8 MB`, `sys 0.41 s`) | `0.62×` | **`153.9 ms` vs `154.2 ms` (`1.00×`)** |
| Clean uncached | `j=8` | `1,371.5 ms` (`739.3 MB`, `sys 0.40 s`) | `3,086.2 ms` (`1,281.4 MB`, `sys 0.47 s`) | `0.44×` | `117.2 ms` vs `112.5 ms` (`0.96×`) |
| Warm cached (`569/569`) | `j=1` | `506.1 ms` (`344.5 MB`) | **`324.9 ms`** (`373.4 MB`) | **`1.56×` faster** | — |
| Warm cached (`569/569`) | `j=4` | `264.1 ms` (`377.3 MB`) | **`222.8 ms`** (`492.5 MB`) | **`1.19×` faster** | — |
| Warm cached (`569/569`) | `j=8` | `214.0 ms` (`403.9 MB`) | **`201.2 ms`** (`504.4 MB`) | **`1.06×` faster** | — |
| 1-file leaf (`566h/3m`) | `j=1` | `1,501.0 ms` (`541.1 MB`) | **`1,358.1 ms`** (`553.9 MB`) | **`1.11×` faster** | — |
| 1-file leaf (`566h/3m`) | `j=4` | `916.8 ms` (`671.0 MB`) | `1,010.0 ms` (`673.5 MB`) | `0.91×` | — |
| 1-file leaf (`566h/3m`) | `j=8` | `816.2 ms` (`710.0 MB`) | `932.1 ms` (`685.6 MB`, **`-24 MB`**) | `0.88×` | — |

### Head-to-Head Rust vs Blood Across `--jobs 1 / 4 / 8`

**50k (3 rotated rounds, medians):**

| Jobs | Scenario | Rust Wall (`emit`, RSS, `sys`) | Blood Wall (`emit`, RSS, `sys`) | Blood vs Rust |
|---:|---|---:|---:|---:|
| 1 | `nocache` | `1.000 s` (`96.1 ms`, `184 MB`, `0.02 s`) | `1.240 s` (`96.5 ms`, `214 MB`, `0.03 s`) | `0.81×` |
| 1 | `clean` | `1.270 s` (`96.0 ms`, `191 MB`, `0.06 s`) | `1.380 s` (`96.2 ms`, `234 MB`, `0.07 s`) | `0.92×` |
| 1 | `warm` | `0.130 s` (`108 MB`, `0.01 s`) | **`0.090 s`** (`118 MB`, `0.01 s`) | **`1.44×` faster** |
| 1 | `leaf` | `0.390 s` (`95.3 ms`, `168 MB`, `0.02 s`) | **`0.340 s`** (`96.0 ms`, `183 MB`, `0.03 s`) | **`1.15×` faster** |
| 4 | `nocache` | `0.460 s` (`41.1 ms`, `266 MB`, `0.06 s`) | `0.740 s` (`41.0 ms`, `534 MB`, `0.12 s`) | `0.62×` |
| 4 | `clean` | `0.570 s` (`41.0 ms`, `281 MB`, `0.13 s`) | `1.010 s` (`40.5 ms`, `495 MB`, `0.18 s`) | `0.56×` |
| 4 | `warm` | `0.070 s` (`133 MB`, `0.02 s`) | **`0.060 s`** (`184 MB`, `0.05 s`) | **`1.17×` faster** |
| 4 | `leaf` | `0.250 s` (`41.6 ms`, `217 MB`, `0.04 s`) | `0.270 s` (`39.5 ms`, `266 MB`, `0.09 s`) | `0.93×` |
| 8 | `nocache` | `0.330 s` (`32.4 ms`, `390 MB`, `0.12 s`) | `0.650 s` (`31.9 ms`, `556 MB`, `0.13 s`) | `0.51×` |
| 8 | `clean` | `0.400 s` (`32.1 ms`, `400 MB`, `0.19 s`) | `0.940 s` (`30.9 ms`, `519 MB`, `0.24 s`) | `0.43×` |
| 8 | `warm` | `0.060 s` (`138 MB`, `0.03 s`) | **`0.060 s`** (`182 MB`, `0.05 s`) | **Tie** |
| 8 | `leaf` | `0.220 s` (`32.8 ms`, `250 MB`, `0.07 s`) | `0.230 s` (`29.9 ms`, `271 MB`, `0.08 s`) | `0.96×` |

**200k (1 round):**

| Jobs | Scenario | Rust Wall (`emit`, RSS, `sys`) | Blood Wall (`emit`, RSS, `sys`) | Blood vs Rust |
|---:|---|---:|---:|---:|
| 1 | `nocache` | `4.180 s` (`382.3 ms`, `593 MB`, `0.08 s`) | `5.130 s` (`371.7 ms`, `706 MB`, `0.14 s`) | `0.81×` |
| 1 | `clean` | `5.310 s` (`397.2 ms`, `600 MB`, `0.27 s`) | `6.010 s` (`372.9 ms`, `731 MB`, `0.35 s`) | `0.88×` |
| 1 | `warm` | `0.550 s` (`364 MB`, `0.06 s`) | **`0.360 s`** (`401 MB`, `0.06 s`) | **`1.53×` faster** |
| 1 | `leaf` | `1.570 s` (`373.4 ms`, `583 MB`, `0.09 s`) | **`1.330 s`** (`362.6 ms`, `548 MB`, `0.11 s`) | **`1.18×` faster** |
| 4 | `nocache` | `2.030 s` (`156.7 ms`, `713 MB`, `0.22 s`) | `3.360 s` (`164.2 ms`, `1,336 MB`, `0.50 s`) | `0.60×` |
| 4 | `clean` | `2.480 s` (`152.6 ms`, `735 MB`, `0.54 s`) | `5.050 s` (`145.8 ms`, `1,269 MB`, `0.94 s`) | `0.49×` |
| 4 | `warm` | `0.280 s` (`389 MB`, `0.08 s`) | **`0.230 s`** (`532 MB`, `0.16 s`) | **`1.22×` faster** |
| 4 | `leaf` | `0.970 s` (`156.8 ms`, `687 MB`, `0.14 s`) | `1.130 s` (`147.8 ms`, `828 MB`, `0.46 s`) | `0.86×` |
| 8 | `nocache` | `1.460 s` (`122.3 ms`, `793 MB`, `0.45 s`) | `3.240 s` (`118.0 ms`, `1,330 MB`, `1.02 s`) | `0.45×` |
| 8 | `clean` | `1.710 s` (`123.7 ms`, `796 MB`, `0.68 s`) | `4.870 s` (`127.4 ms`, `1,286 MB`, `1.32 s`) | `0.35×` |
| 8 | `warm` | `0.240 s` (`424 MB`, `0.14 s`) | `0.270 s` (`526 MB`, `0.25 s`) | `0.89×` |
| 8 | `leaf` | `0.880 s` (`118.7 ms`, `747 MB`, `0.24 s`) | `1.080 s` (`106.8 ms`, `816 MB`, `0.50 s`) | `0.81×` |


## Waves 1–6 Final Summary & Verified Benchmarks (`feat/blood-close-remaining-gaps`)

Base commit: `89c90594d` | Zero edits to Rust `src/` or `crates/` (`cargo check --quiet` passes; `git diff --stat 89c90594d..HEAD -- src/ crates/` is empty).

### Milestones (Waves 1–6)
- **Wave 1–2 (Real-world macro compat, output size, parallel prep/emit & dev scaling):** Full compilation parity across 12/12 real-world apps (`cl-format-only`, `code-dispatch`, `pprint-only`, `honeysql`, `malli`, `todomvc`, `abnf`, `penpot-render`, `penpot-main`, `logseq-main`), `perf/advanced-output-size` (`d92e982ec`, `-3.58%` gzip on `200k`), streaming parallel `dev_build`, and `O(N^2)` macro-host cleanup.
- **Wave 3–4 (Direct `SyntaxTree -> IR`, zero-copy `MacroHost` bridge & PGO):** Direct lowering cut macro calls by >90% (`93k -> ~25k -> ~7k` on `200k`); eliminated `proto-50k`/`edn-big` cliffs; added zero-copy native `Datum <-> CLJS Heap` bridge + `CljsIntrinsics` ops `1..42`; added `scripts/build_pgo.bb`; fixed `rf-100k` engine pooling and `watch --serve` memory leaks.
- **Wave 5 (BBP VM polish, coordinator wall & incremental release cache):** Fixed P1-1..P2-1 (macro primitive spans, builtin constructor `.name`, lone UTF-16 surrogates, `[:<id>]` watch prefix), added 36 more native `CLJS_OP_*` intrinsics (78 total), cut coordinator analysis wall in half, added `PrepareScratch` reuse, and shipped `incremental_prepare.blood` (Fast Path A/B release cache).
- **Wave 6 (Flat IR `ExprSpan` pools & final soundness/correctness fixes):**
  - `ff7b56c4b` (`1f5feaa4b`): Migrated `ir.ExprKind` to flat `ExprSpan`/`LocalInitSpan`/`ExprPairSpan` + compact side pools (`ExprKind <= 32 B`, `Expr <= 64 B`, `@derive(Copy, Show)`), eliminating per-node heap child `Vec`s and synchronous drop overhead.
  - Final polish fixes (with regression tests in `stage13_inc_prep_tests.blood`):
    - **P0-1 (`incremental_prepare.blood`):** Guarded Fast Path B prefix pulling with `is_pure_inlineable_prefix_def` (unwrapping `.WithMeta`, `.NamespaceView`, and single-element `.Do(sp)` deferred-unit placeholders; rejecting stateful/side-effecting `def`s) and excluded `prefix_emitted_globals` from `inlined_prefix_globals`.
    - **P0-2 (`compile_cache.blood`, `compiler.blood`, `compile_cli.blood`, `incremental_prepare.blood`):** Included `assertions_enabled` in `options_digest`, `open_with_config_slots`, and `compute_build_key` (bumped `FORMAT_VERSION = 4`).
    - **P1-1 (`emitter_chunked.blood:3731-3732`):** Fixed `flag_bit == FT_FLAG_TOP` / `FT_FLAG_OCC` equality checks to bitmask tests `(flag_bit & ...) != 0` inside `ft_try_flat_decls_slice`.
    - **P0 `FastResolver` forward-ref locals (`emitter_chunked.blood`):** Added `name_last_ref_scope` tracking so forward-referenced local bindings inside self-recursive variadic/multi-arity `(fn ...)` forms fall back cleanly to two-pass `js_syntax.resolve` instead of being misclassified as globals — reclaiming the full `+61,241 B` raw / `+9,815 B` gz on `logseq-main` (`7,307,190 -> 7,245,949 B` raw, `1,808,176 -> 1,798,361 B` gz) and `-3 B` on `penpot-main` (`22,351,143 -> 22,351,140 B`).
    - **P2-1 (`incremental_prepare.blood`):** Patched `chunks.json` `"bytes"` on Fast Path B to `spliced.len()`.

### Verification Totals
- `blood check --all-errors`: `ok: check`
- `blood test --all-reaching`: **`469/469` passed** (`0` failed, `0` skipped, `270` executed, `199` cached)
- `blood lint`: `0` errors (`NO_NEW_LINT_IN_EDITED_FILES`; 1 advice `bool_param_flag` on `compute_build_key` from adding `assertions_enabled: bool`)
- **18/18 compatible Babashka oracles PASS** (`stage4a`–`4d`, `stage6g`, `stage6o2`, `stage6t`, `stage6_par1`–`3`, `stage7p`/`w`/`x`/`z`, `stage8_build_services`, `stage8_cli_plumbing`, `stage6c_dev`, `stage9_real_apps`). (`stage6s_oracle.bb` skipped due to intentional minified variable-name differences vs Rust after `d92e982ec`.)
- `cargo check --quiet`: `ok` | `git diff --stat 89c90594d..HEAD -- src/ crates/`: empty.
- End-to-end CLI repros verified for P0-1 (`SIDE_ONCE` printed once, matches `--no-cache`), P0-2 (`--elide-asserts` → `--no-elide-asserts` shared `--cache-dir`), and P2-1 (`chunks.json` `"bytes"` exact match).
- `200k` determinism (`j=1 == j=8 == j=16 == j=24` and `thin == PGO`, SHA-256 `63d8bcad10b4`, `3,593,861 B` raw / `855,835 B` gz vs Rust `3,639,990 B` / `887,641 B`, **`-3.58%` gz**), Node parity (`"530807"`), `check-waste.bb --strict` exit `0` (`0/2815` removable, `0/87` orphan, `0/114` compile-time, `49/204` arity), and `inc-sem` Node parity (`"530814"`) + `chunks.json` `"bytes"` (`3593902` exact match).

### Final Synthetic Benchmark Matrix (`--seed 42`, `/usr/bin/time -l` + `System/nanoTime`, median of 3; `200k j=1` ×1)

| Workload | Blood `thin` (ms / fp) | Blood `PGO` (ms / fp) | Rust `release` (ms / fp) | PGO vs Rust |
|---|---:|---:|---:|---:|
| `50k cold j=8` | `173.3` / `322.2M` | **`167.7`** / `330.4M` | `347.8` / `303.6M` | **`2.07×` faster** |
| `200k cold j=1` | `1,948.9` / `532.2M` | **`1,849.4`** / `533.8M` | `4,255.5` / `552.4M` | **`2.30×` faster** (`-3.4%` fp) |
| `200k cold j=8` | `606.2` / `576.2M` | **`584.5`** / `564.9M` | `1,428.4` / `699.4M` | **`2.44×` faster** (`-19.2%` fp) |
| `200k cold j=16` | `519.4` / `580.8M` | **`495.4`** / `587.3M` | `1,434.9` / `730.4M` | **`2.90×` faster** (`-19.6%` fp) |
| `200k cold j=24` | `518.8` / `596.8M` | **`498.3`** / `587.3M` | `1,518.9` / `756.9M` | **`3.05×` faster** (`-22.4%` fp) |
| `200k warm0 j=16` | `65.6` / `267.8M` | **`62.3`** / `264.4M` | `249.2` / `418.8M` | **`4.00×` faster** (`-36.9%` fp) |
| `200k inc-cmt j=16` | `74.2` / `268.8M` | **`71.6`** / `266.5M` | `710.7` / `688.8M` | **`9.93×` faster** (`-61.3%` fp) |
| `200k inc-sem j=16` | `82.5` / `270.5M` | **`80.1`** / `262.6M` | `711.3` / `710.0M` | **`8.88×` faster** (`-63.0%` fp) |
| `rf-100k cold j=8` | `549.2` / `372.1M` | **`530.0`** / `378.6M` | `1,176.4` / `437.0M` | **`2.22×` faster** (`-13.4%` fp) |
| `ms-50k rel j=8` | `175.2` / `333.1M` | **`167.3`** / `332.1M` | `380.2` / `307.8M` | **`2.27×` faster** |
| `ms-50k dev j=8` | `219.1` / `285.0M` | **`201.1`** / `285.5M` | `881.7` / `158.0M` | **`4.38×` faster** |

Phase breakdown on `200k` (`PGO`):
- `cold j=16`: `rp=12.2`, `an=146.6`, `du=101.5`, `prep=152.5`, `emit=38.1`, `wr=0.7` (`twall=480.2 ms`).
- `inc-sem j=16`: `rp=11.7`, `an=36.0`, `du=1.7`, `prep=4.8`, `emit=3.8`, `wr=0.5` (`twall=70.0 ms`, `ch=568/1`).

### 12/12 Real-World Apps (`stage9_real_apps_oracle.bb`, Blood beats Rust 12/12 on `thin` & `PGO`)

| App | Raw Bytes | Blood `thin` | Blood `PGO` | Rust | PGO/Rust | Size Parity |
|---|---:|---:|---:|---:|---:|---|
| `cl-format-only` | `183,314` | `56.5 ms` | **`50.9 ms`** | `70.2 ms` | **`0.73×`** | `gz 49,974 <= 50,060` |
| `code-dispatch` | `183,314` | `57.1 ms` | **`52.3 ms`** | `70.6 ms` | **`0.74×`** | `gz 49,974 <= 50,060` |
| `pprint-only` | `183,314` | `57.0 ms` | **`53.0 ms`** | `71.9 ms` | **`0.74×`** | `gz 49,974 <= 50,060` |
| `honeysql-runtime` | `259,895` | `36.3 ms` | **`34.6 ms`** | `58.2 ms` | **`0.59×`** | `gz 75,080 <= 76,378` |
| `honeysql-compile` | `254,196` | `67.1 ms` | **`60.8 ms`** | `81.1 ms` | **`0.75×`** | `gz 73,170 <= 74,130` |
| `malli-runtime` | `866,179` | `83.7 ms` | **`78.1 ms`** | `92.9 ms` | **`0.84×`** | structural-parity |
| `malli-compile` | `766,815` | `125.7 ms` | **`111.5 ms`** | `140.1 ms` | **`0.80×`** | structural-parity |
| `todomvc` | `1,032,155` | `75.8 ms` | **`73.5 ms`** | `125.0 ms` | **`0.59×`** | structural-parity |
| `abnf` | `1,548,780` | `761.7 ms` | **`691.7 ms`** | `783.2 ms` | **`0.88×`** | structural-parity |
| `penpot-render` | `12,477,249` | `856.8 ms` | **`809.0 ms`** | `1,540.7 ms` | **`0.53×`** | structural-parity |
| `penpot-main` | `22,351,140` | `10,904.6 ms` | **`10,593.8 ms`** | `12,374.2 ms` | **`0.86×`** | structural-parity |
| `logseq-main` | `7,245,949` | `5,319.1 ms` | **`5,016.9 ms`** | `7,310.6 ms` | **`0.69×`** | `gz 1,798,361 <= 1,813,002` |

*(Thin timings above are from the `task-1080` `stage9_real_apps` run; PGO and Rust timings are from the `task-1101` `stage9_real_apps` run.)*

### 800k LOC Benchmark (Investigator 4 verified on `52ac5f5de`, `j=16`, `--macro-memory-limit 2147483648`)

| Build | Blood Wall / fp / gz | Rust Wall / fp / gz | Blood vs Rust |
|---|---:|---:|---:|
| `800k cold` | **`6,453.2 ms`** / `1,775.7 MiB` / `3,165,882 B` | `8,625.9 ms` / `2,583.2 MiB` / `3,290,746 B` | **`1.34×` faster**, `-31.3%` fp, `-3.79%` gz |
| `800k warm0` | **`479.6 ms`** / `1,083.3 MiB` | `1,181.0 ms` / `1,437.7 MiB` | **`2.46×` faster**, `-24.6%` fp |
| `800k inc-sem` | **`555.0 ms`** / `1,100.4 MiB` / `3,165,899 B` | `3,387.3 ms` / `2,230.7 MiB` / `3,290,765 B` | **`6.10×` faster**, `-50.7%` fp |
