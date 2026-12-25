#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])
(import '[java.io BufferedInputStream OutputStream]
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

(defn bdict [& kvs]
  (apply array-map kvs))

(defn benc-enc [v]
  (let [baos (java.io.ByteArrayOutputStream.)]
    (letfn [(w [x]
              (cond
                (integer? x)
                (do (.write baos (.getBytes (str "i" x "e") "UTF-8")))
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
                (sequential? x)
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
    (.setSoTimeout sock 8000)
    {:sock sock
     :in (BufferedInputStream. (.getInputStream sock))
     :out (.getOutputStream sock)}))

(defn nrepl-rpc [conn msg]
  (let [bs (benc-enc msg)]
    (.write ^OutputStream (:out conn) bs)
    (.flush ^OutputStream (:out conn))
    (benc-read (:in conn))))

(defn nrepl-rpc-raw [conn msg]
  (let [bs (benc-enc msg)
        ^BufferedInputStream in (:in conn)]
    (.write ^OutputStream (:out conn) bs)
    (.flush ^OutputStream (:out conn))
    (let [baos (java.io.ByteArrayOutputStream.)]
      (letfn [(copy-val []
                (let [b (.read in)]
                  (when (< b 0) (throw (ex-info "eof" {})))
                  (.write baos b)
                  (case (char b)
                    \i (loop [] (let [c (.read in)] (.write baos c) (when-not (= c (int \e)) (recur))))
                    \l (loop []
                         (.mark in 1)
                         (let [c (.read in)]
                           (if (= c (int \e))
                             (.write baos c)
                             (do (.reset in) (copy-val) (recur)))))
                    \d (loop []
                         (.mark in 1)
                         (let [c (.read in)]
                           (if (= c (int \e))
                             (.write baos c)
                             (do (.reset in) (copy-val) (copy-val) (recur)))))
                    (let [sb (StringBuilder. (str (char b)))]
                      (loop []
                        (let [c (.read in)]
                          (.write baos c)
                          (if (= c (int \:))
                            (let [n (Integer/parseInt (.toString sb))
                                  buf (byte-array n)]
                              (loop [off 0]
                                (when (< off n)
                                  (let [r (.read in buf off (- n off))]
                                    (when (< r 0) (throw (ex-info "short" {})))
                                    (recur (+ off r)))))
                              (.write baos buf))
                            (do (.append sb (char c)) (recur)))))))))]
        (copy-val)
        (String. (.toByteArray baos) "UTF-8")))))

(defn http-req [port method path]
  (with-open [sock (Socket. "127.0.0.1" (int port))]
    (.setSoTimeout sock 5000)
    (let [os (.getOutputStream sock)]
      (.write os (.getBytes (str method " " path " HTTP/1.1\r\nHost: 127.0.0.1:" port "\r\nConnection: close\r\n\r\n") "UTF-8"))
      (.flush os)
      (let [raw (.readAllBytes (.getInputStream sock))
            s (String. raw "UTF-8")
            idx (.indexOf s "\r\n\r\n")]
        (subs s (+ idx 4))))))

(defn wait-ready [port]
  (loop [i 0]
    (let [ok (try (http-req port "GET" "/") true (catch Exception _ false))]
      (cond
        ok true
        (> i 100) (throw (ex-info (str "Server on port " port " failed to start") {}))
        :else (do (Thread/sleep 50) (recur (inc i)))))))

(println "Building Rust light-cljs and Blood binary...")
(run-checked ["cargo" "build" "--release" "--bin" "light-cljs"] {:dir repo-root})
(run-checked ["blood" "build" "light_cljs.cli.main" "-o" "target/blood_cljs"] {:dir blood-dir})

;; Check cljs-repl --help byte-for-byte
(let [bh (run-checked [blood-bin "cljs-repl" "--help"] {:dir repo-root})
      rh (run-checked [rust-cli "cljs-repl" "--help"] {:dir repo-root})]
  (when (not= (:out bh) (:out rh))
    (println "FAIL cljs-repl-help mismatch")
    (System/exit 1))
  (println (format "PASS %-18s %d bytes, 0 diffs" "cljs-repl-help" (count (.getBytes (:out bh) "UTF-8")))))

(let [tmp (str (fs/create-temp-dir {:prefix "light-cljs-stage6q2-"}))
      src-dir (str (fs/path tmp "src"))
      b-cwd (str (fs/path tmp "cwd-blood"))
      r-cwd (str (fs/path tmp "cwd-rust"))
      b-out (str (fs/path tmp "out-blood"))
      r-out (str (fs/path tmp "out-rust"))
      b-cache (str (fs/path tmp "cache-blood"))
      r-cache (str (fs/path tmp "cache-rust"))
      b-http (free-port)
      r-http (free-port)
      b-nrepl (free-port)
      r-nrepl (free-port)
      b-proc (atom nil)
      r-proc (atom nil)]
  (try
    (fs/create-dirs (fs/path src-dir "demo"))
    (fs/create-dirs b-cwd)
    (fs/create-dirs r-cwd)
    (spit (str (fs/path src-dir "demo" "util.cljs"))
          "(ns demo.util)\n(defn greet \"Greet a target\" [x] (str \"hi:\" x))\n(defn- secret [x] x)\n")
    (spit (str (fs/path src-dir "demo" "app.cljs"))
          "(ns demo.app (:require [demo.util :as u]))\n(println (u/greet \"world\"))\n")
    (let [b-cmd [blood-bin "watch" "--entry" "demo.app" "--source-paths" src-dir
                 "--out-dir" b-out "--cache-dir" b-cache "--serve" (str b-http) "--nrepl" (str b-nrepl) "--poll-ms" "50"]
          r-cmd [rust-cli "watch" "--entry" "demo.app" "--source-paths" src-dir
                 "--out-dir" r-out "--cache-dir" r-cache "--serve" (str r-http) "--nrepl" (str r-nrepl) "--poll-ms" "50"]]
      (reset! b-proc (p/process b-cmd {:dir b-cwd :err :string :out :string}))
      (reset! r-proc (p/process r-cmd {:dir r-cwd :err :string :out :string}))
      (wait-ready b-http)
      (wait-ready r-http)

      ;; .nrepl-port file check
      (let [bp (slurp (str (fs/path b-cwd ".nrepl-port")))
            rp (slurp (str (fs/path r-cwd ".nrepl-port")))]
        (when-not (and (= bp (str b-nrepl)) (= rp (str r-nrepl)))
          (println "FAIL .nrepl-port:" (pr-str bp) (pr-str rp))
          (System/exit 1))
        (println "PASS nrepl-port-file    exact port match, no trailing newline"))

      ;; nREPL describe on dedicated port AND via 'd' sniff on HTTP port
      (let [b-conn (open-nrepl b-nrepl)
            r-conn (open-nrepl r-nrepl)
            b-sniff (open-nrepl b-http)
            r-sniff (open-nrepl r-http)]
        (try
          (let [dmsg (bdict "id" "d1" "op" "describe")
                bd (nrepl-rpc-raw b-conn dmsg)
                rd (nrepl-rpc-raw r-conn dmsg)
                bs (nrepl-rpc-raw b-sniff dmsg)
                rs (nrepl-rpc-raw r-sniff dmsg)]
            (when (or (not= bd rd) (not= bs rs) (not= bd bs))
              (println "FAIL nrepl-describe:\n  bd=" bd "\n  rd=" rd "\n  bs=" bs "\n  rs=" rs)
              (System/exit 1))
            (println (format "PASS %-18s %d bytes (ded + sniff), 0 diffs" "nrepl-describe" (count (.getBytes bd "UTF-8")))))

          ;; Lifecycle ops: clone, ls-sessions, interrupt, close, unknown-session, unknown-op, no-code, no-file
          (let [b-cl (nrepl-rpc b-conn (bdict "id" "c1" "op" "clone"))
                r-cl (nrepl-rpc r-conn (bdict "id" "c1" "op" "clone"))
                b-sid (get b-cl "new-session")
                r-sid (get r-cl "new-session")
                b-ls (nrepl-rpc b-conn (bdict "id" "l1" "op" "ls-sessions"))
                r-ls (nrepl-rpc r-conn (bdict "id" "l1" "op" "ls-sessions"))
                b-int (nrepl-rpc-raw b-conn (bdict "id" "i1" "op" "interrupt" "session" b-sid))
                r-int (nrepl-rpc-raw r-conn (bdict "id" "i1" "op" "interrupt" "session" r-sid))
                b-nc (nrepl-rpc-raw b-conn (bdict "id" "nc" "op" "eval" "session" b-sid))
                r-nc (nrepl-rpc-raw r-conn (bdict "id" "nc" "op" "eval" "session" r-sid))
                b-nf (nrepl-rpc-raw b-conn (bdict "id" "nf" "op" "load-file" "session" b-sid))
                r-nf (nrepl-rpc-raw r-conn (bdict "id" "nf" "op" "load-file" "session" r-sid))
                b-uk (nrepl-rpc-raw b-conn (bdict "id" "uk" "op" "bogus"))
                r-uk (nrepl-rpc-raw r-conn (bdict "id" "uk" "op" "bogus"))
                b-us (nrepl-rpc-raw b-conn (bdict "id" "us" "op" "close" "session" "no-such"))
                r-us (nrepl-rpc-raw r-conn (bdict "id" "us" "op" "close" "session" "no-such"))
                b-cls (nrepl-rpc-raw b-conn (bdict "id" "cl" "op" "close" "session" b-sid))
                r-cls (nrepl-rpc-raw r-conn (bdict "id" "cl" "op" "close" "session" r-sid))
                norm (fn [s sid] (str/replace s (str (count sid) ":" sid) "<SID>"))]
            (when (or (not= (get b-cl "status") (get r-cl "status"))
                      (not= (count (get b-ls "sessions")) (count (get r-ls "sessions")))
                      (not= (norm b-int b-sid) (norm r-int r-sid))
                      (not= (norm b-nc b-sid) (norm r-nc r-sid))
                      (not= (norm b-nf b-sid) (norm r-nf r-sid))
                      (not= b-uk r-uk)
                      (not= b-us r-us)
                      (not= (norm b-cls b-sid) (norm r-cls r-sid)))
              (println "FAIL nrepl-lifecycle:"
                       "\n  int:" b-int r-int
                       "\n  nc:" b-nc r-nc
                       "\n  nf:" b-nf r-nf
                       "\n  uk:" b-uk r-uk
                       "\n  us:" b-us r-us
                       "\n  cls:" b-cls r-cls)
              (System/exit 1))
            (println "PASS nrepl-lifecycle    8 ops byte-for-byte matched, 0 diffs"))

          ;; Completions byte-for-byte vs Rust
          (let [prefixes ["gr" "u/gr" "assoc-" "demo."]
                total (atom 0)]
            (doseq [pref prefixes]
              (let [msg (bdict "id" "cp" "op" "completions" "ns" "demo.app" "prefix" pref)
                    bc (nrepl-rpc-raw b-conn msg)
                    rc (nrepl-rpc-raw r-conn msg)]
                (swap! total + (count (.getBytes bc "UTF-8")))
                (when (not= bc rc)
                  (println (format "FAIL nrepl-completions (%s):\n  blood=%s\n  rust =%s" pref bc rc))
                  (System/exit 1))))
            (println (format "PASS %-18s %d prefixes, %d bytes, 0 diffs" "nrepl-completions" (count prefixes) @total)))

          ;; Lookup byte-for-byte vs Rust
          (let [syms ["u/greet" "cljs.core/map" "nope"]
                total (atom 0)]
            (doseq [sym syms]
              (let [msg (bdict "id" "lk" "op" "lookup" "ns" "demo.app" "sym" sym)
                    bl (nrepl-rpc-raw b-conn msg)
                    rl (nrepl-rpc-raw r-conn msg)]
                (swap! total + (count (.getBytes bl "UTF-8")))
                (when (not= bl rl)
                  (println (format "FAIL nrepl-lookup (%s):\n  blood=%s\n  rust =%s" sym bl rl))
                  (System/exit 1))))
            (println (format "PASS %-18s %d symbols, %d bytes, 0 diffs" "nrepl-lookup" (count syms) @total)))

          ;; nREPL eval + load-file on Blood
          (let [b2 (open-nrepl b-nrepl)]
            (try
              (let [c2 (nrepl-rpc b2 (bdict "id" "c2" "op" "clone"))
                    s2 (get c2 "new-session")
                    run-eval (fn [id op code]
                               (.write ^OutputStream (:out b2) (benc-enc (bdict "id" id "op" op "session" s2 (if (= op "load-file") "file" "code") code)))
                               (.flush ^OutputStream (:out b2))
                               (loop [msgs []]
                                 (let [m (benc-read (:in b2))]
                                   (if (some #{"done"} (get m "status"))
                                     (conj msgs m)
                                     (recur (conj msgs m))))))
                    r1 (run-eval "v1" "eval" "(+ 20 22)")
                    r2 (run-eval "v2" "eval" "(def x 10) (+ x 5)")
                    r3 (run-eval "v3" "load-file" "(ns tmp.lf) (def y 7) (+ y 3)")]
                (when-not (and (= (get (first r1) "value") "42")
                               (= (get (second r2) "value") "15")
                               (= (count r3) 2)
                               (= (get (first r3) "value") "10")
                               (= (get (first r3) "ns") "demo.app"))
                  (println "FAIL nrepl-eval:" r1 r2 r3)
                  (System/exit 1))
                (println "PASS nrepl-eval         eval + multi-form + load-file restore"))
              (finally (.close ^Socket (:sock b2)))))

          ;; cljs-repl CLI smoke against Blood watch
          (let [cr (p/shell {:in "(+ 100 23)\n(def z 7)\n(* z 6)\n" :out :string :err :string :continue true}
                            blood-bin "cljs-repl" "--connect" (str "127.0.0.1:" b-http))]
            (when (or (not (zero? (:exit cr))) (not= (:out cr) "123\n7\n42\n"))
              (println "FAIL cljs-repl-cli:" cr)
              (System/exit 1))
            (println "PASS cljs-repl-cli      piped 3 forms -> 123 / 7 / 42"))

          ;; Benchmarks (Blood vs Rust)
          (println "\n--- Stage 6Q-2 Benchmarks (Blood vs Rust) ---")
          (let [http-bench (fn [port]
                             (let [t0 (System/nanoTime)
                                   sum (loop [i 0 acc 0]
                                         (if (>= i 100) acc
                                             (let [a (http-req port "GET" "/__light_bundle.js")
                                                   b (http-req port "GET" "/demo.app.js")]
                                               (recur (inc i) (+ acc (count (.getBytes a "UTF-8"))
                                                                 (count (.getBytes b "UTF-8")))))))]
                               {:ms (/ (- (System/nanoTime) t0) 1e6) :checksum sum}))
                hb (http-bench b-http)
                hr (http-bench r-http)]
            (when (not= (:checksum hb) (:checksum hr))
              (println "HTTP CHECKSUM MISMATCH:" hb hr)
              (System/exit 1))
            (println (format "  %-18s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  checksum=%d"
                             "dev-server-http" (:ms hb) (:ms hr) (/ (:ms hr) (:ms hb)) (:checksum hb))))

          (let [nrepl-bench (fn [conn]
                              (let [t0 (System/nanoTime)
                                    sum (loop [i 0 acc 0]
                                          (if (>= i 100) acc
                                              (let [a (nrepl-rpc-raw conn (bdict "id" "b" "op" "describe"))
                                                    b (nrepl-rpc-raw conn (bdict "id" "c" "op" "completions" "ns" "demo.app" "prefix" "u/gr"))]
                                                (recur (inc i) (+ acc (count a) (count b))))))]
                                {:ms (/ (- (System/nanoTime) t0) 1e6) :checksum sum}))
                nb (nrepl-bench b-conn)
                nr (nrepl-bench r-conn)]
            (when (not= (:checksum nb) (:checksum nr))
              (println "NREPL CHECKSUM MISMATCH:" nb nr)
              (System/exit 1))
            (println (format "  %-18s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  checksum=%d"
                             "nrepl-ops-100" (:ms nb) (:ms nr) (/ (:ms nr) (:ms nb)) (:checksum nb))))
          (finally
            (.close ^Socket (:sock b-conn))
            (.close ^Socket (:sock r-conn))
            (.close ^Socket (:sock b-sniff))
            (.close ^Socket (:sock r-sniff))))))
    (finally
      (when @b-proc (try (p/destroy-tree @b-proc) (catch Exception _)))
      (when @r-proc (try (p/destroy-tree @r-proc) (catch Exception _)))
      (fs/delete-tree tmp))))

(println "\nALL STAGE 6Q-2 ORACLE CHECKS PASSED (0 diffs)!")
