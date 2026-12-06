//! Multi-key `disj` (2-4 keys) honours `specify!` and `extend-type` on core
//! set types at `none`, `prepare`, and `advanced`, both at runtime (`disjOf`)
//! and during demand-driven macro expansion (`setDeclarationDemand` /
//! `disjPath`, light-cljs-1218).
//!
//! Coverage note: the multi-key bug existed only on the compile-time /
//! demand-driven `disjPath` path (`setDeclarationDemand`), so the macro tests
//! in `demand_session_macro_disj_matches_repeated_single_key_at_every_level`
//! (along with the `setDeclarationDemand` cases in
//! `tests/support/js_runtime.test.js`) are the ones that fail on revert;
//! emitting the expanded macro result at `none`/`prepare`/`advanced` adds no
//! extra coverage of the fix itself. The runtime tests below pass on `master`
//! and guard the already-correct slot-first `disjOf` path across `none`,
//! `prepare`, and `advanced`.
use super::optimization::execute;
use light_cljs::analyzer::AnalysisOptions;
use light_cljs::compiler::analyze_namespace_entry_with_provider;
use light_cljs::source_provider::{LoadError, LoadRequest, SourceInput};
use light_cljs::{
    ApplicationOptions, MacroHost, OptimizationLevel, Program, analyze, parse, prepare_application,
};

fn program(source: &str) -> Program {
    analyze(source, &parse(source).unwrap()).unwrap_or_else(|error| panic!("{source}\n{error}"))
}

fn every_level(source: &str, expected: &str) {
    let program = program(source);
    for level in OptimizationLevel::ALL {
        let js = prepare_application(&program, ApplicationOptions::new(level)).emit_js();
        assert_eq!(
            execute(&format!("console.log({js});")),
            format!("{expected}\n"),
            "at {level}: {source}"
        );
    }
}

fn every_level_namespaces(entry: &str, files: &[(&str, &str)], expected: &str) {
    let provider = |request: &LoadRequest| -> Result<Option<SourceInput>, LoadError> {
        let namespace = String::from_utf16_lossy(request.namespace.name());
        let stem = namespace.replace('.', "/").replace('-', "_");
        let found = files
            .iter()
            .find(|(file, _)| *file == format!("{stem}.cljs") || *file == format!("{stem}.cljc"))
            .map(|(file, source)| SourceInput::new(*file, *source));
        Ok(found)
    };
    let program = analyze_namespace_entry_with_provider(
        entry,
        &provider,
        &mut MacroHost::new(),
        AnalysisOptions::default(),
        &mut Vec::new(),
    )
    .unwrap_or_else(|error| panic!("{entry}: {error}"));
    for level in OptimizationLevel::ALL {
        let js = prepare_application(&program, ApplicationOptions::new(level)).emit_js();
        assert_eq!(
            execute(&format!("console.log({js});")),
            format!("{expected}\n"),
            "at {level}: {entry}"
        );
    }
}

#[test]
fn specify_disj_matches_repeated_single_key_at_every_level() {
    // 1. specify! on small hash set, large trie hash set (> 8 items), sorted-set,
    //    and sorted-set-by returning a plain set, re-specified set, nil, or non-set (2-4 keys).
    every_level(
        r#"(let [log (atom [])
                 err (fn [f]
                       (try (pr-str (f))
                            (catch :default e (str (.-name e) ":" (.-message e)))))
                 check (fn [s ks]
                         (reset! log [])
                         (let [multi (case (count ks)
                                       2 (disj s (nth ks 0) (nth ks 1))
                                       3 (disj s (nth ks 0) (nth ks 1) (nth ks 2))
                                       4 (disj s (nth ks 0) (nth ks 1) (nth ks 2) (nth ks 3)))
                               mlog @log
                               _ (reset! log [])
                               step (reduce disj s ks)
                               slog @log]
                           [(= multi step) (= mlog slog) (pr-str multi) mlog]))
                 plain-h (specify! (hash-set 1 2 3 4 5)
                           ISet (-disjoin [_ k] (swap! log conj [:ph k]) (hash-set 10 20 30 40)))
                 plain-t (specify! (set (range 16))
                           ISet (-disjoin [_ k] (swap! log conj [:pt k]) (hash-set 10 20 30 40)))
                 plain-s (specify! (sorted-set 1 2 3 4 5)
                           ISet (-disjoin [_ k] (swap! log conj [:ps k]) (sorted-set 10 20 30 40)))
                 plain-sb (specify! (sorted-set-by > 1 2 3 4 5)
                            ISet (-disjoin [_ k] (swap! log conj [:psb k]) (sorted-set 10 20 30 40)))
                 wrap (fn wrap [base]
                        (specify! base
                          ISet (-disjoin [this k]
                                 (swap! log conj [:w k])
                                 (wrap (into #{} (remove #(= % k) this))))))
                 respec-h (wrap (hash-set 1 2 3 4 5))
                 respec-s (wrap (sorted-set 1 2 3 4 5))
                 nil-h (specify! (hash-set 1 2 3) ISet (-disjoin [_ k] (swap! log conj [:nh k]) nil))
                 nil-s (specify! (sorted-set 1 2 3) ISet (-disjoin [_ k] (swap! log conj [:ns k]) nil))
                 bad-h (specify! (hash-set 1 2 3) ISet (-disjoin [_ k] [k]))
                 bad-s (specify! (sorted-set 1 2 3) ISet (-disjoin [_ k] [k]))]
             (pr-str
               [(check plain-h [1 20])
                (check plain-h [1 20 30])
                (check plain-h [1 20 30 40])
                (check plain-t [1 20 30 40])
                (check plain-s [1 20])
                (check plain-s [1 20 30])
                (check plain-s [1 20 30 40])
                (check plain-sb [1 20 30 40])
                (check respec-h [1 2])
                (check respec-h [1 2 3])
                (check respec-h [1 2 3 4])
                (check respec-s [1 2 3 4])
                (check nil-h [1 2 3 4])
                (check nil-s [1 2 3 4])
                (err #(disj bad-h 1))
                (err #(disj bad-h 1 2))
                (err #(disj bad-s 1))
                (err #(disj bad-s 1 2))]))"#,
        r##"[[true true "#{10 30 40}" [[:ph 1]]] [true true "#{10 40}" [[:ph 1]]] [true true "#{10}" [[:ph 1]]] [true true "#{10}" [[:pt 1]]] [true true "#{10 30 40}" [[:ps 1]]] [true true "#{10 40}" [[:ps 1]]] [true true "#{10}" [[:ps 1]]] [true true "#{10}" [[:psb 1]]] [true true "#{3 4 5}" [[:w 1] [:w 2]]] [true true "#{4 5}" [[:w 1] [:w 2] [:w 3]]] [true true "#{5}" [[:w 1] [:w 2] [:w 3] [:w 4]]] [true true "#{5}" [[:w 1] [:w 2] [:w 3] [:w 4]]] [true true "nil" [[:nh 1]]] [true true "nil" [[:ns 1]]] "[1]" "Error:disj not supported on this type" "[1]" "Error:disj not supported on this type"]"##,
    );
}

#[test]
fn extend_type_disj_matches_repeated_single_key_at_every_level() {
    // 1. extend-type on PersistentHashSet and PersistentTreeSet replacing -disjoin
    //    returning the same set type (2-4 keys), including trie sets and sorted-set-by.
    every_level(
        r#"(let [log (atom [])]
             (extend-type PersistentHashSet
               ISet (-disjoin [_ k] (swap! log conj [:h k]) (hash-set (+ 100 k))))
             (extend-type PersistentTreeSet
               ISet (-disjoin [_ k] (swap! log conj [:t k]) (sorted-set (+ 200 k))))
             (let [check (fn [s ks]
                           (reset! log [])
                           (let [multi (case (count ks)
                                         2 (disj s (nth ks 0) (nth ks 1))
                                         3 (disj s (nth ks 0) (nth ks 1) (nth ks 2))
                                         4 (disj s (nth ks 0) (nth ks 1) (nth ks 2) (nth ks 3)))
                                 mlog @log
                                 _ (reset! log [])
                                 step (reduce disj s ks)
                                 slog @log]
                             [(= multi step) (= mlog slog) (pr-str multi) mlog]))]
               (pr-str
                 [(check (hash-set 1 2 3 4 5) [1 2])
                  (check (hash-set 1 2 3 4 5) [1 2 3])
                  (check (hash-set 1 2 3 4 5) [1 2 3 4])
                  (check (set (range 16)) [1 2 3 4])
                  (check (with-meta #{1 2 3} {:m 1}) [1 2 3])
                  (check (sorted-set 1 2 3 4 5) [1 2])
                  (check (sorted-set 1 2 3 4 5) [1 2 3])
                  (check (sorted-set 1 2 3 4 5) [1 2 3 4])
                  (check (sorted-set-by > 1 2 3 4 5) [1 2 3 4])
                  (check (with-meta (sorted-set 1 2 3) {:m 1}) [1 2 3])])))"#,
        r##"[[true true "#{102}" [[:h 1] [:h 2]]] [true true "#{103}" [[:h 1] [:h 2] [:h 3]]] [true true "#{104}" [[:h 1] [:h 2] [:h 3] [:h 4]]] [true true "#{104}" [[:h 1] [:h 2] [:h 3] [:h 4]]] [true true "#{103}" [[:h 1] [:h 2] [:h 3]]] [true true "#{202}" [[:t 1] [:t 2]]] [true true "#{203}" [[:t 1] [:t 2] [:t 3]]] [true true "#{204}" [[:t 1] [:t 2] [:t 3] [:t 4]]] [true true "#{204}" [[:t 1] [:t 2] [:t 3] [:t 4]]] [true true "#{203}" [[:t 1] [:t 2] [:t 3]]]]"##,
    );

    // 2. extend-type on PersistentHashSet returning plain PersistentTreeSet, nil, or non-set.
    every_level(
        r#"(let [log (atom [])
                 err (fn [f]
                       (try (pr-str (f))
                            (catch :default e (str (.-name e) ":" (.-message e)))))]
             (extend-type PersistentHashSet
               ISet (-disjoin [_ k]
                      (swap! log conj k)
                      (case k
                        :nil nil
                        :bad [k]
                        (sorted-set 10 20 30 40))))
             (let [r2 (disj (hash-set 1 2 3) 1 20)
                   r3 (disj (hash-set 1 2 3) 1 20 30)
                   r4 (disj (hash-set 1 2 3) 1 20 30 40)
                   rn (disj (hash-set 1 2 3) :nil 20 30)
                   rb1 (err #(disj (hash-set 1 2 3) :bad))
                   rb2 (err #(disj (hash-set 1 2 3) :bad 20))]
               (pr-str [r2 r3 r4 rn rb1 rb2 @log])))"#,
        r##"[#{10 30 40} #{10 40} #{10} nil "[:bad]" "Error:disj not supported on this type" [1 1 1 :nil :bad :bad]]"##,
    );

    // 3. extend-type on PersistentTreeSet returning plain PersistentHashSet, nil, or non-set.
    every_level(
        r#"(let [log (atom [])
                 err (fn [f]
                       (try (pr-str (f))
                            (catch :default e (str (.-name e) ":" (.-message e)))))]
             (extend-type PersistentTreeSet
               ISet (-disjoin [_ k]
                      (swap! log conj k)
                      (case k
                        :nil nil
                        :bad [k]
                        (hash-set 10 20 30 40))))
             (let [r2 (disj (sorted-set 1 2 3) 1 20)
                   r3 (disj (sorted-set 1 2 3) 1 20 30)
                   r4 (disj (sorted-set 1 2 3) 1 20 30 40)
                   rn (disj (sorted-set 1 2 3) :nil 20 30)
                   rb1 (err #(disj (sorted-set 1 2 3) :bad))
                   rb2 (err #(disj (sorted-set 1 2 3) :bad 20))]
               (pr-str [r2 r3 r4 rn rb1 rb2 @log])))"#,
        r##"[#{10 30 40} #{10 40} #{10} nil "[:bad]" "Error:disj not supported on this type" [1 1 1 :nil :bad :bad]]"##,
    );
}

#[test]
fn demand_session_macro_disj_matches_repeated_single_key_at_every_level() {
    // A deferred ISet extension in `app.ext` installs `setDeclarationDemand`
    // (`operationPaths.disj = disjPath`) in the compile-time runtime. Both
    // `specify!` and `extend-type` multi-key `disj` (2-4 keys) must match
    // repeated single-key `disj` instead of throwing TypeError in `disjPath`.
    every_level_namespaces(
        "app.main",
        &[
            (
                "app/ext.cljc",
                r#"(ns app.ext)
                   (extend-type number ISet (-disjoin [this k] (- this k)))"#,
            ),
            (
                "app/mac.cljc",
                r#"(ns app.mac (:require [app.ext]))
                   (defmacro check-specify []
                     (let [err (fn [f]
                                 (try (pr-str (f))
                                      (catch :default e (str (.-name e) ":" (.-message e)))))
                           sh-plain (specify! (hash-set 1 2 3 4 5)
                                      ISet (-disjoin [_ _] (hash-set 10 20 30 40)))
                           ss-plain (specify! (sorted-set 1 2 3 4 5)
                                      ISet (-disjoin [_ _] (sorted-set 10 20 30 40)))
                           sh-nil (specify! (hash-set 1 2 3) ISet (-disjoin [_ _] nil))
                           ss-nil (specify! (sorted-set 1 2 3) ISet (-disjoin [_ _] nil))
                           sh-bad (specify! (hash-set 1 2 3) ISet (-disjoin [_ k] [k]))
                           ss-bad (specify! (sorted-set 1 2 3) ISet (-disjoin [_ k] [k]))]
                       (pr-str
                         [(disj sh-plain 1 20)
                          (disj sh-plain 1 20 30)
                          (disj sh-plain 1 20 30 40)
                          (disj ss-plain 1 20)
                          (disj ss-plain 1 20 30)
                          (disj ss-plain 1 20 30 40)
                          (disj sh-nil 1 2)
                          (disj sh-nil 1 2 3 4)
                          (disj ss-nil 1 2)
                          (disj ss-nil 1 2 3 4)
                          (err #(disj sh-bad 1))
                          (err #(disj sh-bad 1 2))
                          (err #(disj ss-bad 1))
                          (err #(disj ss-bad 1 2))])))"#,
            ),
            (
                "app/main.cljs",
                r#"(ns app.main (:require [app.mac :as m]))
                   (m/check-specify)"#,
            ),
        ],
        r##"[#{10 30 40} #{10 40} #{10} #{10 30 40} #{10 40} #{10} nil nil nil nil "[1]" "Error:disj not supported on this type" "[1]" "Error:disj not supported on this type"]"##,
    );

    every_level_namespaces(
        "app.main",
        &[
            (
                "app/ext.cljc",
                r#"(ns app.ext)
                   (extend-type PersistentHashSet
                     ISet (-disjoin [_ k]
                            (case k
                              :nil nil
                              :bad [k]
                              :sorted (sorted-set 10 20 30 40)
                              (hash-set (+ 100 k)))))
                   (extend-type PersistentTreeSet
                     ISet (-disjoin [_ k]
                            (case k
                              :nil nil
                              :bad [k]
                              (sorted-set (+ 200 k)))))"#,
            ),
            (
                "app/mac.cljc",
                r#"(ns app.mac (:require [app.ext]))
                   (defmacro check-extend []
                     (let [err (fn [f]
                                 (try (pr-str (f))
                                      (catch :default e (str (.-name e) ":" (.-message e)))))]
                       (pr-str
                         [(disj (hash-set 1 2 3 4 5) 1 2)
                          (disj (hash-set 1 2 3 4 5) 1 2 3)
                          (disj (hash-set 1 2 3 4 5) 1 2 3 4)
                          (disj (hash-set 1 2 3) :nil 2 3)
                          (disj (hash-set 1 2 3) :sorted 20 30)
                          (err #(disj (hash-set 1 2 3) :bad 2))
                          (disj (sorted-set 1 2 3 4 5) 1 2)
                          (disj (sorted-set 1 2 3 4 5) 1 2 3 4)
                          (disj (sorted-set 1 2 3) :nil 2 3)
                          (err #(disj (sorted-set 1 2 3) :bad 2))])))"#,
            ),
            (
                "app/main.cljs",
                r#"(ns app.main (:require [app.mac :as m]))
                   (m/check-extend)"#,
            ),
        ],
        r##"[#{102} #{103} #{104} nil #{230} "Error:disj not supported on this type" #{202} #{204} nil "Error:disj not supported on this type"]"##,
    );
}
