# Porting ClojureScript libraries to light-cljs

light-cljs does not aim to compile unmodified shadow-cljs projects. It omits
the Java Virtual Machine (JVM), the Google Closure Library (`goog.*`), and
Node package resolution in favor of a single JavaScript runtime, lower peak
memory, and faster builds. Opt-in `deps.edn` source library resolution (local
paths, pinned Git commits, and exact Maven Central / Clojars releases) runs in
Rust at the CLI boundary with no JVM, so libraries can be consumed and patched
with `.lcljs` overrides without copying upstream trees (section 8). In
particular:

- `.clj` files are never read, in any role.
- Macros run as JavaScript in the same namespace as runtime code, not in a
  separate JVM compilation pass.
- Legacy macro-import clauses (`:require-macros`, `:use-macros`,
  `:refer-macros`, `:include-macros`) are retired errors, including a namespace
  naming itself.
- Google Closure Library namespaces (`goog.string`, `goog.object`, `goog.dom`,
  and the like) are not bundled or synthesized.

To make a ClojureScript library or application compile under both upstream
ClojureScript and light-cljs, light-cljs provides three complementary
mechanisms (full specification in
[docs/compiler.md](compiler.md#source-resolution-and-two-file-namespaces)):

1. **`:lcljs` reader-conditional feature** (per form). In `.lcljs` and `.cljc`
   files, `#?` and `#?@` select the first branch in source order whose feature
   is `:lcljs`, `:cljs`, or `:default`. Place `:lcljs` before `:cljs` or
   `:default`.
2. **`.lcljs` file extension** (whole file). `foo.lcljs` is the light-cljs
   runtime half for namespace `foo`. Resolution searches `.lcljs` across every
   source root before trying `.cljs`, and when `foo.lcljs` exists, `foo.cljs`
   is not read at all. `.lcljs` files allow reader conditionals.
3. **Two-file namespaces.** When a namespace has both a runtime half
   (`foo.lcljs` or `foo.cljs`) and a sibling `foo.cljc`, light-cljs loads
   `foo.cljc` first as the compile-time half and then the runtime half, merged
   into one namespace.

**How this guide is verified:**

- **Automated in the default test suite:** `tests/compiler/porting_guide.rs`
  reads this Markdown file directly, extracts every fenced Clojure block,
  checks each documented `light-cljs compile` command against its case,
  compiles and runs them with `light-cljs` and Node, and asserts exact stdout,
  warning, and error lines (failing if any Clojure block in this file is
  uncovered).
  `tests/compiler/portable_example.rs` builds and runs
  [examples/portable](../examples/portable) with `light-cljs compile portable`,
  `light-cljs release portable`, and both `node` commands shown in section 5.
  `tests/source_deps/documented_examples.rs` and
  `tests/source_deps/compatibility_patch.rs` verify section 8's source-library
  workflows (local `:local/root`, pinned Git with `:git/tag` and `:deps/root`,
  Clojars/Maven compatibility patching with `.cljc` + `.lcljs` pairing,
  activation, exclusions, overrides, offline cache reuse, `light-cljs deps`
  tree inspection, and separately supplied npm packages) in clean temporary
  projects.
- **Verified against upstream ClojureScript 1.12.134 on 2026-12-05:** every
  portable pattern in sections 1–5 was run under ClojureScript `1.12.134`
  through `cljs.main` and Node (not shadow-cljs) via the opt-in test
  `tests/compiler/porting_guide.rs::upstream_clojurescript_1_12_134_matches_guide`
  (ignored by default so the default suite needs no JVM; run with
  `cargo test --test compiler porting_guide::upstream_clojurescript_1_12_134_matches_guide -- --ignored`).
- **Checked by hand on 2026-12-05:** the `clj-kondo v2026.04.15` commands on
  `examples/portable` and the editor configuration snippets in section 7 are
  not run by automated tests.

## 1. Macros in `foo.clj` beside `foo.cljs`

In upstream ClojureScript, a namespace often puts macros in `foo.clj` and
runtime code in `foo.cljs`, with a `(:require-macros [foo])` self-require in
`foo.cljs` so callers can import macros through ordinary `:require`. light-cljs
never reads `.clj` files and rejects `:require-macros` as a retired error, so
no single `.cljs` runtime file can satisfy both compilers: removing
`(:require-macros [foo])` breaks upstream ClojureScript, while keeping it fails
in light-cljs.

**What changes:**

1. Rename `foo.clj` to `foo.cljc`. If the macro body uses JVM-only code (such
   as `clojure.core/format` or Java interop), keep the original under `:clj`
   and add a JavaScript-compatible light-cljs version under `:lcljs`.
2. Leave `foo.cljs` unchanged (keeping `(:require-macros [foo])`) for upstream
   ClojureScript.
3. Add a sibling `foo.lcljs` without `:require-macros` as the light-cljs
   runtime half (or combine both halves into a single `.cljc` file as in
   section 2).

<!-- porting-case: id=pattern-1 entry=demo.main roots=src cljs-expect="HELLO, WORLD!" -->
```clojure
;; demo/greet.cljc (compile-time half)
(ns demo.greet)

#?(:clj
   (defmacro banner [who]
     `(demo.greet/shout ~(format "Hello, %s!" who)))
   :lcljs
   (defmacro banner [who]
     `(shout ~(str "Hello, " who "!"))))
```

```clojure
;; demo/greet.cljs (kept for upstream ClojureScript; never read by light-cljs)
(ns demo.greet
  (:require-macros [demo.greet]))

(defn shout [s]
  (.toUpperCase s))
```

```clojure
;; demo/greet.lcljs (runtime half read by light-cljs)
(ns demo.greet)

(defn shout [s]
  (.toUpperCase s))
```

```clojure
;; demo/main.cljs
(ns demo.main
  (:require [demo.greet :refer [banner]]))

(js/console.log (banner "world"))
```

```sh
light-cljs compile --entry demo.main --source-paths src | node
# HELLO, WORLD!
```
<!-- /porting-case -->

Upstream ClojureScript ignores `demo/greet.lcljs`, loads `demo/greet.cljs`
(whose `(:require-macros [demo.greet])` loads the `:clj` branch of
`demo/greet.cljc`), and prints `HELLO, WORLD!` (verified with ClojureScript
1.12.134 on 2026-12-05). light-cljs ignores `demo/greet.cljs`, loads
`demo/greet.cljc` first (selecting `:lcljs`) and then `demo/greet.lcljs` into
one namespace, and prints `HELLO, WORLD!`.

## 2. Macros in `#?(:clj (defmacro ...))`

Many portable `.cljc` libraries put their macros inside `#?(:clj (defmacro ...))`
so ClojureScript compiles them on the JVM while skipping them in the
JavaScript pass. light-cljs never reads `:clj` branches.

**What changes:**

1. Add an `:lcljs` branch for each macro that light-cljs should define.
2. Keep upstream ClojureScript's `:require-macros` self-require (including
   `:refer` for macros called unqualified inside the same namespace) guarded
   under `:cljs` after an empty `:lcljs` splice (`#?@(:lcljs [] :cljs [...])`),
   so upstream ClojureScript still resolves the macro while light-cljs sees no
   `:require-macros` clause.

<!-- porting-case: id=pattern-2 entry=demo.main roots=src cljs-expect="42" -->
```clojure
;; demo/macros.cljc
(ns demo.macros
  #?@(:lcljs []
      :cljs [(:require-macros [demo.macros :refer [twice]])]))

#?(:clj
   (defmacro twice [x]
     `(let [v# ~x] (+ v# v#)))
   :lcljs
   (defmacro twice [x]
     `(let [v# ~x] (+ v# v#))))

(defn scale [x]
  (twice x))
```

```clojure
;; demo/main.cljs
(ns demo.main
  (:require [demo.macros :as m]))

(js/console.log (m/scale 21))
```

```sh
light-cljs compile --entry demo.main --source-paths src | node
# 42
```
<!-- /porting-case -->

Both light-cljs and ClojureScript 1.12.134 (verified 2026-12-05) print `42`
with no warnings.

### Branch ordering

Reader conditionals select the **first** matching branch in source order among
`:lcljs`, `:cljs`, and `:default`. There is no ranking between them. If `:lcljs`
appears after `:cljs` or `:default`, it is never read, and `--warnings` (or a
dev/watch build) warns with the exact location:

<!-- porting-case: id=pattern-2-warn entry=demo.bad-order roots=src warnings=true -->
```clojure
;; demo/bad_order.cljc
(ns demo.bad-order)
(js/console.log #?(:cljs "cljs" :lcljs "light-cljs"))
```

```sh
light-cljs compile --warnings --entry demo.bad-order --source-paths src | node
# stderr:
# WARNING: /.../demo/bad_order.cljc:2:33: :lcljs reader conditional branch after :cljs is never read; place :lcljs before :cljs [unreachable-reader-branch] (bytes 52..58)
# stdout:
# cljs
```
<!-- /porting-case -->

## 3. `(:require-macros ...)` in a `.cljs` file

In light-cljs, ordinary `:require` imports both macros and runtime functions,
and `:require-macros`, `:use-macros`, `:refer-macros`, and `:include-macros`
are retired errors. Choose one of two options (both verified with light-cljs
and ClojureScript 1.12.134 on 2026-12-05):

### Option A: add a sibling `foo.lcljs`

Leave `foo.cljs` untouched for upstream ClojureScript and place a `foo.lcljs`
file beside it (or in an override source root) with the macro clause folded
into `:require` (or dropped if it was a self-require of a two-file namespace).
Because `.lcljs` beats `.cljs`, light-cljs never reads `foo.cljs`; upstream
ClojureScript ignores `foo.lcljs` and reads `foo.cljs` (printing `[upstream]`).

<!-- porting-case: id=pattern-3a entry=demo.use roots=src cljs-expect="[upstream]" -->
```clojure
;; demo/m.cljc
(ns demo.m)
#?(:clj
   (defmacro wrap [x] `(str "[" ~x "]"))
   :lcljs
   (defmacro wrap [x] `(str "[" ~x "]")))

;; demo/use.cljs (kept for upstream ClojureScript; never read by light-cljs)
(ns demo.use
  (:require-macros [demo.m :refer [wrap]]))
(js/console.log (wrap "upstream"))

;; demo/use.lcljs (read by light-cljs)
(ns demo.use
  (:require [demo.m :refer [wrap]]))
(js/console.log (wrap "light-cljs"))
```

```sh
light-cljs compile --entry demo.use --source-paths src | node
# [light-cljs]
```
<!-- /porting-case -->

### Option B: convert `foo.cljs` to `foo.cljc`

When you prefer a single file, rename `foo.cljs` to `foo.cljc` and place the
light-cljs `:require` under `:lcljs` **before** the upstream `:cljs` clause
(both light-cljs and ClojureScript 1.12.134 print `[portable]`):

<!-- porting-case: id=pattern-3b entry=demo.use roots=src cljs-expect="[portable]" -->
```clojure
;; demo/m.cljc
(ns demo.m)
#?(:clj
   (defmacro wrap [x] `(str "[" ~x "]"))
   :lcljs
   (defmacro wrap [x] `(str "[" ~x "]")))

;; demo/use.cljc
(ns demo.use
  #?(:lcljs (:require [demo.m :refer [wrap]])
     :cljs (:require-macros [demo.m :refer [wrap]])))

(js/console.log (wrap "portable"))
```

```sh
light-cljs compile --entry demo.use --source-paths src | node
# [portable]
```
<!-- /porting-case -->

## 4. Google Closure Library (`goog.*`) calls

light-cljs provides no Google Closure Library implementation. Replace Closure
calls with standard JavaScript or Web APIs either per form or for a whole file
(both verified with light-cljs and ClojureScript 1.12.134 on 2026-12-05).

### Per form: an `:lcljs` branch before `:cljs`

Guard both the `goog.*` require and the call site with `#?(:lcljs ... :cljs ...)`
so light-cljs selects standard JavaScript while upstream ClojureScript keeps
using Closure:

<!-- porting-case: id=pattern-4-form entry=demo.pad roots=src cljs-expect="07:42" -->
```clojure
;; demo/pad.cljc
(ns demo.pad
  #?(:lcljs (:require)
     :cljs (:require [goog.string :as gstring]
                     [goog.string.format])))

(defn pad2 [n]
  #?(:clj (format "%02d" n)
     :lcljs (.padStart (str n) 2 "0")
     :cljs (gstring/format "%02d" n)))

(js/console.log (str (pad2 7) ":" (pad2 42)))
```

```sh
light-cljs compile --entry demo.pad --source-paths src | node
# 07:42
```
<!-- /porting-case -->

### Whole file: a `.lcljs` replacement

When most of a `.cljs` file depends on Closure APIs, write a sibling `.lcljs`
file using standard JavaScript and leave the `.cljs` file untouched for
upstream ClojureScript:

<!-- porting-case: id=pattern-4-file entry=demo.main roots=src cljs-expect="aGk=" -->
```clojure
;; demo/encode.cljs (upstream ClojureScript; never read by light-cljs)
(ns demo.encode
  (:require [goog.crypt.base64 :as b64]))

(defn encode [s]
  (b64/encodeString s))

;; demo/encode.lcljs (read by light-cljs)
(ns demo.encode)

(defn encode [s]
  (js/btoa s))
```

```clojure
;; demo/main.cljs
(ns demo.main
  (:require [demo.encode :as enc]))

(js/console.log (enc/encode "hi"))
```

```sh
light-cljs compile --entry demo.main --source-paths src | node
# aGk=
```
<!-- /porting-case -->

## 5. Overriding one namespace of a vendored library

Source resolution searches `.lcljs` across **every** source root before trying
`.cljs`. You can override a single namespace of a vendored library without
modifying the vendored directory by adding a second source root holding only
the `.lcljs` override:

```text
examples/portable/
  light-cljs.edn                    ; :source-paths ["src" "overrides" "vendor"]
  src/app/format.cljc               ; compile-time half (macro + :lcljs branch)
  src/app/format.cljs               ; runtime half
  src/app/main.cljs                 ; entry namespace
  overrides/vendor/clock.lcljs      ; overrides vendor/vendor/clock.cljs
  vendor/vendor/clock.cljs          ; upstream Closure file (never read here)
```

Run the worked light-cljs example in [examples/portable](../examples/portable)
(built and run, including both `node` commands below, by
`tests/compiler/portable_example.rs`):

```sh
cd examples/portable
light-cljs compile portable && node out/dev/index.js
# [light-cljs] meeting: 09:05

light-cljs release portable && node -e 'import("./out/release/app.main.js")'
# [light-cljs] meeting: 09:05
```

If the vendored directory also holds a `.cljc` compile-time half beside a
`.cljs` file, placing a `.lcljs` override in the override root replaces only
the runtime half while still pairing with the vendored `.cljc` compile-time
half (light-cljs prints `override:ok`, while upstream ClojureScript 1.12.134
ignores the `.lcljs` file and prints `upstream:ok`, verified 2026-12-05):

<!-- porting-case: id=pattern-5-pair entry=app.main roots=src,overrides,vendor cljs-expect="upstream:ok" -->
```clojure
;; vendor/vendor/lib.cljc
(ns vendor.lib)
#?(:clj
   (defmacro label [x] `(vendor.lib/wrap ~x))
   :lcljs
   (defmacro label [x] `(wrap ~x)))

;; vendor/vendor/lib.cljs
(ns vendor.lib
  (:require-macros [vendor.lib]))
(defn wrap [x] (str "upstream:" x))

;; overrides/vendor/lib.lcljs
(ns vendor.lib)
(defn wrap [x] (str "override:" x))

;; src/app/main.cljs
(ns app.main
  (:require [vendor.lib :refer [label]]))
(js/console.log (label "ok"))
```

```sh
light-cljs compile --entry app.main \
  --source-paths src --source-paths overrides --source-paths vendor | node
# override:ok
```
<!-- /porting-case -->

Note that placing another `.cljs` file for the same namespace in `overrides/`
would fail with `ambiguous namespace`: root order never silently picks between
two files with the same extension. Use `.lcljs` in the override root.

## 6. Common errors when porting

Every example and diagnostic line below is extracted from this file and
asserted verbatim (with the source-root directory normalized to `/...`) by
`tests/compiler/porting_guide.rs`:

### Same name defined in both halves

Keep each definition in one half only:

<!-- porting-case: id=error-dup entry=demo.dup roots=src expect-error=true -->
```clojure
;; demo/dup.cljc
(ns demo.dup)
(def x 1)

;; demo/dup.cljs
(ns demo.dup)
(def x 2)
```

```sh
light-cljs compile --entry demo.dup --source-paths src
# light-cljs compile: /.../demo/dup.cljs:2:6: demo.dup/x is defined in both halves: at /.../demo/dup.cljc:2:6 and at /.../demo/dup.cljs:2:6 (bytes 19..20)
```
<!-- /porting-case -->

When one half defines a macro and the other defines an ordinary Var of the same
name, the error names both phases and locations:

<!-- porting-case: id=error-kind entry=demo.kind roots=src expect-error=true -->
```clojure
;; demo/kind.cljc
(ns demo.kind)
(defmacro thing [x] x)

;; demo/kind.cljs
(ns demo.kind)
(def thing 1)
```

```sh
light-cljs compile --entry demo.kind --source-paths src
# light-cljs compile: /.../demo/kind.cljs:2:6: macro expansion: binding demo.kind/thing cannot change between an ordinary Var and a compile-time macro; use distinct names for the two phases (at /.../demo/kind.cljc:2:11 and at /.../demo/kind.cljs:2:6) (bytes 20..25)
```
<!-- /porting-case -->

### Conflicting alias between the two `ns` forms

Use matching aliases and refers across both halves, or pick distinct names:

<!-- porting-case: id=error-alias entry=demo.conflict roots=src expect-error=true -->
```clojure
;; demo/a.cljs
(ns demo.a)
(def v 1)

;; demo/b.cljs
(ns demo.b)
(def v 2)

;; demo/conflict.cljc
(ns demo.conflict (:require [demo.a :as dep]))

;; demo/conflict.cljs
(ns demo.conflict (:require [demo.b :as dep]))
```

```sh
light-cljs compile --entry demo.conflict --source-paths src
# light-cljs compile: /.../demo/conflict.cljs:1:41: conflicting namespace alias dep: bound to demo.a at /.../demo/conflict.cljc:1:41 and to demo.b at /.../demo/conflict.cljs:1:41 (bytes 40..43)
```
<!-- /porting-case -->

### Same winning extension in two source roots

Put overrides in a `.lcljs` file so `.lcljs` beats `.cljs`:

<!-- porting-case: id=error-ambig entry=demo.dup roots=a,b expect-error=true -->
```clojure
;; a/demo/dup.cljs
(ns demo.dup)

;; b/demo/dup.cljs
(ns demo.dup)
```

```sh
light-cljs compile --entry demo.dup --source-paths a --source-paths b
# light-cljs compile: ambiguous namespace demo.dup: /.../a/demo/dup.cljs, /.../b/demo/dup.cljs
```
<!-- /porting-case -->

### Legacy macro imports

Use Option A or Option B in section 3 instead of `:require-macros`:

<!-- porting-case: id=error-req-macros entry=demo.legacy roots=src expect-error=true -->
```clojure
;; demo/legacy.cljs
(ns demo.legacy (:require-macros [demo.m]))
```

```sh
light-cljs compile --entry demo.legacy --source-paths src
# light-cljs compile: /.../demo/legacy.cljs:1:17: :require-macros is retired; import macros and functions with ordinary :require from .lcljs/.cljs/.cljc sources (bytes 16..42)
```
<!-- /porting-case -->

### Missing macros from a `.clj` file

`.clj` files are never read; rename the macro file to `.cljc` (section 1):

<!-- porting-case: id=error-clj entry=demo.only-clj roots=src expect-error=true -->
```clojure
;; demo/only_clj.clj
(ns demo.only-clj)
(defmacro m [] 1)

;; demo/only_clj.cljs
(ns demo.only-clj)
(defn run [] (m))
```

```sh
light-cljs compile --entry demo.only-clj --source-paths src
# light-cljs compile: /.../demo/only_clj.cljs:2:15: macro expansion: generated by clojure.core/fn: unresolved symbol: m (bytes 33..34)
```
<!-- /porting-case -->

## 7. Tooling: `clj-kondo` and editors

The commands and snippets in this section were checked by hand on 2026-12-05
and are not run by the automated Rust test suite.

### `clj-kondo`

Checked with `clj-kondo v2026.04.15`:

- When given a directory (`clj-kondo --lint src`), `clj-kondo` scans `.clj`,
  `.cljs`, and `.cljc` files and skips `.lcljs` files.
- Inside reader conditionals, `clj-kondo` evaluates only the built-in `:clj`
  and `:cljs` features. Custom feature keywords such as `:lcljs` are skipped
  by `clj-kondo` (and listing `:lcljs` under `:cljc {:features [...]}` is a
  parse error in `clj-kondo`).

Recommended setup:

1. **Lint `.cljc` files as usual:**

   ```sh
   clj-kondo --lint examples/portable/src/app/format.cljc
   # linting took 54ms, errors: 0, warnings: 0
   ```

   If a function parameter is used only inside an `:lcljs` branch (so
   `clj-kondo` sees no use in `:clj` or `:cljs`), silence the false warning on
   that form with `#_{:clj-kondo/ignore [:unused-binding]}`.

2. **Lint `.lcljs` files explicitly with `--lang`:**
   - For a `.lcljs` file with **no** reader conditionals, pass `--lang cljs`:

     ```sh
     clj-kondo --lint path/to/file.lcljs --lang cljs
     ```

   - For a `.lcljs` file that **uses** reader conditionals (`#?` / `#?@`), pass
     `--lang cljc` and restrict `:cljc {:features [:cljs]}` so `clj-kondo`
     checks the file as ClojureScript without spurious `:clj`-branch warnings:

     ```sh
     clj-kondo --lint examples/portable/overrides/vendor/clock.lcljs \
       --lang cljc --config '{:cljc {:features [:cljs]}}'
     # linting took 6ms, errors: 0, warnings: 0
     ```

     In a ClojureScript-only project, you can put `{:cljc {:features [:cljs]}}`
     in `.clj-kondo/config.edn` so you do not have to repeat `--config`.

3. **Lint `:lcljs` branches with light-cljs itself:** because `clj-kondo` does
   not evaluate `:lcljs` branches, run `light-cljs compile --warnings` (or
   `light-cljs watch`, which runs in warning mode) to catch undeclared Vars,
   arity mismatches, and unreachable `:lcljs` branches inside `:lcljs` code.

### Editor file associations

Associate `*.lcljs` with ClojureScript (or Clojure) mode so syntax
highlighting, structural editing, and indentation work out of the box:

- **Visual Studio Code (`settings.json`):**

  ```json
  {
    "files.associations": {
      "*.lcljs": "clojure"
    }
  }
  ```

- **Emacs (`init.el`):**

  ```elisp
  (add-to-list 'auto-mode-alist '("\\.lcljs\\'" . clojurescript-mode))
  ```

  (Use `clojure-ts-clojurescript-mode` if you use tree-sitter Clojure mode.)

- **Neovim (`init.lua`):**

  ```lua
  vim.filetype.add({ extension = { lcljs = "clojure" } })
  ```

  (In VimScript: `autocmd BufRead,BufNewFile *.lcljs setfiletype clojure`.)

- **JetBrains / Cursive:** open **Settings -> Editor -> File Types**, select
  **Clojure**, and add `*.lcljs` under **File name patterns**.

## 8. Publishing, consuming, and patching source libraries

light-cljs resolves `deps.edn` source libraries in Rust at the CLI boundary
into ordinary source roots—with no JVM, external Clojure resolver, Maven
executable, dependency build hooks, or npm installation. Applications keep
their build definitions in `light-cljs.edn` and opt into `deps.edn` explicitly;
library authors need only `deps.edn`.

### 8.1 Local development (`:local/root`)

A source library needs only a `deps.edn` (or just a `src/` directory if it has
no dependencies of its own). No `light-cljs.edn` is needed:

```text
workspace/
  greeter/
    deps.edn
    src/acme/greeter.cljs
  app/
    deps.edn
    light-cljs.edn
    src/app/main.cljs
```

```edn
;; greeter/deps.edn
{:paths ["src"]}
```

```edn
;; app/deps.edn
{:paths ["src"]
 :deps {acme/greeter {:local/root "../greeter"}}}
```

```edn
;; app/light-cljs.edn
{:deps true
 :builds
 {:app {:target :esm
        :output-dir "out/dev"
        :modules {:main {:init-fn app.main/start}}}}}
```

From the `app` directory, use the build config, run `app.main/start`
in the bundled engine, or compile with flags.

```sh
cd app
light-cljs compile app && node out/dev/index.js
light-cljs -m app.main/start
light-cljs compile --init-fn app.main/start --deps | node
```

In `light-cljs watch app`, edits to `app/deps.edn`, `../greeter/deps.edn`, or
files under `../greeter/src` automatically refresh resolved roots and recompile
affected namespaces.

### 8.2 Publishing and consuming a pinned Git library

To publish a light-cljs source library (or a compatibility library), commit a
`deps.edn` and your `.lcljs`/`.cljs`/`.cljc` sources to a Git repository and
optionally tag the release commit. Consumers pin the exact commit SHA with
`:git/url` and `:git/sha` (7–40 or 64 hex characters), plus optional `:git/tag`
(verified to point to the pinned commit) and `:deps/root` for monorepos:

```edn
;; app/deps.edn
{:paths ["src"]
 :deps {acme/greeter {:git/url "https://example.org/acme/monorepo.git"
                      :git/sha "0123456789abcdef0123456789abcdef01234567"
                      :git/tag "v0.1.0"
                      :deps/root "libs/greeter"}}}
```

- `:deps/root` must stay inside the repository (relative path without `..`).
- `git` is invoked only on Git cache misses or unverified tags; non-Git
  projects never require `git` on `PATH`.

### 8.3 Clojars-backed compatibility library (patching without copying)

When an upstream Clojars or Maven Central library is mostly portable
ClojureScript but has a few namespaces that use `goog.*` or `:require-macros`,
publish a small compatibility library that depends on the exact upstream
release and supplies **only** the `.lcljs` namespaces needed to patch it:

```text
widgets-compat/
  deps.edn                            ; depends on vendor/widgets 1.2.3
  src/vendor/widgets/clock.lcljs      ; replaces Closure clock.cljs (section 4)
  src/vendor/widgets/label.lcljs      ; replaces :require-macros label.cljs (section 3)
```

```edn
;; widgets-compat/deps.edn
{:paths ["src"]
 :deps {vendor/widgets {:mvn/version "1.2.3"
                        :exclusions [vendor/unwanted]}}}
```

```edn
;; app/deps.edn
{:paths ["src"]
 :deps {acme/widgets-compat {:git/url "https://example.org/acme/widgets-compat.git"
                             :git/sha "0123456789abcdef0123456789abcdef01234567"
                             :git/tag "v0.1.0"}}}
```

Applications require the original upstream namespace names
(`vendor.widgets.summary`, `vendor.widgets.clock`, `vendor.widgets.label`)
without copying the upstream repository:

- **`.lcljs` replaces `.cljs` across roots regardless of order:**
  `vendor/widgets/clock.lcljs` in `acme/widgets-compat` supersedes
  `vendor/widgets/clock.cljs` in the extracted `vendor/widgets` JAR, so the
  upstream Closure file is never read.
- **Unmodified upstream namespaces and transitive Maven dependencies work as
  is:** `vendor/widgets/summary.cljs` and transitive `vendor/util/text.cljs`
  load straight from their extracted JAR roots.
- **Cross-root `.cljc` pairing:** if the upstream JAR ships both
  `vendor/widgets/label.cljc` (compile-time macros with `#?(:lcljs ...)` or
  portable forms) and `vendor/widgets/label.cljs` (using `:require-macros`),
  adding only `vendor/widgets/label.lcljs` in `acme/widgets-compat` replaces
  the runtime half while still loading the upstream JAR's `label.cljc` first
  into the same namespace (the same rule as section 5's `pattern-5-pair`).
- **Duplicate winning files remain errors:** shipping a second `.cljs`,
  `.lcljs`, or `.cljc` at the winning extension for the same namespace across
  any two dependency roots fails with `ambiguous namespace`.

### 8.4 Activation, exclusions, and overrides

**Explicit activation:** a `deps.edn` sitting next to `light-cljs.edn` is never
read unless explicitly opted in, so existing projects with a JVM `deps.edn`
never trigger downloads:

- In `light-cljs.edn`: set `:deps true` or `:deps {:aliases [:dev]}` at the top
  level, per build, or inside `:dev` / `:release` (or via `LIGHT_CLJS` /
  `--config-merge`). When `:deps` is enabled at the top level (or on every
  build in both modes), `:source-paths` may be omitted.
- On the CLI (`compile`, `release`, `watch`, `test`, `deps`, and script/REPL
  commands): `--deps`, `--deps-file PATH`, `--deps-alias ALIAS` (repeatable,
  implies `--deps` and replaces configured `:aliases`), and `--no-deps`
  (disables `:deps` from `light-cljs.edn`).

**Exclusions (`:exclusions`):** attach `:exclusions [group/artifact ...]` to a
dependency coordinate to omit unwanted transitive libraries along that
dependency path. Exclusions are path-scoped—if another unexcluded branch still
requires `vendor/unwanted`, that branch remains active. In Maven POMs,
`org.clojure/clojure` and `org.clojure/clojurescript` are skipped automatically
as platform infrastructure.

**Overrides and root pins:**

- Direct coordinates in the application's top-level `:deps` override transitive
  versions of the same library, and transitive dependencies unique to displaced
  versions are omitted.
- Conflicting transitive pins with no root pin or override fail with an error
  showing both dependency chains.
- Root aliases (`:aliases`) support `:extra-paths`, `:extra-deps`, and
  `:override-deps` so you can switch a Git or Maven dependency to a local
  checkout or override a transitive version in dev:

```edn
;; app/deps.edn
{:paths ["src"]
 :deps {acme/widgets-compat {:git/url "https://example.org/acme/widgets-compat.git"
                             :git/sha "0123456789abcdef0123456789abcdef01234567"
                             :git/tag "v0.1.0"}}
 :aliases
 {:dev {:extra-paths ["dev"]
        :override-deps {vendor/util {:mvn/version "0.5.0"}}}
  :local-compat {:override-deps {acme/widgets-compat {:local/root "../widgets-compat"}}}}}
```

```edn
;; app/light-cljs.edn
{:deps true
 :builds
 {:app {:target :esm
        :output-dir "out/release"
        :modules {:main {:init-fn app.main/start}}
        :dev {:output-dir "out/dev"
              :deps {:aliases [:dev]}}}}}
```

```sh
light-cljs compile app                               # applies :dev alias from light-cljs.edn
light-cljs compile app --deps-alias local-compat     # overrides compat lib with ../widgets-compat
light-cljs release app --deps-file alt/deps.edn      # resolve an explicit manifest
light-cljs compile app --no-deps --source-paths src  # ignore deps.edn
```

Note that `--deps-file PATH` preserves any configured `:deps {:aliases [...]}`
from `light-cljs.edn` unless overridden with `--deps-alias`. Inactive JVM
aliases (including metadata such as `^:replace` or tagged literals) and
unrelated top-level keys (such as `:mvn/repos`) are ignored.

### 8.5 Offline cache use

External dependencies are cached outside the project so warm builds run
completely offline with no Git subprocesses and no HTTPS requests:

- **`LIGHT_CLJS_DEPS_CACHE`** sets the root cache directory (default:
  `$XDG_CACHE_HOME/light-cljs/deps` or `~/.cache/light-cljs/deps` on Unix;
  `%LOCALAPPDATA%\light-cljs\deps` on Windows), containing `git/v1/`,
  `maven/v1/` (downloaded POMs/JARs plus extracted source roots), and
  `resolution/v1/` (cached resolved graphs).
- **`LIGHT_CLJS_M2_REPO`** sets the read-only local Maven repository consulted
  before HTTPS downloads (default: `~/.m2/repository`; set
  `LIGHT_CLJS_M2_REPO=""` to disable `~/.m2` reuse). light-cljs never mutates
  `~/.m2/repository` and does not duplicate `~/.m2` files into
  `LIGHT_CLJS_DEPS_CACHE/maven/v1/repository/`; to build a self-contained
  isolated cache independent of `~/.m2`, pass `LIGHT_CLJS_M2_REPO=""` when
  warming it.

```sh
# Warm a self-contained cache once (independent of ~/.m2/repository)
LIGHT_CLJS_DEPS_CACHE=/tmp/lcljs-cache LIGHT_CLJS_M2_REPO="" light-cljs release app

# Subsequent builds and inspections run completely offline (no Git or HTTPS calls)
LIGHT_CLJS_DEPS_CACHE=/tmp/lcljs-cache LIGHT_CLJS_M2_REPO="" light-cljs release app
LIGHT_CLJS_DEPS_CACHE=/tmp/lcljs-cache LIGHT_CLJS_M2_REPO="" light-cljs deps app --mode release
```

### 8.6 Inspecting the dependency tree (`light-cljs deps`)

Use `light-cljs deps` to verify selected coordinates, overrides, exclusions,
skipped platform coordinates, repeated nodes, and effective source root origins
without compiling:

```sh
light-cljs deps app --mode release
# Config: /.../app/light-cljs.edn (build :app, release mode)
# Manifest: /.../app/deps.edn
#
# Dependency tree:
# project
# └── acme/widgets-compat {:local/root "/.../widgets-compat"} [root]
#     └── vendor/widgets {:mvn/version "1.2.3"}
#         ├── org.clojure/clojure {:mvn/version "1.12.0"} [skipped platform (compile)]
#         ├── org.clojure/clojurescript {:mvn/version "1.12.134"} [skipped platform (compile)]
#         ├── vendor/unwanted {:mvn/version "1.0.0"} [excluded by acme/widgets-compat -> vendor/widgets]
#         └── vendor/util {:mvn/version "0.4.0"}
#
# Selected coordinates (3):
#   acme/widgets-compat {:local/root "/.../widgets-compat"} [root]
#   vendor/util {:mvn/version "0.4.0"} [transitive]
#   vendor/widgets {:mvn/version "1.2.3"} [transitive]
#
# Source roots (4):
#   1. /.../app/src <- deps.edn :paths "src"
#   2. /.../widgets-compat/src <- acme/widgets-compat (local :paths "src")
#   3. /.../cache/maven/v1/extracted/<sha>/root <- vendor/widgets (maven jar 1.2.3)
#   4. /.../cache/maven/v1/extracted/<sha>/root <- vendor/util (maven jar 0.4.0)

light-cljs deps app
# ... (dev mode applies :aliases [:dev], showing vendor/util [override; replaced {:mvn/version "0.4.0"}]
#      and /.../app/dev <- deps.edn :aliases :dev :extra-paths "dev")
```

### 8.7 Unsupported JVM features and separately supplied npm packages

**Unsupported JVM and Maven features:**

- **Never loaded:** `.clj` source files, `.class` JVM bytecode, `.java` files,
  native libraries, nested archives, `META-INF/**`, and `WEB-INF/**` are
  excluded from JAR extraction and never read. Source availability in a JAR
  does not guarantee compatibility with light-cljs.
- **No JVM macros or Closure:** macros in `.clj` files, legacy
  `:require-macros` / `:use-macros` / `:refer-macros` / `:include-macros`
  clauses, Java interop, and `goog.*` Google Closure Library namespaces do not
  work until ported with `.lcljs` / `:lcljs` / `.cljc` (sections 1–5).
- **No dependency build hooks or dynamic Maven versions:** `:deps/prep-lib` is
  rejected; dynamic Maven versions (`RELEASE`, `LATEST`, `SNAPSHOT`,
  `*-SNAPSHOT`, and version ranges) are rejected; Maven POM `<build>`,
  `<plugins>`, and `<repositories>` / `<pluginRepositories>` are never executed
  or contacted (only Maven Central and Clojars HTTPS endpoints are queried on
  cache misses).

**Separately supplied npm packages:**

- A source library may require JavaScript packages via string libspecs (for
  example `["react" :as react]`), and `deps.edn` will supply its ClojureScript
  namespaces—but light-cljs never reads `package.json` or installs npm
  packages.
- Library authors should document required npm peer packages in their README.
- Consuming applications install those packages separately (`npm install ...`)
  and provide them through `:bundler :esbuild` in `light-cljs.edn`, an external
  bundler (`--esm`), Node's module loader (`:node-test`), or
  `globalThis.lightCljsPackages` (see
  [docs/cli.md](cli.md#javascript-packages-and---esm) and
  [examples/react](../examples/react/README.md)).
