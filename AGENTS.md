Use babashka (bb) instead of python wherever possible, especially for scripts you check in to this repository. Some scripts are already in python, but that is because I wrote this message too late. Try to use babashka from now on.

See [Why light-cljs exists](docs/rationale.md) for the reasoning behind these goals, the tradeoffs we accept, and what the benchmarks can tell us.

Some of our goals:

  - Lower memory than shadow-cljs
  - Lower build times (both cached and uncached)
  - Compressed `:advanced` output as small as or smaller than shadow-cljs on projects with 50,000 or more lines of source. Small apps with 5,000 to 10,000 lines are not the size optimization target.
  - As fast or faster output load times and steady state performance
  - Fewer things for application developers to reason about. User macros and application code both run as JavaScript, at different times.

Some of our non-goals:

- Full compatibility with ClojureScript and shadow-cljs. We want to avoid emulating the JVM or including the Google Closure Library.

## big-boy-pants-js (bbp)

The default native JavaScript runtime is the pure-Rust `#![no_std]` BBP engine:

- `crates/bbp-rt`: `#![no_std]` (no `alloc`) runtime primitives, `ArenaVec`, and host extern hooks.
- `crates/bbp-tables`: `#![no_std]` (no `alloc`) Unicode 17.0.0 and RegExp data tables.
- `crates/bbp-vm`: `#![no_std]` (no `alloc`) JavaScript bytecode compiler, interpreter, ARM64/x64 JIT emitter, snapshot/fork engine, and direct compiler session.
- `crates/bbp-host`: bounded `mmap` per-isolate arenas, OS shims, `MAP_JIT` executable page management, and the direct in-process host bridge.
- `src/goose/`: compiler adapter (`application.rs`, `direct_bridge.rs`, `bbw1.rs`, `services.js`, `intrinsics.js`).

Keep `crates/bbp-rt`, `crates/bbp-tables`, and `crates/bbp-vm` strictly `#![no_std]` with zero `alloc`. V8 remains available via `--no-default-features --features v8-macros` as the differential oracle.
