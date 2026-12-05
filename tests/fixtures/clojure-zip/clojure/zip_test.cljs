(ns clojure.zip-test
  (:require [cljs.test :refer [deftest is testing]]
            [clojure.zip :as zip]))

(defn- catch-thrown [f]
  (try
    (f)
    ::no-throw
    (catch :default e
      e)))

(defn- loc-meta-fns [loc]
  (let [m (meta loc)]
    [(:zip/branch? m) (:zip/children m) (:zip/make-node m)]))

(deftest test-constructors-and-inspection
  (testing "vector-zip basics"
    (let [z (zip/vector-zip [1 [2 3] []])]
      (is (= [1 [2 3] []] (zip/node z)))
      (is (true? (zip/branch? z)))
      (is (= '(1 [2 3] []) (zip/children z)))
      (is (= [9 10] (zip/make-node z (with-meta [1] {:k :v}) '(9 10))))
      (is (= {:k :v} (meta (zip/make-node z (with-meta [1] {:k :v}) '(9 10)))))
      (let [leaf (zip/down z)
            sub (zip/right leaf)
            empty-br (zip/right sub)]
        (is (= 1 (zip/node leaf)))
        (is (false? (zip/branch? leaf)))
        (is (true? (zip/branch? sub)))
        (is (= '(2 3) (zip/children sub)))
        (is (true? (zip/branch? empty-br)))
        (is (nil? (zip/children empty-br))))))

  (testing "seq-zip basics"
    (let [z (zip/seq-zip '(a (b c) [d e]))]
      (is (= '(a (b c) [d e]) (zip/node z)))
      (is (true? (zip/branch? z)))
      (is (= '(a (b c) [d e]) (zip/children z)))
      (let [rebuilt (zip/make-node z (with-meta '(1) {:m 1}) '(x y))]
        (is (= '(x y) rebuilt))
        (is (= {:m 1} (meta rebuilt))))
      (let [first-leaf (zip/down z)
            nested-seq (zip/right first-leaf)
            vec-leaf (zip/right nested-seq)]
        (is (= 'a (zip/node first-leaf)))
        (is (false? (zip/branch? first-leaf)))
        (is (true? (zip/branch? nested-seq)))
        (is (= '(b c) (zip/children nested-seq)))
        ;; Vectors are leaves in seq-zip.
        (is (= '[d e] (zip/node vec-leaf)))
        (is (false? (zip/branch? vec-leaf))))))

  (testing "xml-zip basics"
    (let [doc {:tag :doc
               :attrs {:version 1}
               :content [{:tag :p :content ["hello"]}
                         {:tag :br}
                         {:tag :empty :content []}
                         "tail"]}
          z (zip/xml-zip doc)]
      (is (= doc (zip/node z)))
      (is (true? (zip/branch? z)))
      (is (= (:content doc) (zip/children z)))
      (is (= {:tag :x :attrs {:a 1} :content ["a" "b"]}
             (zip/make-node z {:tag :x :attrs {:a 1}} '("a" "b"))))
      (is (= {:tag :x :content nil}
             (zip/make-node z {:tag :x :content ["old"]} nil)))
      (let [p-loc (zip/down z)
            text-loc (zip/down p-loc)
            br-loc (zip/right p-loc)
            empty-loc (zip/right br-loc)
            tail-loc (zip/right empty-loc)]
        (is (true? (zip/branch? p-loc)))
        (is (= '("hello") (zip/children p-loc)))
        (is (= "hello" (zip/node text-loc)))
        (is (false? (zip/branch? text-loc)))
        (is (true? (zip/branch? br-loc)))
        (is (nil? (zip/children br-loc)))
        (is (true? (zip/branch? empty-loc)))
        (is (nil? (zip/children empty-loc)))
        (is (= "tail" (zip/node tail-loc)))
        (is (false? (zip/branch? tail-loc))))))

  (testing "location metadata holds :zip/branch?, :zip/children, :zip/make-node"
    (let [b? vector?
          ch seq
          mn (fn [_ cs] (vec cs))
          z (zip/zipper b? ch mn [1 [2 3] 4])]
      (is (identical? b? (:zip/branch? (meta z))))
      (is (identical? ch (:zip/children (meta z))))
      (is (identical? mn (:zip/make-node (meta z))))
      (let [expected [b? ch mn]
            d (zip/down z)
            r (zip/right d)
            rm (zip/rightmost d)
            l (zip/left rm)
            lm (zip/leftmost rm)
            u (zip/up l)
            il (zip/insert-left d 0)
            ir (zip/insert-right d 99)
            rep (zip/replace d 10)
            ed (zip/edit d + 5)
            ic (zip/insert-child r 20)
            ac (zip/append-child r 30)
            nx (zip/next d)
            pv (zip/prev r)
            rem (zip/remove rm)]
        (doseq [loc [d r rm l lm u il ir rep ed ic ac nx pv rem]]
          (is (= expected (loc-meta-fns loc))))))
    (doseq [z [(zip/vector-zip [1])
               (zip/seq-zip '(1))
               (zip/xml-zip {:tag :a :content ["x"]})]]
      (let [m (meta z)]
        (is (fn? (:zip/branch? m)))
        (is (fn? (:zip/children m)))
        (is (fn? (:zip/make-node m)))))))

(deftest test-navigation-and-edges
  (let [data '[[a * b] + [c * d]]
        dz (zip/vector-zip data)]
    (testing "root inspection and off-edge moves at root"
      (is (nil? (zip/path dz)))
      (is (nil? (zip/lefts dz)))
      (is (nil? (zip/rights dz)))
      (is (nil? (zip/up dz)))
      (is (nil? (zip/left dz)))
      (is (nil? (zip/right dz)))
      (is (nil? (zip/prev dz)))
      (is (identical? dz (zip/leftmost dz)))
      (is (identical? dz (zip/rightmost dz)))
      (is (= data (zip/root dz))))

    (testing "down, up, left, right, leftmost, rightmost, path, lefts, rights"
      (let [first-child (zip/down dz)
            plus-loc (zip/right first-child)
            third-child (zip/right plus-loc)
            c-loc (zip/down third-child)
            star-loc (zip/right c-loc)
            d-loc (zip/right star-loc)]
        (is (= '[a * b] (zip/node first-child)))
        (is (= [data] (zip/path first-child)))
        (is (nil? (zip/lefts first-child)))
        (is (= '(+ [c * d]) (zip/rights first-child)))
        (is (nil? (zip/left first-child)))
        (is (identical? first-child (zip/leftmost first-child)))

        (is (= '+ (zip/node plus-loc)))
        (is (= '([a * b]) (zip/lefts plus-loc)))
        (is (= '([c * d]) (zip/rights plus-loc)))

        (is (= '[c * d] (zip/node third-child)))
        (is (nil? (zip/right third-child)))
        (is (nil? (zip/rights third-child)))
        (is (identical? third-child (zip/rightmost third-child)))

        (is (= '* (zip/node star-loc)))
        (is (= [data '[c * d]] (zip/path star-loc)))
        (is (= '(c) (zip/lefts star-loc)))
        (is (= '(d) (zip/rights star-loc)))

        (is (= 'd (zip/node (zip/rightmost c-loc))))
        (is (= '(c *) (zip/lefts (zip/rightmost c-loc))))
        (is (nil? (zip/rights (zip/rightmost c-loc))))
        (is (= 'c (zip/node (zip/leftmost d-loc))))
        (is (nil? (zip/lefts (zip/leftmost d-loc))))
        (is (= '(* d) (zip/rights (zip/leftmost d-loc))))
        (is (= '* (zip/node (zip/left d-loc))))
        (is (= '[c * d] (zip/node (zip/up star-loc))))
        (is (= data (zip/node (zip/up (zip/up star-loc)))))
        (is (nil? (zip/up (zip/up (zip/up star-loc)))))
        (is (= data (zip/root star-loc)))))

    (testing "down on leaves and empty branches returns nil"
      (is (nil? (zip/down (zip/vector-zip 42))))
      (is (nil? (zip/down (zip/vector-zip []))))
      (is (nil? (zip/down (-> (zip/vector-zip [1 []]) zip/down))))
      (is (nil? (zip/down (-> (zip/vector-zip [1 []]) zip/down zip/right))))
      (is (nil? (zip/down (zip/seq-zip :leaf))))
      (is (nil? (zip/down (zip/xml-zip "text"))))
      (is (nil? (zip/down (zip/xml-zip {:tag :empty}))))
      (is (nil? (zip/down (zip/xml-zip {:tag :empty :content []})))))))

(deftest test-depth-first-walk-next-prev-end
  (testing "full depth-first walk forward with next to end?, and backward with prev"
    (let [tree '[[a * b] + [] [c * d]]
          start (zip/vector-zip tree)
          expected-order [tree '[a * b] 'a '* 'b '+ '[] '[c * d] 'c '* 'd]
          [locs end-loc]
          (loop [loc start
                 acc []]
            (if (zip/end? loc)
              [acc loc]
              (recur (zip/next loc) (conj acc loc))))]
      (is (= expected-order (mapv zip/node locs)))
      (is (every? #(false? (zip/end? %)) locs))
      (is (true? (zip/end? end-loc)))
      (is (= tree (zip/node end-loc)))
      (is (= tree (zip/root end-loc)))
      ;; Calling next at end stays at end.
      (is (true? (zip/end? (zip/next end-loc))))
      (is (= end-loc (zip/next end-loc)))
      ;; Walk back with prev from the last real node to root.
      (let [rev-nodes
            (loop [loc (peek locs)
                   acc []]
              (if loc
                (recur (zip/prev loc) (conj acc (zip/node loc)))
                acc))]
        (is (= (vec (reverse expected-order)) rev-nodes)))))

  (testing "single leaf and empty branch trees reach end? in one next step"
    (let [leaf-end (zip/next (zip/vector-zip :only))
          empty-end (zip/next (zip/vector-zip []))]
      (is (true? (zip/end? leaf-end)))
      (is (= :only (zip/root leaf-end)))
      (is (true? (zip/end? empty-end)))
      (is (= [] (zip/root empty-end)))))

  (testing "depth-first replace and remove loops"
    (let [data '[[a * b] + [c * d]]
          replaced (loop [loc (zip/vector-zip data)]
                     (if (zip/end? loc)
                       (zip/root loc)
                       (recur (zip/next (if (= '* (zip/node loc))
                                          (zip/replace loc '/)
                                          loc)))))
          removed (loop [loc (zip/vector-zip data)]
                    (if (zip/end? loc)
                      (zip/root loc)
                      (recur (zip/next (if (= '* (zip/node loc))
                                         (zip/remove loc)
                                         loc)))))]
      (is (= '[[a / b] + [c / d]] replaced))
      (is (= '[[a b] + [c d]] removed)))))

(deftest test-edits-and-remove
  (testing "insert-left, insert-right, replace, edit, insert-child, append-child"
    (let [dz (zip/vector-zip [1 [2 3] 4])
          mid (-> dz zip/down zip/right)]
      (let [il (zip/insert-left mid :before)]
        (is (= [2 3] (zip/node il)))
        (is (= '(1 :before) (zip/lefts il)))
        (is (= [1 :before [2 3] 4] (zip/root il))))
      (let [ir (zip/insert-right mid :after)]
        (is (= [2 3] (zip/node ir)))
        (is (= '(:after 4) (zip/rights ir)))
        (is (= [1 [2 3] :after 4] (zip/root ir))))
      (let [rep (zip/replace mid [20 30])]
        (is (= [20 30] (zip/node rep)))
        (is (= [1 [20 30] 4] (zip/root rep))))
      (let [root-rep (zip/replace dz [:replaced])]
        (is (= [:replaced] (zip/node root-rep)))
        (is (= [:replaced] (zip/root root-rep))))
      (let [ed0 (-> dz zip/down (zip/edit inc))
            ed2 (-> dz zip/down (zip/edit + 10 20))]
        (is (= 2 (zip/node ed0)))
        (is (= [2 [2 3] 4] (zip/root ed0)))
        (is (= 31 (zip/node ed2)))
        (is (= [31 [2 3] 4] (zip/root ed2))))
      (let [ic (zip/insert-child mid 0)
            ac (zip/append-child mid 9)]
        (is (= [0 2 3] (zip/node ic)))
        (is (= [1 [0 2 3] 4] (zip/root ic)))
        (is (= [2 3 9] (zip/node ac)))
        (is (= [1 [2 3 9] 4] (zip/root ac))))
      (let [empty-z (zip/vector-zip [])]
        (is (= [:first] (zip/root (zip/insert-child empty-z :first))))
        (is (= [:last] (zip/root (zip/append-child empty-z :last)))))))

  (testing "remove: left sibling leaf, left sibling nested branch, left sibling empty branch, leftmost child"
    ;; Left sibling is a leaf
    (let [r (-> (zip/vector-zip [1 2 3]) zip/down zip/right zip/remove)]
      (is (= 1 (zip/node r)))
      (is (= [1 3] (zip/root r))))
    ;; Left sibling is a nested branch -> moves to rightmost deepest descendant
    (let [r (-> (zip/vector-zip [[1 [2 3]] 4]) zip/down zip/right zip/remove)]
      (is (= 3 (zip/node r)))
      (is (= [[1 [2 3]]] (zip/root r))))
    ;; Left sibling is an empty branch -> moves to that empty branch
    (let [r (-> (zip/vector-zip [[] 4]) zip/down zip/right zip/remove)]
      (is (= [] (zip/node r)))
      (is (= [[]] (zip/root r))))
    ;; Leftmost child -> moves up to rebuilt parent
    (let [r (-> (zip/vector-zip [[1 2] 3]) zip/down zip/down zip/remove)]
      (is (= [2] (zip/node r)))
      (is (= [[2] 3] (zip/root r))))
    ;; Only child -> moves up to empty parent
    (let [r (-> (zip/vector-zip [[1] 2]) zip/down zip/down zip/remove)]
      (is (= [] (zip/node r)))
      (is (= [[] 2] (zip/root r))))
    ;; Chained removals from comment examples
    (let [dz (zip/vector-zip '[[a * b] + [c * d]])]
      (is (= '[+ [c * d]] (-> dz zip/next zip/remove zip/root)))
      (is (= '[[c * d]] (-> dz zip/next zip/remove zip/next zip/remove zip/root)))))

  (testing "seq-zip and xml-zip edits"
    (let [sz (zip/seq-zip '(1 (2 3) 4))]
      (is (= '(1 (2 30) 4)
             (-> sz zip/down zip/right zip/down zip/right (zip/edit * 10) zip/root)))
      (is (= '(0 1 (2 3) 4 5)
             (-> sz (zip/insert-child 0) (zip/append-child 5) zip/root))))
    (let [xz (zip/xml-zip {:tag :ul
                           :attrs {:class "list"}
                           :content [{:tag :li :content ["a"]}
                                     {:tag :li :content ["b"]}]})]
      (is (= {:tag :ul
              :attrs {:class "list"}
              :content [{:tag :li :content ["0"]}
                        {:tag :li :content ["A"]}
                        {:tag :li :content ["c"]}]}
             (-> xz
                 zip/down
                 zip/down
                 (zip/replace "A")
                 zip/up
                 (zip/insert-left {:tag :li :content ["0"]})
                 zip/right
                 zip/remove
                 zip/up
                 (zip/insert-right {:tag :li :content ["c"]})
                 zip/root)))
      (is (= {:tag :ul :attrs {:class "list"} :content nil}
             (-> (zip/xml-zip {:tag :ul
                               :attrs {:class "list"}
                               :content [{:tag :li :content ["only"]}]})
                 zip/down
                 zip/remove
                 zip/root))))))

(deftest test-errors
  (testing "children on a leaf throws upstream error"
    (is (= "called children on a leaf node"
           (catch-thrown #(zip/children (zip/vector-zip 1)))))
    (is (= "called children on a leaf node"
           (catch-thrown #(zip/children (-> (zip/vector-zip [1 2]) zip/down)))))
    (is (= "called children on a leaf node"
           (catch-thrown #(zip/children (zip/seq-zip :leaf)))))
    (is (= "called children on a leaf node"
           (catch-thrown #(zip/children (zip/xml-zip "leaf")))))
    (is (= "called children on a leaf node"
           (catch-thrown #(zip/insert-child (-> (zip/vector-zip [1]) zip/down) 0))))
    (is (= "called children on a leaf node"
           (catch-thrown #(zip/append-child (-> (zip/vector-zip [1]) zip/down) 0)))))

  (testing "insert-left, insert-right and remove at top throw upstream errors"
    (let [top (zip/vector-zip [1 2])]
      (is (= "Insert at top" (catch-thrown #(zip/insert-left top 0))))
      (is (= "Insert at top" (catch-thrown #(zip/insert-right top 3))))
      (is (= "Remove at top" (catch-thrown #(zip/remove top)))))))

(deftest test-changed-path-rebuilding-and-metadata
  (testing "unchanged navigation never rebuilds nodes"
    (let [rebuilds (atom 0)
          sib [10 20]
          inner [2 3]
          tree [sib inner]
          z (zip/zipper vector?
                        seq
                        (fn [node cs]
                          (swap! rebuilds inc)
                          (with-meta (vec cs) (meta node)))
                        tree)
          walked-root (-> z zip/down zip/down zip/up zip/right zip/down zip/right zip/root)]
      (is (identical? tree walked-root))
      (is (= 0 @rebuilds)))
    ;; Edited path sets :changed? true and rebuilds only the modified ancestor chain.
    (let [rebuilds (atom 0)
          sib [10 20]
          inner [2 3]
          tree [sib inner]
          z (zip/zipper vector?
                        seq
                        (fn [node cs]
                          (swap! rebuilds inc)
                          (with-meta (vec cs) (meta node)))
                        tree)
          edited-loc (-> z zip/down zip/right zip/down zip/right (zip/replace 30))
          parent-loc (zip/up edited-loc)
          new-root (zip/root parent-loc)]
      (is (true? (:changed? (second edited-loc))))
      (is (true? (:changed? (second parent-loc))))
      (is (= [[10 20] [2 30]] new-root))
      ;; Rebuilt inner and tree only (2 calls), leaving untouched sibling identical.
      (is (= 2 @rebuilds))
      (is (identical? sib (first new-root)))
      (is (not (identical? inner (second new-root))))
      (is (not (identical? tree new-root)))))

  (testing "vector-zip preserves metadata on rebuilt branch nodes"
    (let [sib (with-meta [10 20] {:role :sibling})
          inner (with-meta [2 3] {:role :inner})
          tree (with-meta [sib inner] {:role :outer})
          rebuilt (-> (zip/vector-zip tree)
                      zip/down
                      zip/right
                      zip/down
                      zip/right
                      (zip/edit * 10)
                      zip/root)]
      (is (= [[10 20] [2 30]] rebuilt))
      (is (= {:role :outer} (meta rebuilt)))
      (is (= {:role :inner} (meta (second rebuilt))))
      (is (identical? sib (first rebuilt)))
      (is (= {:role :sibling} (meta (first rebuilt)))))
    (let [tree (with-meta [1 2] {:tag :root})
          rebuilt (-> (zip/vector-zip tree) (zip/append-child 3) zip/root)]
      (is (= [1 2 3] rebuilt))
      (is (= {:tag :root} (meta rebuilt)))))

  (testing "seq-zip preserves metadata on rebuilt branch nodes"
    (let [inner (with-meta (list 2 3) {:role :inner-seq})
          tree (with-meta (list 1 inner) {:role :outer-seq})
          rebuilt (-> (zip/seq-zip tree)
                      zip/down
                      zip/right
                      zip/down
                      zip/right
                      (zip/replace 30)
                      zip/root)]
      (is (= '(1 (2 30)) rebuilt))
      (is (= {:role :outer-seq} (meta rebuilt)))
      (is (= {:role :inner-seq} (meta (second rebuilt)))))))

(deftest test-custom-map-zipper
  (testing "custom zipper over a tree of map nodes"
    (let [branch-fn #(contains? % :children)
          children-fn #(seq (:children %))
          make-node-fn (fn [node cs] (assoc node :children (vec cs)))
          tree {:name :root
                :meta-info {:depth 0}
                :children [{:name :a :children []}
                           {:name :b
                            :children [{:name :c :val 1}
                                       {:name :d :val 2}]}]}
          z (zip/zipper branch-fn children-fn make-node-fn tree)]
      (is (identical? branch-fn (:zip/branch? (meta z))))
      (is (identical? children-fn (:zip/children (meta z))))
      (is (identical? make-node-fn (:zip/make-node (meta z))))
      ;; Depth-first walk of names
      (let [names (loop [loc z
                         acc []]
                    (if (zip/end? loc)
                      acc
                      (recur (zip/next loc) (conj acc (:name (zip/node loc))))))]
        (is (= [:root :a :b :c :d] names)))
      ;; Navigate, edit, insert, remove, and rebuild
      (let [updated (-> z
                        zip/down                       ; :a
                        (zip/append-child {:name :a1}) ; add child to empty :a
                        zip/right                      ; :b
                        zip/down                       ; :c
                        (zip/edit update :val + 10)    ; :c val -> 11
                        zip/right                      ; :d
                        (zip/insert-right {:name :e :val 3})
                        zip/remove                     ; remove :d, back to :c
                        zip/root)]
        (is (= {:name :root
                :meta-info {:depth 0}
                :children [{:name :a :children [{:name :a1}]}
                           {:name :b
                            :children [{:name :c :val 11}
                                       {:name :e :val 3}]}]}
               updated)))))

  (testing "custom zipper over nested associative maps"
    (let [map-zip (fn [root]
                    (zip/zipper
                      #(or (map? %) (and (vector? %) (= 2 (count %)) (map? (second %))))
                      #(seq (if (map? %) % (second %)))
                      #(if (map? %1)
                         (with-meta (into {} %2) (meta %1))
                         [(first %1) (with-meta (into {} %2) (meta (second %1)))])
                      root))
          root-map (with-meta {:a (with-meta {:x 1 :y 2} {:inner true}) :b 3}
                              {:outer true})
          edited (loop [loc (map-zip root-map)]
                   (cond
                     (zip/end? loc) (zip/root loc)
                     (and (vector? (zip/node loc)) (= :x (first (zip/node loc))))
                     (recur (zip/next (-> loc
                                          (zip/replace [:x 10])
                                          (zip/insert-right [:z 30]))))
                     :else (recur (zip/next loc))))]
      (is (= {:a {:x 10 :y 2 :z 30} :b 3} edited))
      (is (= {:outer true} (meta edited)))
      (is (= {:inner true} (meta (:a edited)))))))
