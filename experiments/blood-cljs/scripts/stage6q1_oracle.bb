#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])
(import '[java.io BufferedReader InputStreamReader OutputStream]
        '[java.net Socket ServerSocket])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-cli (str (fs/path repo-root "target" "release" "light-cljs")))

(defn run-checked [cmd opts]
  (let [res (apply p/shell (merge {:out :string :err :string :continue true} opts) cmd)]
    (when-not (zero? (:exit res))
      (binding [*out* *err*]
        (println "COMMAND FAILED:" cmd)
        (println (:err res))
        (println (:out res)))
      (System/exit 1))
    res))

(defn free-port []
  (with-open [ss (ServerSocket. 0)]
    (.getLocalPort ss)))

(defn http-req [port method path headers body]
  (with-open [sock (Socket. "127.0.0.1" (int port))]
    (.setSoTimeout sock 5000)
    (let [body-bytes (if body (.getBytes ^String body "UTF-8") (byte-array 0))
          sb (StringBuilder.)]
      (.append sb (str method " " path " HTTP/1.1\r\n"))
      (when-not (contains? headers "Host")
        (.append sb (str "Host: 127.0.0.1:" port "\r\n")))
      (doseq [[k v] headers]
        (.append sb (str k ": " v "\r\n")))
      (when body
        (.append sb (str "Content-Length: " (alength body-bytes) "\r\n")))
      (.append sb "Connection: close\r\n\r\n")
      (let [^OutputStream os (.getOutputStream sock)]
        (.write os (.getBytes (.toString sb) "UTF-8"))
        (when (pos? (alength body-bytes))
          (.write os body-bytes))
        (.flush os))
      (let [raw (.readAllBytes (.getInputStream sock))
            s (String. raw "UTF-8")
            idx (.indexOf s "\r\n\r\n")
            hdr-part (if (>= idx 0) (subs s 0 idx) s)
            body-part (if (>= idx 0) (subs s (+ idx 4)) "")
            lines (str/split hdr-part #"\r\n")
            status (first lines)
            hdrs (into {}
                       (for [ln (rest lines)
                             :let [c (.indexOf ln ":")]
                             :when (pos? c)]
                         [(str/lower-case (str/trim (subs ln 0 c)))
                          (str/trim (subs ln (inc c)))]))]
        {:status status :headers hdrs :body body-part}))))

(defn open-sse [port]
  (let [sock (Socket. "127.0.0.1" (int port))
        _ (.setSoTimeout sock 8000)
        os (.getOutputStream sock)
        req (str "GET /events HTTP/1.1\r\nHost: 127.0.0.1:" port "\r\nConnection: close\r\n\r\n")]
    (.write os (.getBytes req "UTF-8"))
    (.flush os)
    (let [br (BufferedReader. (InputStreamReader. (.getInputStream sock) "UTF-8"))]
      {:sock sock :br br})))

(defn read-sse-event [br]
  (loop [lines []]
    (let [ln (.readLine ^BufferedReader br)]
      (cond
        (nil? ln) (if (seq lines) (str/join "\n" lines) nil)
        (str/blank? ln) (if (seq lines) (str/join "\n" lines) (recur []))
        :else (recur (conj lines ln))))))

(defn wait-ready [port]
  (loop [i 0]
    (let [ok (try
               (let [r (http-req port "GET" "/" {} nil)]
                 (str/starts-with? (:status r) "HTTP/1.1 200"))
               (catch Exception _ false))]
      (cond
        ok true
        (> i 100) (throw (ex-info (str "Server on port " port " failed to start") {}))
        :else (do (Thread/sleep 50) (recur (inc i)))))))

(println "Building Rust light-cljs and Blood binary...")
(run-checked ["cargo" "build" "--release" "--bin" "light-cljs"] {:dir repo-root})
(run-checked ["blood" "build" "light_cljs.cli.main" "-o" "target/blood_cljs"] {:dir blood-dir})

(let [tmp (str (fs/create-temp-dir {:prefix "light-cljs-stage6q1-"}))
      src-dir (str (fs/path tmp "src"))
      b-out-dir (str (fs/path tmp "out-blood"))
      r-out-dir (str (fs/path tmp "out-rust"))
      b-cache (str (fs/path tmp "cache-blood"))
      r-cache (str (fs/path tmp "cache-rust"))
      b-port (free-port)
      r-port (free-port)
      b-proc (atom nil)
      r-proc (atom nil)]
  (try
    (fs/create-dirs (fs/path src-dir "demo"))
    (spit (str (fs/path src-dir "demo" "util.cljs"))
          "(ns demo.util)\n(defn greet [x] (str \"hi:\" x))\n")
    (spit (str (fs/path src-dir "demo" "app.cljs"))
          "(ns demo.app (:require [demo.util :as u]))\n(println (u/greet \"world\"))\n")
    (let [b-cmd [blood-bin "watch" "--entry" "demo.app" "--source-paths" src-dir
                 "--out-dir" b-out-dir "--cache-dir" b-cache "--serve" (str b-port) "--poll-ms" "50" "--no-nrepl"]
          r-cmd [rust-cli "watch" "--entry" "demo.app" "--source-paths" src-dir
                 "--out-dir" r-out-dir "--cache-dir" r-cache "--serve" (str r-port) "--poll-ms" "50" "--no-nrepl"]]
      (reset! b-proc (p/process b-cmd {:err :string :out :string}))
      (reset! r-proc (p/process r-cmd {:err :string :out :string}))
      (wait-ready b-port)
      (wait-ready r-port)

      (let [b-idx (http-req b-port "GET" "/" {} nil)
            r-idx (http-req r-port "GET" "/" {} nil)
            b-et (get-in b-idx [:headers "etag"])
            r-et (get-in r-idx [:headers "etag"])
            checks [["index" "GET" "/" {} nil]
                    ["index-304" "GET" "/" {"If-None-Match" b-et} nil]
                    ["runtime.js" "GET" "/runtime.js" {} nil]
                    ["client.js" "GET" "/client.js" {} nil]
                    ["index.js" "GET" "/index.js" {} nil]
                    ["demo.app.js" "GET" "/demo.app.js" {} nil]
                    ["demo.util.js" "GET" "/demo.util.js" {} nil]
                    ["bundle" "GET" "/__light_bundle.js" {} nil]
                    ["bundle-n-ok" "GET" "/__light_bundle.js?n=4" {} nil]
                    ["bundle-n-miss" "GET" "/__light_bundle.js?n=999" {} nil]
                    ["404" "GET" "/nope.js" {} nil]
                    ["traversal" "GET" "/../secret" {} nil]
                    ["405-reply" "GET" "/reply" {} nil]
                    ["405-repl" "GET" "/repl" {} nil]
                    ["405-del" "DELETE" "/" {} nil]
                    ["repl-403-origin" "POST" "/repl" {"Origin" "http://evil.example" "Content-Type" "application/json"} "{\"op\":\"open\"}"]
                    ["repl-415" "POST" "/repl" {"Content-Type" "text/plain"} "hi"]
                    ["repl-400" "POST" "/repl" {"Content-Type" "application/json"} "{bad"]]
            diffs (atom 0)
            total-bytes (atom 0)]
        (when (not= b-et r-et)
          (swap! diffs inc)
          (println "DIFF etag:" b-et r-et))
        (doseq [[label m path hdrs body] checks]
          (let [br (http-req b-port m path hdrs body)
                rr (http-req r-port m path hdrs body)]
            (swap! total-bytes + (count (.getBytes (:body br) "UTF-8")))
            (when (or (not= (:status br) (:status rr))
                      (not= (get-in br [:headers "content-type"]) (get-in rr [:headers "content-type"]))
                      (not= (:body br) (:body rr)))
              (swap! diffs inc)
              (let [bb (:body br) rb (:body rr)
                    n (min (count bb) (count rb))
                    di (when (not= bb rb)
                         (or (first (filter #(not= (.charAt bb %) (.charAt rb %)) (range n))) n))]
                (println (format "FAIL http %s:\n  blood: status=%s ct=%s len=%d body=%s\n  rust : status=%s ct=%s len=%d body=%s\n  first-diff=%s"
                                 label (:status br) (get-in br [:headers "content-type"]) (count bb) (pr-str (subs bb 0 (min 120 (count bb))))
                                 (:status rr) (get-in rr [:headers "content-type"]) (count rb) (pr-str (subs rb 0 (min 120 (count rb))))
                                 (if di
                                   (str di " b=" (pr-str (subs bb (max 0 (- di 10)) (min (count bb) (+ di 30))))
                                        " r=" (pr-str (subs rb (max 0 (- di 10)) (min (count rb) (+ di 30)))))
                                   "none")))))))
        (when (pos? @diffs) (System/exit 1))
        (println (format "PASS %-16s %4d checks, %6d bytes, 0 diffs" "http-initial" (count checks) @total-bytes))

        ;; Benchmark 200 HTTP GET requests Blood vs Rust (before live edit so payloads match byte-for-byte)
        (println "\n--- Stage 6Q-1 Benchmarks (Blood vs Rust) ---")
        (let [bench (fn [port]
                      (let [t0 (System/nanoTime)
                            sum (loop [i 0 acc 0]
                                  (if (>= i 100) acc
                                      (let [a (http-req port "GET" "/__light_bundle.js" {} nil)
                                            b (http-req port "GET" "/demo.app.js" {} nil)]
                                        (recur (inc i) (+ acc (count (.getBytes (:body a) "UTF-8"))
                                                          (count (.getBytes (:body b) "UTF-8")))))))]
                        {:ms (/ (- (System/nanoTime) t0) 1e6) :checksum sum}))
              bb (bench b-port)
              rr (bench r-port)]
          (when (not= (:checksum bb) (:checksum rr))
            (println "CHECKSUM MISMATCH:" bb rr)
            (System/exit 1))
          (println (format "  %-18s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  checksum=%d"
                           "dev-server-http" (:ms bb) (:ms rr) (/ (:ms rr) (:ms bb)) (:checksum bb))))

        ;; SSE hello + replay load + live reload on file edit
        (let [b-sse (open-sse b-port)
              r-sse (open-sse r-port)]
          (try
            (let [_b-hdr (read-sse-event (:br b-sse))
                  _r-hdr (read-sse-event (:br r-sse))
                  b-ev1 (read-sse-event (:br b-sse))
                  r-ev1 (read-sse-event (:br r-sse))
                  b-ev2 (read-sse-event (:br b-sse))
                  r-ev2 (read-sse-event (:br r-sse))]
              (when-not (and (= b-ev1 r-ev1)
                             (= b-ev2 r-ev2)
                             (str/includes? b-ev1 "\"op\":\"hello\"")
                             (str/includes? b-ev2 "\"op\":\"load\"")
                             (str/includes? b-ev2 "\"step\":0")
                             (str/includes? b-ev2 "\"replay\":true"))
                (println "FAIL sse-initial:\n  b-ev1=" b-ev1 "\n  r-ev1=" r-ev1 "\n  b-ev2=" b-ev2 "\n  r-ev2=" r-ev2)
                (System/exit 1))
              (println (format "PASS %-16s hello + replay load (step=0), %d bytes, 0 diffs"
                               "sse-initial"
                               (+ (count (.getBytes b-ev1 "UTF-8")) (count (.getBytes b-ev2 "UTF-8")))))
              ;; Edit demo/util.cljs while both watchers run
              (spit (str (fs/path src-dir "demo" "util.cljs"))
                    "(ns demo.util)\n(defn greet [x] (str \"yo:\" x))\n")
              (let [b-ev3 (read-sse-event (:br b-sse))
                    r-ev3 (read-sse-event (:br r-sse))]
                (when-not (and b-ev3 r-ev3
                               (str/includes? b-ev3 "\"op\":\"load\"")
                               (str/includes? b-ev3 "\"step\":1")
                               (str/includes? b-ev3 "\"replay\":false")
                               (str/includes? b-ev3 "\"namespace\":\"demo.util\"")
                               (str/includes? b-ev3 "yo:")
                               (not (str/includes? b-ev3 "\"namespace\":\"demo.app\""))
                               (str/includes? r-ev3 "\"op\":\"load\"")
                               (str/includes? r-ev3 "\"step\":1")
                               (str/includes? r-ev3 "\"replay\":false")
                               (str/includes? r-ev3 "\"namespace\":\"demo.util\"")
                               (str/includes? r-ev3 "yo:")
                               (not (str/includes? r-ev3 "\"namespace\":\"demo.app\"")))
                  (println "FAIL sse-reload:\n  blood=" b-ev3 "\n  rust =" r-ev3)
                  (System/exit 1))
                (println "PASS sse-reload       step=1, replay=false, demo.util only, yo:"))
              (let [b-a (http-req b-port "GET" "/demo.app.js" {} nil)
                    r-a (http-req r-port "GET" "/demo.app.js" {} nil)
                    b-u (http-req b-port "GET" "/demo.util.js" {} nil)
                    b-b (http-req b-port "GET" "/__light_bundle.js" {} nil)
                    r-b (http-req r-port "GET" "/__light_bundle.js" {} nil)
                    b-et (get-in b-b [:headers "etag"])
                    r-et (get-in r-b [:headers "etag"])]
                (when (or (not= (:body b-a) (:body r-a))
                          (not (str/includes? (:body b-u) "yo:"))
                          (str/includes? (:body b-u) "hi:")
                          (not (str/includes? (:body b-b) "yo:"))
                          (not (and b-et (str/starts-with? b-et "\"bundle-1-")))
                          (not (and r-et (str/starts-with? r-et "\"bundle-1-"))))
                  (println "FAIL live-reload:"
                           "app-eq=" (= (:body b-a) (:body r-a))
                           "util-yo=" (str/includes? (:body b-u) "yo:")
                           "util-hi=" (str/includes? (:body b-u) "hi:")
                           "bundle-yo=" (str/includes? (:body b-b) "yo:")
                           "b-et=" b-et "r-et=" r-et)
                  (System/exit 1))
                (println (format "PASS %-16s app=%d B (0 diffs), util=%d B, bundle=%d B, etag=%s"
                                 "live-reload"
                                 (count (.getBytes (:body b-a) "UTF-8"))
                                 (count (.getBytes (:body b-u) "UTF-8"))
                                 (count (.getBytes (:body b-b) "UTF-8"))
                                 b-et))))
            (finally
              (.close ^Socket (:sock b-sse))
              (.close ^Socket (:sock r-sse)))))

        ;; POST /repl open -> eval -> close on Blood dev_server
        (let [r-open (http-req b-port "POST" "/repl" {"Content-Type" "application/json"} "{\"op\":\"open\"}")
              r-eval (http-req b-port "POST" "/repl" {"Content-Type" "application/json"} "{\"op\":\"eval\",\"session\":\"s1\",\"code\":\"(+ 20 22)\"}")
              r-close (http-req b-port "POST" "/repl" {"Content-Type" "application/json"} "{\"op\":\"close\",\"session\":\"s1\"}")]
          (when-not (and (str/includes? (:body r-open) "\"session\":\"s1\"")
                         (str/includes? (:body r-eval) "\"value\":\"42\"")
                         (str/starts-with? (:status r-close) "HTTP/1.1 204"))
            (println "FAIL repl-http:" (:body r-open) (:body r-eval) (:body r-close))
            (System/exit 1))
          (println "PASS repl-http        open + eval (+ 20 22) => 42 + close"))))
    (finally
      (when @b-proc (try (p/destroy-tree @b-proc) (catch Exception _)))
      (when @r-proc (try (p/destroy-tree @r-proc) (catch Exception _)))
      (fs/delete-tree tmp))))

(println "\nALL STAGE 6Q-1 ORACLE CHECKS PASSED (0 diffs)!")
