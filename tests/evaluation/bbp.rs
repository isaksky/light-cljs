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
    check(&engine, r#"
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
    "#,"[[4,3,null,null,null,2,6,1,null,null,4,3,null,null,null,2,3,2,7,null,2,3,3,7,null,2,null,4,7,null],4]");
}

#[test]
fn private_brand_survives_collection_and_promotes_on_write_or_another_field() {
    let engine = Evaluator::new(EvaluatorOptions {
        memory_limit: 18 * 1024 * 1024,
        ..Default::default()
    }).unwrap();
    check(&engine, r#"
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
    "#,"3,5,true,true,4,5,true,true");
}
