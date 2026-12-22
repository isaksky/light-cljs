# React counter

Run these commands from this directory with `light-cljs` on your PATH.
The example pins React, React DOM and esbuild in the npm lockfile.

```sh
npm ci
light-cljs watch app
```

The build specifies `:init-fn demo.main/init`. It calls `init` once when
the page loads. Hot reload calls the `^:dev/after-load` function `render`.

Open the URL printed by watch. Click the button, then edit the label in
[`src/demo/main.cljs`](src/demo/main.cljs) and save. The count survives
because the root and atom use `defonce` and the render function runs after
reload. Changing which packages the app imports rebuilds the vendor module
and reloads the whole page, resetting the count.

With the page open, connect from a second terminal.

```sh
light-cljs cljs-repl app
```

```clojure
(swap! clicks + 10)
(render)
```

The [build configuration](light-cljs.edn) enables `:bundler :esbuild` for the
browser. The compiler generates `out/dev/packages.mjs` from string requires,
esbuild bundles it, and the dev loader waits for it before running the app.
Restart watch after installing a different version of an existing dependency.

## Test and release

```sh
light-cljs compile test
light-cljs release test
light-cljs release app
```

The test builds use Node's module loader and check a React element without a
browser. The app release writes the original compiler chunks in `out/release/`
and a minified browser build in `out/release/bundle/`. Serve this directory
with a static HTTP server and open [index.html](index.html) to run the
release. Loading the module calls `demo.main/init` once. Hot reload calls
`render` through its `^:dev/after-load` hook.
