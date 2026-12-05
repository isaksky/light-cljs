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
ClojureScript (or shadow-cljs) and light-cljs, light-cljs provides three
complementary mechanisms (full specification in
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

Every code snippet below is compiled and run by
`tests/compiler/porting_guide.rs`, and the worked project in
[examples/portable](../examples/portable) is built and tested by
`tests/compiler/portable_example.rs`.

## 1. Macros in `foo.clj` beside `foo.cljs`

In upstream ClojureScript, a namespace often puts macros in `foo.clj` and
runtime code in `foo.cljs`. light-cljs never reads `.clj` files.

**What changes:**

1. Rename `foo.clj` to `foo.cljc`.
2. If the macro body uses JVM-only code (such as `clojure.core/format` or Java
   interop), keep the original under `:clj` and add a JavaScript-compatible
   light-cljs version under `:lcljs`.
3. Keep `foo.cljs` as the runtime half (removing any `:require-macros`
   self-require; see section 3).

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
;; demo/greet.cljs (runtime half)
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

Compiling and running `demo.main` (verified by
`tests/compiler/porting_guide.rs::pattern_1_macros_in_cljc_beside_cljs`):

```sh
light-cljs compile --entry demo.main --source-paths src | node
# HELLO, WORLD!
```

Upstream ClojureScript reads the `:clj` branch when loading macros on the JVM
and ignores `:lcljs`; light-cljs loads `demo/greet.cljc` first (selecting
`:lcljs`), then `demo/greet.cljs`, into the single namespace `demo.greet`.

## 2. Macros in `#?(:clj (defmacro ...))`

Many portable `.cljc` libraries put their macros inside `#?(:clj (defmacro ...))`
so ClojureScript compiles them on the JVM while skipping them in the
JavaScript pass. light-cljs never reads `:clj` branches.

**What changes:** add an `:lcljs` branch for each macro that light-cljs should
define.

```clojure
;; demo/macros.cljc
(ns demo.macros)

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

Output (verified by
`tests/compiler/porting_guide.rs::pattern_2_macros_in_cljc_and_unreachable_branch_warning`):

```sh
light-cljs compile --entry demo.main --source-paths src | node
# 42
```

### Branch ordering

Reader conditionals select the **first** matching branch in source order among
`:lcljs`, `:cljs`, and `:default`. There is no ranking between them. If `:lcljs`
appears after `:cljs` or `:default`, it is never read, and `--warnings` (or a
dev/watch build) warns with the exact location:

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

## 3. `(:require-macros ...)` in a `.cljs` file

In light-cljs, ordinary `:require` imports both macros and runtime functions,
and `:require-macros`, `:use-macros`, `:refer-macros`, and `:include-macros`
are retired errors. Choose one of two options (both verified by
`tests/compiler/porting_guide.rs::pattern_3_require_macros_alternatives`):

### Option A: add a sibling `foo.lcljs`

Leave `foo.cljs` untouched for upstream ClojureScript and place a `foo.lcljs`
file beside it (or in an override source root) with the macro clause folded
into `:require` (or dropped if it was a self-require of a two-file namespace).
Because `.lcljs` beats `.cljs`, light-cljs never reads `foo.cljs`.

```clojure
;; demo/m.cljc
(ns demo.m)
(defmacro wrap [x] `(str "[" ~x "]"))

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

### Option B: convert `foo.cljs` to `foo.cljc`

When you prefer a single file, rename `foo.cljs` to `foo.cljc` and place the
light-cljs `:require` under `:lcljs` **before** the upstream `:cljs` clause:

```clojure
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

## 4. Google Closure Library (`goog.*`) calls

light-cljs provides no Google Closure Library implementation. Replace Closure
calls with standard JavaScript or Web APIs either per form or for a whole file
(both verified by
`tests/compiler/porting_guide.rs::pattern_4_closure_library_replacements`).

### Per form: an `:lcljs` branch before `:cljs`

Guard both the `goog.*` require and the call site with `#?(:lcljs ... :cljs ...)`
so light-cljs selects standard JavaScript while upstream ClojureScript keeps
using Closure:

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

### Whole file: a `.lcljs` replacement

When most of a `.cljs` file depends on Closure APIs, write a sibling `.lcljs`
file using standard JavaScript and leave the `.cljs` file untouched for
upstream ClojureScript:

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

If the vendored directory also holds a `vendor/lib.cljc` compile-time half
beside `vendor/lib.cljs`, placing `overrides/vendor/lib.lcljs` in the override
root replaces only the runtime half while still pairing with
`vendor/lib.cljc` as the compile-time half (verified by
`tests/compiler/porting_guide.rs::pattern_5_lcljs_override_pairs_with_vendor_cljc_compile_half`).

Run the worked example in [examples/portable](../examples/portable) (verified
by `tests/compiler/portable_example.rs`):

```sh
cd examples/portable
light-cljs compile portable && node out/dev/index.js
# [light-cljs] meeting: 09:05

light-cljs release portable && node -e 'import("./out/release/app.main.js").then(m => console.log("default:", m.default))'
# [light-cljs] meeting: 09:05
# default: [light-cljs] meeting: 09:05
```

Note that placing another `.cljs` file for the same namespace in `overrides/`
would fail with `ambiguous namespace`: root order never silently picks between
two files with the same extension. Use `.lcljs` in the override root.

## 6. Common errors when porting

Every diagnostic below is asserted in
`tests/compiler/porting_guide.rs::common_pitfalls_errors`:

- **Same name defined in both halves of a two-file namespace:**
  `demo.dup/x is defined in both halves: at .../demo/dup.cljc:2:6 and at .../demo/dup.cljs:2:6`
  (or `binding <ns>/<name> cannot change between an ordinary Var and a
  compile-time macro; use distinct names for the two phases ...` when one half
  defines a macro and the other a Var). Keep each definition in one half only.
- **Conflicting alias or refer between the two `ns` forms:**
  `conflicting namespace alias dep: bound to demo.a at .../demo/conflict.cljc:1:41 and to demo.b at .../demo/conflict.cljs:1:41`.
  Use matching aliases and refers across both halves, or pick distinct names.
- **Same winning extension in two source roots:**
  `ambiguous namespace demo.dup: .../a/demo/dup.cljs, .../b/demo/dup.cljs`.
  Put overrides in a `.lcljs` file so `.lcljs` beats `.cljs`.
- **Legacy macro imports:**
  `:require-macros is retired; import macros and functions with ordinary :require from .lcljs/.cljs/.cljc sources`.
  Use Option A or Option B in section 3.
- **Missing macros from a `.clj` file:**
  `.clj` files are never read. Rename the macro file to `.cljc` (section 1).

## 7. Tooling: `clj-kondo` and editors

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
