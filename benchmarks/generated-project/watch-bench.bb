#!/usr/bin/env bb
;; Live watch-mode correctness & latency monitoring harness.
;;
;; Launches `light-cljs watch bench` as a live daemon, optionally connects a
;; persistent Node.js hot-reload client via the dev server's SSE `/events`
;; stream, replays every mutation in `watch-stream.edn` (leaf/mid/hub edits,
;; .cljc macro salt changes, protocol/defmethod/^:const edits, new helpers,
;; multi-file bursts, reverts, no-op comments, and optional syntax-error +
;; recovery), and verifies on EVERY step:
;;   1. Live in-memory hot-reload output matches oracle.bb's exact expected answers
;;   2. Fresh disk ESM import (`out/light/index.mjs`) matches exact expected answers
;;   3. Watcher detects & reports syntax errors without crashing, then recovers
;;   4. Exact rebuild delays (detect overhead, compiler ms, end-to-end watch ms,
;;      live hot-reload delivery ms) and watcher RSS trajectory (start/peak/end MB)
;;
;; Restores every mutated file on completion, failure, or Ctrl-C.
;;
;; Usage:
;;   bb watch-bench.bb [PROJECT-DIR] --light /path/to/light-cljs [OPTIONS]
(ns generated-project.watch-bench
  (:require [babashka.fs :as fs]
            [babashka.process :as process]
            [cheshire.core :as json]
            [clojure.edn :as edn]
            [clojure.string :as str])
  (:import [java.io BufferedReader InputStreamReader OutputStreamWriter]
           [java.util.concurrent LinkedBlockingQueue TimeUnit]))

(def usage
  "Usage: bb watch-bench.bb [PROJECT-DIR] --light BINARY [OPTIONS]
  --light BINARY       Path to light-cljs binary (required)
  --node BINARY        Path to node binary (default: node)
  --poll-ms N          Watch poll interval in ms (default: 25)
  --pacing-ms N        Pause between steps in ms (default: 40)
  --timeout-ms N       Max wait per step in ms (default: 15000)
  --max-steps N        Cap number of steps executed from watch-stream.edn
  --verify-disk MODE   every (default), sample (every 4th + last), or none
  --no-live              Disable persistent Node SSE hot-reload client (disk-only)
  --no-reload-dependents Omit --reload-dependents (default: enabled for live protocol/record reloads)
  --stats                Pass --stats to light-cljs watch
  --out FILE           Write detailed EDN report to FILE
  --help               Show this help")

(defn parse-args [args]
  (loop [[a & more] args
         opts {:dir (str (fs/parent (fs/absolutize *file*)))
               :node "node" :poll-ms 25 :pacing-ms 40 :timeout-ms 15000
               :verify-disk "every" :live true :reload-dependents true
               :stats false :max-steps nil :out nil}]
    (cond
      (nil? a) (do (when-not (:light opts) (throw (ex-info (str "--light is required\n" usage) {})))
                   opts)
      (= a "--help") {:help true}
      (= a "--no-live") (recur more (assoc opts :live false))
      (= a "--reload-dependents") (recur more (assoc opts :reload-dependents true))
      (= a "--no-reload-dependents") (recur more (assoc opts :reload-dependents false))
      (= a "--stats") (recur more (assoc opts :stats true))
      (= a "--light") (recur (rest more) (assoc opts :light (str (fs/absolutize (first more)))))
      (= a "--node") (recur (rest more) (assoc opts :node (first more)))
      (= a "--poll-ms") (recur (rest more) (assoc opts :poll-ms (parse-long (first more))))
      (= a "--pacing-ms") (recur (rest more) (assoc opts :pacing-ms (parse-long (first more))))
      (= a "--timeout-ms") (recur (rest more) (assoc opts :timeout-ms (parse-long (first more))))
      (= a "--max-steps") (recur (rest more) (assoc opts :max-steps (parse-long (first more))))
      (= a "--verify-disk") (let [v (first more)]
                              (when-not (#{"every" "sample" "none"} v)
                                (throw (ex-info "--verify-disk must be every, sample, or none" {})))
                              (recur (rest more) (assoc opts :verify-disk v)))
      (= a "--out") (recur (rest more) (assoc opts :out (str (fs/absolutize (first more)))))
      (str/starts-with? a "-") (throw (ex-info (str "Unknown option: " a "\n" usage) {}))
      :else (recur more (assoc opts :dir (str (fs/absolutize a)))))))

(defn process-rss-mb [pid]
  (try
    (let [{:keys [exit out]} (process/sh "ps" "-o" "rss=" "-p" (str pid))]
      (when (zero? exit)
        (when-let [kb (parse-long (str/trim out))]
          (/ (double kb) 1024.0))))
    (catch Exception _ nil)))

(defn median [xs]
  (when (seq xs)
    (let [v (vec (sort xs)) n (count v) h (quot n 2)]
      (if (odd? n) (double (v h)) (/ (+ (double (v (dec h))) (double (v h))) 2.0)))))

(defn percentile [xs p]
  (when (seq xs)
    (let [v (vec (sort xs))
          idx (min (dec (count v)) (long (Math/floor (* (/ p 100.0) (dec (count v))))))]
      (double (v idx)))))

(defn atomic-write! [dir target-path ^String content]
  (let [tmp (fs/path dir ".watch-bench-edit.tmp")
        dst (fs/path dir target-path)]
    (spit (str tmp) content)
    (fs/move tmp dst {:replace-existing true :atomic-move true})))

(defn apply-step-edits! [dir edits burst-gap-ms]
  ;; Group edits by path preserving first-seen path order so multiple edits to
  ;; the same file (e.g. error-recovery: fix syntax error + mutate kernel) land
  ;; in a single atomic rename rather than two racing saves.
  (let [path-order (vec (distinct (map :path edits)))
        by-path (group-by :path edits)]
    (doseq [[pi p] (map-indexed vector path-order)]
      (when (and (pos? pi) burst-gap-ms (pos? burst-gap-ms))
        (Thread/sleep burst-gap-ms))
      (let [fp (str (fs/path dir p))
            eds (get by-path p)
            final-content
            (reduce (fn [src {:keys [op find replace append content]}]
                      (case op
                        :write content
                        :append (str src append)
                        :replace (let [updated (str/replace-first src find replace)]
                                   (when (= updated src)
                                     (throw (ex-info "Watch edit target not found"
                                                     {:path p :find (subs find 0 (min 120 (count find)))})))
                                   updated)))
                    (if (= :write (:op (first eds))) "" (slurp fp))
                    eds)]
        (atomic-write! dir p final-content)))))

(defn parse-watch-line [line ts-ns]
  (cond
    (str/blank? line) nil
    (str/starts-with? line "light-cljs - config:") {:type :info :line line :ts-ns ts-ns}
    (re-find #"built \S+ \((\d+) namespaces\) into .+ in (\d+) ms; watching every (\d+) ms" line)
    (let [[_ nss ms poll] (re-find #"built \S+ \((\d+) namespaces\) into .+ in (\d+) ms; watching every (\d+) ms" line)]
      {:type :ready :ns-count (parse-long nss) :compiler-ms (parse-long ms) :poll-ms (parse-long poll) :line line :ts-ns ts-ns})
    (re-find #"serving .+ at (http://[^\s]+)" line)
    (let [[_ url] (re-find #"serving .+ at (http://[^\s]+)" line)]
      {:type :serving :url url :line line :ts-ns ts-ns})
    (re-find #"recompiled (.+) in (\d+) ms" line)
    (let [[_ names ms] (re-find #"recompiled (.+) in (\d+) ms" line)
          cnt (if (= (str/trim names) "nothing") 0 (count (str/split names #",\s*")))]
      {:type :recompiled :names names :ns-count cnt :compiler-ms (parse-long ms) :line line :ts-ns ts-ns})
    (re-find #"live .+ value-roots=(\d+)" line)
    {:type :stats :line line :ts-ns ts-ns}
    :else
    {:type :error :line line :ts-ns ts-ns}))

(defn start-line-reader! [stream ^LinkedBlockingQueue q parser]
  (let [t (Thread.
           ^Runnable
           (fn []
             (try
               (with-open [rdr (BufferedReader. (InputStreamReader. stream "UTF-8"))]
                 (loop []
                   (when-let [line (.readLine rdr)]
                     (let [ts (System/nanoTime)]
                       (when-let [ev (parser line ts)]
                         (.offer q ev)))
                     (recur))))
               (catch Exception _ nil)
               (finally
                 (.offer q {:type :eof :ts-ns (System/nanoTime)})))))]
    (.setDaemon t true)
    (.start t)
    t))

(defn poll-until
  "Poll LinkedBlockingQueue Q until (pred ev) returns truthy or timeout-ms elapses."
  [^LinkedBlockingQueue q timeout-ms pred]
  (let [deadline (+ (System/nanoTime) (* (long timeout-ms) 1000000))]
    (loop [seen []]
      (let [rem-ms (quot (- deadline (System/nanoTime)) 1000000)]
        (if (<= rem-ms 0)
          {:timeout true :seen seen}
          (let [ev (.poll q rem-ms TimeUnit/MILLISECONDS)]
            (cond
              (nil? ev) {:timeout true :seen seen}
              (= :eof (:type ev)) {:eof true :seen seen}
              (pred ev) {:event ev :seen seen}
              :else (recur (conj seen ev)))))))))

(defn drain-queue! [^LinkedBlockingQueue q quiet-ms]
  (loop [acc []]
    (if-let [ev (.poll q quiet-ms TimeUnit/MILLISECONDS)]
      (if (= :eof (:type ev))
        acc
        (recur (conj acc ev)))
      acc)))

(defn verify-disk-node [node dir inputs]
  (let [script (str "import main from './out/light/index.mjs';\n"
                    "const inputs = " (json/generate-string inputs) ";\n"
                    "const results = {};\n"
                    "const origLog = console.log;\n"
                    "for (const [inp, iters] of inputs) {\n"
                    "  const cap = [];\n"
                    "  console.log = (...a) => cap.push(a.join(' '));\n"
                    "  try { main(String(inp), String(iters)); } finally { console.log = origLog; }\n"
                    "  results[inp + ',' + iters] = cap.join('\\n').trim();\n"
                    "}\n"
                    "process.stdout.write(JSON.stringify(results) + '\\n');\n")
        res (process/sh {:dir dir} node "--input-type=module" "-e" script)]
    (if (zero? (:exit res))
      {:ok true :results (into (sorted-map) (for [[k v] (json/parse-string (str/trim (:out res)))] [k (parse-long v)]))}
      {:ok false :err (str (:err res) "\n" (:out res))})))

(def live-client-js
  "import readline from 'node:readline';
const [, indexUrl, eventsUrl, inputsJson] = process.argv;
const inputs = JSON.parse(inputsJson);
const emit = (obj) => process.stdout.write('@@WATCH_CLIENT@@' + JSON.stringify(obj) + '\\n');
const origLog = console.log;

await import(indexUrl);
const dev = globalThis.__lightDev;

function evalAll() {
  const results = {};
  const mainFn = dev.roots['workload.main/main'];
  for (const [inp, iters] of inputs) {
    const cap = [];
    console.log = (...a) => cap.push(a.join(' '));
    try { mainFn(String(inp), String(iters)); } finally { console.log = origLog; }
    results[inp + ',' + iters] = cap.join('\\n').trim();
  }
  const readAtom = name => dev.roots[name] ? dev.runtime.core.deref(dev.roots[name]) : null;
  return { results, reloadSeq: readAtom('workload.main/reload-seq'),
           bootCount: readAtom('workload.boot/boot-count') };
}

emit({ type: 'init', ...evalAll() });

const conn = dev.connect(eventsUrl, {
  log() {},
  onHandled(msg, err) {
    if (msg.op === 'hello') {
      emit({ type: 'hello' });
    } else if (msg.op === 'load' && !msg.replay) {
      let ev = null;
      let evalErr = err ? String(err?.stack || err) : null;
      if (!evalErr) {
        try { ev = evalAll(); } catch (e) { evalErr = String(e?.stack || e); }
      }
      emit({
        type: 'load',
        step: msg.step,
        units: (msg.units || []).map(u => u.namespace),
        results: ev?.results || null,
        reloadSeq: ev?.reloadSeq ?? null,
        bootCount: ev?.bootCount ?? null,
        error: evalErr,
      });
    } else if (msg.op === 'reload-page') {
      emit({ type: 'reload-page' });
    } else if (msg.op === 'error') {
      emit({ type: 'error', message: msg.message || '' });
    }
  },
});

const rl = readline.createInterface({ input: process.stdin });
rl.on('line', (line) => {
  try {
    const cmd = JSON.parse(line);
    if (cmd.cmd === 'eval') {
      emit({ type: 'eval', id: cmd.id, ...evalAll() });
    } else if (cmd.cmd === 'close') {
      conn.close();
      process.exit(0);
    }
  } catch (e) {
    emit({ type: 'cmd-error', error: String(e) });
  }
});
")

(defn start-live-client! [node dir events-url inputs]
  (let [index-url (str (.toUri (fs/path dir "out/light/index.mjs")))
        proc (process/process {:dir dir :in :stream :out :stream :err :stream}
                              node "--input-type=module" "-e" live-client-js
                              index-url events-url (json/generate-string inputs))
        q (LinkedBlockingQueue.)
        parse-client (fn [line ts]
                       (when (str/starts-with? line "@@WATCH_CLIENT@@")
                         (assoc (json/parse-string (subs line 16) true) :ts-ns ts)))
        _ (start-line-reader! (:out proc) q parse-client)
        err-q (LinkedBlockingQueue.)
        _ (start-line-reader! (:err proc) err-q (fn [line ts] {:type :stderr :line line :ts-ns ts}))
        in-w (OutputStreamWriter. (:in proc) "UTF-8")]
    {:proc proc :q q :err-q err-q
     :send! (fn [m]
              (.write in-w (str (json/generate-string m) "\n"))
              (.flush in-w))
     :close! (fn []
               (try (.write in-w "{\"cmd\":\"close\"}\n") (.flush in-w) (catch Exception _ nil))
               (try (process/destroy proc) (catch Exception _ nil)))}))

(defn parse-results-map [m]
  (when (map? m)
    (into (sorted-map) (for [[k v] m] [(name k) (parse-long (str v))]))))

(defn expected-reader-error?
  "The generated broken form ends inside an unclosed parameter vector.
  A timeout, failed checksum, unrelated compile error, or crashed watcher
  is never a successful broken watch edit."
  [{:keys [event lines alive? error]}]
  (let [text (or error
                 (str/join "\n" (keep identity (cons (:line event) lines))))]
    (and (not= false alive?)
         (or (nil? event) (= :error (:type event)))
         (boolean (re-find #"(?i)(?:\bread/eof\b|EOF while reading|unexpected end of (?:input|file))"
                           (or text ""))))))

(defn lifecycle-error [stream boot? expected-seq event]
  (cond
    (= "reload-page" (:type event)) "Unexpected reload-page instead of hot reload"
    (:error event) (:error event)
    (= "error" (:type event)) (:message event)
    (and (:has-lifecycle-hooks? stream) (not= expected-seq (:reloadSeq event)))
    (str "Expected reload-seq " expected-seq ", got " (pr-str (:reloadSeq event)))
    (and boot? (not= 1 (:bootCount event)))
    (str "Expected boot-count 1, got " (pr-str (:bootCount event)))))

(defn eval-live! [client idx timeout-ms]
  ((:send! client) {:cmd "eval" :id idx})
  (:event (poll-until (:q client) timeout-ms
                      #(or (#{"reload-page" "cmd-error" "load"} (:type %))
                           (and (= "eval" (:type %)) (= idx (:id %)))))))

(defn main [args]
  (let [opts (parse-args args)]
    (when (:help opts) (println usage) (System/exit 0))
    (let [{:keys [dir light node poll-ms pacing-ms timeout-ms max-steps
                  verify-disk live reload-dependents stats out]} opts
          stream-file (fs/file dir "watch-stream.edn")]
      (when-not (fs/exists? stream-file)
        (throw (ex-info (str "Missing watch-stream.edn in " dir " (generate with --watch-steps N or --preset watch-chaos)") {})))
      (let [stream (edn/read-string (slurp stream-file))
            inputs (:inputs stream)
            init-exp (:initial-expected stream)
            boot? (fs/exists? (fs/path dir "src/workload/boot.cljs"))
            expected-seq (atom 0)
            all-steps (:steps stream)
            steps (if max-steps (vec (take max-steps all-steps)) all-steps)
            touched (distinct (mapcat #(map :path (:edits %)) steps))
            originals (into {} (for [p touched :let [fp (fs/path dir p)]]
                                 [p {:bytes (fs/read-all-bytes fp)
                                     :mtime (fs/last-modified-time fp)}]))
            restore! (fn []
                       (doseq [[p {:keys [bytes mtime]}] originals :let [fp (fs/path dir p)]]
                         (fs/write-bytes fp bytes)
                         (fs/set-last-modified-time fp mtime)))
            watch-proc-a (atom nil)
            client-a (atom nil)
            cleanup! (fn []
                       (when-let [c @client-a] ((:close! c)))
                       (when-let [wp @watch-proc-a]
                         (try (process/destroy wp) (catch Exception _ nil))
                         (try (process/destroy-tree wp) (catch Exception _ nil)))
                       (fs/delete-if-exists (fs/path dir ".watch-bench-edit.tmp"))
                       (restore!))
            hook (Thread. ^Runnable cleanup!)]
        (.addShutdownHook (Runtime/getRuntime) hook)
        (try
          (let [cmd (cond-> [light "watch" "bench" "--poll-ms" (str poll-ms)]
                      live (into ["--serve" "0" "--no-nrepl"])
                      reload-dependents (conj "--reload-dependents")
                      stats (conj "--stats"))
                wp (apply process/process {:dir dir :out :stream :err :stream} cmd)
                _ (reset! watch-proc-a wp)
                pid (.pid ^Process (:proc wp))
                wq (LinkedBlockingQueue.)
                _ (start-line-reader! (:err wp) wq parse-watch-line)
                _ (start-line-reader! (:out wp) wq parse-watch-line)
                ;; Wait for initial build completion.
                init-res (poll-until wq (max 30000 timeout-ms) #(= :ready (:type %)))
                _ (when-not (:event init-res)
                    (throw (ex-info "Watch failed to complete initial build" init-res)))
                init-ev (:event init-res)
                ;; If --live, wait for serving URL and connect persistent Node SSE client.
                serve-url (when live
                            (or (some #(when (= :serving (:type %)) (:url %)) (:seen init-res))
                                (let [sr (poll-until wq 5000 #(= :serving (:type %)))]
                                  (or (:url (:event sr))
                                      (throw (ex-info "Watch did not print dev server URL" sr))))))
                client (when live
                         (let [c (start-live-client! node dir (str serve-url "events") inputs)
                               _ (reset! client-a c)
                               ir (poll-until (:q c) timeout-ms #(= "init" (:type %)))
                               _ (when-not (:event ir)
                                   (throw (ex-info "Live Node client failed to initialize"
                                                   (assoc ir :stderr (drain-queue! (:err-q c) 100)))))
                               got-init (parse-results-map (:results (:event ir)))
                               _ (when-let [err (lifecycle-error stream boot? 0 (:event ir))]
                                   (throw (ex-info err (:event ir))))
                               _ (when (not= got-init init-exp)
                                   (throw (ex-info "Initial live watch output mismatches oracle"
                                                   {:expected init-exp :got got-init})))
                               hr (poll-until (:q c) timeout-ms #(= "hello" (:type %)))
                               _ (when-not (:event hr)
                                   (throw (ex-info "Live Node client did not receive SSE hello" hr)))]
                           c))
                ;; Verify initial disk output too.
                _ (when (not= verify-disk "none")
                    (let [dr (verify-disk-node node dir inputs)]
                      (when (or (not (:ok dr)) (not= (:results dr) init-exp))
                        (throw (ex-info "Initial disk watch output mismatches oracle"
                                        {:expected init-exp :disk dr})))))
                start-rss (process-rss-mb pid)
                _ (do
                    (println (format "Watch harness (%s, %d steps, poll=%dms, live-sse=%s, disk=%s)"
                                     (:hunt-code stream) (count steps) poll-ms (boolean live) verify-disk))
                    (println (format "  initial build: %d ms (%d namespaces, rss=%.1f MB) — oracle OK (%s)"
                                     (:compiler-ms init-ev) (:ns-count init-ev) (or start-rss 0.0)
                                     (get init-exp "42,1")))
                    (flush))
                step-results (atom [])
                failures (atom [])]
            ;; Execute every mutation step in the stream.
            (doseq [[idx step] (map-indexed vector steps)]
              (when (pos? pacing-ms) (Thread/sleep pacing-ms))
              (drain-queue! wq 10)
              (when client
                (doseq [event (drain-queue! (:q client) 5)]
                  (when (= "reload-page" (:type event))
                    (throw (ex-info "Unexpected reload-page between edits" {:step idx})))))
              (let [{:keys [tier expect-error edits expected burst-gap-ms desc]} step
                    distinct-paths (count (distinct (map :path edits)))
                    _ (apply-step-edits! dir edits burst-gap-ms)
                    t-write (System/nanoTime)]
                (if expect-error
                  ;; Expect compile/syntax error without crashing watcher.
                  (let [er (poll-until wq timeout-ms #(#{:error :recompiled} (:type %)))
                        ev (:event er)
                        total-ms (when ev (/ (- (:ts-ns ev) t-write) 1e6))
                        ;; Drain trailing lines of multi-line diagnostic.
                        trailing (drain-queue! wq 80)
                        err-lines (vec (keep :line (cons ev trailing)))
                        ;; An invalid edit must leave the last good program and hook state intact.
                        snapshot (when client (eval-live! client idx timeout-ms))
                        live-got (parse-results-map (:results snapshot))
                        live-err (when client (lifecycle-error stream boot? @expected-seq snapshot))
                        live-ok? (or (not client) (and (= "eval" (:type snapshot)) (nil? live-err)
                                                       (= expected live-got)))
                        rss (process-rss-mb pid)
                        alive? (.isAlive ^Process (:proc wp))
                        reader-err? (and (some? ev)
                                         (expected-reader-error? {:event ev :lines (map :line trailing) :alive? alive?}))
                        ok? (and live-ok? reader-err?)
                        rec {:step idx :tier tier :expect-error true :ok ok?
                             :live-ok live-ok? :live-got live-got :expected expected :live-err live-err
                             :error-lines err-lines
                             :reload-seq (:reloadSeq snapshot) :boot-count (:bootCount snapshot)
                             :total-ms total-ms :rss-mb rss :desc desc}]
                    (swap! step-results conj rec)
                    (when-not ok?
                      (swap! failures conj (assoc rec :event ev :reason
                                                   (cond live-err live-err
                                                         (not live-ok?) "Last good program unavailable after error"
                                                         (not alive?) "Watcher exited on broken edit"
                                                         :else (str "Expected reader/EOF error diagnostic from live watcher, got: "
                                                                    (pr-str (:line ev)))))))
                    (printf "[%2d/%d] %-17s %s  total=%5.1fms  rss=%5.1fMB  (%s)\n"
                            (inc idx) (count steps) (name tier)
                            (if ok? "ERR-OK  " "ERR-FAIL") (or total-ms -1.0) (or rss 0.0) desc)
                    (flush))
                  ;; Expect clean recompile + exact oracle match!
                  (let [rr (poll-until wq timeout-ms #(#{:recompiled :error} (:type %)))
                        ev (:event rr)]
                    (if (or (nil? ev) (= :error (:type ev)))
                      (let [rec {:step idx :tier tier :ok false :reason (if ev "Unexpected compile error" "Watch timeout")
                                 :event ev :seen (:seen rr) :desc desc}]
                        (swap! step-results conj rec)
                        (swap! failures conj rec)
                        (printf "[%2d/%d] %-17s FAIL (%s): %s\n"
                                (inc idx) (count steps) (name tier) (:reason rec) (or (:line ev) "timeout"))
                        (flush))
                      (let [;; For multi-file bursts, a second recompile can follow if writes straddled a poll tick.
                            [ev hot-ev]
                            (loop [cur-ev ev
                                   cur-hot nil
                                   waits 0]
                              (let [;; Collect live SSE event if client enabled and namespaces were recompiled.
                                    h-ev (if client
                                           (if (pos? (:ns-count cur-ev))
                                             (let [hr (poll-until (:q client) timeout-ms #(#{"load" "reload-page" "error"} (:type %)))]
                                               (:event hr))
                                             (eval-live! client idx timeout-ms))
                                           cur-hot)
                                    seq-no (if (= "load" (:type h-ev)) (swap! expected-seq + 2) @expected-seq)
                                    h-ev (when h-ev (assoc h-ev :error (lifecycle-error stream boot? seq-no h-ev)))
                                    live-got (when (and h-ev (:results h-ev)) (parse-results-map (:results h-ev)))]
                                ;; If this was a multi-file burst and first poll only saw subset of writes,
                                ;; wait briefly for the coalesced/trailing recompile before declaring mismatch.
                                (if (and (> distinct-paths 1) (< waits 3) (nil? (:error h-ev))
                                         (or (and client (not= live-got expected))
                                             (and (not client) (< (:ns-count cur-ev) distinct-paths))))
                                  (let [next-r (poll-until wq (+ (* 4 poll-ms) 400) #(= :recompiled (:type %)))]
                                    (if (:event next-r)
                                      (recur (:event next-r) h-ev (inc waits))
                                      [cur-ev h-ev]))
                                  [cur-ev h-ev])))
                            total-ms (/ (- (:ts-ns ev) t-write) 1e6)
                            comp-ms (double (:compiler-ms ev))
                            detect-ms (max 0.0 (- total-ms comp-ms))
                            hot-ms (when hot-ev (/ (- (:ts-ns hot-ev) t-write) 1e6))
                            live-got (when (and hot-ev (:results hot-ev)) (parse-results-map (:results hot-ev)))
                            live-ok? (or (not client) (and (nil? (:error hot-ev)) (= live-got expected)))
                            run-disk? (case verify-disk
                                        "every" true
                                        "sample" (or (zero? (mod idx 4)) (= idx (dec (count steps))))
                                        "none" false)
                            disk-res (when run-disk? (verify-disk-node node dir inputs))
                            disk-ok? (if run-disk? (and (:ok disk-res) (= (:results disk-res) expected)) true)
                            ok? (and live-ok? disk-ok?)
                            rss (process-rss-mb pid)
                            rec {:step idx :tier tier :expect-error false :ok ok?
                                 :compiler-ms comp-ms :detect-ms detect-ms :total-ms total-ms
                                 :hot-ms hot-ms :ns-count (:ns-count ev) :rss-mb rss
                                 :live-ok live-ok? :disk-ok disk-ok?
                                 :expected expected :live-got live-got :disk-got (:results disk-res)
                                 :live-err (:error hot-ev) :disk-err (:err disk-res)
                                 :reload-seq (:reloadSeq hot-ev) :boot-count (:bootCount hot-ev)
                                 :recompiled (:names ev) :desc desc}]
                        (swap! step-results conj rec)
                        (when-not ok? (swap! failures conj rec))
                        (printf "[%2d/%d] %-17s comp=%4.0fms det=%4.0fms tot=%5.0fms%s ns=%-2d rss=%5.1fMB  live=%s disk=%s\n"
                                (inc idx) (count steps) (name tier) comp-ms detect-ms total-ms
                                (if hot-ms (format " hot=%5.0fms" hot-ms) "")
                                (:ns-count ev) (or rss 0.0)
                                (if-not client "—"
                                  (if (= "reload-page" (:type hot-ev)) "RELOAD-PAGE"
                                    (if live-ok? (str "OK(" (get live-got "42,1") ")")
                                      (str "MISMATCH(got=" (get live-got "42,1") ",exp=" (get expected "42,1") ")"))))
                                (if-not run-disk? "—"
                                  (if disk-ok? (str "OK(" (get (:results disk-res) "42,1") ")")
                                    (str "MISMATCH(got=" (get (:results disk-res) "42,1") ",exp=" (get expected "42,1") ")"))))
                        (flush)))))))
            ;; Summary report
            (let [rows @step-results
                  fails @failures
                  rss-vals (keep :rss-mb rows)
                  peak-rss (when (seq rss-vals) (apply max (cons (or start-rss 0.0) rss-vals)))
                  end-rss (last rss-vals)
                  by-tier (group-by :tier rows)
                  tier-summary
                  (into (sorted-map)
                        (for [[tier trs] (sort-by key by-tier)]
                          (let [tots (keep :total-ms trs)
                                comps (keep :compiler-ms trs)
                                hots (keep :hot-ms trs)
                                nss (keep :ns-count trs)]
                            [tier {:count (count trs)
                                   :passed (count (filter :ok trs))
                                   :comp-med-ms (median comps)
                                   :total-med-ms (median tots)
                                   :total-p95-ms (percentile tots 95)
                                   :total-max-ms (when (seq tots) (apply max tots))
                                   :hot-med-ms (median hots)
                                   :avg-ns (when (seq nss) (/ (double (reduce + nss)) (count nss)))}])))]
              (println "\nWatch Summary by Edit Tier:")
              (println (format "  %-17s %5s %5s %8s %8s %8s %8s %8s %6s"
                               "Tier" "Steps" "Pass" "CompMed" "TotMed" "TotP95" "TotMax" "HotMed" "AvgNS"))
              (doseq [[tier s] tier-summary]
                (let [f #(if % (format "%.1f" %) "—")]
                  (println (format "  %-17s %5d %5d %8s %8s %8s %8s %8s %6s"
                                   (name tier) (:count s) (:passed s)
                                   (f (:comp-med-ms s)) (f (:total-med-ms s))
                                   (f (:total-p95-ms s)) (f (:total-max-ms s))
                                   (f (:hot-med-ms s)) (f (:avg-ns s))))))
              (println (format "\nOverall: %d/%d steps passed | Watch RSS: start=%.1f MB, peak=%.1f MB, end=%.1f MB"
                               (- (count rows) (count fails)) (count rows)
                               (or start-rss 0.0) (or peak-rss 0.0) (or end-rss 0.0)))
              (when out
                (spit out (pr-str {:hunt-code (:hunt-code stream)
                                   :preset (:preset stream)
                                   :poll-ms poll-ms
                                   :live live
                                   :verify-disk verify-disk
                                   :initial-ms (:compiler-ms init-ev)
                                   :rss-mb {:start start-rss :peak peak-rss :end end-rss}
                                   :passed (- (count rows) (count fails))
                                   :total (count rows)
                                   :tiers tier-summary
                                   :failures fails
                                   :steps rows})))
              (when (seq fails)
                (println "\nFAILURES:")
                (doseq [f fails]
                  (println "  step" (:step f) (:tier f) "-" (:desc f)
                           "expected=" (:expected f) "live=" (:live-got f) "disk=" (:disk-got f)
                           (or (:reason f) (:live-err f) (:disk-err f) "")))
                (System/exit 1))))
          (finally
            (cleanup!)
            (try (.removeShutdownHook (Runtime/getRuntime) hook) (catch IllegalStateException _))))))))

(when (= (fs/absolutize *file*)
         (some-> (System/getProperty "babashka.file") fs/absolutize))
  (main *command-line-args*))
