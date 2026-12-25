#!/usr/bin/env bb
;; Stage 6V Rust-vs-Blood differential oracle & benchmark:
;;   1. Multi-build watch HTTP routing (/, /app/, /admin 301, /admin/, bundles, open :builds)
;;   2. Two connected Node runtimes (:app runtime 1, :admin runtime 2) + (light.dev/runtimes),
;;      cross-build (light.dev/select! 2) error, (light.dev/repl :nope) error,
;;      (light.dev/repl :admin) switching, eval on both builds, switch back to :app
;;   3. Multi-build live reload (edit demo/admin.cljs -> :admin updates, :app unchanged)
;;   4. Benchmark: 50 connected-runtime POST /repl round-trips on :app (NotifyHub + persistent state)
;;
;; Run from repo root: bb experiments/blood-cljs/scripts/stage6v_oracle.bb

(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[cheshire.core :as json]
         '[clojure.string :as str])
(import '[java.net ServerSocket URI]
        '[java.net.http HttpClient HttpClient$Redirect HttpRequest HttpRequest$BodyPublishers HttpResponse$BodyHandlers])

(def rust-bin (str (fs/absolutize "target/release/light-cljs")))
(def blood-bin (str (fs/absolutize "experiments/blood-cljs/target/blood_cljs")))
(def http-client (-> (HttpClient/newBuilder)
                     (.followRedirects HttpClient$Redirect/NEVER)
                     (.build)))

(defn free-port []
  (with-open [ss (ServerSocket. 0)]
    (.getLocalPort ss)))

(defn http-get [port path]
  (let [req (-> (HttpRequest/newBuilder (URI/create (str "http://127.0.0.1:" port path)))
                (.GET)
                (.build))
        resp (.send http-client req (HttpResponse$BodyHandlers/ofString))]
    {:status (.statusCode resp)
     :location (first (.allValues (.headers resp) "location"))
     :body (.body resp)}))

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
    (let [ok (try (and (= 200 (:status (http-get port "/")))
                       (= 200 (:status (http-get port "/admin/"))))
                  (catch Exception _ false))]
      (when-not ok
        (when (> i 200) (throw (ex-info "multi-build server did not start" {:port port})))
        (Thread/sleep 25)
        (recur (inc i))))))

(defn repl-open [port path]
  (let [r (http-post-json port path {:op "open"})]
    (when (not= 200 (:status r)) (throw (ex-info "open failed" {:path path :resp r})))
    (json/parse-string (:body r) true)))

(defn repl-eval [port path sid code]
  (let [r (http-post-json port path {:op "eval" :session sid :code code})]
    (when (not= 200 (:status r)) (throw (ex-info "eval failed" {:path path :code code :resp r})))
    (json/parse-string (:body r) true)))

(defn repl-close [port path sid]
  (http-post-json port path {:op "close" :session sid}))

(defn assert-eq [label expected actual]
  (when (not= expected actual)
    (binding [*out* *err*]
      (println (str "FAIL " label))
      (println "  rust :" (pr-str expected))
      (println "  blood:" (pr-str actual)))
    (System/exit 1)))

(defn start-node-client [out-dir port events-path ua]
  (let [js (str
            "const path = require('path');\n"
            "const outDir = process.argv[1];\n"
            "const url = process.argv[2];\n"
            "const ua = process.argv[3];\n"
            "const origFetch = globalThis.fetch;\n"
            "globalThis.fetch = (u, opts = {}) => origFetch(u, { ...opts, headers: { ...(opts.headers || {}), 'user-agent': ua } });\n"
            "(async () => {\n"
            "  require(path.join(outDir, 'index.js'));\n"
            "  await globalThis.__lightDevLoaded;\n"
            "  const conn = globalThis.__lightDev.connect(url, { log: () => {} });\n"
            "  process.stdin.resume();\n"
            "  process.on('SIGTERM', () => { conn.close(); process.exit(0); });\n"
            "})().catch(e => { console.error(e); process.exit(1); });\n")]
    (p/process ["node" "-e" js out-dir (str "http://127.0.0.1:" port events-path) ua] {:err :string :out :string})))

(defn wait-connected [port path sid needle]
  (loop [i 0]
    (let [res (repl-eval port path sid "(light.dev/runtimes)")
          val (get-in res [:results 0 :value])]
      (if (and (string? val) (str/includes? val needle))
        val
        (do
          (when (> i 200) (throw (ex-info "node runtime did not connect" {:port port :needle needle :last res})))
          (Thread/sleep 25)
          (recur (inc i)))))))

(defn wait-admin-reload [port path sid]
  (loop [i 0]
    (let [res (repl-eval port path sid "(demo.admin/tag)")
          val (get-in res [:results 0 :value])]
      (if (= val "\"admin:2-v2\"")
        val
        (do
          (when (> i 200) (throw (ex-info "admin did not reload" {:port port :last res})))
          (Thread/sleep 40)
          (recur (inc i)))))))

(let [tmp (str (fs/create-temp-dir {:prefix "light-cljs-stage6v-"}))
      b-dir (str (fs/path tmp "blood"))
      r-dir (str (fs/path tmp "rust"))
      b-http (free-port)
      r-http (free-port)
      b-proc (atom nil)
      r-proc (atom nil)
      b-app (atom nil)
      b-adm (atom nil)
      r-app (atom nil)
      r-adm (atom nil)]
  (try
    (doseq [[d hp] [[b-dir b-http] [r-dir r-http]]]
      (fs/create-dirs (fs/path d "src" "demo"))
      (spit (str (fs/path d "src" "demo" "app.cljs"))
            "(ns demo.app)\n(defn tag [] \"app:1\")\n")
      (spit (str (fs/path d "src" "demo" "admin.cljs"))
            "(ns demo.admin)\n(defn tag [] \"admin:2\")\n")
      (spit (str (fs/path d "light-cljs.edn"))
            (format (str "{:source-paths [\"src\"] :cache-root \".cache\" :http {:port %d :strict true} :nrepl false :fs-watch {:loop-wait 50} "
                         ":builds {:app {:target :esm :modules {:main {:entries [demo.app]}} :output-dir \"out-app\"} "
                         ":admin {:target :esm :modules {:main {:entries [demo.admin]}} :output-dir \"out-admin\"}}}\n")
                    hp)))

    (reset! b-proc (p/process [blood-bin "watch" "app" "admin"] {:dir b-dir :err :string :out :string}))
    (reset! r-proc (p/process [rust-bin "watch" "app" "admin"] {:dir r-dir :err :string :out :string}))
    (wait-ready b-http)
    (wait-ready r-http)

    ;; 1. Multi-build HTTP routing parity
    (doseq [p ["/" "/app/" "/app/demo.app.js" "/admin/" "/admin/demo.admin.js"]]
      (let [rr (http-get r-http p)
            br (http-get b-http p)]
        (assert-eq (str "status " p) (:status rr) (:status br))
        (assert-eq (str "body " p) (:body rr) (:body br))))
    (let [rr-redir (http-get r-http "/admin")
          br-redir (http-get b-http "/admin")]
      (assert-eq "/admin status" 301 (:status rr-redir))
      (assert-eq "/admin blood status" (:status rr-redir) (:status br-redir))
      (assert-eq "/admin location" (:location rr-redir) (:location br-redir)))
    (let [rr-b0 (http-get r-http "/__light_bundle.js")
          br-b0 (http-get b-http "/__light_bundle.js")
          rr-b1 (http-get r-http "/admin/__light_bundle.js")
          br-b1 (http-get b-http "/admin/__light_bundle.js")]
      (assert-eq "bundle0 status" (:status rr-b0) (:status br-b0))
      (assert-eq "bundle1 status" (:status rr-b1) (:status br-b1))
      (when-not (and (str/includes? (:body br-b0) "app:1")
                     (not (str/includes? (:body br-b0) "admin:2"))
                     (str/includes? (:body br-b1) "admin:2")
                     (not (str/includes? (:body br-b1) "app:1")))
        (binding [*out* *err*] (println "FAIL bundle isolation"))
        (System/exit 1)))

    (let [ro0 (repl-open r-http "/app/repl")
          bo0 (repl-open b-http "/app/repl")
          ro1 (repl-open r-http "/admin/repl")
          bo1 (repl-open b-http "/admin/repl")]
      (assert-eq "open /app/repl ns" (:namespace ro0) (:namespace bo0))
      (assert-eq "open /app/repl builds" (:builds ro0) (:builds bo0))
      (assert-eq "open /admin/repl ns" (:namespace ro1) (:namespace bo1))
      (assert-eq "open /admin/repl builds" (:builds ro1) (:builds bo1))
      (println "PASS multi-build-http   routes, 301, bundles, open :builds exact vs Rust, 0 diffs")

      ;; 2. Connect Node runtime 1 (:app) then runtime 2 (:admin)
      (let [rs (:session ro0)
            bs (:session bo0)]
        (reset! r-app (start-node-client (str (fs/path r-dir "out-app")) r-http "/app/events" "node-app/1.0"))
        (reset! b-app (start-node-client (str (fs/path b-dir "out-app")) b-http "/app/events" "node-app/1.0"))
        (wait-connected r-http "/app/repl" rs ":id 1")
        (wait-connected b-http "/app/repl" bs ":id 1")

        (reset! r-adm (start-node-client (str (fs/path r-dir "out-admin")) r-http "/admin/events" "node-admin/1.0"))
        (reset! b-adm (start-node-client (str (fs/path b-dir "out-admin")) b-http "/admin/events" "node-admin/1.0"))
        (let [rv (wait-connected r-http "/app/repl" rs ":id 2")
              bv (wait-connected b-http "/app/repl" bs ":id 2")]
          (assert-eq "both runtimes connected" rv bv))

        (doseq [code ["(light.dev/runtimes)"
                      "(light.dev/select! 2)"
                      "(demo.app/tag)"
                      "(light.dev/repl :nope)"
                      "(light.dev/repl :admin)"
                      "(light.dev/runtimes)"
                      "(demo.admin/tag)"
                      "(light.dev/repl :app)"
                      "(demo.app/tag)"]]
          (let [rr (repl-eval r-http "/app/repl" rs code)
                br (repl-eval b-http "/app/repl" bs code)]
            (assert-eq (str "multi-repl " code) rr br)))
        (println "PASS multi-build-repl   2 runtimes, select! error, repl :admin/:app switch, 0 diffs")

        ;; 3. Live reload :admin only; :app unchanged
        (let [b-app-before (:body (http-get b-http "/app/demo.app.js"))]
          (spit (str (fs/path b-dir "src" "demo" "admin.cljs"))
                "(ns demo.admin)\n(defn tag [] \"admin:2-v2\")\n")
          (spit (str (fs/path r-dir "src" "demo" "admin.cljs"))
                "(ns demo.admin)\n(defn tag [] \"admin:2-v2\")\n")
          (repl-eval r-http "/app/repl" rs "(light.dev/repl :admin)")
          (repl-eval b-http "/app/repl" bs "(light.dev/repl :admin)")
          (let [rv (wait-admin-reload r-http "/app/repl" rs)
                bv (wait-admin-reload b-http "/app/repl" bs)]
            (assert-eq "admin reload value" rv bv))
          (assert-eq "app unchanged after admin reload" b-app-before (:body (http-get b-http "/app/demo.app.js")))
          (let [r-adm-js (:body (http-get r-http "/admin/demo.admin.js"))
                b-adm-js (:body (http-get b-http "/admin/demo.admin.js"))]
            (when-not (and (str/includes? r-adm-js "admin:2-v2")
                           (str/includes? b-adm-js "admin:2-v2")
                           (not (str/includes? b-adm-js "\"admin:2\"")))
              (binding [*out* *err*]
                (println "FAIL admin js after reload:\n  rust :" r-adm-js "\n  blood:" b-adm-js))
              (System/exit 1)))
          (println "PASS multi-build-reload :admin reloaded to admin:2-v2, :app unchanged, 0 diffs"))

        ;; 4. Benchmark: 50x connected-runtime POST /repl on :app
        (repl-eval r-http "/app/repl" rs "(light.dev/repl :app)")
        (repl-eval b-http "/app/repl" bs "(light.dev/repl :app)")
        (dotimes [_ 5]
          (repl-eval r-http "/app/repl" rs "(+ 1 2)")
          (repl-eval b-http "/app/repl" bs "(+ 1 2)"))
        (let [iters 50
              rt0 (System/nanoTime)
              rcs (reduce + (for [i (range iters)]
                              (Long/parseLong (get-in (repl-eval r-http "/app/repl" rs (str "(+ " i " 1)")) [:results 0 :value]))))
              rms (/ (- (System/nanoTime) rt0) 1e6)
              bt0 (System/nanoTime)
              bcs (reduce + (for [i (range iters)]
                              (Long/parseLong (get-in (repl-eval b-http "/app/repl" bs (str "(+ " i " 1)")) [:results 0 :value]))))
              bms (/ (- (System/nanoTime) bt0) 1e6)]
          (assert-eq "bench checksum" rcs bcs)
          (println "\n--- Stage 6V Benchmark (50x connected-runtime POST /app/repl) ---")
          (println (format "  connected-repl-50x   blood=%7.1f ms  rust=%7.1f ms  ratio=%.2fx  checksum=%d"
                           bms rms (/ rms bms) bcs)))

        (repl-close b-http "/app/repl" bs)
        (repl-close r-http "/app/repl" rs))
      (repl-close b-http "/admin/repl" (:session bo1))
      (repl-close r-http "/admin/repl" (:session ro1)))

    (println "\nALL STAGE 6V ORACLE CHECKS PASSED (0 diffs)!")
    (finally
      (doseq [a [b-app b-adm r-app r-adm b-proc r-proc]]
        (when @a (try (p/destroy-tree @a) (catch Exception _))))
      (fs/delete-tree tmp))))
