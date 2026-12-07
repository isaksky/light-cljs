//! Argument-count checking for host `extend-type` / `extend-protocol` with a
//! single fixed `IFn` `-invoke` arity across `none`, `prepare`, and `advanced`,
//! while keeping single-arity variadic `IFn` and non-`IFn` single-arity host
//! protocols unchecked (light-cljs-1234).

fn run(source: &str) -> String {
    super::optimization::json_at_every_level(source)
}

#[test]
fn host_single_fixed_ifn_arity_checks_array_string_number_boolean_and_nil_at_every_level() {
    assert_eq!(
        run(r##"
        (defn safe [f] (try (f) (catch :default e [:err (.-message e)])))

        ;; array: single fixed 1-arg
        (extend-type array
          IFn
          (-invoke ([a x] [:arr (alength a) x])))

        ;; string: single fixed 0-arg
        (extend-type string
          IFn
          (-invoke ([s] [:str0 s])))

        ;; number: single fixed 5-arg (beyond m1..m4 fast slots)
        (extend-type number
          IFn
          (-invoke ([n a b c d e] [:num5 n (+ a b c d e)])))

        ;; boolean: single fixed 2-arg
        (extend-type boolean
          IFn
          (-invoke ([b x y] [:bool2 b x y])))

        ;; nil: single fixed 1-arg
        (extend-type nil
          IFn
          (-invoke ([_ x] [:nil1 x])))

        (let [arr #js [10 20]
              arr2 #js [1 2 3]]
          (pr-str
            [;; array: direct -invoke, apply, partial, map
             [(safe #(-invoke arr))
              (-invoke arr :ok)
              (safe #(-invoke arr 1 2))
              (safe #(-invoke arr 1 2 3))
              (safe #(-invoke arr 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25))
              (safe #(apply -invoke arr []))
              (apply -invoke arr [:ok])
              (safe #(apply -invoke arr [1 2 3]))
              (safe #(apply -invoke arr (range 1 26)))
              (safe #((partial -invoke arr)))
              ((partial -invoke arr) :ok)
              ((partial -invoke arr :ok))
              (safe #((partial -invoke arr :ok) :extra))
              (vec (map -invoke [arr arr2] [:a :b]))
              (safe #(vec (map -invoke [arr])))
              (safe #(vec (map -invoke [arr] [:a] [:b])))]

             ;; string (0-arg): direct -invoke, apply, partial, map
             [(-invoke "hi")
              (safe #(-invoke "hi" 1))
              (safe #(-invoke "hi" 1 2))
              (apply -invoke "hi" [])
              (safe #(apply -invoke "hi" [1]))
              (safe #(apply -invoke "hi" (range 1 26)))
              ((partial -invoke "hi"))
              (safe #((partial -invoke "hi") 1))
              (vec (map -invoke ["a" "b"]))
              (safe #(vec (map -invoke ["a"] [1])))]

             ;; number (5-arg): direct -invoke, apply, partial, map
             [(safe #(-invoke 7))
              (safe #(-invoke 7 1 2 3 4))
              (-invoke 7 1 2 3 4 5)
              (safe #(-invoke 7 1 2 3 4 5 6))
              (apply -invoke 7 [1 2 3 4 5])
              (safe #(apply -invoke 7 [1 2 3 4]))
              (safe #(apply -invoke 7 (range 1 26)))
              ((partial -invoke 7 1 2 3) 4 5)
              (safe #((partial -invoke 7 1 2 3) 4))
              (vec (map -invoke [7] [1] [2] [3] [4] [5]))
              (safe #(vec (map -invoke [7] [1] [2])))]

             ;; boolean (2-arg) and nil (1-arg)
             [(safe #(-invoke true 1))
              (-invoke true 1 2)
              (safe #(-invoke true 1 2 3))
              (safe #(-invoke nil))
              (-invoke nil :k)
              (safe #(-invoke nil :k :extra))]]))"##),
        "\"[[[:err \\\"Invalid arity: 0\\\"] [:arr 2 :ok] [:err \\\"Invalid arity: 2\\\"] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 25\\\"] [:err \\\"Invalid arity: 0\\\"] [:arr 2 :ok] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 25\\\"] [:err \\\"Invalid arity: 0\\\"] [:arr 2 :ok] [:arr 2 :ok] [:err \\\"Invalid arity: 2\\\"] [[:arr 2 :a] [:arr 3 :b]] [:err \\\"Invalid arity: 0\\\"] [:err \\\"Invalid arity: 2\\\"]] [[:str0 \\\"hi\\\"] [:err \\\"Invalid arity: 1\\\"] [:err \\\"Invalid arity: 2\\\"] [:str0 \\\"hi\\\"] [:err \\\"Invalid arity: 1\\\"] [:err \\\"Invalid arity: 25\\\"] [:str0 \\\"hi\\\"] [:err \\\"Invalid arity: 1\\\"] [[:str0 \\\"a\\\"] [:str0 \\\"b\\\"]] [:err \\\"Invalid arity: 1\\\"]] [[:err \\\"Invalid arity: 0\\\"] [:err \\\"Invalid arity: 4\\\"] [:num5 7 15] [:err \\\"Invalid arity: 6\\\"] [:num5 7 15] [:err \\\"Invalid arity: 4\\\"] [:err \\\"Invalid arity: 25\\\"] [:num5 7 15] [:err \\\"Invalid arity: 4\\\"] [[:num5 7 15]] [:err \\\"Invalid arity: 2\\\"]] [[:err \\\"Invalid arity: 1\\\"] [:bool2 true 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 0\\\"] [:nil1 :k] [:err \\\"Invalid arity: 2\\\"]]]\"\n"
    );
}

#[test]
fn host_single_fixed_ifn_arity_checks_js_classes_for_call_and_invoke_at_every_level() {
    assert_eq!(
        run(r##"
        (defn safe [f] (try (f) (catch :default e [:err (.-message e)])))

        (def Box (js/eval "(class Box { constructor(v) { this.v = v; } })"))
        (def ZeroBox (js/eval "(class ZeroBox { constructor(v) { this.v = v; } })"))
        (def FiveBox (js/eval "(class FiveBox { constructor(v) { this.v = v; } })"))

        (extend-type js/Date
          IFn
          (-invoke ([d x] [:date (.getTime d) x])))

        (extend-type Box
          IFn
          (-invoke ([b x y] [:box (.-v b) x y])))

        (extend-type ZeroBox
          IFn
          (-invoke ([b] [:zbox (.-v b)])))

        (extend-type FiveBox
          IFn
          (-invoke ([b a1 a2 a3 a4 a5] [:fbox (.-v b) (+ a1 a2 a3 a4 a5)])))

        (let [dt (js/Date. 1000)
              b (Box. 10)
              zb (ZeroBox. 7)
              fb (FiveBox. 3)]
          (pr-str
            [;; js/Date (1-arg): direct call, -invoke, apply, partial, map, .call/.apply
             [(safe #(dt))
              (dt :a)
              (safe #(dt :a :b))
              (safe #(dt 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25))
              (safe #(-invoke dt))
              (-invoke dt :a)
              (safe #(-invoke dt :a :b))
              (safe #(-invoke dt 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25))
              (safe #(apply dt []))
              (apply dt [:a])
              (safe #(apply dt [:a :b]))
              (safe #(apply dt (range 1 26)))
              (safe #(apply -invoke dt []))
              (apply -invoke dt [:a])
              (safe #(apply -invoke dt [:a :b]))
              (safe #(apply -invoke dt (range 1 26)))
              (safe #((partial dt)))
              ((partial dt :a))
              (safe #((partial dt :a) :b))
              (safe #((partial -invoke dt)))
              ((partial -invoke dt) :a)
              (safe #((partial -invoke dt :a) :b))
              (vec (map dt [:a :b]))
              (safe #(vec (map dt [:a] [:b])))
              (vec (map -invoke [dt dt] [:a :b]))
              (safe #(vec (map -invoke [dt])))
              (safe #(.call dt nil))
              (.call dt nil :a)
              (safe #(.apply dt nil #js [:a :b]))]

             ;; Custom JS class Box (2-arg)
             [(safe #(b))
              (safe #(b 1))
              (b 1 2)
              (safe #(b 1 2 3))
              (safe #(-invoke b 1))
              (-invoke b 1 2)
              (safe #(-invoke b 1 2 3))
              (safe #(apply b [1]))
              (apply b [1 2])
              (safe #(apply b [1 2 3]))
              (safe #(apply b (range 1 26)))
              (safe #((partial b 1)))
              ((partial b 1) 2)
              (safe #((partial b 1 2) 3))
              (safe #(vec (map b [1 2])))
              (vec (map b [1 2] [3 4]))
              (safe #(vec (map b [1] [2] [3])))]

             ;; Custom JS class ZeroBox (0-arg) and FiveBox (5-arg)
             [(zb)
              (safe #(zb 1))
              (-invoke zb)
              (safe #(-invoke zb 1))
              (apply zb [])
              (safe #(apply zb [1]))
              (safe #(vec (map zb [1])))
              (safe #(fb 1 2 3 4))
              (fb 1 2 3 4 5)
              (safe #(fb 1 2 3 4 5 6))
              (apply fb [1 2 3 4 5])
              (safe #(apply fb (range 1 26)))
              ((partial fb 1 2 3) 4 5)
              (safe #((partial fb 1 2 3) 4))
              (vec (map fb [1] [2] [3] [4] [5]))
              (safe #(vec (map fb [1] [2])))]]))"##),
        "\"[[[:err \\\"Invalid arity: 0\\\"] [:date 1000 :a] [:err \\\"Invalid arity: 2\\\"] [:err \\\"Invalid arity: 25\\\"] [:err \\\"Invalid arity: 0\\\"] [:date 1000 :a] [:err \\\"Invalid arity: 2\\\"] [:err \\\"Invalid arity: 25\\\"] [:err \\\"Invalid arity: 0\\\"] [:date 1000 :a] [:err \\\"Invalid arity: 2\\\"] [:err \\\"Invalid arity: 25\\\"] [:err \\\"Invalid arity: 0\\\"] [:date 1000 :a] [:err \\\"Invalid arity: 2\\\"] [:err \\\"Invalid arity: 25\\\"] [:err \\\"Invalid arity: 0\\\"] [:date 1000 :a] [:err \\\"Invalid arity: 2\\\"] [:err \\\"Invalid arity: 0\\\"] [:date 1000 :a] [:err \\\"Invalid arity: 2\\\"] [[:date 1000 :a] [:date 1000 :b]] [:err \\\"Invalid arity: 2\\\"] [[:date 1000 :a] [:date 1000 :b]] [:err \\\"Invalid arity: 0\\\"] [:err \\\"Invalid arity: 0\\\"] [:date 1000 :a] [:err \\\"Invalid arity: 2\\\"]] [[:err \\\"Invalid arity: 0\\\"] [:err \\\"Invalid arity: 1\\\"] [:box 10 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 1\\\"] [:box 10 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 1\\\"] [:box 10 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 25\\\"] [:err \\\"Invalid arity: 1\\\"] [:box 10 1 2] [:err \\\"Invalid arity: 3\\\"] [:err \\\"Invalid arity: 1\\\"] [[:box 10 1 3] [:box 10 2 4]] [:err \\\"Invalid arity: 3\\\"]] [[:zbox 7] [:err \\\"Invalid arity: 1\\\"] [:zbox 7] [:err \\\"Invalid arity: 1\\\"] [:zbox 7] [:err \\\"Invalid arity: 1\\\"] [:err \\\"Invalid arity: 1\\\"] [:err \\\"Invalid arity: 4\\\"] [:fbox 3 15] [:err \\\"Invalid arity: 6\\\"] [:fbox 3 15] [:err \\\"Invalid arity: 25\\\"] [:fbox 3 15] [:err \\\"Invalid arity: 4\\\"] [[:fbox 3 15]] [:err \\\"Invalid arity: 2\\\"]]]\"\n"
    );
}

#[test]
fn host_single_fixed_ifn_arity_checks_default_and_object_extensions_at_every_level() {
    // default extension
    assert_eq!(
        run(r##"
        (defn safe [f] (try (f) (catch :default e [:err (.-message e)])))
        (deftype NativeIFn [x] IFn (-invoke [_ a] [:native x a]))
        (defn plain [a] a)
        (extend-type default
          IFn
          (-invoke ([v a] [:def v a])))
        (let [o #js {:k 1}
              arr #js [1 2]]
          (pr-str
            [;; default answers non-callable host values and checks arity
             [(safe #(-invoke 5))
              (-invoke 5 :x)
              (safe #(-invoke 5 :x :y))
              (safe #(apply -invoke 5 (range 1 26)))
              (safe #(-invoke "s"))
              (-invoke "s" :x)
              (safe #(-invoke "s" :x :y))
              (safe #(-invoke arr))
              (= [:def arr :x] (-invoke arr :x))
              (safe #(-invoke arr :x :y))
              (safe #(-invoke o))
              (= [:def o :x] (-invoke o :x))
              (safe #(-invoke o :x :y))
              (safe #(-invoke nil))
              (-invoke nil :x)
              (safe #(-invoke nil :x :y))
              (safe #(-invoke plain))
              (= [:def plain :x] (-invoke plain :x))
              (safe #(-invoke plain :x :y))
              (safe #((partial -invoke 5)))
              ((partial -invoke 5) :x)
              (safe #((partial -invoke 5 :x) :y))
              (vec (map -invoke [5 "s"] [:a :b]))
              (safe #(vec (map -invoke [5])))
              (safe #(vec (map -invoke [5] [:a] [:b])))]
             ;; native IFn values are not overridden by default
             [(-invoke :k {:k 9})
              (-invoke (NativeIFn. 7) 3)
              (-invoke #'plain 4)]]))"##),
        "\"[[[:err \\\"Invalid arity: 0\\\"] [:def 5 :x] [:err \\\"Invalid arity: 2\\\"] [:err \\\"Invalid arity: 25\\\"] [:err \\\"Invalid arity: 0\\\"] [:def \\\"s\\\" :x] [:err \\\"Invalid arity: 2\\\"] [:err \\\"Invalid arity: 0\\\"] true [:err \\\"Invalid arity: 2\\\"] [:err \\\"Invalid arity: 0\\\"] true [:err \\\"Invalid arity: 2\\\"] [:err \\\"Invalid arity: 0\\\"] [:def nil :x] [:err \\\"Invalid arity: 2\\\"] [:err \\\"Invalid arity: 0\\\"] true [:err \\\"Invalid arity: 2\\\"] [:err \\\"Invalid arity: 0\\\"] [:def 5 :x] [:err \\\"Invalid arity: 2\\\"] [[:def 5 :a] [:def \\\"s\\\" :b]] [:err \\\"Invalid arity: 0\\\"] [:err \\\"Invalid arity: 2\\\"]] [9 [:native 7 3] 4]]\"\n"
    );

    // object extension
    assert_eq!(
        run(r##"
        (defn safe [f] (try (f) (catch :default e [:err (.-message e)])))
        (extend-type object
          IFn
          (-invoke ([v a] [:obj (.-k v) a])))
        (let [o #js {:k :ok}
              o2 #js {:k :two}]
          (pr-str
            [(safe #(-invoke o))
             (-invoke o :x)
             (safe #(-invoke o :x :y))
             (safe #(apply -invoke o []))
             (apply -invoke o [:x])
             (safe #(apply -invoke o (range 1 26)))
             (safe #((partial -invoke o)))
             ((partial -invoke o) :x)
             (safe #((partial -invoke o :x) :y))
             (vec (map -invoke [o o2] [:a :b]))
             (safe #(vec (map -invoke [o])))
             (safe #(vec (map -invoke [o] [:a] [:b])))
             ;; non-object host values still report no protocol method
             (safe #(-invoke 5 :x))
             (safe #(-invoke "s" :x))
             (safe #(-invoke #js [1] :x))
             (safe #(-invoke nil :x))]))"##),
        "\"[[:err \\\"Invalid arity: 0\\\"] [:obj :ok :x] [:err \\\"Invalid arity: 2\\\"] [:err \\\"Invalid arity: 0\\\"] [:obj :ok :x] [:err \\\"Invalid arity: 25\\\"] [:err \\\"Invalid arity: 0\\\"] [:obj :ok :x] [:err \\\"Invalid arity: 2\\\"] [[:obj :ok :a] [:obj :two :b]] [:err \\\"Invalid arity: 0\\\"] [:err \\\"Invalid arity: 2\\\"] [:err \\\"No protocol method IFn/-invoke defined for this value\\\"] [:err \\\"No protocol method IFn/-invoke defined for this value\\\"] [:err \\\"No protocol method IFn/-invoke defined for this value\\\"] [:err \\\"No protocol method IFn/-invoke defined for this value\\\"]]\"\n"
    );
}

#[test]
fn host_single_variadic_ifn_and_non_ifn_single_arity_protocols_stay_unchecked() {
    // Single variadic IFn arity on host types and JS classes keeps current
    // under-prefix behavior (undefined missing fixed params, nil rest).
    assert_eq!(
        run(r##"
        (def VarBox (js/eval "(class VarBox { constructor(v) { this.v = v; } })"))
        (extend-type array
          IFn
          (-invoke ([a x y & xs] [:arr (alength a) (undefined? x) x (undefined? y) y (nil? xs) (undefined? xs) (vec xs)])))
        (extend-type string
          IFn
          (-invoke ([s x y & xs] [:str s (undefined? x) x (undefined? y) y (nil? xs) (undefined? xs) (vec xs)])))
        (extend-type number
          IFn
          (-invoke ([n x y & xs] [:num n (undefined? x) x (undefined? y) y (nil? xs) (undefined? xs) (vec xs)])))
        (extend-type object
          IFn
          (-invoke ([o x y & xs] [:obj (.-k o) (undefined? x) x (undefined? y) y (nil? xs) (undefined? xs) (vec xs)])))
        (extend-type VarBox
          IFn
          (-invoke ([b x y & xs] [:vbox (.-v b) (undefined? x) x (undefined? y) y (nil? xs) (undefined? xs) (vec xs)])))
        (let [arr #js [1 2]
              o #js {:k :ok}
              vb (VarBox. 9)]
          (pr-str
            [(-invoke arr)
             (-invoke arr 1)
             (-invoke arr 1 2)
             (-invoke arr 1 2 3 4)
             (apply -invoke arr [])
             (-invoke "s")
             (-invoke "s" 1)
             (-invoke "s" 1 2 3)
             (-invoke 5)
             (-invoke 5 1 2 3)
             (-invoke o)
             (-invoke o 1 2 3)
             ;; VarBox: direct call, -invoke, apply, partial, map
             (vb)
             (vb 1)
             (vb 1 2)
             (vb 1 2 3 4)
             (-invoke vb)
             (-invoke vb 1)
             (-invoke vb 1 2 3 4)
             (apply vb [])
             (apply vb [1])
             (apply vb [1 2 3 4])
             ((partial vb))
             ((partial vb 1))
             ((partial vb 1) 2 3)
             (vec (map vb [1 2]))]))"##),
        "\"[[:arr 2 true nil true nil true false []] [:arr 2 false 1 true nil true false []] [:arr 2 false 1 false 2 true false []] [:arr 2 false 1 false 2 false false [3 4]] [:arr 2 true nil true nil true false []] [:str \\\"s\\\" true nil true nil true false []] [:str \\\"s\\\" false 1 true nil true false []] [:str \\\"s\\\" false 1 false 2 false false [3]] [:num 5 true nil true nil true false []] [:num 5 false 1 false 2 false false [3]] [:obj :ok true nil true nil true false []] [:obj :ok false 1 false 2 false false [3]] [:vbox 9 true nil true nil true false []] [:vbox 9 false 1 true nil true false []] [:vbox 9 false 1 false 2 true false []] [:vbox 9 false 1 false 2 false false [3 4]] [:vbox 9 true nil true nil true false []] [:vbox 9 false 1 true nil true false []] [:vbox 9 false 1 false 2 false false [3 4]] [:vbox 9 true nil true nil true false []] [:vbox 9 false 1 true nil true false []] [:vbox 9 false 1 false 2 false false [3 4]] [:vbox 9 true nil true nil true false []] [:vbox 9 false 1 true nil true false []] [:vbox 9 false 1 false 2 false false [3]] [[:vbox 9 false 1 true nil true false []] [:vbox 9 false 2 true nil true false []]]]\"\n"
    );

    // Single-arity non-IFn protocols on host types keep unchecked behavior.
    assert_eq!(
        run(r##"
        (defprotocol P
          (-m [this a]))
        (def NonIfnBox (js/eval "(class NonIfnBox { constructor(v) { this.v = v; } })"))
        (extend-type array
          P
          (-m [this a] [:arr (alength this) (undefined? a) a]))
        (extend-type string
          P
          (-m [this a] [:str this (undefined? a) a]))
        (extend-type NonIfnBox
          P
          (-m [this a] [:box (.-v this) (undefined? a) a]))
        (let [arr #js [1 2]
              b (NonIfnBox. 4)]
          (pr-str
            [(-m arr)
             (-m arr 1)
             (-m arr 1 2 3)
             (-m "hi")
             (-m "hi" 1 2 3)
             (-m b)
             (-m b 1)
             (-m b 1 2 3)]))"##),
        "\"[[:arr 2 true nil] [:arr 2 false 1] [:arr 2 false 1] [:str \\\"hi\\\" true nil] [:str \\\"hi\\\" false 1] [:box 4 true nil] [:box 4 false 1] [:box 4 false 1]]\"\n"
    );
}

#[test]
fn host_extend_protocol_js_array_and_deftype_boundary_at_every_level() {
    // extend-protocol IFn on host types (array, string, js/Date) and single-method
    // (-invoke [this a] ...) syntax without extra parens; plus deftype single-arity
    // IFn keeps its existing unchecked single-method behavior.
    assert_eq!(
        run(r##"
        (defn safe [f] (try (f) (catch :default e [:err (.-message e)])))
        (deftype InlineD [x]
          IFn
          (-invoke [this a] [:inline x (undefined? a) a]))
        (deftype ExtendedD [x])
        (extend-type ExtendedD
          IFn
          (-invoke ([this a] [:ext (.-x this) (undefined? a) a])))
        (def SubD
          (let [ctor (js/eval "(function(Base) { function SubD(x) { this.x = x; } SubD.prototype = Object.create(Base.prototype); SubD.prototype.constructor = SubD; return SubD; })")]
            (ctor ExtendedD)))
        (extend-type SubD
          IFn
          (-invoke ([this a] [:sub (.-x this) (undefined? a) a])))
        (extend-protocol IFn
          array
          (-invoke ([a x] [:p-arr (alength a) x]))
          string
          (-invoke ([s x] [:p-str s x]))
          js/Date
          (-invoke ([d x] [:p-date (.getTime d) x])))
        (let [arr #js [1 2]
              dt (js/Date. 500)
              id (InlineD. 1)
              ed (ExtendedD. 2)
              sd (SubD. 3)]
          (pr-str
            [(safe #(-invoke arr))
             (-invoke arr :a)
             (safe #(-invoke arr :a :b))
             (safe #(-invoke "x"))
             (-invoke "x" :b)
             (safe #(-invoke "x" :b :c))
             (safe #(dt))
             (dt :c)
             (safe #(dt :c :d))
             (safe #(-invoke dt))
             (-invoke dt :c)
             (safe #(-invoke dt :c :d))
             ;; deftype single fixed IFn (inline, extend-type, and JS subclass of deftype) stays unchecked
             (id)
             (id 10)
             (id 10 20)
             (ed)
             (ed 10)
             (ed 10 20)
             (sd)
             (sd 10)
             (sd 10 20)]))"##),
        "\"[[:err \\\"Invalid arity: 0\\\"] [:p-arr 2 :a] [:err \\\"Invalid arity: 2\\\"] [:err \\\"Invalid arity: 0\\\"] [:p-str \\\"x\\\" :b] [:err \\\"Invalid arity: 2\\\"] [:err \\\"Invalid arity: 0\\\"] [:p-date 500 :c] [:err \\\"Invalid arity: 2\\\"] [:err \\\"Invalid arity: 0\\\"] [:p-date 500 :c] [:err \\\"Invalid arity: 2\\\"] [:inline 1 true nil] [:inline 1 false 10] [:inline 1 false 10] [:ext 2 true nil] [:ext 2 false 10] [:ext 2 false 10] [:sub 3 true nil] [:sub 3 false 10] [:sub 3 false 10]]\"\n"
    );

    // extend-type js/Array IFn (callable both directly and via -invoke)
    assert_eq!(
        run(r##"
        (defn safe [f] (try (f) (catch :default e [:err (.-message e)])))
        (extend-type js/Array
          IFn
          (-invoke ([a x] [:js-arr (alength a) x])))
        (let [arr #js [10 20 30]]
          (pr-str
            [(safe #(arr))
             (arr :ok)
             (safe #(arr :ok :extra))
             (safe #(-invoke arr))
             (-invoke arr :ok)
             (safe #(-invoke arr :ok :extra))
             (safe #(apply arr []))
             (apply arr [:ok])
             (safe #(apply arr [:ok :extra]))
             (safe #((partial arr)))
             ((partial arr :ok))
             (safe #((partial arr :ok) :extra))
             (vec (map arr [:a :b]))
             (safe #(vec (map arr [:a] [:b])))]))"##),
        "\"[[:err \\\"Invalid arity: 0\\\"] [:js-arr 3 :ok] [:err \\\"Invalid arity: 2\\\"] [:err \\\"Invalid arity: 0\\\"] [:js-arr 3 :ok] [:err \\\"Invalid arity: 2\\\"] [:err \\\"Invalid arity: 0\\\"] [:js-arr 3 :ok] [:err \\\"Invalid arity: 2\\\"] [:err \\\"Invalid arity: 0\\\"] [:js-arr 3 :ok] [:err \\\"Invalid arity: 2\\\"] [[:js-arr 3 :a] [:js-arr 3 :b]] [:err \\\"Invalid arity: 2\\\"]]\"\n"
    );
}
