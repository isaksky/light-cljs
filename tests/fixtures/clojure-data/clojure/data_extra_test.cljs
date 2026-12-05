(ns clojure.data-extra-test
  (:require [cljs.test :refer [are deftest is]]
            [clojure.data :as data :refer [diff equality-partition]]))

(defrecord Person [name age])
(defrecord OtherPerson [name age])

(deftype TaggedBox [tag value]
  data/EqualityPartition
  (equality-partition [_] :tagged-box)
  data/Diff
  (diff-similar [this other]
    (if (= tag (.-tag other))
      (let [[a* b* ab] (diff value (.-value other))]
        [(when (some? a*) [tag a*])
         (when (some? b*) [tag b*])
         (when (some? ab) [tag ab])])
      [this other nil])))

(deftype Pair [left right])

(extend-type Pair
  data/EqualityPartition
  (equality-partition [_] :pair)
  data/Diff
  (diff-similar [a b]
    (diff [(.-left a) (.-right a)] [(.-left b) (.-right b)])))

(deftest test-maps-sets-and-sequential-collections
  (are [expected a b] (= expected (diff a b))
    ;; Empty collections
    [nil nil {}] {} {}
    [nil {:a 1} nil] {} {:a 1}
    [{:a 1} nil nil] {:a 1} {}
    [nil nil #{}] #{} #{}
    [nil #{1} nil] #{} #{1}
    [#{1} nil nil] #{1} #{}
    [nil nil []] [] []
    [nil [1] nil] [] [1]
    [[1] nil nil] [1] []
    [nil nil ()] () ()
    [nil nil []] [] ()
    [nil nil ()] () []

    ;; Disjoint collections
    [{:a 1} {:b 2} nil] {:a 1} {:b 2}
    [#{1 2} #{3 4} nil] #{1 2} #{3 4}
    [[1 2] [3 4] nil] [1 2] [3 4]

    ;; Sets are never subdiffed even when containing maps or vectors
    [#{{:a 1 :b 2}} #{{:a 1 :b 3}} nil] #{{:a 1 :b 2}} #{{:a 1 :b 3}}
    [#{[1 2]} #{[1 3]} #{[0]}] #{[0] [1 2]} #{[0] [1 3]}

    ;; Cross-partition comparisons
    [{:a 1} #{:a} nil] {:a 1} #{:a}
    [#{1 2} [1 2] nil] #{1 2} [1 2]
    [#{1 2} '(1 2) nil] #{1 2} '(1 2)
    [{:a 1} '(2 3) nil] {:a 1} (map inc [1 2])

    ;; Sequential collections against each other: vectors, lists, lazy seqs, ranges, subvecs
    [[nil 2] [nil 4] [1 nil 3]] [1 2 3] '(1 4 3)
    [nil [nil nil nil 4] [1 2 3]] '(1 2 3) [1 2 3 4]
    [[nil 2] [nil 9] [1 nil 3]] (map inc [0 1 2]) [1 9 3]
    [[nil nil 2] [nil nil 99 nil 4] [0 1 nil 3]]
    (range 4) (lazy-seq (cons 0 (list 1 99 3 4)))
    [[nil 30] [nil 99] [20]] (subvec [10 20 30 40] 1 3) '(20 99)
    [nil nil []] (lazy-seq nil) []

    ;; Nested several levels across maps, vectors, lists, lazy seqs and sets
    [{:a {:b [{:c #{1} :d [nil 3]}]} :only-a 1}
     {:a {:b [{:c #{3} :d [nil 9]} nil :extra]} :only-b 2}
     {:a {:b [{:c #{2} :d [2]} :same]}}]
    {:a {:b [{:c #{1 2} :d (map inc [1 2])} :same]} :only-a 1}
    {:a {:b (list {:c #{2 3} :d [2 9]} :same :extra)} :only-b 2}

    ;; Nested maps with all inner keys differing vs sharing some
    [{:a {:x 1}} {:a {:y 2}} nil] {:a {:x 1}} {:a {:y 2}}
    [{:a {:y 2}} {:a {:y 3}} {:a {:x 1}}] {:a {:x 1 :y 2}} {:a {:x 1 :y 3}}

    ;; Vectors containing nil and false
    [[nil false] [false nil] [nil nil 1]] [nil false 1] [false nil 1]
    [[nil 1] [nil 2] [nil]] [nil 1] [nil 2]))

(deftest test-js-arrays-and-mixed-sequential
  (is (= :sequential (equality-partition #js [1 2])))
  (let [a #js [1 2]]
    (is (= [nil nil a] (diff a a))))
  (is (= [nil nil [1 2]] (diff #js [1 2] #js [1 2])))
  (is (= [nil nil nil] (diff #js [] #js [])))
  (is (= [[nil 2] [nil 4 nil 5] [1 nil 3]]
         (diff #js [1 2 3] #js [1 4 3 5])))
  (is (= [[1 2] [3 4] nil]
         (diff #js [1 2] #js [3 4])))
  (is (= [[nil 2] [nil 9] [1 nil 3]]
         (diff #js [1 2 3] [1 9 3])))
  (is (= [[nil 9] [nil 2] [1 nil 3]]
         (diff [1 9 3] #js [1 2 3])))
  (is (= [nil nil [1 2]]
         (diff #js [1 2] '(1 2))))
  (is (= [[nil 2] [nil 3] [1]]
         (diff (map inc [0 1]) #js [1 3])))
  (is (= [{:xs [nil [nil 3]]} {:xs [nil [nil 4]]} {:xs [1 [2]]}]
         (diff {:xs #js [1 #js [2 3]]} {:xs [1 [2 4]]})))
  (let [arr #js [1]
        [a* b* ab] (diff arr {:a 1})]
    (is (identical? arr a*))
    (is (= {:a 1} b*))
    (is (nil? ab))))

(deftest test-atoms-and-false-nil-keys
  (let [f (fn [x] x)
        g (fn [x] x)]
    (are [x] (= :atom (equality-partition x))
      nil
      true
      false
      0
      42
      3.14
      ""
      "abc"
      :kw
      'sym
      inc
      f
      #js {})
    (is (= [nil nil f] (diff f f)))
    (is (= [f g nil] (diff f g))))

  (are [expected a b] (= expected (diff a b))
    ;; Strings are atoms, not sequential
    ["abc" "abd" nil] "abc" "abd"
    [nil nil "abc"] "abc" "abc"
    ["abc" [\a \b \c] nil] "abc" [\a \b \c]

    ;; Booleans, nil, numbers, keywords, symbols
    [nil nil true] true true
    [nil nil false] false false
    [true false nil] true false
    [false nil nil] false nil
    [nil false nil] nil false
    [nil nil 0] 0 0
    [nil nil 1] 1 1.0
    [1 2 nil] 1 2
    [nil nil :a] :a :a
    [:a :b nil] :a :b
    [:ns/a :other/a nil] :ns/a :other/a
    ['x 'y nil] 'x 'y

    ;; CLJS-1780-style cases: false and nil values under the same key or absent
    [nil nil {:a false}] {:a false} {:a false}
    [nil nil {:a nil}] {:a nil} {:a nil}
    [{:a false} {:a nil} nil] {:a false} {:a nil}
    [{:a nil} {:a false} nil] {:a nil} {:a false}
    [{:a nil} nil nil] {:a nil} {}
    [nil {:a nil} nil] {} {:a nil}
    [{:a false} nil nil] {:a false} {}
    [nil {:a false} nil] {} {:a false}
    [{:a false :b nil :e 1} {:a nil :b false :f nil} {:c false :d nil}]
    {:a false :b nil :c false :d nil :e 1}
    {:a nil :b false :c false :d nil :f nil}
    [{:outer {:a nil :c true}} {:outer {:a false :c nil}} {:outer {:b false}}]
    {:outer {:a nil :b false :c true}}
    {:outer {:a false :b false :c nil}}
    [{false 2} {false 3} {nil 1}]
    {nil 1 false 2}
    {nil 1 false 3})

  (let [[a* b* ab] (diff js/NaN js/NaN)]
    (is (js/isNaN a*))
    (is (js/isNaN b*))
    (is (nil? ab))))

(deftest test-records-and-sorted-collections
  (is (= :map (equality-partition (->Person "Ada" 36))))
  (is (= :map (equality-partition (sorted-map :a 1 :b 2))))
  (is (= :set (equality-partition (sorted-set 1 2 3))))

  (are [expected a b] (= expected (diff a b))
    [nil nil (->Person "Ada" 36)] (->Person "Ada" 36) (->Person "Ada" 36)
    [{:age 36} {:age 37} {:name "Ada"}] (->Person "Ada" 36) (->Person "Ada" 37)
    [{:role :dev} nil {:name "Ada" :age 36}]
    (assoc (->Person "Ada" 36) :role :dev) (->Person "Ada" 36)
    [nil nil {:name "Ada" :age 36}] (->Person "Ada" 36) {:name "Ada" :age 36}
    [{:age 36} {:age 40} {:name "Ada"}] (->Person "Ada" 36) {:name "Ada" :age 40}
    [nil nil {:name "Ada" :age 36}] (->Person "Ada" 36) (->OtherPerson "Ada" 36)

    [{:a 1} {:c 3} {:b 2}] (sorted-map :a 1 :b 2) (sorted-map :b 2 :c 3)
    [{:b 2} {:b 9} {:a 1}] (sorted-map :a 1 :b 2) {:a 1 :b 9}
    [{1 :a} {3 :c} {2 :b}] (sorted-map-by > 1 :a 2 :b) (sorted-map-by > 2 :b 3 :c)

    [#{1} #{4} #{2 3}] (sorted-set 1 2 3) (sorted-set 2 3 4)
    [#{1} #{3} #{2}] (sorted-set 1 2) #{2 3}
    [#{1} #{4} #{2 3}] (sorted-set-by > 1 2 3) (sorted-set-by > 2 3 4)))

(deftest test-custom-equality-partition-and-diff
  (is (= :tagged-box (equality-partition (->TaggedBox :k 1))))
  (is (= [[:k {:b 2}] [:k {:b 3}] [:k {:a 1}]]
         (diff (->TaggedBox :k {:a 1 :b 2}) (->TaggedBox :k {:a 1 :b 3}))))
  (is (= [nil nil [:k 42]]
         (diff (->TaggedBox :k 42) (->TaggedBox :k 42))))
  (let [a (->TaggedBox :x 1)
        b (->TaggedBox :y 1)]
    (is (= [a b nil] (diff a b)))
    (is (= [a {:x 1} nil] (diff a {:x 1}))))

  (is (= :pair (equality-partition (->Pair 1 2))))
  (is (= [[nil 2] [nil 3] [1]]
         (diff (->Pair 1 2) (->Pair 1 3))))
  (is (= [nil nil [1 2]]
         (diff (->Pair 1 2) (->Pair 1 2))))
  (is (= [{:p [nil 2]} {:p [nil 3]} {:p [1]}]
         (diff {:p (->Pair 1 2)} {:p (->Pair 1 3)}))))
