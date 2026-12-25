#!/usr/bin/env bb
;; Stage 6W-2 Rust-vs-Blood incremental watch oracle & benchmark:
;;   1. Single-ns edit: untouched demo.app.js mtime & bytes unchanged, SSE delta has demo.util (+ demo.always) only
;;   2. Macro-ns edit: demo.use-mac recompiled automatically
;;   3. ^:dev/once & ^:dev/always flags and reload filtering
;;   4. --reload-dependents: editing demo.util reloads demo.app too
;;   5. Deleted var unbind + compile-error rollback & recovery
;;   6. Benchmark: 10x incremental single-file edit in a 15-ns project (Blood vs Rust)
;;
;; Run from repo root: bb experiments/blood-cljs/scripts/stage6_dev2_oracle.bb

(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[cheshire.core :as json]
         '[clojure.string :as str])
(import '[java.io BufferedReader InputStreamReader]
        '[java.net Socket ServerSocket])

(def repo-root (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-bin (str (fs/path repo-root "experiments" "blood-cljs" "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "light-cljs")))

(defn free-port []
  (with-open [ss (ServerSocket. 0)]
    (.getLocalPort ss)))

(defn open-sse [port]
  (let [sock (Socket. "127.0.0.1" (int port))
        _ (.setSoTimeout sock 15000)
        os (.getOutputStream sock)
        req (str "GET /events HTTP/1.1\r\nHost: 127.0.0.1:" port "\r\nConnection: close\r\n\r\n")]
    (.write os (.getBytes req "UTF-8"))
    (.flush os)
    (let [br (BufferedReader. (InputStreamReader. (.getInputStream sock) "UTF-8"))]
      ;; Skip HTTP headers
      (loop []
        (let [ln (.readLine br)]
          (when (and ln (not (str/blank? ln)))
            (recur))))
      {:sock sock :br br})))

(defn read-sse-json [br]
  (loop [data nil]
    (let [ln (.readLine ^BufferedReader br)]
      (cond
        (nil? ln) nil
        (str/blank? ln) (if data (json/parse-string data true) (recur nil))
        (str/starts-with? ln "data:") (recur (str/trim (subs ln 5)))
        :else (recur data)))))

(defn wait-port [port]
  (loop [i 0]
    (let [ok (try (with-open [_ (Socket. "127.0.0.1" (int port))] true)
                  (catch Exception _ false))]
      (when-not ok
        (when (> i 200) (throw (ex-info "watch server did not bind" {:port port})))
        (Thread/sleep 25)
        (recur (inc i))))))

(defn atomic-spit [path content]
  (let [tmp (str path ".tmp-" (System/nanoTime))]
    (spit tmp content)
    (fs/move tmp path {:replace-existing true})))

(defn write-project [dir]
  (fs/create-dirs (fs/path dir "src" "demo"))
  (spit (str (fs/path dir "src" "demo" "util.cljs")) "(ns demo.util)\n(def v \"v1\")\n(def gone 7)\n")
  (spit (str (fs/path dir "src" "demo" "once.cljs")) "(ns ^:dev/once demo.once)\n(def o \"o1\")\n")
  (spit (str (fs/path dir "src" "demo" "always.cljs")) "(ns ^:dev/always demo.always)\n(def a \"a1\")\n")
  (spit (str (fs/path dir "src" "demo" "mac.cljs")) "(ns demo.mac)\n(defmacro tag [] \"m1\")\n")
  (spit (str (fs/path dir "src" "demo" "use_mac.cljs")) "(ns demo.use-mac (:require [demo.mac :refer [tag]]))\n(def m (tag))\n")
  (spit (str (fs/path dir "src" "demo" "app.cljs"))
        "(ns demo.app (:require [demo.util] [demo.once] [demo.use-mac]))\n(def msg demo.util/v)\n")
  (spit (str (fs/path dir "src" "demo" "entry.cljs"))
        "(ns demo.entry (:require [demo.app] [demo.always]))\n(def root-msg demo.app/msg)\n"))

(defn start-watch [bin dir port entry extra]
  (let [out (str (fs/path dir "out"))
        cmd (vec (concat [bin "watch" "--entry" entry "--source-paths" (str (fs/path dir "src"))
                          "--out-dir" out "--serve" (str port) "--no-nrepl" "--poll-ms" "30"] extra))]
    (p/process cmd {:out :string :err :string})))

(defn drain-until-ops [br ops]
  (loop [i 0]
    (when (> i 20) (throw (ex-info "timed out waiting for SSE op" {:ops ops})))
    (let [ev (read-sse-json br)]
      (when-not ev (throw (ex-info "SSE closed waiting for op" {:ops ops})))
      (if (contains? ops (:op ev)) ev (recur (inc i))))))

(defn drain-until-op [br op]
  (drain-until-ops br #{op}))

(defn unit-names [ev]
  (set (map :namespace (:units ev))))

(defn run-suite [label bin deps?]
  (let [tmp (str (fs/create-temp-dir {:prefix (str "s6d2-" label "-")}))
        _ (write-project tmp)
        port (free-port)
        proc (start-watch bin tmp port "demo.entry" (if deps? ["--reload-dependents"] []))]
    (try
      (wait-port port)
      (let [{:keys [sock br]} (open-sse port)]
        (try
          (let [hello (drain-until-op br "hello")
                replay (drain-until-op br "load")
                app-js (str (fs/path tmp "out" "demo.app.js"))
                app-mtime-0 (fs/last-modified-time app-js)
                app-bytes-0 (slurp app-js)]
            (when (not= "hello" (:op hello)) (throw (ex-info "missing hello" {:ev hello})))
            (let [once-set (set (:once replay))
                  always-set (set (:always replay))]
              (when-not (contains? once-set "demo.once")
                (throw (ex-info "missing demo.once in :once" {:label label :replay replay})))
              (when-not (contains? always-set "demo.always")
                (throw (ex-info "missing demo.always in :always" {:label label :replay replay}))))

            ;; 1. Single-ns edit (delete `gone`, update `v` -> "v2")
            (Thread/sleep 60)
            (atomic-spit (str (fs/path tmp "src" "demo" "util.cljs")) "(ns demo.util)\n(def v \"v2\")\n")
            (let [ev1 (drain-until-op br "load")
                  ns1 (unit-names ev1)
                  util-js (slurp (str (fs/path tmp "out" "demo.util.js")))]
              (when-not (contains? ns1 "demo.util")
                (throw (ex-info "ev1 missing demo.util" {:label label :ns ns1})))
              (when-not (contains? ns1 "demo.always")
                (throw (ex-info "ev1 missing demo.always" {:label label :ns ns1})))
              (when (and (not deps?) (contains? ns1 "demo.app"))
                (throw (ex-info "ev1 unexpectedly reloaded demo.app" {:label label :ns ns1})))
              (when (and deps? (not (contains? ns1 "demo.app")))
                (throw (ex-info "ev1 with --reload-dependents missing demo.app" {:label label :ns ns1})))
              (when-not (str/includes? util-js "demo.util/gone")
                (throw (ex-info "ev1 missing unbind delete for demo.util/gone" {:label label})))
              (when-not (= app-mtime-0 (fs/last-modified-time app-js))
                (throw (ex-info "untouched demo.app.js mtime changed!" {:label label})))
              (when-not (= app-bytes-0 (slurp app-js))
                (throw (ex-info "untouched demo.app.js bytes changed!" {:label label})))

              ;; 2. Macro edit -> demo.use-mac recompiled
              (atomic-spit (str (fs/path tmp "src" "demo" "mac.cljs")) "(ns demo.mac)\n(defmacro tag [] \"m2\")\n")
              (let [ev2 (drain-until-op br "load")
                    ns2 (unit-names ev2)
                    um-js (slurp (str (fs/path tmp "out" "demo.use-mac.js")))]
                (when-not (and (contains? ns2 "demo.mac") (contains? ns2 "demo.use-mac"))
                  (throw (ex-info "macro edit did not recompile consumer" {:label label :ns ns2})))
                (when-not (str/includes? um-js "m2")
                  (throw (ex-info "consumer JS missing m2" {:label label})))

                ;; 3. ^:dev/once edit -> writes disk, NOT pushed in SSE load
                (atomic-spit (str (fs/path tmp "src" "demo" "once.cljs")) "(ns ^:dev/once demo.once)\n(def o \"o2\")\n")
                (let [ev3 (drain-until-op br "load")
                      ns3 (unit-names ev3)]
                  (when (contains? ns3 "demo.once")
                    (throw (ex-info "^:dev/once was pushed again over SSE!" {:label label :ns ns3})))
                  (when-not (str/includes? (slurp (str (fs/path tmp "out" "demo.once.js"))) "o2")
                    (throw (ex-info "^:dev/once not written to disk" {:label label})))

                  ;; 4. Compile error rollback & recovery
                  (let [prev-util (slurp (str (fs/path tmp "out" "demo.util.js")))]
                    (atomic-spit (str (fs/path tmp "src" "demo" "util.cljs")) "(ns demo.util)\n(def v (\n")
                    (let [diag (drain-until-ops br #{"diagnostic" "error"})]
                      (when-not (= prev-util (slurp (str (fs/path tmp "out" "demo.util.js"))))
                        (throw (ex-info "compile error overwrote demo.util.js" {:label label :diag diag}))))
                    (atomic-spit (str (fs/path tmp "src" "demo" "util.cljs")) "(ns demo.util)\n(def v \"v3\")\n")
                    (let [ev4 (drain-until-op br "load")]
                      (when-not (str/includes? (slurp (str (fs/path tmp "out" "demo.util.js"))) "v3")
                        (throw (ex-info "recovery failed" {:label label :ev ev4})))
                      {:ev1-ns (sort (vec ns1))
                       :ev2-ns (sort (vec ns2))
                       :ev3-ns (sort (vec ns3))
                       :ev4-ns (sort (vec (unit-names ev4)))}))))))
          (finally (.close sock))))
      (finally
        (p/destroy proc)
        (fs/delete-tree tmp)))))

(defn bench-15ns [label bin]
  (let [tmp (str (fs/create-temp-dir {:prefix (str "s6d2-bench-" label "-")}))
        port (free-port)]
    (fs/create-dirs (fs/path tmp "src" "demo"))
    (doseq [i (range 14)]
      (spit (str (fs/path tmp "src" "demo" (str "m" i ".cljs")))
            (str "(ns demo.m" i ")\n(def val" i " " i ")\n(defn fn" i " [x] (+ x val" i "))\n")))
    (spit (str (fs/path tmp "src" "demo" "app.cljs"))
          (str "(ns demo.app (:require " (str/join " " (map #(str "[demo.m" % "]") (range 14))) "))\n"
               "(def total (+ " (str/join " " (map #(str "demo.m" % "/val" %) (range 14))) "))\n"))
    (let [proc (start-watch bin tmp port "demo.app" [])]
      (try
        (wait-port port)
        (let [{:keys [sock br]} (open-sse port)]
          (try
            (drain-until-op br "hello")
            (drain-until-op br "load")
            (let [t0 (System/nanoTime)
                  checksum (atom 0)]
              (doseq [k (range 10)]
                (atomic-spit (str (fs/path tmp "src" "demo" "m0.cljs"))
                      (str "(ns demo.m0)\n(def val0 " (+ 100 k) ")\n(defn fn0 [x] (+ x val0))\n"))
                (let [ev (drain-until-op br "load")]
                  (when (not= #{"demo.m0"} (unit-names ev))
                    (throw (ex-info "bench edit recompiled extra ns" {:label label :ns (unit-names ev)})))
                  (swap! checksum + (count (:units ev)) (+ 100 k))))
              {:ms (/ (- (System/nanoTime) t0) 1e6) :checksum @checksum})
            (finally (.close sock))))
        (finally
          (p/destroy proc)
          (fs/delete-tree tmp))))))

(let [r-base (run-suite "rust" rust-bin false)
      b-base (run-suite "blood" blood-bin false)]
  (when (not= r-base b-base)
    (binding [*out* *err*]
      (println "DIFF stage6_dev2 base:")
      (println "  rust :" (pr-str r-base))
      (println "  blood:" (pr-str b-base)))
    (System/exit 1))
  (println "PASS stage6_dev2 base (single-ns mtime, macro, once, always, unbind, rollback):" (pr-str b-base)))

(let [r-dep (run-suite "rust-dep" rust-bin true)
      b-dep (run-suite "blood-dep" blood-bin true)]
  (when (not= r-dep b-dep)
    (binding [*out* *err*]
      (println "DIFF stage6_dev2 --reload-dependents:")
      (println "  rust :" (pr-str r-dep))
      (println "  blood:" (pr-str b-dep)))
    (System/exit 1))
  (println "PASS stage6_dev2 --reload-dependents (0 diffs):" (pr-str b-dep)))

(let [rb (bench-15ns "rust" rust-bin)
      bb (bench-15ns "blood" blood-bin)]
  (when (not= (:checksum rb) (:checksum bb))
    (binding [*out* *err*]
      (println "DIFF stage6_dev2 bench checksum:" rb bb))
    (System/exit 1))
  (println (format "PASS stage6_dev2 bench 15ns 10x edits: rust=%.1fms blood=%.1fms checksum=%d"
                   (:ms rb) (:ms bb) (:checksum bb))))
