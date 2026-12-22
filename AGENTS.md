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

For big-boy-pants-js (bbp) work, the Goose JavaScript runtime, including its
Rust exporter, the compiler adapters in `src/goose/` and their tests, read
[the bbp instructions](crates/big-boy-pants-js/AGENTS.md).
