# Why light-cljs exists

If you're writing Clojure for JavaScript, how much do you need to know
about Java?

Imagine you had to start Common Lisp to run Java, then run Clojure on
the Java Virtual Machine (JVM) to compile ClojureScript. The compiler
authors might get a lot of useful libraries out of that arrangement.
You'd have one more language whose dependencies and settings could
break your build.

Now suppose a build tool starts all of that for you with one command.
You have less to type. Which of those dependencies can still break
your build?

We can ask the same question about Java. A light-cljs build never
starts the JVM, so a Java version conflict can't break it. That's what
we mean by simpler. The person writing the app has fewer things to
reason about.

## Who keeps Java up to date?

Suppose your frontend team installs the Java Development Kit (JDK)
only to compile ClojureScript. The compiler uses a fraction of what
the JDK provides. Your security team tracks the whole installation
on developer machines and build servers.

Even if an advisory concerns a component the build never uses, the
frontend team may have to explain why it doesn't apply or roll out
a JDK update anyway.

The native compiler bundles a JavaScript engine to run macros, scripts,
and interactive sessions. The [default engine](evaluator.md#native-engines)
is big-boy-pants-js (BBP). Your frontend team gets engine updates when
it upgrades light-cljs.

## One language for macros and application code

Running macros on the JVM gave ClojureScript a working implementation
of Clojure and access to its libraries. If we were designing a Clojure
compiler for JavaScript today, where would we run the macros?

With the usual ClojureScript compiler, a macro runs in Clojure on the JVM.
If the macro evaluates `(/ 1 2)`, it gets the exact ratio `1/2`. If it
leaves that calculation to the application, the result is the JavaScript
number `0.5`.

In light-cljs, you can put the macro and its caller in the same file.

```clojure
(defmacro half [] (/ 1 2))

(js/console.log (half) (/ 1 2))
```

This prints `0.5 0.5`. Your macros and application code both run as
JavaScript, with the same rules for numbers and collections. The
[two phases](compiler.md#macro-phase-contract) still have separate state.
A macro running in the native compiler can't access the browser's `document`.

In a release build, the compiler expands `half` and evaluates the
second division at build time. The app logs two constants. It ships
neither the macro nor the compiler.

## Why build a faster compiler?

Even if your [watch session](dev-workflow.md) recompiles an edit in 100
milliseconds, you may still wait minutes for a release build in continuous
integration. We want faster clean and cached builds and lower peak memory
use than shadow-cljs.

Compiling the existing compiler ahead of time may cut startup time.
We also want to reduce the work each build does after startup. For
example, light-cljs expands common macros such as `when` natively without
a call into JavaScript. On a [repeat build](compiler-cache.md), it can reuse a
namespace's analysis and skip macro expansion altogether.

The [playground](browser-macros.md) runs the same compiler as WebAssembly
in your browser. You can try it without installing a toolchain.

## Why optimize before emitting JavaScript?

Google's Closure Compiler does a good job of shrinking large JavaScript
applications. Its [advanced optimizations](https://github.com/google/closure-compiler#important-caveats)
work best when libraries follow conventions such as `goog.module` and
`goog.require`. Those conventions never became standard across the
JavaScript ecosystem. We can't count on an npm package to follow them.

Even if every library followed those conventions, we'd still have a
reason to optimize before emitting JavaScript. At that point, light-cljs
knows both what a Clojure operation means and how the application uses
it. Once the compiler turns that operation into calls to runtime
functions, a JavaScript optimizer has to work backwards from those calls
to recover the same information.

The [release optimizer](compiler.md#application-preparation) already
uses that context in several ways. For example, it can emit `s.length`
for `(count s)` when it knows `s` is a string and the core protocols are
intact. It can also omit protocol implementations that the program
can never invoke.

We expect to find more opportunities as we study what ends up in
large releases. It's easier to write an optimization for a Clojure
map lookup when the compiler still sees a map lookup.

### Which enum labels does this client need?

Suppose you generate a map of labels for every value of an enum in a
shared API. One client uses the whole map to populate a menu. Another
only displays a badge for approved requests. Here's the lookup that
second client makes.

```clojure
(ns demo.core)

(def ^:const status-labels
	{:pending "Awaiting review"
	 :approved "Approved"
	 :rejected "Rejected"})

(defn main []
	(js/console.log (:approved status-labels)))
```

Closure sees JavaScript that constructs a ClojureScript map and calls
into the collection runtime. It has no built-in rule for looking up a
keyword in a persistent map. In a release build of this example with
shadow-cljs 3.5.3, all three labels appeared in the JavaScript.

light-cljs can replace the lookup with `"Approved"` because it knows
both the `^:const` map and the key at compile time. The other labels
never reach this client. The compiler needs no special rule for enums.
The same optimization works on other constant maps.

Now suppose the client chooses between `:pending` and `:approved` at
runtime. The compiler can't know which label to display, but can it
prove the client never needs `"Rejected"`? That's one optimization
worth exploring. In this variation, light-cljs still ships all three
labels.

## Which projects do we optimize for size?

For projects with 50,000 or more lines of source, we want compressed
`:advanced` output as small as or smaller than shadow-cljs produces.
We don't tune the optimizer to win size comparisons on apps with
5,000 to 10,000 lines.

Suppose a change makes a runtime helper larger but saves a few bytes
at each call. We ship the helper once. An app with ten calls can get
larger while an app with ten thousand calls gets smaller.

In the [December 2026 comparison](../benchmarks/three-way-comparison.md),
light-cljs produced a 219 KB gzipped bundle at 50,000 lines and a
699 KB bundle at 200,000 lines. That saved 22.1% and 30.3% respectively
compared with shadow-cljs on the same generated projects.

The [November 2026 benchmarks](../benchmarks/runtime-vs-shadow.md#2026-11-24-the-real-workloads-after-the-second-round-light-cljs-1126)
also covered a generated 800,000-line project and TodoMVC. In that run,
the 800,000-line bundle was 14% smaller after gzip and TodoMVC was 13% larger.

## How fast is the application?

We want apps to match or beat shadow-cljs on both load time and
steady-state performance. In the same TodoMVC comparison,
the light-cljs release took 23% longer to become interactive in Chromium.
Once loaded, it added 1,000 items in 753 milliseconds. The shadow-cljs
release took 935 milliseconds.

## What we give up

We have to implement and test the macro support we need.
Full compatibility would bring back some of the complexity we set out
to remove.

A Java archive can supply source files, but a macro that calls Java
needs a [port](porting.md). We also leave out the Google Closure Library.
That's a separate decision from how we optimize JavaScript. Applications
and libraries that import `goog.*` need replacements for those functions.

The [build benchmarks](../benchmarks/three-way-comparison.md) show large
time savings on generated projects. For an app that relies heavily on
JVM macros, porting can cost more time than faster builds save.

## Why try now?

AI assistance made a rewrite of this size worth trying. A compiler gives
us a practical way to check the generated code. We can
[run the same programs under both compilers](../tests/reference/README.md)
and compare return values, side effects, and printed output. We still
have to maintain the implementation as the language and libraries change.

We modeled our `watch` command on shadow-cljs.
If an optimization we try here also works in the JVM compiler, people
can benefit from it without switching compilers.
