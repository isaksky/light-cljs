//! IFn dispatch across multi-level JavaScript class prototype chains at `none`,
//! `prepare`, and `advanced` (light-cljs-1237): single fixed, single variadic,
//! overloaded fixed, and overloaded fixed + variadic extensions across 1, 2,
//! and 3 levels of subclassing, nearest-wins subclass overrides (in both
//! extension orders), late subclasses created after extension, non-IFn protocol
//! inheritance on JS subclasses, and unchanged deftype/defrecord/reify/specify!
//! semantics.

fn run(source: &str) -> String {
    super::optimization::json_at_every_level(source)
}

#[test]
fn js_subclass_single_fixed_ifn_across_three_levels_at_every_level() {
    assert_eq!(
        run(r##"
        (defn safe [f] (try (f) (catch :default e [:err (.-message e)])))

        (def classes
          (js/eval "(function () {
            class Base { constructor(v) { this.v = v; } }
            class Sub1 extends Base { constructor(v) { super(v); this.lvl = 1; } }
            class Sub2 extends Sub1 { constructor(v) { super(v); this.lvl = 2; } }
            class Sub3 extends Sub2 { constructor(v) { super(v); this.lvl = 3; } }
            return {Base, Sub1, Sub2, Sub3};
          })()"))
        (def Base (.-Base classes))
        (def Sub1 (.-Sub1 classes))
        (def Sub2 (.-Sub2 classes))
        (def Sub3 (.-Sub3 classes))

        (extend-type Base
          IFn
          (-invoke ([this x y] [:fixed (.-v this) (.-lvl this) x y])))

        (defn check [inst]
          [(ifn? inst)
           (satisfies? IFn inst)
           (implements? IFn inst)
           (safe #(inst))
           (safe #(inst 1))
           (inst 1 2)
           (safe #(inst 1 2 3))
           (safe #(inst 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25))
           (safe #(-invoke inst))
           (safe #(-invoke inst 1))
           (-invoke inst 1 2)
           (safe #(-invoke inst 1 2 3))
           (safe #(apply inst [1]))
           (apply inst [1 2])
           (safe #(apply inst [1 2 3]))
           (safe #(apply inst (range 1 26)))
           (safe #(apply -invoke inst [1]))
           (apply -invoke inst [1 2])
           (safe #(apply -invoke inst [1 2 3]))
           (safe #((partial inst 1)))
           ((partial inst 1) 2)
           (safe #((partial inst 1 2) 3))
           ((partial -invoke inst 1) 2)
           (safe #((partial -invoke inst 1 2) 3))
           (vec (map inst [1 2] [3 4]))
           (safe #(vec (map inst [1 2])))
           (vec (map -invoke [inst inst] [1 2] [3 4]))
           (safe #(vec (map -invoke [inst] [1])))])

        (let [b (Base. 10)
              s1 (Sub1. 11)
              s2 (Sub2. 12)
              s3 (Sub3. 13)]
          (pr-str [(check b) (check s1) (check s2) (check s3)]))"##),
        "\"[[true true true [:err \\\"Invalid arity: 0\\\"] [:err \\\"Invalid arity: 1\\\"] [:fixed 10 nil 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 25\\\"] [:err \\\"Invalid arity: 0\\\"] [:err \\\"Invalid arity: 1\\\"] [:fixed 10 nil 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 1\\\"] [:fixed 10 nil 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 25\\\"] [:err \\\"Invalid arity: 1\\\"] [:fixed 10 nil 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 1\\\"] [:fixed 10 nil 1 2] [:err \\\"Invalid arity: 3\\\"] [:fixed 10 nil 1 2] [:err \\\"Invalid arity: 3\\\"] [[:fixed 10 nil 1 3] [:fixed 10 nil 2 4]] [:err \\\"Invalid arity: 1\\\"] [[:fixed 10 nil 1 3] [:fixed 10 nil 2 4]] [:err \\\"Invalid arity: 1\\\"]] [true true true [:err \\\"Invalid arity: 0\\\"] [:err \\\"Invalid arity: 1\\\"] [:fixed 11 1 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 25\\\"] [:err \\\"Invalid arity: 0\\\"] [:err \\\"Invalid arity: 1\\\"] [:fixed 11 1 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 1\\\"] [:fixed 11 1 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 25\\\"] [:err \\\"Invalid arity: 1\\\"] [:fixed 11 1 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 1\\\"] [:fixed 11 1 1 2] [:err \\\"Invalid arity: 3\\\"] [:fixed 11 1 1 2] [:err \\\"Invalid arity: 3\\\"] [[:fixed 11 1 1 3] [:fixed 11 1 2 4]] [:err \\\"Invalid arity: 1\\\"] [[:fixed 11 1 1 3] [:fixed 11 1 2 4]] [:err \\\"Invalid arity: 1\\\"]] [true true true [:err \\\"Invalid arity: 0\\\"] [:err \\\"Invalid arity: 1\\\"] [:fixed 12 2 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 25\\\"] [:err \\\"Invalid arity: 0\\\"] [:err \\\"Invalid arity: 1\\\"] [:fixed 12 2 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 1\\\"] [:fixed 12 2 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 25\\\"] [:err \\\"Invalid arity: 1\\\"] [:fixed 12 2 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 1\\\"] [:fixed 12 2 1 2] [:err \\\"Invalid arity: 3\\\"] [:fixed 12 2 1 2] [:err \\\"Invalid arity: 3\\\"] [[:fixed 12 2 1 3] [:fixed 12 2 2 4]] [:err \\\"Invalid arity: 1\\\"] [[:fixed 12 2 1 3] [:fixed 12 2 2 4]] [:err \\\"Invalid arity: 1\\\"]] [true true true [:err \\\"Invalid arity: 0\\\"] [:err \\\"Invalid arity: 1\\\"] [:fixed 13 3 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 25\\\"] [:err \\\"Invalid arity: 0\\\"] [:err \\\"Invalid arity: 1\\\"] [:fixed 13 3 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 1\\\"] [:fixed 13 3 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 25\\\"] [:err \\\"Invalid arity: 1\\\"] [:fixed 13 3 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 1\\\"] [:fixed 13 3 1 2] [:err \\\"Invalid arity: 3\\\"] [:fixed 13 3 1 2] [:err \\\"Invalid arity: 3\\\"] [[:fixed 13 3 1 3] [:fixed 13 3 2 4]] [:err \\\"Invalid arity: 1\\\"] [[:fixed 13 3 1 3] [:fixed 13 3 2 4]] [:err \\\"Invalid arity: 1\\\"]]]\"\n"
    );
}

#[test]
fn js_subclass_single_variadic_and_overloaded_ifn_across_three_levels_at_every_level() {
    assert_eq!(
        run(r##"
        (defn safe [f] (try (f) (catch :default e [:err (.-message e)])))

        (def classes
          (js/eval "(function () {
            class VarBase { constructor(v) { this.v = v; } }
            class VarSub1 extends VarBase { constructor(v) { super(v); this.lvl = 1; } }
            class VarSub2 extends VarSub1 { constructor(v) { super(v); this.lvl = 2; } }
            class VarSub3 extends VarSub2 { constructor(v) { super(v); this.lvl = 3; } }

            class OverBase { constructor(v) { this.v = v; } }
            class OverSub1 extends OverBase { constructor(v) { super(v); this.lvl = 1; } }
            class OverSub2 extends OverSub1 { constructor(v) { super(v); this.lvl = 2; } }
            class OverSub3 extends OverSub2 { constructor(v) { super(v); this.lvl = 3; } }

            class OvVarBase { constructor(v) { this.v = v; } }
            class OvVarSub1 extends OvVarBase { constructor(v) { super(v); this.lvl = 1; } }
            class OvVarSub2 extends OvVarSub1 { constructor(v) { super(v); this.lvl = 2; } }
            class OvVarSub3 extends OvVarSub2 { constructor(v) { super(v); this.lvl = 3; } }

            return {VarBase, VarSub1, VarSub2, VarSub3,
                    OverBase, OverSub1, OverSub2, OverSub3,
                    OvVarBase, OvVarSub1, OvVarSub2, OvVarSub3};
          })()"))

        (def VarBase (.-VarBase classes))
        (def OverBase (.-OverBase classes))
        (def OvVarBase (.-OvVarBase classes))

        (extend-protocol IFn
          VarBase
          (-invoke ([this x y & xs]
                    [:var (.-v this) (.-lvl this) (undefined? x) x (undefined? y) y (nil? xs) (undefined? xs) (count xs) (last xs)]))
          OverBase
          (-invoke ([this a] [:ov1 (.-v this) (.-lvl this) a])
                   ([this a b] [:ov2 (.-v this) (.-lvl this) a b]))
          OvVarBase
          (-invoke ([this a] [:ovv1 (.-v this) (.-lvl this) a])
                   ([this a b c & xs] [:ovv+ (.-v this) (.-lvl this) a b c (count xs) (last xs)])))

        (defn check-var [inst]
          [(ifn? inst) (satisfies? IFn inst) (implements? IFn inst)
           (inst)
           (inst 1)
           (inst 1 2)
           (inst 1 2 3 4)
           (-invoke inst)
           (-invoke inst 1)
           (-invoke inst 1 2 3 4)
           (apply inst [])
           (apply inst [1])
           (apply inst (range 1 26))
           (apply -invoke inst (range 1 26))
           ((partial inst 1))
           ((partial inst 1) 2 3)
           (vec (map inst [1 2]))])

        (defn check-over [inst]
          [(ifn? inst) (satisfies? IFn inst) (implements? IFn inst)
           (safe #(inst))
           (inst 1)
           (inst 1 2)
           (safe #(inst 1 2 3))
           (safe #(-invoke inst))
           (-invoke inst 1)
           (-invoke inst 1 2)
           (safe #(-invoke inst 1 2 3))
           (safe #(apply inst []))
           (apply inst [1])
           (apply inst [1 2])
           (safe #(apply inst [1 2 3]))
           (safe #(apply inst (range 1 26)))
           ((partial inst 1))
           ((partial inst 1) 2)
           (safe #((partial inst 1 2) 3))
           (vec (map inst [1 2]))
           (vec (map inst [1 2] [3 4]))
           (safe #(vec (map inst [1] [2] [3])))])

        (defn check-ovvar [inst]
          [(ifn? inst) (satisfies? IFn inst) (implements? IFn inst)
           (safe #(inst))
           (inst 1)
           (safe #(inst 1 2))
           (inst 1 2 3)
           (inst 1 2 3 4 5)
           (safe #(-invoke inst))
           (-invoke inst 1)
           (safe #(-invoke inst 1 2))
           (-invoke inst 1 2 3 4 5)
           (safe #(apply inst []))
           (apply inst [1])
           (safe #(apply inst [1 2]))
           (apply inst [1 2 3])
           (apply inst (range 1 26))
           (apply -invoke inst (range 1 26))
           ((partial inst 1))
           (safe #((partial inst 1) 2))
           ((partial inst 1 2) 3 4)
           (vec (map inst [1 2]))
           (safe #(vec (map inst [1] [2])))])

        (let [VarBase (.-VarBase classes) VarSub1 (.-VarSub1 classes) VarSub2 (.-VarSub2 classes) VarSub3 (.-VarSub3 classes)
              OverBase (.-OverBase classes) OverSub1 (.-OverSub1 classes) OverSub2 (.-OverSub2 classes) OverSub3 (.-OverSub3 classes)
              OvVarBase (.-OvVarBase classes) OvVarSub1 (.-OvVarSub1 classes) OvVarSub2 (.-OvVarSub2 classes) OvVarSub3 (.-OvVarSub3 classes)]
          (pr-str
            [(mapv check-var [(VarBase. 1) (VarSub1. 2) (VarSub2. 3) (VarSub3. 4)])
             (mapv check-over [(OverBase. 1) (OverSub1. 2) (OverSub2. 3) (OverSub3. 4)])
             (mapv check-ovvar [(OvVarBase. 1) (OvVarSub1. 2) (OvVarSub2. 3) (OvVarSub3. 4)])]))"##),
        "\"[[[true true true [:var 1 nil true nil true nil true false 0 nil] [:var 1 nil false 1 true nil true false 0 nil] [:var 1 nil false 1 false 2 true false 0 nil] [:var 1 nil false 1 false 2 false false 2 4] [:var 1 nil true nil true nil true false 0 nil] [:var 1 nil false 1 true nil true false 0 nil] [:var 1 nil false 1 false 2 false false 2 4] [:var 1 nil true nil true nil true false 0 nil] [:var 1 nil false 1 true nil true false 0 nil] [:var 1 nil false 1 false 2 false false 23 25] [:var 1 nil false 1 false 2 false false 23 25] [:var 1 nil false 1 true nil true false 0 nil] [:var 1 nil false 1 false 2 false false 1 3] [[:var 1 nil false 1 true nil true false 0 nil] [:var 1 nil false 2 true nil true false 0 nil]]] [true true true [:var 2 1 true nil true nil true false 0 nil] [:var 2 1 false 1 true nil true false 0 nil] [:var 2 1 false 1 false 2 true false 0 nil] [:var 2 1 false 1 false 2 false false 2 4] [:var 2 1 true nil true nil true false 0 nil] [:var 2 1 false 1 true nil true false 0 nil] [:var 2 1 false 1 false 2 false false 2 4] [:var 2 1 true nil true nil true false 0 nil] [:var 2 1 false 1 true nil true false 0 nil] [:var 2 1 false 1 false 2 false false 23 25] [:var 2 1 false 1 false 2 false false 23 25] [:var 2 1 false 1 true nil true false 0 nil] [:var 2 1 false 1 false 2 false false 1 3] [[:var 2 1 false 1 true nil true false 0 nil] [:var 2 1 false 2 true nil true false 0 nil]]] [true true true [:var 3 2 true nil true nil true false 0 nil] [:var 3 2 false 1 true nil true false 0 nil] [:var 3 2 false 1 false 2 true false 0 nil] [:var 3 2 false 1 false 2 false false 2 4] [:var 3 2 true nil true nil true false 0 nil] [:var 3 2 false 1 true nil true false 0 nil] [:var 3 2 false 1 false 2 false false 2 4] [:var 3 2 true nil true nil true false 0 nil] [:var 3 2 false 1 true nil true false 0 nil] [:var 3 2 false 1 false 2 false false 23 25] [:var 3 2 false 1 false 2 false false 23 25] [:var 3 2 false 1 true nil true false 0 nil] [:var 3 2 false 1 false 2 false false 1 3] [[:var 3 2 false 1 true nil true false 0 nil] [:var 3 2 false 2 true nil true false 0 nil]]] [true true true [:var 4 3 true nil true nil true false 0 nil] [:var 4 3 false 1 true nil true false 0 nil] [:var 4 3 false 1 false 2 true false 0 nil] [:var 4 3 false 1 false 2 false false 2 4] [:var 4 3 true nil true nil true false 0 nil] [:var 4 3 false 1 true nil true false 0 nil] [:var 4 3 false 1 false 2 false false 2 4] [:var 4 3 true nil true nil true false 0 nil] [:var 4 3 false 1 true nil true false 0 nil] [:var 4 3 false 1 false 2 false false 23 25] [:var 4 3 false 1 false 2 false false 23 25] [:var 4 3 false 1 true nil true false 0 nil] [:var 4 3 false 1 false 2 false false 1 3] [[:var 4 3 false 1 true nil true false 0 nil] [:var 4 3 false 2 true nil true false 0 nil]]]] [[true true true [:err \\\"Invalid arity: 0\\\"] [:ov1 1 nil 1] [:ov2 1 nil 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 0\\\"] [:ov1 1 nil 1] [:ov2 1 nil 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 0\\\"] [:ov1 1 nil 1] [:ov2 1 nil 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 25\\\"] [:ov1 1 nil 1] [:ov2 1 nil 1 2] [:err \\\"Invalid arity: 3\\\"] [[:ov1 1 nil 1] [:ov1 1 nil 2]] [[:ov2 1 nil 1 3] [:ov2 1 nil 2 4]] [:err \\\"Invalid arity: 3\\\"]] [true true true [:err \\\"Invalid arity: 0\\\"] [:ov1 2 1 1] [:ov2 2 1 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 0\\\"] [:ov1 2 1 1] [:ov2 2 1 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 0\\\"] [:ov1 2 1 1] [:ov2 2 1 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 25\\\"] [:ov1 2 1 1] [:ov2 2 1 1 2] [:err \\\"Invalid arity: 3\\\"] [[:ov1 2 1 1] [:ov1 2 1 2]] [[:ov2 2 1 1 3] [:ov2 2 1 2 4]] [:err \\\"Invalid arity: 3\\\"]] [true true true [:err \\\"Invalid arity: 0\\\"] [:ov1 3 2 1] [:ov2 3 2 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 0\\\"] [:ov1 3 2 1] [:ov2 3 2 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 0\\\"] [:ov1 3 2 1] [:ov2 3 2 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 25\\\"] [:ov1 3 2 1] [:ov2 3 2 1 2] [:err \\\"Invalid arity: 3\\\"] [[:ov1 3 2 1] [:ov1 3 2 2]] [[:ov2 3 2 1 3] [:ov2 3 2 2 4]] [:err \\\"Invalid arity: 3\\\"]] [true true true [:err \\\"Invalid arity: 0\\\"] [:ov1 4 3 1] [:ov2 4 3 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 0\\\"] [:ov1 4 3 1] [:ov2 4 3 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 0\\\"] [:ov1 4 3 1] [:ov2 4 3 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 25\\\"] [:ov1 4 3 1] [:ov2 4 3 1 2] [:err \\\"Invalid arity: 3\\\"] [[:ov1 4 3 1] [:ov1 4 3 2]] [[:ov2 4 3 1 3] [:ov2 4 3 2 4]] [:err \\\"Invalid arity: 3\\\"]]] [[true true true [:err \\\"Invalid arity: 0\\\"] [:ovv1 1 nil 1] [:err \\\"Invalid arity: 2\\\"] [:ovv+ 1 nil 1 2 3 0 nil] [:ovv+ 1 nil 1 2 3 2 5] [:err \\\"Invalid arity: 0\\\"] [:ovv1 1 nil 1] [:err \\\"Invalid arity: 2\\\"] [:ovv+ 1 nil 1 2 3 2 5] [:err \\\"Invalid arity: 0\\\"] [:ovv1 1 nil 1] [:err \\\"Invalid arity: 2\\\"] [:ovv+ 1 nil 1 2 3 0 nil] [:ovv+ 1 nil 1 2 3 22 25] [:ovv+ 1 nil 1 2 3 22 25] [:ovv1 1 nil 1] [:err \\\"Invalid arity: 2\\\"] [:ovv+ 1 nil 1 2 3 1 4] [[:ovv1 1 nil 1] [:ovv1 1 nil 2]] [:err \\\"Invalid arity: 2\\\"]] [true true true [:err \\\"Invalid arity: 0\\\"] [:ovv1 2 1 1] [:err \\\"Invalid arity: 2\\\"] [:ovv+ 2 1 1 2 3 0 nil] [:ovv+ 2 1 1 2 3 2 5] [:err \\\"Invalid arity: 0\\\"] [:ovv1 2 1 1] [:err \\\"Invalid arity: 2\\\"] [:ovv+ 2 1 1 2 3 2 5] [:err \\\"Invalid arity: 0\\\"] [:ovv1 2 1 1] [:err \\\"Invalid arity: 2\\\"] [:ovv+ 2 1 1 2 3 0 nil] [:ovv+ 2 1 1 2 3 22 25] [:ovv+ 2 1 1 2 3 22 25] [:ovv1 2 1 1] [:err \\\"Invalid arity: 2\\\"] [:ovv+ 2 1 1 2 3 1 4] [[:ovv1 2 1 1] [:ovv1 2 1 2]] [:err \\\"Invalid arity: 2\\\"]] [true true true [:err \\\"Invalid arity: 0\\\"] [:ovv1 3 2 1] [:err \\\"Invalid arity: 2\\\"] [:ovv+ 3 2 1 2 3 0 nil] [:ovv+ 3 2 1 2 3 2 5] [:err \\\"Invalid arity: 0\\\"] [:ovv1 3 2 1] [:err \\\"Invalid arity: 2\\\"] [:ovv+ 3 2 1 2 3 2 5] [:err \\\"Invalid arity: 0\\\"] [:ovv1 3 2 1] [:err \\\"Invalid arity: 2\\\"] [:ovv+ 3 2 1 2 3 0 nil] [:ovv+ 3 2 1 2 3 22 25] [:ovv+ 3 2 1 2 3 22 25] [:ovv1 3 2 1] [:err \\\"Invalid arity: 2\\\"] [:ovv+ 3 2 1 2 3 1 4] [[:ovv1 3 2 1] [:ovv1 3 2 2]] [:err \\\"Invalid arity: 2\\\"]] [true true true [:err \\\"Invalid arity: 0\\\"] [:ovv1 4 3 1] [:err \\\"Invalid arity: 2\\\"] [:ovv+ 4 3 1 2 3 0 nil] [:ovv+ 4 3 1 2 3 2 5] [:err \\\"Invalid arity: 0\\\"] [:ovv1 4 3 1] [:err \\\"Invalid arity: 2\\\"] [:ovv+ 4 3 1 2 3 2 5] [:err \\\"Invalid arity: 0\\\"] [:ovv1 4 3 1] [:err \\\"Invalid arity: 2\\\"] [:ovv+ 4 3 1 2 3 0 nil] [:ovv+ 4 3 1 2 3 22 25] [:ovv+ 4 3 1 2 3 22 25] [:ovv1 4 3 1] [:err \\\"Invalid arity: 2\\\"] [:ovv+ 4 3 1 2 3 1 4] [[:ovv1 4 3 1] [:ovv1 4 3 2]] [:err \\\"Invalid arity: 2\\\"]]]]\"\n"
    );
}

#[test]
fn js_subclass_nearest_wins_late_subclass_and_default_fallback_at_every_level() {
    assert_eq!(
        run(r##"
        (defn safe [f] (try (f) (catch :default e [:err (.-message e)])))

        ;; 1. Nearest wins: Base extended first (arities 1, 2), Sub1 extended with
        ;;    a different IFn (arity 1 only), Sub2 extends Sub1 (inherits Sub1, not Base).
        (def h1
          (js/eval "(function () {
            class Base { constructor(v) { this.v = v; } }
            class Sub1 extends Base {}
            class Sub2 extends Sub1 {}
            return {Base, Sub1, Sub2};
          })()"))
        (def H1Base (.-Base h1))
        (def H1Sub1 (.-Sub1 h1))
        (extend-type H1Base
          IFn
          (-invoke ([this a] [:b1 (.-v this) a])
                   ([this a b] [:b2 (.-v this) a b])))
        (extend-type H1Sub1
          IFn
          (-invoke ([this a] [:s1 (.-v this) a])))

        ;; 2. Subclass extended with variadic overriding Base's fixed arities,
        ;;    and subclass extended BEFORE Base is extended.
        (def h2
          (js/eval "(function () {
            class Base { constructor(v) { this.v = v; } }
            class SubVar extends Base {}
            class SubVarChild extends SubVar {}
            class SubFirst extends Base {}
            return {Base, SubVar, SubVarChild, SubFirst};
          })()"))
        (def H2SubFirst (.-SubFirst h2))
        (def H2Base (.-Base h2))
        (def H2SubVar (.-SubVar h2))
        (extend-type H2SubFirst
          IFn
          (-invoke ([this a] [:sf1 (.-v this) a])))
        (extend-type H2Base
          IFn
          (-invoke ([this a] [:b2-1 (.-v this) a])
                   ([this a b] [:b2-2 (.-v this) a b])))
        (extend-type H2SubVar
          IFn
          (-invoke ([this & xs] [:sv (.-v this) (vec xs)])))

        ;; 3. Late subclasses created AFTER extend-type (1, 2, 3 levels), plus
        ;;    interaction with extend-type default IFn.
        (def LateBase (js/eval "(class LateBase { constructor(v) { this.v = v; } })"))
        (extend-type default
          IFn
          (-invoke ([_ a] [:default a])))
        (extend-type LateBase
          IFn
          (-invoke ([this a] [:lb1 (.-v this) a])
                   ([this a b] [:lb2 (.-v this) a b])))
        (def late-maker
          (js/eval "(function (B) {
            class L1 extends B {}
            class L2 extends L1 {}
            class L3 extends L2 {}
            return {L1, L2, L3};
          })"))
        (def lates (late-maker LateBase))

        (let [B1 (.-Base h1) S1 (.-Sub1 h1) S2 (.-Sub2 h1)
              b1 (B1. 1) s1 (S1. 2) s2 (S2. 3)
              SV (.-SubVar h2) SVC (.-SubVarChild h2) SF (.-SubFirst h2)
              sv (SV. 4) svc (SVC. 5) sf (SF. 6)
              L1 (.-L1 lates) L2 (.-L2 lates) L3 (.-L3 lates)
              l1 (L1. 7) l2 (L2. 8) l3 (L3. 9)]
          (pr-str
            [;; h1: nearest wins and does not leak Base's arity 2 through apply/partial/map
             [(b1 :x) (b1 :x :y) (-invoke b1 :x :y) (apply b1 [:x :y])
              (s1 :x) (safe #(s1 :x :y)) (-invoke s1 :x) (safe #(-invoke s1 :x :y))
              (apply s1 [:x]) (safe #(apply s1 [:x :y])) (safe #((partial s1 :x) :y))
              (s2 :x) (safe #(s2 :x :y)) (-invoke s2 :x) (safe #(-invoke s2 :x :y))
              (apply s2 [:x]) (safe #(apply s2 [:x :y])) (safe #((partial s2 :x) :y))
              (vec (map s2 [:a :b]))]
             ;; h2: variadic override and subclass-extended-before-Base
             [(sv :a :b) (-invoke sv :a :b) (apply sv [:a :b])
              (svc :a :b) (-invoke svc :a :b) (apply svc [:a :b])
              (sf :a) (safe #(sf :a :b)) (-invoke sf :a) (safe #(-invoke sf :a :b))
              (apply sf [:a]) (safe #(apply sf [:a :b]))]
             ;; late subclasses created after extend-type; must win over default IFn
             [(l1 :a) (l1 :a :b) (-invoke l1 :a) (-invoke l1 :a :b) (apply l1 [:a :b])
              (l2 :a) (l2 :a :b) (-invoke l2 :a) (-invoke l2 :a :b) (apply l2 [:a :b])
              (l3 :a) (l3 :a :b) (-invoke l3 :a) (-invoke l3 :a :b) (apply l3 [:a :b])
              (safe #(l3 :a :b :c))
              (-invoke 42 :fallback)]]))"##),
        "\"[[[:b1 1 :x] [:b2 1 :x :y] [:b2 1 :x :y] [:b2 1 :x :y] [:s1 2 :x] [:err \\\"Invalid arity: 2\\\"] [:s1 2 :x] [:err \\\"Invalid arity: 2\\\"] [:s1 2 :x] [:err \\\"Invalid arity: 2\\\"] [:err \\\"Invalid arity: 2\\\"] [:s1 3 :x] [:err \\\"Invalid arity: 2\\\"] [:s1 3 :x] [:err \\\"Invalid arity: 2\\\"] [:s1 3 :x] [:err \\\"Invalid arity: 2\\\"] [:err \\\"Invalid arity: 2\\\"] [[:s1 3 :a] [:s1 3 :b]]] [[:sv 4 [:a :b]] [:sv 4 [:a :b]] [:sv 4 [:a :b]] [:sv 5 [:a :b]] [:sv 5 [:a :b]] [:sv 5 [:a :b]] [:sf1 6 :a] [:err \\\"Invalid arity: 2\\\"] [:sf1 6 :a] [:err \\\"Invalid arity: 2\\\"] [:sf1 6 :a] [:err \\\"Invalid arity: 2\\\"]] [[:lb1 7 :a] [:lb2 7 :a :b] [:lb1 7 :a] [:lb2 7 :a :b] [:lb2 7 :a :b] [:lb1 8 :a] [:lb2 8 :a :b] [:lb1 8 :a] [:lb2 8 :a :b] [:lb2 8 :a :b] [:lb1 9 :a] [:lb2 9 :a :b] [:lb1 9 :a] [:lb2 9 :a :b] [:lb2 9 :a :b] [:err \\\"Invalid arity: 3\\\"] [:default :fallback]]]\"\n"
    );
}

#[test]
fn non_ifn_protocols_on_js_subclasses_and_cljs_types_unchanged_at_every_level() {
    assert_eq!(
        run(r##"
        (defn safe [f] (try (f) (catch :default e [:err (.-message e)])))

        ;; User protocol and core protocols on 1/2/3-level JS class subclasses,
        ;; nearest-wins override, and late subclass.
        (defprotocol IGreet
          (greet [this who]))

        (def pclasses
          (js/eval "(function () {
            class PBase { constructor(v) { this.v = v; } }
            class PSub1 extends PBase {}
            class PSub2 extends PSub1 {}
            class PSub3 extends PSub2 {}
            class POver extends PSub1 {}
            class POverChild extends POver {}
            return {PBase, PSub1, PSub2, PSub3, POver, POverChild};
          })()"))

        (def PBase (.-PBase pclasses))
        (def POver (.-POver pclasses))
        (extend-type PBase
          IGreet
          (greet [this who] [:greet (.-v this) who])
          ICounted
          (-count [this] (.-v this))
          IDeref
          (-deref [this] [:deref (.-v this)])
          ILookup
          (-lookup ([this k] [:get (.-v this) k])
                   ([this k nf] [:get-nf (.-v this) k nf]))
          ISeqable
          (-seq [this] (list (.-v this)))
          IEquiv
          (-equiv [this other] (and (some? other) (= (.-v this) (.-v other))))
          IHash
          (-hash [this] (+ 700 (.-v this)))
          Object
          (toString [this] (str "P:" (.-v this))))

        (extend-type POver
          IGreet
          (greet [this who] [:over-greet (.-v this) who])
          ICounted
          (-count [this] (+ 100 (.-v this))))

        (def late-p
          ((js/eval "(function (B) { class PLate extends B {} return PLate; })")
           (.-PBase pclasses)))

        ;; deftype / defrecord / reify / specify! behaviour unchanged
        (deftype DT1 [v]
          IFn
          (-invoke [this a] [:dt1 v (undefined? a) a]))
        (defrecord Rec1 [v]
          IFn
          (-invoke [this a] [:rec1 v (undefined? a) a]))
        (let [PSub1 (.-PSub1 pclasses) PSub2 (.-PSub2 pclasses) PSub3 (.-PSub3 pclasses)
              POver (.-POver pclasses) POverChild (.-POverChild pclasses)
              s1 (PSub1. 1) s2 (PSub2. 2) s3 (PSub3. 3)
              ov (POver. 4) ovc (POverChild. 5) lp (late-p. 6)
              dt (DT1. 7)
              rc (Rec1. 8)
              rf (reify IFn (-invoke [_ a] [:rf (undefined? a) a]))
              sp (specify! #js {:v 9} IFn (-invoke ([this a] [:sp (.-v this) (undefined? a) a])))]
          (pr-str
            [;; Non-IFn protocols across 1, 2, 3 levels, override, and late subclass
             (mapv (fn [x]
                     [(satisfies? IGreet x) (implements? IGreet x) (greet x :hi)
                      (satisfies? ICounted x) (implements? ICounted x) (count x)
                      (satisfies? IDeref x) @x
                      (satisfies? ILookup x) (get x :k) (get x :k :nf)
                      (satisfies? ISeqable x) (vec (seq x))
                      (satisfies? IEquiv x) (= x (PSub3. (.-v x)))
                      (satisfies? IHash x) (hash x)
                      (.toString x)])
                   [s1 s2 s3 ov ovc lp])
             ;; deftype/defrecord/reify/specify! keep unchecked single-arity IFn
             [(dt) (dt :a) (dt :a :b) (-invoke dt :a)
              (rc) (rc :a) (rc :a :b) (-invoke rc :a)
              (rf) (rf :a) (rf :a :b) (-invoke rf :a)
              (sp) (sp :a) (sp :a :b) (-invoke sp :a)]]))"##),
        "\"[[[true true [:greet 1 :hi] true true 1 true [:deref 1] true [:get 1 :k] [:get-nf 1 :k :nf] true [1] true true true 701 \\\"P:1\\\"] [true true [:greet 2 :hi] true true 2 true [:deref 2] true [:get 2 :k] [:get-nf 2 :k :nf] true [2] true true true 702 \\\"P:2\\\"] [true true [:greet 3 :hi] true true 3 true [:deref 3] true [:get 3 :k] [:get-nf 3 :k :nf] true [3] true true true 703 \\\"P:3\\\"] [true true [:over-greet 4 :hi] true true 104 true [:deref 4] true [:get 4 :k] [:get-nf 4 :k :nf] true [4] true true true 704 \\\"P:4\\\"] [true true [:over-greet 5 :hi] true true 105 true [:deref 5] true [:get 5 :k] [:get-nf 5 :k :nf] true [5] true true true 705 \\\"P:5\\\"] [true true [:greet 6 :hi] true true 6 true [:deref 6] true [:get 6 :k] [:get-nf 6 :k :nf] true [6] true true true 706 \\\"P:6\\\"]] [[:dt1 7 true nil] [:dt1 7 false :a] [:dt1 7 false :a] [:dt1 7 false :a] [:rec1 8 true nil] [:rec1 8 false :a] [:rec1 8 false :a] [:rec1 8 false :a] [:rf true nil] [:rf false :a] [:rf false :a] [:rf false :a] [:sp 9 true nil] [:sp 9 false :a] [:sp 9 false :a] [:sp 9 false :a]]]\"\n"
    );
}

#[test]
fn js_builtin_subclasses_21_arity_override_and_edge_cases_at_every_level() {
    assert_eq!(
        run(r##"
        (defn safe [f] (try (f) (catch :default e [:err (.-message e)])))

        ;; Built-in JS class subclasses (Date -> SubDate -> SubDate2, Array -> SubArr)
        (def builtins
          (js/eval "(function () {
            class SubDate extends Date {}
            class SubDate2 extends SubDate {}
            class SubArr extends Array {}
            return {SubDate, SubDate2, SubArr};
          })()"))
        (extend-type js/Date
          IFn
          (-invoke ([d a] [:d1 (.getTime d) a])
                   ([d a b] [:d2 (.getTime d) a b])))
        (extend-type js/Array
          IFn
          (-invoke ([a x] [:a1 (alength a) x])))

        ;; 21-arity fixed IFn on Base overridden by 1-arity fixed IFn on Sub1
        (def h21
          (js/eval "(function () {
            class BigBase { constructor(v) { this.v = v; } }
            class BigSub extends BigBase {}
            return {BigBase, BigSub};
          })()"))
        (def BigBase (.-BigBase h21))
        (def BigSub (.-BigSub h21))
        (extend-type BigBase
          IFn
          (-invoke ([this a] [:big1 (.-v this) a])
                   ([this a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 a16 a17 a18 a19 a20 more]
                    [:big21 (.-v this) a1 a20 (count more)])))
        (extend-type BigSub
          IFn
          (-invoke ([this a] [:small1 (.-v this) a])))

        ;; JS subclass of an overloaded deftype inherits IFn
        (deftype OverDT [v]
          IFn
          (-invoke [_ a] [:dt1 v a])
          (-invoke [_ a b] [:dt2 v a b]))
        (def SubDT
          ((js/eval "(function (B) { function SubDT(v) { this.v = v; } SubDT.prototype = Object.create(B.prototype); SubDT.prototype.constructor = SubDT; return SubDT; })")
           OverDT))

        ;; Non-callable object with a throwing `call` getter and wildcard Proxy must not
        ;; throw or forge IFn via get traps on ifn?.
        (def throwing-call
          (js/eval "(function () { const o = {}; Object.defineProperty(o, 'call', { get() { throw new Error('getter-fired'); } }); return o; })()"))
        (def wildcard-proxy
          (js/eval "new Proxy({}, { get(_t, k) { return typeof k === 'symbol' ? () => 1 : undefined; } })"))

        (let [SubDate2 (.-SubDate2 builtins)
              SubArr (.-SubArr builtins)
              sd2 (SubDate2. 1234)
              sa (SubArr. 10 20 30)
              bb (BigBase. 1)
              bs (BigSub. 2)
              sdt (SubDT. 5)]
          (pr-str
            [[(ifn? sd2) (sd2 :x) (sd2 :x :y) (-invoke sd2 :x :y) (safe #(sd2))
              (ifn? sa) (sa :k) (-invoke sa :k) (safe #(sa :k :extra))]
             [(apply bb (range 1 26))
              (bs :z)
              (safe #(apply bs (range 1 26)))]
             [(ifn? sdt) (sdt :a) (sdt :a :b) (-invoke sdt :a :b) (safe #(sdt))]
             [(ifn? throwing-call) (satisfies? IFn throwing-call) (implements? IFn throwing-call)
              (ifn? wildcard-proxy)]]))"##),
        "\"[[true [:d1 1234 :x] [:d2 1234 :x :y] [:d2 1234 :x :y] [:err \\\"Invalid arity: 0\\\"] true [:a1 3 :k] [:a1 3 :k] [:err \\\"Invalid arity: 2\\\"]] [[:big21 1 1 20 5] [:small1 2 :z] [:err \\\"Invalid arity: 25\\\"]] [true [:dt1 5 :a] [:dt2 5 :a :b] [:dt2 5 :a :b] [:err \\\"Invalid arity: 0\\\"]] [false false false false]]\"\n"
    );
}

#[test]
fn own_key_counts_specify_apply_object_ifn_and_value_proxies_at_every_level() {
    assert_eq!(
        run(r##"
        (defn safe [f] (try (f) (catch :default e [:err (.-name e) (.-message e)])))
        (defn own-count [o] (alength (js/Object.getOwnPropertyNames o)))
        (def app (identity apply))

        ;; Extended JS class with arities 1 and 2
        (def Box (js/eval "(class Box { constructor(v) { this.v = v; } })"))
        (def box-proto-0 (own-count (.-prototype Box)))
        (extend-type Box
          IFn
          (-invoke ([this x] [:b1 (.-v this) x])
                   ([this x y] [:b2 (.-v this) x y])))
        (def box-proto-added (- (own-count (.-prototype Box)) box-proto-0))

        ;; specify! on Box instance (single arity & multi-arity): only defined slots written,
        ;; and apply reaches specify! (never inheriting Box's arity 2).
        (def b-sp1 (Box. 7))
        (def b-sp1-0 (own-count b-sp1))
        (specify! b-sp1 IFn (-invoke ([this x] [:sp1 (.-v this) x])))
        (def b-sp1-added (- (own-count b-sp1) b-sp1-0))

        (def b-sp2 (Box. 8))
        (def b-sp2-0 (own-count b-sp2))
        (specify! b-sp2 IFn
          (-invoke ([this x] [:sp2-1 (.-v this) x])
                   ([this x y z] [:sp2-3 (.-v this) x y z])))
        (def b-sp2-added (- (own-count b-sp2) b-sp2-0))

        ;; specify! on a vector writes only the 4 defined IFn slots (no ifn$LKEY on cell)
        (def v-raw [10 20])
        (def v-0 (own-count v-raw))
        (specify! v-raw IFn (-invoke ([_ x] [:spvec x])))
        (def v-added (- (own-count v-raw) v-0))

        ;; Three value-Proxy cases (over extended instance, over plain object, revoked)
        (def proxies
          (js/eval "(function (Box) {
            const pExt = new Proxy(new Box(9), { get(t, k, r) { return Reflect.get(t, k, r); } });
            const pPlain = new Proxy({}, { get(t, k, r) { return Reflect.get(t, k, r); } });
            const rev = Proxy.revocable({}, {});
            rev.revoke();
            return {pExt, pPlain, pRev: rev.proxy};
          })"))
        (def ps (proxies Box))
        (def p-ext (.-pExt ps))
        (def p-plain (.-pPlain ps))
        (def p-rev (.-pRev ps))
        (def proxy-results
          [(ifn? p-ext) (p-ext :a) (-invoke p-ext :a :b) (apply p-ext [:a])
           (ifn? p-plain)
           (first (safe #(ifn? p-rev)))
           (second (safe #(ifn? p-rev)))])

        ;; Null-prototype class extended with IFn after another IFn class (no isPrototypeOf crash),
        ;; plus a subclass of it and clean TypeError messages on non-IFn apply.
        (def np-classes
          (js/eval "(function () {
            function NP(v) { this.v = v; }
            NP.prototype = Object.create(null);
            function NPSub(v) { this.v = v; }
            NPSub.prototype = Object.create(NP.prototype);
            return {NP, NPSub};
          })()"))
        (def NP (.-NP np-classes))
        (def NPSub (.-NPSub np-classes))
        (extend-type NP
          Object
          (toString [this] (str "NP:" (.-v this)))
          IFn
          (-invoke ([this x] [:np1 (.-v this) x])
                   ([this x y] [:np2 (.-v this) x y])))
        (def np-inst (NP. 7))
        (def nps-inst (NPSub. 8))
        (def np-pre [(.toString np-inst) (np-inst :a) (app np-inst [:a :b]) (nps-inst :a) (app nps-inst [:a :b])])
        (extend-type NPSub IFn (-invoke ([this x] [:nps1 (.-v this) x])))
        (def np-post [(app nps-inst [:a]) (safe #(app nps-inst [:a :b]))])

        (defn clean-te [f]
          (try (f) :ok
               (catch :default e
                 [(instance? js/TypeError e)
                  (not (.includes (.-message e) "intermediate value"))])))
        (def non-ifn-te
          [(clean-te #(app (js-obj) [1]))
           (clean-te #(app (js/Object.create nil) [1]))
           (clean-te #(app (js-obj) [1 2 3 4 5]))])

        ;; Extend js/Array and js/Object: no 22 shadow slots, specify! stays 4 keys on plain objects,
        ;; and -invoke on deftype/Error/plain-fn reaches Object's IFn or fn.call,
        ;; while 21+ arg Var apply still works.
        (deftype PlainDT [v])
        (defn many [& xs] [(count xs) (first xs) (last xs)])
        (def arr-proto-0 (own-count (.-prototype js/Array)))
        (extend-type js/Array IFn (-invoke ([a x] [:arr (alength a) x])))
        (def arr-proto-added (- (own-count (.-prototype js/Array)) arr-proto-0))
        (def arr-has-arity5 (js* "'cljs$core$IFn$_invoke$arity$5' in []"))

        (def obj-proto-0 (own-count (.-prototype js/Object)))
        (extend-type js/Object IFn (-invoke ([o x] [:obj x])))
        (def obj-proto-added (- (own-count (.-prototype js/Object)) obj-proto-0))
        (def obj-has-arity5 (js* "'cljs$core$IFn$_invoke$arity$5' in {}"))

        (def plain-o (js-obj))
        (specify! plain-o IFn (-invoke ([_ x] [:po x])))
        (def plain-o-added (own-count plain-o))

        ;; Reverse-order override (Sub extended before Base) and specify!-then-extend-type
        (def RevClasses (js/eval "(function () { class RB { constructor(v) { this.v = v; } } class RS extends RB {} return {RB, RS}; })()"))
        (def RevBase (.-RB RevClasses))
        (def RevSub (.-RS RevClasses))
        (extend-type RevSub IFn (-invoke ([s x] [:rs1 (.-v s) x])))
        (extend-type RevBase IFn (-invoke ([s x] [:rb1 (.-v s) x]) ([s x y] [:rb2 (.-v s) x y])))

        (def SpFirst (js/eval "(class SpFirst { constructor(v) { this.v = v; } })"))
        (def sf-inst (SpFirst. 4))
        (specify! sf-inst IFn (-invoke ([s x] [:sf1 (.-v s) x])))
        (extend-type SpFirst IFn (-invoke ([s x] [:spb1 (.-v s) x]) ([s x y] [:spb2 (.-v s) x y])))

        ;; Cross-realm and replaced-.call JS functions still use cljs$core$IFn$_invoke$arity$1
        (def custom-fns
          (js/eval "(function () {
            const vm = require('node:vm');
            const xf = vm.runInNewContext('(function(x){ return x + 1; })');
            xf.cljs$core$IFn$_invoke$arity$1 = function(x) { return x + 200; };
            const rf = function(x) { return x + 1; };
            rf.call = function(_s, x) { return x + 50; };
            rf.cljs$core$IFn$_invoke$arity$1 = function(x) { return x + 300; };
            return {xf, rf};
          })()"))
        (def xfn (.-xf custom-fns))
        (def rfn (.-rf custom-fns))
        (def v-clean [30 40])
        (def num-v (identity 42))
        (def str-v (identity "hi"))

        (pr-str
          [box-proto-added
           b-sp1-added (b-sp1 1 2) (apply b-sp1 [1 2])
           b-sp2-added (b-sp2 1) (safe #(apply b-sp2 [1 2])) (apply b-sp2 [1 2 3])
           v-added (v-raw 1) (apply v-raw [1])
           proxy-results
           arr-proto-added arr-has-arity5
           obj-proto-added obj-has-arity5 plain-o-added
           (-invoke (PlainDT. 1) :k)
           (app (PlainDT. 1) [:k])
           (-invoke (js/Error. "e") :k)
           (-invoke (fn [x] [:fn x]) :k)
           [(ifn? num-v) (num-v :k) (-invoke num-v :k) (app num-v [:k])
            (ifn? str-v) (str-v :k) (-invoke str-v :k) (app str-v [:k])]
           (app v-clean [0])
           (app v-clean '(0))
           (app {:a 1} [:a])
           (app {:a 1} '(:a))
           (app #{:a} [:a])
           (app #{:a} '(:a))
           (app (fn [x] (+ x 10)) [0])
           (app (fn [x] (+ x 10)) '(0))
           (-invoke v-clean 0)
           (-invoke {:a 1} :a)
           (-invoke #{:a} :a)
           (app (RevSub. 3) [9])
           (safe #(app (RevSub. 3) [9 10]))
           (app sf-inst [9 10])
           np-pre
           np-post
           non-ifn-te
           [(app xfn [5]) (app #'xfn [5]) (app (with-meta xfn {:a 1}) [5])
            (app rfn [5]) (app #'rfn [5]) (app (with-meta rfn {:a 1}) [5])]
           (apply #'many (range 1 26))])"##),
        "\"[6 4 [:sp1 7 1] [:sp1 7 1] 5 [:sp2-1 8 1] [:err \\\"Error\\\" \\\"Invalid arity: 2\\\"] [:sp2-3 8 1 2 3] 4 [:spvec 1] [:spvec 1] [true [:b1 9 :a] [:b2 9 :a :b] [:b1 9 :a] false :err \\\"TypeError\\\"] 5 false 4 false 4 [:obj :k] [:obj :k] [:obj :k] [:fn :k] [true [:obj :k] [:obj :k] [:obj :k] true [:obj :k] [:obj :k] [:obj :k]] 30 30 1 1 :a :a 10 10 30 1 :a [:rs1 3 9] [:err \\\"Error\\\" \\\"Invalid arity: 2\\\"] [:sf1 4 9] [\\\"NP:7\\\" [:np1 7 :a] [:np2 7 :a :b] [:np1 8 :a] [:np2 8 :a :b]] [[:nps1 8 :a] [:err \\\"Error\\\" \\\"Invalid arity: 2\\\"]] [[true true] [true true] [true true]] [205 205 205 305 305 305] [25 1 25]]\"\n"
    );
}

#[test]
fn guarded_slot_agreement_visibility_and_reextension_at_every_level() {
    assert_eq!(
        run(r##"
        (defn err-info [f]
          (try (f)
               (catch :default e
                 [:err (.-name e) (instance? js/TypeError e) (.-message e)])))
        (def for-in-has
          (js/eval "(function (obj, k) { for (const p in obj) { if (p === k) return true; } return false; })"))
        (def app (identity apply))

        (def cs
          (js/eval "(function () {
            class Base { constructor(v) { this.v = v; } }
            class Sub extends Base {}
            class Grand extends Sub {}
            return {Base, Sub, Grand};
          })()"))
        (def Base (.-Base cs))
        (def Sub (.-Sub cs))
        (def Grand (.-Grand cs))

        (extend-type Base
          IFn
          (-invoke ([b a] [:b1 (.-v b) a])
                   ([b a c] [:b2 (.-v b) a c])
                   ([b a1 a2 a3 a4 a5] [:b5 (.-v b) a1 a5])))
        (extend-type Sub
          IFn
          (-invoke ([s a] [:s1 (.-v s) a])))

        (def s (Sub. 7))
        (def g (Grand. 8))
        (def k2 "cljs$core$IFn$_invoke$arity$2")
        (def k5 "cljs$core$IFn$_invoke$arity$5")

        ;; Guarded prototype slots make direct call, -invoke, apply (vec/list/lazy/5-arg),
        ;; ifn?, and fn? agree and throw Error ("Invalid arity: N", never TypeError),
        ;; without writing shadow keys onto Sub.prototype or specify! instances and with
        ;; nothing new visible through js-keys, Object.keys, for..in, JSON.stringify, or pr-str.
        (def for-in-has-internal
          (js/eval "(function (obj) { for (const p in obj) { if (p === 'call' || p === 'apply' || p.startsWith('ifn$') || p.startsWith('cljs$core$IFn$$') || p.startsWith('$')) return true; } return false; })"))
        (def has-internal-key
          (js/eval "(function (arr) { return arr.some(p => p === 'call' || p === 'apply' || p.startsWith('ifn$') || p.startsWith('cljs$core$IFn$$') || p.startsWith('$')); })"))
        (def shadowed-check
          (mapv (fn [inst]
                  [(ifn? inst) (fn? inst)
                   (inst :x) (-invoke inst :x) (app inst [:x])
                   (err-info #(inst :x :y))
                   (err-info #(-invoke inst :x :y))
                   (err-info #(app inst [:x :y]))
                   (err-info #(app inst '(:x :y)))
                   (err-info #(app inst (lazy-seq [:x :y])))
                   (err-info #(inst 1 2 3 4 5))
                   (err-info #(-invoke inst 1 2 3 4 5))
                   (err-info #(app inst [1 2 3 4 5]))
                   (not (has-internal-key (js-keys inst)))
                   (not (.includes (js/Object.keys inst) k2))
                   (not (.includes (js/Object.keys (.-prototype Sub)) k2))
                   (not (js/Object.prototype.hasOwnProperty.call (.-prototype Sub) k2))
                   (not (for-in-has-internal inst))
                   (not (.includes (js/JSON.stringify inst) k2))
                   (not (.includes (pr-str inst) k2))])
                [s g]))

        ;; specify! on a Base instance adds zero shadows (no k2/k5 own key) and stays hidden from
        ;; js-keys, Object.keys, for..in (internal keys), JSON, and printing.
        (def bsp (Base. 9))
        (specify! bsp
          IFn
          (-invoke ([this a] [:sp1 (.-v this) a])
                   ([this a c d] [:sp3 (.-v this) a c d])))
        (def sp-check
          [(ifn? bsp) (fn? bsp)
           (bsp :x) (err-info #(bsp :x :y)) (err-info #(-invoke bsp :x :y)) (err-info #(app bsp [:x :y]))
           (err-info #(app bsp [1 2 3 4 5]))
           (not (has-internal-key (js-keys bsp)))
           (not (.includes (js/Object.keys bsp) k2))
           (not (js/Object.prototype.hasOwnProperty.call bsp k2))
           (not (for-in-has-internal bsp))
           (not (.includes (js/JSON.stringify bsp) k2))
           (not (.includes (pr-str bsp) k2))])

        ;; Later extension of Sub adding back arities 2 and 5 works; re-extending dropping
        ;; arity 5 makes arity 5 throw Invalid arity: 5 again across call, -invoke, and apply.
        (extend-type Sub
          IFn
          (-invoke ([this a] [:s1-new (.-v this) a])
                   ([this a c] [:s2-new (.-v this) a c])
                   ([this a1 a2 a3 a4 a5] [:s5-new (.-v this) a1 a5])))
        (def reext-check
          (mapv (fn [inst]
                  [(inst :x) (inst :x :y) (-invoke inst :x :y)
                   (app inst [:x :y]) (app inst '(:x :y))
                   (inst 1 2 3 4 5) (-invoke inst 1 2 3 4 5) (app inst [1 2 3 4 5])
                   (err-info #(app inst [:x :y :z]))])
                [s g]))
        (extend-type Sub
          IFn
          (-invoke ([this a] [:s1-drop (.-v this) a])))
        (def drop-check
          [(s :x) (err-info #(s 1 2 3 4 5)) (err-info #(-invoke s 1 2 3 4 5)) (err-info #(app s [1 2 3 4 5]))
           (g :x) (err-info #(app g [1 2 3 4 5]))
           (js/Object.prototype.hasOwnProperty.call (.-prototype Sub) k5)])

        (pr-str [shadowed-check sp-check reext-check drop-check])"##),
        "\"[[[true false [:s1 7 :x] [:s1 7 :x] [:s1 7 :x] [:err \\\"Error\\\" false \\\"Invalid arity: 2\\\"] [:err \\\"Error\\\" false \\\"Invalid arity: 2\\\"] [:err \\\"Error\\\" false \\\"Invalid arity: 2\\\"] [:err \\\"Error\\\" false \\\"Invalid arity: 2\\\"] [:err \\\"Error\\\" false \\\"Invalid arity: 2\\\"] [:err \\\"Error\\\" false \\\"Invalid arity: 5\\\"] [:err \\\"Error\\\" false \\\"Invalid arity: 5\\\"] [:err \\\"Error\\\" false \\\"Invalid arity: 5\\\"] true true true true true true true] [true false [:s1 8 :x] [:s1 8 :x] [:s1 8 :x] [:err \\\"Error\\\" false \\\"Invalid arity: 2\\\"] [:err \\\"Error\\\" false \\\"Invalid arity: 2\\\"] [:err \\\"Error\\\" false \\\"Invalid arity: 2\\\"] [:err \\\"Error\\\" false \\\"Invalid arity: 2\\\"] [:err \\\"Error\\\" false \\\"Invalid arity: 2\\\"] [:err \\\"Error\\\" false \\\"Invalid arity: 5\\\"] [:err \\\"Error\\\" false \\\"Invalid arity: 5\\\"] [:err \\\"Error\\\" false \\\"Invalid arity: 5\\\"] true true true true true true true]] [true false [:sp1 9 :x] [:err \\\"Error\\\" false \\\"Invalid arity: 2\\\"] [:err \\\"Error\\\" false \\\"Invalid arity: 2\\\"] [:err \\\"Error\\\" false \\\"Invalid arity: 2\\\"] [:err \\\"Error\\\" false \\\"Invalid arity: 5\\\"] true true true true true true] [[[:s1-new 7 :x] [:s2-new 7 :x :y] [:s2-new 7 :x :y] [:s2-new 7 :x :y] [:s2-new 7 :x :y] [:s5-new 7 1 5] [:s5-new 7 1 5] [:s5-new 7 1 5] [:err \\\"Error\\\" false \\\"Invalid arity: 3\\\"]] [[:s1-new 8 :x] [:s2-new 8 :x :y] [:s2-new 8 :x :y] [:s2-new 8 :x :y] [:s2-new 8 :x :y] [:s5-new 8 1 5] [:s5-new 8 1 5] [:s5-new 8 1 5] [:err \\\"Error\\\" false \\\"Invalid arity: 3\\\"]]] [[:s1-drop 7 :x] [:err \\\"Error\\\" false \\\"Invalid arity: 5\\\"] [:err \\\"Error\\\" false \\\"Invalid arity: 5\\\"] [:err \\\"Error\\\" false \\\"Invalid arity: 5\\\"] [:s1-drop 8 :x] [:err \\\"Error\\\" false \\\"Invalid arity: 5\\\"] true]]\"\n"
    );
}

#[test]
fn specify_before_ancestor_and_set_prototype_of_limit_at_every_level() {
    assert_eq!(
        run(r##"
        (defn err-msg [f]
          (try (f)
               (catch :default e
                 [:err (.-name e) (.-message e)])))
        (def app (if (= (.-length js/process.argv) 999) list apply))

        ;; Multi-arity & single-arity specify! on a subclass instance BEFORE its
        ;; ancestor class is extended with IFn agree across call, -invoke, and apply.
        (def sp-classes
          (js/eval "(function () {
            class SpBase { constructor(v) { this.v = v; } }
            class SpSub extends SpBase {}
            return {SpBase, SpSub};
          })()"))
        (def SpBase (.-SpBase sp-classes))
        (def SpSub (.-SpSub sp-classes))
        (def s1 (SpSub. 11))
        (def s2 (SpSub. 12))
        (specify! s1
          IFn
          (-invoke ([this x] [:s1-1 (.-v this) x])
                   ([this x y z] [:s1-3 (.-v this) x y z])))
        (specify! s2
          IFn
          (-invoke ([this x] [:s2-1 (.-v this) x])))
        (extend-type SpBase
          IFn
          (-invoke ([this x] [:b1 (.-v this) x])
                   ([this x y] [:b2 (.-v this) x y])))
        (def sp-before
          [(s1 :a)
           (err-msg #(s1 :a :b))
           (err-msg #(-invoke s1 :a :b))
           (err-msg #(app s1 [:a :b]))
           (err-msg #(app s1 '(:a :b)))
           (s2 :a :b)
           (-invoke s2 :a :b)
           (app s2 [:a :b])
           (app (SpSub. 13) [:a :b])])

        ;; Object.setPrototypeOf after IFn extension also agrees across call, -invoke,
        ;; and apply because Z.prototype's arity$2 checks this.call === callZ.
        (def rep-classes
          (js/eval "(function () { class Z {} class S {} return {Z, S}; })()"))
        (def Z (.-Z rep-classes))
        (def S (.-S rep-classes))
        (extend-type Z
          IFn
          (-invoke ([_ _] "z1")
                   ([_ _ _] "z2")))
        (extend-type S
          IFn
          (-invoke ([_ _] "s1")))
        (js/Object.setPrototypeOf (.-prototype S) (.-prototype Z))
        (def rs (S.))
        (def rep-pin
          [(err-msg #(rs 1 2))
           (err-msg #(-invoke rs 1 2))
           (err-msg #(app rs [1 2]))
           (app rs [1])])

        ;; Documented limit: inline multi-arity deftype keeps master's unguarded arity$N
        ;; slots, so specify! dropping an arity on an instance of it still hits deftype's
        ;; arity$2 under apply (same as master).
        (deftype MultiDT [v]
          IFn
          (-invoke [_ a] [:mdt1 v a])
          (-invoke [_ a b] [:mdt2 v a b]))
        (def mdt (MultiDT. 5))
        (specify! mdt IFn (-invoke ([_ a] [:msp1 a])))
        (def mdt-pin
          [(mdt 1 2)
           (-invoke mdt 1 2)
           (app mdt [1 2])])

        (pr-str [sp-before rep-pin mdt-pin])"##),
        "\"[[[:s1-1 11 :a] [:err \\\"Error\\\" \\\"Invalid arity: 2\\\"] [:err \\\"Error\\\" \\\"Invalid arity: 2\\\"] [:err \\\"Error\\\" \\\"Invalid arity: 2\\\"] [:err \\\"Error\\\" \\\"Invalid arity: 2\\\"] [:s2-1 12 :a] [:s2-1 12 :a] [:s2-1 12 :a] [:b2 13 :a :b]] [[:err \\\"Error\\\" \\\"Invalid arity: 2\\\"] [:err \\\"Error\\\" \\\"Invalid arity: 2\\\"] [:err \\\"Error\\\" \\\"Invalid arity: 2\\\"] \\\"s1\\\"] [[:msp1 1] [:msp1 1] [:mdt2 5 1 2]]]\"\n"
    );
}

#[test]
fn six_orders_builtin_subclasses_object_create_proxy_protos_and_lazy_counts_at_every_level() {
    assert_eq!(
        run(r##"
        (defn err-msg [f]
          (try (f) (catch :default e [:err (.-name e) (.-message e)])))
        (def app (if (= (.-length js/process.argv) 999) list apply))
        (def own-added
          (js/eval "(function (obj, before) {
            const set = new Set(before);
            return Object.getOwnPropertyNames(obj)
              .filter(k => !set.has(k))
              .map(k => (k === 'apply' || k === 'call' || k.startsWith('cljs$core$IFn$_invoke$arity$')) ? k : '<keyed>')
              .sort();
          })"))

        ;; 1. All 6 extension orders of a 3-level chain A -> B -> C (plus D extends C)
        ;;    with instances created BEFORE any extension.
        (def orders [[0 1 2] [0 2 1] [1 0 2] [1 2 0] [2 0 1] [2 1 0]])
        (def six-order-ok
          (every?
            (fn [ord]
              (let [cs (js/eval "(function () {
                          class A { constructor(v) { this.v = v; } }
                          class B extends A {}
                          class C extends B {}
                          class D extends C {}
                          return {A, B, C, D};
                        })()")
                    A (.-A cs) B (.-B cs) C (.-C cs) D (.-D cs)
                    preA (A. 1) preB (B. 2) preC (C. 3) preD (D. 4)
                    exts [(fn [] (extend-type A IFn
                                   (-invoke ([s x] [:a1 (.-v s) x])
                                            ([s x y] [:a2 (.-v s) x y])
                                            ([s x y z] [:a3 (.-v s) x y z]))))
                          (fn [] (extend-type B IFn
                                   (-invoke ([s x] [:b1 (.-v s) x])
                                            ([s x y] [:b2 (.-v s) x y]))))
                          (fn [] (extend-type C IFn
                                   (-invoke ([s x] [:c1 (.-v s) x]))))]]
                (doseq [idx ord] ((nth exts idx)))
                (and
                  (= [:a3 1 7 8 9] (app preA [7 8 9]))
                  (= [:b2 2 7 8] (app preB [7 8]))
                  (= [:err "Error" "Invalid arity: 3"] (err-msg #(app preB [7 8 9])))
                  (every?
                    (fn [inst]
                      (and (ifn? inst) (not (fn? inst))
                           (= [:c1 (.-v inst) 7] (inst 7))
                           (= [:c1 (.-v inst) 7] (-invoke inst 7))
                           (= [:c1 (.-v inst) 7] (app inst [7]))
                           (= [:err "Error" "Invalid arity: 2"] (err-msg #(inst 7 8)))
                           (= [:err "Error" "Invalid arity: 2"] (err-msg #(-invoke inst 7 8)))
                           (= [:err "Error" "Invalid arity: 2"] (err-msg #(app inst [7 8])))
                           (= [:err "Error" "Invalid arity: 2"] (err-msg #(app inst '(7 8))))
                           (= [:err "Error" "Invalid arity: 3"] (err-msg #(app inst [7 8 9])))))
                    [preC preD (C. 5) (D. 6)]))))
            orders))

        ;; 2. Two unrelated hierarchies stay independent.
        (def h-pair
          (js/eval "(function () {
            class H1 { constructor(v) { this.v = v; } }
            class H1S extends H1 {}
            class H2 { constructor(v) { this.v = v; } }
            class H2S extends H2 {}
            return {H1, H1S, H2, H2S};
          })()"))
        (def H1 (.-H1 h-pair)) (def H1S (.-H1S h-pair))
        (def H2 (.-H2 h-pair)) (def H2S (.-H2S h-pair))
        (extend-type H1 IFn (-invoke ([s x] [:h1 (.-v s) x])))
        (extend-type H2 IFn (-invoke ([s x y] [:h2 (.-v s) x y])))
        (def two-hierarchies
          [(app (H1S. 1) [9]) (err-msg #(app (H1S. 1) [9 10]))
           (app (H2S. 2) [9 10]) (err-msg #(app (H2S. 2) [9]))])

        ;; 3. Subclasses of Map, Error, and Function (with multi-level + override).
        (def builtin-subs
          (js/eval "(function () {
            class SubMap extends Map {}
            class SubMap2 extends SubMap {}
            class SubErr extends Error {}
            class SubErr2 extends SubErr {}
            class SubFn extends Function {}
            class SubFn2 extends SubFn {}
            return {SubMap, SubMap2, SubErr, SubErr2, SubFn, SubFn2};
          })()"))
        (def SubMap2 (.-SubMap2 builtin-subs))
        (def SubErr2 (.-SubErr2 builtin-subs))
        (def SubFn (.-SubFn builtin-subs))
        (def SubFn2 (.-SubFn2 builtin-subs))
        (extend-type js/Map IFn
          (-invoke ([m k] (.get m k))
                   ([m k nf] (if (.has m k) (.get m k) nf))))
        (extend-type js/Error IFn
          (-invoke ([e tag] [tag (.-message e)])))
        (extend-type SubFn IFn
          (-invoke ([f x] [:sf1 (.-tag f) x])
                   ([f x y] [:sf2 (.-tag f) x y])))
        (def sm (SubMap2. #js [#js ["k" 42]]))
        (def se (SubErr2. "boom"))
        (def sf (SubFn2. "return 0"))
        (set! (.-tag sf) "fn2")
        (def builtin-sub-res
          [[(ifn? sm) (fn? sm) (sm "k") (-invoke sm "miss" 99) (app sm ["k"]) (err-msg #(app sm []))]
           [(ifn? se) (fn? se) (se :e) (-invoke se :e) (app se [:e]) (err-msg #(app se [:e :x]))]
           [(ifn? sf) (fn? sf) (sf 1) (-invoke sf 1 2) (app sf [1 2])]])
        (extend-type SubFn2 IFn (-invoke ([f x] [:sf2-only (.-tag f) x])))
        (def subfn-over-res [(app sf [1]) (err-msg #(app sf [1 2]))])

        ;; 4. Object.create(proto) multi-level chains and Proxy prototypes (no crash, no hang).
        (def proto-checks
          (let [o1 (js/Object.create (.-prototype H1))
                _ (set! (.-v o1) 77)
                o2 (js/Object.create o1)
                o3 (js/Object.create o2)
                tp (js/Object.create (js/Proxy. (.-prototype H1) #js {}))
                _ (set! (.-v tp) 88)
                plain-p (js/Object.create (js/Proxy. #js {} #js {}))
                wild-p (js/Object.create (js/Proxy. #js {} #js {:get (fn [] 1)}))
                null-gp (js/Proxy. #js {} #js {:getPrototypeOf (fn [] nil)})
                inf-gp (js/Proxy. #js {} #js {:getPrototypeOf (fn [] (js/Proxy. #js {} #js {:get (fn [] js/undefined)}))})
                ProxyCls (js/eval "(function () { function PC() {} PC.prototype = new Proxy({}, {}); return PC; })()")]
            (extend-type ProxyCls IFn (-invoke ([_ x] [:pp x])))
            [(ifn? o3) (o3 5) (-invoke o3 5) (app o3 [5])
             (ifn? tp) (tp 6) (app tp [6])
             (ifn? plain-p)
             (boolean? (ifn? wild-p))
             (ifn? null-gp)
             (ifn? inf-gp)
             (app (ProxyCls.) [9])]))

        ;; 5. Lazy-tail realization count on variadic subclass + receiver identity above 20 args.
        (def lv-classes
          (js/eval "(function () {
            class LVBase { constructor(v) { this.v = v; } }
            class LVSub extends LVBase {}
            return {LVBase, LVSub};
          })()"))
        (def LVBase (.-LVBase lv-classes))
        (def LVSub (.-LVSub lv-classes))
        (extend-type LVBase IFn
          (-invoke ([this a & xs] [(.-v this) a (first xs)])))
        (def realized (atom 0))
        (defn tracked-lazy [k lim]
          (lazy-seq
            (when (< k lim)
              (swap! realized inc)
              (cons k (tracked-lazy (inc k) lim)))))
        (def lv-inst (LVSub. 5))
        (def lv-res (app lv-inst (tracked-lazy 10 1000)))
        (def lv-count @realized)
        (def lv-25-res (app lv-inst (range 1 26)))

        ;; 6. Exact own-key lists of prototypes and shared call identity on specify!/reify.
        (def KeyBase (js/eval "(class KeyBase {})"))
        (def KeySub (js/eval "(function (B) { class KeySub extends B {} return KeySub; })"))
        (def KeySubC (KeySub KeyBase))
        (def kb0 (js/Object.getOwnPropertyNames (.-prototype KeyBase)))
        (def ks0 (js/Object.getOwnPropertyNames (.-prototype KeySubC)))
        (extend-type KeyBase IFn (-invoke ([_ x] x) ([_ x y] y)))
        (extend-type KeySubC IFn (-invoke ([_ x] x)))
        (def kb-keys (vec (own-added (.-prototype KeyBase) kb0)))
        (def ks-keys (vec (own-added (.-prototype KeySubC) ks0)))
        (def sp-a (specify! (KeyBase.) IFn (-invoke ([_ x] x))))
        (def sp-b (specify! #js {} IFn (-invoke ([_ x] x))))
        (def rf-a (reify IFn (-invoke [_ x] x)))
        (def shared-call-ok
          [(identical? (.-call sp-a) (.-call sp-b))
           (identical? (.-call sp-a) (.-call rf-a))
           (not (identical? (.-call sp-a) (.-call (.-prototype KeyBase))))])

        (pr-str
          [six-order-ok
           two-hierarchies
           builtin-sub-res
           subfn-over-res
           proto-checks
           [lv-res (<= lv-count 3) lv-25-res]
           [kb-keys ks-keys shared-call-ok]])"##),
        "\"[true [[:h1 1 9] [:err \\\"Error\\\" \\\"Invalid arity: 2\\\"] [:h2 2 9 10] [:err \\\"Error\\\" \\\"Invalid arity: 1\\\"]] [[true false 42 99 42 [:err \\\"Error\\\" \\\"Invalid arity: 0\\\"]] [true false [:e \\\"boom\\\"] [:e \\\"boom\\\"] [:e \\\"boom\\\"] [:err \\\"Error\\\" \\\"Invalid arity: 2\\\"]] [true true [:sf1 \\\"fn2\\\" 1] [:sf2 \\\"fn2\\\" 1 2] [:sf2 \\\"fn2\\\" 1 2]]] [[:sf2-only \\\"fn2\\\" 1] [:err \\\"Error\\\" \\\"Invalid arity: 2\\\"]] [true [:h1 77 5] [:h1 77 5] [:h1 77 5] true [:h1 88 6] [:h1 88 6] false true false false [:pp 9]] [[5 10 11] true [5 1 2]] [[\\\"<keyed>\\\" \\\"<keyed>\\\" \\\"apply\\\" \\\"call\\\" \\\"cljs$core$IFn$_invoke$arity$1\\\" \\\"cljs$core$IFn$_invoke$arity$2\\\"] [\\\"<keyed>\\\" \\\"<keyed>\\\" \\\"apply\\\" \\\"call\\\" \\\"cljs$core$IFn$_invoke$arity$1\\\"] [true true true]]]\"\n"
    );
}

#[test]
fn object_ifn_21_arity_var_apply_and_instance_set_prototype_limits_at_every_level() {
    assert_eq!(
        run(r##"
        (defn err-msg [f]
          (try (f) (catch :default e [:err (.-name e) (.-message e)])))
        (def app (if (= (.-length js/process.argv) 999) list apply))

        ;; Instance-level Object.setPrototypeOf after extension agrees across call/-invoke/apply/ifn?.
        (def cs (js/eval "(function () { class A { constructor(v) { this.v = v; } } class B { constructor(v) { this.v = v; } } return {A, B}; })()"))
        (def A (.-A cs))
        (def B (.-B cs))
        (extend-type A IFn (-invoke ([s x] [:a1 (.-v s) x]) ([s x y] [:a2 (.-v s) x y])))
        (extend-type B IFn (-invoke ([s x] [:b1 (.-v s) x])))
        (def inst (A. 5))
        (def pre-reproto [(inst 1) (app inst [1 2])])
        (js/Object.setPrototypeOf inst (.-prototype B))
        (def mid-reproto [(ifn? inst) (inst 1) (-invoke inst 1) (app inst [1]) (err-msg #(app inst [1 2]))])
        (js/Object.setPrototypeOf inst (.-prototype js/Object))
        (def post-reproto [(ifn? inst)])

        ;; Wildcard Proxy prototype appears truthy to ifn? (documented limit 2).
        (def wild-proto-inst (js/Object.create (js/Proxy. #js {} #js {:get (fn [] 1)})))
        (def wild-ifn (ifn? wild-proto-inst))

        ;; Documented limit 3: Object.prototype omits arity$21 so 21-arity fixed Object IFn
        ;; throws Invalid arity: 25 instead of packing, whereas variadic Object IFn handles 21+ args;
        ;; null-prototype object never inherits Object.prototype IFn; Var holding a 21-arity deftype
        ;; still packs under cljs.core/apply after 1-arity Object IFn while direct JS .apply falls through varPrototype.call.
        (deftype DT21 [v]
          IFn
          (-invoke [_ a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 a16 a17 a18 a19 a20 more]
            [v (js/Array.isArray more) (if (js/Array.isArray more) (alength more) more)]))
        (def dt21 (DT21. 9))
        (def arr25 (js/Array.from #js {:length 25} (fn [_ i] (inc i))))
        (def var-before [(app #'dt21 (range 1 26)) (.apply #'dt21 #'dt21 arr25)])

        (extend-type js/Object
          IFn
          (-invoke ([_ x] [:obj1 x])
                   ([_ a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 a16 a17 a18 a19 a20 more]
                    [:obj21 (alength more)])))
        (def obj21-pin
          [(err-msg #(app #js {} (range 1 26)))
           (ifn? (js/Object.create nil))])

        (extend-type js/Object
          IFn
          (-invoke ([_ x] [:obj1-only x])))
        (def var-after-1arity
          [(app #'dt21 (range 1 26))
           (.apply #'dt21 #'dt21 arr25)])

        (extend-type js/Object
          IFn
          (-invoke ([_ a & more] [:obj-var a (count more) (last more)])))
        (def obj-var-pin (app #js {} (range 1 26)))

        ;; specify! directly on a prototype (including Var.prototype, Base.prototype /
        ;; Sub.prototype after extend-type, and Object.create of a specified object).
        (def sp-proto-cs
          (js/eval "(function () { class PB { constructor(v) { this.v = v; } } class PS extends PB {} return {PB, PS}; })()"))
        (def PB (.-PB sp-proto-cs))
        (def PS (.-PS sp-proto-cs))
        (extend-type PB IFn (-invoke ([s x] [:pb-ext (.-v s) x])))
        (specify! (.-prototype PS) IFn (-invoke ([s x] [:ps-spec (.-v s) x])))
        (def ps-spec-res [(ifn? (PS. 3)) ((PS. 3) 9) (app (PS. 3) [9])])
        (specify! (.-prototype PB) IFn (-invoke ([s x] [:pb-spec (.-v s) x])))
        (def pb-spec-res [(ifn? (PB. 4)) ((PB. 4) 8) (app (PB. 4) [8])])
        (def sp-obj (specify! #js {:v 6} IFn (-invoke ([s x] [:sp-obj (.-v s) x]))))
        (def sp-child (js/Object.create sp-obj))
        (def sp-child-res [(ifn? sp-child) (sp-child 7) (app sp-child [7])])

        (pr-str [pre-reproto mid-reproto post-reproto wild-ifn var-before obj21-pin var-after-1arity obj-var-pin ps-spec-res pb-spec-res sp-child-res])"##),
        "\"[[[:a1 5 1] [:a2 5 1 2]] [true [:b1 5 1] [:b1 5 1] [:b1 5 1] [:err \\\"Error\\\" \\\"Invalid arity: 2\\\"]] [false] true [[9 true 5] [9 true 5]] [[:err \\\"Error\\\" \\\"Invalid arity: 25\\\"] false] [[9 true 5] [9 false 21]] [:obj-var 1 24 25] [true [:ps-spec 3 9] [:ps-spec 3 9]] [true [:pb-spec 4 8] [:pb-spec 4 8]] [true [:sp-obj 6 7] [:sp-obj 6 7]]]\"\n"
    );
}
