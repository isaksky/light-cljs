# Glossary

Plain names for things that come up in reports, benchmarks and pellets.

## Builds

light-cljs runs ClojureScript macros by executing JavaScript while it
compiles.

- The **BBP build** is the default native build. It uses big-boy-pants-js (BBP)
  for macros, compiler data readers, scripts, interactive sessions and `light-cljs test`.
- The **V8 build** is an optional native build for comparison. Build with
  `--no-default-features --features v8-macros` to use V8 for the same tasks.
- **No-engine build**: embeds no JavaScript engine. Build with
  `--no-default-features`. The WebAssembly compiler is also a no-engine build.
  An embedder can provide a `ScriptHost` for macros in clean compilations.
- **QuickJS reference**: a label in historical measurements. QuickJS and the
  experimental Pants build were removed from light-cljs in November 2026.

## Measurements

- **N threads**: how many threads compile in parallel (the `--jobs N`
  option).
- **Clean build**: a build with no cache (`--no-cache`).
- **Rebuild, nothing changed**: a second build with the cache filled and no
  source changes.
- **Rebuild after a one-file edit**: the same, after changing one source file
  that nothing else depends on (formerly "leaf edit").
- **Peak memory** is the highest resident set size (RSS) during a build.
  For BBP, [`--stats`](evaluator.md#native-engines) reports compiler and child peaks separately.
  The peaks can occur at different times.
