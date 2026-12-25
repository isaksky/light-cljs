#!/usr/bin/env bb
;; Stage 6W-3 Rust-vs-Blood connected REPL & nREPL differential oracle + benchmark:
;;   1. Two real Node runtimes (PAGE_CLIENT shim from tests/dev_server.rs)
;;   2. Connected nREPL clone + eval (+ 20 22) + js/whoami (latest runtime = rt2)
;;   3. Connected (require '[demo.extra :as ex]) broadcasts {"op":"run","js":...} to rt1
;;   4. Atomic edit demo/extra.cljs (version 2) + (require '[demo.extra] :reload) updates both rt1 & rt2
;;   5. Connected nREPL load-file restores session ns + HTTP POST /repl custom print & ref
;;   6. Connected nREPL runtime error with mapped stack (repl_err.cljs:10) & ex="light-cljs/runtime-error"
;;   7. Real nREPL interrupt: mismatch -> done (interrupted) -> idle -> session recovers
;;   8. Benchmark: 50x connected nREPL eval calls (Blood vs Rust) with matching checksums
;;
;; Run from repo root: bb experiments/blood-cljs/scripts/stage6_dev3_oracle.bb

(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[cheshire.core :as json]
         '[clojure.string :as str])
(import '[java.io BufferedInputStream BufferedReader InputStreamReader OutputStream]
        '[java.net Socket ServerSocket])

(def repo-root (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-bin (str (fs/path repo-root "experiments" "blood-cljs" "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "light-cljs")))

(def page-client-js
  (str "const [base, name] = process.argv.slice(1);\n"
       "globalThis.whoami = name;\n"
       "for (const file of [\"runtime.js\", \"client.js\"]) {\n"
       "  const url = new URL(file, base).href;\n"
       "  const response = await fetch(url);\n"
       "  if (!response.ok) throw new Error(url + \": \" + response.status);\n"
       "  globalThis.document = { currentScript: { src: url } };\n"
       "  (0, eval)(await response.text());\n"
       "}\n"))

(defn free-port []
  (with-open [ss (ServerSocket. 0)]
    (.getLocalPort ss)))

(defn atomic-spit [path content]
  (let [tmp (str path ".tmp")]
    (spit tmp content)
    (fs/move tmp path {:replace-existing true})))

(defn bdict [& kvs]
  (apply array-map kvs))

(defn benc-enc [v]
  (let [baos (java.io.ByteArrayOutputStream.)]
    (letfn [(w [x]
              (cond
                (integer? x)
                (.write baos (.getBytes (str "i" x "e") "UTF-8"))
                (string? x)
                (let [bs (.getBytes ^String x "UTF-8")]
                  (.write baos (.getBytes (str (alength bs) ":") "UTF-8"))
                  (.write baos bs))
                (vector? x)
                (do (.write baos (int \l))
                    (doseq [item x] (w item))
                    (.write baos (int \e)))
                (map? x)
                (do (.write baos (int \d))
                    (doseq [[k mv] x]
                      (w k)
                      (w mv))
                    (.write baos (int \e)))
                :else (throw (ex-info (str "cannot bencode: " (pr-str x)) {}))))]
      (w v)
      (.toByteArray baos))))

(defn benc-read [^BufferedInputStream in]
  (let [b (.read in)]
    (when (< b 0) (throw (ex-info "unexpected eof" {})))
    (case (char b)
      \i (let [sb (StringBuilder.)]
           (loop []
             (let [c (.read in)]
               (if (= c (int \e))
                 (Long/parseLong (.toString sb))
                 (do (.append sb (char c)) (recur))))))
      \l (loop [acc []]
           (.mark in 1)
           (let [c (.read in)]
             (if (= c (int \e))
               acc
               (do (.reset in) (recur (conj acc (benc-read in)))))))
      \d (loop [acc {}]
           (.mark in 1)
           (let [c (.read in)]
             (if (= c (int \e))
               acc
               (do (.reset in)
                   (let [k (benc-read in)
                         v (benc-read in)]
                     (recur (assoc acc k v)))))))
      (if (and (>= b (int \0)) (<= b (int \9)))
        (let [sb (StringBuilder. (str (char b)))]
          (loop []
            (let [c (.read in)]
              (if (= c (int \:))
                (let [n (Integer/parseInt (.toString sb))
                      buf (byte-array n)]
                  (loop [off 0]
                    (when (< off n)
                      (let [r (.read in buf off (- n off))]
                        (when (< r 0) (throw (ex-info "short read" {})))
                        (recur (+ off r)))))
                  (String. buf "UTF-8"))
                (do (.append sb (char c)) (recur))))))
        (throw (ex-info (str "bad bencode tag: " b) {}))))))

(defn open-nrepl [port]
  (let [sock (Socket. "127.0.0.1" (int port))]
    (.setSoTimeout sock 15000)
    {:sock sock
     :in (BufferedInputStream. (.getInputStream sock))
     :out (.getOutputStream sock)}))

(defn nrepl-send [conn msg]
  (.write ^OutputStream (:out conn) (benc-enc msg))
  (.flush ^OutputStream (:out conn)))

(defn nrepl-recv-one [conn]
  (benc-read (:in conn)))

(defn nrepl-eval-msgs [conn msg]
  (nrepl-send conn msg)
  (loop [acc []]
    (let [m (nrepl-recv-one conn)]
      (if (some #{"done"} (get m "status"))
        (conj acc m)
        (recur (conj acc m))))))

(defn http-post-json [port path body-map]
  (let [body (json/generate-string body-map)
        bs (.getBytes ^String body "UTF-8")]
    (with-open [sock (Socket. "127.0.0.1" (int port))]
      (.setSoTimeout sock 15000)
      (let [os (.getOutputStream sock)
            req (str "POST " path " HTTP/1.1\r\n"
                     "Host: 127.0.0.1:" port "\r\n"
                     "Content-Type: application/json\r\n"
                     "Content-Length: " (alength bs) "\r\n"
                     "Connection: close\r\n\r\n")]
        (.write os (.getBytes req "UTF-8"))
        (.write os bs)
        (.flush os)
        (let [raw (.readAllBytes (.getInputStream sock))
              s (String. raw "UTF-8")
              idx (.indexOf s "\r\n\r\n")
              status-line (first (str/split-lines (subs s 0 idx)))
              body-s (subs s (+ idx 4))]
          {:status status-line
           :body (when-not (str/blank? body-s) (json/parse-string body-s true))})))))

(defn http-get [port path]
  (with-open [sock (Socket. "127.0.0.1" (int port))]
    (.setSoTimeout sock 5000)
    (let [os (.getOutputStream sock)]
      (.write os (.getBytes (str "GET " path " HTTP/1.1\r\nHost: 127.0.0.1:" port "\r\nConnection: close\r\n\r\n") "UTF-8"))
      (.flush os)
      (let [raw (.readAllBytes (.getInputStream sock))]
        (String. raw "UTF-8")))))

(defn wait-ready [port]
  (loop [i 0]
    (let [ok (try (str/starts-with? (http-get port "/") "HTTP/1.1 200") (catch Exception _ false))]
      (cond
        ok true
        (> i 120) (throw (ex-info (str "Server on port " port " did not become ready") {}))
        :else (do (Thread/sleep 50) (recur (inc i)))))))

(defn start-node-client [port rt-name]
  (let [node-bin (or (System/getenv "NODE") "node")
        proc (p/process [node-bin "--input-type=module" "-e" page-client-js
                         (str "http://127.0.0.1:" port "/") rt-name]
                        {:in :ignore :out :pipe :err :inherit})
        br (BufferedReader. (InputStreamReader. (:out proc) "UTF-8"))
        lines (atom [])
        ready (promise)
        reloaded (promise)
        reader (future
                 (try
                   (loop []
                     (let [ln (.readLine br)]
                       (when ln
                         (swap! lines conj ln)
                         (when (str/includes? ln "connected to")
                           (deliver ready ln))
                         (when (str/includes? ln "reloaded ")
                           (deliver reloaded ln))
                         (recur))))
                   (catch Exception _)))]
    (when (= ::timeout (deref ready 15000 ::timeout))
      (p/destroy-tree proc)
      (throw (ex-info (str "Node client " rt-name " never connected; lines=" @lines) {})))
    ;; Wait briefly for initial replay load if any
    (deref reloaded 5000 nil)
    {:proc proc :lines lines :reader reader}))

(defn write-project [src-dir]
  (fs/create-dirs (fs/path src-dir "demo"))
  (atomic-spit (str (fs/path src-dir "demo" "util.cljs"))
               "(ns demo.util)\n(defn greet [x] (str \"hi:\" x))\n")
  (atomic-spit (str (fs/path src-dir "demo" "extra.cljs"))
               "(ns demo.extra)\n(def version 1)\n(defn tag [x] (str \"v\" version \":\" x))\n")
  (atomic-spit (str (fs/path src-dir "demo" "app.cljs"))
               "(ns demo.app (:require [demo.util :as u]))\n(def marker (u/greet \"boot\"))\n"))

(defn run-suite [label bin-path]
  (let [tmp (str (fs/create-temp-dir {:prefix (str "light-s6d3-" label "-")}))
        src-dir (str (fs/path tmp "src"))
        out-dir (str (fs/path tmp "out"))
        cache-dir (str (fs/path tmp "cache"))
        cwd (str (fs/path tmp "cwd"))
        http-port (free-port)
        nrepl-port (free-port)
        srv-proc (atom nil)
        rt1 (atom nil)
        rt2 (atom nil)]
    (try
      (fs/create-dirs cwd)
      (write-project src-dir)
      (reset! srv-proc (p/process [bin-path "watch" "--entry" "demo.app"
                                   "--source-paths" src-dir "--out-dir" out-dir
                                   "--cache-dir" cache-dir
                                   "--serve" (str http-port)
                                   "--nrepl" (str nrepl-port)
                                   "--poll-ms" "50"]
                                  {:dir cwd :out :string :err :string}))
      (wait-ready http-port)
      (reset! rt1 (start-node-client http-port "rt1"))
      (reset! rt2 (start-node-client http-port "rt2"))
      (let [conn (open-nrepl nrepl-port)]
        (try
          (let [clone-r (nrepl-eval-msgs conn (bdict "id" "c1" "op" "clone"))
                sid (get (first clone-r) "new-session")
                ev (fn [id code & extra]
                     (nrepl-eval-msgs conn (apply bdict "id" id "op" "eval" "session" sid "code" code extra)))
                val-of (fn [msgs]
                         (->> msgs (keep #(get % "value")) last))
                ns-of (fn [msgs]
                        (->> msgs (keep #(get % "ns")) last))
                ;; 1. Basic eval + default target is latest connected (rt2)
                m-add (ev "e1" "(+ 20 22)")
                m-who2 (ev "e2" "js/whoami")
                ;; 2. (require '[demo.extra :as ex]) on rt2 broadcasts run to rt1
                m-req (ev "e3" "(require '[demo.extra :as ex])")
                m-ex2 (ev "e4" "(ex/tag \"a\")")
                ;; Select rt1 (id=1) and call demo.extra/tag without requiring again on rt1
                m-sel1 (ev "e5" "(light.dev/select! 1)")
                m-who1 (ev "e6" "js/whoami")
                m-ex1 (ev "e7" "(demo.extra/tag \"b\")")
                ;; 3. Atomic edit extra.cljs (version 2) + :reload on rt1 updates both rt1 & rt2
                _ (atomic-spit (str (fs/path src-dir "demo" "extra.cljs"))
                               "(ns demo.extra)\n(def version 2)\n(defn tag [x] (str \"v\" version \":\" x))\n")
                m-rel (ev "e8" "(require '[demo.extra] :reload)")
                m-ex1-v2 (ev "e9" "(demo.extra/tag \"c\")")
                _ (ev "e10" "(light.dev/select! 2)")
                m-ex2-v2 (ev "e11" "(demo.extra/tag \"c\")")
                ;; 4. Connected load-file restores session ns
                m-lf (nrepl-eval-msgs conn (bdict "id" "lf1" "op" "load-file" "session" sid
                                                  "file" "(ns tmp.lf)\n(def y 7)\n(+ y 3)\n"
                                                  "file-path" "tmp/lf.cljs"))
                ;; 4b. Connected HTTP POST /repl with custom print options + ref
                h-open (http-post-json http-port "/repl" {:op "open"})
                h-sid (get-in h-open [:body :session])
                h-print (http-post-json http-port "/repl"
                                        {:op "eval" :session h-sid
                                         :code "(range 10)"
                                         :print {:length 2}})
                h-res0 (first (get-in h-print [:body :results]))
                _ (http-post-json http-port "/repl" {:op "close" :session h-sid})
                ;; 5. Runtime error with mapped stack
                _ (ev "e12" "(defn boom [] (throw (js/Error. \"kaboom\")))")
                m-err (ev "e13" "(boom)" "file" "repl_err.cljs" "line" 10)
                err-text (str/join "" (keep #(get % "err") m-err))
                ex-val (->> m-err (keep #(get % "ex")) first)
                ;; 6. Real nREPL interrupt: mismatch -> matching interrupt -> idle -> recover
                t0 (System/nanoTime)
                _ (nrepl-send conn (bdict "id" "slow1" "op" "eval" "session" sid
                                          "code" "(js/Atomics.wait (js/Int32Array. (js/SharedArrayBuffer. 4)) 0 0 1500)"))
                _ (Thread/sleep 150)
                _ (nrepl-send conn (bdict "id" "int-bad" "op" "interrupt" "session" sid "interrupt-id" "wrong"))
                _ (nrepl-send conn (bdict "id" "int-ok" "op" "interrupt" "session" sid "interrupt-id" "slow1"))
                int-collected (loop [got {} slow-done false int-bad nil int-ok nil]
                                (if (and slow-done int-bad int-ok)
                                  {:slow (get got "slow1") :bad int-bad :ok int-ok}
                                  (let [m (nrepl-recv-one conn)
                                        mid (get m "id")
                                        st (set (get m "status"))]
                                    (cond
                                      (= mid "int-bad") (recur got slow-done m int-ok)
                                      (= mid "int-ok") (recur got slow-done int-bad m)
                                      (= mid "slow1") (recur (update got "slow1" (fnil conj []) m)
                                                             (or slow-done (contains? st "done"))
                                                             int-bad int-ok)
                                      :else (recur got slow-done int-bad int-ok)))))
                int-ms (/ (- (System/nanoTime) t0) 1e6)
                m-idle (nrepl-eval-msgs conn (bdict "id" "int-idle" "op" "interrupt" "session" sid))
                ;; Wait briefly so Node runtime finishes Atomics.wait before recovery benchmark
                _ (Thread/sleep 1500)
                m-rec (ev "e-rec" "(+ 1 2)")
                ;; 7. Benchmark: 50x connected nREPL eval calls
                bt0 (System/nanoTime)
                checksum (loop [i 0 acc 0]
                           (if (>= i 50)
                             acc
                             (let [ms (ev (str "b" i) (str "(+ " i " 1)"))
                                   v (val-of ms)]
                               (recur (inc i) (+ acc (Long/parseLong v))))))
                bench-ms (/ (- (System/nanoTime) bt0) 1e6)
                summary {:add (val-of m-add)
                         :who2 (val-of m-who2)
                         :req (val-of m-req)
                         :ex2 (val-of m-ex2)
                         :sel1 (val-of m-sel1)
                         :who1 (val-of m-who1)
                         :ex1 (val-of m-ex1)
                         :rel (val-of m-rel)
                         :ex1_v2 (val-of m-ex1-v2)
                         :ex2_v2 (val-of m-ex2-v2)
                         :lf_count (count m-lf)
                         :lf_val (val-of m-lf)
                         :lf_ns (ns-of m-lf)
                         :print_val (:value h-res0)
                         :print_has_ref (some? (:ref h-res0))
                         :err_has_kaboom (str/includes? err-text "kaboom")
                         :err_has_loc (str/includes? err-text "repl_err.cljs:10")
                         :ex_class ex-val
                         :int_bad_status (get (:bad int-collected) "status")
                         :int_ok_status (get (:ok int-collected) "status")
                         :slow_statuses (vec (mapcat #(get % "status") (:slow int-collected)))
                         :int_idle_status (get (first m-idle) "status")
                         :recover (val-of m-rec)
                         :checksum checksum}]
            {:summary summary :bench-ms bench-ms :int-ms int-ms})
          (finally
            (.close ^Socket (:sock conn)))))
      (finally
        (when @rt1 (try (p/destroy-tree (:proc @rt1)) (catch Exception _)))
        (when @rt2 (try (p/destroy-tree (:proc @rt2)) (catch Exception _)))
        (when @srv-proc (try (p/destroy-tree @srv-proc) (catch Exception _)))
        (fs/delete-tree tmp)))))

(println "Running stage6_dev3 oracle (Rust vs Blood with 2 Node runtimes + live nREPL)...")
(let [rust-r (run-suite "rust" rust-bin)
      blood-r (run-suite "blood" blood-bin)
      rs (:summary rust-r)
      bs (:summary blood-r)]
  (doseq [k (sort (keys rs))]
    (when (not= (get rs k) (get bs k))
      (binding [*out* *err*]
        (println (format "DIFF on %s:\n  rust =%s\n  blood=%s" (name k) (pr-str (get rs k)) (pr-str (get bs k)))))
      (println "Rust full:" rs)
      (println "Blood full:" bs)
      (System/exit 1)))
  (when-not (and (= (:add bs) "42")
                 (= (:who2 bs) "\"rt2\"")
                 (= (:ex2 bs) "\"v1:a\"")
                 (= (:who1 bs) "\"rt1\"")
                 (= (:ex1 bs) "\"v1:b\"")
                 (= (:ex1_v2 bs) "\"v2:c\"")
                 (= (:ex2_v2 bs) "\"v2:c\"")
                 (= (:lf_val bs) "10")
                 (= (:lf_ns bs) "demo.app")
                 (= (:print_val bs) "(0 1 ...)")
                 (:print_has_ref bs)
                 (:err_has_kaboom bs)
                 (:err_has_loc bs)
                 (= (:ex_class bs) "light-cljs/runtime-error")
                 (= (:int_bad_status bs) ["error" "interrupt-id-mismatch" "done"])
                 (= (:int_ok_status bs) ["done"])
                 (some #{"interrupted"} (:slow_statuses bs))
                 (= (:int_idle_status bs) ["session-idle" "done"])
                 (= (:recover bs) "3")
                 (= (:checksum bs) 1275))
    (binding [*out* *err*]
      (println "ASSERTION FAILED on matched summary:" bs))
    (System/exit 1))
  (println (format "PASS stage6_dev3 oracle: %d checks matched (0 diffs) [rust_int=%.1fms blood_int=%.1fms]"
                   (count rs) (:int-ms rust-r) (:int-ms blood-r)))
  (println (format "PASS stage6_dev3 bench: 50x connected nREPL eval checksum=%d [rust=%.1fms blood=%.1fms ratio=%.2fx]"
                   (:checksum bs) (:bench-ms rust-r) (:bench-ms blood-r) (/ (:bench-ms rust-r) (:bench-ms blood-r)))))
