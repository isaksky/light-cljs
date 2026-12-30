(ns logseq-bench.core
  "Shared steady-state runtime benchmark suite for Logseq (light-cljs vs shadow-cljs).
   Pure Node.js: zero npm imports, zero DOM/browser shims, deterministic FNV-1a checksums."
  (:require [borkdude.rewrite-edn :as r]
            [cljs.cache :as cache]
            [cljs.tools.reader.edn :as tools-edn]
            [clojure.string :as str]
            [datascript.core :as d]
            [edamame.core :as edamame]
            [fipp.edn :as fipp-edn]
            [frontend.common.cache :as lcache]
            [frontend.common.reaction :as reaction]
            [frontend.dicts :as dicts]
            [frontend.schema.handler.common-config :as common-config]
            [frontend.schema.handler.plugin-config :as plugin-config]
            [instaparse.core :as insta]
            [instaparse.transform :as insta-transform]
            [logseq.clj-fractional-indexing :as fi]
            [logseq.common.config :as lconfig]
            [logseq.common.graph-registry :as greg]
            [logseq.common.path :as lpath]
            [logseq.common.plural :as plural]
            [logseq.common.util.macro :as lmacro]
            [logseq.common.uuid :as lseq-uuid]
            [logseq.db-sync.malli-schema :as sync-schema]
            [logseq.db.frontend.db-ident :as db-ident]
            [logseq.db.frontend.rules :as db-rules]
            [logseq.db.frontend.schema :as db-schema]
            [logseq.graph-parser.schema.mldoc :as mldoc-schema]
            [malli.core :as m]
            [malli.error :as me]
            [tongue.core :as tongue]))

;; ============================================================================
;; Deterministic FNV-1a 32-bit canonical hasher (no cljs.core/hash, no unsorted iteration)

(def ^:private fnv-offset 0x811c9dc5)
(def ^:private fnv-prime 0x01000193)

(defn- fnv-byte [h b]
  (js/Math.imul (bit-xor h (bit-and b 0xff)) fnv-prime))

(defn- fnv-int [h n]
  (let [x (bit-or n 0)]
    (-> h
        (fnv-byte x)
        (fnv-byte (unsigned-bit-shift-right x 8))
        (fnv-byte (unsigned-bit-shift-right x 16))
        (fnv-byte (unsigned-bit-shift-right x 24)))))

(defn- fnv-str [h ^string s]
  (let [n (.-length s)]
    (loop [i 0
           acc (fnv-int h n)]
      (if (< i n)
        (let [c (.charCodeAt s i)
              acc' (fnv-byte acc c)]
          (recur (inc i)
                 (if (> c 0xff)
                   (fnv-byte acc' (unsigned-bit-shift-right c 8))
                   acc')))
        acc))))

(defn- fnv-val [h v]
  (cond
    (nil? v) (fnv-byte h 78)
    (boolean? v) (fnv-byte (fnv-byte h 66) (if v 1 0))
    (number? v) (fnv-str (fnv-byte h 68) (str v))
    (string? v) (fnv-str (fnv-byte h 83) v)
    (keyword? v) (-> (fnv-byte h 75)
                     (fnv-str (or (namespace v) ""))
                     (fnv-byte 47)
                     (fnv-str (name v)))
    (symbol? v) (-> (fnv-byte h 89)
                    (fnv-str (or (namespace v) ""))
                    (fnv-byte 47)
                    (fnv-str (name v)))
    (uuid? v) (fnv-str (fnv-byte h 85) (str v))
    (map? v) (let [entries (sort-by (fn [[k _]] (str k)) (seq v))]
               (reduce (fn [acc [k val']]
                         (-> acc (fnv-val k) (fnv-val val')))
                       (fnv-int (fnv-byte h 77) (count entries))
                       entries))
    (set? v) (let [items (sort-by str (seq v))]
               (reduce fnv-val (fnv-int (fnv-byte h 69) (count items)) items))
    (sequential? v) (reduce fnv-val (fnv-int (fnv-byte h 86) (count v)) v)
    :else (fnv-str (fnv-byte h 79) (str v))))

(defn- fnv-hex [h]
  (.padStart (.toString (unsigned-bit-shift-right h 0) 16) 8 "0"))

(defn- canonical-sort-maps
  "Recursively converts Clojure maps into sorted-maps by (str k) for deterministic pprint."
  [x]
  (cond
    (map? x)
    (into (sorted-map-by (fn [a b] (compare (str a) (str b))))
          (map (fn [[k v]] [k (canonical-sort-maps v)]))
          x)
    (vector? x) (mapv canonical-sort-maps x)
    (list? x) (apply list (map canonical-sort-maps x))
    (set? x) (into (sorted-set-by (fn [a b] (compare (str a) (str b))))
                   (map canonical-sort-maps)
                   x)
    :else x))

;; ============================================================================
;; Scenario 1: datascript-rules

(def ^:private extended-db-schema
  (merge db-schema/schema
         {:logseq.property.class/extends {:db/valueType :db.type/ref
                                          :db/cardinality :db.cardinality/many}
          :logseq.property.class/properties {:db/valueType :db.type/ref
                                             :db/cardinality :db.cardinality/many}
          :logseq.property/status {:db/valueType :db.type/ref
                                   :db/index true}
          :logseq.property/priority {:db/valueType :db.type/ref
                                     :db/index true}
          :logseq.property/default-value {:db/valueType :db.type/ref}
          :logseq.property/scalar-default-value {}
          :logseq.property/public? {}
          :logseq.property/value {}
          :user.property/estimate {:db/index true}
          :user.property/owner {}}))

(defn- pad-hex [n width]
  (.padStart (.toString n 16) width "0"))

(defn- deterministic-uuid [group idx]
  (uuid (str "10000000-" (pad-hex group 4) "-4000-8000-" (pad-hex idx 12))))

(def ^:private extracted-rules-task
  (db-rules/extract-rules db-rules/db-query-dsl-rules
                          [:task :priority :between :has-ref :block-content
                           :tags :scalar-property-with-default :alias :page]
                          :deps db-rules/rules-dependencies))

(defn- build-logseq-db []
  (let [;; Schema & built-in class/property entities
        seed-tx
        [;; Status enum values
         {:db/id -10 :db/ident :status/todo :block/title "Todo"}
         {:db/id -11 :db/ident :status/doing :block/title "Doing"}
         {:db/id -12 :db/ident :status/done :block/title "Done"}
         {:db/id -13 :db/ident :status/backlog :block/title "Backlog"}
         ;; Priority enum values
         {:db/id -20 :db/ident :priority/urgent :block/title "Urgent"}
         {:db/id -21 :db/ident :priority/high :block/title "High"}
         {:db/id -22 :db/ident :priority/medium :block/title "Medium"}
         {:db/id -23 :db/ident :priority/low :block/title "Low"}
         ;; Built-in & user classes
         {:db/id -30 :db/ident :logseq.class/Journal :block/title "Journal"}
         {:db/id -31 :db/ident :logseq.class/Property :block/title "Property"}
         {:db/id -32 :db/ident :logseq.class/Task :block/title "Task"
          :logseq.property.class/properties [-40 -41 -42]}
         {:db/id -33 :db/ident :user.class/Bug :block/title "Bug"
          :logseq.property.class/extends [-32]}
         {:db/id -34 :db/ident :user.class/Feature :block/title "Feature"
          :logseq.property.class/extends [-32]}
         {:db/id -35 :db/ident :user.class/Project :block/title "Project"
          :logseq.property.class/properties [-43]}
         {:db/id -36 :db/ident :user.class/Note :block/title "Note"}
         ;; Properties
         {:db/id -40 :db/ident :logseq.property/status :block/title "Status"
          :block/tags [-31]
          :db/valueType :db.type/ref
          :db/cardinality :db.cardinality/one
          :logseq.property/public? true
          :logseq.property/default-value -10}
         {:db/id -41 :db/ident :logseq.property/priority :block/title "Priority"
          :block/tags [-31]
          :db/valueType :db.type/ref
          :db/cardinality :db.cardinality/one
          :logseq.property/public? true
          :logseq.property/default-value -22}
         {:db/id -42 :db/ident :user.property/estimate :block/title "Estimate"
          :block/tags [-31]
          :logseq.property/public? true
          :logseq.property/scalar-default-value 3}
         {:db/id -43 :db/ident :user.property/owner :block/title "Owner"
          :block/tags [-31]
          :logseq.property/public? true}
         ;; Colliding idents for ensure-unique-db-ident check
         {:db/id -44 :db/ident :user.prop/sprint :block/title "Sprint"}
         {:db/id -45 :db/ident :user.prop/sprint-1 :block/title "Sprint 1"}
         ;; Topic / Project pages + alias
         {:db/id -50 :block/uuid (deterministic-uuid 1 1)
          :block/name "compiler" :block/title "Compiler"
          :block/tags [-35] :user.property/owner "alice"}
         {:db/id -51 :block/uuid (deterministic-uuid 1 2)
          :block/name "cljs-compiler" :block/title "CLJS Compiler"
          :block/alias [-50]}
         {:db/id -52 :block/uuid (deterministic-uuid 1 3)
          :block/name "sync-engine" :block/title "Sync Engine"
          :block/tags [-35] :user.property/owner "bob"}
         {:db/id -53 :block/uuid (deterministic-uuid 1 4)
          :block/name "query-dsl" :block/title "Query DSL"
          :block/tags [-35] :user.property/owner "carol"}]
        db0 (d/db-with (d/empty-db extended-db-schema) seed-tx)
        ;; Build 6 journal pages with 3-level hierarchical blocks & fractional ordering
        journal-days [20260101 20260102 20260103 20260104 20260105 20260106]
        top-keys (fi/generate-n-keys-between nil nil 4)
        child-keys (fi/generate-n-keys-between nil nil 3)
        _ (doseq [k (concat top-keys child-keys)]
            (fi/validate-order-key k fi/base-62-digits))
        topic-uuids [(deterministic-uuid 1 1)
                     (deterministic-uuid 1 3)
                     (deterministic-uuid 1 4)]
        statuses [:status/todo :status/doing :status/done :status/backlog]
        priorities [:priority/urgent :priority/high :priority/medium :priority/low]
        classes [:logseq.class/Task :user.class/Bug :user.class/Feature :user.class/Note]
        tx-pages-and-blocks
        (vec
         (mapcat
          (fn [j-idx day]
            (let [page-tid (- (+ 100 (* j-idx 40)))
                  page-uuid (lseq-uuid/gen-uuid :journal-page-uuid day)
                  page-ent {:db/id page-tid
                            :block/uuid page-uuid
                            :block/name (str "journal-" day)
                            :block/title (str "Journal " day)
                            :block/journal-day day
                            :block/tags [:logseq.class/Journal]}
                  blocks
                  (for [t-idx (range 4)
                        :let [parent-tid (- page-tid 1 (* t-idx 5))
                              topic-ref [:block/uuid (nth topic-uuids (mod (+ j-idx t-idx) 3))]
                              p-cls (nth classes (mod (+ j-idx t-idx) 4))
                              p-task? (not= p-cls :user.class/Note)
                              parent-ent (cond-> {:db/id parent-tid
                                                  :block/uuid (deterministic-uuid (+ 10 j-idx) t-idx)
                                                  :block/title (str "Sprint " day " item " t-idx " compiler query")
                                                  :block/parent page-tid
                                                  :block/page page-tid
                                                  :block/order (nth top-keys t-idx)
                                                  :block/refs [topic-ref]
                                                  :block/tags [p-cls]}
                                           (and p-task? (zero? (mod t-idx 2)))
                                           (assoc :logseq.property/status (nth statuses (mod (+ j-idx t-idx) 4)))
                                           (and p-task? (= 1 (mod t-idx 3)))
                                           (assoc :logseq.property/priority (nth priorities (mod (+ j-idx t-idx) 4)))
                                           (and p-task? (zero? (mod (+ j-idx t-idx) 3)))
                                           (assoc :user.property/estimate (+ 2 (mod (+ j-idx t-idx) 5))))]
                        ent (cons parent-ent
                                  (for [c-idx (range 3)
                                        :let [child-tid (- parent-tid 1 c-idx)
                                              c-cls (nth classes (mod (+ j-idx t-idx c-idx) 4))
                                              c-task? (not= c-cls :user.class/Note)]]
                                    (cond-> {:db/id child-tid
                                             :block/uuid (deterministic-uuid (+ 30 j-idx) (+ (* t-idx 10) c-idx))
                                             :block/title (str "Subtask " day "-" t-idx "-" c-idx " parser sync")
                                             :block/parent parent-tid
                                             :block/page page-tid
                                             :block/order (nth child-keys c-idx)
                                             :block/tags [c-cls]}
                                      (and c-task? (= 1 (mod (+ t-idx c-idx) 2)))
                                      (assoc :logseq.property/status (nth statuses (mod (+ j-idx c-idx) 4)))
                                      (and c-task? (zero? (mod (+ t-idx c-idx) 2)))
                                      (assoc :logseq.property/priority (nth priorities (mod (+ t-idx c-idx) 4))))))]
                    ent)]
              (cons page-ent blocks)))
          (range (count journal-days))
          journal-days))
        db1 (d/db-with db0 tx-pages-and-blocks)
        ;; Incremental update & retract round using fractional mid-key insertion
        mid-keys (fi/generate-n-keys-between (nth top-keys 0) (nth top-keys 1) 2)
        _ (doseq [k mid-keys] (fi/validate-order-key k fi/base-62-digits))
        target-u (deterministic-uuid 10 1)
        temp-u (deterministic-uuid 99 1)
        journal2-u (lseq-uuid/gen-uuid :journal-page-uuid 20260102)
        db2 (d/db-with db1
                       [{:block/uuid target-u
                         :block/order (first mid-keys)
                         :logseq.property/status :status/doing
                         :user.property/estimate 8}
                        {:db/id -900
                         :block/uuid temp-u
                         :block/title "Transient scratch block"
                         :block/parent [:block/uuid journal2-u]
                         :block/page [:block/uuid journal2-u]
                         :block/order (second mid-keys)
                         :block/tags [:user.class/Bug]}])
        db3 (d/db-with db2 [[:db/retractEntity [:block/uuid temp-u]]])]
    {:db db3
     :top-keys top-keys
     :mid-keys mid-keys
     :compiler-uuid (deterministic-uuid 1 1)
     :template-uuid (lseq-uuid/gen-journal-template-block
                     (lseq-uuid/gen-uuid :journal-page-uuid 20260104)
                     (deterministic-uuid 1 1))}))

(defn- run-datascript-rules-once [iter-idx]
  (let [v1 (db-schema/parse-schema-version "65.40")
        v2 (db-schema/parse-schema-version [64 (+ 10 (mod iter-idx 5))])
        vcmp (db-schema/compare-schema-version v1 v2)
        vstr (db-schema/schema-version->string v1)
        {:keys [db top-keys mid-keys compiler-uuid template-uuid]} (build-logseq-db)
        norm-ident (db-ident/normalize-ident-name-part "99 Task Priority! (v2)")
        uniq-colliding (db-ident/ensure-unique-db-ident db :user.prop/sprint)
        uniq-fresh (db-ident/ensure-unique-db-ident db :user.prop/release-track)
        ;; Q1: Logseq :task rule (with Task subclasses + default Todo status)
        q-tasks (sort
                 (d/q '[:find [?b ...]
                        :in $ % ?statuses
                        :where
                        (task ?b ?statuses)]
                      db extracted-rules-task #{"todo" "doing"}))
        ;; Q2: Logseq :priority rule
        q-priority (sort
                    (d/q '[:find [?b ...]
                           :in $ % ?prios
                           :where
                           (priority ?b ?prios)]
                         db extracted-rules-task #{"urgent" "high"}))
        ;; Q3: :between + :has-ref (recursive parent) + :block-content
        q-between-ref (sort
                       (d/q '[:find [?b ...]
                              :in $ % ?start ?end ?ref-u ?needle
                              :where
                              [?ref :block/uuid ?ref-u]
                              (between ?b ?start ?end)
                              (has-ref ?b ?ref)
                              (block-content ?b ?needle)]
                            db extracted-rules-task 20260102 20260105 compiler-uuid "sync"))
        ;; Q4: :tags + :scalar-property-with-default
        q-estimates (sort-by
                     first
                     (d/q '[:find ?b ?est
                            :in $ % ?tags ?prop
                            :where
                            (tags ?b ?tags)
                            (scalar-property-with-default ?b ?prop ?est)]
                          db extracted-rules-task #{:logseq.class/Task} :user.property/estimate))
        ;; Q5: :alias + :page
        q-alias (sort
                 (d/q '[:find [?name ...]
                        :in $ % ?p-u
                        :where
                        [?p :block/uuid ?p-u]
                        (alias ?p ?a)
                        [?a :block/name ?name]]
                      db extracted-rules-task compiler-uuid))
        ;; Deep pull-many on top 12 task entities
        pulled (d/pull-many
                db
                [:db/id :block/title :block/order
                 {:block/page [:block/name :block/journal-day]}
                 {:block/tags [:db/ident]}
                 {:block/refs [:block/title]}
                 {:block/_parent [:block/title :block/order]}]
                (vec (take 12 q-tasks)))
        ;; :avet datoms scans
        journal-datoms (mapv (fn [dt] [(.-e dt) (.-v dt)])
                             (d/datoms db :avet :block/journal-day))
        est-datoms (mapv (fn [dt] [(.-e dt) (.-v dt)])
                         (d/datoms db :avet :user.property/estimate))
        order-count (count (d/datoms db :avet :block/order))]
    (-> fnv-offset
        (fnv-val [vcmp vstr norm-ident uniq-colliding uniq-fresh (str template-uuid)
                  top-keys mid-keys])
        (fnv-val q-tasks)
        (fnv-val q-priority)
        (fnv-val q-between-ref)
        (fnv-val q-estimates)
        (fnv-val q-alias)
        (fnv-val pulled)
        (fnv-val journal-datoms)
        (fnv-val est-datoms)
        (fnv-int order-count))))

(defn- bench-datascript-rules [iters]
  (loop [i 0
         h fnv-offset]
    (if (< i iters)
      (recur (inc i) (fnv-int h (run-datascript-rules-once i)))
      (fnv-hex h))))

;; ============================================================================
;; Scenario 2: malli-sync-mldoc

(def ^:private malli-validators-delay
  (delay
    {:mldoc-valid? (m/validator mldoc-schema/block-ast-with-pos-coll-schema)
     :mldoc-explain (m/explainer mldoc-schema/block-ast-with-pos-coll-schema)
     :config-valid? (m/validator common-config/Config-edn)
     :config-explain (m/explainer common-config/Config-edn)
     :plugins-valid? (m/validator plugin-config/Plugins-edn)
     :plugins-explain (m/explainer plugin-config/Plugins-edn)
     :ws-client-explain (m/explainer sync-schema/ws-client-message-schema)
     :ws-server-explain (m/explainer sync-schema/ws-server-message-schema)}))

(def ^:private valid-ws-client-msgs
  [{:type "hello" :client "desktop-0.11.0"}
   {:type "presence" :editing-block-uuid "00000001-2026-0102-0000-000000000000"}
   {:type "pull" :since 42}
   {:type "tx/batch"
    :client-revision "rev-9876"
    :t-before 42
    :txs [{:tx-id "00000001-2026-0102-0000-000000000001"
           :tx "[[:db/add 10 :block/title \"Updated\"]]"
           :outliner-op "edit"}
          {:tx-id "00000001-2026-0102-0000-000000000002"
           :tx "[[:db/add 11 :block/order \"a1\"]]"
           :outliner-op "indent"}]}
   {:type "ping"}])

(def ^:private invalid-ws-client-msgs
  [{:type "tx/batch"
    :t-before "not-an-int"
    :txs [{:tx-id "not-a-uuid" :tx 123}]}
   {:type "hello" :client 99}
   {:type "unknown-op" :foo "bar"}])

(def ^:private valid-ws-server-msgs
  [{:type "hello" :t 100 :checksum "abc123def"}
   {:type "online-users"
    :online-users [{:user-id "u1" :email "alice@example.com" :username "alice" :name "Alice"}
                   {:user-id "u2" :email nil :username "bob" :name "Bob"}]}
   {:type "presence" :user-id "u1" :editing-block-uuid "00000001-2026-0102-0000-000000000000"}
   {:type "pull/ok"
    :t 105
    :checksum "ff00aa11"
    :txs [{:tx-id "00000001-2026-0103-0000-000000000001" :t 103 :tx "tx-103" :outliner-op "insert"}
          {:tx-id "00000001-2026-0103-0000-000000000002" :t 104 :tx "tx-104" :outliner-op nil}]}
   {:type "tx/batch/ok" :t-before 105 :t 106 :checksum "11223344"}
   {:type "changed" :t 107}
   {:type "tx/reject"
    :reason "stale"
    :t 107
    :retryable true
    :success-tx-ids ["00000001-2026-0103-0000-000000000001"]
    :failed-tx-id "00000001-2026-0103-0000-000000000002"
    :missing-block-uuids ["00000001-2026-0103-0000-000000000099"]
    :error-detail "Client behind server"}
   {:type "pong"}
   {:type "error" :message "rate limited"}])

(def ^:private invalid-ws-server-msgs
  [{:type "tx/reject" :reason "bogus-reason" :t "bad"}
   {:type "pull/ok" :t 10 :txs [{:t "bad" :tx 42}]}])

(def ^:private http-req-samples
  [[:graphs/create {:graph-name "Knowledge Base" :schema-version "65.40" :graph-e2ee? true}]
   [:graph-members/create {:email "dev@logseq.com" :role "manager"}]
   [:sync/tx-batch {:client-revision "r1" :t-before 10
                    :txs [{:tx-id "00000001-2026-0104-0000-000000000001" :tx "[]" :outliner-op "move"}]}]
   [:e2ee/grant-access {:target-user-email+encrypted-aes-key-coll
                        [{:email "bob@logseq.com" :encrypted-aes-key "base64key=="}]}]])

(def ^:private http-resp-samples
  [[:graphs/list {:graphs [{:graph-id "g1" :graph-name "Main" :role "manager"
                            :created-at 1700000000 :updated-at 1700001000}]
                  :user-rsa-keys-exists? true}]
   [:sync/tx-receipts {:through 25
                       :receipts [{:tx-id "t1" :t 24} {:tx-id "t2" :t 25}]}]
   [:sync/snapshot-download {:ok true :t 25 :key "snap-25" :url "https://sync.example/s25" :content-encoding "gzip"}]])

(def ^:private valid-mldoc-ast
  [[["Heading"
     {:title [["Plain" "Architecture Overview "]
              ["Emphasis" [["Bold"] [["Plain" "v2"]]]]
              ["Spaces" " "]
              ["Tag" [["Plain" "compiler"]]]]
      :tags ["compiler" "design"]
      :marker "TODO"
      :level 2
      :numbering [1 2]
      :priority "A"
      :anchor "arch-overview"
      :meta {:source "md"}
      :size 24}]
    {:start_pos 0 :end_pos 45}]
   [["Paragraph"
     [["Plain" "See "]
      ["Link" {:url ["Page_ref" "Query DSL"]
               :label [["Plain" "Query DSL"]]
               :title "Query DSL"
               :full_text "[[Query DSL]]"
               :metadata ""}]
      ["Plain" " and "]
      ["Code" "(d/q query db)"]
      ["Plain" " scheduled "]
      ["Timestamp" ["Scheduled" {:date {:year 2026 :month 1 :day 15}
                                 :wday "Thu"
                                 :time {:hour 9 :min 30}
                                 :repetition nil
                                 :active true}]]
      ["Spaces" " "]
      ["Cookie" ["Absolute" 3 5]]
      ["Spaces" " "]
      ["Latex_Fragment" ["Inline" "x^2 + y^2 = z^2"]]
      ["Spaces" " "]
      ["Macro" {:name "embed" :arguments ["((block-1))"]}]
      ["Spaces" " "]
      ["Email" {:local_part "team" :domain "logseq.com"}]
      ["Spaces" " "]
      ["Nested_link" {:content "Parent [[Child]]"
                      :children [["Label" "Parent "]
                                 ["Nested_link" {:content "Child"
                                                 :children [["Label" "Child"]]}]]}]]]
    {:start_pos 46 :end_pos 240}]
   [["List"
     [{:content [["Paragraph" [["Plain" "First checklist item"]]]]
       :items [{:content [["Paragraph" [["Verbatim" "nested verbatim"]]]]
                :items []
                :number nil
                :name []
                :checkbox true
                :indent 2
                :ordered false}]
       :number 1
       :name []
       :checkbox false
       :indent 0
       :ordered true}]]
    {:start_pos 241 :end_pos 320}]
   [["Src" {:lines ["(defn add [a b]" "  (+ a b))"]
            :language "clojure"
            :options nil
            :pos_meta {:start_pos 321 :end_pos 365}}]
    {:start_pos 321 :end_pos 365}]
   [["Property_Drawer"
     [["status" "Doing" [["Plain" "Doing"]]]
      ["priority" "High" [["Plain" "High"]]]]]
    {:start_pos 366 :end_pos 410}]
   [["Table"
     {:header [[["Plain" "Metric"]] [["Plain" "Value"]]]
      :groups [[[[["Plain" "Build"]] [["Code" "1.2s"]]]
                [[["Plain" "Size"]] [["Code" "820KB"]]]]]
      :col_groups [1 1]}]
    {:start_pos 411 :end_pos 480}]
   [["Horizontal_Rule"] nil]])

(def ^:private invalid-mldoc-ast
  [[["Heading" {:title [["Plain" "Broken"]] :tags ["ok"] :level "two" :anchor "a" :meta {}}]
    {:start_pos 0 :end_pos 10}]
   [["Src" {:lines [123] :language "clojure"}]
    {:start_pos 11 :end_pos 20}]])

(def ^:private valid-config-sample
  {:meta/version 1
   :ui/enable-tooltip? true
   :ui/show-brackets? true
   :start-of-week 1
   :export/bullet-indentation :two-spaces
   :default-home {:page "Contents" :sidebar ["Page A" "Page B"]}
   :shortcuts {:editor/new-block "enter" :editor/highlight false :editor/up ["ctrl+k" "up"]}
   :commands [["js" "Javascript"] ["md" "Markdown"]]
   :macros {"poem" "Rose is $1, violet is $2"}
   :ref/default-open-blocks-level 2
   :mobile/photo {:allow-editing? true :quality 85}
   :quick-capture-options {:insert-today? true :redirect-page? false :default-page "Inbox" :prettify-url? true}})

(def ^:private invalid-config-sample
  {:meta/version "one"
   :start-of-week 9
   :export/bullet-indentation :three-spaces
   :block/title-max-length "10000"})

(def ^:private valid-plugins-sample
  {:logseq-agenda {:version "2.14.1" :repo "haydenull/logseq-plugin-agenda" :effect true :theme false}
   :logseq-catppuccin {:version "1.4.0" :repo "catppuccin/logseq" :effect false :theme true}
   :logseq-journals-calendar {:version "0.10.12" :repo "xyhp915/logseq-journals-calendar" :effect true :theme false}})

(def ^:private invalid-plugins-sample
  {:bad-plugin {:version 123 :repo "user/repo" :effect "yes" :theme false}})

(defn- try-coerce [coercer payload]
  (try
    [:ok (coercer payload)]
    (catch :default e
      [:err (ex-message e)])))

(defn- run-malli-sync-mldoc-once []
  (let [{:keys [mldoc-valid? mldoc-explain
                config-valid? config-explain
                plugins-valid? plugins-explain
                ws-client-explain ws-server-explain]} @malli-validators-delay
        h0 fnv-offset
        h1 (reduce (fn [acc msg]
                     (fnv-val acc (try-coerce sync-schema/ws-client-message-coercer msg)))
                   h0 valid-ws-client-msgs)
        h2 (reduce (fn [acc msg]
                     (-> acc
                         (fnv-val (try-coerce sync-schema/ws-client-message-coercer msg))
                         (fnv-val (me/humanize (ws-client-explain msg)))))
                   h1 invalid-ws-client-msgs)
        h3 (reduce (fn [acc msg]
                     (fnv-val acc (try-coerce sync-schema/ws-server-message-coercer msg)))
                   h2 valid-ws-server-msgs)
        h4 (reduce (fn [acc msg]
                     (-> acc
                         (fnv-val (try-coerce sync-schema/ws-server-message-coercer msg))
                         (fnv-val (me/humanize (ws-server-explain msg)))))
                   h3 invalid-ws-server-msgs)
        h5 (reduce (fn [acc [k payload]]
                     (fnv-val acc (try-coerce (get sync-schema/http-request-coercers k) payload)))
                   h4 http-req-samples)
        h6 (reduce (fn [acc [k payload]]
                     (fnv-val acc (try-coerce (get sync-schema/http-response-coercers k) payload)))
                   h5 http-resp-samples)
        h7 (-> h6
               (fnv-val (mldoc-valid? valid-mldoc-ast))
               (fnv-val (mldoc-valid? invalid-mldoc-ast))
               (fnv-val (me/humanize (mldoc-explain invalid-mldoc-ast)))
               (fnv-val (config-valid? valid-config-sample))
               (fnv-val (config-valid? invalid-config-sample))
               (fnv-val (me/humanize (config-explain invalid-config-sample)))
               (fnv-val (plugins-valid? valid-plugins-sample))
               (fnv-val (plugins-valid? invalid-plugins-sample))
               (fnv-val (me/humanize (plugins-explain invalid-plugins-sample))))]
    h7))

(defn- bench-malli-sync-mldoc [iters]
  (loop [i 0
         h fnv-offset]
    (if (< i iters)
      (recur (inc i) (fnv-int h (run-malli-sync-mldoc-once)))
      (fnv-hex h))))

;; ============================================================================
;; Scenario 3: edn-rewrite-pprint

(def ^:private config-edn-template
  "{:meta/version 1

 ;; Hide empty block properties
 ;; Default value: false
 :ui/hide-empty-properties? false

 ;; Enable tooltip preview on hover.
 :ui/enable-tooltip? true

 ;; Display brackets [[]] around page references.
 :ui/show-brackets? true

 ;; Display all lines of a block when referencing ((block)).
 :ui/show-full-blocks? false

 ;; Automatically expand block references when zooming in.
 :ui/auto-expand-block-refs? true

 ;; Disable accent marks when searching.
 :feature/enable-search-remove-accents? true

 ;; Specify the number of days displayed in the future.
 :scheduled/future-days 7

 ;; Specify the first day of the week (0 Monday .. 6 Sunday).
 :start-of-week 6

 ;; Set bullet indentation when exporting.
 :export/bullet-indentation :tab

 ;; Define the default home page and sidebar status.
 :default-home {:page \"Contents\"
                :sidebar [\"Page A\" \"Page B\"]}

 ;; Configure custom shortcuts.
 :shortcuts {:editor/new-block \"enter\"
             :editor/new-line \"shift+enter\"
             :editor/highlight false
             :editor/up [\"ctrl+k\" \"up\"]}

 :shortcut/doc-mode-enter-for-new-block? false

 ;; Block content larger than `block/title-max-length` will not be searchable.
 :block/title-max-length 10000
 :ui/show-command-doc? true
 :ui/show-empty-bullets? false

 ;; Pre-defined :view function to use with advanced queries.
 :query/views
 {:pprint
  (fn [r] [:pre.code (pprint r)])}

 ;; Add custom commands to the command palette.
 :commands
 [[\"js\" \"Javascript\"]
  [\"md\" \"Markdown\"]]

 :outliner/block-title-collapse-enabled? false

 ;; Macros replace texts and will make you more productive.
 :macros {\"poem\" \"Rose is $1, violet is $2.\"
          \"badge\" \"[$1]: $2\"}

 ;; Default expansion level for linked references.
 :ref/default-open-blocks-level 2

 ;; Mobile photo upload configuration.
 :mobile/photo
 {:allow-editing? true
  :quality 80}

 ;; Extra CodeMirror options.
 :editor/extra-codemirror-options
 {:lineWrapping false
  :lineNumbers true
  :readOnly false}

 ;; Quick capture options.
 :quick-capture-options
 {:insert-today? false
  :redirect-page? false
  :default-page \"quick capture\"
  :prettify-url? true}
}")

(def ^:private config-validator-delay
  (delay (m/validator common-config/Config-edn)))

(defn- run-edn-rewrite-pprint-once [iter-idx]
  (let [config-valid? @config-validator-delay
        parsed (r/parse-string config-edn-template)
        delta (inc (mod iter-idx 7))
        edited (-> parsed
                   (r/assoc :start-of-week (mod iter-idx 7))
                   (r/assoc :export/bullet-indentation :two-spaces)
                   (r/assoc-in [:default-home :page] (str "Journal-" delta))
                   (r/assoc-in [:shortcuts :ui/toggle-settings] "t s")
                   (r/update-in [:mobile/photo :quality] (fn [node] (+ (r/sexpr node) delta)))
                   (r/update-in [:ref/default-open-blocks-level] (fn [node] (+ (r/sexpr node) 1)))
                   (r/assoc-in [:quick-capture-options :insert-today?] true)
                   (r/dissoc :ui/hide-empty-properties?))
        rewritten-str (str edited)
        data-rewrite (r/sexpr edited)
        valid? (config-valid? data-rewrite)
        data-edamame (edamame/parse-string rewritten-str)
        data-tools (tools-edn/read-string rewritten-str)
        equal-all? (and (= data-rewrite data-edamame)
                        (= data-rewrite data-tools))
        canonical (canonical-sort-maps data-rewrite)
        pretty-str (with-out-str (fipp-edn/pprint canonical {:width 72}))]
    (-> fnv-offset
        (fnv-val valid?)
        (fnv-val equal-all?)
        (fnv-str rewritten-str)
        (fnv-str pretty-str))))

(defn- bench-edn-rewrite-pprint [iters]
  (loop [i 0
         h fnv-offset]
    (if (< i iters)
      (recur (inc i) (fnv-int h (run-edn-rewrite-pprint-once i)))
      (fnv-hex h))))

;; ============================================================================
;; Scenario 4: i18n-and-domain

(def ^:private locales-to-test
  [:en :de :nl :fr :zh-CN :zh-Hant :af :ca :es :nb-NO
   :pt-BR :pt-PT :ru :ja :it :tr :ko :pl :sk :vi
   :uk :fa :id :cs :ar])

(def ^:private i18n-queries
  [[:ui/delete]
   [:ui/confirm]
   [:nav/journals]
   [:nav/flashcards]
   [:settings/encryption]
   [:electron/version "0.11.0"]
   [:plugin/installed-plugin "logseq-agenda"]
   [:graph/displayed-tags-count 4 12]
   [:page/added-tag-to-node "Task" "Roadmap"]
   [:block.comments/collapsed-summary 3 "Alice"]
   [:graph/link-count 1]
   [:graph/link-count 7]
   [:import/report-truncated 50 240]
   [:nonexistent/missing-key-fallback]])

(def ^:private plural-words
  ["block" "page" "query" "child" "person" "index" "matrix" "analysis"
   "schema" "cactus" "leaf" "ox" "mouse" "status" "alias" "software"
   "metadata" "Quiz" "THIEF" "Passerby"])

(def ^:private sample-paths
  ["/Users/alice/graphs/main/pages/../assets/diagram.png"
   "file:///Users/alice/graphs/main/pages/Compiler%20Notes.md"
   "assets://localhost/logseq__file/Users/alice/assets/spec%20v2.pdf"
   "memory://graph/journals/2026_01_04.md"
   "https://docs.logseq.com/handbook/queries"
   "assets/images/logo.SVG"
   "./assets/video/demo.mp4"
   "pages/nested/sub/notes.org"])

(def ^:private sample-reactions
  [{:logseq.property.reaction/emoji-id "thumbs_up"
    :logseq.property/created-by-ref {:db/id 1 :block/uuid "u-1" :block/title "alice"}}
   {:logseq.property.reaction/emoji-id "thumbs_up"
    :logseq.property/created-by-ref {:db/id 2 :block/uuid "u-2" :block/title "bob"}}
   {:logseq.property.reaction/emoji-id "rocket"
    :logseq.property/created-by-ref {:db/id 2 :block/uuid "u-2" :block/title "bob"}}
   {:logseq.property.reaction/emoji-id "eyes"
    :logseq.property/created-by-ref {:db/id 3 :block/uuid "u-3" :block/title "carol"}}
   {:logseq.property.reaction/emoji-id "thumbs_up"
    :logseq.property/created-by-ref {:db/id 3 :block/uuid "u-3" :block/title "carol"}}
   {:logseq.property.reaction/emoji-id "heart"
    :logseq.property/created-by-ref {:db/id 1 :block/uuid "u-1" :block/title "alice"}}
   {:logseq.property.reaction/emoji-id "rocket"
    :logseq.property/created-by-ref {:db/id 4 :block/uuid "u-4" :block/title "dave"}}])

(def ^:private sample-macros
  {"poem" "Rose is $1, violet is $2."
   "badge" "[$1:$2]($3)"
   "query-note" "Query $1 on $2"})

(def ^:private translate-delay
  (delay (tongue/build-translate (merge dicts/dicts {:tongue/fallback :en}))))

(defn- run-i18n-and-domain-once [iter-idx]
  (let [translate @translate-delay
        ;; 1. Translate & interpolate across all 25 real locales
        h1 (reduce
            (fn [acc locale]
              (reduce
               (fn [acc2 q]
                 (fnv-str acc2 (str (apply translate locale q))))
               acc
               i18n-queries))
            (-> fnv-offset
                (fnv-int (count dicts/languages))
                (fnv-int (count dicts/categories))
                (fnv-int (count dicts/abbreviated-commands)))
            locales-to-test)
        ;; 2. logseq.common.plural
        h2 (reduce
            (fn [acc w]
              (let [p (plural/plural w)
                    s (plural/singular p)]
                (-> acc
                    (fnv-str p)
                    (fnv-str s)
                    (fnv-str (plural/pluralize w 1 true))
                    (fnv-str (plural/pluralize w 5 true))
                    (fnv-val (plural/is-plural? p))
                    (fnv-val (plural/is-singular? s)))))
            h1 plural-words)
        ;; 3. logseq.common.path
        h3 (reduce
            (fn [acc p]
              (-> acc
                  (fnv-val (lpath/filename p))
                  (fnv-val (lpath/split-ext p))
                  (fnv-val (lpath/file-stem p))
                  (fnv-val (lpath/file-ext p))
                  (fnv-str (lpath/path-normalize p))
                  (fnv-str (lpath/url-to-path p))
                  (fnv-val (lpath/parent p))
                  (fnv-val (lpath/basename p))
                  (fnv-val (lpath/absolute? p))
                  (fnv-val (lpath/protocol-url? p))))
            (-> h2
                (fnv-str (lpath/path-join "/Users/alice/graphs" "main" "../shared" "pages/home.md"))
                (fnv-str (lpath/url-join "file:///Users/alice/graphs/main" "assets" "pic.png"))
                (fnv-val (lpath/trim-dir-prefix "/Users/alice/graphs/main"
                                                "/Users/alice/graphs/main/pages/sub/doc.md")))
            sample-paths)
        ;; 4. logseq.common.config
        files [{:path "/pages/home.md"} {:path "/logseq/bak/old.md"}
               {:path "/.git/HEAD"} {:path "/journals/2026_01_01.md"}]
        visible (mapv :path (lconfig/remove-hidden-files files {:hidden ["/logseq/bak" ".git"]} :path))
        h4 (-> h3
               (fnv-val visible)
               (fnv-str (lconfig/strip-leading-db-version-prefix "  logseq_db_my-graph  "))
               (fnv-str (lconfig/canonicalize-db-version-repo "logseq_db_logseq_db_notes"))
               (fnv-val (lconfig/local-relative-asset? "./assets/img.png"))
               (fnv-val (lconfig/local-protocol-asset? "assets://localhost/a.png"))
               (fnv-val (lconfig/protocol-path? "https://logseq.com"))
               (fnv-str (lconfig/remove-asset-protocol "assets://localhost/a.png")))
        ;; 5. logseq.common.graph-registry
        reg (-> []
                (greg/upsert-entry {:graph-id "g-1" :repo "  logseq_db_personal " :graph-name " Personal " :rtc-graph-id "old"})
                (greg/upsert-entry {:local-graph-id "g-2" :repo "logseq_db_work" :graph-name "Work Notes"})
                (greg/upsert-entry {:graph-id "g-3" :repo "logseq_db_research" :graph-name "Research"})
                (greg/upsert-entry {:graph-id "g-2" :repo "logseq_db_work" :graph-name "Work Updated"}))
        r1 (greg/resolve-target reg {:graph-id "g-2"})
        r2 (greg/resolve-target reg {:graph-identifier "personal"})
        r3 (greg/resolve-target reg {:graph-identifier "Research"})
        h5 (-> h4 (fnv-val reg) (fnv-val r1) (fnv-val r2) (fnv-val r3))
        ;; 6. logseq.common.util.macro
        expanded [(lmacro/expand-value-if-macro "{{poem red blue}}" sample-macros)
                  (lmacro/expand-value-if-macro "{{badge build passing https://ci.example}}" sample-macros)
                  (lmacro/expand-value-if-macro "{{query-note tasks 2026}}" sample-macros)
                  (lmacro/expand-value-if-macro "plain text without macro" sample-macros)]
        ;; 7. frontend.common.reaction
        rx-summary (reaction/summarize sample-reactions 2)
        ;; 8. frontend.common.cache (LRU eviction on cljs.cache + tailrecursion.priority-map)
        *lru (volatile! (lcache/empty-lru 16))
        cached-compute (lcache/cache-fn
                        *lru
                        (fn [k] [k [k]])
                        (fn [k] (str "val-" (* k 31) "-" (mod (+ k iter-idx) 7))))
        lru-results (mapv cached-compute
                          [1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16
                           3 5 7 17 18 19 20 1 2 3 21 22 23 24 5 20])
        lru-keys (vec (sort (keys @*lru)))
        lru-hit? (cache/has? @*lru 20)]
    (-> h5
        (fnv-val expanded)
        (fnv-val rx-summary)
        (fnv-val lru-results)
        (fnv-val lru-keys)
        (fnv-val lru-hit?))))

(defn- bench-i18n-and-domain [iters]
  (let [_ @translate-delay]
    (loop [i 0
           h fnv-offset]
      (if (< i iters)
        (recur (inc i) (fnv-int h (run-i18n-and-domain-once i)))
        (fnv-hex h)))))

;; ============================================================================
;; Scenario 5: calc-grammar (exact Logseq src/resources/grammar/calc.bnf)

(def ^:private calc-grammar-str
  "<start> = assignment | expr | comment | directive
expr = add-sub [comment]
comment = <#'\\s*(#.*$)?'>
<add-sub> = pow-term | mul-div | add | sub | variable
add = add-sub <'+'> mul-div
sub = add-sub <'-'> mul-div
<mul-div> = pow-term | mul | div | mod
mul = mul-div <'*'> pow-term
div = mul-div <'/'> pow-term
mod = mul-div <'mod'> pow-term
<pow-term> = pow | factorial | term
pow = posterm <'^'> pow-term
factorial = posterm <'!'> <#'\\s*'>
<function> = log | ln | exp | sqrt | abs | sin | cos | tan | acos | asin | atan
log = <#'\\s*'> <'log('> expr <')'> <#'\\s*'>
ln = <#'\\s*'> <'ln('> expr <')'> <#'\\s*'>
exp = <#'\\s*'> <'exp('> expr <')'> <#'\\s*'>
sqrt = <#'\\s*'> <'sqrt('> expr <')'> <#'\\s*'>
abs = <#'\\s*'> <'abs('> expr <')'> <#'\\s*'>
sin = <#'\\s*'> <'sin('> expr <')'> <#'\\s*'>
cos = <#'\\s*'> <'cos('> expr <')'> <#'\\s*'>
tan = <#'\\s*'> <'tan('> expr <')'> <#'\\s*'>
atan = <#'\\s*'> <'atan('> expr <')'> <#'\\s*'>
acos = <#'\\s*'> <'acos('> expr <')'> <#'\\s*'>
asin = <#'\\s*'> <'asin('> expr <')'> <#'\\s*'>
<posterm> = function | percent | scientific | number | mixed-number | variable | <#'\\s*'> <'('> expr <')'> <#'\\s*'>
negterm = <#'\\s*'> <'-'> ( posterm | pow | factorial )
<term> = negterm | posterm
scientific = #'\\s*[0-9]*\\.?[0-9]+(e|E)[\\-\\+]?[0-9]+()\\s*'
number = decimal-number | hexadecimal-number | octal-number | binary-number
<decimal-number> = #'\\s*(\\d+(,\\d+)*(\\.\\d*)?|\\d*\\.\\d+)\\s*'
<hexadecimal-number> = #'\\s*0x([0-9a-fA-F]+(,[0-9a-fA-F]+)*(\\.[0-9a-fA-F]*)?|[0-9a-fA-F]*\\.[0-9a-fA-F]+)\\s*'
<octal-number> = #'\\s*0o([0-7]+(,[0-7]+)*(\\.[0-7]*)?|[0-7]*\\.[0-7]+)\\s*'
<binary-number> = #'\\s*0b([01]+(,[01]+)*(\\.[01]*)?|[01]*\\.[01]+)\\s*'
mixed-number = <#'\\s*'> digits <#'\\s+'> digits <'/'> digits <#'\\s*'>
percent = number <'%'> <#'\\s*'>
variable = #'\\s*_*[a-zA-Z]+[_a-zA-Z0-9]*\\s*'
toassign = #'\\s*_*[a-zA-Z]+[_a-zA-Z0-9]*\\s*'
assignment = toassign <#'\\s*'> <'='> <#'\\s*'> expr
<directive> = <#'\\s*\\:'> (format | base) <#'\\s*'> [comment]
<format> = <#'(format|fmt)\\s+'> ( format-fix | format-sci | format-norm | format-frac | format-impf )
format-fix = <#'(?i)fix(ed)?\\s*'> digits
format-sci = <#'(?i)sci(entific)?\\s*'> [digits]
format-norm = <#'(?i)norm(al)?\\s*'> [digits]
format-frac = <#'(?i)frac(tions?)?\\s*'> [digits]
format-impf = <#'(?i)imp(roper)?\\s*'> [digits]
base = base-hex | base-dec | base-oct | base-bin
<base-hex> = #'(?i)hex' <#'(?i)(adecimal)?'>
<base-dec> = #'(?i)dec' <#'(?i)(imal)?'>
<base-oct> = #'(?i)oct' <#'(?i)(al)?'>
<base-bin> = #'(?i)bin' <#'(?i)(ary)?'>
digits = #'\\d+'")

(def ^:private calc-parser-delay
  (delay (insta/parser calc-grammar-str)))

(def ^:private calc-constants
  {"PI" js/Math.PI
   "E" js/Math.E})

(defn- calc-factorial [n]
  (if (and (js/Number.isInteger n) (>= n 0) (< n 170))
    (loop [i 2 acc 1.0]
      (if (<= i n)
        (recur (inc i) (* acc i))
        acc))
    js/NaN))

(defn- parse-calc-number [s]
  (js/Number (str/replace (str/trim s) "," "")))

(defn- eval-calc-ast [env ast]
  (first
   (insta-transform/transform
    {:number parse-calc-number
     :percent (fn [a] (/ a 100.0))
     :scientific parse-calc-number
     :mixed-number (fn [whole num den] (+ whole (/ num den)))
     :negterm (fn [a] (- a))
     :expr identity
     :add +
     :sub -
     :mul *
     :div /
     :mod mod
     :pow (fn [a b] (js/Math.pow a b))
     :factorial calc-factorial
     :abs (fn [a] (js/Math.abs a))
     :sqrt (fn [a] (js/Math.sqrt a))
     :log (fn [a] (js/Math.log10 a))
     :ln (fn [a] (js/Math.log a))
     :exp (fn [a] (js/Math.exp a))
     :sin (fn [a] (js/Math.sin a))
     :cos (fn [a] (js/Math.cos a))
     :tan (fn [a] (js/Math.tan a))
     :atan (fn [a] (js/Math.atan a))
     :asin (fn [a] (js/Math.asin a))
     :acos (fn [a] (js/Math.acos a))
     :assignment (fn [v val']
                   (vswap! env assoc v val')
                   val')
     :toassign str/trim
     :comment (constantly nil)
     :digits (fn [d] (js/parseInt d 10))
     :format-fix (fn [places] (vswap! env assoc :mode "fix" :places places) (:last @env))
     :format-sci (fn [& [places]] (vswap! env assoc :mode "sci" :places places) (:last @env))
     :format-norm (fn [& [prec]] (vswap! env assoc :mode "norm" :precision prec) (:last @env))
     :format-frac (fn [& [den]] (vswap! env assoc :mode "frac" :max-den den) (:last @env))
     :format-impf (fn [& [den]] (vswap! env assoc :mode "impf" :max-den den) (:last @env))
     :base (fn [b] (vswap! env assoc :base (str/lower-case b)) (:last @env))
     :variable (fn [v]
                 (let [k (str/trim v)]
                   (or (get calc-constants k)
                       (get @env k)
                       (throw (js/Error. (str "Unknown var: " k))))))}
    ast)))

(def ^:private calc-expressions
  ["rate = 0.075"
   "principal = 12,500.50"
   "total = principal * (1 + rate)^4"
   "((12 + 34.5) * (8 - 3.25)) / (2^3 + 1)"
   "-3^2 + 4 * (17 mod 5) - 5.5"
   "sin(PI / 6) + cos(PI / 3) + tan(PI / 4)"
   "asin(0.5) + acos(0.5) + atan(1)"
   "log(1000) + ln(E^3) + exp(0.5) + sqrt(144) + abs(-42.5)"
   "6! / (3! * 2!) + 2^3^2"
   "10! / 8! - 5!"
   "2 3/4 + 1 5/8 - 1 1/4"
   "1,250.00 * 15% + 250 * 8.5%"
   "0xFF + 0x1A - 0o77 + 0b101010"
   "1.25e3 + 3.5E-2 * 1e4"
   "monthly = (total - principal) / 12 # interest per month"
   ":format fix 4 # display mode"
   ":dec"
   "# standalone comment"])

(defn- format-calc-result [v]
  (cond
    (nil? v) "nil"
    (number? v) (let [n (if (zero? v) 0.0 v)]
                  (.toFixed n 6))
    :else (str v)))

(defn- run-calc-grammar-once []
  (let [parse @calc-parser-delay
        env (volatile! {})]
    (reduce
     (fn [acc expr-str]
       (let [ast (parse expr-str)]
         (if (insta/failure? ast)
           (throw (js/Error. (str "Calc parse failure on: " expr-str)))
           (let [res (eval-calc-ast env ast)]
             (when (some? res)
               (vswap! env assoc :last res))
             (fnv-str acc (format-calc-result res))))))
     fnv-offset
     calc-expressions)))

(defn- bench-calc-grammar [iters]
  (let [_ @calc-parser-delay]
    (loop [i 0
           h fnv-offset]
      (if (< i iters)
        (recur (inc i) (fnv-int h (run-calc-grammar-once)))
        (fnv-hex h)))))

;; ============================================================================
;; Harness & Uniform Protocol

(def ^:private all-scenarios
  [{:name "datascript-rules" :base-iters 3 :run bench-datascript-rules}
   {:name "malli-sync-mldoc" :base-iters 120 :run bench-malli-sync-mldoc}
   {:name "edn-rewrite-pprint" :base-iters 8 :run bench-edn-rewrite-pprint}
   {:name "i18n-and-domain" :base-iters 50 :run bench-i18n-and-domain}
   {:name "calc-grammar" :base-iters 6 :run bench-calc-grammar}])

(def ^:private scenario-by-name
  (into {} (map (fn [s] [(:name s) s])) all-scenarios))

(defn- now-ns []
  (let [hr (aget js/process "hrtime")
        bi (aget hr "bigint")]
    (.call bi hr)))

(defn- ns->ms [t0 t1]
  (/ (js/Number (- t1 t0)) 1e6))

(defn- parse-opts []
  (let [raw (when (and (exists? js/process) (.-env js/process))
              (aget (.-env js/process) "OSS_BENCH_OPTS"))
        parsed (when (and (string? raw) (pos? (.-length raw)))
                 (js/JSON.parse raw))
        warmup (if (and parsed (some? (aget parsed "warmup")))
                 (aget parsed "warmup")
                 2)
        rounds (if (and parsed (some? (aget parsed "rounds")))
                 (aget parsed "rounds")
                 5)
        scale (if (and parsed (some? (aget parsed "scale")))
                (aget parsed "scale")
                1.0)
        raw-scenarios (when parsed (aget parsed "scenarios"))]
    (when-not (and (js/Number.isInteger warmup) (>= warmup 0))
      (throw (js/Error. (str "Invalid warmup: " warmup))))
    (when-not (and (js/Number.isInteger rounds) (>= rounds 1))
      (throw (js/Error. (str "Invalid rounds: " rounds))))
    (when-not (and (number? scale) (js/Number.isFinite scale) (> scale 0))
      (throw (js/Error. (str "Invalid scale: " scale))))
    (let [selected
          (if (nil? raw-scenarios)
            all-scenarios
            (do
              (when-not (js/Array.isArray raw-scenarios)
                (throw (js/Error. "scenarios must be an array")))
              (mapv (fn [sname]
                      (or (get scenario-by-name sname)
                          (throw (js/Error. (str "Unknown scenario: " sname)))))
                    (array-seq raw-scenarios))))]
      {:warmup warmup
       :rounds rounds
       :scale scale
       :scenarios selected})))

(defn- median [xs]
  (let [s (vec (sort xs))
        n (count s)
        mid (quot n 2)]
    (if (odd? n)
      (nth s mid)
      (/ (+ (nth s (dec mid)) (nth s mid)) 2.0))))

(defn- run-scenario [{:keys [name base-iters run]} {:keys [warmup rounds scale]}]
  (let [iters (js/Math.max 1 (js/Math.round (* base-iters scale)))
        expected-checksum
        (loop [w 0
               first-cs nil]
          (if (< w warmup)
            (let [cs (run iters)]
              (when (and first-cs (not= cs first-cs))
                (throw (js/Error. (str "Checksum diverged during warmup for " name
                                       ": expected " first-cs ", got " cs))))
              (recur (inc w) (or first-cs cs)))
            first-cs))
        rounds-ms #js []
        final-checksum
        (loop [r-idx 0
               ref-cs expected-checksum]
          (if (< r-idx rounds)
            (let [t0 (now-ns)
                  cs (run iters)
                  t1 (now-ns)
                  ms (ns->ms t0 t1)]
              (when (and ref-cs (not= cs ref-cs))
                (throw (js/Error. (str "Checksum diverged on round " r-idx " for " name
                                       ": expected " ref-cs ", got " cs))))
              (.push rounds-ms ms)
              (recur (inc r-idx) (or ref-cs cs)))
            ref-cs))]
    (js-obj
     "name" name
     "iters" iters
     "warmup" warmup
     "rounds_ms" rounds-ms
     "median_ms" (median (array-seq rounds-ms))
     "checksum" final-checksum)))

(defn ^:export main []
  (let [opts (parse-opts)
        results #js []]
    (doseq [sc (:scenarios opts)]
      (.push results (run-scenario sc opts)))
    (let [payload (js-obj "app" "logseq" "scenarios" results)]
      (js/console.log (str "__OSS_BENCH_JSON__ " (js/JSON.stringify payload))))))
