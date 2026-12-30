(ns athens.bench
  (:require
    [athens.common-db :as common-db]
    [athens.common-events.graph.ops :as graph-ops]
    [athens.common-events.graph.schema :as graph-schema]
    [athens.common-events.resolver.order :as order]
    [athens.common-events.resolver.position :as position]
    [athens.common-events.schema :as event-schema]
    [athens.parser :as parser]
    [athens.patterns :as patterns]
    [athens.undo :as undo]
    [clojure.string :as str]
    [datascript.core :as d]
    [event-sync.core :as event-sync]))

;; ---------------------------------------------------------------------------
;; Deterministic 32-bit FNV-1a checksum (zero reliance on cljs.core/hash or
;; unsorted map/set iteration order)
;; ---------------------------------------------------------------------------

(def ^:const fnv-offset 0x811c9dc5)
(def ^:const fnv-prime 0x01000193)

(defn- fnv-byte
  [h b]
  (unsigned-bit-shift-right (js/Math.imul (bit-xor h (bit-and b 0xff)) fnv-prime) 0))

(defn- fnv-int
  [h n]
  (let [x (bit-and n 0xffffffff)
        h (fnv-byte h x)
        h (fnv-byte h (unsigned-bit-shift-right x 8))
        h (fnv-byte h (unsigned-bit-shift-right x 16))
        h (fnv-byte h (unsigned-bit-shift-right x 24))]
    h))

(defn- fnv-str
  [h s]
  (let [len (.-length s)]
    (loop [i 0
           acc (fnv-int h len)]
      (if (< i len)
        (let [c (.charCodeAt s i)
              acc' (fnv-byte acc c)
              acc'' (if (> c 0xff)
                      (fnv-byte acc' (unsigned-bit-shift-right c 8))
                      acc')]
          (recur (inc i) acc''))
        acc))))

(defn- fnv-hex
  [h]
  (let [s (.toString (unsigned-bit-shift-right h 0) 16)]
    (str (.slice "00000000" (.-length s)) s)))

(declare fnv-val)

(defn- canon-sort-key
  [x]
  (cond
    (nil? x) "0:"
    (boolean? x) (if x "1:1" "1:0")
    (number? x) (str "2:" x)
    (string? x) (str "3:" x)
    (keyword? x) (str "4:" (or (namespace x) "") "/" (name x))
    (symbol? x) (str "5:" (or (namespace x) "") "/" (name x))
    (uuid? x) (str "6:" (str x))
    (sequential? x) (str "7:[" (str/join "," (map canon-sort-key x)) "]")
    (map? x) (str "8:{"
                  (str/join ","
                            (map (fn [[k v]] (str (canon-sort-key k) "=" (canon-sort-key v)))
                                 (sort-by (comp canon-sort-key key) x)))
                  "}")
    (set? x) (str "9:#{"
                  (str/join "," (sort (map canon-sort-key x)))
                  "}")
    :else (str "z:" (str x))))

(defn- fnv-val
  [h x]
  (cond
    (nil? x)
    (fnv-byte h 0)

    (boolean? x)
    (fnv-byte (fnv-byte h 1) (if x 1 0))

    (number? x)
    (fnv-str (fnv-byte h 2) (str x))

    (string? x)
    (fnv-str (fnv-byte h 3) x)

    (keyword? x)
    (-> (fnv-byte h 4)
        (fnv-str (or (namespace x) ""))
        (fnv-str (name x)))

    (symbol? x)
    (-> (fnv-byte h 5)
        (fnv-str (or (namespace x) ""))
        (fnv-str (name x)))

    (uuid? x)
    (fnv-str (fnv-byte h 6) (str x))

    (map? x)
    (let [entries (sort-by (comp canon-sort-key key) x)]
      (reduce (fn [acc [k v]]
                (-> acc (fnv-val k) (fnv-val v)))
              (fnv-int (fnv-byte h 7) (count entries))
              entries))

    (set? x)
    (let [elems (sort-by canon-sort-key x)]
      (reduce fnv-val
              (fnv-int (fnv-byte h 8) (count elems))
              elems))

    (sequential? x)
    (let [acc0 (fnv-byte h 9)]
      (loop [xs (seq x)
             cnt 0
             acc acc0]
        (if xs
          (recur (next xs) (inc cnt) (fnv-val acc (first xs)))
          (fnv-int acc cnt))))

    :else
    (fnv-str (fnv-byte h 10) (str x))))

;; ---------------------------------------------------------------------------
;; Scenario 1: markdown-parse
;; ---------------------------------------------------------------------------

(def ^:private markdown-corpus
  ["# Architecture Overview for [[Knowledge Graph]]"
   "## Q1 [[Project Roadmap [[2026]]]] Milestones #engineering #[[Daily Notes]]"
   "### Deep Dive into [[DataScript]] and ((blk-001))"
   "> Knowledge Graph systems connect [[Athens Research]] notes with **bold** and *italic* emphasis."
   "> Nested quotes referencing [[Compiler [[Pipeline]]]] and ^^highlighted^^ insights."
   "```clojure\n(defn transact-node [db uid text]\n  (d/with db [{:block/uid uid :block/string text}]))\n```"
   "```javascript\nconst edges = nodes.filter(n => n.refs.length > 0);\n```"
   "    (let [x 42]\n      (+ x (* x 2)))"
   "---"
   "Plain paragraph discussing Knowledge Graph ergonomics without brackets, plus [[Knowledge Graph]] linked."
   "Nested links: [[Engineering [[Compiler]] [[Benchmarks]]]] and #[[Release [[v2]]]] tags."
   "Block ref inline ((blk-010)) and titled [graph root]((blk-002)) plus {{embed: ((blk-005))}}."
   "Multiple embeds {{embed: ((blk-014))}} and {{TODO}} with #priority-high #roadmap."
   "Formatting mix: **strong *nested italic***, ~~deprecated API~~, ^^key point^^, and `inline-code`."
   "External link [Athens Docs](https://athensresearch.org/docs \"Athens\") and ![arch](https://example.org/graph.png)."
   "Autolink <https://clojure.org/reference/reader> and email <bench@athens.example>."
   "Bare URLs https://github.com/athensresearch/athens/issues/42 and http://localhost:3000/graph?tab=all in text."
   "Physics note: $$E = mc^2$$ and series $$\\sum_{i=1}^{n} x_i^2 = \\int_0^1 f(t)\\,dt$$."
   "Schedule: January 1st, 2026 kickoff, February 2nd, 2026 review, March 3rd, 2026 release."
   "Milestone dates: April 14th, 2026, May 21st, 2026, June 22nd, 2026, July 23rd, 2026."
   "Unlinked mention of Compiler pipeline and Roadmap targets alongside #Compiler and [[DataScript]]."
   "Code span hides structure: `[[Not A Link]] #not-a-tag ((not-a-ref))` while [[Real Link]] stays live."
   "Double link [[Alpha]] -> [[Beta]] -> [[Gamma]] with ((blk-020)) and ((blk-021))."
   "Hashtags #alpha #beta #gamma_delta #[[Multi Word Tag]] and [[Page With [[Nested #tag]]]]."
   "Multi-line block  \nwith hard line break and [[Cross Ref]] plus https://example.com/a/b/c."
   "Component syntax {{query: [[Tasks]]}} and {{[[TODO]]}} next to **urgent** note."
   "LaTeX matrix $$\\begin{bmatrix} 1 & 0 \\\\ 0 & 1 \\end{bmatrix}$$ for [[Linear Algebra]]."
   "Meeting notes from August 31st, 2026 with [[Team Sync]] and action item ((blk-033))."
   "Parser edge cases: *a* **b** ^^c^^ ~~d~~ `e` and escaped \\*literal\\* stars."
   "Reference chain [first]((blk-007)) [second]((blk-008)) [page]([[Design Doc]])."
   "Searchable text mentioning DataScript index scans, Datalog joins, and Knowledge Graph queries."
   "Another fenced block:\n```sql\nSELECT uid, title FROM pages WHERE refs > 3;\n```"
   "> Multi-line quote line 1 referencing [[Parser]]\n> line 2 referencing ((blk-019)) and #parsing."
   "Dense tags: #t1 #t2 #t3 #t4 #t5 #[[Tag Six]] #[[Tag [[Seven]]]] in one block."
   "URL with parens [Wiki](https://en.wikipedia.org/wiki/Graph_(discrete_mathematics)) and [[Graph Theory]]."
   "Unlinked Roadmap item on October 11th, 2026 and November 12th, 2026 without brackets."
   "Complex inline: **bold with [[Page Link]] and ((blk-040))** plus *italic with #tag*."
   "Nested triple [[Outer [[Middle [[Inner]]]]]] plus {{embed: ((blk-041))}}."
   "Review checklist: {{DONE}} verify [[Benchmarks]], {{TODO}} profile [[DataScript]] queries."
   "Telemetry free note: December 25th, 2026 release candidate for [[Athens Research]]."
   "Math & links: $$f(x) = x^2 + 1$$ plotted in [[Visualization]] via https://vega.github.io/vega/."
   "Short block ((blk-003))"
   "[[Standalone Page Link]]"
   "#standalone-tag"
   "Comparison of **light-cljs** vs **shadow-cljs** on [[Knowledge Graph]] workloads."
   "Trailing links https://clojurescript.org and https://github.com/tonsky/datascript with [[ClojureScript]]."
   "Final summary: [[Compiler]] + [[Parser]] + [[DataScript]] + ((blk-048)) on September 9th, 2026."
   "Property-like text :task/status:: [[In Progress]] assigned to [[Bench User]] ((blk-012))."])

(def ^:private unlinked-titles
  ["Knowledge Graph" "Compiler" "Roadmap" "DataScript"])

(def ^:private split-delims
  ["[[" "https://" "Graph" "(("])

(defn- run-markdown-parse
  [iters]
  (let [n-blocks (count markdown-corpus)]
    (loop [it 0
           h fnv-offset]
      (if (< it iters)
        (let [h' (loop [i 0
                        acc h]
                   (if (< i n-blocks)
                     (let [s (nth markdown-corpus i)
                           ast (parser/parse-to-ast s)
                           sast (parser/structure-parse-to-ast s)
                           refs (common-db/string->lookup-refs s)
                           title (nth unlinked-titles (mod (+ i it) 4))
                           unlinked? (patterns/contains-unlinked? title s)
                           roam-s (patterns/replace-roam-date s)
                           delim (nth split-delims (mod (+ i it) 4))
                           parts (patterns/split-on s delim)]
                       (recur (inc i)
                              (-> acc
                                  (fnv-val ast)
                                  (fnv-val sast)
                                  (fnv-val refs)
                                  (fnv-val unlinked?)
                                  (fnv-str roam-s)
                                  (fnv-val parts))))
                     acc))]
          (recur (inc it) h'))
        (fnv-hex h)))))

;; ---------------------------------------------------------------------------
;; Shared DataScript schema & deterministic graph generator
;; ---------------------------------------------------------------------------

(def ^:private full-schema
  (merge common-db/v1-schema
         common-db/v2-schema
         common-db/v3-schema))

(def ^:private prop-key-titles
  [":task/status" ":task/priority" ":entity/type" ":meta/owner"])

(defn- page-title
  [idx]
  (str "Page-" idx))

(defn- page-uid
  [idx]
  (str "pg-" idx))

(defn- block-uid
  [p-idx b-idx]
  (str "b-" p-idx "-" b-idx))

(defn- make-event-entity
  [eid-num]
  {:event/uid (str "evt-" eid-num)
   :event/time {:time/ts (+ 1700000000 eid-num)}
   :event/auth {:presence/id (str "user-" (mod eid-num 4))}})

(defn- build-base-graph
  "Builds a deterministic DataScript DB with `n-pages` topic pages,
   `blocks-per-page` hierarchical blocks per page (3 levels), property blocks,
   sidebar shortcuts, orphan blocks, and linked `:block/refs` via `linkmaker`."
  [n-pages blocks-per-page n-orphans]
  (let [db0 (d/empty-db full-schema)
        seed-event (make-event-entity 0)
        prop-pages (mapv (fn [idx title]
                           {:block/uid (str "prop-pg-" idx)
                            :node/title title
                            :block/create [:event/uid "evt-0"]
                            :block/edits [[:event/uid "evt-0"]]})
                         (range (count prop-key-titles))
                         prop-key-titles)
        topic-pages (mapv (fn [p]
                            (cond-> {:block/uid (page-uid p)
                                     :node/title (page-title p)
                                     :block/create [:event/uid "evt-0"]
                                     :block/edits [[:event/uid "evt-0"]]}
                              (< p 8) (assoc :page/sidebar p)))
                          (range n-pages))
        db1 (:db-after (d/with db0 (into [seed-event] (concat prop-pages topic-pages))))
        block-txs
        (let [acc (transient [])]
          (dotimes [p n-pages]
            (let [p-u (page-uid p)
                  n-top (min 4 blocks-per-page)]
              ;; Top-level blocks (order 0..n-top-1)
              (dotimes [t n-top]
                (let [u (block-uid p t)
                      ref-page (page-title (mod (+ p t 1) n-pages))
                      ref-page2 (page-title (mod (+ p (* t 3) 2) n-pages))
                      text (case (mod (+ p t) 4)
                             0 (str "Overview of [[" ref-page "]] and #" ref-page2 " with Compiler notes")
                             1 (str "Design spec linking [[" ref-page "]] and Knowledge Graph Roadmap")
                             2 (str "Implementation of DataScript query over [[" ref-page "]]")
                             (str "Benchmark parser milestone for [[" ref-page "]] and [[" ref-page2 "]]"))]
                  (conj! acc {:block/uid u
                              :block/string text
                              :block/open true
                              :block/order t
                              :block/create [:event/uid "evt-0"]
                              :block/edits [[:event/uid "evt-0"]]})
                  (conj! acc {:block/uid p-u
                              :block/children [{:block/uid u}]})))
              ;; Child and grandchild blocks
              (let [rem-blocks (- blocks-per-page n-top)
                    child-counts (js/Array. n-top)]
                (dotimes [i n-top] (aset child-counts i 0))
                (dotimes [k rem-blocks]
                  (let [b-idx (+ n-top k)
                        u (block-uid p b-idx)
                        target-parent-idx (if (< k (quot rem-blocks 2))
                                            (mod k n-top)
                                            (+ n-top (mod k (max 1 (quot rem-blocks 2)))))
                        parent-u (block-uid p target-parent-idx)
                        ord (if (< target-parent-idx n-top)
                              (let [c (aget child-counts target-parent-idx)]
                                (aset child-counts target-parent-idx (inc c))
                                c)
                              (quot (- k (quot rem-blocks 2))
                                    (max 1 (quot rem-blocks 2))))
                        ref-p (mod (+ p b-idx 3) n-pages)
                        ref-b (block-uid ref-p (mod b-idx n-top))
                        text (case (mod (+ p b-idx) 3)
                               0 (str "Detail referencing ((" ref-b ")) and [[" (page-title ref-p) "]]")
                               1 (str "Unlinked " (page-title ref-p) " commentary with #" (page-title (mod (+ p 5) n-pages)))
                               (str "Subtask for [[" (page-title ref-p) "]] referencing ((" ref-b "))"))]
                    (conj! acc {:block/uid u
                                :block/string text
                                :block/open (zero? (mod b-idx 3))
                                :block/order ord
                                :block/create [:event/uid "evt-0"]
                                :block/edits [[:event/uid "evt-0"]]})
                    (conj! acc {:block/uid parent-u
                                :block/children [{:block/uid u}]}))))
              ;; Attach 1 property block to the page and 1 to top block 0
              (let [prop-u1 (str "pr-p-" p)
                    prop-u2 (str "pr-b-" p)]
                (conj! acc {:block/uid prop-u1
                            :block/string (if (even? p) "Active" "Archived")
                            :block/key [:node/title ":task/status"]
                            :block/property-of [:block/uid p-u]
                            :block/create [:event/uid "evt-0"]
                            :block/edits [[:event/uid "evt-0"]]})
                (conj! acc {:block/uid prop-u2
                            :block/string (str "P" (mod p 3))
                            :block/key [:node/title ":task/priority"]
                            :block/property-of [:block/uid (block-uid p 0)]
                            :block/create [:event/uid "evt-0"]
                            :block/edits [[:event/uid "evt-0"]]}))))
          ;; Orphan blocks (no parent, no :node/title, no :block/property-of)
          (dotimes [o n-orphans]
            (conj! acc {:block/uid (str "orphan-" o)
                        :block/string (str "Orphan block " o " mentioning [[" (page-title (mod o n-pages)) "]]")
                        :block/open true
                        :block/create [:event/uid "evt-0"]
                        :block/edits [[:event/uid "evt-0"]]}))
          (persistent! acc))
        db2 (:db-after (d/with db1 block-txs))
        link-txs (common-db/linkmaker db2)
        db3 (if (seq link-txs)
              (:db-after (d/with db2 link-txs))
              db2)]
    db3))

;; ---------------------------------------------------------------------------
;; Scenario 2: graph-transactions
;; ---------------------------------------------------------------------------

(defn- apply-tx-with-links-and-order
  [db tx]
  (let [tx1 (common-db/linkmaker db tx)
        tx2 (common-db/orderkeeper db tx1)]
    (:db-after (d/with db tx2))))

(defn- run-graph-transactions
  [iters]
  (loop [it 0
         h fnv-offset]
    (if (< it iters)
      (let [;; Build ~340-block base graph (20 pages * 14 blocks + 40 props + 4 orphans)
            db0 (build-base-graph 20 14 4)
            evt-ref [:event/uid "evt-0"]
            ;; 1. Add 12 child blocks via position/add-child (:first, :last, :before, :after)
            db1 (reduce
                  (fn [db k]
                    (let [p (mod k 12)
                          uid (str "new-c-" it "-" k)
                          pos (case (mod k 4)
                                0 {:page/title (page-title p) :relation :first}
                                1 {:page/title (page-title p) :relation :last}
                                2 {:block/uid (block-uid p 0) :relation :after}
                                {:block/uid (block-uid p 1) :relation :before})
                          new-blk {:block/uid uid
                                   :block/string (str "Added block " k " -> [[" (page-title (mod (+ p 3) 20)) "]] ((" (block-uid (mod (+ p 1) 20) 0) "))")
                                   :block/open true
                                   :block/create evt-ref
                                   :block/edits [evt-ref]}
                          pos-tx (position/add-child db uid pos evt-ref)]
                      (apply-tx-with-links-and-order db (cons new-blk pos-tx))))
                  db0
                  (range 12))
            ;; 2. Add 6 property blocks via position/add-property
            db2 (reduce
                  (fn [db k]
                    (let [p (mod k 6)
                          uid (str "new-prop-" it "-" k)
                          pos {:block/uid (block-uid p 1)
                               :relation {:page/title ":meta/owner"}}
                          new-blk {:block/uid uid
                                   :block/string (str "Owner-" k " [[" (page-title (mod (+ k 2) 20)) "]]")
                                   :block/create evt-ref
                                   :block/edits [evt-ref]}
                          prop-tx (position/add-property db uid pos evt-ref)]
                      (apply-tx-with-links-and-order db (cons new-blk prop-tx))))
                  db1
                  (range 6))
            ;; 3. Move 8 children within parents via position/move-child-within
            db3 (reduce
                  (fn [db k]
                    (let [p (mod k 8)
                          parent-u (page-uid p)
                          kids (common-db/get-children-uids db [:block/uid parent-u])]
                      (if (>= (count kids) 3)
                        (let [move-u (nth kids (mod k (count kids)))
                              pos (if (even? k)
                                    {:page/title (page-title p) :relation :first}
                                    {:page/title (page-title p) :relation :last})
                              move-tx (position/move-child-within db parent-u move-u pos evt-ref)]
                          (apply-tx-with-links-and-order db move-tx))
                        db)))
                  db2
                  (range 8))
            ;; 4. Remove 4 children via position/remove-child
            db4 (reduce
                  (fn [db k]
                    (let [p (+ 10 (mod k 4))
                          parent-u (page-uid p)
                          kids (common-db/get-children-uids db [:block/uid parent-u])]
                      (if (seq kids)
                        (let [rem-u (last kids)
                              rem-tx (position/remove-child db rem-u parent-u evt-ref)]
                          (apply-tx-with-links-and-order db rem-tx))
                        db)))
                  db3
                  (range 4))
            ;; 5. Direct order/reorder on sidebar shortcuts
            shortcuts-before (common-db/get-sidebar-titles db4)
            shortcuts-after (vec (concat (drop 2 shortcuts-before) (take 2 shortcuts-before)))
            shortcut-tx (order/reorder shortcuts-before shortcuts-after order/shortcut-map-fn)
            db5 (if (seq shortcut-tx)
                  (:db-after (d/with db4 shortcut-tx))
                  db4)
            ;; 6. Retract 2 entire pages recursively via retract-uid-recursively-tx
            db6 (reduce
                  (fn [db p-idx]
                    (let [retract-tx (common-db/retract-uid-recursively-tx db evt-ref (page-uid p-idx))]
                      (apply-tx-with-links-and-order db retract-tx)))
                  db5
                  [18 19])
            ;; Deterministic summary checksum
            datom-count (count (d/datoms db6 :eavt))
            titles (vec (sort (map :node/title (common-db/get-all-pages db6))))
            sidebar (common-db/get-sidebar-titles db6)
            sampled-children (mapv #(common-db/get-children-uids db6 [:block/uid (page-uid %)])
                                   [0 1 5 10 15])
            sample-block-str (common-db/get-block-string db6 (block-uid 0 0))
            h' (-> h
                   (fnv-int datom-count)
                   (fnv-val titles)
                   (fnv-val sidebar)
                   (fnv-val sampled-children)
                   (fnv-str (or sample-block-str "")))]
        (recur (inc it) h'))
      (fnv-hex h))))

;; ---------------------------------------------------------------------------
;; Scenario 3: datalog-queries
;; ---------------------------------------------------------------------------

(def ^:private query-search-terms
  ["compiler" "graph" "roadmap" "datascript" "benchmark" "parser"])

(defn- setup-datalog-queries
  []
  ;; 25 pages * 16 blocks = 400 blocks + 50 prop blocks + 6 orphans = 456 blocks
  (build-base-graph 25 16 6))

(defn- run-datalog-queries
  [db iters]
  (let [page-eids (mapv #(vector :node/title (page-title %)) (range 10))
        block-eids (mapv #(vector :block/uid (block-uid % 0)) (range 12))
        deep-eids (mapv #(vector :block/uid (block-uid (mod % 25) 14)) (range 15))
        same-parent-cases [[(block-uid 0 0) (block-uid 0 1) (block-uid 0 2)]
                           [(block-uid 1 0) (block-uid 1 1)]
                           [(block-uid 0 0) (block-uid 1 0)]
                           [(block-uid 2 4) (block-uid 2 8)]
                           [(block-uid 3 0) (block-uid 3 1) (block-uid 3 2) (block-uid 3 3)]
                           [(block-uid 4 0) (block-uid 5 0)]]
        unlinked-targets [(page-title 0) (page-title 3) (page-title 7) (page-title 12)]]
    (loop [it 0
           h fnv-offset]
      (if (< it iters)
        (let [;; 1. get-all-pages
              all-pages (sort-by :node/title (common-db/get-all-pages db))
              h (reduce (fn [acc p]
                          (-> acc
                              (fnv-str (or (:node/title p) ""))
                              (fnv-str (or (:block/uid p) ""))
                              (fnv-int (count (:block/_refs p)))))
                        (fnv-int h (count all-pages))
                        all-pages)
              ;; 2. get-page-document (10 pages)
              h (reduce (fn [acc eid]
                          (let [doc (common-db/get-page-document db eid)]
                            (-> acc
                                (fnv-str (or (:node/title doc) ""))
                                (fnv-int (count (:block/children doc)))
                                (fnv-val (vec (sort (keys (:block/properties doc))))))))
                        h
                        page-eids)
              ;; 3. get-internal-representation (6 pages)
              h (reduce (fn [acc eid]
                          (fnv-val acc (common-db/get-internal-representation db eid)))
                        h
                        (take 6 page-eids))
              ;; 4. get-linked-refs-by-page-title (10 pages)
              h (reduce (fn [acc i]
                          (let [refs (common-db/get-linked-refs-by-page-title db (page-title i))
                                uids (vec (sort (map :block/uid refs)))]
                            (fnv-val acc uids)))
                        h
                        (range 10))
              ;; 5. orphan-block-uids
              orphans (vec (sort (map first (common-db/orphan-block-uids db))))
              h (fnv-val h orphans)
              ;; 6. same-parent?
              h (reduce (fn [acc uids]
                          (fnv-val acc (common-db/same-parent? db uids)))
                        h
                        same-parent-cases)
              ;; 7. get-parent-eids
              h (reduce (fn [acc eid]
                          (fnv-val acc (common-db/get-parent-eids db eid)))
                        h
                        deep-eids)
              ;; 8. get-block-document
              h (reduce (fn [acc eid]
                          (let [doc (common-db/get-block-document db eid)]
                            (-> acc
                                (fnv-str (or (:block/uid doc) ""))
                                (fnv-str (or (:block/string doc) ""))
                                (fnv-int (count (:block/children doc))))))
                        h
                        block-eids)
              ;; 9a. Case-insensitive search over :aevt :block/string + patterns/re-case-insensitive
              string-datoms (d/datoms db :aevt :block/string)
              h (reduce (fn [acc term]
                          (let [re (patterns/re-case-insensitive term)
                                hits (loop [ds (seq string-datoms)
                                            cnt 0
                                            sum-len 0]
                                       (if ds
                                         (let [s (:v (first ds))]
                                           (if (re-find re s)
                                             (recur (next ds) (inc cnt) (+ sum-len (.-length s)))
                                             (recur (next ds) cnt sum-len)))
                                         [cnt sum-len]))]
                            (-> acc (fnv-int (first hits)) (fnv-int (second hits)))))
                        h
                        query-search-terms)
              ;; 9b. Unlinked-ref scan via Datalog + patterns/contains-unlinked?
              h (reduce (fn [acc title]
                          (let [page-eid (common-db/e-by-av db :node/title title)
                                res (d/q '[:find ?uid
                                           :in $ ?title ?page-eid ?pred
                                           :where
                                           [?e :block/string ?s]
                                           [?e :block/uid ?uid]
                                           [(?pred ?title ?s)]
                                           (not [?e :block/refs ?page-eid])]
                                         db title page-eid patterns/contains-unlinked?)
                                uids (vec (sort (map first res)))]
                            (fnv-val acc uids)))
                        h
                        unlinked-targets)
              ;; 9c. Graph degree aggregation via Datalog
              edges (d/q '[:find ?su ?du
                           :where
                           [?s :block/refs ?d]
                           [?s :block/uid ?su]
                           [?d :block/uid ?du]]
                         db)
              deg-map (reduce (fn [m [su du]]
                                (-> m
                                    (update-in [su :out] (fnil inc 0))
                                    (update-in [du :in] (fnil inc 0))))
                              {}
                              edges)
              h (fnv-val h deg-map)]
          (recur (inc it) h))
        (fnv-hex h)))))

;; ---------------------------------------------------------------------------
;; Scenario 4: ops-and-schema
;; ---------------------------------------------------------------------------

(def ^:private deterministic-uuids
  [#uuid "10000000-0000-4000-8000-000000000001"
   #uuid "10000000-0000-4000-8000-000000000002"
   #uuid "10000000-0000-4000-8000-000000000003"
   #uuid "10000000-0000-4000-8000-000000000004"
   #uuid "10000000-0000-4000-8000-000000000005"
   #uuid "10000000-0000-4000-8000-000000000006"
   #uuid "10000000-0000-4000-8000-000000000007"
   #uuid "10000000-0000-4000-8000-000000000008"
   #uuid "10000000-0000-4000-8000-000000000009"
   #uuid "10000000-0000-4000-8000-00000000000a"
   #uuid "10000000-0000-4000-8000-00000000000b"
   #uuid "10000000-0000-4000-8000-00000000000c"])

(def ^:private invalid-ops
  [{:op/type :block/save
    :op/atomic? true
    :op/args {:block/uid 12345 :block/string "bad uid"}}
   {:op/type :block/new
    :op/atomic? true
    :op/args {:block/uid "u1" :block/position {:block/uid "p1" :relation :invalid-rel}}}
   {:op/type :page/rename
    :op/atomic? false
    :op/args {:page/title "A" :target {:page/title "B"}}}
   {:op/type :unknown/op
    :op/atomic? true
    :op/args {}}
   {:op/type :composite/consequence
    :op/atomic? false
    :op/trigger {:op/type :block/save}
    :op/consequences [{:op/type :block/save :op/atomic? true :op/args {:block/uid "u1"}}]}])

(def ^:private invalid-events
  [{:event/id "not-a-uuid"
    :event/type :op/atomic
    :event/op {:op/type :page/new :op/atomic? true :op/args {:page/title "X"}}}
   {:event/id #uuid "20000000-0000-4000-8000-000000000001"
    :event/type :presence/hello
    :event/args {:session-intro {:username 42}}}
   {:event/id #uuid "20000000-0000-4000-8000-000000000002"
    :event/type :op/atomic
    :event/op {:op/type :block/open :op/atomic? true :op/args {:block/uid "u1" :block/open? "yes"}}}])

(defn- setup-ops-and-schema
  []
  ;; Compact contextual DB (10 pages * 10 blocks + props) for contextual op builders
  (build-base-graph 10 10 2))

(defn- run-ops-and-schema
  [db iters]
  (loop [it 0
         h fnv-offset]
    (if (< it iters)
      (let [op1 (graph-ops/build-page-new-op db "Fresh Page A")
            op2 (graph-ops/build-page-new-op db "Fresh Page B" "fresh-blk-1")
            op3 (graph-ops/build-page-new-op db (page-title 0) "existing-pg-blk-1")
            op4 (graph-ops/build-block-new-op db "new-b-1" {:page/title "Missing Parent" :relation :last})
            op5 (graph-ops/build-block-new-op db "new-b-2" {:block/uid (block-uid 0 0) :relation {:page/title ":custom/tag"}})
            op6 (graph-ops/build-block-save-op db (block-uid 0 0)
                                               "Updated with [[Brand New Page]] and [[Page-1]] and #[[Another New]] ((b-2-0))")
            op7 (graph-ops/build-block-save-op db (block-uid 1 0)
                                               "Plain update referencing existing [[Page-2]] only")
            op8 (graph-ops/build-block-split-op db {:old-block-uid (block-uid 0 0)
                                                    :new-block-uid "split-blk-1"
                                                    :string "First half [[Page-3]] | Second half [[New Split Target]]"
                                                    :index 22
                                                    :relation :after})
            op9 (graph-ops/build-block-remove-merge-op db (block-uid 2 0) (block-uid 2 1) " merged [[New Merged Page]]")
            op10 (graph-ops/build-page-rename-op db (page-title 3) "Renamed [[Page-3]] with [[Sub New Page]]")
            valid-ops [op1 op2 op3 op4 op5 op6 op7 op8 op9 op10]
            ;; Validate every valid op, extract atomics, compute structural-diff, wrap & validate event
            h (loop [i 0
                     acc h]
                (if (< i (count valid-ops))
                  (let [op (nth valid-ops i)
                        ok-op? (graph-schema/valid-atomic-op? op)
                        atomics (graph-ops/extract-atomics op)
                        [removed added] (graph-ops/structural-diff db op)
                        ev {:event/id (nth deterministic-uuids i)
                            :event/type :op/atomic
                            :event/create-time (+ 1700000000000 i)
                            :event/presence-id "bench-client"
                            :event/op op}
                        ok-ev? (event-schema/valid-event? ev)]
                    (recur (inc i)
                           (-> acc
                               (fnv-val ok-op?)
                               (fnv-val ok-ev?)
                               (fnv-int (count atomics))
                               (fnv-val atomics)
                               (fnv-val removed)
                               (fnv-val added))))
                  acc))
            ;; Valid presence events
            presence-events [{:event/id (nth deterministic-uuids 10)
                              :event/type :presence/hello
                              :event/args {:session-intro {:username "alice" :color "#ff00aa" :block-uid "b-0-0"}}}
                             {:event/id (nth deterministic-uuids 11)
                              :event/type :presence/update
                              :event/args {:session-id "sess-1" :username "alice" :block-uid "b-1-0"}}]
            h (reduce (fn [acc ev] (fnv-val acc (event-schema/valid-event? ev)))
                      h
                      presence-events)
            ;; Invalid ops (validate + explain)
            h (reduce (fn [acc bad-op]
                        (-> acc
                            (fnv-val (graph-schema/valid-atomic-op? bad-op))
                            (fnv-val (graph-schema/explain-atomic-op bad-op))))
                      h
                      invalid-ops)
            ;; Invalid events
            h (reduce (fn [acc bad-ev]
                        (fnv-val acc (event-schema/valid-event? bad-ev)))
                      h
                      invalid-events)]
        (recur (inc it) h))
      (fnv-hex h))))

;; ---------------------------------------------------------------------------
;; Scenario 5: event-sync-undo
;; ---------------------------------------------------------------------------

(def ^:private sync-stages [:in-memory :local-storage :server])

(defn- run-event-sync-undo
  [iters]
  (loop [it 0
         h fnv-offset]
    (if (< it iters)
      (let [;; Part A: event-sync multi-stage queue simulation
            st0 (event-sync/create-state :alice sync-stages)
            st1 (reduce (fn [s i]
                          (let [eid (str "a-" i)
                                payload {:seq i :kind :edit :uid (str "u-" (mod i 16))}]
                            (event-sync/add s :in-memory eid payload)))
                        st0
                        (range 48))
            ;; Interleave remote server events
            st2 (reduce (fn [s i]
                          (event-sync/add s :server (str "srv-" i) {:seq i :kind :remote}))
                        st1
                        (range 12))
            ;; Promote oldest 30 from :in-memory -> :local-storage
            st3 (reduce (fn [s i]
                          (event-sync/add s :local-storage (str "a-" i) {:seq i :kind :edit :stage 2}))
                        st2
                        (range 30))
            ;; Promote oldest 18 from :local-storage -> :server
            st4 (reduce (fn [s i]
                          (event-sync/add s :server (str "a-" i) {:seq i :kind :edit :stage 3}))
                        st3
                        (range 18))
            ;; Out-of-order adds and backward noops
            st5 (-> st4
                    (event-sync/add :local-storage "a-40" {:seq 40 :kind :jump})
                    (event-sync/add :server "a-45" {:seq 45 :kind :jump})
                    (event-sync/add :in-memory "a-5" {:seq 5 :kind :noop})
                    (event-sync/add :local-storage "a-10" {:seq 10 :kind :noop})
                    (event-sync/remove :in-memory "a-35" {:seq 35 :kind :rollback})
                    (event-sync/remove :local-storage "a-25" {:seq 25 :kind :rollback})
                    (event-sync/remove :in-memory "a-2" {:seq 2 :kind :noop-remove}))
            h (-> h
                  (fnv-int (:op-count st5))
                  (fnv-val (:last-op st5))
                  (fnv-val (event-sync/stage-log st5 :in-memory))
                  (fnv-val (event-sync/stage-log st5 :local-storage))
                  (fnv-val (event-sync/stage-log st5 :server))
                  (fnv-val (event-sync/log st5)))
            ;; Part B: athens.undo ordered-map undo/redo stack simulation
            u0 (undo/reset {:graph/rev 0})
            ;; Push 45 undo entries (evicts older entries past UNDO_LIMIT=20)
            u1 (reduce (fn [db i]
                         (undo/push-undo db (str "k-" i) {:rev i :delta (mod (* i 7) 13)}))
                       u0
                       (range 45))
            ;; Update existing keys + push more
            u2 (reduce (fn [db i]
                         (undo/push-undo db (str "k-" (+ 30 (mod i 10))) {:rev (+ 100 i) :updated true}))
                       u1
                       (range 12))
            ;; Pop 10 undo -> push redo
            [u3 popped-u]
            (loop [i 0
                   db u2
                   out []]
              (if (< i 10)
                (if-let [[v db'] (undo/pop-undo db)]
                  (recur (inc i)
                         (undo/push-redo db' (str "r-" i) v)
                         (conj out v))
                  [db out])
                [db out]))
            ;; Remove specific keys from undo and redo
            u4 (-> u3
                   (undo/remove "k-32")
                   (undo/remove "r-3")
                   (undo/remove "non-existent"))
            ;; Pop 6 redo -> push undo
            [u5 popped-r]
            (loop [i 0
                   db u4
                   out []]
              (if (< i 6)
                (if-let [[v db'] (undo/pop-redo db)]
                  (recur (inc i)
                         (undo/push-undo db' (str "re-" i) v)
                         (conj out v))
                  [db out])
                [db out]))
            ;; Overflow redo stack past UNDO_LIMIT=20
            u6 (reduce (fn [db i]
                         (undo/push-redo db (str "rx-" i) {:redo-seq i}))
                       u5
                       (range 28))
            ;; Drain remaining undo & redo counts and top elements
            h (-> h
                  (fnv-val popped-u)
                  (fnv-val popped-r)
                  (fnv-int (undo/count-undo u6))
                  (fnv-int (undo/count-redo u6))
                  (fnv-val (first (undo/pop-undo u6)))
                  (fnv-val (first (undo/pop-redo u6))))]
        (recur (inc it) h))
      (fnv-hex h))))

;; ---------------------------------------------------------------------------
;; Scenario registry & runner (shared OSS_BENCH_OPTS protocol)
;; ---------------------------------------------------------------------------

(def ^:private scenario-defs
  [{:name "markdown-parse"
    :base-iters 2
    :setup (constantly nil)
    :run (fn [_ iters] (run-markdown-parse iters))}
   {:name "graph-transactions"
    :base-iters 1
    :setup (constantly nil)
    :run (fn [_ iters] (run-graph-transactions iters))}
   {:name "datalog-queries"
    :base-iters 3
    :setup setup-datalog-queries
    :run run-datalog-queries}
   {:name "ops-and-schema"
    :base-iters 10
    :setup setup-ops-and-schema
    :run run-ops-and-schema}
   {:name "event-sync-undo"
    :base-iters 75
    :setup (constantly nil)
    :run (fn [_ iters] (run-event-sync-undo iters))}])

(def ^:private scenario-by-name
  (into {} (map (juxt :name identity)) scenario-defs))

(defn- hrtime-ms
  [t0 t1]
  (/ (js/Number (js* "(~{} - ~{})" t1 t0)) 1e6))

(defn- median
  [xs]
  (let [sorted (vec (sort xs))
        n (count sorted)
        mid (quot n 2)]
    (if (odd? n)
      (nth sorted mid)
      (/ (+ (nth sorted (dec mid)) (nth sorted mid)) 2.0))))

(defn- parse-opts
  []
  (let [raw (aget (.-env js/process) "OSS_BENCH_OPTS")
        obj (if (and raw (pos? (.-length raw)))
              (js/JSON.parse raw)
              #js {})
        raw-warmup (aget obj "warmup")
        raw-rounds (aget obj "rounds")
        raw-scale (aget obj "scale")
        warmup (if (some? raw-warmup) raw-warmup 2)
        rounds (if (some? raw-rounds) raw-rounds 5)
        scale (if (some? raw-scale) raw-scale 1.0)
        req-scenarios (aget obj "scenarios")]
    (when-not (and (number? warmup) (js/Number.isInteger warmup) (>= warmup 0))
      (throw (js/Error. (str "Invalid warmup: " warmup))))
    (when-not (and (number? rounds) (js/Number.isInteger rounds) (>= rounds 1))
      (throw (js/Error. (str "Invalid rounds: " rounds))))
    (when-not (and (number? scale) (js/Number.isFinite scale) (> scale 0))
      (throw (js/Error. (str "Invalid scale: " scale))))
    (let [selected (if (some? req-scenarios)
                     (do
                       (when-not (js/Array.isArray req-scenarios)
                         (throw (js/Error. "scenarios must be an array")))
                       (mapv (fn [sname]
                               (or (get scenario-by-name sname)
                                   (throw (js/Error. (str "Unknown scenario: " sname)))))
                             (array-seq req-scenarios)))
                     scenario-defs)]
      {:warmup warmup
       :rounds rounds
       :scale scale
       :scenarios selected})))

(defn- run-scenario
  [{:keys [name base-iters setup run]} {:keys [warmup rounds scale]}]
  (let [iters (max 1 (js/Math.round (* base-iters scale)))
        ctx (setup)
        expected-checksum (atom nil)]
    ;; Warmup rounds (untimed, still checksum-verified)
    (dotimes [w warmup]
      (let [chk (run ctx iters)]
        (if-let [exp @expected-checksum]
          (when (not= exp chk)
            (throw (js/Error. (str "Checksum divergence in warmup " w " of " name
                                   ": expected " exp ", got " chk))))
          (reset! expected-checksum chk))))
    ;; Timed rounds
    (let [rounds-ms (js/Array.)]
      (dotimes [r rounds]
        (let [t0 (js/process.hrtime.bigint)
              chk (run ctx iters)
              t1 (js/process.hrtime.bigint)
              ms (hrtime-ms t0 t1)]
          (if-let [exp @expected-checksum]
            (when (not= exp chk)
              (throw (js/Error. (str "Checksum divergence in round " r " of " name
                                     ": expected " exp ", got " chk))))
            (reset! expected-checksum chk))
          (.push rounds-ms ms)))
      #js {:name name
           :iters iters
           :warmup warmup
           :rounds_ms rounds-ms
           :median_ms (median (array-seq rounds-ms))
           :checksum @expected-checksum})))

(defn ^:export main
  []
  (let [opts (parse-opts)
        results (js/Array.)]
    (doseq [sc (:scenarios opts)]
      (.push results (run-scenario sc opts)))
    (let [payload #js {:app "athens"
                       :scenarios results}]
      (.write (.-stdout js/process)
              (str "__OSS_BENCH_JSON__ " (js/JSON.stringify payload) "\n")))))
