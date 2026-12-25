//! Diagnostics and limits with several unit slots (docs/compiler-concurrency.md,
//! "Semantics and determinism"): the reported error is the one with the
//! earliest canonical position, the depth limit names the unit the one-slot
//! build names, warnings keep their order, and the macro memory limit is one budget
//! across the isolates.
use crate::macro_free_units::{Built, Sources, build_with};
use light_cljs::MacroHost;

/// The memory limit of [`limited`]: 64 MiB for the main isolate, a share
/// for each of three workers' and 96 MiB of headroom; 256 MiB with V8.
const LIMIT: usize = (64 << 20) + 3 * crate::macro_free_units::WORKER_SHARE + (96 << 20);

/// A host with a memory limit that gives four isolates.
fn limited() -> MacroHost {
    let mut host = MacroHost::new();
    host.evaluator_options.memory_limit = LIMIT;
    host
}

/// The program or error of `entry` at one and at four slots, which must be
/// the same; the one-slot build.
fn same_at_one_and_four(sources: &Sources, entry: &str, host: impl Fn() -> MacroHost) -> Built {
    let serial = build_with(sources, entry, 1, false, host());
    for _ in 0..2 {
        let pooled = build_with(sources, entry, 4, false, host());
        assert_eq!(pooled.output, serial.output, "four slots");
        assert_eq!(pooled.warnings, serial.warnings, "four slots");
    }
    serial
}

#[test]
fn exact_boundary_depth_failures_name_the_same_unit_at_one_and_four_slots() {
    let sources = Sources::new();
    sources.write(
        "app/m.cljs",
        "(ns app.m) (defmacro deep [n] (if (pos? n) `(deep ~(dec n)) n))",
    );
    let mut body = String::from("(ns app.d (:require [app.m :refer [deep]]))\n");
    for k in 0..12 {
        body.push_str(&format!("(defn g{k} [] (deep {}))\n", (k * 7) % 12));
    }
    body.push_str("(js/console.log (g11))");
    sources.write("app/d.cljs", &body);
    let mut failures = 0;
    for depth in 1..=14 {
        let serial = same_at_one_and_four(&sources, "app.d", || {
            let mut host = limited();
            host.limits.expansion_depth = depth;
            host
        });
        failures += usize::from(serial.output.is_err());
    }
    assert!(failures > 1 && failures < 14, "{failures}");
}

/// A macro that fails at once, and one that fails after spinning, so that
/// a later unit's worker fails first.
const FAILING: &str = "(ns app.m) (defmacro fast-fail [] (throw (js/Error. \"later failure\"))) \
    (defmacro slow-fail [] (let [end (+ (js/Date.now) 300)] (loop [] (when (< (js/Date.now) end) (recur)))) \
    (throw (js/Error. \"earlier failure\")))";

#[test]
fn an_earlier_units_error_wins_over_a_later_workers_that_failed_first() {
    let sources = Sources::new();
    sources.write("app/m.cljs", FAILING);
    sources.write(
        "app/e.cljs",
        "(ns app.e (:require [app.m :refer [slow-fail fast-fail]]))\n\
         (defn f0 [] 0)\n(defn f1 [] (slow-fail))\n(defn f2 [] 2)\n(defn f3 [] (fast-fail))\n\
         (defn f4 [] (fast-fail))\n(js/console.log (f0))",
    );
    let serial = same_at_one_and_four(&sources, "app.e", limited);
    let error = serial.output.unwrap_err();
    assert!(
        error.contains("earlier failure") && error.replace('\\', "/").contains("app/e.cljs:3:"),
        "{error}"
    );
}

#[test]
fn a_later_namespace_does_not_run_after_an_earlier_failure() {
    // `app.a` fails in a unit its workers analyze while later units of it
    // run; `app.b`, which follows it, expands nothing and warns nothing.
    let sources = Sources::new();
    sources.write("app/m.cljs", FAILING);
    let mut a = String::from("(ns app.a (:require [app.m :refer [slow-fail fast-fail]]))\n");
    a.push_str("(defn f0 [] (fast-fail))\n");
    for k in 1..8 {
        a.push_str(&format!("(defn f{k} [] (slow-fail))\n"));
    }
    sources.write("app/a.cljs", &a);
    sources.write(
        "app/b.cljs",
        "(ns app.b (:require [app.m :refer [fast-fail]])) (def x (fast-fail)) (defn y [] undeclared-in-b)",
    );
    sources.write(
        "app/main.cljs",
        "(ns app.main (:require [app.a] [app.b])) (js/console.log app.b/x)",
    );
    for slots in [1, 4] {
        let started = std::time::Instant::now();
        let built = build_with(&sources, "app.main", slots, true, limited());
        let error = built.output.unwrap_err();
        let error_norm = error.replace('\\', "/");
        assert!(
            error_norm.contains("later failure") && error_norm.contains("app/a.cljs:2:"),
            "{error}"
        );
        assert!(
            built.stats.namespaces.iter().all(|n| n.name != "app.b"),
            "{slots} slots"
        );
        assert!(
            built
                .warnings
                .iter()
                .all(|w| !w.1.contains("undeclared-in-b")),
            "{slots} slots: {:?}",
            built.warnings
        );
        // The units after the failure that workers started are cancelled
        // rather than left to spin.
        assert!(
            started.elapsed() < std::time::Duration::from_secs(2),
            "{slots} slots: {:?}",
            started.elapsed()
        );
    }
}

#[test]
fn a_kept_units_failure_stops_the_build_before_the_next_top_level_pass() {
    // With one slot `app.a`'s unit is analyzed at its dispatch and fails:
    // the build stops there, so `app.b`'s top-level pass never runs, and
    // the error is the one every slot count reports at `app.a`'s drain
    // point (light-cljs-391). Warning mode is off, so units are not drained
    // form by form.
    let sources = Sources::new();
    sources.write("app/m.cljs", FAILING);
    sources.write(
        "app/a.cljs",
        "(ns app.a (:require [app.m :refer [fast-fail]]))\n(defn f0 [] 0)\n(defn f1 [] (fast-fail))",
    );
    sources.write(
        "app/b.cljs",
        "(ns app.b (:require [app.m :refer [fast-fail]])) (fast-fail)",
    );
    sources.write(
        "app/main.cljs",
        "(ns app.main (:require [app.a] [app.b])) (js/console.log (app.a/f0))",
    );
    let serial = build_with(&sources, "app.main", 1, false, limited());
    let error = serial.output.as_ref().unwrap_err();
    let error_norm = error.replace('\\', "/");
    assert!(
        error_norm.contains("later failure") && error_norm.contains("app/a.cljs:3:"),
        "{error}"
    );
    assert!(serial.stats.namespaces.iter().all(|n| n.name != "app.b"));
    for slots in [2, 4, 8] {
        let pooled = build_with(&sources, "app.main", slots, false, limited());
        assert_eq!(pooled.output, serial.output, "{slots} slots");
        assert_eq!(pooled.warnings, serial.warnings, "{slots} slots");
    }
}

#[test]
fn a_failed_drain_point_reports_its_error_and_drains_no_later_namespace() {
    // Without warning mode `app.a`'s unit fails at its drain point, which
    // comes after `app.b`'s top-level pass (light-cljs-391). That failure is
    // the error: `app.b`'s units, which fail too and which the pool does
    // not start once an earlier unit failed, are not waited for.
    let sources = Sources::new();
    sources.write("app/m.cljs", FAILING);
    sources.write(
        "app/a.cljs",
        "(ns app.a (:require [app.m :refer [fast-fail]]))\n(defn f0 [] (fast-fail))",
    );
    sources.write(
        "app/b.cljs",
        "(ns app.b (:require [app.m :refer [slow-fail]]))\n(defn g0 [] (slow-fail))\n(defn g1 [] (slow-fail))",
    );
    sources.write(
        "app/main.cljs",
        "(ns app.main (:require [app.a] [app.b])) (js/console.log (app.a/f0))",
    );
    for slots in [1, 2, 4, 8] {
        let started = std::time::Instant::now();
        let built = build_with(&sources, "app.main", slots, false, limited());
        let error = built.output.unwrap_err();
        let error_norm = error.replace('\\', "/");
        assert!(
            error_norm.contains("later failure") && error_norm.contains("app/a.cljs:2:"),
            "{slots} slots: {error}"
        );
        assert!(
            started.elapsed() < std::time::Duration::from_secs(5),
            "{slots} slots: {:?}",
            started.elapsed()
        );
    }
}

#[test]
fn warnings_are_in_the_same_order_at_every_slot_count() {
    let sources = Sources::new();
    sources.write(
        "app/m.cljs",
        "(ns app.m) (defmacro call-missing [n] (list (symbol (str \"missing-\" n)) n)) (defn two [a b] [a b])",
    );
    let mut requires = String::new();
    for n in 0..3 {
        let mut body = format!("(ns app.w{n} (:require [app.m :refer [call-missing two]]))\n");
        for k in 0..8 {
            body.push_str(&format!(
                "(defn f{k} [] [(call-missing {k}) (two 1) (+ 1 {k})])\n(def v{k} (when (f{k}) undeclared-{n}-{k}))\n"
            ));
        }
        sources.write(&format!("app/w{n}.cljs"), &body);
        requires.push_str(&format!(" [app.w{n}]"));
    }
    sources.write(
        "app/main.cljs",
        &format!("(ns app.main (:require{requires})) (js/console.log (app.w0/f0 1) app.w2/v1)"),
    );
    let serial = build_with(&sources, "app.main", 1, true, limited());
    assert!(serial.output.is_ok(), "{:?}", serial.output);
    assert_eq!(serial.warnings.len(), 3 * 8 * 2, "{:?}", serial.warnings);
    for slots in [2, 4, 8] {
        for _ in 0..2 {
            let pooled = build_with(&sources, "app.main", slots, true, limited());
            assert_eq!(pooled.output, serial.output, "{slots} slots");
            assert_eq!(pooled.warnings, serial.warnings, "{slots} slots");
        }
    }
}

/// A macro that holds `mb` MiB of JavaScript heap in arrays of 131,072 doubles.
#[cfg(light_native)]
fn hog() -> String {
    let length = 131_072;
    format!(
        "(ns app.m) (defmacro hog [mb] (let [keep #js []] (dotimes [_ mb] (.push keep (.fill (js/Array. {length}) 1.5))) (.-length keep)))"
    )
}

#[cfg(light_native)]
fn hogs(sources: &Sources, mb: usize) {
    sources.write("app/m.cljs", &hog());
    let mut body = String::from("(ns app.h (:require [app.m :refer [hog]]))\n");
    for k in 0..6 {
        let size = if k == 3 { mb } else { 1 };
        body.push_str(&format!("(defn h{k} [] (hog {size}))\n"));
    }
    body.push_str("(js/console.log (h3))");
    sources.write("app/h.cljs", &body);
}

// Tests a shared budget that lends headroom between isolates.
#[cfg(light_native)]
#[test]
fn the_memory_limit_is_one_budget_across_the_isolates() {
    // With 352 MiB and four slots, four isolates share the limit: each
    // worker's is allowed 64 MiB and takes more from the 96 MiB the others
    // leave. A unit that needs 96 MiB
    // fits, as with one slot, which an even split of 64 MiB each would not
    // admit.
    let sources = Sources::new();
    hogs(&sources, 96);
    for slots in [1, 4] {
        let built = build_with(&sources, "app.h", slots, false, limited());
        assert!(built.output.is_ok(), "{slots} slots: {:?}", built.output);
        if slots == 4 {
            // All three workers have budget, but only workers that claim
            // a unit need to start an isolate.
            let units = &built.stats.deferred_units;
            assert_eq!(units.pool_engine_workers, 3);
            assert!((1..=3).contains(&units.worker_isolates), "{units:?}");
        }
    }
    // One that needs more than the whole limit fails at every slot count,
    // in the same unit.
    hogs(&sources, (LIMIT >> 20) + 64);
    let failure = |slots| {
        let built = build_with(&sources, "app.h", slots, false, limited());
        built.output.unwrap_err()
    };
    let serial = failure(1);
    let serial_norm = serial.replace('\\', "/");
    assert!(
        serial_norm.contains("app/h.cljs:5:") && serial_norm.contains("memory limit"),
        "{serial}"
    );
    for _ in 0..2 {
        let pooled = failure(4);
        let pooled_norm = pooled.replace('\\', "/");
        assert!(
            pooled_norm.contains("app/h.cljs:5:") && pooled_norm.contains("memory limit"),
            "{pooled}"
        );
    }
}

// Each engine reports its own catchable stack-limit error.
#[cfg(light_native)]
#[test]
fn deep_recursion_in_a_macro_on_a_pool_thread_meets_the_engine_stack_limit() {
    // V8's stack limit is set from the thread an engine entry starts on:
    // a worker's 8 MiB pool thread stops runaway recursion as the main
    // thread does, with a catchable exception, and a macro that catches
    // it goes on.
    let sources = Sources::new();
    sources.write(
        "app/m.cljs",
        "(ns app.m) (defn descend [n] (descend (inc n))) \
         (defmacro caught [] (try (descend 0) (catch :default e (str (.-name e))))) \
         (defmacro runaway [] (descend 0))",
    );
    let mut body = String::from("(ns app.s (:require [app.m :refer [caught runaway]]))\n");
    for k in 0..4 {
        body.push_str(&format!("(defn s{k} [] (caught))\n"));
    }
    body.push_str("(js/console.log (s3))");
    sources.write("app/s.cljs", &body);
    let serial = same_at_one_and_four(&sources, "app.s", limited);
    assert_eq!(
        crate::macro_free_units::execute(&serial.output.unwrap()),
        if cfg!(light_bbp) {
            "InternalError\n"
        } else {
            "RangeError\n"
        }
    );
    body.push_str("\n(defn s9 [] (runaway))");
    sources.write("app/s.cljs", &body);
    let serial = same_at_one_and_four(&sources, "app.s", limited);
    let error = serial.output.unwrap_err();
    assert!(
        error.contains(if cfg!(light_bbp) {
            "stack overflow"
        } else {
            "call stack"
        }),
        "{error}"
    );
}

// Tests isolate headroom lending.
#[cfg(light_native)]
#[test]
fn headroom_a_worker_took_returns_for_the_main_isolate() {
    // With 256 MiB and two slots, the main isolate and one worker are each
    // allowed 64 MiB and share 128 MiB of headroom. A worker's unit that
    // needs 150 MiB takes most of it; the worker is retired after that job,
    // so the headroom is back when the next namespace's top-level macro on
    // the main isolate needs as much, as with one slot: `DRAIN_LAG`
    // namespaces between them put that pass after `app.h`'s drain point,
    // which waits for the worker (light-cljs-391); within the lag, the two
    // would need the headroom at once. The spike is more than the 64 MiB a
    // worker keeps between jobs (light-cljs-459), so the worker's later
    // units run in a replacement isolate.
    let sources = Sources::new();
    if cfg!(light_bbp) {
        // Keep the allocation live through BBPx27s end-of-call collection so
        // the worker must borrow the full amount from the shared budget.
        sources.write("app/m.cljs", "(ns app.m) (defmacro hog [mb] (set! (.-held js/globalThis) (js/ArrayBuffer. (* mb 1048576))) mb)");
    } else {
        sources.write("app/m.cljs", &hog());
    }
    sources.write(
        "app/h.cljs",
        "(ns app.h (:require [app.m :refer [hog]])) (defn h0 [] (hog 150)) (defn h1 [] 1) \
         (defn h2 [] (hog 1)) (defn h3 [] (hog 1)) (defn h4 [] (hog 1)) (defn h5 [] (hog 1))",
    );
    let mut fillers = String::new();
    for k in 0..light_cljs::analyzer::DRAIN_LAG {
        sources.write(
            &format!("app/f{k}.cljs"),
            &format!("(ns app.f{k}) (def v {k})"),
        );
        fillers.push_str(&format!(" [app.f{k}]"));
    }
    sources.write(
        "app/t.cljs",
        &format!(
            "(ns app.t (:require [app.h]{fillers} [app.m :refer [hog]])) (hog 150) (js/console.log (app.h/h0))"
        ),
    );
    let host = || {
        let mut host = MacroHost::new();
        host.evaluator_options.memory_limit = 256 << 20;
        host
    };
    for slots in [1, 2, 2, 2] {
        let built = build_with(&sources, "app.t", slots, false, host());
        assert!(built.output.is_ok(), "{slots} slots: {:?}", built.output);
        if slots == 2 {
            let units = &built.stats.deferred_units;
            assert!(units.worker_isolates >= 2, "{units:?}");
        }
    }
}

#[test]
fn a_worker_whose_steady_need_exceeds_its_base_keeps_its_isolate() {
    // With 256 MiB and two slots, the worker is allowed 64 MiB and keeps up
    // to 64 MiB of the 128 MiB of headroom between jobs. Every isolate that
    // installs `app.m` holds its 70 MiB ballast, so the worker takes
    // headroom at its first unit and needs it at every unit after. It
    // keeps its isolate for the build instead of being retired after each
    // unit and replaced by one that installs the macros and takes the
    // headroom again (light-cljs-459); a unit's spike beyond that still
    // retires it (`headroom_a_worker_took_returns_for_the_main_isolate`).
    let sources = Sources::new();
    let length = 131_072;
    let (ballast, held) = {
        (
            format!(
                "(let [keep #js []] (dotimes [_ 70] (.push keep (.fill (js/Array. {length}) 1.5))) keep)"
            ),
            "(.-length ballast)",
        )
    };
    sources.write(
        "app/m.cljs",
        &format!("(ns app.m) (def ballast {ballast}) (defmacro held [] {held})"),
    );
    let mut body = String::from("(ns app.h (:require [app.m :refer [held]]))\n");
    for k in 0..12 {
        body.push_str(&format!("(defn h{k} [] (+ {k} (held)))\n"));
    }
    body.push_str("(js/console.log (h11))");
    sources.write("app/h.cljs", &body);
    let host = || {
        let mut host = MacroHost::new();
        host.evaluator_options.memory_limit = 256 << 20;
        host
    };
    let serial = build_with(&sources, "app.h", 1, false, host());
    assert_eq!(
        crate::macro_free_units::execute(&serial.output.clone().unwrap()),
        "81\n"
    );
    for _ in 0..3 {
        let built = build_with(&sources, "app.h", 2, false, host());
        assert_eq!(built.output, serial.output);
        let units = &built.stats.deferred_units;
        assert!(units.pooled >= 2, "{units:?}");
        {
            assert_eq!(units.worker_isolates, 1, "{units:?}");
        }
    }
}

// Tests the isolate admission budget at each slot count.
#[cfg(light_native)]
#[test]
fn a_build_the_default_memory_limit_fits_at_one_slot_fits_at_every_slot_count() {
    // A unit that needs 40 MiB fits the default 64 MiB at one slot. Split
    // evenly, the main isolate and one worker were allowed 32 MiB each, and
    // the build failed at every slot count above one; the main isolate now
    // keeps what a serial build has, and the other slots run workers
    // without an engine, which take only macro-free units (light-cljs-437).
    let sources = Sources::new();
    hogs(&sources, 40);
    let serial = build_with(&sources, "app.h", 1, false, MacroHost::new());
    assert!(serial.output.is_ok(), "{:?}", serial.output);
    for slots in [2, 4, 8] {
        for _ in 0..2 {
            let built = build_with(&sources, "app.h", slots, false, MacroHost::new());
            assert_eq!(built.output, serial.output, "{slots} slots");
            let units = &built.stats.deferred_units;
            assert_eq!(units.pool_workers, slots - 1, "{units:?}");
            assert_eq!(units.pool_engine_workers, 0, "{units:?}");
            assert_eq!(units.worker_isolates, 0, "{units:?}");
        }
    }
}

#[cfg(light_bbp)]
#[test]
fn automatic_bbp_worker_requires_builtin_roots_without_readers_or_warning_mode() {
    use light_cljs::compiler::{EntryRecorders, analyze_namespace_entry_recorded_with_provider};
    use light_cljs::source_provider::FileSourceProvider;

    let sources = Sources::new();
    sources.write("app/main.cljs", "(ns app.main) (defn plain [] 42) (plain)");
    let host = || {
        let mut host = MacroHost::new();
        host.enable_default_bbp_worker();
        host
    };
    // Even an identical filesystem provider supplied by an embedder must
    // not opt the build into reentrant resource service during pipe reads.
    let mut stats = light_cljs::CompileStats::new();
    analyze_namespace_entry_recorded_with_provider(
        "app.main",
        &FileSourceProvider::new(vec![sources.root().clone()]),
        &mut host(),
        Default::default(),
        &mut Vec::new(),
        EntryRecorders {
            stats: Some(&mut stats),
            slots: light_cljs::scheduler::Slots::new(4).unwrap(),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(stats.deferred_units.pool_workers, 3);
    assert_eq!(stats.deferred_units.pool_engine_workers, 0);

    let mut reader = host();
    reader
        .register_compiler_default_data_reader("(fn [tag value] value)")
        .unwrap();
    for built in [
        build_with(&sources, "app.main", 4, false, reader),
        build_with(&sources, "app.main", 4, true, host()),
    ] {
        built.output.unwrap();
        assert_eq!(built.stats.deferred_units.pool_workers, 3);
        assert_eq!(built.stats.deferred_units.pool_engine_workers, 0);
    }
}

#[cfg(light_bbp)]
#[test]
fn earlier_deferred_error_interrupts_a_later_top_level_spin() {
    check_deferred_error_before_spin(false);
}

#[cfg(light_bbp)]
#[test]
fn earlier_deferred_error_interrupts_a_kept_definition_in_the_same_dispatch() {
    check_deferred_error_before_spin(true);
}

#[cfg(light_bbp)]
#[test]
fn earlier_deferred_error_interrupts_a_dependent_entry_spin() {
    let sources = Sources::new();
    sources
        .write(
            "app/m.cljs",
            r#"(ns app.m)
(defmacro bad [] (throw (js/Error. "first diagnostic")))
(defmacro spin [] (loop [] (recur)))"#,
        )
        .write(
            "app/a.cljs",
            "(ns app.a (:require [app.m :refer [bad]]))\n(defn broken [] (bad))",
        )
        .write(
            "app/main.cljs",
            "(ns app.main (:require [app.a] [app.m :refer [spin]]))\n(spin)",
        );
    check_spin_diagnostic(&sources, "first diagnostic", "app/a.cljs:2:17:");
}

#[cfg(light_bbp)]
#[test]
fn earlier_deferred_error_interrupts_multiple_independent_spins() {
    let sources = Sources::new();
    sources
        .write("marker.txt", "first diagnostic")
        .write(
            "app/m.cljs",
            r#"(ns app.m (:require [light.build :as b]))
(defmacro bad [] (throw (js/Error. (b/resource "marker.txt"))))
(defmacro spin [] (loop [] (recur)))"#,
        )
        .write(
            "app/a.cljs",
            "(ns app.a (:require [app.m :refer [bad]]))\n(defn broken [] (bad))",
        )
        .write(
            "app/main.cljs",
            "(ns app.main (:require [app.a] [app.b] [app.c] [app.d])) 0",
        );
    // All three are ready for speculative JS before app.a dispatches.
    for ns in ["b", "c", "d"] {
        sources.write(
            &format!("app/{ns}.cljs"),
            &format!("(ns app.{ns} (:require [app.m :refer [spin]]))\n(spin)"),
        );
    }
    check_spin_diagnostic(&sources, "first diagnostic", "app/a.cljs:2:17:");
}

#[cfg(light_bbp)]
fn check_deferred_error_before_spin(kept: bool) {
    // A definition carrying :test metadata must stay on the coordinator.
    // Compare that wait with a top-level wait in an independent namespace.
    let (in_a, in_b) = if kept {
        ("\n(defn checked {:test (fn [] true)} [] (spin))", "0")
    } else {
        ("", "(spin)")
    };
    let sources = Sources::new();
    sources
        .write("marker.txt", "worker failure")
        // Seed a declaration before the worker starts. The same earlier
        // error must win if the worker inherited this macro from an image.
        .write("app/seed.cljs", "(ns app.seed)\n(defmacro good [] 7)\n(good)")
        .write(
            "app/m.cljs",
            r#"(ns app.m (:require [light.build :as b]))
(defmacro bad [] (throw (js/Error. (b/resource "marker.txt"))))
(defmacro spin [] (loop [] (recur)))"#,
        )
        .write(
            "app/a.cljs",
            &format!("(ns app.a (:require [app.m :refer [bad spin]] [app.seed :refer [good]]))\n(defn plain [] 1)\n(defn ok [] (good))\n(defn f [] (bad)){in_a}"),
        )
        .write(
            "app/b.cljs",
            &format!("(ns app.b (:require [app.m :refer [spin]]))\n{in_b}"),
        )
        .write(
            "app/main.cljs",
            "(ns app.main (:require [app.seed] [app.a] [app.b])) 0",
        );
    check_spin_diagnostic(&sources, "worker failure", "app/a.cljs:4:");
}

#[cfg(light_bbp)]
fn check_spin_diagnostic(sources: &Sources, message: &str, site: &str) {
    use light_cljs::compile_cache::{CacheOptions, CompileCache};
    use light_cljs::compiler::{EntryRecorders, analyze_namespace_entry_recorded};
    use std::time::{Duration, Instant};

    if !matches!(
        std::env::var("LIGHT_CLJS_BBP_BALANCE").as_deref(),
        Ok("1") | Err(std::env::VarError::NotPresent)
    ) || std::env::var_os("LIGHT_CLJS_FRESH_UNIT_ISOLATES").is_some()
    {
        return;
    }
    #[derive(Clone, Copy, Debug)]
    enum Mode {
        Uncached,
        Cached,
        Capture,
    }
    let run = |slots, mode, budget: Option<usize>| {
        let mut host = MacroHost::new();
        if let Some(mib) = budget {
            host.evaluator_options.memory_limit = mib << 20;
        } else {
            host.enable_default_bbp_worker();
        }
        // A broken policy should fail this test even if a deadline also
        // unblocks the drain and it eventually prints the right error.
        host.evaluator_options.timeout = Duration::from_secs(20);
        let options = light_cljs::analyzer::AnalysisOptions::default();
        let mut cache = matches!(mode, Mode::Cached).then(|| {
            CompileCache::open(
                &CacheOptions {
                    dir: sources.root().join(format!("cache-{slots}-{budget:?}")),
                    ..Default::default()
                },
                &host,
                options,
                "app.main",
            )
        });
        let mut stats = light_cljs::CompileStats::new();
        let mut warnings = Vec::new();
        let mut sink = |_| {};
        let started = Instant::now();
        let error = analyze_namespace_entry_recorded(
            "app.main",
            std::slice::from_ref(sources.root()),
            &mut host,
            options,
            &mut warnings,
            EntryRecorders {
                slots: light_cljs::scheduler::Slots::new(slots).unwrap(),
                stats: Some(&mut stats),
                cache: cache.as_mut(),
                capture: if matches!(mode, Mode::Capture) {
                    Some(&mut sink)
                } else {
                    None
                },
                ..Default::default()
            },
        )
        .expect_err("expected a worker failure")
        .to_string();
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "{slots} jobs, {mode:?}, {budget:?} MiB"
        );
        if slots > 1 {
            let engines = match budget {
                Some(mib) => (mib / 64 - 1).min(slots - 1).min(7),
                None => (slots - 1).min(7),
            };
            assert_eq!(stats.deferred_units.pool_engine_workers, engines);
            assert!((1..=engines).contains(&stats.deferred_units.pool_engine_participants));
        }
        (error, warnings)
    };
    let serial = run(1, Mode::Uncached, Some(128));
    let error = &serial.0;
    let error_norm = error.replace('\\', "/");
    assert!(
        error_norm.contains(message) && error_norm.contains(site),
        "{error}"
    );
    assert_eq!(run(8, Mode::Uncached, Some(128)), serial);
    // No lookahead at two slots. A cold cache starts the pool lazily and
    // captures each miss. Also cover capture without a persistent store.
    for (budget, jobs) in [
        (None, [2, 4]),
        (Some(128), [2, 4]),
        (Some(192), [3, 4]),
        (Some(256), [4, 8]),
    ] {
        for slots in jobs {
            assert_eq!(run(slots, Mode::Uncached, budget), serial);
            assert_eq!(run(slots, Mode::Cached, budget), serial);
        }
        assert_eq!(run(4, Mode::Capture, budget), serial);
    }
}
