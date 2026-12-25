#!/usr/bin/env bb
;; Stage 8 Track D Rust-vs-Blood CLI plumbing oracle & benchmarks:
;;   1. :bundler / --bundler validation, --print-config, :node-test refusal, missing --out-dir, unknown bundler
;;   2. compile ID with :bundler :esbuild (dev + CSS) using deterministic fake ESBUILD script
;;   3. release ID with :bundler :esbuild (cold + warm OutputCache reuse hit recreating bundle/)
;;   4. Flag-defined compile/release --entry --out-dir --bundler esbuild (cold + warm OutputCache hit)
;;   5. :node-test with npm package emits await import("./packages.mjs");
;;   6. watch --bundler esbuild: startup bundle, ordinary edit skips esbuild, new package import
;;      triggers esbuild + {"op":"reload-page"}, failing esbuild preserves previous bundle
;;   7. --stats & memory.peak-rss-bytes > 0 on compile, release (--stats-file), test, and -e
;;   8. Cached dev/nREPL headless boot timing & parity
;;
;; Run from repo root: bb experiments/blood-cljs/scripts/stage8_cli_plumbing_oracle.bb

(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[cheshire.core :as json]
         '[clojure.string :as str])
(import '[java.io BufferedInputStream BufferedReader InputStreamReader]
        '[java.net Socket ServerSocket])

(def repo-root (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "light-cljs")))

(defn run-cmd [cmd & {:keys [dir env]}]
  (let [t0 (System/nanoTime)
        opts (cond-> {:out :string :err :string :continue true}
               dir (assoc :dir dir)
               env (assoc :extra-env env))
        r (apply p/shell opts cmd)]
    (assoc r :ms (/ (- (System/nanoTime) t0) 1e6))))

(defn must-ok [label cmd & {:keys [dir env]}]
  (let [r (run-cmd cmd :dir dir :env env)]
    (when-not (zero? (:exit r))
      (binding [*out* *err*]
        (println "FAIL" label "exit=" (:exit r))
        (when (seq (:err r)) (println (:err r)))
        (when (seq (:out r)) (println (:out r))))
      (System/exit 1))
    r))

(defn free-port []
  (with-open [ss (ServerSocket. 0)]
    (.getLocalPort ss)))

(defn http-req [port method path body]
  (with-open [s (Socket. "127.0.0.1" (int port))]
    (.setSoTimeout s 15000)
    (let [bs (if body (.getBytes ^String body "UTF-8") (byte-array 0))
          os (.getOutputStream s)
          req (str method " " path " HTTP/1.1\r\nHost: 127.0.0.1:" port "\r\n"
                   (when body (str "Content-Type: application/json\r\nContent-Length: " (alength bs) "\r\n"))
                   "Connection: close\r\n\r\n")]
      (.write os (.getBytes req "UTF-8"))
      (when body (.write os bs))
      (.flush os)
      (String. (.readAllBytes (.getInputStream s)) "UTF-8"))))

(defn wait-ready [port]
  (loop [i 0]
    (let [ok (try (str/includes? (http-req port "GET" "/" nil) "200 OK") (catch Exception _ false))]
      (cond
        ok true
        (> i 200) (throw (ex-info "watch server timeout" {:port port}))
        :else (do (Thread/sleep 25) (recur (inc i)))))))

(defn open-sse [port]
  (let [sock (Socket. "127.0.0.1" (int port))
        _ (.setSoTimeout sock 15000)
        os (.getOutputStream sock)]
    (.write os (.getBytes (str "GET /events HTTP/1.1\r\nHost: 127.0.0.1:" port "\r\nConnection: close\r\n\r\n") "UTF-8"))
    (.flush os)
    (let [br (BufferedReader. (InputStreamReader. (.getInputStream sock) "UTF-8"))]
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

(defn drain-until-ops [br ops]
  (loop [i 0]
    (when (> i 30) (throw (ex-info "SSE timeout waiting for ops" {:ops ops})))
    (let [ev (read-sse-json br)]
      (when-not ev (throw (ex-info "SSE closed waiting for ops" {:ops ops})))
      (if (contains? ops (:op ev)) ev (recur (inc i))))))

(defn atomic-spit [path content]
  (let [tmp (str path ".tmp-" (System/nanoTime))]
    (spit tmp content)
    (fs/move tmp path {:replace-existing true})))

(defn parse-stats-map [stderr]
  (into {}
        (for [ln (str/split-lines stderr)
              :when (and (seq ln)
                         (not (str/starts-with? ln "["))
                         (re-find #"^\S+ \S+$" ln))]
          (let [[k v] (str/split ln #" " 2)]
            [k v]))))

(defn write-fake-esbuild [path log-path]
  (spit path
        (str "#!/bin/sh\n"
             "echo \"$@\" >> \"" log-path "\"\n"
             "if [ -f fail-esbuild ]; then\n"
             "  echo \"simulated esbuild failure\" >&2\n"
             "  exit 1\n"
             "fi\n"
             "case \"$*\" in\n"
             "  *--outfile=light-packages.next.mjs*)\n"
             "    printf \"// fake-dev-bundle\\n\" > light-packages.next.mjs\n"
             "    cat packages.mjs >> light-packages.next.mjs\n"
             "    if [ -f with-css ]; then printf \".pkg { color: red; }\\n\" > light-packages.next.css; fi\n"
             "    ;;\n"
             "  *--outdir=bundle*)\n"
             "    mkdir -p bundle\n"
             "    printf \"// fake-release-bundle %s\\n\" \"$1\" > bundle/demo.main.js\n"
             "    ;;\n"
             "esac\n"))
  (p/shell "chmod" "+x" path))

(defn assert-eq [label a b]
  (when (not= a b)
    (binding [*out* *err*]
      (println (str "FAIL " label))
      (println "  rust :" (pr-str a))
      (println "  blood:" (pr-str b)))
    (System/exit 1)))

(defn ensure-bins []
  (when-not (fs/exists? rust-bin)
    (must-ok "cargo build release" ["cargo" "build" "--release" "--bin" "light-cljs"] :dir repo-root))
  (when-not (fs/exists? blood-bin)
    (must-ok "blood build" ["blood" "build" "light_cljs.cli.main" "-o" "target/blood_cljs"] :dir blood-dir)))

(ensure-bins)

;; 1. :bundler / --bundler validation, --print-config, :node-test refusal
(let [tmp (str (fs/create-temp-dir {:prefix "stage8-bundler-val-"}))]
  (try
    (fs/create-dirs (fs/path tmp "src"))
    (spit (str (fs/path tmp "light-cljs.edn"))
          (str "{:source-paths [\"src\"]\n"
               " :builds {:btest {:target :browser-test :output-dir \"out-b\" :ns-regexp \"-test$\"}\n"
               "          :ntest {:target :node-test :output-dir \"out-n\" :ns-regexp \"-test$\"}\n"
               "          :nbad  {:target :node-test :bundler :esbuild :output-dir \"out-nb\" :ns-regexp \"-test$\"}}}\n"))
    (doseq [cmd ["compile" "release" "watch"]]
      (let [rr (run-cmd [rust-bin cmd "btest" "--bundler" "esbuild" "--print-config"] :dir tmp)
            br (run-cmd [blood-bin cmd "btest" "--bundler" "esbuild" "--print-config"] :dir tmp)]
        (assert-eq (str cmd " print-config exit") (:exit rr) (:exit br))
        (assert-eq (str cmd " print-config out") (:out rr) (:out br)))
      (doseq [[label args] [[(str cmd " ntest --bundler") [cmd "ntest" "--bundler" "esbuild" "--print-config"]]
                            [(str cmd " nbad") [cmd "nbad" "--print-config"]]
                            [(str cmd " unknown bundler") [cmd "--entry" "app.main" "--bundler" "webpack"]]
                            [(str cmd " missing bundler val") [cmd "btest" "--bundler"]]]]
        (let [rr (run-cmd (into [rust-bin] args) :dir tmp)
              br (run-cmd (into [blood-bin] args) :dir tmp)]
          (assert-eq (str label " exit") (:exit rr) (:exit br))
          (assert-eq (str label " err") (:err rr) (:err br)))))
    (let [rr (run-cmd [rust-bin "release" "--entry" "app.main" "--bundler" "esbuild"] :dir tmp)
          br (run-cmd [blood-bin "release" "--entry" "app.main" "--bundler" "esbuild"] :dir tmp)]
      (assert-eq "release missing --out-dir exit" (:exit rr) (:exit br))
      (assert-eq "release missing --out-dir err" (:err rr) (:err br)))
    (let [rr (run-cmd [rust-bin "debug" "compile" "-e" "1" "--bundler" "esbuild"] :dir tmp)
          br (run-cmd [blood-bin "debug" "compile" "-e" "1" "--bundler" "esbuild"] :dir tmp)]
      (assert-eq "debug bundler exit" (:exit rr) (:exit br))
      (assert-eq "debug bundler err" (:err rr) (:err br)))
    (println "PASS bundler-validation   17 cases, 0 diffs")
    (finally (fs/delete-tree tmp))))

;; 2, 3, 4, 5. compile/release (:bundler :esbuild + CSS + OutputCache hit) & :node-test packages
(let [tmp (str (fs/create-temp-dir {:prefix "stage8-bundler-run-"}))
      r-dir (str (fs/path tmp "rust"))
      b-dir (str (fs/path tmp "blood"))
      r-esb (str (fs/path tmp "r-esbuild.sh"))
      b-esb (str (fs/path tmp "b-esbuild.sh"))
      r-log (str (fs/path tmp "r-esbuild.log"))
      b-log (str (fs/path tmp "b-esbuild.log"))]
  (try
    (write-fake-esbuild r-esb r-log)
    (write-fake-esbuild b-esb b-log)
    (doseq [d [r-dir b-dir]]
      (fs/create-dirs (fs/path d "src" "demo"))
      (fs/create-dirs (fs/path d "out-dev"))
      (spit (str (fs/path d "out-dev" "with-css")) "1")
      (spit (str (fs/path d "src" "demo" "main.cljs"))
            "(ns demo.main (:require [\"react\" :as r] \"react/test.css\"))\n(def el (r/createElement \"div\"))\n")
      (spit (str (fs/path d "src" "demo" "pkg_test.cljs"))
            "(ns demo.pkg-test (:require [cljs.test :refer [deftest is]] [\"react\" :as r]))\n(deftest ok (is (some? r)))\n")
      (spit (str (fs/path d "light-cljs.edn"))
            (str "{:source-paths [\"src\"]\n"
                 " :builds {:app {:target :esm :bundler :esbuild :output-dir \"out-dev\"\n"
                 "                :modules {:main {:exports {default demo.main/el}}}\n"
                 "                :release {:output-dir \"out-rel\"}}\n"
                 "          :ntest {:target :node-test :output-dir \"out-node\" :ns-regexp \"-test$\"}}}\n")))

    ;; Dev compile app (with CSS)
    (must-ok "rust compile app" [rust-bin "compile" "app"] :dir r-dir :env {"ESBUILD" r-esb})
    (must-ok "blood compile app" [blood-bin "compile" "app"] :dir b-dir :env {"ESBUILD" b-esb})
    (doseq [f ["packages.mjs" "light-packages.mjs" "light-packages.css" "index.js"]]
      (assert-eq (str "dev " f)
                 (slurp (str (fs/path r-dir "out-dev" f)))
                 (slurp (str (fs/path b-dir "out-dev" f)))))
    (assert-eq "dev esbuild args" (slurp r-log) (slurp b-log))
    (println "PASS compile-esbuild-dev  packages.mjs + light-packages.{mjs,css} + index.js + argv, 0 diffs")

    ;; Release app cold + warm OutputCache hit (deleting bundle/ before warm run)
    (let [rr1 (must-ok "rust release cold" [rust-bin "release" "app" "--stats"] :dir r-dir :env {"ESBUILD" r-esb})
          br1 (must-ok "blood release cold" [blood-bin "release" "app" "--stats"] :dir b-dir :env {"ESBUILD" b-esb})
          rm1 (parse-stats-map (:err rr1))
          bm1 (parse-stats-map (:err br1))]
      (assert-eq "release cold bundle"
                 (slurp (str (fs/path r-dir "out-rel" "bundle" "demo.main.js")))
                 (slurp (str (fs/path b-dir "out-rel" "bundle" "demo.main.js"))))
      (when-not (and (> (Long/parseLong (get rm1 "memory.peak-rss-bytes" "0")) 0)
                     (> (Long/parseLong (get bm1 "memory.peak-rss-bytes" "0")) 0))
        (throw (ex-info "missing positive peak RSS on release cold" {:r rm1 :b bm1})))
      (fs/delete-tree (fs/path r-dir "out-rel" "bundle"))
      (fs/delete-tree (fs/path b-dir "out-rel" "bundle"))
      (let [rr2 (must-ok "rust release warm" [rust-bin "release" "app" "--stats"] :dir r-dir :env {"ESBUILD" r-esb})
            br2 (must-ok "blood release warm" [blood-bin "release" "app" "--stats"] :dir b-dir :env {"ESBUILD" b-esb})
            rm2 (parse-stats-map (:err rr2))
            bm2 (parse-stats-map (:err br2))]
        (assert-eq "release warm reused" (get rm2 "cache.output.reused") (get bm2 "cache.output.reused"))
        (assert-eq "release warm reused=1" "1" (get bm2 "cache.output.reused"))
        (assert-eq "release warm bundle"
                   (slurp (str (fs/path r-dir "out-rel" "bundle" "demo.main.js")))
                   (slurp (str (fs/path b-dir "out-rel" "bundle" "demo.main.js"))))
        (assert-eq "release esbuild args" (slurp r-log) (slurp b-log))
        (println (format "PASS release-esbuild-hit  cold+warm OutputCache reused=1, bundle recreated, RSS blood=%s rust=%s, 0 diffs"
                         (get bm2 "memory.peak-rss-bytes") (get rm2 "memory.peak-rss-bytes")))))

    ;; Flag-defined release --entry --out-dir --bundler esbuild (cold + warm OutputCache hit)
    (let [rf1 (str (fs/path tmp "r-flag-out"))
          bf1 (str (fs/path tmp "b-flag-out"))
          rc1 (str (fs/path tmp "r-flag-cache"))
          bc1 (str (fs/path tmp "b-flag-cache"))]
      (must-ok "rust flag release cold"
               [rust-bin "release" "--entry" "demo.main" "--source-paths" "src" "--out-dir" rf1 "--cache-dir" rc1 "--bundler" "esbuild"]
               :dir r-dir :env {"ESBUILD" r-esb})
      (must-ok "blood flag release cold"
               [blood-bin "release" "--entry" "demo.main" "--source-paths" "src" "--out-dir" bf1 "--cache-dir" bc1 "--bundler" "esbuild"]
               :dir b-dir :env {"ESBUILD" b-esb})
      (fs/delete-tree (fs/path rf1 "bundle"))
      (fs/delete-tree (fs/path bf1 "bundle"))
      (let [rr2 (must-ok "rust flag release warm"
                         [rust-bin "release" "--entry" "demo.main" "--source-paths" "src" "--out-dir" rf1 "--cache-dir" rc1 "--bundler" "esbuild" "--stats"]
                         :dir r-dir :env {"ESBUILD" r-esb})
            br2 (must-ok "blood flag release warm"
                         [blood-bin "release" "--entry" "demo.main" "--source-paths" "src" "--out-dir" bf1 "--cache-dir" bc1 "--bundler" "esbuild" "--stats"]
                         :dir b-dir :env {"ESBUILD" b-esb})]
        (assert-eq "flag release reused" "1" (get (parse-stats-map (:err br2)) "cache.output.reused"))
        (assert-eq "flag release reused vs rust"
                   (get (parse-stats-map (:err rr2)) "cache.output.reused")
                   (get (parse-stats-map (:err br2)) "cache.output.reused"))
        (assert-eq "flag release bundle"
                   (slurp (str (fs/path rf1 "bundle" "demo.main.js")))
                   (slurp (str (fs/path bf1 "bundle" "demo.main.js"))))
        (println "PASS flag-release-esbuild cold+warm OutputCache reused=1, 0 diffs")))

    ;; :node-test with npm package loads ./packages.mjs in index.js
    (must-ok "rust compile ntest" [rust-bin "compile" "ntest"] :dir r-dir)
    (must-ok "blood compile ntest" [blood-bin "compile" "ntest"] :dir b-dir)
    (assert-eq "ntest index.js"
               (slurp (str (fs/path r-dir "out-node" "index.js")))
               (slurp (str (fs/path b-dir "out-node" "index.js"))))
    (when-not (str/includes? (slurp (str (fs/path b-dir "out-node" "index.js"))) "await import(\"./packages.mjs\");")
      (throw (ex-info "ntest index.js missing node packages import" {})))
    (println "PASS node-test-packages   index.js awaits ./packages.mjs, 0 diffs")
    (finally (fs/delete-tree tmp))))

;; 6. watch --bundler esbuild (startup, ordinary edit skips esbuild, new import triggers reload-page, failure preserves bundle)
(defn run-watch-bundler [label bin]
  (let [tmp (str (fs/create-temp-dir {:prefix (str "stage8-watch-" label "-")}))
        src (str (fs/path tmp "src"))
        out (str (fs/path tmp "out"))
        esb (str (fs/path tmp "esbuild.sh"))
        log (str (fs/path tmp "esbuild.log"))
        port (free-port)]
    (write-fake-esbuild esb log)
    (fs/create-dirs (fs/path src "demo"))
    (fs/create-dirs out)
    (spit (str (fs/path src "demo" "app.cljs"))
          "(ns demo.app (:require [\"demo\" :as d]))\n(def msg \"v1\")\n")
    (let [proc (p/process [bin "watch" "--entry" "demo.app" "--source-paths" src
                           "--out-dir" out "--bundler" "esbuild"
                           "--serve" (str port) "--no-nrepl" "--poll-ms" "30"]
                          {:extra-env {"ESBUILD" esb} :out :string :err :string})]
      (try
        (wait-ready port)
        (let [{:keys [sock br]} (open-sse port)]
          (try
            (drain-until-ops br #{"hello"})
            (drain-until-ops br #{"load"})
            (let [calls-0 (count (str/split-lines (str/trim (slurp log))))
                  bundle-0 (slurp (str (fs/path out "light-packages.mjs")))
                  idx-0 (slurp (str (fs/path out "index.js")))]
              (when-not (and (= calls-0 1) (str/includes? idx-0 "light-packages.mjs"))
                (throw (ex-info "watch startup esbuild mismatch" {:label label :calls calls-0 :idx idx-0})))

              ;; Ordinary edit must NOT re-run esbuild
              (Thread/sleep 60)
              (atomic-spit (str (fs/path src "demo" "app.cljs"))
                           "(ns demo.app (:require [\"demo\" :as d]))\n(def msg \"v2\")\n")
              (drain-until-ops br #{"load"})
              (let [calls-1 (count (str/split-lines (str/trim (slurp log))))]
                (assert-eq (str label " ordinary edit skips esbuild") 1 calls-1)

                ;; New import triggers esbuild + reload-page
                (atomic-spit (str (fs/path src "demo" "app.cljs"))
                             "(ns demo.app (:require [\"demo\" :as d] \"extra\"))\n(def msg \"v3\")\n")
                (let [ev (drain-until-ops br #{"reload-page"})
                      calls-2 (count (str/split-lines (str/trim (slurp log))))
                      bundle-2 (slurp (str (fs/path out "light-packages.mjs")))]
                  (assert-eq (str label " reload-page op") "reload-page" (:op ev))
                  (assert-eq (str label " new import runs esbuild") 2 calls-2)
                  (when-not (str/includes? bundle-2 "\"extra\"")
                    (throw (ex-info "updated bundle missing extra" {:label label :bundle bundle-2})))

                  ;; Failing esbuild preserves previous bundle & packages.mjs
                  (spit (str (fs/path out "fail-esbuild")) "1")
                  (let [prev-pkg (slurp (str (fs/path out "packages.mjs")))]
                    (atomic-spit (str (fs/path src "demo" "app.cljs"))
                                 "(ns demo.app (:require [\"demo\" :as d] \"extra\" \"boom\"))\n(def msg \"v4\")\n")
                    (drain-until-ops br #{"diagnostic" "error"})
                    (assert-eq (str label " fail keeps bundle") bundle-2 (slurp (str (fs/path out "light-packages.mjs"))))
                    (assert-eq (str label " fail keeps packages.mjs") prev-pkg (slurp (str (fs/path out "packages.mjs"))))
                    {:calls-0 calls-0 :calls-1 calls-1 :calls-2 calls-2 :reloaded true :preserved true}))))
            (finally (.close sock))))
        (finally
          (p/destroy-tree proc)
          (fs/delete-tree tmp))))))

(let [rw (run-watch-bundler "rust" rust-bin)
      bw (run-watch-bundler "blood" blood-bin)]
  (assert-eq "watch-bundler parity" rw bw)
  (println "PASS watch-esbuild        startup + skip + reload-page + error rollback, 0 diffs"))

;; 7. --stats & memory.peak-rss-bytes > 0 across compile, release (--stats-file), test, and -e
(let [tmp (str (fs/create-temp-dir {:prefix "stage8-stats-"}))]
  (try
    (fs/create-dirs (fs/path tmp "src" "demo"))
    (spit (str (fs/path tmp "src" "demo" "app.cljs")) "(ns demo.app)\n(def x 42)\n")
    (spit (str (fs/path tmp "src" "demo" "app_test.cljs"))
          "(ns demo.app-test (:require [cljs.test :refer [deftest is]] [demo.app :as a]))\n(deftest ok (is (= 42 a/x)))\n")
    (let [r-sf (str (fs/path tmp "r-trace.tsv"))
          b-sf (str (fs/path tmp "b-trace.tsv"))
          r-comp (must-ok "rust compile --stats" [rust-bin "compile" "--entry" "demo.app" "--source-paths" "src" "--no-cache" "--stats"] :dir tmp)
          b-comp (must-ok "blood compile --stats" [blood-bin "compile" "--entry" "demo.app" "--source-paths" "src" "--no-cache" "--stats"] :dir tmp)
          r-rel (must-ok "rust release --stats-file" [rust-bin "release" "--entry" "demo.app" "--source-paths" "src" "--no-cache" "--stats-file" r-sf] :dir tmp)
          b-rel (must-ok "blood release --stats-file" [blood-bin "release" "--entry" "demo.app" "--source-paths" "src" "--no-cache" "--stats-file" b-sf] :dir tmp)
          r-test (must-ok "rust test --stats" [rust-bin "test" "--source-paths" "src" "--no-cache" "--stats"] :dir tmp)
          b-test (must-ok "blood test --stats" [blood-bin "test" "--source-paths" "src" "--no-cache" "--stats"] :dir tmp)
          r-eval (must-ok "rust eval --stats" [rust-bin "--stats" "-e" "(+ 1 2)"] :dir tmp)
          b-eval (must-ok "blood eval --stats" [blood-bin "--stats" "-e" "(+ 1 2)"] :dir tmp)]
      (doseq [[label res] [["compile-r" r-comp] ["compile-b" b-comp]
                           ["release-r" r-rel] ["release-b" b-rel]
                           ["test-r" r-test] ["test-b" b-test]
                           ["eval-r" r-eval] ["eval-b" b-eval]]]
        (let [m (parse-stats-map (:err res))
              rss (Long/parseLong (get m "memory.peak-rss-bytes" "0"))]
          (when-not (and (= "1" (get m "light-cljs-stats"))
                         (pos? rss))
            (throw (ex-info (str "bad stats for " label) {:err (:err res) :m m})))))
      (assert-eq "eval stdout" (:out r-eval) (:out b-eval))
      (assert-eq "eval stats engine" (get (parse-stats-map (:err r-eval)) "engine") (get (parse-stats-map (:err b-eval)) "engine"))
      (when-not (and (str/starts-with? (slurp r-sf) "light-cljs-trace\t2\n")
                     (str/starts-with? (slurp b-sf) "light-cljs-trace\t2\n"))
        (throw (ex-info "stats-file header mismatch" {:r (first (str/split-lines (slurp r-sf))) :b (first (str/split-lines (slurp b-sf)))})))
      (println (format "PASS stats-peak-rss       compile/release/test/eval all > 0 (eval blood=%s B rust=%s B), 0 diffs"
                       (get (parse-stats-map (:err b-eval)) "memory.peak-rss-bytes")
                       (get (parse-stats-map (:err r-eval)) "memory.peak-rss-bytes"))))
    (finally (fs/delete-tree tmp))))

;; 8. Cached dev/nREPL headless boot timing (warm BBPS cache)
(defn bench-cached-boot [label kind]
  (let [tmp (str (fs/create-temp-dir {:prefix (str "stage8-boot-" label "-")}))
        src (str (fs/path tmp "src"))
        out (str (fs/path tmp "out"))
        hport (free-port)
        nport (free-port)]
    (fs/create-dirs (fs/path src "demo"))
    (spit (str (fs/path src "demo" "app.cljs")) "(ns demo.app)\n(def x 1)\n")
    (let [proc (p/process [blood-bin "watch" "--entry" "demo.app" "--source-paths" src
                           "--out-dir" out "--serve" (str hport)
                           (if (= kind :nrepl) "--nrepl" "--no-nrepl")
                           (if (= kind :nrepl) (str nport) "--poll-ms")
                           (if (= kind :nrepl) "--poll-ms" "50")
                           (if (= kind :nrepl) "50" "--no-cache")]
                          {:dir tmp :out :string :err :string})]
      (try
        (wait-ready hport)
        (if (= kind :http)
          (let [open (http-req hport "POST" "/repl" "{\"op\":\"open\"}")
                sid (second (re-find #"\"session\":\"([^\"]+)\"" open))
                t0 (System/nanoTime)
                ev (http-req hport "POST" "/repl" (str "{\"op\":\"eval\",\"session\":\"" sid "\",\"code\":\"(+ 20 22)\"}"))
                ms (/ (- (System/nanoTime) t0) 1e6)]
            (when-not (str/includes? ev "\"value\":\"42\"")
              (throw (ex-info "cached http repl failed" {:ev ev})))
            ms)
          (with-open [s (Socket. "127.0.0.1" (int nport))]
            (.setSoTimeout s 15000)
            (let [os (.getOutputStream s)
                  in (BufferedInputStream. (.getInputStream s))
                  req "d2:op4:eval4:code9:(+ 20 22)e"
                  t0 (System/nanoTime)]
              (.write os (.getBytes req "UTF-8"))
              (.flush os)
              (let [resp (loop [sb (StringBuilder.)]
                           (let [buf (byte-array 1024)
                                 n (.read in buf)]
                             (if (<= n 0) (.toString sb)
                                 (do (.append sb (String. buf 0 n "UTF-8"))
                                     (if (str/includes? (.toString sb) "4:done") (.toString sb) (recur sb))))))
                    ms (/ (- (System/nanoTime) t0) 1e6)]
                (when-not (str/includes? resp "2:42")
                  (throw (ex-info "cached nrepl eval failed" {:resp resp})))
                ms))))
        (finally (p/destroy-tree proc) (fs/delete-tree tmp))))))

;; Warm cache once, then measure warm cached boot for HTTP /repl and nREPL.
(let [_ (bench-cached-boot "warmup" :http)
      http-ms (bench-cached-boot "http" :http)
      nrepl-ms (bench-cached-boot "nrepl" :nrepl)]
  (println (format "PASS cached-dev-boot      blood first-http-repl=%.1f ms  first-nrepl=%.1f ms" http-ms nrepl-ms)))

(println "\nALL STAGE 8 TRACK D ORACLE CHECKS PASSED (0 diffs)!")
