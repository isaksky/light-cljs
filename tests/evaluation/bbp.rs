//! Exercise the same unmetered JavaScript path used by the CLI. The
//! ordinary compiler and conformance jobs have stricter write boundaries.
use light_cljs::evaluator::{Evaluator, EvaluatorOptions};

fn check(engine: &Evaluator, body: &str, expected: &str) {
    let value = engine
        .evaluate_unit(&format!("rt => {{ {body} }}"))
        .unwrap();
    assert_eq!(engine.string(value).unwrap(), expected);
    engine.release(value).unwrap();
}

#[test]
fn weak_entries_collect_under_pressure_and_retain_reachable_chains() {
    let engine = Evaluator::new(EvaluatorOptions {
        memory_limit: 18 * 1024 * 1024,
        ..Default::default()
    })
    .unwrap();
    check(
        &engine,
        r#"
        const a = new WeakMap(), b = new WeakMap(), seen = new WeakSet();
        const symbol = Symbol("head");
        let head = {i: 300};
        seen.add(head);
        for (let i = 299; i >= 0; i--) {
            const x = {i};
            (i % 2 ? b : a).set(x, head);
            head = x;
        }
        a.set(symbol, head);
        a.set(Symbol.iterator, symbol);
        seen.add(symbol);
        // Each pair becomes unreachable, even though each value strongly
        // references the other map's key. Keeping them exhausts the limit.
        for (let i = 0; i < 55000; i++) {
            const k = {}, v = {};
            a.set(k, v);
            b.set(v, k);
            seen.add(k);
            seen.add(v);
        }
        let n = a.get(a.get(Symbol.iterator)), sum = 0;
        for (let i = 0; i < 300; i++) {
            n = (i % 2 ? b : a).get(n);
            sum += n.i;
        }
        return [sum, seen.has(n), seen.has(head), seen.has(symbol)].join();
    "#,
        "45150,true,false,true",
    );
}

#[test]
fn warm_property_sites_recheck_descriptors_and_array_prototypes() {
    let engine = Evaluator::new(Default::default()).unwrap();
    check(
        &engine,
        r#"
        globalThis.siteKey = 23;
        const read = () => siteKey, r = [read(), read()];
        globalThis.siteKey = 7;
        r.push(read());
        let calls = 0;
        Object.defineProperty(globalThis, "siteKey", {
            get() { return 5 + ++calls; }, configurable: true
        });
        r.push(read(), read());
        delete globalThis.siteKey;
        try { read(); } catch (e) { r.push(e.name); }
        const obj = {}, field = x => x.siteKey;
        r.push(field(0), field(obj));
        Object.prototype.siteKey = 4;
        r.push(field(0), field(obj), read());
        delete Object.prototype.siteKey;
        return r.join();
    "#,
        "23,23,7,6,7,ReferenceError,,,4,4,4",
    );
    check(
        &engine,
        r#"
        const proto = Object.getPrototypeOf(Array.prototype);
        let gets = 0;
        const extra = Object.create(proto, {1: {get() { gets++; return 91; }}});
        const a = [1,,3], copy = x => x.slice();
        const before = copy(a);
        let during, at;
        Object.setPrototypeOf(Array.prototype, extra);
        try { during = copy(a); at = a[1]; }
        finally { Object.setPrototypeOf(Array.prototype, proto); }
        const after = copy(a);
        return [1 in before, during[1], at, gets, 1 in after].join();
    "#,
        "false,91,91,2,false",
    );
    check(
        &engine,
        r#"
        const make = (x, k) => ({a:x, b:x, c:x+1, d:2, [k]:34, key:x, a:42,
                                    1:73, get f(){return this.d}, q:x});
        const result = [];
        for (let i = 0; i < 9; i++) {
            const z = make(i, i % 2 ? "a" : "p");
            result.push(z.d + z.a + z.c + z[1] + z.q + z.f + z.key);
        }
        return result.join();
    "#,
        "120,123,126,129,132,135,138,141,144",
    );
}

#[test]
fn optimized_loops_and_recursion_preserve_side_effects() {
    let engine = Evaluator::new(Default::default()).unwrap();
    check(
        &engine,
        r#"
        let gets = 0;
        const o = { get value() { return ++gets; } };
        function visit(n) { return n < 2 ? o.value : visit(n-1) + visit(n-2); }
        function pure(n) { return n < 2 ? n : pure(n-1) + pure(n-2); }
        const out = [pure(18), visit(9), gets];
        const a = [], b = a;
        for (let i=0; i<3000; ++i) if (i % 2) a.push(i);
        let total = 0;
        for (let i=0; i<a.length; ++i) {
            if (i === 999) Object.defineProperty(b, 1000, {get() { ++gets; return 0; }});
            total += a[i];
        }
        return [...out, total, gets].join();
    "#,
        "2584,1540,55,2247999,56",
    );
}

#[test]
fn computed_reads_recheck_the_key_and_the_entire_lookup() {
    let engine = Evaluator::new(Default::default()).unwrap();
    check(
        &engine,
        r#"
        let calls = 0;
        const a = {p: 2, q: 3, get s() {return ++calls}}, b = {q: 6, p: 4};
        const o = Object.create(a), p = Object.create(b), values = [];
        function read(v, k) {return v[k]}
        for (let i = 0; i < 30; ++i) {
          const x = i % 2 ? o : p, k = ["p", "q", "s", "t", "u"][i % 5];
          if (i === 11) Object.defineProperty(b, "p", {get() {return 8}});
          if (i === 13) Object.setPrototypeOf(p, a);
          if (i === 17) a.t = 7;
          if (i === 23) delete a.q;
          values.push(read(x, k));
        }
        return JSON.stringify([values, calls]);
    "#,
        "[[4,3,null,null,null,2,6,1,null,null,4,3,null,null,null,2,3,2,7,null,2,3,3,7,null,2,null,4,7,null],4]",
    );
}

#[test]
fn private_brand_survives_collection_and_promotes_on_write_or_another_field() {
    let engine = Evaluator::new(EvaluatorOptions {
        memory_limit: 18 * 1024 * 1024,
        ..Default::default()
    })
    .unwrap();
    check(
        &engine,
        r#"
        class Base {constructor(value) {return value}}
        class A extends Base {
          #x;
          static has(o) {return #x in o}
          static set(o,x) {o.#x = x}
          static get(o) {return o.#x}
        }
        class B extends Base {#y = 5; static get(o) {return o.#y}}
        const frozen = Object.freeze({}), proxy = new Proxy(frozen, {get(){throw 9}});
        const results = [];
        for (const o of [frozen, proxy]) {
          if (A.has(o) || new A(o) !== o || !A.has(o)) throw 1;
          try {new A(o); throw 2} catch(e) {if (!(e instanceof TypeError)) throw e}
          for (let i = 0; i < 40000; i++) new A({});
          if (!A.has(o) || A.get(o) !== undefined) throw 3;
          if (o === proxy) {new B(o); A.set(o,4)}
          else {A.set(o,3); new B(o)}
          results.push(A.get(o), B.get(o));
          A.set(o,undefined);
          results.push(A.has(o), A.get(o) === undefined);
        }
        return results.join();
    "#,
        "3,5,true,true,4,5,true,true",
    );
}

#[test]
fn tagged_templates_keep_identity_across_requests_and_failures() {
    let engine = Evaluator::interactive(Default::default()).unwrap();
    check(
        &engine,
        r#"
        globalThis.readSite = () => ((strings) => strings)`a`;
        globalThis.template = readSite();
        return template[0];
    "#,
        "a",
    );
    assert!(
        engine
            .evaluate_unit("rt => { throw Error('expected') }")
            .is_err()
    );
    check(
        &engine,
        r#"
        for (let i = 0; i < 90000; i++) ({i});
        return String(readSite() === template && ((strings) => strings)`a` !== template);
    "#,
        "true",
    );
}

#[test]
fn reduction_checks_do_not_observe_user_accessors_or_replace_arbitrary_reducers() {
    let engine = Evaluator::new(Default::default()).unwrap();
    check(
        &engine,
        r#"
        const c = rt.core, items = [0, -0, 2, 4];
        const xs = c.chunkCons(c.arrayChunk(items, 0), c.list(5));
        let reads = 0;
        const sum = c.reduce(c.add, 0, xs);
        Object.defineProperty(items, 2, {get() {reads++; return 17;}});
        const after = c.reduce(c.add, 0, xs);
        const safe = Number.isSafeInteger, ys = c.mapSeq(c.inc, c.range(36));
        try {
            let n = 0;
            const value = c.reduce((a, x) => {
                if (++n === 2) Number.isSafeInteger = () => { throw Error("extra call"); };
                return a + x;
            }, 0, ys);
            return [sum, after, reads, value, n].join();
        } finally { Number.isSafeInteger = safe; }
    "#,
        "11,26,1,666,36",
    );
}

#[test]
fn edited_maps_respect_array_species() {
    let engine = Evaluator::new(Default::default()).unwrap();
    check(
        &engine,
        r#"
        const c = rt.core, d = Object.getOwnPropertyDescriptor(Array, Symbol.species);
        try {
            Object.defineProperty(Array,Symbol.species, {
                get() {throw Error("species");}, configurable: true
            });
            const span = () => rt.compiledRange([rt.compiledCall(c.range), 20]);
            return String(c.count(rt.compiledZipmap(rt.compiledCall(c.zipmap), span(), span())));
        } catch (e) {return e.message;}
        finally {
            if (d) Object.defineProperty(Array,Symbol.species,d);
            else delete Array[Symbol.species];
        }
    "#,
        "species",
    );
}

#[test]
fn atom_defaults_and_deref_recheck_live_program_methods() {
    let engine = Evaluator::new(Default::default()).unwrap();
    check(
        &engine,
        r#"
        const c = rt.core;
        rt.setDeclarationDemand(() => {}, new Set());
        const a = c.atom(9),
            log = [c.deref(a)];
        let n = 0;
        const id = "cljs$core$IDeref$_deref$arity$1$LKEY";
        Object.defineProperty(a, "state", {
            get() {
                return ++n;
            },
            configurable: true,
        });
        log.push(c.deref(a), n);
        a[id] = () => 23;
        log.push(c.deref(a));
        delete a[id];
        Object.defineProperty(Object.prototype, id, { value: () => 42, configurable: true });
        try {
            log.push(c.deref(a));
        } finally {
            delete Object.prototype[id];
        }
        const p = Object.getPrototypeOf(c.list()),
            next = "cljs$core$INext$_next$arity$1$LKEY",
            old = p[next];
        p[next] = function (x) {
            n++;
            return old.call(this, x);
        };
        try {
            log.push(c.deref(c.atom(8)), n);
        } finally {
            p[next] = old;
        }
        return log.join();
        "#,
        "9,2,2,23,42,8,3",
    );
}

#[test]
fn short_vector_walk_checks_next_and_element_descriptors() {
    let engine = Evaluator::new(Default::default()).unwrap();
    check(
        &engine,
        r#"
        const c = rt.core;
        rt.setDeclarationDemand(() => {}, new Set());
        const vec = () => rt.vectorFromArray([21, 7]),
            log = [c.hash(vec()), c.equal(vec(), vec())];
        const key = "cljs$core$INext$_next$arity$1$LKEY",
            p = Object.getPrototypeOf(c.seq(vec())),
            f = p[key];
        let n = 0;
        p[key] = function (x) {
            n++;
            return f.call(this, x);
        };
        try {
            log.push(c.hash(vec()), c.equal(vec(), vec()), n);
        } finally {
            p[key] = f;
        }
        const z = vec();
        Object.defineProperty(z.tail$LKEY, 1, {
            get() {
                n++;
                return 9;
            },
        });
        log.push(c.hash(z), c.equal(vec(), z), n);
        return log.join();
        "#,
        "-1384205983,true,-1384205983,true,6,-1264321600,false,8",
    );
}

#[test]
fn hash_checks_numeric_prototypes_and_arithmetic() {
    let engine = Evaluator::new(Default::default()).unwrap();
    check(
        &engine,
        r#"
        const c = rt.core;
        rt.setDeclarationDemand(() => {}, new Set());
        const v = () => rt.vectorFromArray([21, rt.keyword(null, "abc")]),
            log = [c.hash(v()), c.hash(v())],
            key = "cljs$lang$kind$$LKEY";
        let n = 0;
        const imul = Math.imul;
        Object.defineProperty(Number.prototype, key, {
            get() {
                n++;
                return undefined;
            },
            configurable: true,
        });
        try {
            log.push(c.hash(v()), n);
        } finally {
            delete Number.prototype[key];
        }
        Math.imul = (a, b) => {
            n++;
            return imul(a, b);
        };
        try {
            log.push(c.hash(v()), n);
        } finally {
            Math.imul = imul;
        }
        return log.join();
        "#,
        "-1889295162,-1889295162,-1889295162,6,-1889295162,13",
    );
}

#[test]
fn vector_walk_observes_new_protocol_demands() {
    let engine = Evaluator::new(Default::default()).unwrap();
    check(
        &engine,
        r#"
        const c = rt.core;
        const seen = [],
            changes = new Set();
        rt.setDeclarationDemand((name) => seen.push(name), changes);
        const v = () => rt.vectorFromArray([37, 11]),
            log = [c.hash(v()), c.equal(v(), v())];
        changes.add("IHash");
        changes.add("INext");
        changes.add("ISeqable");
        log.push(c.hash(v()), c.equal(v(), v()));
        return log.concat(seen).join();
        "#,
        "-703341700,true,-703341700,true,IHash,ISeqable,IHash,INext,IHash,INext,ISeqable,ISeqable,INext,INext,INext,INext",
    );
}

#[test]
fn ordinary_constructors_still_run_fields_and_inherited_setters() {
    let engine = Evaluator::new(Default::default()).unwrap();
    check(
        &engine,
        r#"
        const c = rt.core;
        let n = 0;
        class C {
            constructor(x) {
                this.data = x;
                this.after = 2;
            }
        }
        class F {
            a = ++n;
            constructor(x) {
                this.data = x;
                this.after = 2;
            }
        }
        const log = [];
        for (let i = 0; i < 5; i++) {
            log.push(new C(i).data, new F(i).a);
        }
        Object.defineProperty(C.prototype, "data", {
            set(x) {
                n += x;
            },
        });
        log.push(new C(5).after, n);
        return log.join();
        "#,
        "0,1,1,2,2,3,3,4,4,5,2,10",
    );
}

#[test]
fn vector_append_and_indexed_views_observe_inherited_setters() {
    let evaluator = Evaluator::new(Default::default()).unwrap();
    check(
        &evaluator,
        r#"
        const c = rt.core,
            log = [],
            seen = new Set();
        rt.setDeclarationDemand(() => {}, seen);
        const v = rt.vectorFromArray([6, 7, 8]);
        let calls = 0;
        for (let i = 0; i < 25; i++) c.conj(v, i);
        let s = c.seq(v);
        log.push(c.first(s), c.first(c.next(s)), c.first(c.rest(s)));
        Object.defineProperty(v.tail$LKEY, 1, {
            configurable: true,
            get() {
                calls++;
                return 27;
            },
        });
        let a = c.conj(v, 9);
        log.push(c.nth(a, 1), c.nth(a, 3), calls);
        const vp = Object.getPrototypeOf(v);
        const key = "cnt$LKEY",
            old = Object.getOwnPropertyDescriptor(vp, key);
        Object.defineProperty(vp, key, {
            configurable: true,
            set(n) {
                calls += 10;
                Object.defineProperty(this, key, {
                    value: n,
                    configurable: true,
                    writable: true,
                });
            },
        });
        try {
            a = c.conj(v, 42);
            log.push(c.nth(a, 3), calls);
        } finally {
            if (old) Object.defineProperty(vp, key, old);
            else delete vp[key];
        }
        const p = Object.getPrototypeOf(s);
        Object.defineProperty(p, "i$LKEY", {
            configurable: true,
            set(i) {
                calls += 100;
                Object.defineProperty(this, "i$LKEY", {
                    value: i,
                    configurable: true,
                    writable: true,
                });
            },
        });
        try {
            log.push(c.first(c.next(s)), calls);
        } finally {
            delete p.i$LKEY;
        }
        return log.join();
        "#,
        "6,7,7,27,9,1,42,12,27,113",
    );
}

#[test]
fn keyword_cache_uses_utf16_lengths_and_keeps_slash_keys_distinct() {
    let evaluator = Evaluator::new(Default::default()).unwrap();
    check(
        &evaluator,
        r#"
        const names = [
                [null, "/ab"],
                [null, "//ab"],
                ["a", "b"],
                ["", "b"],
                ["\uD83E\uDD8A", "ab"],
                ["η", "ᾱ"],
                ["a", "b/"],
                [null, "/1/ab"],
                [null, "a/b"],
                ["a/", "b"],
            ],
            make = () => names.map(([a, b]) => rt.keyword(a, b)),
            xs = make(),
            ys = make();
        return [
            new Set(xs).size,
            xs.every((v, i) => v === ys[i]),
            xs[2] === xs[7],
            xs[0] === xs[9],
        ].join();
        "#,
        "10,true,false,false",
    );
}

#[test]
fn protocol_calls_recheck_array_methods_iterators_and_method_getters() {
    let evaluator = Evaluator::new(Default::default()).unwrap();
    check(
        &evaluator,
        r#"
        const c = rt.core,
            v = rt.vectorFromArray([12, 34, 56]);
        rt.setDeclarationDemand(() => {}, new Set());
        for (let i = 0; i < 25; i++) {
            c.nthProtocol(v, 0);
            c.conjProtocol(v, 1);
            c.countProtocol(v);
            c.nth(v, 0);
        }
        let slices = 0,
            includes = 0,
            steps = 0,
            log = [];
        const p = Array.prototype,
            iterator = p[Symbol.iterator],
            nextP = Object.getPrototypeOf(iterator.call([])),
            next = nextP.next;
        const sh = Object.getOwnPropertyDescriptor(p, "slice"),
            ih = Object.getOwnPropertyDescriptor(p, "includes");
        try {
            Object.defineProperty(p, "slice", {
                configurable: true,
                get() {
                    slices++;
                    return sh.value;
                },
            });
            Object.defineProperty(p, "includes", {
                configurable: true,
                get() {
                    includes++;
                    return ih.value;
                },
            });
            p[Symbol.iterator] = function () {
                return iterator.call([2]);
            };
            log.push(c.nthProtocol(v, 0), c.nth(c.conjProtocol(v, 47), 3), slices, includes);
        } finally {
            p[Symbol.iterator] = iterator;
            Object.defineProperty(p, "includes", ih);
            Object.defineProperty(p, "slice", sh);
        }
        try {
            nextP.next = function () {
                steps++;
                return next.call(this);
            };
            log.push(c.nth(v, 0), c.nthProtocol(v, 0), steps);
        } finally {
            nextP.next = next;
        }
        const name = "cljs$core$IIndexed$_nth$arity$2$LKEY";
        Object.defineProperty(v, name, {
            get() {
                steps++;
                return function (self, i) {
                    return this === v && self === v ? 90 + i : 3;
                };
            },
        });
        log.push(c.nth(v, 1), c.nthProtocol(v, 2), steps);
        return log.join();
        "#,
        "56,2,1,1,12,12,5,91,92,7",
    );
}

#[test]
fn missing_protocol_checks_reread_dispatch_slots_and_map_size() {
    let evaluator = Evaluator::new(Default::default()).unwrap();
    check(
        &evaluator,
        r#"
        const c = rt.core,
            f = c.equivProtocol,
            log = [];
        for (let i = 0; i < 12; i++) f("a", "b");
        let effects = 0;
        Object.defineProperty(f, "string", {
            configurable: true,
            get() {
                effects++;
                return () => "visible";
            },
        });
        try {
            log.push(f("a", "b"), effects);
        } finally {
            delete f.string;
        }
        const size = Object.getOwnPropertyDescriptor(Map.prototype, "size");
        try {
            Object.defineProperty(Map.prototype, "size", {
                configurable: true,
                get() {
                    effects += 3;
                    return size.get.call(this);
                },
            });
            log.push(f("a", "b"), effects);
        } finally {
            Object.defineProperty(Map.prototype, "size", size);
        }
        Object.defineProperty(String.prototype, "cljs$core$IEquiv$_equiv$arity$2$LKEY", {
            configurable: true,
            get() {
                effects += 100;
                return (x, y) => x + y;
            },
        });
        try {
            log.push(f("a", "b"), effects);
        } finally {
            delete String.prototype["cljs$core$IEquiv$_equiv$arity$2$LKEY"];
        }
        return log.join();
        "#,
        "visible,1,false,7,ab,107",
    );
}

#[test]
fn reset_validates_before_replacing_state_and_notifying_watches() {
    let evaluator = Evaluator::new(Default::default()).unwrap();
    check(
        &evaluator,
        r#"
        const c = rt.core,
            log = [],
            a = c.atom(1);
        for (let i = 0; i < 30; i++) c.reset(a, i);
        const events = [];
        a.validator = (v) => {
            events.push("v" + v);
            return v > 0;
        };
        c.addWatch(a, "w", (k, ref, old, v) => events.push(k + old + "-" + v));
        c.reset(a, 80);
        try {
            c.reset(a, -1);
        } catch (_) {
            events.push("caught");
        }
        c.removeWatch(a, "w");
        a.validator = null;
        let state = 30;
        Object.defineProperty(a, "state", {
            get() {
                events.push("read");
                return state;
            },
            set(x) {
                events.push("write");
                state = x;
            },
        });
        log.push(c.reset(a, 33), state, events.join("/"));
        return log.join();
        "#,
        "33,33,v80/w29-80/v-1/caught/read/write",
    );
}

#[test]
fn swap_observes_callback_effects_iterator_overrides_and_call_accessors() {
    let evaluator = Evaluator::new(Default::default()).unwrap();
    check(
        &evaluator,
        r#"
        const c = rt.core, a = c.atom(1), log = [];
        const update = (x, y = 1, z = 2) => x + y + z;
        for (let i = 0; i < 30; i++) c.swap(a, update);
        log.push(c.swap(a, update, 3), c.swap(a, update, 4, 5));
        log.push(c.swap(a, v => {
            c.reset(a, 10);
            c.addWatch(a, "w", (_, self, old, next) => log.push(old + ">" + next));
            return v + 1;
        }));
        try {
            c.swap(a, () => { throw new Error("stop"); });
        } catch (e) { log.push(e.message); }
        c.removeWatch(a, "w");
        const iter = Array.prototype[Symbol.iterator];
        Array.prototype[Symbol.iterator] = function () { return iter.call([7, 8]); };
        try { c.swap(a, update, 11, 12); } finally { Array.prototype[Symbol.iterator] = iter; }
        log.push(c.deref(a));
        Object.defineProperty(update, "call", {
            get() { log.push("call"); return (self, x) => x - 1; }
        });
        log.push(c.swap(a, update));
        return log.join();
        "#,
        "96,105,10>106,106,stop,121,call,120",
    );
}

#[test]
fn vector_reads_truncate_fractional_indices_and_honor_metadata_methods() {
    let evaluator = Evaluator::new(Default::default()).unwrap();
    check(
        &evaluator,
        r#"
        const c = rt.core;
        rt.setDeclarationDemand(() => {}, new Set());
        const v = rt.vectorFromArray(Array.from({ length: 70 }, (_, i) => i + 101)),
            log = [];
        for (let i = 0; i < 80; i++) c.nth(v, i % 70);
        log.push(
            c.nth(v, 1.75),
            c.nth(v, 31.9),
            c.nth(v, 32.12),
            c.nth(v, 69.3),
            c.nth(v, 70.1, 73),
        );
        let n = 0;
        Object.defineProperty(v, "tail$LKEY", {
            get() {
                n++;
                return [6, 7];
            },
        });
        log.push(c.nth(v, 1), c.nth(v, 65), n);
        const name = "cljs$core$IMeta$_meta$arity$1$LKEY";
        Object.defineProperty(v, "meta$LKEY", {
            get() {
                n++;
                return 4;
            },
        });
        log.push(c.meta(v), n);
        v[name] = function (self) {
            return this === self ? 88 : 3;
        };
        log.push(c.meta(v), n);
        return log.join();
        "#,
        "102,132,133,170,73,102,7,2,4,3,88,3",
    );
}

#[test]
fn hash_routes_preserve_old_maps_and_observe_slot_and_count_getters() {
    let evaluator = Evaluator::new(Default::default()).unwrap();
    check(
        &evaluator,
        r#"
        const c = rt.core,
            log = [],
            old = [];
        rt.setDeclarationDemand(() => {}, new Set());
        let map = rt.mapFromArray([], "hash-map");
        for (let i = 0; i < 160; i++) {
            if (!(i % 31)) old.push(map);
            map = c.assoc(map, i, i + 1);
        }
        const initial = map;
        for (let i = 0; i < 160; i++) map = c.assoc(map, i, -i);
        log.push(
            old.map((m) => c.count(m)).join("/"),
            c.count(map),
            c.get(initial, 100),
            c.get(map, 100),
        );
        let slices = 0,
            reads = 0;
        const r = map.root$LKEY,
            a = r.slots;
        Object.defineProperty(a, "slice", {
            configurable: true,
            get() {
                slices++;
                return Array.prototype.slice;
            },
        });
        const updated = c.assoc(map, 17, 701);
        log.push(slices, c.get(updated, 17), c.get(map, 17));
        delete a.slice;
        const n = r.count;
        Object.defineProperty(r, "count", {
            configurable: true,
            get() {
                reads++;
                return n;
            },
        });
        const after = c.assoc(map, "extra", 7);
        log.push(reads, c.get(after, "extra"), c.get(map, "extra", 8));
        return log.join();
        "#,
        "0/31/62/93/124/155,160,101,-100,1,701,-17,1,7,8",
    );
}

#[test]
fn a_realized_lazy_sequence_rereads_its_result_when_accessed() {
    let evaluator = Evaluator::new(Default::default()).unwrap();
    check(
        &evaluator,
        r#"
        const c = rt.core;
        let calls = 0;
        const log = [];
        const seq = c.mapSeq(
            (x) => {
                calls++;
                return x + 2;
            },
            rt.vectorFromArray([3, 4, 5]),
        );
        log.push(c.first(seq), c.first(seq), calls);
        const v = seq.s$LKEY;
        Object.defineProperty(seq, "s$LKEY", {
            get() {
                calls++;
                return v;
            },
        });
        log.push(c.first(seq), calls);
        return log.join();
        "#,
        "5,5,1,5,2",
    );
}

#[test]
fn unsigned_conversion_truncates_before_reducing_modulo_32_bits() {
    let evaluator = Evaluator::new(Default::default()).unwrap();
    check(
        &evaluator,
        r#"
        return [
            -0.1,
            -2.9,
            -4294967297,
            4294967295,
            4294967296,
            2 ** 53 - 1,
            -(2 ** 53) + 1,
            2 ** 53,
            NaN,
            Infinity,
            -Infinity,
        ]
            .map((x) => x >>> 0)
            .join();
        "#,
        "0,4294967294,4294967295,4294967295,0,4294967295,1,0,0,0,0",
    );
}

#[test]
fn vector_keys_observe_method_overrides_even_after_a_hash_lookup() {
    let evaluator = Evaluator::new(Default::default()).unwrap();
    check(
        &evaluator,
        r#"
        const c = rt.core, log = [], key = rt.vector(7, 8);
        rt.setDeclarationDemand(() => {}, new Set());
        let m = c.assoc(rt.mapFromArray([], "hash-map"), key, 11);
        for (let i = 0; i < 100; ++i) {
            const next = rt.vector(7, 8);
            m = c.assoc(m, next, c.get(m, next) + 1);
        }
        const test = rt.vector(7,8), h = c.hash(test);
        log.push(c.get(m, test), c.count(m), c.count(test));
        test.cljs$core$IEquiv$_equiv$arity$2$LKEY = () => { log.push("E"); return false; };
        log.push(c.get(m, test, "none"));
        delete test.cljs$core$IEquiv$_equiv$arity$2$LKEY;
        test.cljs$core$ICounted$_count$arity$1$LKEY = () => { log.push("C"); return 1; };
        log.push(c.get(m, test, "none"), c.count(test));
        delete test.cljs$core$ICounted$_count$arity$1$LKEY;
        test.cljs$core$IHash$_hash$arity$1$LKEY = () => { log.push("H"); return h; };
        test.cljs$core$ISeqable$_seq$arity$1$LKEY = () => { log.push("S"); return null; };
        log.push(c.get(m, test, "none"));
        return log.join();
        "#,
        "111,1,2,E,none,C,C,none,1,H,S,none",
    );
}

#[test]
fn environment_snapshots_keep_independent_budgets_and_observe_late_changes() {
    let evaluator = Evaluator::new(Default::default()).unwrap();
    check(
        &evaluator,
        r#"
        const b = rt.compilerFormBridge(), log = [];
        const kw = name => ["keyword", null, null, null, name];
        const num = n => ["number", null, null, n];
        const pair = (a, z) => ["map", null, null, [kw("a"), a, kw("z"), z], null, null, []];
        b.encode(0, 1, 0);
        b.takeEncodePeak();
        const same = ["vector", null, kw("m"), [num(1)]];
        const [, [x, y], published] = b.decode(pair(same, same), [3, 1]);
        log.push(published, x !== y, x[2] !== y[2], x[3][0] !== y[3][0], b.takeEncodePeak());
        const first = rt.keyword(null, "first"), last = rt.keyword(null, "last");
        Object.defineProperty(first, "name$LKEY", {get() {
            log.push("first");
            Object.defineProperty(last, "name$LKEY", {get() {
                log.push(b.takeEncodePeak());
                throw Error("late");
            }});
            return "first";
        }});
        try { b.decode(pair(kw("first"), kw("last")), [1, 0]); }
        catch (e) { log.push(e.message); }
        return log.join();
        "#,
        "true,true,true,true,3,first,1,late",
    );
}

#[test]
fn form_export_visits_each_map_traversal_once_and_honors_custom_iterators() {
    let evaluator = Evaluator::new(Default::default()).unwrap();
    check(
        &evaluator,
        r#"
        const b = rt.compilerFormBridge(), log = [];
        let m = rt.mapFromArray([], "hash-map");
        for (let i = 0; i < 50; i++) m = rt.core.assoc(m, i, rt.vector(i, i + 2));
        const encoded = b.encode(m, 201, 2);
        const entries = m.traversal$LKEY;
        log.push(encoded[0], encoded[3].length, entries.length, Object.isFrozen(entries));
        log.push(encoded[3].every((d, i) => i % 2
            ? d[3][1][3] === entries[i >>> 1].key + 2
            : d[3] === entries[i >>> 1].key));
        const records = [
            {get key() { log.push("k"); return 11; }, get value() { log.push("v"); return 22; }}
        ];
        let calls = 0;
        Object.defineProperty(m, "traversal$LKEY", {get() { calls++; return records; }});
        log.push(b.encode(m, 3, 1)[3][1][3], calls);
        records[Symbol.iterator] = () => [{key: 99, value: 88}][Symbol.iterator]();
        log.push(b.encode(m, 3, 1)[3][0][3], calls);
        return log.join();
        "#,
        "map,100,50,true,true,k,v,22,1,99,2",
    );
}

#[test]
fn form_export_reports_the_exact_entry_that_exceeds_a_limit() {
    let evaluator = Evaluator::new(Default::default()).unwrap();
    check(
        &evaluator,
        r#"
        let m = rt.mapFromArray([], "hash-map");
        for (let i = 0; i < 50; i++) m = rt.core.assoc(m, i, rt.vector(i, i + 2));
        const errors = [];
        for (let [n, d] of [[200, 2], [201, 1]]) {
            try { rt.compilerFormBridge().encode(m, n, d); }
            catch (e) { errors.push(e.message); }
        }
        return errors.join();
        "#,
        "Unsupported macro result node limit at $.value[49][1],Unsupported macro result depth limit at $.value[0][0]",
    );
}

#[test]
fn sequence_methods_receive_the_original_receiver_and_exactly_one_argument() {
    let evaluator = Evaluator::new(Default::default()).unwrap();
    check(
        &evaluator,
        r#"
        const c = rt.core, log = [];
        rt.setDeclarationDemand(() => {}, new Set());
        const xs = c.mapSeq(x => {
            log.push("realized" + x);
            return x * 2;
        }, rt.vector(1, 2, 3));
        log.push(c.first(xs, 11), c.first(xs), c.first(c.next(xs)), c.first(c.rest(xs)));
        const name = "cljs$core$ISeq$_first$arity$1$LKEY";
        const original = xs[name];
        xs[name] = function (v) {
            log.push(this === xs, v === xs, arguments.length);
            return 19;
        };
        log.push(c.first(xs, "extra"));
        xs[name].call = function (a, b) {
            log.push(a === xs, b === xs, "called");
            return 23;
        };
        log.push(c.first(xs));
        Object.defineProperty(xs, name, {get() { log.push("read"); return original; }});
        log.push(c.first(xs));
        let invocations = 0;
        try {
            c.first(c.mapSeq(x => {
                ++invocations;
                throw new Error("failure");
            }, rt.vector(7)));
        } catch (e) {
            log.push(e.message, invocations);
        }
        return log.join();
        "#,
        "realized1,realized2,2,2,4,4,true,true,1,19,true,true,called,23,read,2,failure,1",
    );
}

#[test]
fn warmed_predicates_still_observe_declarations_and_payload_getters() {
    let evaluator = Evaluator::new(Default::default()).unwrap();
    check(
        &evaluator,
        r#"
        const c = rt.core, changes = new Set(), log = [], v = rt.vector(1, 2);
        rt.setDeclarationDemand(name => log.push(name), changes);
        const s = c.seq([1]), lazy = c.mapSeq(x => x, v);
        for (let i = 0; i < 20; ++i) {
            c.isCounted(lazy); c.isCounted(s); c.isVector(v); c.equal(1, 2); c.drop(1, lazy);
        }
        changes.add("IDrop"); c.drop(1, lazy); changes.clear();
        log.push(c.isCounted(), c.isCounted(lazy), c.isCounted(s), c.isVector(v, 0));
        Object.defineProperty(lazy, "cell$LKEY", {get() { log.push("cell"); return "list"; }});
        log.push(c.isCounted(lazy));
        Object.defineProperty(s, "view$LKEY", {get() { throw Error("view"); }});
        try { c.isCounted(s); } catch (e) { log.push(e.message); }
        changes.add("IVector");
        log.push(c.isVector(v));
        changes.clear();
        Object.defineProperty(v, "cljs$lang$protocol_mask$partition0$$LKEY",
                              {get() { log.push("mask"); return 2; }});
        log.push(c.isVector(v), c.equal(), c.equal(2), c.equal(2, 2, 3));
        return log.join();
        "#,
        "IDrop,true,false,true,true,cell,cell,true,view,IVector,true,mask,mask,false,true,true,false",
    );
}

#[test]
fn an_absent_protocol_is_rechecked_after_new_extensions() {
    let evaluator = Evaluator::new(Default::default()).unwrap();
    check(
        &evaluator,
        r#"
        const c = rt.core, v = rt.vector(11, 22), log = [], keys = new Set();
        rt.setDeclarationDemand((key, target) => log.push(key, target === v), keys);
        const probe = () => { c.count(v); c.nth(v, 0); c.seq(v); };
        for (let i = 0; i < 8; ++i) probe();
        keys.add("ICounted");
        probe();
        keys.clear();
        probe();
        keys.add("IIndexed");
        probe();
        keys.delete("IIndexed");
        probe();
        keys.add("ISeqable");
        probe();
        keys.clear();
        probe();
        keys.has = key => key === "ICounted";
        probe();
        const fresh = new Set(["ISeqable"]);
        rt.setDeclarationDemand(key => log.push("new-" + key), fresh);
        probe();
        return log.join();
        "#,
        "ICounted,true,IIndexed,true,ISeqable,true,ICounted,true,new-ISeqable",
    );
}

#[test]
fn sequence_construction_preserves_lazy_tails_and_inherited_setters() {
    let evaluator = Evaluator::new(Default::default()).unwrap();
    check(
        &evaluator,
        r#"
        const c = rt.core, log = [];
        rt.setDeclarationDemand(() => {}, new Set());
        const tail = c.list(2, 3);
        const x = c.cons(1, tail);
        log.push(c.list() === c.list(), c.first(x), c.rest(x) === tail, c.count(c.list(4, 5, 6)));
        let hits = 0;
        const lazy = c.mapSeq(n => { ++hits; return n * 2; }, rt.vector(1, 2));
        log.push(hits, c.first(c.cons(0, lazy)), hits, c.first(lazy), hits);
        const mask = "cljs$lang$protocol_mask$partition0$$LKEY";
        const n = tail[mask];
        Object.defineProperty(tail, mask, {get() { log.push("mask"); return n; }});
        log.push(c.rest(c.cons(8, tail)) === tail, c.first(c.rest(c.cons(9, rt.vector(7, 6)))));
        const proto = Object.getPrototypeOf(x);
        Object.defineProperty(proto, "first$LKEY", {set(value) { log.push("set", value); }});
        const y = c.cons(11, c.list(5));
        log.push(y.first$LKEY === undefined);
        return log.join();
        "#,
        "true,1,true,3,0,0,0,2,1,mask,true,7,set,11,true",
    );
}

#[test]
fn string_assembly_preserves_unicode_and_uses_string_only_when_required() {
    let evaluator = Evaluator::new(Default::default()).unwrap();
    check(
        &evaluator,
        r#"
        const c = rt.core, log = [];
        log.push(c.str(), c.str(1, "😀", undefined, -0, null, 1.5, "z"), c.str(null), c.str(7.25));
        log.push(c.str(Infinity, -Infinity, NaN), c.str("\uD83D", "\uDE03"));
        const touched = {toString() { log.push("hook"); return "object"; }};
        log.push(c.str(1, touched, 2));
        const saved = globalThis.String;
        globalThis.String = x => { log.push("String"); return saved(x); };
        log.push(c.str(2, null, "k"), c.str(false));
        globalThis.String = saved;
        return log.join();
        "#,
        ",1😀01.5z,,7.25,Infinity-InfinityNaN,😃,hook,1object2,String,2k,false",
    );
}

#[test]
fn callable_maps_use_the_actual_receiver_arity_and_storage() {
    let evaluator = Evaluator::new(Default::default()).unwrap();
    check(
        &evaluator,
        r#"
        const log = [], k = rt.keyword(null, "x");
        rt.setDeclarationDemand(() => {}, new Set());
        for (const kind of ["array-map", "hash-map"]) {
            const m = rt.mapFromArray([k, 42, null, 7], kind);
            const other = rt.mapFromArray([k, 87], kind);
            const f = m.call;
            log.push(m.call(null, k), m.call(null, "missing", 13), m.call(null, null),
                     f.call(other, null, k), f.apply(m, [null, k]));
            const field = kind === "hash-map" ? "cnt$LKEY" : "arr$LKEY", saved = m[field];
            let reads = 0;
            Object.defineProperty(m, field, {get() { reads++; return saved; }});
            log.push(f.call(m, null, k, 9), reads);
            try { m.call(null); } catch (e) { log.push("arity"); }
            try { f.call({}, null, k); } catch (e) { log.push("wrong"); }
        }
        const b = rt.mapFromArray([k, 21], "hash-map");
        Object.defineProperty(b, "call", {value(...xs) { log.push("override"); return xs.length; }});
        log.push(b.call(null, k));
        return log.join();
        "#,
        "42,13,7,87,42,42,3,arity,wrong,42,13,7,87,42,42,3,arity,wrong,override,2",
    );
}

#[test]
fn callable_vectors_copy_the_tail_and_observe_custom_array_operations() {
    let evaluator = Evaluator::new(Default::default()).unwrap();
    check(
        &evaluator,
        r#"
        const c = rt.core, log = [], a = [1, 2, 3], v = rt.vectorFromArray(a);
        rt.setDeclarationDemand(() => {}, new Set());
        a[0] = 99;
        log.push(v.call(null, 0, 33), v.call(null, 1.7),
                 v.call.call(rt.vector(7, 8), null, 1), v.call.apply(v, [null, 2]));
        try { v.call(null, "0"); } catch (e) { log.push("type"); }
        try { v.call(null, 3, 33); } catch (e) { log.push("bounds"); }
        const x = [1, 2, 3];
        x.slice = function () { log.push("slice"); return [91]; };
        log.push(c.nth(rt.vectorFromArray(x), 0));
        const y = [13, 14];
        Object.defineProperty(y, 0, {get() { log.push("read"); return 19; }});
        log.push(c.nth(rt.vectorFromArray(y), 0));
        const z = [7, 8, 9];
        z.constructor = {get [Symbol.species]() { log.push("species"); return Array; }};
        log.push(c.nth(rt.vectorFromArray(z), 1));
        const src = v.tail$LKEY;
        Object.defineProperty(v, "tail$LKEY", {get() { log.push("tail"); return src; }});
        log.push(v.call(null, 0));
        return log.join();
        "#,
        "1,2,8,3,type,bounds,slice,91,read,19,species,8,tail,1",
    );
}

#[test]
fn numeric_vector_reductions_respect_getters_and_fixed_arity_changes() {
    let engine = Evaluator::new(Default::default()).unwrap();
    check(
        &engine,
        r#"
        const c = rt.core, out = [];
        for (const n of [31, 32, 33, 1057]) {
            const a = c.mapv(c.inc, c.range(n));
            out.push(c.reduce(c.add, a), c.reduce(c.subtract, 0, a));
        }
        const x = c.mapv(c.inc, c.range(65)), t = x.tail$LKEY, min = Math.min;
        const slot = "cljs$core$IFn$_invoke$arity$2", old = c.add[slot];
        let reads = 0, mins = 0;
        try {
            Math.min = function(a, b) { mins++; return min(a, b); };
            out.push(c.reduce(c.add, x), mins);
            Math.min = min;
            Object.defineProperty(t, 0, {get() { reads++; return 7; }});
            out.push(c.reduce(c.add, x), reads);
            c.add[slot] = (a, b) => a + b + 1;
            out.push(c.reduce(c.add, x), reads);
            return out.join();
        } finally { Math.min = min; c.add[slot] = old; }
        "#,
        "496,-496,528,-528,561,-561,559153,-559153,2145,3,2087,1,2151,2",
    );
}

#[test]
fn integer_hash_reads_the_current_prototype_and_number_functions() {
    let engine = Evaluator::new(Default::default()).unwrap();
    check(
        &engine,
        r#"
        const c = rt.core, out = [], floor = Math.floor, proto = Number.prototype;
        const marker = "cljs$core$IHash$$LKEY", kind = "cljs$lang$kind$$LKEY";
        for (const n of [0, -3, 2147483647, -2147483648, 9007199254740991]) out.push(c.hash(n));
        let reads = 0;
        try {
            Math.floor = x => { out.push("floor"); return x + 1; };
            out.push(c.hash(4));
            Math.floor = floor;
            Object.defineProperty(proto, marker, {get() { reads++; return null; }, configurable: true});
            out.push(c.hash(27), reads);
            delete proto[marker];
            Object.defineProperty(proto, kind, {get() { reads++; }, configurable: true});
            out.push(c.hash(9), reads);
            return out.join();
        } finally { Math.floor = floor; delete proto[marker]; delete proto[kind]; }
        "#,
        "0,-3,0,-1,4194303,floor,5,27,1,9,4",
    );
}

#[test]
fn integer_edits_keep_the_persistent_trie_layout_across_branch_changes() {
    let engine = Evaluator::new(Default::default()).unwrap();
    check(
        &engine,
        r#"
        const c = rt.core, out = [];
        for (const step of [1, -7, 32, -1024]) {
            let a = rt.mapFromArray([]), b = rt.mapFromArray([]);
            const edit = rt.compiledMapStep(a, [0], ["assoc", "inc", "less"]);
            for (let i = 0; i < 98; ++i) {
                const key = (i % 94) * step;
                a = edit(a, key, i);
                b = c.assoc(b, key, i);
            }
            out.push(c.count(a), c.get(a, 2 * step), c.hash(a) === c.hash(b),
                     JSON.stringify(a.root$LKEY) === JSON.stringify(b.root$LKEY));
        }
        return out.join();
        "#,
        "94,96,true,true,94,96,true,true,94,96,true,true,94,96,true,true",
    );
}

#[test]
fn range_folds_preserve_order_empty_input_and_user_callbacks() {
    let engine = Evaluator::new(Default::default()).unwrap();
    check(
        &engine,
        r#"
        const c = rt.core, s = rt.compiledCall;
        function run(a, b, d, pred, fn, rf, ...init) {
            const target = [s(c.reduce), rf, ...init];
            const stages = [[s(c.mapSeq), fn], [s(c.filter), pred]];
            return rt.compiledFold(target, stages, [s(c.range), a, b, d]);
        }
        let seen = 0;
        return [
            run(17, -33, -1, c.isOdd, c.inc, c.add),
            run(-44, 40, 3, c.isEven, c.dec, c.subtract, 4),
            run(-11, -1, 1, c.isPositive, c.identity, c.add),
            run(-4, 20, 1, c.isNegative, c.dec, c.multiply),
            run(-4, 3, 2, c.isZero, c.identity, c.divide, -2),
            run(-0, 30, 1, c.isZero, c.identity, c.divide, 2),
            run(1, 99, 2, c.isInteger, c.inc, c.subtract),
            run(0, 5, 1, c.isOdd, v => { seen++; return v * 2; }, c.add), seen
        ].join();
        "#,
        "-150,88,0,120,-Infinity,Infinity,-2446,8,2",
    );
}

#[test]
fn structural_inequality_still_runs_protocol_methods_and_record_getters() {
    let engine = Evaluator::new(Default::default()).unwrap();
    check(
        &engine,
        r#"
        const c = rt.core, log = [];
        rt.setDeclarationDemand(() => {}, new Set());
        log.push(c.equal(null, 0), c.equal(1, 2), c.equal("a", "b"),
                 c.equal(NaN, NaN), c.equal({}, {}));
        let reads = 0, calls = 0;
        const other = {
            get cljs$lang$kind$$LKEY() { reads++; return 65; },
            get cljs$lang$record$$LKEY() { reads++; return "r"; }
        };
        log.push(c.equal({}, other), reads);
        const value = {
            cljs$core$IEquiv$_equiv$arity$2$LKEY(self, x) { calls++; return x === 1; }
        };
        log.push(c.equal(value, 1), calls, c.equal(new Date(8), new Date(8)));
        const original = Date;
        try {
            globalThis.Date = class extends original {
                static [Symbol.hasInstance](x) { calls++; return null; }
            };
            log.push(c.equal({}, 3), calls);
        } finally { globalThis.Date = original; }
        return log.join();
        "#,
        "false,false,false,false,false,false,2,true,1,true,false,2",
    );
}

#[test]
fn host_clock_supplies_date_now_and_system_time() {
    let engine = Evaluator::new(Default::default()).unwrap();
    check(
        &engine,
        r#"
        const now = Date.now();
        const ms = new Date().getTime();
        const text = Date();
        const sys = rt.core.systemTime();
        const offset = new Date(0).getTimezoneOffset();
        return [
            Number.isFinite(now) && now > 1_500_000_000_000,
            Number.isFinite(ms) && ms >= now && ms - now < 60_000,
            typeof text === "string" && text.length > 0,
            Number.isFinite(sys) && sys > 1_500_000_000_000,
            offset === 0,
        ].join();
        "#,
        "true,true,true,true,true",
    );
}

#[test]
fn error_is_error_matches_brand_and_rejects_proxies_and_construct() {
    let engine = Evaluator::new(Default::default()).unwrap();
    check(
        &engine,
        r#"
        let ctorThrew = false;
        try { new Error.isError(); } catch (e) { ctorThrew = e instanceof TypeError; }
        return [
            typeof Error.isError === "function",
            Error.isError.length === 1,
            Error.isError(new Error("x")),
            Error.isError(new TypeError("y")),
            Error.isError({}),
            Error.isError(null),
            Error.isError("x"),
            Error.isError(new Proxy(new Error("p"), {})),
            ctorThrew,
        ].join();
        "#,
        "true,true,true,true,false,false,false,false,true",
    );
}
