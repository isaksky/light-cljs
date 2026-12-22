#!/usr/bin/env bb
;; build.rs supplies the release C compiler command for Goose's standalone
;; output. Only this temporary binary records profiles. It sees the compiler
;; bootstrap and synthetic values generated here, never the user's project.
(ns profile-bbp
  (:require [babashka.fs :as fs]
            [babashka.process :as p]
            [cheshire.core :as json]
            [clojure.string :as str]))

(defn run [cmd opts]
  (let [{:keys [exit out err]} @(p/process (mapv str cmd) (merge {:out :string :err :string} opts))]
    (when-not (zero? exit)
      (throw (ex-info (str (first cmd) " failed\n" err) {:exit exit})))
    out))

(def exercise
  "rt => {
  const c = rt.core;
  rt.setDeclarationDemand(() => {}, new Set());
  const key = i => rt.keyword('demo', 'k' + i);
  const fields = Array.from({length: 12}, (_, i) => key(i));
  const pair = (k, v) => rt.vector(k, v);
  return (xs, n) => {
    const v = c.mapv(x => c.add(x, n), xs);
    let row = rt.mapFromArray([]);
    for (let i=0;i<c.count(v);++i) row = c.assoc(row, fields[i % fields.length], c.nth(v, i));
    const total = c.reduce((s, e) => s + c.nth(e, 1), 0, row);
    const items = c.mapv(x => pair(x, c.get(row, x, null)), fields);
    const suffix = rt.symbol(null, 'item' + total);
    const pairs = c.mapSeq(e => c.list(c.first(e), c.nth(e, 1)), items);
    let result = c.assoc(row, suffix, total);
    for (let s=c.seq(c.filter(x => c.nth(x,1) != null, pairs)); s!==null; s=c.next(s)) {
      const e=c.first(s), k=rt.vector(c.nth(e,1), row);
      if (!c.contains(result, k)) result=c.assoc(result, k, c.first(e));
    }
    const sum=c.reduce((v, e) => {
      const k=c.nth(e,0);
      return c.isVector(k) && c.equal(c.nth(k,1),row) ? v+c.nth(k,0) : v;
    },0,result);
    return rt.vector(suffix, total, items, row, sum);
  };
}")

(defn training-input [image]
  (let [out (java.io.ByteArrayOutputStream.)]
    (letfn [(frame [bytes]
              (.write out (.getBytes (str (alength bytes) "\n") "UTF-8"))
              (.write out bytes))
            (invoke [name & args]
              (frame (.getBytes (json/generate-string ["call" name (vec args)]) "UTF-8")))
            (numeric [x] ["number" nil nil x])]
      (frame (fs/read-all-bytes image))
      (invoke "evaluate" exercise)
      (dotimes [n 500]
        (let [id (+ 2 (* 3 n))]
          (invoke "importForm" ["vector" nil nil (mapv numeric (range (+ 4 (mod n 37))))])
          (invoke "importForm" (numeric n))
          (invoke "call" 1 [id (inc id)])
          (invoke "exportForm" (+ 2 id) 10000 128)
          (invoke "releaseExpansion" id (inc id) (+ 2 id))))
      (java.io.ByteArrayInputStream. (.toByteArray out)))))

(let [[out & compiler] *command-line-args*
      profdata (or (fs/which "llvm-profdata")
                   (when (fs/which "xcrun")
                     (str/trim (run ["xcrun" "--find" "llvm-profdata"] {}))))]
  (assert profdata "Missing llvm-profdata")
  (fs/with-temp-dir [tmp {:dir out}]
    (let [runner (fs/path tmp "train")
          image (fs/path tmp "services.gsp")
          profile (fs/path tmp "application.profraw")]
      (run (concat compiler ["-fprofile-generate" "-o" runner]) {})
      (run [runner "--export" (fs/path out "bbp-services.js") image]
           {:extra-env {"LLVM_PROFILE_FILE" (str (fs/path tmp "export.profraw"))}})
      (let [reply (run [runner "--application" 67108864 1048576]
                       {:extra-env {"LLVM_PROFILE_FILE" (str profile) "BBP_JIT" "off"}
                        :in (training-input image)})]
        (assert (and (= 2502 (count (re-seq #"OK \d+ \d+\n" reply)))
                     (str/ends-with? reply "\nnull"))
                "Unexpected BBP training result"))
      (run [profdata "merge" "-o" (fs/path out "bbp.profdata") profile] {}))))
