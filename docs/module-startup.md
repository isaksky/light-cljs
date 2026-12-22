# Namespace loading, startup and JavaScript exports

A build loads namespaces for their effects, in dependency order. All top-level
forms have statement context, including the last one. Reordering independent
pure definitions cannot change the public API or select a function to call.

One module describes three independent operations.

- `:entries [app.setup]` loads namespaces, in the given order subject to requires.
- `:init-fn app.main/init` includes its namespace and calls the function with
  zero arguments once after loading. Its return value is discarded.
- `:exports {add math.core/add default math.core/calculate}` includes the
  named namespaces and publishes those values to ESM consumers. The keys
  are JavaScript names. A default export requires an explicit `default` key.

The corresponding flags work with `compile`, `watch` and `release`.

```sh
light-cljs watch --init-fn app.main/start --source-paths examples/dev --out-dir /tmp/dev --serve 9630
light-cljs release --export start=app.main/start --source-paths examples/features --out-dir /tmp/features
```

The first explicit entry, otherwise the initializer namespace, otherwise the
first exported namespace names the startup file and initial REPL namespace.
Repeated roots load once. Lazy targets stay lazy unless statically required
or selected by the module. Single-file builds load their resident sources
before calling init. Chunked builds call it after the eager sources.

| Mode | Contract |
| --- | --- |
| REPL, scripts, -e, standalone compilation | Evaluate expressions and preserve the evaluation result. |
| -m | Call the requested function with command-line arguments. |
| Playground and expression-oriented embedding APIs | Evaluate source with namespace dependencies and return the requested entry expression result. |
| compile / release to stdout | Execute effects and optional init. Use --esm to publish exports. |
| release directory | ESM startup and lazy chunks. Importing startup is sufficient. |
| compile directory / watch | index.js loads packages and units, then calls init. The readiness promise reports load errors. Reload runs lifecycle hooks and changed units only. A full page load starts a new application. |

A dev build with exports also writes `index.mjs`. Importing it loads the
same build as `index.js`, waits for successful startup and exposes live
bindings refreshed when a unit is replaced. Release exports capture the
values after initialization. Split output can also contain private exports
used by the other chunks. These names may change between builds.

The compiler lowers initialization to an ordinary call so the optimizer sees
its arity and can inline it. Exported bindings escape to external callers and
must retain their callable arities. `ApplicationOptions::exports` keeps
additional bindings reachable without publishing JavaScript names. The public names are emission data, separate from
the optimizer's retention roots and private inter-chunk imports. Namespace
artifacts can be shared across module plans. Whole-output reuse requires
the same ordered roots, initializer, and public names and bindings.
