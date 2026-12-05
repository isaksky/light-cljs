# Porting ClojureScript libraries to light-cljs

light-cljs does not aim to compile unmodified shadow-cljs projects. It omits
the Java Virtual Machine (JVM), the Google Closure Library (`goog.*`), and
Node package resolution in favor of a single JavaScript runtime, lower peak
memory, and faster builds. In particular:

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

light-cljs release portable && node -e 'import("./out/release/app.main.js").then(m => console.log("default:", m.default))'
# [light-cljs] meeting: 09:05
# default: [light-cljs] meeting: 09:05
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
