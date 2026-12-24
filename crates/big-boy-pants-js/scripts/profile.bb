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

;; Bind the runtime and an empty synthetic root service before installing the
;; compiler registry so protocol demand and root-proxy fast paths train too.
(def setup-registry
  "rt => { globalThis.__lightRuntimeForCompiler = rt; globalThis.__lightRootService = () => ''; return null; }")

;; A synthetic macro traverses forms, looks up local names and returns a
;; quoted expansion. Keep this independent of projects and benchmarks.
(def exercise
  "rt => {
  const c = rt.core;
  const kw = (ns, n) => rt.keyword(ns, n);
  const sym = (ns, n) => rt.symbol(ns, n);
  const kName = kw(null, 'name'), kTag = kw(null, 'tag'), kMeta = kw(null, 'meta'),
        kLocals = kw(null, 'locals'), kNs = kw(null, 'ns'), kCount = kw(null, 'count'),
        kItems = kw(null, 'items'), kHash = kw(null, 'hash'), kLine = kw(null, 'line'),
        kFlag = kw(null, 'flag');
  const symLet = sym('demo.core', 'let'), symDo = sym('demo.core', 'do'),
        symFn = sym('demo.core', 'fn');
  const fields = Array.from({length: 14}, (_, i) => kw('demo', 'k' + i));
  const state = c.atom(rt.mapFromArray([kCount, 0]));
  const roots = globalThis.__lightCompilerRoots;
  globalThis.__lightDefineCompilerRoot('demo$add', () => (x, y) => c.add(x, y), false);
  globalThis.__lightDefineCompilerRoot('demo$let', () => symLet, false);
  globalThis.__lightDefineCompilerRoot('demo$key', () => kName, false);
  const boxProxy = new Proxy({v: 1}, {get(t, k) { return t[k]; }});
  const Rec = rt.makeType(['name', 'line', 'tag'], [], true, null, 'demo/Rec', null, function (a, b, d) {
    this.name = a; this.line = b; this.tag = d; this.__meta = null; this.__extmap = null; this.__hash = null;
  });
  const splitRx = /[:./]+/, repRx = /[0-9]+/g;
  function walk(node, env, depth) {
    if (node == null || depth > 6) return node;
    if (c.isSymbol(node)) {
      const hit = c.get(env, node, null);
      return hit != null ? hit : node;
    }
    if (c.isKeyword(node) || typeof node === 'string' || typeof node === 'number' || typeof node === 'boolean') {
      return node;
    }
    if (c.isVector(node)) {
      const out = c.mapv(x => walk(x, env, depth + 1), node);
      const m = c.meta(node);
      return m != null ? c.withMeta(out, m) : out;
    }
    if (c.isMap(node)) {
      let acc = rt.mapFromArray([]);
      for (let s = c.seq(node); s !== null; s = c.next(s)) {
        const e = c.first(s);
        acc = c.assoc(acc, c.nth(e, 0), walk(c.nth(e, 1), env, depth + 1));
      }
      return acc;
    }
    if (c.isSet(node)) {
      return c.reduce((s, x) => c.conj(s, walk(x, env, depth + 1)), rt.setFromArray([]), node);
    }
    if (c.isSeq(node) || c.isList(node)) {
      const items = [];
      for (let s = c.seq(node); s !== null; s = c.next(s)) {
        items.push(walk(c.first(s), env, depth + 1));
      }
      return c.apply(c.list, items);
    }
    return node;
  }
  return (form, env, bindingVec, opts, body) => {
    const locals = c.get(env, kLocals, rt.mapFromArray([]));
    const baseNs = c.get(c.get(env, kNs), kName, sym(null, 'demo.user'));
    const fmeta = c.meta(form);
    const line = fmeta != null ? c.get(fmeta, kLine, 0) : 0;
    let symMap = locals;
    const nbind = c.count(bindingVec);
    for (let i = 0; i + 1 < nbind; i += 2) {
      const k = c.nth(bindingVec, i), v = c.nth(bindingVec, i + 1);
      symMap = c.assoc(symMap, k, walk(v, symMap, 0));
    }
    let row = rt.mapFromArray([kName, baseNs, kLine, line, kTag, c.get(opts, kTag, kFlag)]);
    for (let i = 0; i < fields.length; ++i) {
      row = c.assoc(row, fields[i], c.add(line, i));
    }
    const walkedBody = walk(body, symMap, 0);
    const total = c.reduce((s, e) => {
      const v = c.nth(e, 1);
      return typeof v === 'number' ? s + v : s;
    }, 0, row);
    const xs = c.mapv(f => rt.vector(f, c.get(row, f, null)), fields);
    const filtered = c.filter(e => c.nth(e, 1) != null, c.mapSeq(e => c.list(c.first(e), c.nth(e, 1)), xs));
    let wide = row;
    for (let s = c.seq(filtered); s !== null; s = c.next(s)) {
      const e = c.first(s), k = rt.vector(c.nth(e, 1), baseNs);
      if (!c.contains(wide, k)) wide = c.assoc(wide, k, c.first(e));
    }
    const eqCheck = c.equal(row, c.dissoc(c.assoc(row, kFlag, true), kFlag));
    const gen = c.gensym('syn__');
    c.swap(state, m => c.assoc(m, kCount, c.add(c.get(m, kCount, 0), 1)));
    const seen = c.get(c.deref(state), kCount, 0);
    globalThis.__lightDefineCompilerRoot('demo$dyn', () => line, false);
    const rec = new Rec(baseNs, line, kTag);
    let extra = roots.demo$add(roots.demo$dyn, boxProxy.v) + c.get(rec, kLine, 0);
    let sv = rt.vectorFromArray([line, baseNs, kTag]);
    for (let i = 0; i < 4; ++i) {
      extra += roots.demo$add(roots.demo$dyn, boxProxy.v);
      const rn = c.get(rec, kName), rtTag = c.get(rec, kTag, kFlag);
      sv = c.conj(sv, i);
      const cv = rt.vectorFromArray([i, rn, rtTag]);
      const la = c.atom(i);
      c.swap(la, x => x + 1);
      extra += c.deref(la)
        + (row.call(null, kLine) === line ? 1 : 0)
        + (fmeta != null && fmeta.call(null, kLine) === line ? 1 : 0)
        + (wide.call(null, kTag, null) != null ? 1 : 0)
        + (cv.call(null, 0) === i ? 1 : 0);
      const raw = ('Demo:Item/' + line + '.' + i).toLowerCase();
      const parts = raw.split(splitRx);
      const norm = raw.replace(repRx, '#');
      const joined = parts.slice(1).concat([norm]);
      extra += c.count(norm) + (joined.includes(norm) ? 1 : 0)
        + String(gen).length + Number('' + i) + (Boolean(roots.demo$key) ? 1 : 0);
    }
    const dynMatch = new RegExp('item/' + (line % 5), 'i').exec('demo:item/' + line);
    const symHash = c.hash(sym('demo', 'h' + line)) + (dynMatch != null ? 1 : 0);
    const summary = rt.mapFromArray([
      kName, gen, kCount, seen, kHash, c.hash(wide), kItems, walkedBody, kFlag, eqCheck, kMeta, fmeta
    ]);
    const out = c.list(roots.demo$let, bindingVec, c.list(symDo, symFn, rt.vector(gen, total + extra + symHash, summary, wide)));
    return fmeta != null ? c.withMeta(out, fmeta) : out;
  };
}")

(def training-rounds 600)
(def collect-interval 150)
(def reader-interval 5)
(def registry-protocols
  ["ISeq" "ILookup" "ICounted" "IHash" "IDeref" "IEquiv"
   "ISeqable" "INext" "IAssociative" "ICollection" "IIndexed" "IMeta" "IWithMeta"])
(def reader-seed
  [["demo.r0" ["a" "b" "c"] [["al" "demo.alias"]]]
   ["demo.r1" ["d" "e" "f"] [["al" "demo.alias"] ["b" "demo.base"]] [["r" "demo.ref" "x"]] ["ex"]]])
(def reader-reuse [0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1])

(defn training-input [image]
  (let [out (java.io.ByteArrayOutputStream.)
        ;; Setup releases handle 1 before the macro takes handle 2.
        ;; Source tokens have a separate lifetime and can be retired by a DROP.
        next-leaf (atom 0)]
    (letfn [(frame [bytes]
              (.write out (.getBytes (str (alength bytes) "\n") "UTF-8"))
              (.write out bytes))
            (invoke [name & args]
              (frame (.getBytes (json/generate-string ["call" name (vec args)]) "UTF-8")))
            (tok [] {"$p" (swap! next-leaf inc)})
            (d-nil [] ["nil" nil nil nil])
            (d-bool [b] ["bool" nil nil b])
            (d-num [x] ["number" nil nil x])
            (d-str [s] ["string" (tok) nil s])
            (d-sym
              ([n] ["symbol" (tok) nil nil n])
              ([ns n] ["symbol" nil nil ns n]))
            (d-kw
              ([n] ["keyword" (tok) nil nil n])
              ([ns n] ["keyword" nil nil ns n]))
            (env-key [n] ["keyword" nil nil nil n])
            (d-vec [xs] ["vector" nil nil (vec xs)])
            (d-list [meta xs] ["list" nil meta (vec xs)])
            (d-map [pairs] ["map" nil nil (vec pairs)])
            (d-set [xs] ["set" nil nil (vec xs)])]
      (frame (fs/read-all-bytes image))
      (invoke "evaluate" setup-registry)
      (invoke "release" 1)
      (invoke "installRegistry")
      (invoke "syncCatalog" 1 1 registry-protocols)
      (invoke "registerReaderRows" [0 1] 0 reader-seed)
      (invoke "evaluate" exercise)
      (dotimes [n training-rounds]
        (let [line (inc (mod n 97))
              ;; Fill four pairs of environment slots before exercising reuse.
              slot-ns (* 2 (mod n 4))
              slot-loc (inc slot-ns)
              cached? (>= n 4)
              ns-desc (if cached?
                        ["environment" nil nil slot-ns]
                        ["map" nil nil [(d-kw "name") (d-sym (str "demo.ns" slot-ns))] nil slot-ns])
              loc-desc (if cached?
                         ["environment" nil nil slot-loc]
                         ["map" nil nil
                          [(d-sym "a") (d-num 10)
                           (d-sym "b") (d-str "val-b")
                           (d-sym "c") (d-kw "demo" "tag")
                           (d-sym "d") (d-vec [(d-num 1) (d-num 2) (d-num 3)])]
                          nil slot-loc])
              env-desc ["map" nil nil
                        [(env-key "ns") ns-desc
                         (env-key "locals") loc-desc
                         (env-key "line") (d-num line)
                         (env-key "flag") (d-bool (even? n))]
                        nil nil []]
              ;; Each occurrence needs fresh provenance, even on equal metadata.
              metadata #(d-map [(d-kw "line") (d-num line) (d-kw "column") (d-num (+ 2 (mod n 40)))])
              bind-vec (d-vec (vec (mapcat (fn [k]
                                             [(d-sym (str "v" k))
                                              (d-vec [(d-num (+ n k)) (d-str (str "s" (mod (+ n k) 19))) (d-kw (str "p" k))])])
                                           (range (+ 3 (mod n 5))))))
              opts-map (d-map (vec (mapcat (fn [k]
                                             [(d-kw (str "opt" k)) (if (even? k) (d-num (+ n k)) (d-str (str "o" k)))])
                                           (range (+ 4 (mod n 8))))))
              body-form (d-list (metadata)
                                [(d-sym "demo.core" "do")
                                 (d-sym "a") (d-sym "b") (d-sym "v0")
                                 (d-set [(d-kw "s1") (d-kw "s2") (d-sym "c")])
                                 (d-vec (mapv d-num (range (+ 4 (mod n 29)))))
                                 (d-map [(d-kw "nested") (d-list nil [(d-sym "v1") (d-nil) (d-bool true)])])])
              macro-form (d-list (metadata) [(d-sym "demo.core" "expand") bind-vec opts-map body-form])
              ;; Reserve six consecutive handles for the input, environment,
              ;; three arguments and result. The macro occupies handle 2.
              form-id (+ 3 (* 6 n))
              args (vec (range form-id (+ form-id 5)))]
          (invoke "importSnapshot" macro-form true 10000 128)
          (invoke "importEnvironment" env-desc 10000 128)
          (invoke "macroArguments" form-id 10000 128)
          (invoke "call" 2 args -1 10000 128)
          (apply invoke "releaseExpansion" (conj args (+ form-id 5)))
          (when (and (pos? n) (zero? (mod n reader-interval)))
            (invoke "registerReaderRows" reader-reuse 2 []))
          (when (and (pos? n) (zero? (mod n collect-interval)))
            (invoke "collect"))))
      (java.io.ByteArrayInputStream. (.toByteArray out)))))

(let [[out & compiler] *command-line-args*
      ;; Startup, registry setup, macro evaluation, five commands per round,
      ;; periodic reader-row refreshes, and explicit collections.
      reader-refreshes (quot (dec training-rounds) reader-interval)
      expected-oks (+ 7
                      (* 5 training-rounds)
                      reader-refreshes
                      (quot (dec training-rounds) collect-interval))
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
                       ;; The standalone trainer uses the full limit. An inherited
                       ;; BBP_SESSION_SHARE could make it ask stdin for a grant.
                       {:env (dissoc (into {} (System/getenv)) "BBP_SESSION_SHARE" "BBP_BINARY_WIRE" "BBP_TRANSPORT")
                        :extra-env {"LLVM_PROFILE_FILE" (str profile)
                                    "BBP_SNAPSHOT_WIRE" "1"
                                    "BBP_JIT" "on" "BBP_JIT_CALLS" "on"
                                    "BBP_JIT_FRAGMENTS" "on"}
                        :in (training-input image)})]
        (assert (and (zero? (count (re-seq #"FAULT " reply)))
                     (= expected-oks (count (re-seq #"OK \d+ \d+\n" reply)))
                     ;; An OK frame can also carry a declined registration.
                     (= (inc reader-refreshes) (count (re-seq #"OK 4 \d+\ntrue" reply)))
                     (= training-rounds (count (re-seq #"EXPORT \d+ \d+\n" reply)))
                     (str/ends-with? reply "\nnull"))
                "Unexpected BBP training result"))
      (run [profdata "merge" "-o" (fs/path out "bbp.profdata") profile] {}))))
