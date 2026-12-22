;; Shared command line for the two compiler macro workloads. Use the
;; compiler executables themselves, including the cost of starting BBP.
(ns bbp.macro-bench
  (:require [babashka.fs :as fs] [babashka.process :as p]
            [clojure.edn :as edn] [clojure.string :as str]))

(def repository (fs/canonicalize (fs/path (fs/parent *file*) "../../..")))
(load-file (str (fs/path repository "benchmarks/compare-compilers.bb")))
(require '[benchmarks.compare-compilers :as pair])

(defn build [engine dest]
  (let [target (fs/absolutize (or (System/getenv "CARGO_TARGET_DIR") (fs/path repository "target")))
        suffix (if (fs/windows?) ".exe" "")
        bin (str "light-cljs" suffix)
        copy (fs/path dest (str (name engine) suffix))]
    (p/shell {:dir (str repository) :extra-env {"CARGO_TARGET_DIR" (str target)}}
             "cargo" "build" "--locked" "--release" "--no-default-features"
             "--features" (str (name engine) "-macros") "--bin" "light-cljs")
    (fs/copy (fs/path target "release" bin) copy {:replace-existing true})
    (str copy)))

(defn cli [args suite cases fixture! expected-output]
  (let [[mode v8 bbp output workers rounds focus & more] args
        mode (or mode "--check")
        dest (fs/absolutize (or output (fs/path repository "target" suite)))
        selected (if focus (filterv #(= focus (name (:id %))) cases) cases)]
    (when-not (and (#{"--check" "--measure" "--instrument"} mode)
                   (or (and v8 bbp) (nil? v8)) (not more) (seq selected))
      (throw (ex-info "Usage: bb SCRIPT [--check|--measure|--instrument] [V8-BIN BBP-BIN [OUTPUT-DIR [JOBS [PAIRS [CASE]]]]]" {})))
    (fs/create-dirs dest)
    (let [bins (if v8 (update-vals {:v8 v8 :bbp bbp} #(str (fs/absolutize %)))
                   (into {} (for [engine [:v8 :bbp]] [engine (build engine dest)])))]
      (doseq [item selected]
        (fs/with-temp-dir [tmp {:prefix "light-cljs-workload-"}]
          (let [{:keys [directory] :as fixture} (fixture! tmp item)
                id (name (:id item))
                expected (expected-output item)]
            (println "Macro fixture" id)
            (pair/compare!
              {:bins bins :project directory
               :output (fs/path dest (str id ".edn"))
               :jobs (mapv parse-long (str/split (or workers "1,2,4,8") #","))
               :rounds (parse-long (or rounds (if (= mode "--measure") "6" "1")))
               :stats-dir (when (= mode "--instrument") (fs/path dest id))
               :flags ["compile" "--esm" "--entry" "main" "--source-paths" "."
                       "--macro-memory-limit" "4000000000" "--no-cache"]
               :metadata {:fixture (dissoc fixture :directory)}
               :verify (fn [out engine]
                         (pair/expect (edn/read-string (pair/run directory "node" (str out)))
                                      expected [id engine]))})))))))

(defn describe [item dir]
  (let [sources (sort (fs/glob dir "*.cljs"))]
    (assoc item :directory (str dir)
           :source-hashes (into (sorted-map) (for [f sources] [(str (fs/file-name f)) (pair/sha256 f)]))
           :source-bytes (reduce + (map fs/size sources)))))
