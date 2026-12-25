#!/usr/bin/env bb
;; Stage 6U Rust-vs-Blood differential oracle & benchmark:
;;   1. Headless light.dev/* commands via POST /repl (exact vs Rust)
;;   2. Live connected Node runtime (real out/index.js + client.js SSE invoke / POST /reply)
;;      including light.dev/runtimes, select!, (+ 40 2), (demo.app/add 20 22),
;;      (def x 7) (* x 6), and (demo.app/boom) source-mapped stack trace vs Rust
;;   3. nREPL light.dev completions & lookup (exact vs Rust)
;;   4. Benchmark: 50 connected-runtime POST /repl round-trips, Blood vs Rust
;;
;; Run from repo root: bb experiments/blood-cljs/scripts/stage6u_oracle.bb

(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[cheshire.core :as json]
         '[clojure.string :as str])
(import '[java.io BufferedInputStream BufferedOutputStream]
        '[java.net InetSocketAddress ServerSocket Socket URI]
        '[java.net.http HttpClient HttpRequest HttpRequest$BodyPublishers HttpResponse$BodyHandlers])

(def rust-bin (str (fs/absolutize "target/release/light-cljs")))
(def blood-bin (str (fs/absolutize "experiments/blood-cljs/target/blood_cljs")))
(def http-client (HttpClient/newHttpClient))

(defn free-port []
  (with-open [ss (ServerSocket. 0)]
    (.getLocalPort ss)))

(defn http-get [port path]
  (let [req (-> (HttpRequest/newBuilder (URI/create (str "http://127.0.0.1:" port path)))
                (.GET)
                (.build))
        resp (.send http-client req (HttpResponse$BodyHandlers/ofString))]
    {:status (.statusCode resp) :body (.body resp)}))

(defn http-post-json [port path body-map]
  (let [payload (json/generate-string body-map)
        req (-> (HttpRequest/newBuilder (URI/create (str "http://127.0.0.1:" port path)))
                (.header "Content-Type" "application/json")
                (.POST (HttpRequest$BodyPublishers/ofString payload))
                (.build))
        resp (.send http-client req (HttpResponse$BodyHandlers/ofString))]
    {:status (.statusCode resp) :body (.body resp)}))

(defn wait-ready [port]
  (loop [i 0]
    (let [ok (try (= 200 (:status (http-get port "/"))) (catch Exception _ false))]
      (when-not ok
        (when (> i 200) (throw (ex-info "server did not start" {:port port})))
        (Thread/sleep 25)
        (recur (inc i))))))

;; Minimal bencode codec for nREPL checks
(defn bencode-encode [v]
  (let [sb (StringBuilder.)]
    (letfn [(enc [x]
              (cond
                (string? x) (let [bs (.getBytes ^String x "UTF-8")]
                              (.append sb (alength bs))
                              (.append sb ":")
                              (.append sb ^String x))
                (integer? x) (do (.append sb "i") (.append sb x) (.append sb "e"))
                (map? x) (do (.append sb "d")
                             (doseq [k (sort (keys x))]
                               (enc (name k))
                               (enc (get x k)))
                             (.append sb "e"))
                (sequential? x) (do (.append sb "l") (doseq [e x] (enc e)) (.append sb "e"))))]
      (enc v)
      (.getBytes (.toString sb) "UTF-8"))))

(defn bencode-read [^BufferedInputStream in]
  (let [b (.read in)]
    (when (neg? b) (throw (ex-info "EOF in bencode" {})))
    (case (char b)
      \i (let [sb (StringBuilder.)]
           (loop []
             (let [c (.read in)]
               (if (= c (int \e))
                 (Long/parseLong (.toString sb))
                 (do (.append sb (char c)) (recur))))))
      \l (loop [acc []]
           (.mark in 1)
           (if (= (.read in) (int \e))
             acc
             (do (.reset in) (recur (conj acc (bencode-read in))))))
      \d (loop [acc {}]
           (.mark in 1)
           (if (= (.read in) (int \e))
             acc
             (do (.reset in)
                 (let [k (bencode-read in)
                       v (bencode-read in)]
                   (recur (assoc acc k v))))))
      (let [sb (StringBuilder.)]
        (.append sb (char b))
        (loop []
          (let [c (.read in)]
            (if (= c (int \:))
              (let [n (Integer/parseInt (.toString sb))
                    buf (byte-array n)]
                (loop [off 0]
                  (when (< off n)
                    (let [r (.read in buf off (- n off))]
                      (when (neg? r) (throw (ex-info "short bencode string" {})))
                      (recur (+ off r)))))
                (String. buf "UTF-8"))
              (do (.append sb (char c)) (recur)))))))))

(defn nrepl-rpc [port msg]
  (with-open [sock (Socket.)]
    (.connect sock (InetSocketAddress. "127.0.0.1" (int port)) 5000)
    (let [out (BufferedOutputStream. (.getOutputStream sock))
          in (BufferedInputStream. (.getInputStream sock))]
      (.write out ^bytes (bencode-encode msg))
      (.flush out)
      (bencode-read in))))

(defn repl-open [port]
  (let [r (http-post-json port "/app/repl" {:op "open"})]
    (when (not= 200 (:status r)) (throw (ex-info "open failed" r)))
    (json/parse-string (:body r) true)))

(defn repl-eval [port sid code & {:keys [file]}]
  (let [req (cond-> {:op "eval" :session sid :code code}
              file (assoc :file file))
        r (http-post-json port "/app/repl" req)]
    (when (not= 200 (:status r)) (throw (ex-info "eval failed" {:code code :resp r})))
    (json/parse-string (:body r) true)))

(defn repl-close [port sid]
  (http-post-json port "/app/repl" {:op "close" :session sid}))

(defn assert-eq [label expected actual]
  (when (not= expected actual)
    (binding [*out* *err*]
      (println (str "FAIL " label))
      (println "  rust :" (pr-str expected))
      (println "  blood:" (pr-str actual)))
    (System/exit 1)))

(defn start-node-client [out-dir port]
  (let [js (str
            "const path = require('path');\n"
            "const outDir = process.argv[1];\n"
            "const port = process.argv[2];\n"
            "const origFetch = globalThis.fetch;\n"
            "globalThis.fetch = (u, opts = {}) => origFetch(u, { ...opts, headers: { ...(opts.headers || {}), 'user-agent': 'node-oracle/1.0' } });\n"
            "(async () => {\n"
            "  require(path.join(outDir, 'index.js'));\n"
            "  await globalThis.__lightDevLoaded;\n"
            "  const conn = globalThis.__lightDev.connect('http://127.0.0.1:' + port + '/app/events', {\n"
            "    log: () => {},\n"
            "  });\n"
            "  process.stdin.resume();\n"
            "  process.on('SIGTERM', () => { conn.close(); process.exit(0); });\n"
            "})().catch(e => { console.error(e); process.exit(1); });\n")]
    (p/process ["node" "-e" js out-dir (str port)] {:err :string :out :string})))

(defn wait-connected [port sid]
  (loop [i 0]
    (let [res (repl-eval port sid "(light.dev/runtimes)")
          val (get-in res [:results 0 :value])]
      (if (and (string? val) (str/includes? val ":id 1"))
        val
        (do
          (when (> i 200) (throw (ex-info "node runtime did not connect" {:port port :last res})))
          (Thread/sleep 25)
          (recur (inc i)))))))

(let [tmp (str (fs/create-temp-dir {:prefix "light-cljs-stage6u-"}))
      b-dir (str (fs/path tmp "blood"))
      r-dir (str (fs/path tmp "rust"))
      b-http (free-port)
      r-http (free-port)
      b-nrepl (free-port)
      r-nrepl (free-port)
      b-proc (atom nil)
      r-proc (atom nil)
      b-node (atom nil)
      r-node (atom nil)]
  (try
    (doseq [[d hp np] [[b-dir b-http b-nrepl] [r-dir r-http r-nrepl]]]
      (fs/create-dirs (fs/path d "src" "demo"))
      (spit (str (fs/path d "src" "demo" "app.cljs"))
            "(ns demo.app)\n(def answer 42)\n(defn add [a b] (+ a b))\n(defn boom [] (throw (js/Error. \"kaboom\")))\n")
      (spit (str (fs/path d "light-cljs.edn"))
            (format "{:source-paths [\"src\"] :cache-root \".cache\" :http {:port %d :strict true} :nrepl {:port %d} :fs-watch {:loop-wait 50} :builds {:app {:target :esm :modules {:main {:entries [demo.app]}} :output-dir \"out\"}}}\n" hp np)))

    (reset! b-proc (p/process [blood-bin "watch" "app"] {:dir b-dir :err :string :out :string}))
    (reset! r-proc (p/process [rust-bin "watch" "app"] {:dir r-dir :err :string :out :string}))
    (wait-ready b-http)
    (wait-ready r-http)

    ;; 1. Headless light.dev/* commands parity
    (let [bs (:session (repl-open b-http))
          rs (:session (repl-open r-http))]
      (doseq [code ["(light.dev/runtimes)"
                    "(light.dev/select! 99)"
                    "(light.dev/select! nil)"
                    "(light.dev/repl :app)"
                    "(light.dev/repl :nope)"
                    "(light.dev/runtimes 1)"
                    "(light.dev/repl 123)"]]
        (let [br (repl-eval b-http bs code)
              rr (repl-eval r-http rs code)]
          (assert-eq (str "headless " code) rr br)))
      (println "PASS headless-commands    7 cases exact byte-for-byte vs Rust, 0 diffs")

      ;; 2. Connect real Node runtimes running out/index.js + client.js
      (reset! r-node (start-node-client (str (fs/path r-dir "out")) r-http))
      (reset! b-node (start-node-client (str (fs/path b-dir "out")) b-http))
      (let [rv (wait-connected r-http rs)
            bv (wait-connected b-http bs)]
        (assert-eq "connected runtimes" rv bv))
      (println "PASS sse-runtime-connect  real Node client.js registered, exact match")

      (doseq [code ["(light.dev/select! 1)"
                    "(light.dev/select! nil)"
                    "(light.dev/select! 99)"
                    "(+ 40 2)"
                    "(demo.app/add 20 22)"
                    "(def x 7)"
                    "(* x 6)"]]
        (let [br (repl-eval b-http bs code)
              rr (repl-eval r-http rs code)]
          (assert-eq (str "connected " code) rr br)))
      (println "PASS connected-eval       7 cases exact vs Rust (incl. def + reuse), 0 diffs")

      ;; Source-mapped stack trace on (demo.app/boom)
      (let [rr (repl-eval r-http rs "(demo.app/boom)" :file "<repl-test>")
            br (repl-eval b-http bs "(demo.app/boom)" :file "<repl-test>")
            r-err (get-in rr [:results 0 :error])
            b-err (get-in br [:results 0 :error])
            r-stack (:stack r-err)
            b-stack (:stack b-err)]
        (assert-eq "boom message" (get-in r-err [:diagnostic :message]) (get-in b-err [:diagnostic :message]))
        (when-not (and (string? b-stack)
                       (str/includes? b-stack "src/demo/app.cljs:")
                       (str/includes? b-stack "<repl-test>:")
                       (not (str/includes? b-stack "client.js:")))
          (binding [*out* *err*]
            (println "FAIL boom-stack mapping:")
            (println "  rust :" r-stack)
            (println "  blood:" b-stack))
          (System/exit 1))
        (let [norm (fn [s root] (-> (or s "")
                                    (str/replace (str "/private" root) "<DIR>")
                                    (str/replace root "<DIR>")))]
          (assert-eq "boom mapped stack" (norm r-stack r-dir) (norm b-stack b-dir))))
      (println "PASS boom-mapped-stack    demo.app.cljs + <repl-test> mapped, 0 diffs")

      ;; 3. nREPL light.dev completions & lookup
      (let [rc (nrepl-rpc r-nrepl {:op "completions" :ns "cljs.user" :prefix "light.dev/r"})
            bc (nrepl-rpc b-nrepl {:op "completions" :ns "cljs.user" :prefix "light.dev/r"})
            rl (nrepl-rpc r-nrepl {:op "lookup" :ns "cljs.user" :sym "light.dev/runtimes"})
            bl (nrepl-rpc b-nrepl {:op "lookup" :ns "cljs.user" :sym "light.dev/runtimes"})]
        (assert-eq "nrepl light.dev completions" (get rc "completions") (get bc "completions"))
        (assert-eq "nrepl light.dev lookup" (get rl "info") (get bl "info")))
      (println "PASS nrepl-light-dev      completions + lookup exact vs Rust, 0 diffs")

      ;; 4. Benchmark: 50 connected-runtime POST /repl round-trips
      (dotimes [_ 5]
        (repl-eval r-http rs "(+ 1 2)")
        (repl-eval b-http bs "(+ 1 2)"))
      (let [iters 50
            rt0 (System/nanoTime)
            rcs (reduce + (for [i (range iters)]
                            (Long/parseLong (get-in (repl-eval r-http rs (str "(+ " i " 1)")) [:results 0 :value]))))
            rms (/ (- (System/nanoTime) rt0) 1e6)
            bt0 (System/nanoTime)
            bcs (reduce + (for [i (range iters)]
                            (Long/parseLong (get-in (repl-eval b-http bs (str "(+ " i " 1)")) [:results 0 :value]))))
            bms (/ (- (System/nanoTime) bt0) 1e6)]
        (assert-eq "bench checksum" rcs bcs)
        (println "\n--- Stage 6U Benchmark (50x connected-runtime POST /repl) ---")
        (println (format "  connected-repl-50x   blood=%7.1f ms  rust=%7.1f ms  ratio=%.2fx  checksum=%d"
                         bms rms (/ rms bms) bcs)))

      (repl-close b-http bs)
      (repl-close r-http rs))

    (println "\nALL STAGE 6U ORACLE CHECKS PASSED (0 diffs)!")
    (finally
      (when @b-node (try (p/destroy-tree @b-node) (catch Exception _)))
      (when @r-node (try (p/destroy-tree @r-node) (catch Exception _)))
      (when @b-proc (try (p/destroy-tree @b-proc) (catch Exception _)))
      (when @r-proc (try (p/destroy-tree @r-proc) (catch Exception _)))
      (fs/delete-tree tmp))))
