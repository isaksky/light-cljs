#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[clojure.string :as str])

(def default-crates
  [["light-cljs" "src"]
   ["bbp-tables" "crates/bbp-tables/src"]
   ["bbp-rt" "crates/bbp-rt/src"]
   ["bbp-host" "crates/bbp-host/src"]
   ["bbp-vm" "crates/bbp-vm/src"]])

(def crates
  (if (seq *command-line-args*)
    (vec (for [p *command-line-args*] [p p]))
    default-crates))

(def bbp-crates #{"bbp_tables" "bbp_rt" "bbp_host" "bbp_vm"})

(defn module-name [src-root path]
  (let [rel (str (fs/relativize src-root path))
        no-ext (str/replace rel #"\.rs$" "")
        parts (str/split no-ext #"/")]
    (if (= "mod" (last parts))
      (str/join "::" (butlast parts))
      (str/join "::" parts))))

(defn extract-inline-crate [text]
  (map second (re-seq #"\bcrate::([a-zA-Z_][a-zA-Z0-9_]*)::" text)))

(defn extract-use-paths [text]
  (let [stmt-matches (re-seq #"(?s)\buse\s+crate::([a-zA-Z_][a-zA-Z0-9_]*(?:::[a-zA-Z_][a-zA-Z0-9_]*)?)" text)
        brace-matches (re-seq #"(?s)\buse\s+crate::\{([^}]+)\}" text)
        from-braces (mapcat (fn [[_ body]]
                              (for [item (str/split body #",")
                                    :let [t (str/trim item)
                                          m (re-find #"^([a-zA-Z_][a-zA-Z0-9_]*)" t)]
                                    :when m]
                                (second m)))
                            brace-matches)]
    (set (concat (map #(first (str/split (second %) #"::")) stmt-matches)
                 from-braces
                 (extract-inline-crate text)))))

(defn extract-cross-crate [text]
  (set (for [[_ c] (re-seq #"\b(bbp_tables|bbp_rt|bbp_host|bbp_vm)::" text)] c)))

(defn extract-ext-crates [text]
  (let [ignored #{"std" "core" "alloc" "crate" "super" "self" "bbp_tables" "bbp_rt" "bbp_host" "bbp_vm"}
        matches (re-seq #"(?m)^\s*(?:pub(?:\([^)]*\))?\s+)?use\s+([a-zA-Z_][a-zA-Z0-9_]*)::" text)]
    (vec (sort (remove ignored (set (map second matches)))))))

(defn detect-hazards [text]
  (let [ext (extract-ext-crates text)]
    (cond-> []
      (re-find #"\bstruct\s+\w+<'" text) (conj "lifetime-struct")
      (re-find #"\b(?:Arc|Mutex|RwLock|OnceLock|Atomic\w*)<" text) (conj "shared/sync")
      (re-find #"\bAtomic(?:U64|U32|Bool|Usize)\b" text) (conj "atomic")
      (re-find #"\bunsafe\b" text) (conj "unsafe")
      (re-find #"\bthread_local!" text) (conj "thread-local")
      (seq ext) (conj (str "ext:" (str/join "," ext))))))

(defn topo-sort [graph]
  (let [nodes (vec (sort (keys graph)))
        in-deg (atom (into {} (for [n nodes] [n (count (get-in graph [n :deps]))])))
        dependents (reduce (fn [acc n]
                             (reduce (fn [a d] (update a d (fnil conj []) n))
                                     acc
                                     (get-in graph [n :deps])))
                           {}
                           nodes)]
    (loop [queue (vec (sort (filter #(zero? (get @in-deg %)) nodes)))
           order []]
      (if (empty? queue)
        {:order order
         :cycle (vec (sort (remove (set order) nodes)))}
        (let [cur (first queue)
              rest-q (subvec queue 1)
              newly-ready (atom [])]
          (doseq [dep (sort (get dependents cur))]
            (let [nd (swap! in-deg update dep dec)]
              (when (zero? (get nd dep))
                (swap! newly-ready conj dep))))
          (recur (into rest-q @newly-ready) (conj order cur)))))))

(defn analyze-crate [[crate-name src-root]]
  (let [rs-files (->> (fs/glob src-root "**.rs")
                      (map str)
                      sort
                      vec)
        top-mods (set (for [f rs-files]
                        (first (str/split (module-name src-root f) #"::"))))
        mod-info (into {}
                       (for [f rs-files
                             :let [text (slurp f)
                                   loc (count (str/split-lines text))
                                   m (module-name src-root f)
                                   top (first (str/split m #"::"))
                                   raw-deps (extract-use-paths text)
                                   deps (vec (sort (disj (set (filter top-mods raw-deps)) top)))
                                   xdeps (disj (extract-cross-crate text)
                                               (str/replace crate-name #"-" "_"))
                                   hazards (detect-hazards text)]]
                         [m {:file f :top top :loc loc :deps deps :xdeps xdeps :hazards hazards}]))
        top-info (reduce-kv
                  (fn [acc _ {:keys [top loc deps xdeps hazards]}]
                    (-> acc
                        (update-in [top :loc] (fnil + 0) loc)
                        (update-in [top :files] (fnil inc 0))
                        (update-in [top :deps] (fnil into #{}) deps)
                        (update-in [top :xdeps] (fnil into #{}) xdeps)
                        (update-in [top :hazards] (fnil into #{}) hazards)))
                  {}
                  mod-info)
        {:keys [order cycle]} (topo-sort top-info)
        total-loc (reduce + 0 (map :loc (vals top-info)))
        cross-deps (vec (sort (reduce into #{} (map :xdeps (vals top-info)))))]
    {:crate crate-name
     :src-root src-root
     :files (count rs-files)
     :modules (count top-info)
     :loc total-loc
     :cross-deps cross-deps
     :order order
     :cycle cycle
     :top-info top-info}))

(def results (mapv analyze-crate crates))

(let [tot-mods (reduce + 0 (map :modules results))
      tot-files (reduce + 0 (map :files results))
      tot-loc (reduce + 0 (map :loc results))]
  (println (format "# light-cljs + bbp Rust Dependency Map (%d crates, %d top-level modules, %d .rs files, %d LOC)"
                   (count results) tot-mods tot-files tot-loc))
  (println)
  (println "## Crate Summary")
  (doseq [{:keys [crate modules files loc order cycle cross-deps]} results]
    (println (format "- %-12s %3d mods (%3d files)  %7d LOC  acyclic=%2d  cycle=%2d  bbp-deps=[%s]"
                     crate modules files loc (count order) (count cycle)
                     (if (seq cross-deps) (str/join "," cross-deps) "-"))))
  (doseq [{:keys [crate src-root modules files loc order cycle top-info]} results]
    (println)
    (println (format "## Crate: %s (%s — %d mods, %d files, %d LOC)"
                     crate src-root modules files loc))
    (println (format "### Bottom-Up Topological Order (%d acyclic)" (count order)))
    (doseq [[idx m] (map-indexed vector order)]
      (let [{:keys [loc files deps hazards]} (get top-info m)
            dep-str (if (seq deps) (str/join "," (sort deps)) "-")
            haz-str (if (seq hazards) (str/join "," (sort hazards)) "-")]
        (println (format "%3d. %-28s %6d LOC (%2d file%s)  deps=[%s]  hazards=[%s]"
                         (inc idx) m loc files (if (= files 1) " " "s") dep-str haz-str))))
    (when (seq cycle)
      (println (format "### Cycle / SCC Remaining (%d modules)" (count cycle)))
      (let [cycle-set (set cycle)]
        (doseq [m (sort-by #(- (get-in top-info [% :loc])) cycle)]
          (let [{:keys [loc files deps hazards]} (get top-info m)
                cyc-deps (sort (filter cycle-set deps))
                dep-str (if (seq cyc-deps) (str/join "," cyc-deps) "-")
                haz-str (if (seq hazards) (str/join "," (sort hazards)) "-")]
            (println (format "     %-28s %6d LOC (%2d file%s)  cycle-deps=[%s]  hazards=[%s]"
                             m loc files (if (= files 1) " " "s") dep-str haz-str))))))))
