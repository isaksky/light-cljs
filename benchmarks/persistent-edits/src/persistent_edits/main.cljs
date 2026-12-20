(ns persistent-edits.main
  "Repeatable Node micro-benchmarks for persistent collection edits across
  short and long chains, handwritten variadics, and transients, compilable
  by both light-cljs and shadow-cljs (benchmarks/persistent-edits/README.md).

  Most benches build their input fixtures outside the loop, rotate across a
  4-element JS array so base edits cannot be hoisted, and fold edited
  values and counts into a deterministic numeric checksum so results remain
  observable across compilers and optimization levels. Literal cases keep
  their inputs inline so the compiler can prove their origin."
  (:require [clojure.string :as str]))

;; ---------------------------------------------------------------- data

(defn make-amap-2 [s]
  {:a s :b (+ s 1)})

(defn make-amap-3 [s]
  {:a s :b (+ s 1) :c (+ s 2)})

(defn make-amap-4 [s]
  {:a s :b (+ s 1) :c (+ s 2) :d (+ s 3)})

(defn make-amap-6 [s]
  {:a s :b (+ s 1) :c (+ s 2) :d (+ s 3) :e (+ s 4) :f (+ s 5)})

(defn make-amap-7 [s]
  {:a s :b (+ s 1) :c (+ s 2) :d (+ s 3) :e (+ s 4) :f (+ s 5) :g (+ s 6)})

(defn make-rot4 [f s]
  (let [arr (array)]
    (dotimes [j 4] (.push arr (f (+ s j))))
    arr))

(defn make-hamt-64 [s]
  (loop [i 0 m (hash-map)]
    (if (< i 64)
      (recur (inc i) (assoc m (keyword (str "k" i)) (+ s i)))
      m)))

(defn make-nested [s]
  {:a {:b {:x s :y (+ s 1) :z (+ s 2) :w 7}
       :c {:p 1 :q 2}}
   :meta s})

(defn make-vec-n [n s]
  (loop [i 0 v []]
    (if (< i n)
      (recur (inc i) (conj v (+ s i)))
      v)))

;; ---------------------------------------------------------------- array maps

(defn b-amap-assoc-3-chain [n s]
  (let [ms (make-rot4 make-amap-3 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (aget ms (bit-and i 3))
                    (assoc :b i)
                    (assoc :d (+ i 1))
                    (assoc :f (+ i 2)))]
          (recur (inc i) (+ acc (count r) (:b r) (:f r))))
        acc))))

(defn b-amap-assoc-3-variadic [n s]
  (let [ms (make-rot4 make-amap-3 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (assoc (aget ms (bit-and i 3)) :b i :d (+ i 1) :f (+ i 2))]
          (recur (inc i) (+ acc (count r) (:b r) (:f r))))
        acc))))

(defn b-amap-assoc-3-transient [n s]
  (let [ms (make-rot4 make-amap-3 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (transient (aget ms (bit-and i 3)))
                    (assoc! :b i)
                    (assoc! :d (+ i 1))
                    (assoc! :f (+ i 2))
                    persistent!)]
          (recur (inc i) (+ acc (count r) (:b r) (:f r))))
        acc))))

(defn b-amap-assoc-6-chain [n s]
  (let [ms (make-rot4 make-amap-2 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (aget ms (bit-and i 3))
                    (assoc :c i)
                    (assoc :d (+ i 1))
                    (assoc :e (+ i 2))
                    (assoc :f (+ i 3))
                    (assoc :g (+ i 4))
                    (assoc :h (+ i 5)))]
          (recur (inc i) (+ acc (count r) (:c r) (:h r))))
        acc))))

(defn b-amap-assoc-6-variadic [n s]
  (let [ms (make-rot4 make-amap-2 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (assoc (aget ms (bit-and i 3))
                       :c i :d (+ i 1) :e (+ i 2) :f (+ i 3) :g (+ i 4) :h (+ i 5))]
          (recur (inc i) (+ acc (count r) (:c r) (:h r))))
        acc))))

(defn b-amap-assoc-6-transient [n s]
  (let [ms (make-rot4 make-amap-2 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (transient (aget ms (bit-and i 3)))
                    (assoc! :c i)
                    (assoc! :d (+ i 1))
                    (assoc! :e (+ i 2))
                    (assoc! :f (+ i 3))
                    (assoc! :g (+ i 4))
                    (assoc! :h (+ i 5))
                    persistent!)]
          (recur (inc i) (+ acc (count r) (:c r) (:h r))))
        acc))))

;; Fixed arities keep apply and argument construction out of the cutoff sweep.
(defn make-numeric-map [s]
  {0 s 1 (inc s)})

(defn b-amap-scalar-1 [n s]
  (let [ms (make-rot4 make-numeric-map s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (assoc (aget ms (bit-and i 3)) 0 i)]
          (recur (inc i) (+ acc (count r) (get r 0))))
        acc))))

(defn b-amap-scalar-2 [n s]
  (let [ms (make-rot4 make-numeric-map s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (assoc (aget ms (bit-and i 3)) 0 i 1 (+ i 1))]
          (recur (inc i) (+ acc (count r) (get r 1))))
        acc))))

(defn b-amap-scalar-3 [n s]
  (let [ms (make-rot4 make-numeric-map s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (assoc (aget ms (bit-and i 3)) 0 i 1 (+ i 1) 2 (+ i 2))]
          (recur (inc i) (+ acc (count r) (get r 2))))
        acc))))

(defn b-amap-scalar-4 [n s]
  (let [ms (make-rot4 make-numeric-map s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (assoc (aget ms (bit-and i 3)) 0 i 1 (+ i 1) 2 (+ i 2) 3 (+ i 3))]
          (recur (inc i) (+ acc (count r) (get r 3))))
        acc))))

(defn b-amap-scalar-5 [n s]
  (let [ms (make-rot4 make-numeric-map s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (assoc (aget ms (bit-and i 3)) 0 i 1 (+ i 1) 2 (+ i 2) 3 (+ i 3) 4 (+ i 4))]
          (recur (inc i) (+ acc (count r) (get r 4))))
        acc))))

(defn b-amap-scalar-6 [n s]
  (let [ms (make-rot4 make-numeric-map s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (assoc (aget ms (bit-and i 3)) 0 i 1 (+ i 1) 2 (+ i 2) 3 (+ i 3) 4 (+ i 4) 5 (+ i 5))]
          (recur (inc i) (+ acc (count r) (get r 5))))
        acc))))

(defn b-amap-scalar-8 [n s]
  (let [ms (make-rot4 make-numeric-map s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (assoc (aget ms (bit-and i 3)) 0 i 1 (+ i 1) 2 (+ i 2) 3 (+ i 3) 4 (+ i 4) 5 (+ i 5) 6 (+ i 6) 7 (+ i 7))]
          (recur (inc i) (+ acc (count r) (get r 7))))
        acc))))

(defn b-amap-scalar-5-chain [n s]
  (let [ms (make-rot4 make-numeric-map s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (aget ms (bit-and i 3))
                    (assoc 0 i)
                    (assoc 1 (+ i 1))
                    (assoc 2 (+ i 2))
                    (assoc 3 (+ i 3))
                    (assoc 4 (+ i 4)))]
          (recur (inc i) (+ acc (count r) (get r 4))))
        acc))))

(defn b-amap-scalar-5-transient [n s]
  (let [ms (make-rot4 make-numeric-map s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (transient (aget ms (bit-and i 3)))
                    (assoc! 0 i)
                    (assoc! 1 (+ i 1))
                    (assoc! 2 (+ i 2))
                    (assoc! 3 (+ i 3))
                    (assoc! 4 (+ i 4))
                    persistent!)]
          (recur (inc i) (+ acc (count r) (get r 4))))
        acc))))

(defn b-amap-scalar-5-tagged [n s]
  (let [ms (make-rot4 (fn [x] (with-meta (make-numeric-map x) :tag)) s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (assoc (aget ms (bit-and i 3)) 0 i 1 (+ i 1) 2 (+ i 2) 3 (+ i 3) 4 (+ i 4))]
          (recur (inc i) (+ acc (count r) (get r 4))))
        acc))))

(defn b-amap-scalar-5-string [n s]
  (let [ms (make-rot4 (fn [x] {"k0" x "k1" (inc x)}) s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (assoc (aget ms (bit-and i 3)) "k0" i "k1" (+ i 1) "k2" (+ i 2) "k3" (+ i 3) "k4" (+ i 4))]
          (recur (inc i) (+ acc (count r) (get r "k4"))))
        acc))))

(defn b-amap-promote-4-chain [n s]
  (let [ms (make-rot4 make-amap-6 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (aget ms (bit-and i 3))
                    (assoc :g i)
                    (assoc :h (+ i 1))
                    (assoc :i (+ i 2))
                    (assoc :j (+ i 3)))]
          (recur (inc i) (+ acc (count r) (:g r) (:j r))))
        acc))))

(defn b-amap-promote-4-variadic [n s]
  (let [ms (make-rot4 make-amap-6 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (assoc (aget ms (bit-and i 3)) :g i :h (+ i 1) :i (+ i 2) :j (+ i 3))]
          (recur (inc i) (+ acc (count r) (:g r) (:j r))))
        acc))))

(defn b-amap-promote-4-transient [n s]
  (let [ms (make-rot4 make-amap-6 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (transient (aget ms (bit-and i 3)))
                    (assoc! :g i)
                    (assoc! :h (+ i 1))
                    (assoc! :i (+ i 2))
                    (assoc! :j (+ i 3))
                    persistent!)]
          (recur (inc i) (+ acc (count r) (:g r) (:j r))))
        acc))))

;; Scalar removals at fixed arities, with a chain, transient and misses
;; on the same eight-entry inputs. Keep the keyword controls below.
(defn make-removal-map [s]
  {0 s 1 1 2 2 3 3 4 4 5 5 6 6 7 7})

(defn b-amap-remove-1 [n s]
  (let [ms (make-rot4 make-removal-map s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (dissoc (aget ms (bit-and i 3)) 1)]
          (recur (inc i) (+ acc (count r) (get r 0) (get r 7 0))))
        acc))))

(defn b-amap-remove-2 [n s]
  (let [ms (make-rot4 make-removal-map s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (dissoc (aget ms (bit-and i 3)) 1 3)]
          (recur (inc i) (+ acc (count r) (get r 0) (get r 7 0))))
        acc))))

(defn b-amap-remove-3 [n s]
  (let [ms (make-rot4 make-removal-map s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (dissoc (aget ms (bit-and i 3)) 1 3 5)]
          (recur (inc i) (+ acc (count r) (get r 0) (get r 7 0))))
        acc))))

(defn b-amap-remove-4 [n s]
  (let [ms (make-rot4 make-removal-map s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (dissoc (aget ms (bit-and i 3)) 1 3 5 2)]
          (recur (inc i) (+ acc (count r) (get r 0) (get r 7 0))))
        acc))))

(defn b-amap-remove-5 [n s]
  (let [ms (make-rot4 make-removal-map s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (dissoc (aget ms (bit-and i 3)) 1 3 5 2 4)]
          (recur (inc i) (+ acc (count r) (get r 0) (get r 7 0))))
        acc))))

(defn b-amap-remove-6 [n s]
  (let [ms (make-rot4 make-removal-map s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (dissoc (aget ms (bit-and i 3)) 1 3 5 2 4 6)]
          (recur (inc i) (+ acc (count r) (get r 0) (get r 7 0))))
        acc))))

(defn b-amap-remove-6-chain [n s]
  (let [ms (make-rot4 make-removal-map s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (aget ms (bit-and i 3))
                    (dissoc 1) (dissoc 3) (dissoc 5)
                    (dissoc 2) (dissoc 4) (dissoc 6))]
          (recur (inc i) (+ acc (count r) (get r 0) (get r 7 0))))
        acc))))

(defn b-amap-remove-6-transient [n s]
  (let [ms (make-rot4 make-removal-map s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (transient (aget ms (bit-and i 3)))
                    (dissoc! 1) (dissoc! 3) (dissoc! 5)
                    (dissoc! 2) (dissoc! 4) (dissoc! 6) persistent!)]
          (recur (inc i) (+ acc (count r) (get r 0) (get r 7 0))))
        acc))))

(defn b-amap-remove-6-misses [n s]
  (let [ms (make-rot4 make-removal-map s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (dissoc (aget ms (bit-and i 3)) 10 11 12 13 14 15)]
          (recur (inc i) (+ acc (count r) (get r 0) (get r 7 0))))
        acc))))

(defn b-amap-remove-6-tagged [n s]
  (let [ms (make-rot4 #(with-meta (make-removal-map %) {:tag %}) s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (dissoc (aget ms (bit-and i 3)) 1 3 5 2 4 6)]
          (recur (inc i) (+ acc (count r) (get r 0) (get r 7 0))))
        acc))))

(defn b-amap-remove-6-string [n s]
  (let [ms (make-rot4 #(array-map 0 % "b" 1 "c" 2 "d" 3 "e" 4 "f" 5 "g" 6 7 7) s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (dissoc (aget ms (bit-and i 3)) "b" "d" "f" "c" "e" "g")]
          (recur (inc i) (+ acc (count r) (get r 0) (get r 7 0))))
        acc))))

(defn b-amap-dissoc-3-chain [n s]
  (let [ms (make-rot4 make-amap-7 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (aget ms (bit-and i 3))
                    (dissoc :b)
                    (dissoc :d)
                    (dissoc :f))]
          (recur (inc i) (+ acc (count r) (:a r) (:g r))))
        acc))))

(defn b-amap-dissoc-3-variadic [n s]
  (let [ms (make-rot4 make-amap-7 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (dissoc (aget ms (bit-and i 3)) :b :d :f)]
          (recur (inc i) (+ acc (count r) (:a r) (:g r))))
        acc))))

(defn b-amap-dissoc-3-transient [n s]
  (let [ms (make-rot4 make-amap-7 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (transient (aget ms (bit-and i 3)))
                    (dissoc! :b)
                    (dissoc! :d)
                    (dissoc! :f)
                    persistent!)]
          (recur (inc i) (+ acc (count r) (:a r) (:g r))))
        acc))))

(defn b-amap-mixed-chain [n s]
  (let [ms (make-rot4 make-amap-4 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (aget ms (bit-and i 3))
                    (assoc :e i)
                    (dissoc :b)
                    (update :a + i)
                    (assoc :f (+ i 1)))]
          (recur (inc i) (+ acc (count r) (:a r) (:f r))))
        acc))))

;; Inline private literal equivalent of `b-amap-mixed-chain` so the compiler
;; can prove fresh array-map provenance and fuse the mixed edits directly.
(defn b-amap-mixed-literal [n s]
  (loop [i 0 acc 0]
    (if (< i n)
      (let [r (-> {:a s :b (+ s 1) :c (+ s 2) :d (+ s 3)}
                  (assoc :e i)
                  (dissoc :b)
                  (update :a + i)
                  (assoc :f (+ i 1)))]
        (recur (inc i) (+ acc (count r) (:a r) (:f r))))
      acc)))

(defn b-amap-let-4-chain [n s]
  (let [ms (make-rot4 make-amap-2 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [m0 (aget ms (bit-and i 3))
              m1 (assoc m0 :c i)
              m2 (assoc m1 :d (+ i 1))
              m3 (assoc m2 :e (+ i 2))
              r  (assoc m3 :f (+ i 3))]
          (recur (inc i) (+ acc (count r) (:c r) (:f r))))
        acc))))

(defn b-amap-cond-4-chain [n s]
  (let [ms (make-rot4 make-amap-2 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (cond-> (aget ms (bit-and i 3))
                  true (assoc :c i)
                  (zero? (bit-and i 1)) (assoc :d (+ i 1))
                  true (assoc :e (+ i 2))
                  (pos? (bit-and i 1)) (dissoc :a))]
          (recur (inc i) (+ acc (count r) (:c r) (:e r))))
        acc))))

(defn b-amap-cond-4-mostly-taken [n s]
  (loop [i 0 acc 0]
    (if (< i n)
      (let [take? (pos? (bit-and i 7))
            r (cond-> {:a i :b (+ s i)}
                take? (assoc :c i)
                take? (assoc :d (+ i 1))
                take? (update :b + 1)
                take? (dissoc :a))]
        (recur (inc i) (+ acc (count r) (or (:c r) 0) (:b r))))
      acc)))

(defn b-amap-cond-4-mostly-skipped [n s]
  (loop [i 0 acc 0]
    (if (< i n)
      (let [take? (zero? (bit-and i 7))
            r (cond-> {:a i :b (+ s i)}
                take? (assoc :c i)
                take? (assoc :d (+ i 1))
                take? (update :b + 1)
                take? (dissoc :a))]
        (recur (inc i) (+ acc (count r) (or (:c r) 0) (:b r))))
      acc)))

(defn b-amap-repeat-key-chain [n s]
  (let [ms (make-rot4 make-amap-4 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (aget ms (bit-and i 3))
                    (assoc :a i)
                    (assoc :b (+ i 1))
                    (assoc :a (+ i 2))
                    (update :a inc))]
          (recur (inc i) (+ acc (count r) (:a r) (:b r))))
        acc))))

;; Four increments of the same key. The handwritten variants compute
;; equivalent values directly from the loop index.
(defn b-amap-repeat-key-literal-chain [n s]
  (loop [i 0 acc 0]
    (if (< i n)
      (let [r (-> {:a i :b s}
                  (update :a inc) (update :a inc)
                  (update :a inc) (update :a inc))]
        (recur (inc i) (+ acc (count r) (:a r) (:b r))))
      acc)))

(defn b-amap-repeat-key-literal-variadic [n s]
  (loop [i 0 acc 0]
    (if (< i n)
      (let [r (assoc {:a i :b s} :a (inc i) :a (+ i 2) :a (+ i 3) :a (+ i 4))]
        (recur (inc i) (+ acc (count r) (:a r) (:b r))))
      acc)))

(defn b-amap-repeat-key-literal-transient [n s]
  (loop [i 0 acc 0]
    (if (< i n)
      (let [r (-> (transient {:a i :b s})
                  (assoc! :a (inc i)) (assoc! :a (+ i 2))
                  (assoc! :a (+ i 3)) (assoc! :a (+ i 4))
                  persistent!)]
        (recur (inc i) (+ acc (count r) (:a r) (:b r))))
      acc)))

;; ---------------------------------------------------------------- HAMTs (64 keys)

(defn b-hamt-assoc-3-chain [n s]
  (let [ms (make-rot4 make-hamt-64 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (aget ms (bit-and i 3))
                    (assoc :k2 i)
                    (assoc :k19 (+ i 1))
                    (assoc :k47 (+ i 2)))]
          (recur (inc i) (+ acc (count r) (:k2 r) (:k47 r))))
        acc))))

(defn b-hamt-assoc-3-variadic [n s]
  (let [ms (make-rot4 make-hamt-64 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (assoc (aget ms (bit-and i 3)) :k2 i :k19 (+ i 1) :k47 (+ i 2))]
          (recur (inc i) (+ acc (count r) (:k2 r) (:k47 r))))
        acc))))

(defn b-hamt-assoc-3-transient [n s]
  (let [ms (make-rot4 make-hamt-64 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (transient (aget ms (bit-and i 3)))
                    (assoc! :k2 i)
                    (assoc! :k19 (+ i 1))
                    (assoc! :k47 (+ i 2))
                    persistent!)]
          (recur (inc i) (+ acc (count r) (:k2 r) (:k47 r))))
        acc))))

(defn b-hamt-assoc-8-chain [n s]
  (let [ms (make-rot4 make-hamt-64 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (aget ms (bit-and i 3))
                    (assoc :k1 i)
                    (assoc :k9 (+ i 1))
                    (assoc :k22 (+ i 2))
                    (assoc :k35 (+ i 3))
                    (assoc :k51 (+ i 4))
                    (assoc :n1 (+ i 5))
                    (assoc :n2 (+ i 6))
                    (assoc :n3 (+ i 7)))]
          (recur (inc i) (+ acc (count r) (:k1 r) (:n3 r))))
        acc))))

(defn b-hamt-assoc-8-variadic [n s]
  (let [ms (make-rot4 make-hamt-64 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (assoc (aget ms (bit-and i 3))
                       :k1 i :k9 (+ i 1) :k22 (+ i 2) :k35 (+ i 3)
                       :k51 (+ i 4) :n1 (+ i 5) :n2 (+ i 6) :n3 (+ i 7))]
          (recur (inc i) (+ acc (count r) (:k1 r) (:n3 r))))
        acc))))

(defn b-hamt-assoc-8-transient [n s]
  (let [ms (make-rot4 make-hamt-64 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (transient (aget ms (bit-and i 3)))
                    (assoc! :k1 i)
                    (assoc! :k9 (+ i 1))
                    (assoc! :k22 (+ i 2))
                    (assoc! :k35 (+ i 3))
                    (assoc! :k51 (+ i 4))
                    (assoc! :n1 (+ i 5))
                    (assoc! :n2 (+ i 6))
                    (assoc! :n3 (+ i 7))
                    persistent!)]
          (recur (inc i) (+ acc (count r) (:k1 r) (:n3 r))))
        acc))))

(defn b-hamt-dissoc-4-chain [n s]
  (let [ms (make-rot4 make-hamt-64 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (aget ms (bit-and i 3))
                    (dissoc :k3)
                    (dissoc :k17)
                    (dissoc :k31)
                    (dissoc :k55))]
          (recur (inc i) (+ acc (count r) (:k0 r) (:k63 r))))
        acc))))

(defn b-hamt-dissoc-4-variadic [n s]
  (let [ms (make-rot4 make-hamt-64 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (dissoc (aget ms (bit-and i 3)) :k3 :k17 :k31 :k55)]
          (recur (inc i) (+ acc (count r) (:k0 r) (:k63 r))))
        acc))))

(defn b-hamt-dissoc-4-transient [n s]
  (let [ms (make-rot4 make-hamt-64 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (transient (aget ms (bit-and i 3)))
                    (dissoc! :k3)
                    (dissoc! :k17)
                    (dissoc! :k31)
                    (dissoc! :k55)
                    persistent!)]
          (recur (inc i) (+ acc (count r) (:k0 r) (:k63 r))))
        acc))))

(defn b-hamt-mixed-chain [n s]
  (let [ms (make-rot4 make-hamt-64 s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (aget ms (bit-and i 3))
                    (assoc :k4 i)
                    (dissoc :k18)
                    (update :k0 + i)
                    (assoc :n9 (+ i 1)))]
          (recur (inc i) (+ acc (count r) (:k0 r) (:n9 r))))
        acc))))

;; ---------------------------------------------------------------- nested assoc-in

(defn b-assoc-in-sibling-3-chain [n s]
  (let [ms (make-rot4 make-nested s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (aget ms (bit-and i 3))
                    (assoc-in [:a :b :x] i)
                    (assoc-in [:a :b :y] (+ i 1))
                    (assoc-in [:a :b :z] (+ i 2)))]
          (recur (inc i) (+ acc (get-in r [:a :b :x]) (get-in r [:a :b :z]))))
        acc))))

;; Unlike the rotating inputs above, this map and its nested children never
;; escape before the edits. Use the same paths again to observe the result.
(defn b-assoc-in-sibling-3-literal [n _]
  (loop [i 0 acc 0]
    (if (< i n)
      (let [r (-> {:root {:row {:x 0 :y 0 :z 0 :w 7}}}
                  (assoc-in [:root :row :x] i)
                  (assoc-in [:root :row :y] (+ i 1))
                  (assoc-in [:root :row :z] (+ i 2)))]
        (recur (inc i) (+ acc (get-in r [:root :row :x]) (get-in r [:root :row :z]))))
      acc)))

(defn b-assoc-in-sibling-3-let [n _]
  (loop [i 0 acc 0]
    (if (< i n)
      (let [m0 {:let-root {:let-row {:x 0 :y 0 :z 0 :w 8}}}
            m1 (assoc-in m0 [:let-root :let-row :x] i)
            y  (+ i 1)
            m2 (assoc-in m1 [:let-root :let-row :y] y)
            z  (+ i 2)
            r  (assoc-in m2 [:let-root :let-row :z] z)]
        (recur (inc i) (+ acc (get-in r [:let-root :let-row :x]) (get-in r [:let-root :let-row :z]))))
      acc)))

(defn b-assoc-in-cond-3-mostly-taken [n _]
  (loop [i 0 acc 0]
    (if (< i n)
      (let [r (cond-> (array-map :cond-t-root (array-map :cond-t-row (array-map :x 0 :y 0 :z 0 :w 9)))
                (pos? (bit-and i 7)) (assoc-in [:cond-t-root :cond-t-row :x] i)
                (pos? (bit-and i 7)) (assoc-in [:cond-t-root :cond-t-row :y] (+ i 1))
                (pos? (bit-and i 7)) (assoc-in [:cond-t-root :cond-t-row :z] (+ i 2)))]
        (recur (inc i) (+ acc (get-in r [:cond-t-root :cond-t-row :x]) (get-in r [:cond-t-root :cond-t-row :z]))))
      acc)))

(defn b-assoc-in-cond-3-mostly-skipped [n _]
  (loop [i 0 acc 0]
    (if (< i n)
      (let [r (cond-> (array-map :cond-s-root (array-map :cond-s-row (array-map :x 0 :y 0 :z 0 :w 10)))
                (zero? (bit-and i 7)) (assoc-in [:cond-s-root :cond-s-row :x] i)
                (zero? (bit-and i 7)) (assoc-in [:cond-s-root :cond-s-row :y] (+ i 1))
                (zero? (bit-and i 7)) (assoc-in [:cond-s-root :cond-s-row :z] (+ i 2)))]
        (recur (inc i) (+ acc (get-in r [:cond-s-root :cond-s-row :x]) (get-in r [:cond-s-root :cond-s-row :z]))))
      acc)))

;; ---------------------------------------------------------------- vectors

(defn b-vec-conj-3-chain [n s]
  (let [vs (make-rot4 #(make-vec-n 10 %) s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (aget vs (bit-and i 3))
                    (conj i)
                    (conj (+ i 1))
                    (conj (+ i 2)))]
          (recur (inc i) (+ acc (count r) (peek r))))
        acc))))

(defn b-vec-conj-3-variadic [n s]
  (let [vs (make-rot4 #(make-vec-n 10 %) s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (conj (aget vs (bit-and i 3)) i (+ i 1) (+ i 2))]
          (recur (inc i) (+ acc (count r) (peek r))))
        acc))))

(defn b-vec-conj-3-transient [n s]
  (let [vs (make-rot4 #(make-vec-n 10 %) s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (transient (aget vs (bit-and i 3)))
                    (conj! i)
                    (conj! (+ i 1))
                    (conj! (+ i 2))
                    persistent!)]
          (recur (inc i) (+ acc (count r) (peek r))))
        acc))))

(defn b-vec-conj-8-chain [n s]
  (let [vs (make-rot4 #(make-vec-n 28 %) s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (aget vs (bit-and i 3))
                    (conj i)
                    (conj (+ i 1))
                    (conj (+ i 2))
                    (conj (+ i 3))
                    (conj (+ i 4))
                    (conj (+ i 5))
                    (conj (+ i 6))
                    (conj (+ i 7)))]
          (recur (inc i) (+ acc (count r) (peek r))))
        acc))))

(defn b-vec-conj-8-variadic [n s]
  (let [vs (make-rot4 #(make-vec-n 28 %) s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (conj (aget vs (bit-and i 3))
                      i (+ i 1) (+ i 2) (+ i 3) (+ i 4) (+ i 5) (+ i 6) (+ i 7))]
          (recur (inc i) (+ acc (count r) (peek r))))
        acc))))

(defn b-vec-conj-8-transient [n s]
  (let [vs (make-rot4 #(make-vec-n 28 %) s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (transient (aget vs (bit-and i 3)))
                    (conj! i)
                    (conj! (+ i 1))
                    (conj! (+ i 2))
                    (conj! (+ i 3))
                    (conj! (+ i 4))
                    (conj! (+ i 5))
                    (conj! (+ i 6))
                    (conj! (+ i 7))
                    persistent!)]
          (recur (inc i) (+ acc (count r) (peek r))))
        acc))))

(defn b-vec-assoc-4-chain [n s]
  (let [vs (make-rot4 #(make-vec-n 128 %) s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (aget vs (bit-and i 3))
                    (assoc 3 i)
                    (assoc 40 (+ i 1))
                    (assoc 99 (+ i 2))
                    (assoc 127 (+ i 3)))]
          (recur (inc i) (+ acc (nth r 3) (nth r 127))))
        acc))))

(defn b-vec-assoc-4-variadic [n s]
  (let [vs (make-rot4 #(make-vec-n 128 %) s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (assoc (aget vs (bit-and i 3)) 3 i 40 (+ i 1) 99 (+ i 2) 127 (+ i 3))]
          (recur (inc i) (+ acc (nth r 3) (nth r 127))))
        acc))))

(defn b-vec-assoc-4-transient [n s]
  (let [vs (make-rot4 #(make-vec-n 128 %) s)]
    (loop [i 0 acc 0]
      (if (< i n)
        (let [r (-> (transient (aget vs (bit-and i 3)))
                    (assoc! 3 i)
                    (assoc! 40 (+ i 1))
                    (assoc! 99 (+ i 2))
                    (assoc! 127 (+ i 3))
                    persistent!)]
          (recur (inc i) (+ acc (nth r 3) (nth r 127))))
        acc))))

;; ---------------------------------------------------------------- table & runner

(def benches
  [["amap-assoc-3-chain"       b-amap-assoc-3-chain       250000]
   ["amap-assoc-3-variadic"    b-amap-assoc-3-variadic    250000]
   ["amap-assoc-3-transient"   b-amap-assoc-3-transient   250000]
   ["amap-assoc-6-chain"       b-amap-assoc-6-chain       150000]
   ["amap-assoc-6-variadic"    b-amap-assoc-6-variadic    150000]
   ["amap-assoc-6-transient"   b-amap-assoc-6-transient   150000]
   ["amap-scalar-1"           b-amap-scalar-1             150000]
   ["amap-scalar-2"           b-amap-scalar-2             150000]
   ["amap-scalar-3"           b-amap-scalar-3             150000]
   ["amap-scalar-4"           b-amap-scalar-4             150000]
   ["amap-scalar-5"           b-amap-scalar-5             150000]
   ["amap-scalar-6"           b-amap-scalar-6             150000]
   ["amap-scalar-8"           b-amap-scalar-8             150000]
   ["amap-scalar-5-chain"     b-amap-scalar-5-chain       150000]
   ["amap-scalar-5-transient" b-amap-scalar-5-transient   150000]
   ["amap-scalar-5-tagged"    b-amap-scalar-5-tagged      150000]
   ["amap-scalar-5-string"    b-amap-scalar-5-string      150000]
   ["amap-promote-4-chain"     b-amap-promote-4-chain     100000]
   ["amap-promote-4-variadic"  b-amap-promote-4-variadic  100000]
   ["amap-promote-4-transient" b-amap-promote-4-transient 100000]
   ["amap-remove-1"            b-amap-remove-1            150000]
   ["amap-remove-2"            b-amap-remove-2            150000]
   ["amap-remove-3"            b-amap-remove-3            150000]
   ["amap-remove-4"            b-amap-remove-4            150000]
   ["amap-remove-5"            b-amap-remove-5            150000]
   ["amap-remove-6"            b-amap-remove-6            150000]
   ["amap-remove-6-chain"      b-amap-remove-6-chain      150000]
   ["amap-remove-6-transient"  b-amap-remove-6-transient  150000]
   ["amap-remove-6-misses"     b-amap-remove-6-misses     150000]
   ["amap-remove-6-tagged"     b-amap-remove-6-tagged     150000]
   ["amap-remove-6-string"     b-amap-remove-6-string     150000]
   ["amap-dissoc-3-chain"      b-amap-dissoc-3-chain      250000]
   ["amap-dissoc-3-variadic"   b-amap-dissoc-3-variadic   250000]
   ["amap-dissoc-3-transient"  b-amap-dissoc-3-transient  250000]
   ["amap-mixed-chain"         b-amap-mixed-chain         200000]
   ["amap-mixed-literal"       b-amap-mixed-literal       200000]
   ["amap-let-4-chain"         b-amap-let-4-chain         200000]
   ["amap-cond-4-chain"        b-amap-cond-4-chain        200000]
   ["amap-cond-4-mostly-taken" b-amap-cond-4-mostly-taken 200000]
   ["amap-cond-4-mostly-skipped" b-amap-cond-4-mostly-skipped 250000]
   ["amap-repeat-key-chain"    b-amap-repeat-key-chain    200000]
   ["amap-repeat-key-literal-chain" b-amap-repeat-key-literal-chain 200000]
   ["amap-repeat-key-literal-variadic" b-amap-repeat-key-literal-variadic 200000]
   ["amap-repeat-key-literal-transient" b-amap-repeat-key-literal-transient 200000]
   ["hamt-assoc-3-chain"       b-hamt-assoc-3-chain       150000]
   ["hamt-assoc-3-variadic"    b-hamt-assoc-3-variadic    150000]
   ["hamt-assoc-3-transient"   b-hamt-assoc-3-transient   150000]
   ["hamt-assoc-8-chain"       b-hamt-assoc-8-chain        80000]
   ["hamt-assoc-8-variadic"    b-hamt-assoc-8-variadic     80000]
   ["hamt-assoc-8-transient"   b-hamt-assoc-8-transient    80000]
   ["hamt-dissoc-4-chain"      b-hamt-dissoc-4-chain      120000]
   ["hamt-dissoc-4-variadic"   b-hamt-dissoc-4-variadic   120000]
   ["hamt-dissoc-4-transient"  b-hamt-dissoc-4-transient  120000]
   ["hamt-mixed-chain"         b-hamt-mixed-chain         120000]
   ["assoc-in-sibling-3-chain" b-assoc-in-sibling-3-chain 150000]
   ["assoc-in-sibling-3-literal" b-assoc-in-sibling-3-literal 150000]
   ["assoc-in-sibling-3-let"   b-assoc-in-sibling-3-let   150000]
   ["assoc-in-cond-3-mostly-taken" b-assoc-in-cond-3-mostly-taken 150000]
   ["assoc-in-cond-3-mostly-skipped" b-assoc-in-cond-3-mostly-skipped 250000]
   ["vec-conj-3-chain"         b-vec-conj-3-chain         300000]
   ["vec-conj-3-variadic"      b-vec-conj-3-variadic      300000]
   ["vec-conj-3-transient"     b-vec-conj-3-transient     300000]
   ["vec-conj-8-chain"         b-vec-conj-8-chain         150000]
   ["vec-conj-8-variadic"      b-vec-conj-8-variadic      150000]
   ["vec-conj-8-transient"     b-vec-conj-8-transient     150000]
   ["vec-assoc-4-chain"        b-vec-assoc-4-chain        150000]
   ["vec-assoc-4-variadic"     b-vec-assoc-4-variadic     150000]
   ["vec-assoc-4-transient"    b-vec-assoc-4-transient    150000]])

(defn now-ns []
  (js/Number (js/process.hrtime.bigint)))

(defn median [xs]
  (let [s (vec (sort xs))]
    (nth s (unsigned-bit-shift-right (count s) 1))))

(defn run-time [seed rounds only scale]
  (let [filter-set (when (and only (not= only "all") (not (str/blank? only)))
                     (set (str/split only #",")))]
    (doseq [[label f base-n] benches
            :when (or (nil? filter-set) (contains? filter-set label))]
      (let [n (max 1 (js/Math.round (* base-n scale)))
            warm (max 1 (js/Math.floor (/ n 10)))
            _ (f warm seed)
            samples (array)
            checksum (atom nil)]
        (dotimes [_ rounds]
          (let [t0 (now-ns)
                res (f n seed)
                dt (- (now-ns) t0)]
            (.push samples (/ dt n))
            (reset! checksum res)))
        (js/console.log (str label "\t" (.toFixed (median (vec samples)) 2) "\t" @checksum))))))

(defn register-bench! []
  (let [by-name (js-obj)
        names (array)]
    (doseq [[label f base-n] benches]
      (.push names label)
      (aset by-name label #js {:fn f :baseN base-n}))
    (set! (.-__peBench js/globalThis) #js {:names names :byName by-name})))

(defn main [& args]
  (let [mode (or (first args) "time")]
    (case mode
      "startup"
      (let [check (+ (b-amap-assoc-3-chain 4 7)
                     (b-hamt-assoc-3-chain 4 7)
                     (b-vec-conj-3-chain 4 7))]
        (js/console.log (str "startup\t" check)))

      "register"
      (register-bench!)

      ;; default: "time"
      (let [seed (if (second args) (js/parseInt (second args) 10) 7)
            rounds (if (nth args 2 nil) (js/parseInt (nth args 2) 10) 5)
            only (nth args 3 "all")
            scale (if (nth args 4 nil) (js/parseFloat (nth args 4)) 1.0)]
        (run-time seed rounds only scale)))))
