#!/usr/bin/env bb
;; Diagnostic probe for BBP private project snapshots (`FORK` / `RESTORE`) over
;; the `--application` wire protocol.
;;
;; Coverage note: exercises VM-level snapshot capture, restore into two
;; independently prepared workers with private host bindings, lexical closure
;; state, heap/TypedArray/template isolation, explicit GC, and clean boundary
;; rejections using synthetic JS helpers. Does not cover Rust coordinator
;; scheduling, build-wide memory accounting, or compiler build performance.

(require '[babashka.fs :as fs]
         '[babashka.process :as process]
         '[cheshire.core :as json]
         '[clojure.string :as str])

(import '[java.io BufferedInputStream BufferedOutputStream ByteArrayOutputStream])

(def ^:const memory-limit 67108864)
(def ^:const stack-limit 1048576)
(def ^:const max-frame-bytes 67108864)
(def ^:const max-image-bytes 16777216)
(def ^:const max-text-bytes 1048576)
(def ^:const max-header-bytes 256)
(def ^:const max-drops 64)
(def ^:const max-host-hops 16)
(def ^:const io-timeout-ms 15000)

(def usage
  (str "Usage:\n"
       "  bb project-fork.bb RUNNER SERVICE.gsp [--linked LIGHT_CLJS]\n"
       "  bb project-fork.bb --linked LIGHT_CLJS"))

(def ^bytes restore-prefix (.getBytes "RESTORE" "UTF-8"))
(def ^bytes empty-bytes (byte-array 0))

(def prepare-source
  "rt => {
  \"use strict\";
  let count = 10;
  const box = {n: 1};
  const bytes = new Uint8Array(4);
  bytes[1] = 5;
  const tag = () => (xs => xs)`probe`;
  const site = tag();
  __lightDefineCompilerRoot(\"probe/step\", () => {
    let local = 100;
    return (label, delta) => {
      count += delta;
      local += delta;
      box.n += delta;
      bytes[1] += delta;
      const host = __probeHost(label);
      const same = tag() === site ? 1 : 0;
      return `${host}|c=${count}|l=${local}|b=${box.n}|u=${bytes[1]}|t=${same}`;
    };
  }, false);
  return \"prepared\";
}")

(def garbage-source
  "rt => {
  \"use strict\";
  let sum = 0;
  for (let i = 0; i < 400; i++) {
    const obj = {k: \"g\" + i, pair: [i, i + 1]};
    sum += obj.pair[1];
  }
  return sum;
}")

(defn fail! [msg]
  (throw (ex-info msg {})))

(defn kill-worker! [{:keys [proc in-stream out-stream]}]
  (try (.close ^BufferedOutputStream out-stream) (catch Exception _))
  (try (.close ^BufferedInputStream in-stream) (catch Exception _))
  (try
    (when (process/alive? proc)
      (when-not (deref proc 200 nil)
        (process/destroy-tree proc)
        (when (process/alive? proc)
          (.destroyForcibly ^Process (:proc proc)))
        (deref proc 2000 nil)))
    (catch Exception _)))

(defn with-timeout! [worker label f]
  (let [fut (future (f))
        res (try
              (deref fut io-timeout-ms ::timeout)
              (catch java.util.concurrent.ExecutionException e
                (throw (or (.getCause e) e))))]
    (if (= res ::timeout)
      (do (kill-worker! worker)
          (future-cancel fut)
          (fail! (str "Timed out after " io-timeout-ms "ms during " label)))
      res)))

(defn read-header-line [^BufferedInputStream in]
  (let [buf (ByteArrayOutputStream.)]
    (loop [n 0]
      (let [b (.read in)]
        (cond
          (neg? b) (fail! "Unexpected EOF reading BBP response header")
          (= b 10) (let [s (String. (.toByteArray buf) "US-ASCII")]
                     (if (str/ends-with? s "\r") (subs s 0 (dec (count s))) s))
          (>= n max-header-bytes) (fail! "BBP response header exceeded byte bound")
          :else (do (.write buf b) (recur (inc n))))))))

(defn read-reply [^BufferedInputStream in image-cap]
  (let [line (read-header-line in)
        parts (str/split line #" " -1)
        _ (when-not (= 3 (count parts))
            (fail! (str "Malformed BBP response header: " (pr-str line))))
        [tag len-s used-s] parts
        len (when (re-matches #"\d+" len-s) (parse-long len-s))
        used (when (re-matches #"\d+" used-s) (parse-long used-s))]
    (when-not (and len used (<= 0 len) (<= 0 used memory-limit))
      (fail! (str "Invalid BBP header counts: " (pr-str line))))
    (let [bound (if (= tag "FORK") image-cap max-text-bytes)]
      (when (or (> len bound) (and (= tag "FORK") (zero? len)))
        (fail! (str "BBP payload length out of bounds for " tag ": " len " (max " bound ")"))))
    (let [payload (.readNBytes in (int len))]
      (when-not (= len (alength payload))
        (fail! (str "Truncated BBP payload for " tag ": expected " len ", got " (alength payload))))
      (if (= tag "FORK")
        {:tag tag :used used :bytes payload}
        {:tag tag :used used :text (String. payload "UTF-8")}))))

(defn write-frame [^BufferedOutputStream out ^bytes prefix ^bytes payload]
  (let [total (+ (alength prefix) (alength payload))]
    (when-not (<= 1 total max-frame-bytes)
      (fail! (str "Outgoing BBP frame length out of bounds: " total)))
    (.write out (.getBytes (str total "\n") "US-ASCII"))
    (when (pos? (alength prefix)) (.write out prefix))
    (when (pos? (alength payload)) (.write out payload))
    (.flush out)))

(defn exchange!
  [{:keys [in-stream out-stream host-fn label] :as worker}
   ^bytes prefix ^bytes payload
   & {:keys [image-cap] :or {image-cap max-image-bytes}}]
  (with-timeout! worker (str label " exchange")
    (fn []
      (when (pos? (+ (alength prefix) (alength payload)))
        (write-frame out-stream prefix payload))
      (loop [drops 0 hops 0]
        (let [{:keys [tag text] :as reply} (read-reply in-stream image-cap)]
          (case tag
            "DROP"
            (do (when (>= drops max-drops)
                  (fail! (str label " exceeded DROP frame bound")))
                (recur (inc drops) hops))
            "HOST"
            (do (when (>= hops max-host-hops)
                  (fail! (str label " exceeded HOST callback bound")))
                (let [req (json/parse-string text)
                      resp (.getBytes (json/generate-string (host-fn req)) "UTF-8")]
                  (write-frame out-stream empty-bytes resp)
                  (recur drops (inc hops))))
            reply))))))

(defn call-raw! [worker op args]
  (let [payload (.getBytes (json/generate-string ["call" op (vec args)]) "UTF-8")]
    (exchange! worker empty-bytes payload)))

(defn call-ok! [worker op args]
  (let [{:keys [tag text]} (call-raw! worker op args)]
    (when-not (= "OK" tag)
      (fail! (str (:label worker) " " op " failed: " tag " " text)))
    (json/parse-string text)))

(defn eval-immutable! [worker reader-op source]
  (let [id (call-ok! worker "evaluate" [source])
        value (call-ok! worker reader-op [id])]
    (call-ok! worker "release" [id])
    value))

(defn fork! [worker cap]
  (exchange! worker empty-bytes (.getBytes (str "FORK " cap) "US-ASCII") :image-cap cap))

(defn restore! [worker ^bytes image]
  (exchange! worker restore-prefix image))

(defn spawn-worker! [registry mode label]
  (let [cmd (if (= :linked (:kind mode))
              [(:binary mode) "--bbp-session" "--application" (str memory-limit) (str stack-limit)]
              [(:binary mode) "--application" (str memory-limit) (str stack-limit)])
        proc (process/process cmd {:err :inherit :shutdown process/destroy-tree})
        worker {:label label
                :proc proc
                :in-stream (BufferedInputStream. (:out proc))
                :out-stream (BufferedOutputStream. (:in proc))
                :host-fn (fn [req]
                           (when-not (and (sequential? req) (= 3 (count req))
                                          (= "string" (first req)) (= 0 (second req)))
                             (fail! (str label " unexpected HOST request: " (pr-str req))))
                           ["ok" (str label ":" (nth req 2))])}]
    (swap! registry conj worker)
    (let [boot (if (= :linked (:kind mode))
                 (exchange! worker empty-bytes empty-bytes)
                 (exchange! worker empty-bytes (:service-bytes mode)))]
      (when-not (and (= "OK" (:tag boot)) (= "null" (:text boot)))
        (fail! (str label " bootstrap failed: " (pr-str boot)))))
    (call-ok! worker "install" ["__probeHost" 0 true])
    (call-ok! worker "installRegistry" [])
    worker))

(defn step-call [label delta]
  (str "rt => __lightCompilerRoots[\"probe/step\"]("
       (json/generate-string label) ", " delta ")"))

(defn verify-mode! [mode]
  (let [registry (atom [])]
    (try
      (let [donor (spawn-worker! registry mode "donor")
            worker-a (spawn-worker! registry mode "worker-a")
            worker-b (spawn-worker! registry mode "worker-b")]
        (when-not (= "prepared" (eval-immutable! donor "string" prepare-source))
          (fail! "Donor helper preparation returned unexpected result"))

        ;; Rejection 1: tiny capture cap refuses cleanly and keeps donor usable.
        (let [tiny (fork! donor 1)]
          (when-not (and (= "REFUSE" (:tag tiny)) (seq (:text tiny)))
            (fail! (str "Expected REFUSE for tiny cap, got: " (pr-str tiny)))))

        ;; Capture snapshot from prepared donor and restore into two private workers.
        (let [captured (fork! donor max-image-bytes)
              _ (when-not (and (= "FORK" (:tag captured)) (pos? (:used captured)))
                  (fail! (str "Donor capture failed: " (pr-str captured))))
              ^bytes image (:bytes captured)
              r-a (restore! worker-a image)
              r-b (restore! worker-b image)]
          (when-not (and (= "OK" (:tag r-a)) (= "null" (:text r-a)) (pos? (:used r-a)))
            (fail! (str "worker-a restore failed: " (pr-str r-a))))
          (when-not (and (= "OK" (:tag r-b)) (= "null" (:text r-b)) (pos? (:used r-b)))
            (fail! (str "worker-b restore failed: " (pr-str r-b))))

          ;; Verify lexical closure state, private host bindings, and mutation isolation.
          (let [initial [(eval-immutable! worker-a "string" (step-call "go" 1))
                         (eval-immutable! worker-a "string" (step-call "go" 2))
                         (eval-immutable! worker-b "string" (step-call "go" 10))
                         (eval-immutable! donor "string" (step-call "go" 3))]
                expected-initial ["worker-a:go|c=11|l=101|b=2|u=6|t=1"
                                  "worker-a:go|c=13|l=103|b=4|u=8|t=1"
                                  "worker-b:go|c=20|l=110|b=11|u=15|t=1"
                                  "donor:go|c=13|l=103|b=4|u=8|t=1"]]
            (when-not (= initial expected-initial)
              (fail! (str "Isolation mismatch: expected " expected-initial ", got " initial))))

          ;; Allocate unreachable garbage, run explicit GC, and re-verify all three heaps.
          (doseq [w [worker-a worker-b donor]]
            (when-not (= 80200 (eval-immutable! w "number" garbage-source))
              (fail! (str (:label w) " garbage workload mismatch")))
            (call-ok! w "collect" []))
          (let [after-gc [(eval-immutable! worker-a "string" (step-call "gc" 1))
                          (eval-immutable! worker-b "string" (step-call "gc" 1))
                          (eval-immutable! donor "string" (step-call "gc" 1))]
                expected-gc ["worker-a:gc|c=14|l=104|b=5|u=9|t=1"
                             "worker-b:gc|c=21|l=111|b=12|u=16|t=1"
                             "donor:gc|c=14|l=104|b=5|u=9|t=1"]]
            (when-not (= after-gc expected-gc)
              (fail! (str "Post-GC mismatch: expected " expected-gc ", got " after-gc))))

          ;; Override compiler root on worker-a only; worker-b and donor stay intact.
          (call-ok! worker-a "release"
                    [(call-ok! worker-a "evaluate"
                               ["rt => __lightDefineCompilerRoot(\"probe/step\", () => () => \"overridden\", false)"])])
          (let [after-override [(eval-immutable! worker-a "string" (step-call "after" 1))
                                (eval-immutable! worker-b "string" (step-call "after" 1))
                                (eval-immutable! donor "string" (step-call "after" 1))]
                expected-override ["overridden"
                                   "worker-b:after|c=22|l=112|b=13|u=17|t=1"
                                   "donor:after|c=15|l=105|b=6|u=10|t=1"]]
            (when-not (= after-override expected-override)
              (fail! (str "Root override isolation mismatch: expected " expected-override ", got " after-override))))

          ;; Rejection 2: unclean boundary after thrown exception refuses FORK; donor recovers.
          (let [err (call-raw! donor "evaluate" ["rt => { throw new Error('probe-unclean'); }"])]
            (when-not (and (= "ERROR" (:tag err)) (str/includes? (:text err) "probe-unclean"))
              (fail! (str "Expected ERROR for thrown probe, got: " (pr-str err)))))
          (let [unclean (fork! donor max-image-bytes)]
            (when-not (and (= "REFUSE" (:tag unclean)) (seq (:text unclean)))
              (fail! (str "Expected REFUSE at unclean boundary, got: " (pr-str unclean)))))
          (when-not (= 7 (eval-immutable! donor "number" "rt => 7"))
            (fail! "Donor did not recover after unclean fork refusal"))
          (let [recapture (fork! donor max-image-bytes)]
            (when-not (and (= "FORK" (:tag recapture)) (pos? (alength ^bytes (:bytes recapture))))
              (fail! (str "Donor recapture after recovery failed: " (pr-str recapture)))))

          ;; Rejection 3: second restore on an already-restored worker faults cleanly.
          (let [second-restore (restore! worker-a image)]
            (when-not (and (= "FAULT" (:tag second-restore)) (seq (:text second-restore)))
              (fail! (str "Expected FAULT on second restore, got: " (pr-str second-restore)))))

          (println (str "PASS [" (:name mode) "]"
                        " image=" (alength image) "B"
                        " donor_used=" (:used captured) "B"
                        " worker_a_used=" (:used r-a) "B"
                        " worker_b_used=" (:used r-b) "B"
                        " checks=isolation,lexical,host,gc,tiny-cap,unclean-boundary,repeat-restore"))))
      (finally
        (doseq [w @registry]
          (kill-worker! w))))))

(defn parse-args [args]
  (let [check-exec (fn [label path]
                     (when-not (and path (fs/executable? path))
                       (fail! (str "Missing executable " label ": " path)))
                     (str path))
        check-file (fn [label path]
                     (when-not (and path (fs/regular-file? path))
                       (fail! (str "Missing file " label ": " path)))
                     (let [bytes (fs/read-all-bytes path)]
                       (when-not (<= 1 (alength bytes) max-frame-bytes)
                         (fail! (str label " length out of bounds: " (alength bytes))))
                       bytes))]
    (cond
      (and (= 2 (count args)) (= "--linked" (first args)))
      [{:kind :linked :name "linked" :binary (check-exec "light-cljs" (second args))}]

      (= 2 (count args))
      [{:kind :standalone :name "standalone"
        :binary (check-exec "runner" (first args))
        :service-bytes (check-file "service.gsp" (second args))}]

      (and (= 4 (count args)) (= "--linked" (nth args 2)))
      [{:kind :standalone :name "standalone"
        :binary (check-exec "runner" (first args))
        :service-bytes (check-file "service.gsp" (second args))}
       {:kind :linked :name "linked"
        :binary (check-exec "light-cljs" (nth args 3))}]

      :else (fail! usage))))

(try
  (doseq [mode (parse-args *command-line-args*)]
    (verify-mode! mode))
  (catch clojure.lang.ExceptionInfo e
    (binding [*out* *err*] (println (.getMessage e)))
    (System/exit 1)))
