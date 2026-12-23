#!/usr/bin/env bb
;; bb compiler-cache.bb RUN SERVICE.gsp [--compiler-only]
;; Each case gets a fresh service realm.
(require '[babashka.fs :as fs]
         '[babashka.process :as process]
         '[cheshire.core :as json]
         '[clojure.string :as str])

(def setup
  "rt => {
    globalThis.__lightRuntimeForCompiler = rt;
    globalThis.__lightRootService = () => '';
    return null;
  }")

(defn program [body]
  (str "rt => {
    'use strict';
    const c = rt.core, gate = new Set();
    const eq = (got, want) => {
      if (!Object.is(got, want)) throw Error('got ' + got + ', expected ' + want);
    };
    const warm = f => { for (let i = 0; i < 6; ++i) f(); };
    const dictionary = o => { o.temp = 1; delete o.temp; };
    rt.setDeclarationDemand(() => {}, gate);
    " body "
    return 'passed';
  }"))

(def compiler-cases
  [["inherited method.call"
    "const v = c.vector(1, 2, 3);
     const method = Object.getPrototypeOf(v).cljs$core$ICounted$_count$arity$1$LKEY;
     const base = {call: Function.prototype.call};
     dictionary(method);
     Object.setPrototypeOf(method, base);
     warm(() => eq(c.count(v), 3));
     base.call = () => 9;
     eq(c.count(v), 9);"]

   ["demand Set prototype and protocol predicates"
    "const v = c.vector(1, 2), log = [];
     const base = {has: Set.prototype.has};
     dictionary(gate);
     Object.setPrototypeOf(gate, base);
     rt.setDeclarationDemand(name => log.push(name), gate);
     warm(() => { eq(c.isVector(v), true); eq(c.count(v), 2); eq(c.isMap(v), false); });
     base.has = () => true;
     eq(c.isVector(v), true);
     eq(c.count(v), 2);
     eq(c.isMap(v), false);
     eq(log.join(','), 'IVector,ICounted,IMap,IMap');"]

   ["negative dispatch and replacement Array"
    "const entry = c.first(c.arrayMap('apple', 45));
     const original = Array, replacement = {isArray: original.isArray};
     let reads = 0;
     try {
       globalThis.Array = replacement;
       warm(() => eq(c.keyProtocol(entry), 'apple'));
       Object.defineProperty(replacement, 'isArray', {
         get() { ++reads; return original.isArray; }
       });
       eq(c.keyProtocol(entry), 'apple');
       eq(reads, 1);
     } finally { globalThis.Array = original; }"]

   ["external dispatcher slots"
    "const key = c.keyProtocol, obj = {};
     const miss = () => {
       let threw = false;
       try { key(obj); } catch (e) { threw = true; }
       eq(threw, true);
     };
     warm(miss);
     let reads = 0;
     Object.defineProperty(key, 'object', {configurable: true, get() { ++reads; return () => 43; }});
     eq(key(obj), 43);
     eq(reads, 1);
     delete key.object;
     key._ = () => 55;
     eq(key(obj), 55);
     delete key._;
     miss();"]

   ["reentrant demand, direct lookup, proxies and spread"
    "const v = c.vector(1, 2), p = Object.getPrototypeOf(v);
     const key = 'cljs$core$ICounted$_count$arity$1$LKEY', count = p[key];
     const m = c.arrayMap('x', 5), mp = Object.getPrototypeOf(m);
     const lookup = 'cljs$core$ILookup$_lookup$arity$2$LKEY';
     let calls = 0;
     rt.setDeclarationDemand(name => {
       eq(name, 'ICounted');
       ++calls;
       gate.delete(name);
       eq(c.count(v), 2);
       p[key] = () => 77;
     }, gate);
     warm(() => { eq(c.count(v), 2); eq(c.get(m, 'x'), 5); });
     gate.add('ICounted');
     eq(c.count(v), 77);
     eq(c.count(v), 77);
     eq(calls, 1);
     p[key] = count;
     Object.defineProperty(mp, lookup, {get() { eq(this, m); return () => 33; }});
     eq(c.get(m, 'x'), 33);
     const proxy = new Proxy(v, {
       get(t, k, r) { return k === key ? () => 45 : Reflect.get(t, k, r); }
     });
     eq(c.count(proxy), 45);
     const other = c.vector(1, 2);
     other[key] = () => 88;
     eq(c.count(other), 88);
     eq(c.count(v), 2);
     other[key] = () => 89;
     eq(c.count(other), 89);
     const iter = Object.getPrototypeOf([][Symbol.iterator]()), next = iter.next;
     warm(() => eq(c.countProtocol(v), 2));
     let steps = 0;
     iter.next = function() { ++steps; return next.call(this); };
     try { eq(c.countProtocol(v), 2); eq(steps, 1); } finally { iter.next = next; }"]

   ["root registry, overlays, read tracking and proxy invariants"
    "__lightSyncCatalog(1, 0, []);
     const roots = __lightCompilerRoots, set = Map.prototype.set;
     const read = () => roots.proof;
     let rows;
     Map.prototype.set = function(k, v) {
       if (k === 'proof' && v && v.state === 'ready') rows = this;
       return set.call(this, k, v);
     };
     try { __lightDefineCompilerRoot('proof', () => 10, false); }
     finally { Map.prototype.set = set; }
     const proto = Object.create(Map.prototype);
     proto.get = Map.prototype.get;
     dictionary(rows);
     Object.setPrototypeOf(rows, proto);
     warm(() => eq(read(), 10));
     let hits = 0;
     proto.get = function(k) { ++hits; return Map.prototype.get.call(this, k); };
     eq(read(), 10);
     eq(hits, 1);
     delete proto.get;
     const saved = __lightSaveCompilerBinding('proof');
     __lightBindCompilerRoot('proof', 11);
     eq(read(), 11);
     __lightRestoreCompilerBinding('proof', saved);
     eq(read(), 10);
     roots.proof = 12;
     warm(() => eq(read(), 12));
     const row = rows.get('proof');
     row.value = 13;
     eq(read(), 13);
     Object.defineProperty(row, 'value', {get() { return 14; }});
     eq(read(), 14);
     __lightRegisterBundle(['proof'], () => { __lightCompilerBundleProducts.proof = 15; },
                           [], 'test', false, false, 7);
     warm(() => eq(read(), 15));
     const notes = [];
     globalThis.__lightRootReadService = text => notes.push(text);
     __lightTraceRootReads();
     eq(read(), 15);
     eq(read(), 15);
     __lightRootReadsChecked(35);
     eq(read(), 15);
     __lightRootReadsChecked(36);
     eq(notes.join(','), '35:7,36:7');
     collectNow();
     eq(read(), 15);
     Object.defineProperty(roots, 'proof', {value: 99, configurable: false, writable: false});
     let threw = false;
     try { read(); } catch (e) { threw = e instanceof TypeError; }
     eq(threw, true);"]

   ["throwing getter and setter after warmup"
    "const v = c.vector(1, 2), proto = Object.getPrototypeOf(v), log = [], boom = {};
     const key = 'cljs$core$ICounted$_count$arity$1$LKEY', count = proto[key];
     rt.setDeclarationDemand(name => {
       log.push(name);
       gate.delete(name);
       Object.defineProperty(proto, key, {configurable: true, get() {
         eq(this, v);
         log.push('get');
         throw boom;
       }});
     }, gate);
     warm(() => eq(c.count(v), 2));
     gate.add('ICounted');
     try { c.count(v); } catch (e) { eq(e, boom); log.push('caught'); }
     Object.defineProperty(proto, key, {configurable: true, writable: true, value: count});
     eq(c.count(v), 2);
     const o = Object.create(proto), set = (x, n) => x.extra = n;
     warm(() => set(Object.create(proto), 1));
     Object.defineProperty(proto, 'extra', {set(n) {
       eq(this, o);
       log.push('set' + n);
       throw boom;
     }});
     try { set(o, 7); } catch (e) { eq(e, boom); log.push('setter-caught'); }
     eq(Object.hasOwn(o, 'extra'), false);
     eq(log.join(','), 'ICounted,get,caught,set7,setter-caught');"]

   ["Function.prototype.call and array iterator replacement"
    "const v = c.vector(1, 2), call = Function.prototype.call, iter = Array.prototype[Symbol.iterator];
     warm(() => { eq(c.count(v), 2); eq(c.countProtocol(v), 2); });
     let calls = 0, spreads = 0;
     Function.prototype.call = function(self, ...args) {
       ++calls;
       return Reflect.apply(call, this, [self, ...args]);
     };
     try { eq(c.count(v), 2); } finally { Function.prototype.call = call; }
     eq(calls > 0, true);
     Array.prototype[Symbol.iterator] = function() { ++spreads; return iter.call(this); };
     try { eq(c.countProtocol(v), 2); } finally { Array.prototype[Symbol.iterator] = iter; }
     eq(spreads > 0, true);"]

   ["revoked registry proxy refuses warmed reads"
    "const roots = __lightCompilerRoots;
     __lightSyncCatalog(1, 0, []);
     __lightDefineCompilerRoot('x', () => 12, false);
     warm(() => eq(roots.x, 12));
     revokeRegistry(roots);
     const rejected = read => {
       let threw = false;
       try { read(); } catch (e) { threw = e instanceof TypeError; }
       eq(threw, true);
     };
     rejected(() => roots.x);
     __lightBindCompilerRoot('x', 13);
     rejected(() => roots.x);"
    (str "rt => { (" setup ")(rt);
       const P = Proxy, revokers = new WeakMap();
       globalThis.Proxy = function(target, handler) {
         const pair = P.revocable(target, handler);
         revokers.set(pair.proxy, pair.revoke);
         return pair.proxy;
       };
       globalThis.revokeRegistry = proxy => {
         globalThis.Proxy = P;
         revokers.get(proxy)();
       };
       return null;
     }")]

   ["declaration frontier and stash"
    "__lightSyncCatalog(1, 0, []);
     const roots = __lightCompilerRoots;
     __lightDefineCompilerRoot('foo', () => 42, false);
     __lightRegisterUnit('older', 8, false, 'older', null);
     __lightRegisterBundle(['foo'], () => { __lightCompilerBundleProducts.foo = 81; },
                           [], 'test', false, false, 7);
     warm(() => eq(roots.foo, 81));
     globalThis.__lightCompileUnit = () => 'rt => __lightCompilerRoots.foo';
     eq(roots.older, 42);
     eq(roots.foo, 81);
     __lightStashCompilerRoots(['foo']);
     __lightDefineCompilerRoot('foo', () => 33, false);
     eq(roots.foo, 33);
     __lightFinishCompilerStash(true, [], []);
     eq(roots.foo, 81);
     __lightUnbindCompilerRoot('foo');
     let threw = false;
     try { void roots.foo; } catch (e) { threw = true; }
     eq(threw, true);"]

   ["bundle reads through ensureName and forceSlot"
    "__lightSyncCatalog(1, 0, []);
     const roots = __lightCompilerRoots, set = Map.prototype.set;
     const read = () => roots.foo;
     let rows, hits = 0;
     Map.prototype.set = function(k, v) {
       if (k === 'foo' && v && v.bundle) rows = this;
       return set.call(this, k, v);
     };
     try {
       __lightRegisterBundle(['foo'], () => { __lightCompilerBundleProducts.foo = 15; },
                             [], 'test', false, false, 7);
     } finally { Map.prototype.set = set; }
     warm(() => eq(read(), 15));
     rows.has = function(k) { ++hits; return Map.prototype.has.call(this, k); };
     eq(read(), 15);
     eq(hits, 1);
     delete rows.has;
     Object.defineProperty(rows.get('foo').bundle, 'group', {get() { ++hits; return false; }});
     hits = 0;
     eq(read(), 15);
     eq(hits, 2);"]])

(defn mask-case [dictionary?]
  [(str (if dictionary? "dictionary" "dense") " mask deletion exposes inherited getter")
   (str "const v = c.vector(1, 2), get = Map.prototype.get;
    let mask, hits = 0, result;
    Map.prototype.get = function(k) {
      const value = get.call(this, k);
      if (k === 'IVector' && Array.isArray(value) && typeof value[1] === 'number') mask = value;
      return value;
    };
    try { eq(c.isVector(v), true); } finally { Map.prototype.get = get; }
    Object.defineProperty(Array.prototype, '1', {
      configurable: true, get() { ++hits; return 0; },
      set(v) { Object.defineProperty(this, '1', {configurable: true, writable: true, value: v}); }
    });
    try {
      warm(() => eq(c.isVector(v), true));
      " (when dictionary? "Object.defineProperty(mask, '0', {enumerable: false});
      warm(() => eq(c.isVector(v), true));") "
      delete mask[1];
      result = c.isVector(v);
    } finally { delete Array.prototype[1]; }
    eq(result, false);
    eq(hits, 1);")])

(defn request [image body prepare]
  (let [out (java.io.ByteArrayOutputStream.)
        calls [["call" "installGC" ["collectNow"]]
               ["call" "evaluate" [prepare]]
               ["call" "installRegistry" []]
               ["call" "evaluate" [(program body)]]
               ["call" "print" [2]]]]
    (doseq [bytes (cons image (map #(.getBytes (json/generate-string %) "UTF-8") calls))]
      (.write out (.getBytes (str (alength bytes) "\n") "UTF-8"))
      (.write out bytes))
    (java.io.ByteArrayInputStream. (.toByteArray out))))

(defn run-case [runner image [label body prepare]]
  (let [{:keys [exit out err]} (process/shell {:in (request image body (or prepare setup))
                                              :out :string :err :string :continue true}
                                             runner "--application" "67108864" "1048576")
        expected (json/generate-string (json/generate-string "passed"))
        ok (and (zero? exit) (= expected (last (str/split-lines out))))]
    (println (if ok "PASS" "FAIL") label)
    (when-not ok (println exit out err))
    ok))

(let [[runner image & opts] *command-line-args*]
  (assert (and runner image (or (empty? opts) (= ["--compiler-only"] opts)))
          "Usage: bb compiler-cache.bb RUN SERVICE.gsp [--compiler-only]")
  (let [cases (if (seq opts) compiler-cases (conj compiler-cases (mask-case false) (mask-case true)))
        results (mapv (partial run-case runner (fs/read-all-bytes image)) cases)]
    (when-not (every? true? results) (System/exit 1))))
