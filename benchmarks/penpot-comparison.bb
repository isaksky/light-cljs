#!/usr/bin/env bb
;; On macOS, run the Penpot comparison in private copies of the two projects.
;; LIGHT_CLJS_BINARY=/absolute/path/to/light-cljs bb benchmarks/penpot-comparison.bb NEW-OUT [ROUNDS]
(ns benchmarks.penpot-comparison
  (:require [babashka.fs :as fs] [babashka.process :as p]
            [cheshire.core :as json] [clojure.edn :as edn] [clojure.string :as str]))

(def repo (fs/parent (fs/parent (fs/canonicalize *file*))))
(load-file (str (fs/path repo "benchmarks/compare-bbp-apps.bb")))
(require '[benchmarks.compare-bbp-apps :as apps])

(def binary (fs/absolutize (or (System/getenv "LIGHT_CLJS_BINARY") (fs/path repo "target/light-cljs"))))
(def leaf "frontend/src/app/main/ui/workspace/palette.cljs")

(defn stage! [port upstream]
  (doseq [dir ["common" "frontend"]]
    (p/shell "cp" "-cR" (str (fs/path repo "research/penpot" dir)) (str upstream)))
  (let [frontend (fs/path upstream "frontend")]
    (doseq [d [".cpcache" ".shadow-cljs" "target" "resources/public/js"]]
      (fs/delete-tree (fs/path frontend d)))
    (p/shell {:dir (str frontend)} "clojure" "-P" "-M:dev:shadow-cljs"))
  (println "Replaced by port shims" (apps/stage-penpot! port)))

;; Parse every emitted module. Measure each file independently, outside the timer.
(def measure-js
  "const fs = require('node:fs'), path = require('node:path'), vm = require('node:vm');
   const {gzipSync} = require('node:zlib'), {createHash} = require('node:crypto');
   const root = process.argv[1], single = fs.statSync(root).isFile();
   const files = single ? ['app.js'] : fs.readdirSync(root, {recursive:true}).filter(f => f.endsWith('.js')).sort();
   const hash = createHash('sha256');
   let bytes = 0, gzip = 0;
   for (const f of files) {
     const b = fs.readFileSync(single ? root : path.join(root, f));
     new vm.SourceTextModule(b.toString('utf8'), {identifier:f});
     bytes += b.length;
     gzip += gzipSync(b, {level:9}).length;
     if (!single) hash.update(f + '\\0' + b.length + '\\0');
     hash.update(b);
   }
   if (!bytes) throw Error('Empty JavaScript output');
   console.log(JSON.stringify({files:files.length, bytes, gzip, sha256:hash.digest('hex')}));")

(defn measure! [out port upstream round tool mode scenario cache]
  (let [light? (= tool :light-cljs)
        fe (fs/path upstream "frontend")
        job (if light?
              (case mode :release "main-advanced" :dev "main-none" :render "render")
              (str "shadow-" (if (= mode :dev) "compile" "release") (when (not= scenario :cold) "-warm")))
        run (fs/path out (str/join "-" [round (name tool) (name mode) (name scenario)]))
        js (if light? (fs/path run (str job ".js")) (fs/path fe "resources/public/js"))
        _ (when (and (not light?) (= scenario :cold)) (fs/delete-tree js))
        opts (str "--stats" (when (and light? (not= scenario :cold)) (str " --cache-dir " cache)))
        env {"PENPOT_FRONTEND" (str fe) "PENPOT_PORT" (str port)
             "CACHE" ".shadow-cljs" "PENPOT_BUILD_OPTIMIZATIONS" "advanced"
             "LIGHT_CLJS_BINARY" (str binary) "LIGHT_CLJS_EXTRA_ARGS" opts}
        load (second (re-find #"load averages?: (.*)$" (str/trim (:out (p/sh "uptime")))))
        _ (println round tool mode scenario load)
        _ (flush)
        _ (p/shell {:dir (str repo) :extra-env env :out :discard} "bb" "benchmarks/penpot.bb" (str run) job)
        info (edn/read-string (slurp (fs/file run "results.edn")))
        sizes (json/parse-string (:out (p/shell {:out :string} "node" "--no-warnings"
                                               "--experimental-vm-modules" "-e" measure-js (str js))) true)
        counters (if light?
                   (into {} (for [[k v] (select-keys (:stats info)
                                        [:namespaces :macro-calls :cache.hits :cache.misses :cache.bypasses
                                         :cache.output.reused :cache.output.stored])]
                              [k (long v)]))
                   (select-keys info [:shadow-summary]))
        row (merge {:round round :tool tool :mode mode :case scenario
                    :load (when load (mapv parse-double (str/split (str/trim load) #" +")))}
                   (select-keys info [:wall-seconds :user-seconds :system-seconds :peak-rss-bytes])
                   counters sizes)]
    (when-not (and (zero? (:exit info)) (:wall-seconds row) (:peak-rss-bytes row)
                   (if light?
                     (and (:namespaces row) (= (:output-bytes info) (:bytes row))
                          (or (not= scenario :cold) (some #{"--no-cache"} (:command info))))
                     (:shadow-summary row)))
      (throw (ex-info "Incomplete measurements" row)))
    (spit (fs/file out "samples.edn") (str (pr-str row) "\n") :append true)
    (println (:wall-seconds row) "s," (:peak-rss-bytes row) "bytes peak RSS")
    (flush)
    row))

(defn compare-builds! [out port upstream round tool mode]
  (let [light? (= tool :light-cljs)
        cache (fs/path port "cache")
        source (fs/file (if light? port upstream) leaf)
        original (slurp source)
        run #(measure! out port upstream round tool mode % cache)]
    (run :cold)
    (when-not (= mode :render)
      (let [primed (when light? (run :populate))
            warm (run :warm)
            edit (try
                   (spit source (str original "\n;; light-cljs-328 benchmark edit, round " round "\n"))
                   (run :leaf)
                   (finally (spit source original)))]
        (when light?
          (when-not (and (= (:sha256 primed) (:sha256 warm) (:sha256 edit))
                         (= 1 (:cache.output.reused warm)) (pos? (:cache.misses edit 0)))
            (throw (ex-info "Check cached output and invalidation" {:mode mode :round round})))
          (fs/delete-tree cache))))))

(defn main [[dir n]]
  (let [rounds (parse-long (or n "3"))]
    (when-not (and dir rounds (pos? rounds) (not (fs/exists? dir)))
      (throw (ex-info "Expected a new output directory and a positive round count" {:dir dir :rounds n})))
    (when-not (and (fs/regular-file? binary) (fs/executable? binary))
      (throw (ex-info "Set LIGHT_CLJS_BINARY to the compiler executable" {:path (str binary)})))
    (doseq [root [apps/penpot (fs/path repo "research/penpot")]]
      (when-not (fs/regular-file? (fs/path root leaf))
        (throw (ex-info "Missing Penpot source tree" {:root (str root) :file leaf}))))
    (let [out (fs/create-dirs (fs/absolutize dir))]
      (fs/with-temp-dir [tmp {:prefix "penpot-bench-"}]
        (let [port (fs/create-dir (fs/path tmp "port"))
              upstream (fs/create-dir (fs/path tmp "penpot"))]
          (stage! port upstream)
          (doseq [r (range 1 (inc rounds))]
            (doseq [tool (if (odd? r) [:light-cljs :shadow-cljs] [:shadow-cljs :light-cljs])
                    mode (if (odd? r) [:release :dev] [:dev :release])]
              (compare-builds! out port upstream r tool mode))
            (compare-builds! out port upstream r :light-cljs :render)))))))

(when (= (fs/absolutize *file*) (some-> (System/getProperty "babashka.file") fs/absolutize))
  (main *command-line-args*))
