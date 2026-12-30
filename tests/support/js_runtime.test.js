"use strict";

// Independent expected-value checks for the first-party runtime. No compiler
// lowering or observation encoder participates in these assertions.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const runtime = (0, eval)(fs.readFileSync(path.join(__dirname, "../../runtime/js_runtime.js"), "utf8"));
const c = runtime.core;
// Whether a value's (or its prototype's) keyed masks hold a core protocol's
// bit, the last of a duplicated name in `protocolMaskNames`.
const maskNames = /const protocolMaskNames = "([^"]+)"/.exec(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'))[1].split(' ');
const declares = (value, protocol) => { const index = maskNames.lastIndexOf(protocol); return (value['cljs$lang$protocol_mask$partition' + (index >> 5) + '$$LKEY'] & (1 << (index % 32))) !== 0; };
const throwsError = thunk => assert.throws(thunk, error => error.constructor === Error);
const v = runtime.vector(10, 20, 30);
const kw = runtime.keyword("demo", "x");

// Macro evaluators share these symbols and collections with the canonical core.
{
  const first = c.gensym(), second = c.gensym('tmp__');
  assert.equal(c.isSymbol(first), true);
  assert.equal(c.namespace(first), null);
  assert.equal(c.name(first), 'G__1');
  assert.equal(c.name(second), 'tmp__2');
  assert.equal(c.equal(first, second), false);
  assert.equal(c.get(c.hashMap(first, 42), c.symbol('G__1')), 42);
  assert.equal(c.name(c.apply(c.gensym, c.list('arg__'))), 'arg__3');
  assert.throws(() => c.gensym('x', 'y'), /Invalid arity: 2/);
  const fresh = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  assert.equal(fresh.core.name(fresh.core.gensym()), 'G__1');

  const form = c.withMeta(c.list(c.symbol('sample/m'), c.vector(1)), c.hashMap('source', true));
  const expanded = c.list(c.symbol('do'), c.first(c.rest(form)));
  const expand = c.macroexpand, expand1 = c.macroexpand1;
  assert.throws(() => expand(form), /macroexpand service is not installed/);
  assert.throws(() => expand1(form), /macroexpand-1 service is not installed/);
  runtime.setMacroexpandServices({
    macroexpand: function (value) { assert.equal(this, null); assert.equal(value, form); return expanded; },
    macroexpand1: function (value) { assert.equal(this, null); return value; }
  });
  assert.equal(expand(form), expanded);
  assert.equal(c.apply(expand1, c.list(form)), form);
  assert.equal(c.meta(expand1(form)), c.meta(form));
  assert.throws(() => fresh.core.macroexpand(form), /service is not installed/);
  assert.throws(() => expand(), /Invalid arity: 0/);
  assert.throws(() => expand1(form, form), /Invalid arity: 2/);
  assert.throws(() => runtime.setMacroexpandServices({macroexpand: 1}), TypeError);
  assert.equal(expand(form), expanded);
  const failure = {};
  runtime.setMacroexpandServices({macroexpand: () => { throw failure; }});
  assert.throws(() => expand(form), error => error === failure);
  assert.throws(() => expand1(form), /service is not installed/);
  runtime.setMacroexpandServices(null);
  assert.throws(() => expand(form), /service is not installed/);
}
console.log('gensym and configurable macro expansion service assertions passed');

assert.deepEqual(runtime.inspect(kw), {kind: "keyword", namespace: "demo", name: "x", spelling: "demo/x"});
assert.deepEqual(runtime.inspect(v), {kind: "vector", items: [10, 20, 30]});
assert.equal(c.name(kw), "x");
assert.equal(c.namespace(kw), "demo");
assert.equal(c.keyword(kw), kw);
assert.deepEqual(runtime.inspect(c.keyword(null, "x")), {kind: "keyword", namespace: null, name: "x", spelling: "x"});
assert.equal(c.namespace(c.keyword(undefined, "x")), undefined);
assert.equal(c.equal(c.keyword(null, "x"), c.keyword("x")), true);
assert.equal(c.equal(kw, c.keyword("demo/x"), c.keyword("demo", "x")), true);
assert.equal(c.equal(kw, "demo/x"), false);
assert.equal(c.equal(c.keyword("a/b/c"), c.keyword(null, "a/b/c")), true);
assert.equal(c.name(c.keyword("a/b/c")), "a");
assert.equal(c.namespace(c.keyword("a/b/c")), null);
assert.equal(runtime.inspect(c.keyword("a/b/c")).spelling, "a/b/c");
assert.equal(c.equal(c.keyword("a/b/c"), c.keyword("a")), false);
assert.equal(c.name(c.keyword("/")), "/");
assert.equal(c.namespace(c.keyword("/")), null);
assert.equal(c.namespace(c.keyword("/x")), "");
assert.equal(c.name(c.keyword("ns/")), "");
assert.equal(c.namespace(c.keyword(c.keyword("other/ns"), "x")), "ns");
assert.equal(c.name(c.keyword("ns", c.keyword("other/x"))), "x");
for (const value of [null, undefined, 1, false, {}, []]) assert.equal(c.keyword(value), null);
for (const args of [[], ["a", "x", "extra"]]) throwsError(() => c.keyword(...args));
for (const args of [[1, "x"], ["ns", null]]) throwsError(() => c.keyword(...args));
assert.equal(c.name("a/b"), "a/b");
for (const value of [null, undefined, 1, false, v, {}]) throwsError(() => c.name(value));
for (const value of [null, undefined, "x", 1, false, v]) throwsError(() => c.namespace(value));
assert.equal(c.name(kw, "ignored"), "x");
assert.equal(c.namespace(kw, "ignored"), "demo");

assert.equal(c.count(), 0);
assert.equal(c.count(null), 0);
assert.equal(c.count(v, "ignored"), 3);
assert.equal(c.count(runtime.vector()), 0);
const originalItems = [1, 2];
const copiedVector = runtime.vectorFromArray(originalItems);
originalItems[0] = 99;
originalItems.push(3);
assert.equal(Object.isFrozen(originalItems), false);
assert.deepEqual(runtime.inspect(copiedVector).items, [1, 2]);
const largeVector = runtime.vectorFromArray(Array.from({length: 150000}, (_, i) => i));
assert.equal(c.count(largeVector), 150000);
assert.equal(c.nth(largeVector, 149999), 149999);
assert.equal(c.count("\ud800\udc00"), 2);
assert.equal(c.count([]), 0);
assert.equal(c.count([1, 2]), 2);
for (const value of [false, 1, kw, {}]) throwsError(() => c.count(value));
for (const [index, expected] of [[0, 10], [-0, 10], [0.9, 10], [1.8, 20], [2.9, 30]]) {
  assert.equal(c.nth(v, index), expected);
  assert.equal(c.get(v, index), expected);
  assert.equal(v.call(null, index, "ignored"), expected);
  assert.equal(c.contains(v, index), Number.isInteger(index));
}
for (const index of [-1, -0.9, 3, Infinity, -Infinity, NaN]) {
  throwsError(() => c.nth(v, index));
  throwsError(() => v.call(null, index));
  assert.equal(c.nth(v, index, "missing"), "missing");
  assert.equal(c.get(v, index, "missing"), "missing");
  assert.equal(c.contains(v, index), false);
}
for (const index of ["0", "1.8", "", true, false, null, undefined, kw]) {
  throwsError(() => c.nth(v, index));
  throwsError(() => c.nth(null, index));
  throwsError(() => c.nth(null, index, "missing"));
  throwsError(() => v.call(null, index));
  assert.equal(c.get(v, index, "missing"), "missing");
  assert.equal(c.contains(v, index), false);
}
assert.equal(c.nth(null, 0), null);
assert.equal(c.nth(undefined, 0), undefined);
assert.equal(c.nth(null, NaN), null);
assert.equal(c.nth(null, 0, "missing"), "missing");
assert.equal(c.nth(null, 0, null), null);
assert.equal(c.nth(v, 9, null), null);
assert.equal(c.get(v, 9, null), null);
for (const f of [c.get, c.nth]) {
  for (const args of [[], [v], [v, 0, "missing", "extra"]]) throwsError(() => f(...args));
}
throwsError(() => v.call(null));
assert.equal(c.contains(), false);
assert.equal(c.contains(v), false);
assert.equal(c.get(null, 0), null);
assert.equal(c.get(undefined, 0, false), false);
assert.equal(c.get(runtime.vector(null, false, undefined), 0, "missing"), null);
assert.equal(c.get(runtime.vector(null, false, undefined), 1, "missing"), false);
assert.equal(c.get(runtime.vector(null, false, undefined), 2, "missing"), undefined);

for (const [index, expected] of [[0, "a"], [-0.9, "a"], [1.8, "b"], ["0", "a"], ["1.8", "b"], ["", "a"], [false, "a"], [true, "b"]]) {
  assert.equal(c.get("abc", index, "missing"), expected);
  assert.equal(c.contains("abc", index), true);
  if (typeof index === "number") assert.equal(c.nth("abc", index), expected);
  else throwsError(() => c.nth("abc", index));
}
for (const index of [-1, 3, null, undefined, NaN, kw, runtime.vector()]) {
  assert.equal(c.get("abc", index, "missing"), "missing");
  assert.equal(c.contains("abc", index), false);
}
assert.equal(c.nth("\ud800", 0), "\ud800");
assert.equal(c.name(c.keyword("\ud800")), "\ud800");
assert.equal(c.namespace(c.keyword("\ud800", "\udfff")), "\ud800");
assert.equal(c.get("abc", 3, undefined), undefined);
throwsError(() => c.nth("abc", 3));
assert.equal(c.nth("abc", 3, "missing"), "missing");
assert.equal(kw.call(null, v), null);
assert.equal(kw.call(null, v, "missing"), "missing");
assert.equal(kw.call(null, v, null), null);
throwsError(() => kw.call(null));
throwsError(() => kw.call(null, v, null, "extra"));

assert.equal(c.equal(), true);
assert.equal(c.equal(NaN), true);
assert.equal(c.equal(NaN, NaN), false);
assert.equal(c.equal(-0, 0), true);
assert.equal(c.equal(null, undefined), true);
assert.equal(c.equal(runtime.vector(), null), false);
assert.equal(c.equal(runtime.vector(), []), false);
assert.equal(c.equal(runtime.vector(kw, runtime.vector(null)), runtime.vector(c.keyword("demo/x"), runtime.vector(undefined))), true);
assert.equal(c.equal(runtime.vector(1, 2), runtime.vector(1)), false);
assert.equal(c.equal(runtime.vector(1), runtime.vector(2)), false);
assert.equal(c.equal(runtime.vector(NaN), runtime.vector(NaN)), false);
const nanVector = runtime.vector(NaN);
assert.equal(c.equal(nanVector, nanVector), true);
const host = {kind: "keyword", namespace: "demo", name: "x"};
assert.equal(c.equal(host, host), true);
assert.equal(c.equal(host, {...host}), false);
assert.equal(c.equal(kw, host), false);
assert.equal(c.equal(runtime.vector(host), runtime.vector(host)), true);
assert.equal(runtime.inspect(host), null);
assert.equal(runtime.inspect([10, 20, 30]), null);
assert.equal(runtime.inspect(Object.create(Object.getPrototypeOf(kw))), null);
assert.equal(runtime.inspect(Object.create(Object.getPrototypeOf(v))), null);
assert.equal(c.get([10], 0, "missing"), 10);
assert.equal(c.get({0: 10}, 0, "missing"), "missing");
assert.equal(c.nth([10], 0), 10);
assert.equal(c.nth([10], 1, "missing"), "missing");
throwsError(() => c.nth([10], 1));
throwsError(() => c.nth({}, 0, "missing"));

for (const value of [Object.getPrototypeOf(Object.getPrototypeOf(kw)), Object.getPrototypeOf(Object.getPrototypeOf(v)), runtime, runtime.inspect(v), runtime.inspect(v).items]) {
  assert.equal(Object.isFrozen(value), true);
}
assert.equal(Object.isExtensible(Object.getPrototypeOf(v)), true);
// Core roots can be temporarily rebound by CLJS binding/with-redefs.
assert.equal(Object.isSealed(c), true);
kw.name = "changed";
assert.equal(c.name(kw), "x");
assert.throws(() => { Object.getPrototypeOf(v).call = () => 99; }, TypeError);
assert.throws(() => { runtime.inspect(v).items[0] = 99; }, TypeError);
assert.equal(c.nth(v, 0), 10);
assert.equal(c.name(kw), "x");
assert.equal(Object.isFrozen(host), false);
assert.equal(Object.isFrozen(runtime.inspect(runtime.vector(host)).items[0]), false);
console.log("bounded JavaScript runtime assertions passed");

// Lists own only immutable cells and share their tails; seq views retain a
// frozen snapshot and advance offsets without copying the remaining elements.
const oneList = c.list(1, 2, 3);
assert.equal(c.rest(c.conj(oneList, 0)), oneList);
assert.equal(c.seq(oneList), oneList);
assert.equal(c.conj(oneList), oneList);
assert.equal(c.next(c.rest(c.rest(oneList))), null);
const empty = c.list();
assert.equal(c.rest(empty), empty);
assert.equal(c.rest(null), empty);
assert.equal(c.seq(empty), null);
assert.equal(c.first(empty), null);
assert.equal(c.next(empty), null);
assert.deepEqual(runtime.inspect(c.conj(null, 1, 2)), {kind: 'list', items: [2, 1]});
assert.deepEqual(runtime.inspect(c.conj(c.seq(v), 0)), {kind: 'seq', items: [0, 10, 20, 30]});
const sourceVector = c.vector(1, 2), sourceSeq = c.seq(sourceVector);
assert.equal(c.rest(c.conj(sourceSeq, 0)), sourceSeq);
assert.deepEqual(runtime.inspect(c.assoc(sourceVector, 0, 9, 2, 3)).items, [9, 2, 3]);
assert.deepEqual(runtime.inspect(sourceVector).items, [1, 2]);
assert.deepEqual(runtime.inspect(sourceSeq).items, [1, 2]);
throwsError(() => c.assoc(sourceVector, 0, 8, 99, 4));
assert.deepEqual(runtime.inspect(sourceVector).items, [1, 2]);
assert.deepEqual(runtime.inspect(c.assoc(sourceVector, .5, 9, 2)).items, [9, 2, null]);
assert.deepEqual(runtime.inspect(c.assoc(sourceVector, 0)).items, [undefined, 2]);
for (const key of [-1, -.5, 3, NaN, Infinity, '0', null]) throwsError(() => c.assoc(sourceVector, key, 9));
for (const values of [[], [1, 2], [kw, c.vector(1)], [null, undefined, false]]) {
  const valuesByKind = [c.vector(...values), c.list(...values)];
  if (values.length) valuesByKind.push(c.seq(c.vector(...values)));
  for (const a of valuesByKind) for (const b of valuesByKind) {
    assert.equal(c.equal(a, b), true);
    assert.equal(runtime.hash(a), runtime.hash(b));
  }
}
assert.equal(runtime.hash(null), runtime.hash(undefined));
assert.equal(runtime.hash(0), runtime.hash(-0));
const hostFunction = () => 1;
assert.equal(runtime.hash(host), runtime.hash(host));
assert.equal(runtime.hash(hostFunction), runtime.hash(hostFunction));
assert.notEqual(runtime.hash(host), runtime.hash({...host}));
assert.equal(c.equal(c.list(NaN), c.vector(NaN)), false);
assert.equal(c.equal(c.list(), null), false);
assert.equal(c.equal(c.seq('ab'), c.list('a', 'b')), true);
const sx = c.symbol('a', 'x');
assert.equal(c.symbol(sx), sx);
assert.equal(c.equal(sx, c.symbol('a/x')), true);
assert.equal(c.equal(sx, c.keyword('a/x')), false);
assert.equal(runtime.hash(sx), runtime.hash(c.symbol('a/x')));
assert.equal(c.name(sx), 'x');
assert.equal(c.namespace(sx), 'a');
assert.equal(sx.call(null, oneList, false), false);
for (const args of [[null], [1], [false], [], ['a','x',1]]) throwsError(() => c.symbol(...args));
assert.equal(c.name(c.symbol('/x')), '/x');
assert.equal(c.namespace(c.symbol('/x')), null);
assert.equal(c.name(c.symbol('a/b/c')), 'b/c');
assert.equal(c.name(c.keyword(c.symbol('a/b/c'))), 'b/c');
assert.equal(c.name(c.symbol(c.keyword('a/b/c'))), 'b/c');
assert.equal(c.namespace(c.symbol(undefined, 'x')), undefined);
assert.equal(c.name(c.symbol('\ud800')), '\ud800');
throwsError(() => sx.call(null));
throwsError(() => sx.call(null, null, 1, 2));
assert.equal(sx.call(null, null), null);
for (const value of [oneList, sourceSeq, c.conj(sourceSeq, 0), empty, sx]) {
  assert.equal(Object.isFrozen(value), false);
  assert.equal(Object.isFrozen(Object.getPrototypeOf(Object.getPrototypeOf(value))), true);
  assert.equal(runtime.inspect(Object.create(Object.getPrototypeOf(value))), null);
  const observation = runtime.inspect(value);
  assert.equal(Object.isFrozen(observation), true);
  if (observation.items) assert.equal(Object.isFrozen(observation.items), true);
  if (observation.kind !== 'symbol') {
    assert.equal(value.call, undefined);
    assert.equal(c.get(value, 0, 'missing'), 'missing');
    assert.equal(c.contains(value, 0), false);
  }
}
const ownedListArray = [1, 2];
const ownedList = runtime.listFromArray(ownedListArray);
ownedListArray[0] = 9;
assert.deepEqual(runtime.inspect(ownedList).items, [1, 2]);
assert.equal(Object.isFrozen(ownedListArray), false);
for (const current of [oneList, empty]) {
  for (const i of [-1, -.5, .5, Infinity, NaN, 99]) {
    assert.equal(c.nth(current, i, 'missing'), 'missing');
    throwsError(() => c.nth(current, i));
  }
}
assert.equal(c.nth(c.seq(sourceVector), .5, 'missing'), undefined);
assert.equal(c.nth(c.rest(sourceVector), -1), 1);
assert.equal(c.nth(c.seq('ab'), .5, 'missing'), undefined);
assert.equal(c.nth(c.rest('ab'), -1), 'a');
assert.equal(c.nth(c.seq(largeVector), .5, 'missing'), 'missing');
assert.equal(c.nth(c.conj(c.seq(sourceVector), 0), 1.5, 'missing'), undefined);
assert.deepEqual(runtime.inspect(c.seq('\ud83d\ude00')).items, ['\ud83d', '\ude00']);
// 100,000 cells/views would expose repeated tail copying as quadratic work.
const longItems = Array.from({length: 100000}, (_, i) => i);
const longList = runtime.listFromArray(longItems);
const longVector = runtime.vectorFromArray(longItems);
for (const collection of [longList, longVector]) {
  let traversed = 0;
  for (let current = c.seq(collection); current !== null; current = c.next(current)) {
    assert.equal(c.first(current), traversed++);
    assert.equal(c.count(current), 100001 - traversed);
  }
  assert.equal(traversed, 100000);
}
assert.equal(c.nth(longList, 99999), 99999);
assert.equal(c.equal(longList, longVector), true);
assert.equal(runtime.hash(longList), runtime.hash(longVector));
console.log('symbol, list, sequence and update assertions passed');

// Immutable structural-key maps: keys, values and hashes cannot be replaced
// through escaped wrappers, entry observations or callable prototypes.
const k = c.keyword('k'), nested = c.vector(c.list(1, 2));
const m0 = c.hashMap(k, nested, c.vector(1, 2), 'pair', '__proto__', false, null, undefined);
assert.equal(c.get(m0, c.list(1, 2)), 'pair');
assert.equal(c.get(m0, c.seq(c.vector(1, 2))), 'pair');
assert.equal(c.get(m0, '__proto__', 'missing'), false);
assert.equal(c.get(m0, undefined, 'missing'), undefined);
assert.equal(c.contains(m0, undefined), true);
assert.equal(c.get(m0, 'absent', 'missing'), 'missing');
assert.equal(c.contains(m0, 'absent'), false);
assert.equal(k.call(null, m0), nested);
assert.equal(m0.call(null, k), nested);
assert.equal(m0.call(null, 'absent', false), false);
throwsError(() => m0.call(null));
throwsError(() => m0.call(null, k, null, false));
const m1 = c.assoc(m0, k, c.conj(nested, 3), c.list(1, 2), 'changed', 'new');
const m2 = c.dissoc(m1, k, c.seq(c.vector(1, 2)), null);
assert.equal(c.get(m0, k), nested);
assert.equal(c.get(m0, c.vector(1, 2)), 'pair');
assert.equal(c.get(m1, c.vector(1, 2)), 'changed');
assert.equal(c.get(m1, 'new', 'missing'), null);
assert.equal(c.count(m0), 4);
assert.equal(c.count(m1), 5);
assert.equal(c.count(m2), 2);
assert.equal(c.dissoc(m0), m0);
assert.equal(c.dissoc(null, k), null);
assert.equal(c.dissoc(undefined, k), undefined);
assert.equal(c.conj(m0, null), m0);
const originalKey = runtime.inspect(m0).entries[1][0];
assert.equal(runtime.inspect(m1).entries[1][0], originalKey);
assert.equal(c.first(c.get(m0, k)), c.first(c.get(m1, k)));
assert.equal(c.equal(c.assoc(null, k, 1), c.hashMap(k, 1)), true);
const reverse = c.hashMap(null, undefined, '__proto__', false, c.list(1, 2), 'pair', c.keyword('k'), c.vector(c.vector(1, 2)));
assert.equal(c.equal(m0, reverse), true);
assert.equal(runtime.hash(m0), runtime.hash(reverse));
assert.equal(c.get(c.hashMap(m0, 99), reverse), 99);
assert.equal(c.equal(c.hashMap(k, null), c.hashMap(k, undefined)), true);
assert.equal(c.equal(c.hashMap(k, null), c.hashMap('different', null)), false);
assert.equal(c.equal(c.hashMap(), c.vector()), false);
assert.equal(c.equal(c.hashMap(k, 1), c.hashMap(k, 2)), false);
assert.equal(c.equal(c.hashMap(k, 1), c.hashMap()), false);
const distinctNames = c.hashMap('k', 1, k, 2, c.symbol('k'), 3);
assert.equal(c.count(distinctNames), 3);
assert.equal(c.symbol('k').call(null, distinctNames), 3);
const foreign1 = {}, foreign2 = {}, foreignMap = c.hashMap(foreign1, 1, foreign2, 2, hostFunction, 3);
foreign1.value = 'changed';
assert.equal(c.get(foreignMap, foreign1), 1);
assert.equal(c.get(foreignMap, foreign2), 2);
assert.equal(c.get(foreignMap, hostFunction), 3);
assert.equal(c.get(foreignMap, {}), null);
assert.equal(Object.isFrozen(foreign1), false);
// Actual polynomial-hash collisions, including nested sequential/map keys.
assert.equal(runtime.hash('Aa'), runtime.hash('BB'));
for (const [a, b] of [['Aa', 'BB'], [c.vector('Aa'), c.list('BB')], [c.hashMap('Aa', 1), c.hashMap('BB', 1)]]) {
  assert.equal(runtime.hash(a), runtime.hash(b));
  assert.equal(c.equal(a, b), false);
  const collision = c.hashMap(a, 'a', b, 'b');
  assert.equal(c.count(collision), 2);
  assert.equal(c.get(collision, a), 'a');
  assert.equal(c.get(collision, b), 'b');
  assert.equal(c.get(c.assoc(collision, a, 'new'), b), 'b');
  assert.equal(c.get(c.dissoc(collision, a), b), 'b');
}
assert.equal(c.seq(c.hashMap()), null);
assert.equal(c.rest(c.hashMap()), empty);
assert.equal(c.next(c.hashMap()), null);
assert.equal(c.count(c.seq(m0)), c.count(m0));
for (let current = c.seq(m0); current !== null; current = c.next(current)) {
  const entry = c.first(current);
  assert.equal(runtime.inspect(entry).kind, 'vector');
  assert.equal(c.count(entry), 2);
  assert.equal(c.get(m0, c.nth(entry, 0)), c.nth(entry, 1));
}
for (const member of [c.vector(), c.vector(k), c.list(k, 1), c.list(c.vector(k, 1), 99), false, 1, 'x']) {
  throwsError(() => c.conj(m0, member));
  assert.equal(c.count(m0), 4);
  assert.equal(c.get(m0, k), nested);
}
assert.equal(c.equal(c.conj(c.hashMap(), c.vector(k, 1, 2)), c.hashMap(k, 1)), true);
assert.equal(c.equal(c.conj(c.hashMap(), c.list(c.vector(k, 1))), c.hashMap(k, 1)), true);
assert.equal(c.equal(c.conj(c.hashMap(), c.seq(c.vector(c.vector(k, 1)))), c.hashMap(k, 1)), true);
assert.equal(c.equal(c.conj(c.hashMap(), m0), m0), true);
for (const args of [[k], [k, 1, 'odd']]) throwsError(() => c.hashMap(...args));
for (const value of [v, oneList, false, 1, {}]) throwsError(() => c.dissoc(value, k));
const suppliedPairs = [k, nested];
const copiedMap = runtime.mapFromArray(suppliedPairs);
suppliedPairs[1] = 99;
assert.equal(Object.isFrozen(suppliedPairs), false);
assert.equal(c.get(copiedMap, k), nested);
const mapObservation = runtime.inspect(m0);
for (const value of [Object.getPrototypeOf(Object.getPrototypeOf(m0)), mapObservation, mapObservation.entries, ...mapObservation.entries])
  assert.equal(Object.isFrozen(value), true);
assert.throws(() => { mapObservation.entries[0][1] = 99; }, TypeError);
assert.throws(() => { mapObservation.entries.push([1, 2]); }, TypeError);
assert.throws(() => { Object.getPrototypeOf(m0).call = () => 99; }, TypeError);
m0.hash = 0;
assert.equal(c.get(c.hashMap(m0, 9), reverse), 9);
assert.equal(runtime.inspect(Object.create(Object.getPrototypeOf(m0))), null);
// Retain every version across repeated replacements and deletions.
const retained = [c.hashMap(k, 0)];
for (let i = 1; i <= 512; i++) retained.push(c.assoc(retained.at(-1), k, i, i, nested));
for (let i = 0; i < retained.length; i++) {
  assert.equal(c.get(retained[i], k), i);
  assert.equal(c.count(retained[i]), i + 1);
}
console.log('structural map, collision, sharing and mutation assertions passed');

// Hash maps are hash array mapped tries (light-cljs-235): built one `assoc`
// at a time, at once or through a transient, past array nodes and down to
// collisions, they agree on count, lookup, equality, hash and traversal, and
// every version survives later updates.
{
  const n = 3000, keys = [];
  for (let i = 0; i < n; i++) keys.push(i % 3 === 0 ? i : i % 3 === 1 ? 'k' + i : c.keyword('n', 'k' + i));
  const order = m => runtime.inspect(m).entries.map(([key]) => key);
  let built = c.hashMap();
  const versions = [];
  for (let i = 0; i < n; i++) {
    built = c.assoc(built, keys[i], i);
    if (i % 499 === 0) versions.push([built, i + 1]);
  }
  const whole = runtime.mapFromArray(keys.flatMap((key, i) => [key, i]), 'hash-map');
  let editing = c.transient(c.arrayMap());
  for (let i = 0; i < n; i++) editing = c.assocBang(editing, keys[i], i);
  const viaTransient = c.persistentBang(editing);
  for (const m of [built, whole, viaTransient]) {
    assert.equal(c.count(m), n);
    assert.equal(c.equal(m, built), true);
    assert.equal(c.hash(m), c.hash(whole));
    assert.deepEqual(order(m), order(whole));
    for (let i = 0; i < n; i++) assert.equal(c.get(m, keys[i]), i);
    assert.equal(c.get(m, 'absent', 'missing'), 'missing');
  }
  assert.equal(c.equal(built, c.assoc(built, keys[7], 'changed')), false);
  for (const [version, count] of versions) {
    assert.equal(c.count(version), count);
    assert.equal(c.get(version, keys[count - 1]), count - 1);
    assert.equal(c.get(version, keys[count], 'missing'), 'missing');
  }
  let removed = built;
  for (let i = 0; i < n; i += 2) removed = c.dissoc(removed, keys[i]);
  assert.equal(c.count(removed), n / 2);
  assert.equal(c.count(c.dissoc(removed, keys[0], 'absent')), n / 2);
  const remaining = keys.flatMap((key, i) => i % 2 ? [key, i] : []);
  assert.equal(c.equal(removed, runtime.mapFromArray(remaining, 'hash-map')), true);
  assert.deepEqual(order(removed), order(runtime.mapFromArray(remaining, 'hash-map')));
  for (let i = 0; i < n; i++) assert.equal(c.get(removed, keys[i], 'missing'), i % 2 ? i : 'missing');
  assert.equal(c.count(built), n);
  assert.equal(c.count(c.reduce((m, key) => c.dissoc(m, key), built, c.vector(...keys))), 0);
  // Keys hash as they compare: -0 is 0, nil is undefined, a list finds a
  // vector, NaN finds nothing, and same-named strings, keywords and symbols
  // stay apart.
  assert.equal(c.get(c.assoc(built, -0, 'zero'), 0), 'zero');
  assert.equal(c.count(c.assoc(built, -0, 'zero')), n);
  const withNil = c.assoc(built, undefined, 'nil');
  assert.equal(c.get(withNil, null), 'nil');
  assert.equal(c.count(withNil), n + 1);
  assert.equal(order(withNil)[0], undefined);
  assert.equal(c.count(c.dissoc(withNil, null)), n);
  assert.equal(c.get(c.assoc(built, c.vector(1, 2), 'pair'), c.list(1, 2)), 'pair');
  const nan = c.assoc(c.assoc(built, NaN, 1), NaN, 2);
  assert.equal(c.count(nan), n + 2);
  assert.equal(c.get(nan, NaN, 'missing'), 'missing');
  assert.equal(c.count(c.assoc(built, 'x', 1, c.keyword(null, 'x'), 2, c.symbol(null, 'x'), 3)), n + 3);
  // Keys of equal hash share a collision node.
  const collided = c.assoc(c.assoc(built, 'Aa', 'a'), 'BB', 'b');
  assert.equal(c.hash('Aa'), c.hash('BB'));
  assert.deepEqual([c.get(collided, 'Aa'), c.get(collided, 'BB'), c.count(collided)], ['a', 'b', n + 2]);
  assert.equal(c.get(c.dissoc(collided, 'Aa'), 'BB'), 'b');
  const marked = c.withMeta(built, c.hashMap('m', 1));
  assert.equal(c.get(c.meta(c.dissoc(c.assoc(marked, 'k', 1), 'k')), 'm'), 1);
  // A transient over a hash map edits its own copy of the trie.
  let editing2 = c.transient(built);
  for (let i = 0; i < n; i += 3) editing2 = c.assocBang(editing2, keys[i], 'x' + i);
  for (let i = 1; i < n; i += 3) editing2 = c.dissocBang(editing2, keys[i]);
  editing2 = c.assocBang(c.assocBang(editing2, null, 'nil'), 'Aa', 'a', 'BB', 'b');
  assert.equal(c.count(editing2), n - n / 3 + 3);
  const edited = c.persistentBang(editing2);
  assert.equal(c.get(editing2, keys[0]), 'x0');
  const expected = keys.flatMap((key, i) => i % 3 === 1 ? [] : [key, i % 3 ? i : 'x' + i]).concat([null, 'nil', 'Aa', 'a', 'BB', 'b']);
  assert.equal(c.equal(edited, runtime.mapFromArray(expected, 'hash-map')), true);
  assert.deepEqual(order(edited), order(runtime.mapFromArray(expected, 'hash-map')));
  assert.deepEqual([c.count(built), c.get(built, keys[3]), c.get(built, keys[1])], [n, 3, 1]);
  // A transient changes in place the nodes and payload it made (light-cljs-249).
  // What `persistent!` returns never changes: two later transients of it edit
  // their own copies, and one emptied to nothing, through array nodes packed
  // back into bitmap nodes, and filled again agrees with a map built at once.
  const unchanged = (m, count, value) => {
    assert.equal(c.count(m), count);
    for (let i = 0; i < n; i++) assert.equal(c.get(m, keys[i], 'missing'), value(i));
  };
  let growing = c.transient(c.hashMap());
  for (let i = 0; i < n; i++) growing = c.assocBang(growing, keys[i], i);
  const grown = c.persistentBang(growing);
  assert.throws(() => c.assocBang(growing, 'late', 1), /assoc! after persistent!/);
  assert.throws(() => c.dissocBang(growing, keys[0]), /dissoc! after persistent!/);
  assert.deepEqual(order(grown), order(whole));
  let halved = c.transient(grown), negated = c.transient(grown);
  for (let i = 0; i < n; i += 2) {
    halved = c.dissocBang(halved, keys[i]);
    negated = c.assocBang(negated, keys[i], -i);
  }
  unchanged(grown, n, i => i);
  assert.deepEqual(order(grown), order(whole));
  const half = c.persistentBang(halved), negative = c.persistentBang(negated);
  unchanged(half, n / 2, i => i % 2 ? i : 'missing');
  unchanged(negative, n, i => i % 2 ? i : -i);
  assert.deepEqual(order(half), order(removed));
  let emptied = c.transient(negative);
  for (const key of keys) emptied = c.dissocBang(emptied, key);
  assert.equal(c.count(emptied), 0);
  assert.equal(c.get(emptied, keys[1], 'missing'), 'missing');
  for (let i = 0; i < n; i++) emptied = c.assocBang(emptied, keys[i], i);
  const refilled = c.persistentBang(emptied);
  assert.equal(c.equal(refilled, whole), true);
  assert.deepEqual(order(refilled), order(whole));
  unchanged(negative, n, i => i % 2 ? i : -i);
  unchanged(grown, n, i => i);
}
console.log('hash array mapped trie assertions passed');

assert.equal(c.dissoc(), null);
const undefinedKeyMap = c.hashMap(undefined, 1);
assert.equal(runtime.inspect(c.assoc(undefinedKeyMap, null, 2)).entries[0][0], undefined);
assert.equal(c.get(undefinedKeyMap, null), 1);

// Set membership uses structural hashes/equality and retains the first member.
const setVector = c.vector(1, 2), setList = c.list(1, 2);
const s0 = c.hashSet(setVector, setList, null, false, c.hashMap(k, nested));
assert.equal(c.count(s0), 4);
assert.equal(c.get(s0, setList), setVector);
assert.equal(s0.call(null, setList), setVector);
assert.equal(c.get(s0, undefined, 'missing'), null);
assert.equal(c.get(s0, false, 'missing'), false);
assert.equal(s0.call(null, false, 'missing'), false);
assert.equal(c.contains(s0, undefined), true);
assert.equal(c.contains(s0, false), true);
assert.equal(c.contains(s0, 'missing'), false);
assert.equal(s0.call(null, 123), null);
assert.equal(s0.call(null, 123, false), false);
throwsError(() => s0.call(null));
throwsError(() => s0.call(null, 1, 2, 3));
const s1 = c.conj(s0, setList, 9, 9), s2 = c.disj(s1, c.list(1, 2), null, 123);
assert.equal(c.count(s0), 4);
assert.equal(c.count(s1), 5);
assert.equal(c.count(s2), 3);
assert.equal(c.get(s1, setList), setVector);
assert.equal(c.contains(s2, setVector), false);
assert.equal(c.get(s0, c.hashMap(k, c.list(c.vector(1, 2)))) , runtime.inspect(s0).items[3]);
assert.equal(c.get(s1, runtime.inspect(s0).items[3]), runtime.inspect(s0).items[3]);
assert.equal(c.disj(s0), s0);
assert.equal(c.disj(123), 123);
assert.equal(c.disj(null, 1), null);
assert.equal(c.disj(undefined), undefined);
assert.equal(c.disj(undefined, 1), null);
assert.equal(c.disj(), null);
assert.equal(c.equal(c.disj(s0, 'missing'), s0), true);
const reverseSet = c.hashSet(c.hashMap(k, c.list(c.vector(1, 2))), false, undefined, setList);
assert.equal(c.equal(s0, reverseSet), true);
assert.equal(runtime.hash(s0), runtime.hash(reverseSet));
assert.equal(c.get(c.hashMap(s0, 'set key'), reverseSet), 'set key');
assert.equal(c.get(c.hashSet(s0), reverseSet), s0);
assert.equal(c.equal(c.hashSet(1), c.hashSet(2)), false);
assert.equal(c.equal(c.hashSet(1), c.hashSet(1, 2)), false);
for (const x of [c.vector(1), c.list(1), c.hashMap(1, 1), new Set([1]), [1]]) {
  assert.equal(c.equal(c.hashSet(1), x), false);
  assert.equal(c.equal(x, c.hashSet(1)), false);
}
for (const [a, b] of [['Aa', 'BB'], [c.vector('Aa'), c.list('BB')], [c.hashSet('Aa'), c.hashSet('BB')]]) {
  assert.equal(runtime.hash(a), runtime.hash(b));
  const collision = c.hashSet(a, b);
  assert.equal(c.count(collision), 2);
  assert.equal(c.get(collision, a), a);
  assert.equal(c.get(collision, b), b);
  assert.equal(c.get(c.disj(collision, a), b), b);
  assert.equal(c.contains(c.disj(collision, a), a), false);
}
const inputMembers = [setVector, false], copiedSet = runtime.setFromArray(inputMembers);
inputMembers[0] = 99; inputMembers.push(9);
assert.equal(Object.isFrozen(inputMembers), false);
assert.equal(c.get(copiedSet, setList), setVector);
assert.equal(c.count(copiedSet), 2);
const setObservation = runtime.inspect(s0);
for (const value of [Object.getPrototypeOf(Object.getPrototypeOf(s0)), setObservation, setObservation.items])
  assert.equal(Object.isFrozen(value), true);
assert.throws(() => {setObservation.items[0] = 99;}, TypeError);
assert.throws(() => {setObservation.items.push(9);}, TypeError);
assert.throws(() => {Object.getPrototypeOf(s0).call = () => 99;}, TypeError);
s0.hash = 0;
assert.equal(runtime.inspect(Object.create(Object.getPrototypeOf(s0))), null);
const hostSet = new Set([1]), hostMember = {value: 1}, identitySet = c.hashSet(hostSet, hostMember, hostFunction);
hostSet.add(2); hostMember.value = 2;
assert.equal(c.count(identitySet), 3);
assert.equal(c.get(identitySet, hostSet), hostSet);
assert.equal(c.contains(identitySet, {value: 2}), false);
assert.equal(c.contains(identitySet, hostFunction), true);
assert.equal(Object.isFrozen(hostSet), false);
assert.equal(Object.isFrozen(hostMember), false);
assert.equal(runtime.inspect(hostSet), null);
assert.equal(c.get(hostSet, 1, 'missing'), 'missing');
for (const x of [hostSet, c.vector(), c.hashMap(), 1, false]) throwsError(() => c.disj(x, 1));
assert.equal(c.seq(c.hashSet()), null);
assert.equal(c.first(c.hashSet()), null);
assert.equal(c.rest(c.hashSet()), empty);
assert.equal(c.next(c.hashSet()), null);
assert.equal(runtime.inspect(c.seq(s0)).kind, 'seq');
let seenSet = c.hashSet(), setVisits = 0;
for (let current = c.seq(s0); current !== null; current = c.next(current)) {
  assert.equal(c.count(current), c.count(s0) - setVisits);
  assert.equal(c.contains(s0, c.first(current)), true);
  assert.equal(c.contains(seenSet, c.first(current)), false);
  seenSet = c.conj(seenSet, c.first(current)); setVisits++;
}
assert.equal(setVisits, c.count(s0));
assert.equal(c.equal(seenSet, s0), true);
const setVersions = [c.hashSet(nested)];
for (let i = 0; i < 512; i++) setVersions.push(c.conj(setVersions.at(-1), i));
for (let i = 0; i < setVersions.length; i++) {
  assert.equal(c.count(setVersions[i]), i + 1);
  assert.equal(c.get(setVersions[i], nested), nested);
  assert.equal(c.contains(setVersions[i], i), false);
  assert.equal(c.count(c.disj(setVersions[i], nested)), i);
}
const undefinedSet = c.hashSet(undefined, null);
assert.equal(c.count(undefinedSet), 1);
assert.equal(c.get(undefinedSet, null, 'missing'), undefined);
assert.equal(c.contains(undefinedSet, null), true);
assert.equal(runtime.inspect(undefinedSet).items[0], undefined);
assert.equal(runtime.hash(c.hashSet(-0)), runtime.hash(c.hashSet(0)));
assert.equal(c.equal(c.hashSet(NaN), c.hashSet(NaN)), false);
const nanSet = c.hashSet(NaN);
assert.equal(c.equal(nanSet, nanSet), true);
console.log('structural set, collision, representative, sharing and mutation assertions passed');

// Hash sets keep their members in a trie, as hash maps (light-cljs-236):
// built one `conj` at a time, at once, with `set` and `into` and through a
// transient, past array nodes and down to collisions, they agree on count,
// lookup, equality, hash and traversal, and every version survives later
// updates.
{
  const n = 3000, keys = [];
  for (let i = 0; i < n; i++) keys.push(i % 3 === 0 ? i : i % 3 === 1 ? 'k' + i : c.keyword('n', 'k' + i));
  const order = s => runtime.inspect(s).items;
  let built = c.hashSet();
  const versions = [];
  for (let i = 0; i < n; i++) {
    built = c.conj(built, keys[i]);
    if (i % 499 === 0) versions.push([built, i + 1]);
  }
  const whole = runtime.setFromArray(keys);
  let editing = c.transient(c.hashSet());
  for (let i = 0; i < n; i++) editing = c.conjBang(editing, keys[i]);
  const viaTransient = c.persistentBang(editing);
  const viaSet = c.set(c.vector(...keys)), viaInto = c.into(c.hashSet(), c.vector(...keys));
  for (const s of [built, whole, viaTransient, viaSet, viaInto]) {
    assert.equal(c.count(s), n);
    assert.equal(c.equal(s, built), true);
    assert.equal(c.equal(built, s), true);
    assert.equal(c.hash(s), c.hash(whole));
    assert.deepEqual(order(s), order(whole));
    for (let i = 0; i < n; i++) {
      assert.equal(c.get(s, keys[i]), keys[i]);
      assert.equal(s.call(null, keys[i]), keys[i]);
      assert.equal(s.has(keys[i]), true);
    }
    assert.equal(c.get(s, 'absent', 'missing'), 'missing');
    assert.equal(c.contains(s, 'absent'), false);
  }
  // The hash is that of the members, which an array set of a few also has.
  assert.equal(c.hash(c.disj(whole, ...keys.slice(3))), c.hash(c.hashSet(...keys.slice(0, 3))));
  assert.equal(c.conj(built, keys[5]), built);
  assert.equal(c.equal(built, c.conj(c.disj(built, keys[7]), 'other')), false);
  for (const [version, count] of versions) {
    assert.equal(c.count(version), count);
    assert.equal(c.contains(version, keys[count - 1]), true);
    assert.equal(c.contains(version, keys[count]), false);
  }
  let removed = built;
  for (let i = 0; i < n; i += 2) removed = c.disj(removed, keys[i]);
  assert.equal(c.count(removed), n / 2);
  assert.equal(c.disj(removed, keys[0], 'absent'), removed);
  const remaining = keys.filter((_, i) => i % 2);
  assert.equal(c.equal(removed, runtime.setFromArray(remaining)), true);
  assert.deepEqual(order(removed), order(runtime.setFromArray(remaining)));
  for (let i = 0; i < n; i++) assert.equal(c.contains(removed, keys[i]), i % 2 === 1);
  assert.equal(c.count(c.disj(built, ...keys)), 0);
  assert.equal(c.count(built), n);
  // Members hash as they compare: -0 is 0, nil is undefined, a list finds a
  // vector, NaN finds nothing, and same-named strings, keywords and symbols
  // stay apart; members of equal hash share a collision node.
  assert.equal(c.conj(built, -0), built);
  const withNil = c.conj(built, undefined);
  assert.equal(c.get(withNil, null, 'missing'), undefined);
  assert.equal(c.count(withNil), n + 1);
  assert.equal(order(withNil)[0], undefined);
  assert.equal(c.count(c.disj(withNil, null)), n);
  const pair = c.vector(1, 2);
  assert.equal(c.get(c.conj(built, pair), c.list(1, 2)), pair);
  const nan = c.conj(c.conj(built, NaN), NaN);
  assert.equal(c.count(nan), n + 2);
  assert.equal(c.contains(nan, NaN), false);
  assert.equal(c.count(c.conj(built, 'x', c.keyword(null, 'x'), c.symbol(null, 'x'))), n + 3);
  const collided = c.conj(built, 'Aa', 'BB');
  assert.deepEqual([c.get(collided, 'Aa'), c.get(collided, 'BB'), c.count(collided)], ['Aa', 'BB', n + 2]);
  assert.equal(c.get(c.disj(collided, 'Aa'), 'BB'), 'BB');
  assert.equal(c.contains(c.disj(collided, 'Aa'), 'Aa'), false);
  // Metadata survives conj, disj and empty, which keeps the set's kind.
  const marked = c.withMeta(built, c.hashMap('m', 1));
  assert.equal(c.get(c.meta(c.disj(c.conj(marked, 'k'), 'k')), 'm'), 1);
  assert.equal(c.get(c.meta(c.conj(marked, keys[3])), 'm'), 1);
  assert.equal(c.equal(marked, built), true);
  const emptied = c.empty(marked);
  assert.deepEqual([c.count(emptied), c.get(c.meta(emptied), 'm')], [0, 1]);
  assert.deepEqual(order(c.conj(emptied, ...keys)), order(whole));
  // A transient over a hash set edits its own copy of the trie; its lookup
  // returns the query, as upstream's TransientHashSet.
  let editing2 = c.transient(built);
  for (let i = 0; i < n; i += 3) editing2 = c.disjBang(editing2, keys[i]);
  editing2 = c.conjBang(editing2, null, 'Aa', 'BB', keys[1]);
  assert.equal(c.count(editing2), n - n / 3 + 3);
  assert.equal(c.get(editing2, keys[0], 'missing'), 'missing');
  const query = c.list(1, 2);
  editing2 = c.conjBang(editing2, pair);
  assert.equal(c.get(editing2, query), query);
  const edited = c.persistentBang(editing2);
  assert.throws(() => c.conjBang(editing2, 'late'), /conj! after persistent!/);
  assert.equal(c.get(editing2, keys[1]), keys[1]);
  const expected = keys.filter((_, i) => i % 3).concat([null, 'Aa', 'BB', pair]);
  assert.equal(c.equal(edited, runtime.setFromArray(expected)), true);
  assert.deepEqual(order(edited), order(runtime.setFromArray(expected)));
  assert.deepEqual([c.count(built), c.contains(built, keys[3]), c.contains(built, 'Aa')], [n, true, false]);
  // What `persistent!` returns never changes: later transients edit their own
  // copies.
  let halved = c.transient(viaTransient), refilled = c.transient(viaTransient);
  for (let i = 0; i < n; i += 2) halved = c.disjBang(halved, keys[i]);
  for (let i = 0; i < n; i++) refilled = c.disjBang(refilled, keys[i]);
  assert.equal(c.count(refilled), 0);
  for (let i = 0; i < n; i++) refilled = c.conjBang(refilled, keys[i]);
  assert.deepEqual(order(c.persistentBang(halved)), order(removed));
  assert.deepEqual(order(c.persistentBang(refilled)), order(whole));
  assert.equal(c.count(viaTransient), n);
  assert.deepEqual(order(viaTransient), order(whole));
  // From review: a set the public constructor built of nil has no kind, and
  // a lookup gives its member array a root; past 8 members its transient, or
  // `conj`, still makes a hash set, which a transient looks up after
  // persistence.
  const kindless = c.PersistentHashSet(null, null, null);
  assert.equal(c.get(kindless, 'missing'), null);
  let grown = c.transient(kindless);
  for (let i = 0; i < 9; i++) grown = c.conjBang(grown, i);
  const persisted = c.persistentBang(grown);
  assert.deepEqual([c.count(persisted), c.get(grown, 0), c.get(persisted, 8)], [9, 0, 8]);
  assert.deepEqual(order(persisted), order(runtime.setFromArray([0, 1, 2, 3, 4, 5, 6, 7, 8])));
  let conjoined = kindless;
  for (let i = 0; i < 9; i++) conjoined = c.conj(conjoined, i);
  assert.equal(c.equal(conjoined, persisted), true);
  assert.deepEqual(order(conjoined), order(persisted));
}
console.log('hash set trie assertions passed');

assert.equal(c.count(runtime.setFromArray(Array(150000).fill(nested))), 1);

// Finite reductions use the ordinary call method afresh at each step and never
// invoke a completion arity. Empty/singleton paths preserve marker identity.
const marker = c.reduced(v), nestedMarker = c.reduced(marker);
assert.equal(c.isReduced(marker), true);
assert.equal(c.isReduced(Object.create(Object.getPrototypeOf(marker))), false);
assert.equal(c.isReduced({val: v}), false);
assert.equal(c.deref(marker), v);
assert.equal(c.deref(nestedMarker), marker);
assert.equal(c.unreduced(nestedMarker), marker);
assert.equal(c.unreduced(v), v);
assert.deepEqual(runtime.inspect(marker), {kind: 'opaque'});
for (const value of [Object.getPrototypeOf(Object.getPrototypeOf(marker))]) assert.equal(Object.isFrozen(value), true);
assert.equal(c.equal(c.reduced(1), c.reduced(1)), false);
assert.equal(c.equal(marker, marker), true);
assert.equal(c.deref(c.reduced(host)), host);
assert.equal(Object.isFrozen(host), false);
// The public Reduced val slot is live, just like direct positional construction.
marker.val = 9;
assert.equal(c.deref(marker), 9);
marker.val = v;
const forgedReduced = Object.create(Object.getPrototypeOf(marker));
assert.throws(() => { forgedReduced.val = 9; }, /Expected Reduced/);
assert.equal(c.isReduced(forgedReduced), false);
for (const value of [null, undefined, 0, {}, c.vector(), c.list()]) throwsError(() => c.deref(value));
for (const collection of [null, undefined, c.vector(), c.list(), c.hashMap(), c.hashSet(), '', c.seq(c.vector())]) {
  assert.equal(c.reduce(null, marker, collection), marker);
  assert.equal(c.reduce(function() {assert.equal(arguments.length, 0); return marker;}, collection), marker);
}
for (const collection of [c.vector(marker), c.list(marker), c.hashSet(marker), c.seq(c.vector(marker))]) {
  assert.equal(c.reduce(null, collection), marker);
  const result = c.reduce((acc, item) => c.reduced(c.reduced(item)), 0, collection);
  assert.equal(c.isReduced(result), true);
  assert.equal(c.deref(result), marker);
}
const callTrace = [];
const reducer = {
  get call() {
    callTrace.push('get');
    return function(self, a, b) {
      assert.equal(this, reducer);
      assert.equal(self, null);
      assert.equal(arguments.length, 3);
      callTrace.push([a,b]);
      return a+b;
    };
  }
};
assert.equal(c.reduce(reducer, 0, c.vector(1,2,3)), 6);
assert.deepEqual(callTrace, ['get',[0,1],'get',[1,2],'get',[3,3]]);
let steps = 0;
const thrown = {exact: 'thrown identity'};
const changingReducer = {get call() {
  if (steps) throw thrown;
  return (_self,a,b) => {steps++; return a+b;};
}};
assert.throws(() => c.reduce(changingReducer, 0, c.vector(1,2,3)), e => e === thrown);
assert.equal(steps, 1);
for (const collection of [c.vector(1,2,3), c.list(1,2,3), c.seq(c.vector(1,2,3)), c.conj(c.seq(c.vector(2,3)),1), c.hashSet(1,2,3)]) {
  let seen = 0;
  assert.equal(c.reduce(function(a,b) {assert.equal(arguments.length,2); seen++; return a+b;}, 0, collection), 6);
  assert.equal(seen,3);
  seen=0;
  assert.equal(c.reduce(function(a,b) {assert.equal(arguments.length,2); seen++; return c.reduced(a+b);}, 0, collection), c.first(collection));
  assert.equal(seen,1);
}
assert.equal(c.reduce(c.add, largeVector), 11249925000);
assert.equal(c.reduce(c.add, 0, largeVector), 11249925000);
const largeList = runtime.listFromArray(Array.from({length: 150000}, (_, i) => i));
assert.equal(c.reduce(c.add, largeList), 11249925000);
assert.equal(c.reduce(c.add, 0, c.seq(largeVector)), 11249925000);
assert.equal(c.reduce((a,b) => a + b.length, 0, 'x'.repeat(150000)), 150000);
assert.equal(c.reduce(c.add, 'a\ud800\udc00'), 'a\ud800\udc00');
assert.equal(c.reduce(null, 'x'), 'x');
assert.deepEqual(runtime.inspect(c.reduce(null, c.hashMap(kw, 7))).items, [kw, 7]);
assert.equal(c.equal(c.reduce(c.conj, c.hashMap(), c.hashMap(kw, 7)), c.hashMap(kw, 7)), true);
for (const args of [[], [c.add], [c.add,0,c.vector(),9]]) throwsError(() => c.reduce(...args));
for (const value of [false, 1, kw, {}, marker]) throwsError(() => c.reduce(c.add,0,value));
assert.equal(c.add(),0);
assert.equal(c.add(marker),marker);
assert.equal(c.add(undefined),undefined);
assert.equal(c.add(1,2,3,4),10);
assert.equal(c.add(9007199254740991,1,1),9007199254740992);
assert.equal(Object.is(c.add(-0),-0),true);
assert.equal(Object.is(c.add(-0,-0),-0),true);
assert.equal(c.add(1e308,1e308),Infinity);
assert.equal(Number.isNaN(c.add(NaN,1)),true);
console.log('finite reduction assertions passed');

// Numeric primitives: expected values are independent of the shared encoder.
for (const [f, args, expected] of [
  [c.add, [], 0], [c.add, [-0], -0], [c.add, [1, 2, 3, 4], 10],
  [c.subtract, [], NaN], [c.subtract, [0], -0], [c.subtract, [10, 2, 3], 5],
  [c.multiply, [], 1], [c.multiply, [-0], -0], [c.multiply, [2, 3, 4], 24],
  [c.divide, [], NaN], [c.divide, [2], 0.5], [c.divide, [24, 2, 3], 4],
  [c.divide, [1, 0], Infinity], [c.divide, [1, -0], -Infinity], [c.divide, [0, 0], NaN],
  [c.inc, ["2"], "21"], [c.dec, ["2"], 1], [c.add, [null, 2], 2], [c.subtract, [undefined, 1], NaN],
  [c.int, [4294967297.9], 1], [c.int, [2147483648], -2147483648], [c.int, [-0], 0],
  [c.int, [Infinity], 0], [c.int, [NaN], 0], [c.long, [4294967297.9], 4294967297],
  [c.long, [-0.4], -0], [c.long, [-1.9], -1], [c.long, [Infinity], Infinity],
  [c.quot, [-9, 3], -3], [c.quot, [2, -5], -0], [c.quot, [-2, 5], 0],
  [c.quot, [1, 0], NaN], [c.quot, [1, Infinity], 0],
  [c.rem, [-4, 2], 0], [c.rem, [-0, 2], -0], [c.rem, [-4.5, 2], -0.5],
  [c.rem, [1, Infinity], NaN], [c.jsMod, [-4, 2], -0], [c.mod, [-4, 2], 0],
  [c.mod, [4, -2], -0], [c.mod, [-2, 5], 3], [c.mod, [2, -5], -3],
  [c.mod, [3216478362187432, 432143214], 120355456],
  [c.max, [], undefined], [c.max, [-0, 0], 0], [c.max, [0, -0], -0],
  [c.min, [0, -0], -0], [c.max, [1, NaN, 2], NaN], [c.min, [1, NaN, 2], NaN],
  [c.max, ["x", 2], "x"], [c.abs, [-0], 0], [c.abs, [-Infinity], Infinity],
  [c.bitXor, [], 0], [c.bitXor, [42, 1, 26], 49], [c.bitAnd, [41, 1, 27], 1],
  [c.bitOr, [41, 1, 26], 59], [c.bitAndNot, [41, 1, 27], 32],
  [c.bitNot, [0xffffffff], 0], [c.bitClear, [1000, 5], 968], [c.bitFlip, [1000, 3], 992],
  [c.bitSet, [0, 31], -2147483648], [c.bitTest, [0x80000000, 31], true],
  [c.bitShiftLeft, [1, 32], 1], [c.bitShiftLeft, [1, -1], -2147483648],
  [c.bitShiftRight, [0x80000000, 1], -1073741824], [c.unsignedBitShiftRight, [-1, 1], 2147483647],
  [c.bitShiftRightZeroFill, [-1, 0], 4294967295], [c.bitCount, [-1], 32],
  [c.bitCount, [0x100000000], 0], [c.bitCount, [0x80000000], 1],
  [c.char, [0x10041], "A"], [c.char, [NaN], "\0"], [c.char, [-1], "\uffff"],
]) assert.ok(Object.is(f(...args), expected), `${f.name}(${args}) expected ${expected}`);
for (const f of [c.less, c.lessEqual, c.greater, c.greaterEqual, c.numericEqual]) {
  assert.equal(f(), false);
  assert.equal(f(NaN), true);
  assert.equal(f(1, NaN), false);
}
assert.equal(c.less(1, 2, 3, 4), true);
assert.equal(c.less(1, 2, 2, 4), false);
assert.equal(c.lessEqual(1, 1, 2, 2), true);
assert.equal(c.greater(4, 3, 2, 1), true);
assert.equal(c.greaterEqual(4, 3, 3, 1), true);
assert.equal(c.numericEqual(0, -0, 0), true);
// Both compiler phases use Number keys, including nested collection keys.
assert.equal(c.get(c.hashMap(1, 'ok'), 1.0), 'ok');
assert.equal(c.count(c.conj(c.hashSet(1), 1.0)), 1);
for (const [left, right] of [
  [0, -0], [1, 1.0], [Infinity, 1 / 0], [-Infinity, 1 / -0],
  [c.vector(1, c.hashMap('n', 2)), c.vector(1.0, c.hashMap('n', 2.0))],
  [c.hashSet(0, Infinity), c.hashSet(-0, 1 / 0)],
]) {
  assert.equal(c.equal(left, right), true);
  assert.equal(c.hash(left), c.hash(right));
  assert.equal(c.get(c.hashMap(left, 'ok'), right), 'ok');
}
assert.equal(c.equal(NaN, NaN), false);
assert.equal(c.get(c.hashMap(NaN, 'nan'), NaN, 'missing'), 'missing');
assert.equal(c.count(c.hashSet(NaN, NaN)), 2);
assert.equal(c.get(c.hashMap(c.vector(NaN), 'nan'), c.vector(NaN), 'missing'), 'missing');
const numberBridge = runtime.compilerFormBridge();
for (const number of [-0, NaN, Infinity, -Infinity, 9007199254740992]) {
  const decoded = numberBridge.decode(['number', 0, null, number]);
  const encoded = numberBridge.encode(decoded, 100, 10);
  assert.equal(encoded[0], 'number');
  assert.ok(Object.is(encoded[3], number));
}
for (const x of [0, -0, 1, -1, 1e11]) assert.equal(c.isInteger(x), true);
for (const x of [1.5, 1e21, 1e308, Infinity, -Infinity, NaN, "0", null, undefined, false]) assert.equal(c.isInteger(x), false);
for (const x of [1.5, 1e21, Infinity, NaN, "2", null, undefined]) {
  throwsError(() => c.isEven(x));
  throwsError(() => c.isOdd(x));
}
assert.equal(c.isEven(-2), true);
assert.equal(c.isOdd(-1), true);
assert.equal(c.isEven(-0), true);
assert.equal(c.isZero("0"), false);
assert.equal(c.isPositive("2"), true);
assert.equal(c.isNegative("-2"), true);
assert.equal(c.isNaN("text"), true);
assert.equal(c.isNaN(undefined), true);
assert.equal(c.isNaN(null), false);
assert.equal(c.isInfinite("Infinity"), false);
for (const x of [null, undefined, false]) { assert.equal(c.boolean(x), false); assert.equal(c.not(x), true); }
for (const x of [0, -0, "", NaN, [], {}]) { assert.equal(c.boolean(x), true); assert.equal(c.not(x), false); }
for (const x of [true, false]) assert.equal(c.isBoolean(x), true);
assert.equal(c.isBoolean(new Boolean(false)), false);
assert.equal(c.isNumber(new Number(1)), false);
assert.equal(c.isString(new String("x")), false);
for (const x of ["a", "\n", "\ud800"]) assert.equal(c.isChar(x), true);
for (const x of ["", "ab", "😀", 65]) assert.equal(c.isChar(x), false);
for (const x of [null, "ab", {}, true]) throwsError(() => c.char(x));
for (const f of [c.byte, c.short, c.float, c.double, c.uncheckedByte, c.uncheckedChar, c.uncheckedShort, c.uncheckedFloat, c.uncheckedDouble]) {
  assert.equal(f(host), host);
  assert.equal(f(), undefined);
}
for (const [f, base] of [[c.uncheckedAdd,c.add], [c.uncheckedAddInt,c.add], [c.uncheckedSubtract,c.subtract], [c.uncheckedSubtractInt,c.subtract], [c.uncheckedMultiply,c.multiply], [c.uncheckedMultiplyInt,c.multiply], [c.uncheckedDivideInt,c.divide]]) {
  assert.notEqual(f, base);
  for (const args of [[], [-0], [2,3], [2,3,4,5]]) assert.ok(Object.is(f(...args), base(...args)));
}
assert.equal(c.uncheckedRemainderInt(-2, 5), 3);
assert.equal(c.uncheckedInt(4294967297), 4294967297);
assert.equal(c.uncheckedLong(4294967297), 4294967297);
for (const f of [c.uncheckedInc, c.uncheckedIncInt]) assert.equal(f(2147483647), 2147483648);
for (const f of [c.uncheckedDec, c.uncheckedDecInt]) assert.equal(f(-2147483648), -2147483649);
for (const f of [c.uncheckedNegate, c.uncheckedNegateInt]) assert.equal(f(0), -0);
const namedValues = [c.keyword("a"), c.keyword("ns/a"), c.symbol("a"), c.symbol("ns/a")];
assert.deepEqual(namedValues.map(c.isIdent), [true,true,true,true]);
assert.deepEqual(namedValues.map(c.isSimpleIdent), [true,false,true,false]);
assert.deepEqual(namedValues.map(c.isQualifiedIdent), [false,true,false,true]);
assert.deepEqual(namedValues.map(c.isSimpleKeyword), [true,false,false,false]);
assert.deepEqual(namedValues.map(c.isQualifiedKeyword), [false,true,false,false]);
assert.deepEqual(namedValues.map(c.isSimpleSymbol), [false,false,true,false]);
assert.deepEqual(namedValues.map(c.isQualifiedSymbol), [false,false,false,true]);
assert.equal(c.isQualifiedIdent(c.keyword("", "a")), true);
assert.equal(c.keywordIdentical(c.keyword("x"), c.keyword("x")), true);
assert.equal(c.symbolIdentical(c.symbol("x"), c.symbol("x")), true);
assert.equal(c.isIFn({call(){}}), false);
for (const x of [c.add, ...namedValues, v, c.hashMap(), c.hashSet()]) assert.equal(c.isIFn(x), true);
assert.equal(c.isFn(c.withMeta(c.add, c.hashMap())), true);
assert.equal(c.isFn(v), false);
assert.equal(c.isObject({}), true);
for (const x of [v, ...namedValues, c.hashMap(), c.hashSet(), c.list(), c.reduced(1), c.uuid("abc"), [], null, undefined]) assert.equal(c.isObject(x), false);
assert.equal(c.isMapEntry(c.first(c.hashMap("a", 1))), true);
assert.equal(c.isMapEntry(c.vector("a", 1)), false);
assert.equal(c.isSeqable(new Set([1])), true);
assert.equal(c.isSeqable({}), false);
assert.equal(c.isCounted(null), true);
assert.equal(c.isIndexed("abc"), false);
assert.equal(c.isIndexed([1]), false);
assert.equal(c.isCounted("abc"), false);
assert.equal(c.isCounted([1]), false);
assert.equal(c.isCounted(c.concat(v)), false);
assert.equal(c.isSeq(runtime.queueFromArray([1])), true);
assert.equal(c.isChunkedSeq(c.seq(runtime.vectorFromArray(Array.from({length:33}, (_,i)=>i)))), true);
assert.equal(c.isChunkedSeq(c.seq(v)), false);
assert.equal(c.isEmpty(null), true);
assert.equal(c.isEmpty(""), true);
assert.equal(c.isEmpty(c.hashSet()), true);
assert.equal(c.isEmpty(c.vector(1)), false);
throwsError(() => c.isEmpty(42));
console.log("numeric and predicate runtime assertions passed");
for (const f of [c.booleans, c.bytes, c.chars, c.shorts, c.ints, c.floats, c.doubles, c.longs]) assert.equal(f(host), host);
assert.equal(c.isCounted(c.seq(c.hashMap("a", 1))), false);
assert.equal(c.isCounted(c.seq(c.arrayMap("a", 1))), true);
assert.equal(c.isCounted(c.seq(c.dissoc(c.hashMap("a", 1, "b", 2), "b"))), false);
assert.equal(c.isCounted(c.seq(c.withMeta(c.hashMap("a", 1), c.hashMap()))), false);
assert.equal(c.isList(c.conj(c.seq(v), 0)), true);
assert.equal(c.isCounted(c.conj(c.seq(v), 0)), false);
assert.equal(c.add(c.vector(1), 2), "[1]2");
assert.equal(c.add(c.list(1), 2), "(1)2");
assert.equal(c.add(c.hashMap("a", 1), 2), '{"a" 1}2');
assert.equal(c.add(c.hashSet(1), 2), "#{1}2");
assert.equal(c.subtract(c.vector(1), 2), NaN);
assert.equal(c.isSeqable({[Symbol.iterator]: false}), true);
assert.equal(c.isSeqable({[Symbol.iterator]: null}), false);
assert.equal(c.isList(c.reSeq(/a/, "a")), true);
assert.equal(c.isList(c.concat(c.vector(1))), false);
// Unary concat wraps its input; seq retains the vector's IndexedSeq.
assert.equal(c.isList(c.seq(c.concat(c.vector(1)))), false);
const wideArrayMap = c.arrayMap(0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8);
assert.equal(c.isCounted(c.seq(c.assoc(wideArrayMap, 0, 99))), true);
assert.equal(c.isCounted(c.seq(c.assoc(wideArrayMap, 9, 99))), false);
assert.equal(c.isCounted(c.seq(c.conj(wideArrayMap, c.list(c.vector(9, 99))))), false);

// Error values stay ordinary Error instances and retain exact user payloads.
const exceptionData = c.hashMap(runtime.keyword(null, 'a'), 1);
const exceptionCause = new TypeError('root');
const exception = c.exInfo('bad', exceptionData, exceptionCause);
assert.ok(exception instanceof Error);
assert.ok(exception instanceof c.ExceptionInfo);
assert.equal(exception.name, 'Error');
assert.equal(c.exData(exception), exceptionData);
assert.equal(c.exCause(exception), exceptionCause);
assert.equal(c.exMessage(exception), 'bad');
assert.equal(c.exMessage(exceptionCause), 'root');
assert.equal(c.exData(exceptionCause), null);
assert.equal(c.exCause(exceptionCause), null);
assert.equal(c.exMessage({message: 'fake'}), null);
assert.equal(c.prStr(c.exInfo('abc', c.hashMap(runtime.keyword(null, 'x'), 1), 'def')),
  '#error {:message "abc", :data {:x 1}, :cause "def"}');
assert.equal(c.prStr(c.exInfo('abc', null, exceptionCause)), '#error {:message "abc", :cause #object[TypeError TypeError: root]}');
assert.equal(c.exCause(c.exInfo('bad', null)), null);
assert.equal(c.exCause(c.exInfo('bad', null, undefined)), undefined);
assert.equal(c.exData(new c.ExceptionInfo('bad')), undefined);
assert.throws(() => c.exInfo('bad'), /Invalid arity: 1/);
// `.stack` is readable after construction, stable, enumerable, writable, and preserves
// construction-time stack text and native Error coercion.
function buildNamedExInfo() { return c.exInfo('with-stack', exceptionData, exceptionCause); }
const stackedException = buildNamedExInfo();
assert.equal(stackedException.message, 'with-stack');
assert.equal(stackedException.name, 'Error');
for (const key of ['name', 'description', 'number', 'fileName', 'lineNumber', 'columnNumber', 'stack']) {
  assert.equal(Object.hasOwn(stackedException, key), true, `missing own property ${key}`);
}
const firstStackRead = stackedException.stack;
assert.equal(typeof firstStackRead, 'string');
assert.ok(firstStackRead.includes('with-stack'));
assert.ok(firstStackRead.includes('buildNamedExInfo'));
assert.equal(stackedException.stack, firstStackRead);
stackedException.stack = 'overridden-stack';
assert.equal(stackedException.stack, 'overridden-stack');
// Mutating `.message` before the first `.stack` read keeps the construction-time stack text.
{
  const mutated = c.exInfo('original', exceptionData);
  mutated.message = 'edited';
  assert.equal(mutated.message, 'edited');
  assert.ok(mutated.stack.startsWith('Error: original\n') || mutated.stack === 'Error: original');
}
// Symbol messages preserve native Error coercion and throw TypeError at construction time.
assert.throws(() => c.exInfo(Symbol('s'), exceptionData), TypeError);
// Copying or serializing an unread exception keeps enumerable `stack` and compatibility fields.
{
  const unread = c.exInfo('spread-msg', exceptionData);
  assert.equal(Object.getOwnPropertyDescriptor(unread, 'stack').enumerable, true);
  const spread = { ...unread };
  assert.equal(typeof spread.stack, 'string');
  assert.ok(spread.stack.includes('spread-msg'));
  const roundtrip = JSON.parse(JSON.stringify(c.exInfo('json-msg', null)));
  assert.equal(typeof roundtrip.stack, 'string');
  assert.ok(roundtrip.stack.includes('json-msg'));
  const frozen = Object.freeze(c.exInfo('frozen-msg', null));
  assert.ok(frozen.stack.includes('frozen-msg'));
}
// Non-string messages preserve exact values and still produce string stacks.
for (const nonString of [null, undefined, 42]) {
  const e = c.exInfo(nonString, exceptionData);
  assert.equal(e.message, nonString);
  assert.equal(c.exMessage(e), nonString);
  assert.equal(typeof e.stack, 'string');
}
// Thrown and caught without ever reading `.stack` does not eagerly prepare stack frames;
// first read passes the underlying native Error once, and pre-read writes skip formatting.
{
  const prevPrepare = Error.prepareStackTrace;
  let prepareCalls = 0;
  let seenError = null;
  Error.prepareStackTrace = (err, sites) => {
    prepareCalls++;
    seenError = err;
    return `prepared:${err.message}:${sites.length}`;
  };
  try {
    let caught = null;
    try { throw c.exInfo('no-stack-read', exceptionData, exceptionCause); }
    catch (e) { caught = e; }
    assert.ok(caught instanceof Error);
    assert.ok(caught instanceof c.ExceptionInfo);
    assert.equal(caught.name, 'Error');
    assert.equal(caught.message, 'no-stack-read');
    assert.equal(c.exMessage(caught), 'no-stack-read');
    assert.equal(c.exData(caught), exceptionData);
    assert.equal(c.exCause(caught), exceptionCause);
    assert.equal(prepareCalls, 0);
    assert.ok(caught.stack.startsWith('prepared:no-stack-read:'));
    assert.equal(prepareCalls, 1);
    assert.equal(seenError.constructor, Error);
    assert.equal(caught.stack, caught.stack);
    assert.equal(prepareCalls, 1);
    const preWritten = c.exInfo('pre-written', exceptionData);
    preWritten.stack = 'manual-stack';
    assert.equal(prepareCalls, 1);
    assert.equal(preWritten.stack, 'manual-stack');
    assert.equal(({ ...preWritten }).stack, 'manual-stack');
  } finally {
    Error.prepareStackTrace = prevPrepare;
  }
}
// Booting the runtime constructs no Error; lazyErrorStack is probed on the first
// successful ExceptionInfo construction (both lazy V8 and eager fallback engines).
{
  const runtimeSrc = fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8');
  const RealError = globalThis.Error;
  const prevPrepare = RealError.prepareStackTrace;
  let errorConstructs = 0;
  let prepareCalls = 0;
  RealError.prepareStackTrace = (err, sites) => {
    prepareCalls++;
    return `fresh:${err.message}:${sites.length}`;
  };
  globalThis.Error = new Proxy(RealError, {
    construct(target, args, newTarget) {
      errorConstructs++;
      return Reflect.construct(target, args, newTarget === globalThis.Error ? target : newTarget);
    },
    apply(target, thisArg, args) {
      errorConstructs++;
      return Reflect.apply(target, thisArg, args);
    },
  });
  try {
    const freshRt = (0, eval)(runtimeSrc);
    assert.equal(errorConstructs, 0);
    assert.equal(prepareCalls, 0);
    // A Symbol message throws before caching lazyErrorStack; the next valid call still probes lazily.
    assert.throws(() => freshRt.core.exInfo(Symbol('first'), null), TypeError);
    assert.equal(errorConstructs, 1);
    const first = freshRt.core.exInfo('after-symbol', null);
    assert.equal(errorConstructs, 3);
    assert.equal(prepareCalls, 0);
    const second = freshRt.core.exInfo('second', null);
    assert.equal(errorConstructs, 4);
    assert.equal(prepareCalls, 0);
    assert.equal(typeof Object.getOwnPropertyDescriptor(first, 'stack').get, 'function');
    assert.equal(typeof Object.getOwnPropertyDescriptor(second, 'stack').get, 'function');
    assert.ok(first.stack.startsWith('fresh:after-symbol:'));
    assert.equal(prepareCalls, 1);
  } finally {
    globalThis.Error = RealError;
    RealError.prepareStackTrace = prevPrepare;
  }
  // A temporary Error/descriptor override on the first ex-info call must not lock the runtime into eager mode.
  function EagerError(msg) {
    const err = new RealError(msg);
    Object.defineProperty(err, 'stack', {
      value: `eager:${String(msg)}`,
      writable: true,
      enumerable: false,
      configurable: true,
    });
    return err;
  }
  EagerError.prototype = RealError.prototype;
  {
    const realGetOwnPropDesc = Object.getOwnPropertyDescriptor;
    const bootRt = (0, eval)(runtimeSrc);
    let tempPrepareCalls = 0;
    try {
      globalThis.Error = EagerError;
      Object.getOwnPropertyDescriptor = () => ({ value: 'fake' });
      const wrapped = bootRt.core.exInfo('wrapped', null);
      assert.equal(wrapped.stack, 'eager:wrapped');
      globalThis.Error = RealError;
      Object.getOwnPropertyDescriptor = realGetOwnPropDesc;
      RealError.prepareStackTrace = (err, sites) => {
        tempPrepareCalls++;
        return `restored:${err.message}:${sites.length}`;
      };
      const restored = bootRt.core.exInfo('after-restore', null);
      assert.equal(tempPrepareCalls, 0);
      assert.equal(typeof realGetOwnPropDesc(restored, 'stack').get, 'function');
      assert.ok(restored.stack.startsWith('restored:after-restore:'));
      assert.equal(tempPrepareCalls, 1);
    } finally {
      globalThis.Error = RealError;
      Object.getOwnPropertyDescriptor = realGetOwnPropDesc;
      RealError.prepareStackTrace = prevPrepare;
    }
  }
  // Simulated eager engine with an own data property `stack`.
  globalThis.Error = EagerError;
  try {
    const eagerRt = (0, eval)(runtimeSrc);
    const ex = eagerRt.core.exInfo('message', null);
    const desc = Object.getOwnPropertyDescriptor(ex, 'stack');
    assert.equal(desc.get, undefined);
    assert.equal(desc.value, 'eager:message');
    assert.equal(desc.enumerable, true);
    assert.equal(desc.writable, true);
  } finally {
    globalThis.Error = RealError;
  }
}
console.log('exception value assertions passed');

// Metadata lives outside equality/hash payloads, and is never observed from
// ordinary host properties. These checks bypass the shared outcome encoder.
const metadata = c.hashMap(c.keyword('origin'), 'test');
for (const original of [runtime.vector(1, 2), c.list(1, 2), c.symbol('x'),
  c.hashMap(c.keyword('a'), 1), c.hashSet(1, 2), runtime.queueFromArray([1, 2]), c.seq(v)]) {
  const annotated = c.withMeta(original, metadata);
  const replaced = c.varyMeta(annotated, c.assoc, c.keyword('second'), true);
  assert.equal(c.meta(original), null);
  assert.equal(c.meta(annotated), metadata);
  assert.equal(c.equal(original, annotated, replaced), true);
  assert.equal(runtime.hash(original), runtime.hash(annotated));
  assert.equal(c.get(c.hashMap(original, 42), replaced), 42);
  assert.equal(c.get(c.hashSet(original), annotated), original);
  assert.equal(c.meta(c.withMeta(original, undefined)), undefined);
}
for (const hostValue of [{meta: metadata}, [], 's', 1, true, c.keyword('x'), new Date(), /a/]) {
  assert.equal(c.meta(hostValue), null);
  throwsError(() => c.withMeta(hostValue, metadata));
}
let realized = 0;
const lazyOriginal = c.mapSeq(x => { realized++; return x; }, c.list(1, 2));
const lazyAnnotated = c.withMeta(lazyOriginal, metadata);
assert.equal(realized, 0);
assert.equal(c.meta(lazyAnnotated), metadata);
assert.equal(c.meta(c.empty(lazyAnnotated)), metadata);
assert.equal(realized, 0);
assert.equal(c.first(lazyAnnotated), 1);
assert.equal(c.first(lazyOriginal), 1);
assert.equal(realized, 1);
const untouchedTail = c.withMeta(c.list(2), metadata);
assert.equal(c.rest(c.withMeta(c.cons(1, untouchedTail), null)), untouchedTail);
const mutableMeta = c.atom(1, c.keyword('meta'), metadata);
assert.equal(c.meta(mutableMeta), metadata);
assert.equal(c.satisfies(c.IMeta, mutableMeta), true);
assert.equal(c.satisfies("IMeta", mutableMeta), false);
assert.notEqual(c.IMeta, c.IWithMeta);
assert.equal(c.satisfies(c.IWithMeta, mutableMeta), false);
throwsError(() => c.withMeta(mutableMeta, null));
assert.equal(c.resetMeta(mutableMeta, null), null);
assert.equal(c.meta(mutableMeta), null);
assert.equal(c.deref(mutableMeta), 1);
const plainCallable = function (...args) { return [this, args]; };
const wrappedCallable = c.withMeta(plainCallable, metadata);
assert.equal(c.isFn(wrappedCallable), true);
assert.equal(c.satisfies(c.IMeta, plainCallable), true);
assert.equal(c.satisfies(c.IWithMeta, plainCallable), false);
for (const arity of [0, 1, 2, 19, 20, 21, 22, 40, 1000]) {
  const args = Array.from({length: arity}, (_, i) => i);
  const [receiver, observed] = c.apply(wrappedCallable, args);
  assert.equal(receiver, arity > 20 ? plainCallable : null);
  assert.deepEqual(observed, args);
  assert.deepEqual(wrappedCallable.apply(null, args)[1], args);
}
console.log('metadata copy, hashing, lazy sharing, protocols and invocation assertions passed');

// Synchronous reference state: literal identity/effect checks bypass the encoder.
{
  const a = c.atom(0), events = [], error = {};
  const validation = x => { if (x === 2) c.reset(a, 1); return x >= 0; };
  assert.equal(c.setValidator(a, validation), validation);
  assert.equal(c.getValidator(a), validation);
  assert.equal(c.addWatch(a, 'first', (k, ref, old, value) => {
    assert.equal(ref, a); events.push([k, old, value, c.deref(ref)]);
    c.removeWatch(a, 'second');
  }), a);
  c.addWatch(a, 'second', (k, ref, old, value) => events.push([k, old, value, c.deref(ref)]));
  assert.deepEqual(runtime.inspect(c.resetVals(a, 2)).items, [1, 2]);
  assert.deepEqual(events, [['first', 0, 1, 1], ['second', 0, 1, 1], ['first', 1, 2, 2]]);
  assert.throws(() => c.reset(a, -1), /Validator rejected/);
  assert.equal(c.deref(a), 2);
  assert.throws(() => c.setValidator(a, () => { throw error; }), e => e === error);
  assert.equal(c.getValidator(a), validation);
  c.addWatch(a, 'throw', () => { throw error; });
  assert.throws(() => c.resetVals(a, 5), e => e === error);
  assert.equal(c.deref(a), 5);
  assert.equal(c.removeWatch(a, 'throw'), a);
  const x = runtime.vector(1), y = runtime.vector(1), collection = c.atom(x);
  assert.notEqual(x, y);
  assert.equal(c.compareAndSet(collection, y, 9), true);
  assert.equal(c.deref(collection), 9);
  assert.notEqual(runtime.hash(c.atom(1)), runtime.hash(c.atom(1)));
  assert.equal(runtime.inspect(a).kind, 'opaque');
  assert.equal(c.isObject(a), false);
  assert.equal(c.meta(c.volatile(1)), null);
  assert.equal(c.satisfies(c.IReset, a), false);
  assert.throws(() => c.resetProtocol(a, 0), /IReset/);
  const volatile = c.volatile(undefined);
  assert.equal(c.deref(volatile), undefined);
  assert.equal(c.vreset(volatile, null), null);
  // Atoms and volatiles are classes (light-cljs-1013): `Object.create` of
  // one is deliberate reflection (docs/value-layout.md, section 5), so only
  // host objects of their shape are checked.
  assert.equal(c.isVolatile({state: 1}), false);
  assert.throws(() => c.deref({state: 1, meta: null, validator: null, watches: null}), /deref/);
}
{
  const target = c.atom(0), tail = c.list(3, 4), observed = [];
  const custom = runtime.makeReify([
    ['IDeref/-deref', 1, function (self) { assert.equal(this, self); observed.push('read'); return c.deref(target); }],
    ['ISwap/-swap!', 5, function (self, fn, x, y, rest) {
      assert.equal(this, self); assert.equal(rest, tail);
      return c.apply(c.swap, target, fn, x, y, rest);
    }],
    ['IReset/-reset!', 2, function (self, x) { assert.equal(this, self); return c.reset(target, x); }]
  ]);
  assert.deepEqual(runtime.inspect(c.apply(c.swapVals, custom, c.add, 1, 2, tail)).items, [0, 10]);
  assert.deepEqual(observed, ['read']);
  assert.deepEqual(runtime.inspect(c.resetVals(custom, 42)).items, [10, 42]);
  const huge = c.repeat(150000, 1);
  assert.equal(c.apply(c.swap, target, c.add, huge), 150042);
  // Fixed swap calls use the normal null receiver; variadic calls use apply.
  function receiver() { return this; }
  assert.equal(c.swap(target, receiver), null);
  assert.equal(c.swap(target, receiver, 1, 2, 3), receiver);
  assert.equal(c.get(c.update(null, "x", receiver), "x"), null);
  assert.equal(c.get(c.update(null, "x", receiver, 1, 2, 3, 4), "x"), receiver);
}

console.log("atom, volatile, validator, watch and state protocol assertions passed");

// Vars compare/hash by symbol while each construction has separate identity.
// The getter is invoked with the CLJS null receiver, never the private entry.
{
  let root = x => x + 1;
  const sym = runtime.symbol("definitions", "f");
  const getter = function () { assert.equal(this, null); return root; };
  const meta = runtime.mapFromArray([runtime.keyword(null, "doc"), "function"]);
  const a = new c.Var(getter, sym, meta);
  const b = new c.Var(getter, runtime.symbol("definitions", "f"), null);
  assert.notEqual(a, b);
  assert.equal(c.equal(a, b), true);
  assert.equal(c.hash(a), c.hash(b));
  assert.equal(c.deref(a), root);
  assert.equal(a.val, getter);
  assert.equal(a.sym, sym);
  assert.equal(a._meta, meta);
  assert.equal(a instanceof c.Var, true);
  assert.equal(a.call(null, 2), 3);
  const copied = c.withMeta(a, null);
  assert.equal(c.meta(copied), null);
  assert.equal(c.deref(copied), root);
  root = x => x * 3;
  assert.equal(copied.call(null, 2), 6);
  assert.equal(a.call(null, 2), 6);
  root.cljs$lang$macro = true;
  assert.equal(a.isMacro(), true);
  assert.equal(c.equal(c.test(a), runtime.keyword(null, "no-test")), true);
  let calls = 0;
  root.cljs$lang$test = () => { calls++; };
  const definition = runtime.definitionVar(getter, sym, meta);
  assert.equal(c.equal(c.test(root), runtime.keyword(null, "ok")), true);
  assert.equal(c.equal(c.test(definition), runtime.keyword(null, "ok")), true);
  assert.equal(calls, 2);
  assert.equal(c.meta(new c.Var(getter, sym, null)), null);
  assert.equal(c.meta(new c.Var(getter, sym, undefined)), undefined);
  assert.equal(c.meta(new c.Var(getter, sym)), undefined);
  assert.equal(c.get(runtime.mapFromArray([a, "same"]), b), "same");
  let demands = 0;
  let metadataDemands = 0;
  const callback = root.cljs$lang$test;
  const deferred = runtime.definitionVar(() => { demands++; return root; }, sym, meta, () => {
    metadataDemands++;
    return callback;
  });
  assert.equal(demands, 0);
  assert.equal(metadataDemands, 0);
  assert.equal(c.equal(deferred, a), true);
  assert.equal(c.hash(deferred), c.hash(a));
  assert.equal(metadataDemands, 0);
  const reflected = c.meta(deferred);
  assert.equal(c.get(reflected, runtime.keyword(null, "doc")), "function");
  assert.equal(c.get(reflected, runtime.keyword(null, "test")), callback);
  assert.equal(metadataDemands, 1);
  assert.equal(c.meta(deferred), reflected);
  assert.equal(deferred._meta, reflected);
  assert.equal(metadataDemands, 1);
  assert.equal(demands, 0);
  assert.equal(c.deref(deferred), root);
  assert.equal(demands, 1);
  assert.equal(c.equal(c.test(deferred), runtime.keyword(null, "ok")), true);
  assert.equal(demands, 1);
  assert.equal(metadataDemands, 1);
  assert.equal(calls, 3);
  assert.equal(c.deref(deferred), root);
  assert.equal(demands, 2);
  let overrides = 0;
  const edited = c.withMeta(deferred, runtime.mapFromArray([runtime.keyword(null, "test"), () => { overrides++; }]));
  assert.equal(c.equal(c.test(edited), runtime.keyword(null, "ok")), true);
  assert.equal(overrides, 1);
  assert.equal(demands, 2);
  assert.equal(metadataDemands, 1);
}
console.log("Var identity, metadata, live getter and callback receiver assertions passed");

// Host helpers use JavaScript keys and receivers; private collection contents
// remain immutable even when the public object receives arbitrary properties.
{
  const a = c.makeArray(null, 2, 2);
  assert.equal(c.aset(a, 0, 1, 9), 9);
  assert.deepEqual(a, [[, 9], new Array(2)]);
  assert.equal(c.aget(a, 0, 1), 9);
  const clone = c.aclone(a[0]);
  assert.equal(Object.hasOwn(clone, 0), true);
  assert.equal(Object.hasOwn(a[0], 0), false);
  const receiver = {x: 4, method(y) { return this.x + y; }};
  assert.equal(c.jsInvoke(receiver, 'method', 3), 7);
  const frozen = Object.freeze({x: 1});
  assert.equal(c.aset(frozen, 'x', 9), 9);
  assert.equal(c.jsDelete(frozen, 'x'), false);
  assert.equal(frozen.x, 1);
  const vector = c.vector(1);
  c.aset(vector, 0, 'host');
  assert.equal(c.aget(vector, 0), 'host');
  assert.equal(c.nth(vector, 0), 1);
  assert.throws(() => c.aget(null, 0), TypeError);
  assert.throws(() => c.aset(null, 0, 1), TypeError);
  assert.throws(() => c.jsDelete(null, 0), TypeError);
  assert.throws(() => c.checkedAgetStrict([1], '0'), Error);
  assert.equal(c.checkedAsetStrict([1], 0, 'x'), 'x');
}
console.log('JavaScript interop and public-object mutation assertions passed');

for (const call of [() => c.seqProtocol(null), () => c.lookupProtocol({}, kw), () => c.nthProtocol("x", 0), () => c.firstProtocol([])]) throwsError(call);
assert.equal(c.countProtocol(null), 0);
assert.equal(c.firstProtocol(c.list(1), 2), 1);

{
  const p = runtime.protocol('sample/P');
  const f = runtime.protocolMethod('sample/P/f', 'sample/f', [1, 2], true);
  const instance = runtime.makeReify([
    ['sample/P', 0, () => true],
    ['sample/P/f', 1, function (receiver) { assert.equal(this, receiver); return 1; }],
    ['sample/P/f', 2, function (receiver, x) { assert.equal(this, receiver); return x; }]
  ]);
  assert.equal(runtime.protocolPredicate(p, 'sample/P', instance, false), true);
  assert.equal(runtime.protocolPredicate(p, 'sample/alias', instance, false), false);
  assert.equal(runtime.protocolPredicate(p, 'sample/P', instance, false), true);
  const inheritor = Object.setPrototypeOf(function () {}, p);
  assert.equal(runtime.protocolPredicate(inheritor, 'sample/P', instance, false), false);
  const proxy = new Proxy(p, {get(_target, key) { assert.ok(key === '_' || key === 'object'); }});
  assert.equal(runtime.protocolPredicate(proxy, 'sample/P', instance, false), false);
  assert.equal(c.satisfies(p, instance), true);
  assert.equal(c.implements(p, instance), true);
  assert.equal(f(instance), 1);
  assert.equal(c.apply(f, c.list(instance, 7)), 7);
  const metadata = c.hashMap(c.symbol('sample/f'), function (receiver) { assert.equal(this, null); return receiver; });
  const copied = c.withMeta(instance, metadata);
  assert.equal(f(copied), copied);
  runtime.extendType('object', [['sample/P', 0, () => true], ['sample/P/f', 1, () => 9]]);
  assert.equal(f(instance), 1);
  assert.equal(f({}), 9);
  assert.equal(c.satisfies(p, {}), true);
  assert.equal(c.implements(p, {}), false);
  assert.equal(runtime.protocolPredicate(p, 'sample/alias', {}, false), true);
  const redeclared = runtime.protocol('sample/P');
  runtime.protocolMethod('sample/P/f', 'sample/f', [1, 2], true);
  assert.equal(f(instance), 1);
  assert.throws(() => f({}), /No protocol method/);
  assert.equal(c.satisfies(p, {}), true);
  assert.equal(c.satisfies(redeclared, {}), false);
  assert.equal(runtime.protocolPredicate(Object.freeze(redeclared), 'sample/P', instance, false), true);
  assert.throws(() => f(), /Invalid arity: 0/);
  assert.throws(() => runtime.extendType(42, []), TypeError);
  runtime.extendType('object', [['ILookup', 0, () => true], ['ILookup/-lookup', 2, (_, k) => k]]);
  assert.equal(c.get(c.hashMap(1, 2), 1), 2);
  assert.equal(c.get({}, 3), 3);
}
console.log('protocol identities, receiver, metadata and fallback assertions passed');


{
  // A fresh runtime isolates mutable native protocol tables from earlier checks.
  const r = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  const core = r.core;
  const marker = r.makeReify([['ILookup', 0, null], ['IReduce', 0, null], ['ISeqable', 0, null]]);
  assert.equal(core.satisfies(core.ILookup, marker), true);
  assert.equal(core.isSeqable(marker), true);
  for (const op of [() => core.get(marker, 'x'), () => core.reduce(core.add, 0, marker), () => core.seq(marker)]) assert.throws(op, /No protocol method/);
  const slotsOnly = {'cljs$core$ILookup$_lookup$arity$2$LKEY': () => 7};
  assert.equal(core.satisfies(core.ILookup, slotsOnly), false);
  assert.equal(core.get(slotsOnly, 'x'), null);
  assert.equal(core.lookupProtocol(slotsOnly, 'x'), 7);
  const seen = [];
  const lookup = r.makeReify([['ILookup', 0, null],
    ['ILookup/-lookup', 2, (_self, key) => { seen.push(['two', key]); return 1; }],
    ['ILookup/-lookup', 3, (_self, key, nf) => { seen.push(['three', key]); return key === 'present' ? undefined : nf; }]]);
  assert.equal(core.get(lookup, 'x'), 1);
  assert.equal(core.contains(lookup, 'present'), true);
  assert.equal(core.contains(lookup, 'absent'), false);
  assert.deepEqual(seen, [['two', 'x'], ['three', 'present'], ['three', 'absent']]);
  assert.equal(core.get([10, undefined], 1), undefined);
  assert.equal(core.contains([10, undefined], 1), true);
  assert.equal(core.contains([10], -1), false);
  const tail = r.makeReify([['ICounted', 0, null], ['ICounted/-count', 1, () => 7]]);
  const head = r.makeReify([['ISeqable', 0, null], ['ISeqable/-seq', 1, function () { return this; }],
    ['ISeq', 0, null], ['ISeq/-first', 1, () => 1], ['ISeq/-rest', 1, () => tail],
    ['INext', 0, null], ['INext/-next', 1, () => tail]]);
  assert.equal(core.count(head), 8);
  assert.equal(core.count(core.cons(0, head)), 9);
  const effects = [];
  const iterable = r.makeReify([['IIterable', 0, null], ['IIterable/-iterator', 1, () => {
    let n = 0;
    return {hasNext: () => n < 5, next: () => { effects.push(++n); return n; }};
  }]]);
  assert.equal(core.reduce((a, b) => b === 3 ? core.reduced(a + b) : a + b, 0, iterable), 6);
  assert.deepEqual(effects, [1, 2, 3]);
  const entry = r.makeReify([['IMapEntry', 0, null], ['IMapEntry/-key', 1, () => 'x'], ['IMapEntry/-val', 1, () => 7]]);
  const entries = r.makeReify([['ISeqable', 0, null], ['ISeqable/-seq', 1, () => core.list(entry)]]);
  assert.equal(core.reduceKv((acc, key, value) => acc + key + value, '', entries), 'x7');
  assert.deepEqual(core.toArray(core.keys(entries)), ['x']);
  assert.deepEqual(core.toArray(core.vals(entries)), [7]);
  const identity = value => r.makeReify([['IHash', 0, null], ['IHash/-hash', 1, () => 17],
    ['IEquiv', 0, null], ['IEquiv/-equiv', 2, (_self, other) => other.value === value]]);
  const a = identity(1), b = identity(1); a.value = b.value = 1;
  const before = core.hashMap(a, 'old'), after = core.assoc(before, b, 'new');
  assert.equal(core.count(after), 1);
  assert.equal(core.get(before, b), 'old');
  assert.equal(core.get(after, a), 'new');
  assert.equal(core.get(core.hashSet(a, b), b), a);
  assert.deepEqual(core.toArray(new Set([1, 2])), [1, 2]);
  const printer = r.makeReify([['IPrintWithWriter', 0, null], ['IPrintWithWriter/-pr-writer', 3,
    (_self, writer, opts) => { assert.equal(opts, null); core.writeAll(writer, 'a', 'b'); core.flushWriter(writer); }]]);
  assert.equal(core.prStr(printer), 'ab');
  // Since light-cljs-258 the emitter writes the constructor's field assignments.
  const Record = r.makeType(['value'], [], true, null, 'sample/R', null,
    function (value, meta, extmap, hash) { this.value = value; this.__meta = meta; this.__extmap = extmap; this.__hash = hash; });
  const record = new Record('text');
  assert.equal(core.prStr(record), '#sample.R{:value "text"}');
  core.printReadably = false;
  assert.equal(core.prStr(record), '#sample.R{:value text}');
  core.printReadably = true;
  // A record is told by its prototype's keyed kind (light-cljs-1037, where a
  // private brand of each instance told it since light-cljs-258): a host
  // object given an instance's fields is no record, and a record moved to
  // another prototype is a host object. (An object made from the prototype
  // is one: deliberate reflection, docs/value-layout.md, section 5.)
  assert.equal(r.inspect(record).kind, 'map');
  assert.equal(r.inspect(Object.defineProperties({}, Object.getOwnPropertyDescriptors(record))), null);
  const moved = new Record('moved');
  Object.setPrototypeOf(moved, Object.prototype);
  assert.equal(r.inspect(moved), null);
  const native = {};
  assert.equal(core.hash(native), core.hash(native));
  assert.equal(core.equal(native, {}), false);
}
console.log('public core protocol consumers and reduction boundaries passed');

// light-cljs-346: where a program reads brands, `Advanced` writes each type as
// a class with a private brand of its own, whose check `defineClass` gives the
// prototype. Neither is exported, so this reads them from a copy of the
// runtime that exports them too.
{
  const source = fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8');
  const anchor = 'return Object.freeze({setDeclarationDemand, ';
  assert.equal(source.split(anchor).length, 2);
  const r = (0, eval)(source.replace(anchor, 'return Object.freeze({defineClass, TypeBrand, ' + anchor.slice(22)));
  const core = r.core;
  const Record = r.defineClass(class { #b; constructor(a0, a1, a2, a3) { this.value = a0; this.__meta = a1; this.__extmap = a2; this.__hash = a3; } static c = (a0) => #b in a0; },
    'sample/C value', [], 1);
  const Plain = r.defineClass(class { #b; constructor(a0) { this.x = a0; } static c = (a0) => #b in a0; }, 'sample/P x', []);
  assert.equal(Record.c, undefined);
  const record = new Record('text', null, null, null), plain = new Plain(1);
  assert.equal(r.TypeBrand.type(record), Record);
  assert.equal(r.TypeBrand.type(plain), null);
  assert.equal(r.inspect(record).kind, 'map');
  assert.equal(core.prStr(core.assoc(record, core.keyword('b'), 2)), '#sample.C{:value "text", :b 2}');
  // Neither the prototype, nor an instance's fields, nor an instance as a
  // prototype forge it; a host's subclass constructs through the class and
  // keeps it. A makeType instance has none since light-cljs-1037: its
  // prototype's keyed kind tells it.
  for (const forged of [Object.create(Record.prototype), Object.create(record), Object.create(Plain.prototype),
    Object.defineProperties({}, Object.getOwnPropertyDescriptors(record)),
    Object.defineProperties(Object.create(Record.prototype), Object.getOwnPropertyDescriptors(record)),
    Record.prototype, Plain.prototype, {}, [], () => 1, Object.create(null)]) {
    assert.equal(r.TypeBrand.type(forged), undefined);
  }
  assert.equal(r.TypeBrand.type(new (class extends Record {})('sub', null, null, null)), Record);
  const Made = r.makeType(['value'], [], true, null, 'sample/M', null, function (value) { this.value = value; });
  assert.equal(r.TypeBrand.type(new Made(1)), undefined);
  assert.equal(r.inspect(new Made(1)).kind, 'map');
  for (const value of [null, undefined, 1, 'text', true]) assert.equal(r.TypeBrand.type(value), undefined);
  // An instance takes its brand once: a class constructor cannot be called
  // without `new`, on an instance or otherwise.
  assert.throws(() => Record.call(record, 'again', null, null, null), TypeError);
  assert.throws(() => Plain.apply(plain, [2]), TypeError);
  assert.equal(record.value, 'text');
  // An instance moved to another prototype loses its brand.
  const moved = new Plain(2);
  Object.setPrototypeOf(moved, Object.prototype);
  assert.equal(r.TypeBrand.type(moved), undefined);
  // A proxy has no brand, and one whose trap answers with itself without end
  // reads at most 64 prototypes.
  let traps = 0;
  const cyclic = new Proxy({}, { getPrototypeOf() { traps++; return cyclic; } });
  assert.equal(r.TypeBrand.type(cyclic), undefined);
  assert.equal(traps, 65);
  assert.equal(r.TypeBrand.type(new Proxy(record, {})), undefined);
}
console.log('class type brands passed');

// Collection helper checks use literal expectations and private payload inspection,
// independent of the differential encoder and compiler macro expansion.
{
  const r = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  const core = r.core, key = core.keyword('k'), keyPath = core.vector(key, 1);
  for (const makeMap of [core.arrayMap, core.hashMap])
    assert.throws(() => makeMap('missing'), error => error.message === 'No value supplied for key: missing');
  const original = core.withMeta(core.hashMap(key, core.vector(10, 20)), core.hashMap('source', true));
  const changed = core.updateIn(original, keyPath, (x, y) => x + y, 3);
  assert.deepEqual(r.inspect(core.get(original, key)).items, [10, 20]);
  assert.deepEqual(r.inspect(core.get(changed, key)).items, [10, 23]);
  assert.equal(core.meta(changed), core.meta(original));
  assert.equal(core.getIn(original, core.vector(key, 9), 'absent'), 'absent');
  assert.deepEqual(r.inspect(core.selectKeys(core.vector(1), core.vector(2))).entries, []);
  assert.deepEqual(r.inspect(core.selectKeys(core.hashMap('nil', null, 'false', false), core.vector('nil', 'false', 'absent'))).entries, [['nil', null], ['false', false]]);
  const pairs = core.zipmap(core.vector(core.vector(1), core.list(1)), core.vector(null, false));
  assert.equal(core.count(pairs), 1);
  assert.equal(core.get(pairs, core.vector(1)), false);
  assert.equal(core.hash(pairs), core.hash(core.hashMap(core.list(1), false)));
  const entry = new core.MapEntry('key', false, null);
  assert.equal(core.isMapEntry(entry), true);
  assert.equal(entry.call(null, 2, 'absent'), 'absent');
  assert.equal(core.get(entry, 0.5, 'absent'), 'absent');
  assert.equal(core.isMapEntry(core.withMeta(entry, null)), false);
  assert.deepEqual(r.inspect(core.pop(entry)).items, ['key']);
  for (const empty of [core.vector(), core.hashMap(), core.hashSet()]) {
    assert.notEqual(core.into(empty, null), empty);
    assert.equal(core.into(empty), empty);
    assert.equal(core.count(empty), 0);
  }
  const events = [];
  const input = r.makeReify([['ISeqable', 0, null], ['ISeqable/-seq', 1, function () { return this; }],
    ['ISeq', 0, null], ['ISeq/-first', 1, () => entry], ['ISeq/-rest', 1, () => null],
    ['INext', 0, null], ['INext/-next', 1, () => { events.push('next'); return null; }]]);
  const projected = core.keys(input);
  assert.equal(core.first(projected), 'key');
  assert.deepEqual(events, []);
  core.rest(projected);
  core.rest(projected);
  assert.deepEqual(events, ['next', 'next']);
  const set = core.withMeta(core.hashSet(1), core.hashMap('m', true));
  assert.equal(core.meta(core.set(set)), null);
  assert.equal(core.get(core.meta(set), 'm'), true);
}
console.log('persistent helper snapshots, metadata, map entries and traversal assertions passed');

// Transient ownership is private, independently of compiler observations.
{
  const original = c.withMeta(c.vector(1), c.hashMap('source', true));
  const t = c.transient(original);
  assert.equal(c.satisfies(c.IEditableCollection, original), true);
  assert.equal(c.satisfies(c.ITransientVector, t), true);
  for (const protocol of [c.ISeqable, c.ISequential, c.ICollection, c.IHash, c.IEquiv, c.IMeta, c.IWithMeta])
    assert.equal(c.satisfies(protocol, t), false);
  assert.equal(c.conjBang(t, 2), t);
  assert.equal(c.assocBang(t, 1, 20), t);
  const persistent = c.persistentBang(t);
  assert.equal(c.prStr(original), '[1]');
  assert.equal(c.prStr(persistent), '[1 20]');
  assert.equal(c.meta(persistent), null);
  assert.equal(c.hash(persistent), c.hash(c.vector(1,20)));
  for (const operation of [() => c.persistentBang(t), () => c.conjBang(t,3), () => c.assocBang(t,0,3), () => c.popBang(t), () => c.count(t), () => c.get(t,99), () => c.nth(t,0)])
    assert.throws(operation, /persistent!/);
  assert.equal(c.nth(t,99,'missing'),'missing');
  const retained = c.withMeta(c.vector(1),c.hashMap('key','retained')), query=c.vector(1);
  const tm=c.transient(c.hashMap(retained,10,0,20));
  c.assocBang(tm,query,11,-0,21);
  const pm=c.persistentBang(tm);
  assert.equal(c.count(pm),2);
  assert.equal(c.nth(c.find(pm,query),0),retained);
  assert.equal(c.get(tm,query),11); // Pinned hash-map lookup remains readable.
  assert.throws(() => c.count(tm), /persistent!/);
  const small=c.transient(c.arrayMap('a',1));
  c.persistentBang(small);
  assert.throws(() => c.get(small,'a'), /persistent!/);
  assert.equal(c.satisfies(c.IDrop,c.hashSet(retained)),false);
  const ts=c.transient(c.hashSet(retained));
  assert.equal(c.get(ts,query),query); // A transient set returns the query key.
  const ps=c.persistentBang(ts);
  assert.equal(c.get(ps,query),retained);
  assert.throws(() => c.get(ts,query), /persistent!/); // Small set's array map.
  const large=c.transient(c.set(c.range(10)));
  c.disjBang(large,2,4);c.persistentBang(large);
  assert.equal(c.get(large,3),3);
  assert.throws(() => c.disjBang(large,3), /persistent!/);
  let promoted=c.transient(c.arrayMap());
  const old=promoted;
  for(let i=0;i<9;i++) promoted=c.assocBang(promoted,i,i);
  assert.notEqual(promoted,old);
  assert.equal(c.count(old),8);
  assert.equal(c.count(c.persistentBang(promoted)),9);
  c.assocBang(old,0,42);
  assert.equal(c.get(c.persistentBang(old),0),42);
  const fail=c.transient(c.vector(1,2));
  assert.throws(() => c.assocBang(fail,0,5,5,9), /bounds/);
  assert.equal(c.prStr(c.persistentBang(fail)),'[5 2]');
  for(const value of [null,c.list(1),c.subvec(c.vector(1),0),c.sortedMap(1,2),{}])
    assert.throws(() => c.transient(value), /IEditableCollection/);
  // Forged prototypes and fields never confer editable storage.
  assert.throws(() => c.conjBang(Object.create(Object.getPrototypeOf(t)),3), /ITransientCollection/);
}
console.log('transient ownership, persistence, protocol and lookup assertions passed');

// Multimethod declaration rollback and source-frontier replay include table and
// cache state; JavaScript host effects (the validator call) remain observable.
{
  const k = x => runtime.keyword(null, x), empty = () => c.hashMap();
  const h = c.atom(c.derive(c.makeHierarchy(), k('child'), k('parent')));
  const methods = c.atom(empty()), preferences = c.atom(empty()), cache = c.atom(empty()), cached = c.atom(null);
  const mf = new c.MultiFn(runtime.symbol('test', 'multifn'), x => x, k('default'), h, methods, preferences, cache, cached);
  c.addMethod(mf, k('parent'), () => 'old');
  assert.equal(mf.call(null, k('child')), 'old');
  const oldTable = c.deref(methods), oldCache = c.deref(cache);
  assert.throws(() => runtime.declarationTransaction(() => {
    c.addMethod(mf, k('parent'), () => 'discarded');
    assert.equal(mf.call(null, k('child')), 'discarded');
    throw new Error('bundle failure');
  }), /bundle failure/);
  assert.equal(c.deref(methods), oldTable);
  assert.equal(c.deref(cache), oldCache);
  assert.equal(mf.call(null, k('child')), 'old');
  const install = runtime.declarationTransaction(() => c.addMethod(mf, k('parent'), () => 'new'), true);
  assert.equal(mf.call(null, k('child')), 'new');
  runtime.applyDeclarationPatches(install.patches, false);
  assert.equal(mf.call(null, k('child')), 'old');
  runtime.applyDeclarationPatches(install.patches, true);
  assert.equal(mf.call(null, k('child')), 'new');
  c.reset(h, c.makeHierarchy());
  assert.equal(c.getMethod(mf, k('child')), null);
}

// Public field accessors preserve brands even when host objects copy prototypes.
for (const [Type, fields] of [
  [c.Symbol, ['name', '_hash', '_meta']], [c.Cons, ['first', '__hash', 'meta']],
  [c.Keyword, ['_hash']], [c.List, ['__hash']], [c.Repeat, ['next', '__hash']],
  [c.Cycle, ['current', '_next']], [c.Iterate, ['seed', 'next']],
  ...['PersistentVector', 'Subvec', 'ChunkedSeq', 'PersistentQueue', 'PersistentArrayMap', 'PersistentHashMap', 'PersistentHashSet'].map(name => [c[name], ['__hash']])
]) {
  for (const field of fields) {
    const forged = Object.create(Type.prototype);
    // Rescoped (docs/value-layout.md, section 5, item 17): a value made by
    // reflection from a class's prototype is the runtime's own by its kind
    // since light-cljs-1079 (`ownedKind`), so the field accessor accepts it:
    // `__hash` writes its own field, and a repeat's, cycle's or iterate's
    // state writer reads the state it lacks. The symbols', conses' and
    // keywords' own accessors still test their fields.
    if (field === '__hash' && Type !== c.Cons) { forged[field] = 9; assert.equal(forged[field], 9); }
    else assert.throws(() => { forged[field] = 9; }, [c.Repeat, c.Cycle, c.Iterate].includes(Type) ? TypeError : /Expected public core value/);
    assert.equal(runtime.inspect(forged), null);
  }
}
console.log('public constructor fields preserve canonical payload brands');

// Lazy seqs, cells, views and chunks keep their payloads in private fields
// (light-cljs-259): a pipeline writes no WeakMap entry for the values its steps
// build, and a host object that inherits one's prototype, or copies its own
// properties onto that prototype, is no language value.
{
  const set = WeakMap.prototype.set;
  let writes = 0;
  WeakMap.prototype.set = function (...args) { writes++; return set.apply(this, args); };
  try {
    const steps = c.mapcat(c.identity, c.drop(1, c.partition(2, c.filter(c.isEven, c.mapSeq(c.inc, c.range(200))))));
    assert.equal(c.reduce(c.add, 0, steps), 10094);
  } finally { WeakMap.prototype.set = set; }
  assert.equal(writes, 0);
  const lazy = c.mapSeq(x => x + 1, c.range(40)), chunked = c.seq(lazy), chunk = c.chunkFirst(chunked);
  assert.equal(c.isChunkedSeq(chunked), true);
  assert.equal(c.count(chunk), 32);
  assert.equal(c.meta(lazy), null);
  assert.equal(lazy.meta, null);
  // A seq over an array is a class value (light-cljs-1010), and so are a
  // lazy seq, a chunked cons and a chunk (light-cljs-1029): their own keyed
  // fields copied onto their prototype make one by deliberate reflection
  // (docs/value-layout.md, section 5), so only their bare prototype is
  // checked; so are a cons and a list (light-cljs-1030).
  const classValue = c.seq([1, 2, 3]), consValue = c.cons(0, lazy), listValue = c.list(1, 2);
  const classValues = [lazy, chunked, chunk, classValue, consValue, listValue];
  // A class's mask bits (light-cljs-1070) answer `seq?` and `chunked-seq?`
  // of a value made from its prototype, as upstream's (rescoped,
  // docs/value-layout.md section 5); a chunk has none.
  for (const value of classValues) {
    const forged = Object.create(Object.getPrototypeOf(value));
    const copied = Object.defineProperties(Object.create(Object.getPrototypeOf(value)), Object.getOwnPropertyDescriptors(value));
    for (const candidate of classValues.includes(value) ? [forged] : [forged, copied]) {
      assert.equal(c.isSeq(candidate), declares(candidate, 'ISeq'));
      assert.equal(c.isChunkedSeq(candidate), declares(candidate, 'IChunkedSeq'));
      assert.equal(runtime.inspect(candidate), null);
      // `count` calls the class's `-count` slot, which no longer guards
      // against a value made by reflection since light-cljs-1066 (rescoped,
      // docs/value-layout.md section 5); a class without one walks its seq
      // where its mask declares `ISeqable` (light-cljs-1070, rescoped too),
      // else still throws.
      if (!Object.getPrototypeOf(candidate).cljs$core$ICounted$_count$arity$1$LKEY) {
        if (!declares(candidate, 'ISeqable')) assert.throws(() => c.count(candidate), /count not supported/);
        else { let steps = 0; for (let s = c.seq(candidate); s != null; s = c.next(s)) steps++; assert.equal(c.count(candidate), steps); }
      }
    }
  }
  // A chunked cons's and a range's cell define their fields, as a literal
  // does: a setter that the cell would inherit from Object.prototype never
  // sees one (light-cljs-237 made a range's cell a class instance).
  const names = ['kind', 'chunk', 'more', 'chunkedState', 'hash', 'head', 'end', 'step', 'integer', 'count'];
  let intercepted = 0;
  for (const name of names) Object.defineProperty(Object.prototype, name, {configurable: true, set() { intercepted++; throw new Error('inherited setter'); }});
  try {
    const doubled = c.chunkCons(c.chunkFirst(c.seq(c.mapSeq(x => x * 2, c.range(3)))), null);
    assert.equal(c.first(doubled), 0);
    assert.equal(c.prStr(c.rest(doubled)), '(2 4)');
    assert.equal(c.hash(doubled), c.hash(c.list(0, 2, 4)));
    assert.equal(c.prStr(c.range(3)), '(0 1 2)');
    assert.equal(c.count(c.range(0, 2, 0.5)), 4);
  } finally { for (const name of names) delete Object.prototype[name]; }
  assert.equal(intercepted, 0);
}
console.log('seq payloads are private fields that host objects cannot copy');

// Reduced markers, transients, queues, iterator seqs and the maps and sets
// outside the hash tries keep their payloads in private fields too
// (light-cljs-291), and `repeat` stores no nil metadata or hash: building
// one writes no WeakMap entry, and a host object that inherits one's
// prototype, or copies its own properties onto that prototype, is none of
// them.
{
  const set = WeakMap.prototype.set;
  let writes = 0;
  WeakMap.prototype.set = function (...args) { writes++; return set.apply(this, args); };
  try {
    // A runtime evaluated now, as the hash tries' stores keep the `set` they
    // find (`trieBrand`).
    const fresh = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8')), f = fresh.core;
    const key = f.keyword('a'), map = f.arrayMap(key, 1), members = f.hashSet(1);
    writes = 0;
    const built = {
      reduced: f.reduced(1), transientVector: f.transient(f.vector(1)), transientMap: f.transient(map),
      transientSet: f.transient(members), queue: f.conj(fresh.queueFromArray([1]), 2), iteratorSeq: f.seq(new Set([1, 2])),
      arrayMap: f.arrayMap(key, 2), assoc: f.assoc(map, 2, 3), set: f.hashSet(1, 2), conj: f.conj(members, 2),
      persisted: f.persistentBang(f.assocBang(f.transient(map), 5, 1)), repeat: f.repeat(2, 1), repeated: f.rest(f.repeat(3, 1))
    };
    assert.equal(writes, 0);
    WeakMap.prototype.set = set;
    assert.equal(f.isReduced(built.reduced), true);
    assert.equal(f.deref(built.reduced), 1);
    assert.equal(f.prStr(f.persistentBang(built.transientVector)), '[1]');
    assert.equal(f.prStr(f.persistentBang(built.transientMap)), '{:a 1}');
    assert.equal(f.prStr(f.persistentBang(built.transientSet)), '#{1}');
    assert.equal(f.prStr(built.queue), '#queue [1 2]');
    assert.equal(f.count(built.iteratorSeq), 2);
    assert.equal(f.prStr(f.vector(built.arrayMap, built.assoc, built.persisted, built.set, built.conj, built.repeat, built.repeated)),
      '[{:a 2} {:a 1, 2 3} {:a 1, 5 1} #{1 2} #{1 2} (1 1) (1 1)]');
    assert.equal(f.meta(built.repeat), null);
    assert.equal(built.repeat.meta, null);
    assert.equal(built.repeat.__hash, null);
    assert.equal(f.hash(built.repeat), f.hash(f.list(1, 1)));
    // Only a null slot goes unstored: an undefined one reads back as given.
    const undefinedSlots = f.Repeat(undefined, 2, 1, null, undefined);
    assert.equal(undefinedSlots.__hash, undefined);
    assert.equal(f.meta(undefinedSlots), undefined);
    assert.equal(f.Repeat(null, 2, 1, null, null).__hash, null);
    for (const [name, value] of Object.entries(built)) {
      // A transient vector (light-cljs-1009) and a seq over an array
      // (light-cljs-1010) are class values whose data are their own keyed
      // fields: a copy of those onto their prototype is deliberate
      // reflection, and one (docs/value-layout.md, section 5); so are a
      // repeat and its rest (light-cljs-1030), the maps and the map
      // transient (light-cljs-1012), and the hash sets and the set transient
      // (light-cljs-1013).
      const copies = ['transientVector', 'view', 'repeat', 'repeated', 'transientMap', 'arrayMap', 'assoc', 'persisted', 'transientSet', 'set', 'conj', 'reduced', 'queue', 'iteratorSeq'].includes(name) ? [] : [Object.defineProperties(Object.create(Object.getPrototypeOf(value)), Object.getOwnPropertyDescriptors(value))];
      // A transient vector's prototype declares the protocols it implements
      // (light-cljs-1028): what the protocol tests say of `Object.create` of
      // it is deliberate reflection (docs/value-layout.md, section 5); it
      // holds no state, so it is still no value to `inspect` or `persistent!`.
      // So do the other classes' since light-cljs-1070 (rescoped): the
      // protocol tests answer such a value's bits, and `count` walks its seq
      // where they declare `ISeqable`.
      const predicates = [[f.isReduced, null], [f.isMap, 'IMap'], [f.isSet, 'ISet'], [f.isSeq, 'ISeq'], [f.isCounted, 'ICounted'], [f.isColl, 'ICollection']];
      for (const candidate of [Object.create(Object.getPrototypeOf(value)), ...copies]) {
        if (name !== 'transientVector') for (const [predicate, protocol] of predicates) assert.equal(predicate(candidate), protocol !== null && declares(candidate, protocol), `${name}: ${protocol}`);
        assert.equal(fresh.inspect(candidate), null);
        // A class with a `-count` slot answers from it (light-cljs-1066, rescoped).
        if (name !== 'transientVector' && !Object.getPrototypeOf(candidate).cljs$core$ICounted$_count$arity$1$LKEY) {
          if (!declares(candidate, 'ISeqable')) assert.throws(() => f.count(candidate), /count not supported/);
          else { let steps = 0; for (let s = f.seq(candidate); s != null; s = f.next(s)) steps++; assert.equal(f.count(candidate), steps); }
        }
        assert.throws(() => f.persistentBang(candidate));
      }
    }
  } finally { WeakMap.prototype.set = set; }
}
console.log('reduced markers, transients, queues and array maps and sets are private fields too');

// Public find and the IFind fallback consume one retained map search.
{
  const events = [];
  const retained = runtime.makeReify([['IHash', 0, null], ['IHash/-hash', 1, () => 7]]);
  const value = c.atom(42);
  const query = runtime.makeReify([
    ['IHash', 0, null], ['IHash/-hash', 1, () => { events.push('hash'); return 7; }],
    ['IEquiv', 0, null], ['IEquiv/-equiv', 2, (_self, other) => { events.push('equiv'); return other === retained; }]
  ]);
  const old = c.withMeta(c.hashMap(retained, value, null, null), c.hashMap('tag', 'kept'));
  for (const lookup of [c.find, c.findProtocol]) {
    events.length = 0;
    const entry = lookup(old, query);
    assert.equal(c.keyProtocol(entry), retained);
    assert.equal(c.valProtocol(entry), value);
    assert.deepEqual(events, ['hash', 'equiv']);
    assert.equal(lookup(old, null) && c.valProtocol(lookup(old, null)), null);
    assert.equal(lookup(c.hashMap(), query), null);
    assert.deepEqual(events, ['hash', 'equiv']);
  }
  assert.equal(c.get(c.meta(old), 'tag'), 'kept');
  let receiver;
  receiver = runtime.makeReify([
    ['IFind', 0, null], ['IFind/-find', 2, function (self, key) {
      assert.equal(this, receiver); assert.equal(self, receiver);
      return new c.MapEntry('retained', key, null);
    }],
    ['IAssociative', 0, null], ['IAssociative/-contains-key?', 2, () => { throw new Error('unexpected contains'); }]
  ]);
  assert.equal(c.valProtocol(c.find(receiver, value)), value);
  assert.equal(c.valProtocol(c.findProtocol(receiver, value)), value);
}
console.log('public find preserves one search and direct receiver dispatch');

// No runtime prototype holds a kind table's number (light-cljs-237, whose
// tables light-cljs-1015 removed): the slots and the operations answer every
// kind. A host object that inherits a lazy seq's, a cell's or a view's
// prototype is still not a seq, and one that inherits a collection's
// prototype answers every operation as it did when the tables were there.
{
  const values = [c.list(1, 2), c.cons(0, c.list(1)), c.mapSeq(c.inc, c.vector(1, 2)), c.range(3), c.seq(c.mapSeq(c.inc, c.range(40))),
    c.seq(c.vector(1, 2)), c.seq(c.vec(c.range(40)))];
  const own = prototype => Object.getOwnPropertySymbols(prototype).filter(symbol => symbol !== Symbol.iterator);
  for (const value of values) assert.deepEqual(own(Object.getPrototypeOf(value)), []);
  // `seq`, `first`, `rest` and `next` of one call its class's slots since
  // light-cljs-1054, which no longer guard against a value made by
  // reflection (rescoped, docs/value-layout.md section 5).
  // `count` likewise calls a class's `-count` slot since light-cljs-1066
  // (rescoped); a class without one (a cons, a lazy seq) walks its seq,
  // as its mask declares `ISeqable` since light-cljs-1070 (rescoped).
  for (const forged of values.map(value => Object.create(Object.getPrototypeOf(value)))) {
    if (!Object.getPrototypeOf(forged).cljs$core$ICounted$_count$arity$1$LKEY) {
      assert.equal(declares(forged, 'ISeqable'), true);
      let steps = 0; for (let s = c.seq(forged); s != null; s = c.next(s)) steps++;
      assert.equal(c.count(forged), steps);
    }
  }
}
{
  const make = () => [c.vector(1, 2), c.subvec(c.vector(1, 2, 3), 1), c.vec(c.range(40)), c.hashMap('a', 1),
    c.arrayMap('a', 1, 'b', 2), c.sortedMap('b', 2, 'a', 1), c.hashSet(1, 2), c.sortedSet(2, 1),
    c.into(c.PersistentQueue.EMPTY, c.vector(1, 2)), c.list(1, 2), c.mapSeq(c.inc, c.vector(1, 2)), c.first(c.hashMap('k', 'v'))];
  const own = prototype => Object.getOwnPropertySymbols(prototype).filter(symbol => symbol !== Symbol.iterator);
  for (const value of make()) assert.deepEqual(own(Object.getPrototypeOf(value)), []);
}
// The collections' and the lazy seqs' branches look a method that
// JavaScript gives a runtime value up once, as the operations do (the Sol
// review of light-cljs-358): a getter that counts its reads is read once and
// its method called once per operation.
{
  const sentinel = c.PROTOCOL_SENTINEL;
  const counted = (value, slot, method, marker) => {
    let reads = 0;
    if (marker) value[marker] = sentinel;
    Object.defineProperty(value, slot, {get() { const n = ++reads; return (...args) => method(n, ...args); }, configurable: true});
    return () => reads;
  };
  const cases = [
    [c.vector(1), 'cljs$core$ICollection$_conj$arity$2$LKEY', null, v => c.conj(v, 2)],
    [c.hashSet(1), 'cljs$core$ICollection$_conj$arity$2$LKEY', null, s => c.conj(s, 2)],
    [c.hashMap('a', 1), 'cljs$core$ICollection$_conj$arity$2$LKEY', null, m => c.conj(m, c.vector('b', 2))],
    [c.into(c.PersistentQueue.EMPTY, c.vector(1)), 'cljs$core$ICollection$_conj$arity$2$LKEY', null, q => c.conj(q, 2)],
    [c.vector(1), 'cljs$core$IAssociative$_assoc$arity$3$LKEY', null, v => c.assoc(v, 0, 2)],
    [c.hashMap('a', 1), 'cljs$core$IAssociative$_assoc$arity$3$LKEY', null, m => c.assoc(m, 'a', 2)],
    [c.vector(1), 'cljs$core$ILookup$_lookup$arity$2$LKEY', 'cljs$core$ILookup$$LKEY', v => c.get(v, 0)],
    [c.hashMap('a', 1), 'cljs$core$ILookup$_lookup$arity$3$LKEY', 'cljs$core$ILookup$$LKEY', m => c.get(m, 'a', 'nf')],
    [c.hashSet(1), 'cljs$core$ILookup$_lookup$arity$2$LKEY', 'cljs$core$ILookup$$LKEY', s => c.get(s, 1)],
    [c.set(c.range(20)), 'cljs$core$ILookup$_lookup$arity$3$LKEY', 'cljs$core$ILookup$$LKEY', s => c.get(s, 1, 'nf')],
    [c.first(c.hashMap('a', 1)), 'cljs$core$ILookup$_lookup$arity$2$LKEY', 'cljs$core$ILookup$$LKEY', e => c.get(e, 0)],
    [c.first(c.hashMap('a', 1)), 'cljs$core$IIndexed$_nth$arity$2$LKEY', 'cljs$core$IIndexed$$LKEY', e => c.nth(e, 0)],
    [c.cons(0, c.list(1)), 'cljs$core$ISeq$_rest$arity$1$LKEY', 'cljs$core$ISeq$$LKEY', s => c.next(s)],
    [c.mapSeq(c.inc, c.vector(1, 2)), 'cljs$core$ISeqable$_seq$arity$1$LKEY', 'cljs$core$ISeqable$$LKEY', s => c.first(s)],
    // The collections' `first`, `rest` and `next` (light-cljs-375).
    ...[() => c.vector(1, 2), () => c.vec(c.range(40)), () => c.subvec(c.vector(1, 2, 3), 1), () => c.first(c.hashMap('a', 1)),
      () => c.hashMap('a', 1), () => c.hashSet(1), () => c.sortedSet(2, 1), () => c.into(c.PersistentQueue.EMPTY, c.vector(1))]
      .flatMap(make => [c.first, c.rest, c.next].map(op => [make(), 'cljs$core$ISeqable$_seq$arity$1$LKEY', 'cljs$core$ISeqable$$LKEY', op])),
  ];
  for (const [value, slot, marker, op] of cases) {
    const calls = [];
    const reads = counted(value, slot, (n, ...args) => { calls.push(n); return c.list(n); }, marker);
    op(value);
    assert.equal(reads(), 1, `${slot} read once`);
    assert.deepEqual(calls, [1], `${slot} called once`);
  }
}
// A lookup method that answers with the item `contains?` gave it for a
// missing key, the runtime's own `missing`, is called once by `get`, which
// gives that answer (Sol review of light-cljs-373).
for (const make of [() => c.hashSet(1), () => c.set(c.range(20)), () => c.vector(1), () => c.hashMap('a', 1)]) {
  const value = make();
  let saved, calls = 0;
  value.cljs$core$ILookup$$LKEY = c.PROTOCOL_SENTINEL;
  value.cljs$core$ILookup$_lookup$arity$3$LKEY = (_, k, nf) => (saved = nf);
  c.contains(value, 9);
  value.cljs$core$ILookup$_lookup$arity$2$LKEY = () => ++calls === 1 ? saved : 42;
  assert.equal(c.get(value, 1), saved);
  assert.equal(calls, 1);
  // ... and so is a `-seq` whose seq starts with it, by `first`
  // (light-cljs-375).
  let seqs = 0;
  value.cljs$core$ISeqable$$LKEY = c.PROTOCOL_SENTINEL;
  value.cljs$core$ISeqable$_seq$arity$1$LKEY = () => (seqs++, c.list(saved));
  assert.equal(c.first(value), saved);
  assert.equal(seqs, 1);
}
// ... and by `rest` and `next` of the collections (Sol review of
// light-cljs-375): a `-seq` whose seq's rest is `missing`, or whose rest's
// seq is, is called once, and the operation gives that answer.
{
  const donor = c.hashSet(1);
  let saved;
  donor.cljs$core$ILookup$$LKEY = c.PROTOCOL_SENTINEL;
  donor.cljs$core$ILookup$_lookup$arity$3$LKEY = (_, k, nf) => (saved = nf);
  c.contains(donor, 9);
  for (const make of [() => c.vector(1, 2), () => c.vec(c.range(40)), () => c.first(c.hashMap('a', 1)), () => c.hashMap('a', 1),
    () => c.hashSet(1), () => c.into(c.PersistentQueue.EMPTY, c.vector(1))]) {
    const value = make();
    let seqs = 0;
    value.cljs$core$ISeqable$$LKEY = c.PROTOCOL_SENTINEL;
    value.cljs$core$ISeqable$_seq$arity$1$LKEY = () => (seqs++, new c.Cons(null, 1, saved, null));
    assert.equal(c.rest(value), saved);
    assert.equal(seqs, 1);
    let tails = 0;
    const tail = runtime.makeReify([['ISeqable', 0, null], ['ISeqable/-seq', 1, () => (tails++, saved)]]);
    value.cljs$core$ISeqable$_seq$arity$1$LKEY = () => (seqs++, new c.Cons(null, 1, tail, null));
    assert.equal(c.next(value), saved);
    assert.deepEqual([seqs, tails], [2, 1]);
  }
}
// No answer an operation's branch gives is taken for the marker that sends
// the call to the operation's own path (light-cljs-387): `missing` saved as
// above, as a method's answer or as an item a collection stores, comes back
// from one call of each method.
{
  const donor = c.hashSet(1);
  let saved;
  donor.cljs$core$ILookup$$LKEY = c.PROTOCOL_SENTINEL;
  donor.cljs$core$ILookup$_lookup$arity$3$LKEY = (_, k, nf) => (saved = nf);
  c.contains(donor, 9);
  for (const [value, slot, op] of [
    [c.vector(1), 'cljs$core$ICollection$_conj$arity$2$LKEY', v => c.conj(v, 2)],
    [c.hashSet(1), 'cljs$core$ICollection$_conj$arity$2$LKEY', s => c.conj(s, 2)],
    [c.hashMap('a', 1), 'cljs$core$ICollection$_conj$arity$2$LKEY', m => c.conj(m, c.vector('b', 2))],
    [c.into(c.PersistentQueue.EMPTY, c.vector(1)), 'cljs$core$ICollection$_conj$arity$2$LKEY', q => c.conj(q, 2)],
    [c.vector(1), 'cljs$core$IAssociative$_assoc$arity$3$LKEY', v => c.assoc(v, 0, 2)],
    [c.hashMap('a', 1), 'cljs$core$IAssociative$_assoc$arity$3$LKEY', m => c.assoc(m, 'a', 2)],
  ]) {
    let calls = 0;
    value[slot] = () => ++calls === 1 ? saved : 42;
    assert.equal(op(value), saved, slot);
    assert.equal(calls, 1, slot);
  }
  // A lazy seq's branches, of a realized value whose `-first` or `-seq`
  // gives it, and a cell's `next`, whose rest's `-seq` does.
  let firsts = 0, seqs = 0;
  const head = runtime.makeReify([['ISeqable', 0, null], ['ISeqable/-seq', 1, self => self],
    ['ISeq', 0, null], ['ISeq/-first', 1, () => (firsts++, saved)], ['ISeq/-rest', 1, () => c.List.EMPTY]]);
  assert.equal(c.first(new c.LazySeq(null, () => head, null, null)), saved);
  assert.equal(firsts, 1);
  const empty = runtime.makeReify([['ISeqable', 0, null], ['ISeqable/-seq', 1, () => (seqs++, saved)]]);
  assert.equal(c.seq(new c.LazySeq(null, () => empty, null, null)), saved);
  assert.equal(seqs, 1);
  assert.equal(c.next(new c.Cons(null, 1, empty, null)), saved);
  assert.equal(seqs, 2);
  // Stored items, under a key whose `-equiv` counts its calls: as many as
  // for any other item.
  let equivs = 0;
  const key = () => runtime.makeReify([['IEquiv', 0, null], ['IEquiv/-equiv', 2, () => (equivs++, true)],
    ['IHash', 0, null], ['IHash/-hash', 1, () => 7]]);
  for (const make of [item => c.arrayMap(key(), item), item => c.hashMap(key(), item)]) {
    equivs = 0;
    assert.equal(c.get(make(5), key()), 5);
    const expected = equivs;
    equivs = 0;
    assert.equal(c.get(make(saved), key()), saved);
    assert.equal(equivs, expected);
  }
  const entry = c.first(c.hashMap(saved, saved));
  for (const [value, read] of [[c.vector(saved), x => c.nth(x, 0)], [c.vector(saved), x => c.get(x, 0)], [c.vector(saved), c.first],
    [entry, x => c.nth(x, 0)], [entry, x => c.get(x, 1)], [entry, c.first], [c.list(saved), c.first], [c.seq([saved]), c.first],
    [c.hashSet(saved), x => c.get(x, saved)], [c.hashMap('a', saved), x => c.get(x, 'a')], [c.cons(1, c.list(saved)), x => c.first(c.next(x))]])
    assert.equal(read(value), saved);
  // ... and a stored item a getter gives is read once (Sol review of this
  // change): the getter gives it first, then 42.
  const once = () => {
    const items = [], reads = {n: 0};
    Object.defineProperty(items, 0, {get: () => ++reads.n === 1 ? saved : 42, enumerable: true});
    return [items, reads];
  };
  for (const read of [items => c.first(c.seq(items)),
    items => c.nth(new c.PersistentVector(null, 1, 5, c.PersistentVector.EMPTY_NODE, items, null), 0),
    items => c.get(new c.PersistentVector(null, 1, 5, c.PersistentVector.EMPTY_NODE, items, null), 0)]) {
    const [items, reads] = once();
    assert.equal(read(items), saved);
    assert.equal(reads.n, 1);
  }
}
{
  // A subvector of a vector the public constructor built over a caller's
  // array reads the array as its seq does once the array shrinks.
  const items = [7, 8, 9];
  const shared = c.subvec(new c.PersistentVector(null, 3, 5, c.PersistentVector.EMPTY_NODE, items, null), 0, 3);
  items.length = 0;
  assert.equal(c.first(shared), null);
  assert.equal(c.rest(shared), c.List.EMPTY);
  assert.equal(c.next(shared), null);
}
// The dispatch cells that resolved keys keep (light-cljs-375) follow the
// declaration journal: a key looked up before any `extend-type` of it, with
// a core dispatcher (`ICounted/-count`) or without one (`IDeref/-deref`),
// finds what a transaction installs, replaces, rolls back, undoes, redoes and
// restores, beside an unrelated extension that stays.
{
  const r = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  const core = r.core;
  const outcome = thunk => { try { return thunk(); } catch (error) { return 'error'; } };
  const answers = () => [outcome(() => core.deref(5)), outcome(() => core.count(5)), outcome(() => core.deref('s')), outcome(() => core.count(true))];
  assert.deepEqual(answers(), ['error', 'error', 'error', 'error']);
  r.extendType('boolean', [['ICounted/-count', 1, () => 'b']]);
  const before = answers();
  assert.deepEqual(before, ['error', 'error', 'error', 'b']);
  const install = r.declarationTransaction(() => r.extendType('number', [['IDeref/-deref', 1, n => n + 1], ['ICounted/-count', 1, () => 'n']]), true);
  const installed = answers();
  assert.deepEqual(installed, [6, 'n', 'error', 'b']);
  const replace = r.declarationTransaction(() => r.extendType('number', [['IDeref/-deref', 1, n => n + 2], ['ICounted/-count', 1, () => 'm']]), true);
  assert.deepEqual(answers(), [7, 'm', 'error', 'b']);
  assert.throws(() => r.declarationTransaction(() => {
    r.extendType('string', [['IDeref/-deref', 1, s => s + '!'], ['ICounted/-count', 1, () => 's']]);
    assert.deepEqual(answers(), [7, 'm', 's!', 'b']);
    throw new Error('bundle failure');
  }), /bundle failure/);
  assert.deepEqual(answers(), [7, 'm', 'error', 'b']);
  r.applyDeclarationPatches(replace.patches, false);
  assert.deepEqual(answers(), installed);
  const saved = r.snapshotDeclarationPatches(install.patches);
  r.applyDeclarationPatches(install.patches, false);
  assert.deepEqual(answers(), before);
  r.applyDeclarationPatches(install.patches, true);
  assert.deepEqual(answers(), installed);
  r.applyDeclarationPatches(install.patches, false);
  r.restoreDeclarationPatches(saved);
  assert.deepEqual(answers(), installed);
  r.applyDeclarationPatches(replace.patches, true);
  assert.deepEqual(answers(), [7, 'm', 'error', 'b']);
}
console.log('kind tables stay private to the runtime');

// runtime_value_enumeration_contract (docs/value-layout.md, question 3, which
// the user answered yes): a runtime class value's data are own fields whose
// names end in the build's key (`$LKEY` in this raw runtime), so
// `Object.keys`, `Object.entries`, `for...in` and spread list them, as
// upstream ClojureScript's values list theirs; `JSON.stringify` is
// unchanged through the class bases' `toJSON`, and properties a program
// gives a value still serialize.
{
  const r = runtime, core = r.core;
  const values = {
    vector: r.vector(1, 2), entry: core.first(core.hashMap(1, 2)), subvec: core.subvec(r.vector(1, 2, 3), 1),
    transientVector: core.transient(r.vector(1)),
    // The seqs over an array or a string, and rest arguments (light-cljs-1010).
    indexedSeq: core.seq([1, 2]), stringSeq: core.next(core.seq('ab')),
    chunkedSeq: core.next(core.seq(core.vec(Array.from({length: 40}, (_, i) => i)))),
    restArguments: r.fnRest([1, 2, 3], 1),
    // Keywords and symbols (light-cljs-1011).
    keyword: core.keyword('n', 'k'), symbol: core.symbol('n', 's'),
    // Lazy seqs, chunked conses, chunks and chunk buffers (light-cljs-1029).
    lazySeq: core.mapSeq(core.inc, r.vector(1, 2)),
    chunkedCons: core.seq(core.mapSeq(core.inc, core.vec(Array.from({length: 40}, (_, i) => i)))),
    chunk: core.arrayChunk([1, 2], 0, 2), chunkBuffer: core.chunkBuffer(2),
    // Lists, conses, ranges, repeats, iterates, cycles and key seqs
    // (light-cljs-1030); their computed `first` and `rest` are getters of
    // the prototype, which neither enumeration nor JSON runs.
    list: core.list(1, 2), emptyList: core.list(), cons: core.cons(0, core.list(1)),
    range: core.range(3), floatRange: core.range(0.5, 3), repeat: core.repeat(2, 1),
    iterate: core.iterate(x => { throw new Error('realized ' + x); }, 0), cycle: core.cycle(r.vector(1, 2)),
    keySeq: core.keys(core.arrayMap(1, 2)),
    // Array, hash and sorted maps and the map transients (light-cljs-1012).
    arrayMap: core.arrayMap(1, 2), hashMap: core.hashMap(1, 2), sortedMap: core.sortedMap(1, 2),
    transientArrayMap: core.transient(core.arrayMap(1, 2)), transientHashMap: core.transient(core.hashMap(1, 2)),
    // Hash and array sets, set transients, queues, reduced values and
    // iterator seqs (light-cljs-1013).
    arraySet: core.hashSet(1, 2), hashSet: core.set(Array.from({length: 20}, (_, i) => i)), transientSet: core.transient(core.hashSet(1)),
    queue: core.conj(r.queueFromArray([1]), 2), reduced: core.reduced(1), iteratorSeq: core.seq(new Set([1, 2])),
    // An iterator seq is a plain object to enumeration and printing, as
    // before, and so is an eduction: their fields are not enumerable.
    delay: new core.Delay(() => 1, null), uuid: core.uuid('00000000-0000-0000-0000-000000000000'), eduction: new core.Eduction(core.identity, r.vector(1)),
    // A sorted map's nodes, map entries, and its seq over them
    // (light-cljs-1035).
    treeNode: core.first(core.sortedMap(1, 2)), sortedMapSeq: core.seq(core.sortedMap(1, 2)),
    // A sorted set holds its tree map (light-cljs-1038).
    sortedSet: core.sortedSet(1, 2)
  };
  const view = ['arr$LKEY', 'i$LKEY', 'indexed$LKEY', 'view$LKEY'];
  const trie = ['meta$LKEY', 'cnt$LKEY', 'shift$LKEY', 'root$LKEY', 'tail$LKEY', 'hash$LKEY'];
  // Vectors, subvectors, map entries and transient vectors hold their store's
  // fields, their metadata and their hash themselves (light-cljs-1026).
  const fields = {vector: trie, entry: trie, subvec: ['meta$LKEY', 'cnt$LKEY', 'sub$LKEY', 'begin$LKEY', 'built$LKEY', 'hash$LKEY', 'v$LKEY'],
    transientVector: ['cnt$LKEY', 'shift$LKEY', 'root$LKEY', 'tail$LKEY', 'edit$LKEY', 'editable$LKEY'], indexedSeq: view, stringSeq: view, restArguments: view,
    chunkedSeq: [...view, 'vec$LKEY', 'base$LKEY'], keyword: ['ns$LKEY', 'name$LKEY', 'fqn$LKEY', 'hash$LKEY'],
    symbol: ['ns$LKEY', 'name$LKEY', 'str$LKEY', 'hash$LKEY', 'meta$LKEY'], lazySeq: ['fn$LKEY', 's$LKEY', 'hash$LKEY'],
    chunkedCons: ['chunk$LKEY', 'more$LKEY', 'hash$LKEY'], chunk: ['arr$LKEY', 'off$LKEY', 'end$LKEY', 'first$LKEY', 'step$LKEY'],
    chunkBuffer: ['buf$LKEY', 'end$LKEY'],
    list: ['cell$LKEY', 'first$LKEY', 'rest$LKEY', 'count$LKEY'], emptyList: ['cell$LKEY', 'count$LKEY', 'hash$LKEY'],
    cons: ['cell$LKEY', 'first$LKEY', 'rest$LKEY'],
    range: ['cell$LKEY', 'first$LKEY', 'end$LKEY', 'step$LKEY', 'integer$LKEY', 'count$LKEY'],
    floatRange: ['cell$LKEY', 'first$LKEY', 'end$LKEY', 'step$LKEY', 'integer$LKEY'],
    repeat: ['cell$LKEY', 'remaining$LKEY', 'first$LKEY', 'next$LKEY'],
    iterate: ['cell$LKEY', 'f$LKEY', 'prev$LKEY', 'seed$LKEY', 'realized$LKEY', 'next$LKEY'],
    cycle: ['cell$LKEY', 'all$LKEY', 'prev$LKEY', 'current$LKEY', 'next$LKEY'], keySeq: ['cell$LKEY', 'mseq$LKEY'],
    arrayMap: ['cnt$LKEY', 'arr$LKEY'], hashMap: ['cnt$LKEY', 'root$LKEY', 'nil$LKEY', 'lit$LKEY'], sortedMap: ['comp$LKEY', 'tree$LKEY', 'cnt$LKEY', 'pageStore$LKEY'],
    transientArrayMap: ['editable$LKEY', 'arr$LKEY'], transientHashMap: ['edit$LKEY', 'cnt$LKEY', 'root$LKEY', 'nil$LKEY'],
    arraySet: ['entries$LKEY', 'skind$LKEY'], hashSet: ['entries$LKEY', 'skind$LKEY'], transientSet: ['state$LKEY'], queue: ['front$LKEY', 'rear$LKEY', 'cnt$LKEY'],
    reduced: ['val$LKEY'], iteratorSeq: [], delay: ['state$LKEY'], uuid: ['uuid$LKEY', 'hash$LKEY'], eduction: [],
    treeNode: [...trie, 'left$LKEY', 'right$LKEY', 'red$LKEY'], sortedMapSeq: ['cell$LKEY', 'stack$LKEY', 'ascending$LKEY', 'cnt$LKEY'],
    sortedSet: ['treeMap$LKEY']};
  for (const [name, value] of Object.entries(values)) {
    const field = fields[name];
    assert.deepEqual(Object.keys(value), field, name);
    assert.deepEqual(Object.entries(value).map(([key]) => key), field, name);
    assert.deepEqual(Object.keys({...value}), field, name);
    const listed = [];
    for (const key in value) if (Object.hasOwn(value, key)) listed.push(key);
    assert.deepEqual(listed, field, name);
    assert.equal(JSON.stringify(value), '{}', name);
    assert.equal(JSON.stringify([value]), '[{}]', name);
    // The fields carry the key: none is an upstream name a host could read
    // by accident.
    for (const key of Object.keys(value)) assert.ok(key.endsWith('$LKEY'), key);
  }
  // A var's and a function with metadata's fields are not enumerable
  // (light-cljs-1038 and its Sol review): they stringify and enumerate as
  // before, when they held only their functions, a wrapped function's
  // `toJSON` included.
  const aVar = new core.Var(() => 1, core.symbol('x'), null), wrapped = () => 1;
  wrapped.toJSON = () => 7;
  const metaFn = core.withMeta(wrapped, core.hashMap(1, 2));
  for (const value of [aVar, metaFn, core.withMeta(aVar, core.hashMap(1, 2))]) {
    assert.equal(JSON.stringify(value), '{}');
    for (const key of Object.keys(value)) assert.ok(!key.endsWith('$LKEY'), key);
  }
  assert.equal(core.isVar(core.withMeta(aVar, core.hashMap(1, 2))), true);
  assert.equal(metaFn.call(null), 1);
  // A public constructor's undefined arguments stay undefined, and the value
  // stays what it is (the same review).
  const noMap = new core.PersistentTreeSet(null, undefined, null), noSym = new core.Var(() => 1, undefined, null);
  assert.equal(noMap.tree_map, undefined);
  assert.equal(core.isSet(noMap), true);
  assert.equal(core.count(noMap), 0);
  assert.equal(core.prStr(core.clone(noMap)), '#{}');
  assert.equal(noSym.sym, undefined);
  assert.equal(core.isVar(noSym), true);
  assert.equal(core.isVar(core.withMeta(noSym, core.hashMap(1, 2))), true);
  // Two loads of one build recognize each other's vars by the shared key;
  // a copy `with-meta` makes in either is callable (the second Sol review).
  const other = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  for (const [from, to] of [[r, other], [other, r]]) {
    const v = from.makeVar(() => x => x + 1, from.core.symbol('f')), copy = to.core.withMeta(v, to.core.hashMap(1, 2));
    assert.equal(to.core.isVar(copy), true);
    assert.equal(copy.call(null, 1), 2);
    assert.equal(to.core.apply(copy, [2]), 3);
    assert.equal(to.core.deref(copy)(3), 4);
    assert.equal(to.core.prStr(to.core.meta(copy)), '{1 2}');
  }
  const marked = r.vector(1);
  marked.note = 'kept';
  assert.equal(JSON.stringify(marked), '{"note":"kept"}');
  assert.equal(core.count(marked), 1);
  // An own `__proto__` property serializes as an object rest copied it, with
  // no setter of `Object.prototype` run (the Sol review of light-cljs-1026).
  // So for seqs (the Sol review of light-cljs-1030), and for maps and map
  // transients (the Sol review of light-cljs-1012).
  for (const value of [r.vector(1), core.first(core.hashMap(1, 2)), core.subvec(r.vector(1, 2), 1), core.transient(r.vector(1)),
    core.list(1), core.cons(0, core.list(1)), core.seq([1]), core.mapSeq(core.inc, r.vector(1)),
    core.arrayMap(1, 2), core.hashMap(1, 2), core.sortedMap(1, 2), core.transient(core.arrayMap(1, 2)), core.transient(core.hashMap(1, 2))]) {
    Object.defineProperty(value, '__proto__', {value: 7, enumerable: true});
    assert.equal(JSON.stringify(value), '{"__proto__":7}');
  }
  // A public constructor's vector keeps an undefined count as given, and is
  // still a vector with its metadata and hash (the Sol review of
  // light-cljs-1026).
  const undefinedCount = new core.PersistentVector(core.hashMap('m', 1), undefined, 5, null, [], 17);
  assert.equal(core.isVector(undefinedCount), true);
  assert.equal(core.equal(core.meta(undefinedCount), core.hashMap('m', 1)), true);
  assert.equal(core.hash(undefinedCount), 17);
  for (const markedMap of [core.arrayMap(1, 2), core.hashMap(1, 2), core.sortedMap(1, 2)]) {
    markedMap.note = 'kept';
    assert.equal(JSON.stringify(markedMap), '{"note":"kept"}');
    assert.equal(JSON.stringify({m: markedMap}), '{"m":{"note":"kept"}}');
    assert.equal(core.get(markedMap, 1), 2);
  }
  const markedSeq = core.seq([1]);
  markedSeq.note = 'kept';
  assert.equal(JSON.stringify(markedSeq), '{"note":"kept"}');
  assert.equal(core.first(markedSeq), 1);
  // Rest arguments are neither frozen nor copied twice: an array a call
  // built for them from 0 is the seq's own.
  const own = [1, 2], rest = r.fnRest(own, 0);
  assert.equal(Object.isFrozen(own), false);
  assert.equal(core.count(rest), 2);
  assert.equal(core.first(core.next(rest)), 2);
  assert.equal(r.fnRest(own, 2), null);
}
console.log('runtime_value_enumeration_contract: keyed fields enumerate, JSON is unchanged');

// vector_family_prototype_contract (light-cljs-1028; docs/value-layout.md,
// section 3): the prototypes of vectors, subvectors, map entries and
// transient vectors declare exactly the core protocols their values
// implement, the ones with a mask bit by the keyed masks (`protocolMaskNames`'
// bits, the last of a duplicated name) and the others by a keyed marker,
// and hold the keyed slots of the slot-first operations, each answering as
// its operation does. `implements?` and `satisfies?` give every value of
// these kinds, its prototype's or another constructor's, the same answers.
{
  const source = fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8');
  const masks = new Map(maskNames.map((name, index) => [name, [index >> 5, 1 << (index % 32)]]));
  const protocols = Object.keys(c).filter(name => /^I[A-Z]|^ASeq$|^Fn$|^Inst$/.test(name) && typeof c[name] === 'function');
  const vectorLike = 'IFn ICounted IEmptyableCollection ICollection IIndexed ILookup IAssociative IStack IVector IMeta IWithMeta IReduce IEquiv IHash ISeqable ISequential IReversible IPrintWithWriter IComparable IIterable IDrop IFind';
  const nth = ['cljs$core$IIndexed$_nth$arity$2$LKEY', 'cljs$core$IIndexed$_nth$arity$3$LKEY'];
  const lookup = ['cljs$core$ILookup$_lookup$arity$2$LKEY', 'cljs$core$ILookup$_lookup$arity$3$LKEY'];
  const count = 'cljs$core$ICounted$_count$arity$1$LKEY', peek = 'cljs$core$IStack$_peek$arity$1$LKEY';
  const conj = 'cljs$core$ICollection$_conj$arity$2$LKEY', assoc = 'cljs$core$IAssociative$_assoc$arity$3$LKEY';
  const seq = 'cljs$core$ISeqable$_seq$arity$1$LKEY';
  const persistentSlots = [...nth, ...lookup, count, peek, conj, assoc, seq];
  const source3 = r => r.vector(1, 2, 3, 4);
  const kinds = [
    ['vector', () => [runtime.vector(1, 2, 3), c.vector(), c.assoc(c.subvec(source3(runtime), 1, 3), 0, 9), c.PersistentVector(null, 2, 5, null, [1, 2], null)],
      vectorLike + ' IKVReduce IEditableCollection ICloneable', persistentSlots],
    ['subvec', () => [c.subvec(source3(runtime), 1, 3), c.subvec(c.vec(c.range(40)), 2, 39), c.Subvec(null, source3(runtime), 1, 3, null), c.Subvec(null, c.list(1, 2, 3), 0, 2, null), c.Subvec(null, source3(runtime), 3, 1, null)],
      vectorLike + ' IKVReduce ICloneable', persistentSlots],
    ['entry', () => [c.first(c.hashMap(1, 2)), c.find(c.hashMap('a', 'b'), 'a'), c.MapEntry('k', 'v', null)],
      vectorLike + ' IMapEntry', persistentSlots],
    // A transient vector that is no longer editable too: its slots throw as
    // the operations do.
    ['transientVector', () => { const persisted = c.transient(runtime.vector(1)); c.persistentBang(persisted); return [c.transient(runtime.vector(1, 2)), c.transient(c.vec(c.range(40))), persisted]; },
      'IFn ICounted IIndexed ILookup ITransientCollection ITransientAssociative ITransientVector', [...nth, ...lookup, count]]
  ];
  for (const [kind, make, implemented, slots] of kinds) {
    const values = make(), proto = Object.getPrototypeOf(values[0]), names = implemented.split(' ');
    const parts = [0, 0];
    for (const name of names) if (masks.has(name)) parts[masks.get(name)[0]] |= masks.get(name)[1];
    for (const value of values) assert.equal(Object.getPrototypeOf(value), proto, `${kind}: one prototype`);
    for (const part of [0, 1]) {
      const mask = 'cljs$lang$protocol_mask$partition' + part + '$$LKEY';
      assert.ok(Object.prototype.hasOwnProperty.call(proto, mask), `${kind}: own ${mask}`);
      assert.equal(proto[mask], parts[part], `${kind}: ${mask}`);
    }
    for (const name of protocols) {
      const marker = proto['cljs$core$' + name + '$$LKEY'];
      assert.equal(marker, !masks.has(name) && names.includes(name) ? c.protocolSentinel : undefined, `${kind}: marker ${name}`);
      for (const value of values) {
        assert.equal(c.implements(c[name], value), names.includes(name), `${kind}: implements? ${name}`);
        assert.equal(c.satisfies(c[name], value), names.includes(name), `${kind}: satisfies? ${name}`);
      }
    }
    for (const slot of [...persistentSlots]) {
      assert.equal(Object.prototype.hasOwnProperty.call(proto, slot), slots.includes(slot), `${kind}: own ${slot}`);
      if (slots.includes(slot)) assert.equal(typeof proto[slot], 'function', `${kind}: ${slot}`);
    }
    // Each slot answers as its operation does, for every value of the kind:
    // the compile-time runtime's protocol lookup finds and calls it.
    for (const value of values) {
      const answers = [
        [nth[0], [0], () => c.nth(value, 0)], [nth[1], [7, 'nf'], () => c.nth(value, 7, 'nf')],
        [lookup[0], [1], () => c.get(value, 1)], [lookup[1], ['k', 'nf'], () => c.get(value, 'k', 'nf')],
        [count, [], () => c.count(value)], [peek, [], () => c.peek(value)],
        [conj, [5], () => c.conj(value, 5)], [assoc, [0, 6], () => c.assoc(value, 0, 6)], [seq, [], () => c.seq(value)]];
      // An answer, or the message of what the call threw.
      const outcome = thunk => { try { const result = thunk(); return 'ok ' + c.prStr(result); } catch (error) { return 'error ' + error.message; } };
      for (const [slot, args, operation] of answers) {
        if (!slots.includes(slot)) continue;
        // A slot no longer guards against a value with the prototype and no
        // fields, as only reflection makes: the seq walk's since
        // light-cljs-1054, the lookups' (`-nth`, `-lookup`, `-count`,
        // `-peek`) since light-cljs-1066, and the updates' (`-conj`,
        // `-assoc`) since light-cljs-1068 (rescoped, docs/value-layout.md
        // section 5).
        assert.equal(outcome(() => proto[slot].call(value, value, ...args)), outcome(operation), `${kind}: ${slot} of ${c.prStr(value)}`);
      }
    }
  }
}
console.log('vector_family_prototype_contract: masks, markers and slots of the vector classes');

// class_protocol_masks (light-cljs-1070; docs/value-layout.md, "What
// light-cljs-1070 landed"): the prototypes of the other runtime classes hold
// the bits of every protocol their values' native tests answer, the same for
// each value (an indexed seq's that differ with its `view` excepted, which
// have no bit), and `implements?` of every value gives what the bits say.
{
  const big = c.zipmap(c.range(100), c.range(100)), mid = c.zipmap(c.range(20), c.range(20));
  const classes = [
    ['indexed seq', () => [c.seq([1, 2, 3]), c.seq(c.hashSet(1, 2)), c.IndexedSeq([1, 2], 0, null), c.seq('abc'), c.rest(c.seq([1, 2, 3])), c.seq(c.conj(c.PersistentQueue.EMPTY, 1))],
      'IEmptyableCollection ICollection ISeq INext IMeta IWithMeta IEquiv IHash ISeqable ISequential IPrintWithWriter IIterable', 'ICounted IIndexed ASeq IReduce IReversible ICloneable IDrop'],
    ['chunked seq', () => [c.seq(c.vec(c.range(40)))],
      'IEmptyableCollection ICollection ISeq INext IMeta IWithMeta IReduce IEquiv IHash ISeqable ISequential IPrintWithWriter ICounted ASeq IChunkedSeq IChunkedNext IIterable IDrop', ''],
    ['array node seq', () => [c.seq(mid), c.seq(big)],
      'IEmptyableCollection ICollection ISeq INext IMeta IWithMeta IReduce IEquiv IHash ISeqable ISequential IPrintWithWriter ASeq IIterable', ''],
    ['node seq', () => [c.seq(c.hashMap(1, 2)), c.seq(c.hashMap('a', 1))],
      'IEmptyableCollection ICollection ISeq INext IMeta IWithMeta IReduce IEquiv IHash ISeqable ISequential IPrintWithWriter ASeq IIterable', ''],
    ['array map seq', () => [c.seq(c.arrayMap(1, 2, 3, 4))],
      'IEmptyableCollection ICollection ISeq INext IMeta IWithMeta IReduce IEquiv IHash ISeqable ISequential IPrintWithWriter ICounted IIterable IDrop', ''],
    ['reversed seq', () => [c.rseq(c.vector(1, 2)), c.rseq(c.vec(c.range(40)))],
      'IEmptyableCollection ICollection ISeq INext IMeta IWithMeta IReduce IEquiv IHash ISeqable ISequential IPrintWithWriter ICloneable IIterable', ''],
    ['sorted map seq', () => [c.seq(c.sortedMap(1, 2, 3, 4)), c.rseq(c.sortedMap(1, 2))],
      'IEmptyableCollection ICollection ISeq INext IMeta IWithMeta IReduce IEquiv IHash ISeqable ISequential IPrintWithWriter ICounted IIterable', ''],
    ['list', () => [c.list(1, 2), c.list(1)],
      'ICounted IEmptyableCollection ICollection ASeq ISeq INext IStack IMeta IWithMeta IReduce IEquiv IHash ISeqable ISequential IList IPrintWithWriter ICloneable IIterable', ''],
    ['empty list', () => [c.list()],
      'ICounted IEmptyableCollection ICollection ISeq INext IStack IMeta IWithMeta IReduce IEquiv IHash ISeqable ISequential IList IPrintWithWriter ICloneable IIterable', ''],
    ['cons', () => [c.cons(1, c.list(2)), c.cons(1, c.vector(2))],
      'IEmptyableCollection ICollection ASeq ISeq INext IStack IMeta IWithMeta IReduce IEquiv IHash ISeqable ISequential IList IPrintWithWriter ICloneable IIterable', ''],
    ['integer range', () => [c.range(3), c.range(0, 10, 2)],
      'IEmptyableCollection ICollection ISeq INext IMeta IWithMeta IReduce IEquiv IHash ISeqable ISequential IPrintWithWriter ICounted IIndexed IChunkedSeq IChunkedNext ICloneable IIterable IDrop', ''],
    ['range', () => [c.range(0.5, 3), c.range()],
      'IEmptyableCollection ICollection ISeq INext IMeta IWithMeta IReduce IEquiv IHash ISeqable ISequential IPrintWithWriter IChunkedSeq IChunkedNext ICloneable IIterable', ''],
    ['repeat', () => [c.repeat(3, 1), c.repeat(1)],
      'IEmptyableCollection ICollection ISeq INext IMeta IWithMeta IReduce IEquiv IHash ISeqable ISequential IPrintWithWriter IPending IDrop', ''],
    ['iterate', () => [c.iterate(c.inc, 0)],
      'IEmptyableCollection ICollection ISeq INext IMeta IWithMeta IReduce ISeqable ISequential IPrintWithWriter IPending', ''],
    ['cycle', () => [c.cycle(c.vector(1, 2))],
      'IEmptyableCollection ICollection ISeq INext IMeta IWithMeta IReduce ISeqable ISequential IPrintWithWriter IPending', ''],
    ['key seq', () => [c.keys(c.hashMap(1, 2)), c.vals(c.hashMap(1, 2)), c.keys(mid)],
      'IEmptyableCollection ICollection ISeq INext IMeta IWithMeta IReduce IEquiv IHash ISeqable ISequential IPrintWithWriter IStack IIterable', ''],
    ['re-seq cons', () => [c.reSeq(/a/g, 'aa')],
      'IEmptyableCollection ICollection ASeq ISeq INext IStack IMeta IWithMeta IReduce IEquiv IHash ISeqable ISequential IList IPrintWithWriter ICloneable IIterable', ''],
    ['lazy seq', () => [c.LazySeq(null, () => c.list(1), null, null), c.mapSeq(c.inc, c.list(1, 2))],
      'IEmptyableCollection ICollection ISeq INext IMeta IWithMeta IReduce IEquiv IHash ISeqable ISequential IPrintWithWriter IPending IIterable', ''],
    ['chunked cons', () => [c.seq(c.mapSeq(c.inc, c.vec(c.range(40))))],
      'IEmptyableCollection ICollection ASeq ISeq INext IMeta IWithMeta IEquiv IHash ISeqable ISequential IPrintWithWriter IChunkedSeq IChunkedNext', ''],
    ['keyword', () => [c.keyword('a'), c.keyword('n', 'a')],
      'IFn IEquiv IHash IPrintWithWriter IComparable INamed', ''],
    ['symbol', () => [c.symbol('s'), c.symbol('n', 's')],
      'IFn IMeta IWithMeta IEquiv IHash IPrintWithWriter IComparable INamed', ''],
    ['array map', () => [c.arrayMap(1, 2), c.arrayMap()],
      'IFn ICounted IEmptyableCollection ICollection ILookup IAssociative IMap IMeta IWithMeta IReduce IKVReduce IEquiv IHash ISeqable IPrintWithWriter ICloneable IIterable IEditableCollection IDrop', ''],
    ['hash map', () => [c.hashMap(1, 2), mid, big],
      'IFn ICounted IEmptyableCollection ICollection ILookup IAssociative IMap IMeta IWithMeta IReduce IKVReduce IEquiv IHash ISeqable IPrintWithWriter ICloneable IIterable IEditableCollection', ''],
    ['sorted map', () => [c.sortedMap(1, 2), c.sortedMap()],
      'IFn ICounted IEmptyableCollection ICollection ILookup IAssociative IMap IMeta IWithMeta IReduce IKVReduce IEquiv IHash ISeqable IPrintWithWriter ICloneable IIterable IReversible ISorted', ''],
    ['transient array map', () => [c.transient(c.arrayMap(1, 2))],
      'IFn ICounted ILookup ITransientCollection ITransientAssociative ITransientMap', ''],
    ['transient hash map', () => [c.transient(big)],
      'IFn ICounted ILookup ITransientCollection ITransientAssociative ITransientMap', ''],
    ['hash set', () => [c.hashSet(1, 2), c.into(c.hashSet(), c.range(40)), c.hashSet()],
      'IFn ICounted IEmptyableCollection ICollection ILookup ISet IMeta IWithMeta IEquiv IHash ISeqable IPrintWithWriter ICloneable IIterable IEditableCollection', ''],
    ['transient set', () => [c.transient(c.hashSet(1))],
      'IFn ICounted ILookup ITransientCollection ITransientSet', ''],
    ['queue', () => [c.conj(c.PersistentQueue.EMPTY, 1), c.PersistentQueue.EMPTY],
      'ICounted IEmptyableCollection ICollection ISeq INext IStack IMeta IWithMeta IEquiv IHash ISeqable ISequential IPrintWithWriter ICloneable IIterable', ''],
    ['sorted set', () => [c.sortedSet(1)],
      'IFn ICounted IEmptyableCollection ICollection ILookup ISet IMeta IWithMeta IEquiv IHash ISeqable IPrintWithWriter ICloneable IIterable IReversible ISorted', '']
  ];
  for (const [label, make, declared, varying] of classes) {
    const values = make(), proto = Object.getPrototypeOf(values[0]), names = declared.split(' '), varies = varying.split(' ');
    for (const value of values) assert.equal(Object.getPrototypeOf(value), proto, `${label}: one prototype`);
    for (const name of new Set(maskNames)) {
      assert.equal(declares(proto, name), names.includes(name), `${label}: bit ${name}`);
      if (varies.includes(name) || typeof c[name] !== 'function') continue;
      for (const value of values) assert.equal(c.implements(c[name], value), names.includes(name), `${label}: implements? ${name}`);
    }
  }
}
console.log('class_protocol_masks: masks of the other runtime classes');

// A hash or array set's and a queue's `-count`, `-seq` and `-conj`, a set's
// `-lookup` and a vector's, a subvector's and a map entry's
// `-contains-key?` are slots of their prototypes (light-cljs-1046): each
// answers as its operation does for every value of the class, a public
// constructor's included, and a value made by reflection gets `noBranch`.
{
  const count = 'cljs$core$ICounted$_count$arity$1$LKEY', seq = 'cljs$core$ISeqable$_seq$arity$1$LKEY';
  const conj = 'cljs$core$ICollection$_conj$arity$2$LKEY', lookup = ['cljs$core$ILookup$_lookup$arity$2$LKEY', 'cljs$core$ILookup$_lookup$arity$3$LKEY'];
  const contains = 'cljs$core$IAssociative$_contains_key_QMARK_$arity$2$LKEY';
  const outcome = thunk => { try { return 'ok ' + c.prStr(thunk()); } catch (error) { return 'error ' + error.message; } };
  // The old paths, which a compiler session demanding declarations takes
  // (`operationPaths`), of a fresh runtime: the oracle for the slots whose
  // operations have no path of their own in release since light-cljs-1066.
  const oracle = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  oracle.setDeclarationDemand(null);
  const kindsOf = c => [
    ['set', [c.hashSet(), c.hashSet(1, 2), c.set(c.range(40)), c.withMeta(c.hashSet(3), c.hashMap('m', 1)), c.PersistentHashSet(null, null, null),
      c.PersistentHashSet(null, c.arrayMap('a', null, 'b', null), null), c.PersistentHashSet(null, c.PersistentArrayMap(null, 5, ['a', null], null), null),
      c.PersistentHashSet(null, c.into(c.hashMap(), c.mapSeq(x => c.vector(x, null), c.range(20))), null)],
      [[count, []], [seq, []], [conj, [7]], [conj, [1]], [lookup[0], [1]], [lookup[1], ['a', 'nf']], [lookup[1], [5, 'nf']]]],
    ['queue', [c.PersistentQueue.EMPTY, c.into(c.PersistentQueue.EMPTY, c.vector(1, 2)), c.withMeta(c.conj(c.PersistentQueue.EMPTY, 1), c.hashMap('m', 1)),
      c.PersistentQueue(null, 3, c.list(1, 2), c.vector(3), null), c.PersistentQueue(null, 9, null, c.vector(1), null)],
      [[count, []], [seq, []], [conj, [7]]]],
    ['vector', [c.vector(), c.vector(1, 2), c.vec(c.range(40)), c.subvec(c.vector(1, 2, 3), 1), c.first(c.hashMap('k', 'v')), c.PersistentVector(null, 2, 5, null, [1, 2], null)],
      [[contains, [0]], [contains, [1]], [contains, [2]], [contains, [-1]], [contains, [0.5]], [contains, ['a']], [contains, [null]]]]
  ];
  const kinds = kindsOf(c), oracleKinds = kindsOf(oracle.core), o = oracle.core;
  const operations = new Map([[count, v => c.count(v)], [seq, v => c.seq(v)], [conj, (v, x) => c.conj(v, x)], [lookup[0], (v, k) => c.get(v, k)],
    [lookup[1], (v, k, nf) => c.get(v, k, nf)], [contains, (v, k) => c.contains(v, k)]]);
  const oracleOperations = new Map([[count, v => o.count(v)], [conj, (v, x) => o.conj(v, x)], [lookup[0], (v, k) => o.get(v, k)], [lookup[1], (v, k, nf) => o.get(v, k, nf)], [contains, (v, k) => o.contains(v, k)]]);
  const oracleOutcome = thunk => { try { return 'ok ' + o.prStr(thunk()); } catch (error) { return 'error ' + error.message; } };
  for (const [k, [kind, values, slots]] of kinds.entries()) {
    for (const [i, value] of values.entries()) {
      for (const [slot, args] of slots) {
        const method = value[slot];
        assert.equal(typeof method, 'function', `${kind}: ${slot}`);
        // `seq` has no path of its own for a set or a queue since
        // light-cljs-1054, and its slot no longer guards against a value made
        // by reflection (rescoped, docs/value-layout.md section 5): its seq
        // holds the items a reduction gives, in their order.
        if (slot === seq) {
          assert.equal(outcome(() => method.call(value, value)), outcome(() => c.seq(c.into(c.vector(), value))), `${kind}: ${slot} of ${c.prStr(value)}`);
          continue;
        }
        // The lookups' slots no longer guard against a value made by
        // reflection since light-cljs-1066, nor `-conj` since
        // light-cljs-1068 (rescoped, docs/value-layout.md section 5); each
        // answers as the old path of a fresh runtime that demands
        // declarations, `-conj` with the old path's metadata.
        const old = oracleKinds[k][1][i];
        assert.equal(outcome(() => method.call(value, value, ...args)), oracleOutcome(() => oracleOperations.get(slot)(old, ...args)), `${kind}: ${slot} of ${c.prStr(value)}`);
        if (slot === conj) assert.equal(outcome(() => c.meta(method.call(value, value, ...args))), oracleOutcome(() => o.meta(o.conj(old, ...args))), `${kind}: meta of conj`);
      }
    }
  }
  // Their answers by the operations' own paths, as before the slots.
  assert.deepEqual([c.count(c.PersistentHashSet(null, c.PersistentArrayMap(null, 5, ['a', null], null), null)), c.count(c.PersistentQueue(null, 9, null, c.vector(1), null)),
    c.prStr(c.seq(c.PersistentQueue(null, 3, c.list(1, 2), c.vector(3), null))), c.contains(c.vector(1, 2), 1), c.contains(c.vector(1, 2), 2)], [5, 9, '(1 2 3)', true, false]);
}
console.log('set, queue and vector contains slots answer as their operations');

// A vector's, a subvector's and an array or hash map's `-reduce` slots
// and a vector's, a subvector's and a map's `-kv-reduce`
// (light-cljs-1055) answer as `reduce` and `reduce-kv` did without them,
// for every value of the class: a public constructor's, one whose tail is
// the caller's array, one whose `-seq` is its own (as `specify!` gives it),
// and a reduction a `reduced` value stops. Since light-cljs-1072 the
// operations have no path of their own for them in release and the slots
// no longer guard against a value made by reflection (rescoped,
// docs/value-layout.md section 5): each slot answers as the old path of a
// fresh runtime that demands declarations.
{
  const reduce2 = 'cljs$core$IReduce$_reduce$arity$2$LKEY', reduce3 = 'cljs$core$IReduce$_reduce$arity$3$LKEY';
  const kv = 'cljs$core$IKVReduce$_kv_reduce$arity$3$LKEY', seq = 'cljs$core$ISeqable$_seq$arity$1$LKEY';
  const oracle = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  oracle.setDeclarationDemand(null);
  const outcome = (r, thunk) => { try { return 'ok ' + r.prStr(thunk()); } catch (error) { return 'error ' + error.message; } };
  const kit = c => {
    const pair = function (a, b) { return arguments.length === 0 ? 'none' : c.vector(a, b); };
    const upTo2 = (a, x) => c.count(a) >= 2 ? c.reduced(c.conj(a, 'stop')) : c.conj(a, x);
    const kvs = (a, k, x) => c.conj(c.conj(a, k), x), kvUpTo2 = (a, k, x) => c.count(a) >= 2 ? c.reduced(a) : kvs(a, k, x);
    const ownSeq = value => { value[seq] = () => c.list('own-seq'); return value; };
    const ownIterator = value => {
      value.cljs$core$IIterable$_iterator$arity$1$LKEY = () => { let done = false; return {hasNext: () => !done, next: () => { done = true; return c.vector('it', 1); }}; };
      return value;
    };
    const big = c.vec(c.range(70)), v40 = c.vec(c.range(40));
    const vectors = [c.vector(), c.vector(1, 2, 3), c.vec(c.range(40)), big, c.subvec(big, 3, 67), c.subvec(c.vector(1, 2, 3), 1), c.pop(c.subvec(big, 1, 40)),
      c.withMeta(c.vector(1), c.hashMap('m', 1)), c.PersistentVector(null, 2, 5, null, [1, 2, 3, 4], null), c.conj(c.PersistentVector(null, 2, 5, null, [1, 2, 3, 4], null), 9),
      c.Subvec(null, c.vector(1, 2, 3, 4), 1, 3, null), c.subvec(c.PersistentVector(null, 3, 5, null, [1, 2, 3], null), 1), ownSeq(c.vector(1, 2)), ownSeq(c.vec(c.range(40))),
      c.PersistentVector(null, 40, 5, v40.root, v40.tail, null)];
    const maps = [c.arrayMap(), c.arrayMap('a', 1, 'b', 2), c.zipmap(c.range(20), c.range(20)), c.assoc(c.zipmap(c.range(9), c.range(9)), null, 'n'),
      c.withMeta(c.arrayMap('a', 1), c.hashMap('m', 1)), c.PersistentArrayMap(null, 1, ['a', 1, 'b', 2], null), c.PersistentArrayMap(null, 2, ['a', 1, 'b', 2], null),
      c.PersistentHashMap(null, 2, c.arrayMap('a', 1, 'b', 2), false, null, null), c.PersistentHashMap(null, 3, c.arrayMap('a', 1, 'b', 2), true, 'n', null),
      ownSeq(c.arrayMap('a', 1)), ownSeq(c.zipmap(c.range(20), c.range(20))), c.clone(c.PersistentArrayMap(null, 2, ['a', 1, 'b', 2], null)),
      c.withMeta(c.PersistentArrayMap(null, 1, ['a', 1, 'b', 2], null), c.hashMap('m', 1)), ownIterator(c.PersistentArrayMap(null, 1, ['a', 1, 'b', 2], null))];
    const sorted = [c.sortedMap(), c.sortedMap(2, 'b', 1, 'a', 3, 'c')];
    const reductions = [[reduce2, [pair]], [reduce3, [pair, 'init']], [reduce3, [upTo2, c.vector()]]];
    const kvReductions = [[kv, [kvs, c.vector()]], [kv, [kvUpTo2, c.vector()]]];
    const operations = new Map([[reduce2, (v, rf) => c.reduce(rf, v)], [reduce3, (v, rf, init) => c.reduce(rf, init, v)], [kv, (v, rf, init) => c.reduceKv(rf, init, v)]]);
    return {pair, kvs, ownSeq, operations, groups: [[vectors, [...reductions, ...kvReductions]], [maps, [...reductions, ...kvReductions]], [sorted, kvReductions]]};
  };
  const mine = kit(c), old = kit(oracle.core), {pair, kvs, ownSeq} = mine;
  let checked = 0;
  for (const [g, [values, slots]] of mine.groups.entries()) {
    for (const [i, value] of values.entries()) {
      for (const [s, [slot, args]] of slots.entries()) {
        const method = value[slot];
        assert.equal(typeof method, 'function', `${slot} of ${c.prStr(value)}`);
        const [oldValues, oldSlots] = old.groups[g];
        const expected = outcome(oracle.core, () => old.operations.get(slot)(oldValues[i], ...oldSlots[s][1]));
        assert.equal(outcome(c, () => method.call(value, value, ...args)), expected, `${slot} of ${c.prStr(value)}`);
        assert.equal(outcome(c, () => mine.operations.get(slot)(value, ...args)), expected, `the operation of ${slot} of ${c.prStr(value)}`);
        checked++;
      }
    }
  }
  assert.equal(checked, 149);
  // A public constructor's map and its clone, which keeps its `slots`
  // (light-cljs-1053), read each pair of the caller's array as their
  // iterator reaches it, which the caller can change meanwhile.
  const shared = ['a', 1, 'b', 2], clone = c.clone(c.PersistentArrayMap(null, 2, shared, null));
  const own = ['a', 1, 'b', 2], ownMap = c.PersistentArrayMap(null, 2, own, null);
  assert.deepEqual([c.prStr(c.reduce((acc, e) => { shared[3] = 99; return c.conj(acc, e); }, c.vector(), clone)),
    c.prStr(c.reduce((acc, e) => { own[3] = 99; return c.conj(acc, e); }, c.vector(), ownMap))], ['[["a" 1] ["b" 99]]', '[["a" 1] ["b" 99]]']);
  // Their answers, as before the slots: a public constructor's vector walks
  // the whole tail it received with an initial value and its count without,
  // a public constructor's array map walks its count, and an own `-seq` is
  // walked; `reduce-kv` reads the items and pairs alone.
  assert.deepEqual([c.prStr(c.reduce(pair, 'i', c.PersistentVector(null, 2, 5, null, [1, 2, 3, 4], null))), c.prStr(c.reduce(pair, c.PersistentVector(null, 2, 5, null, [1, 2, 3, 4], null))),
    c.prStr(c.reduce(pair, 'i', c.PersistentArrayMap(null, 1, ['a', 1, 'b', 2], null))), c.prStr(c.reduce(pair, 'i', ownSeq(c.vec(c.range(40))))),
    c.prStr(c.reduceKv(kvs, c.vector(), ownSeq(c.vector(5, 6)))), c.prStr(c.reduceKv(kvs, c.vector(), c.PersistentArrayMap(null, 1, ['a', 1, 'b', 2], null)))],
  ['[[[["i" 1] 2] 3] 4]', '[1 2]', '["i" ["a" 1]]', '["i" "own-seq"]', '[0 5 1 6]', '["a" 1 "b" 2]']);
}
console.log('vector and map reduce and kv-reduce slots answer as their operations');

// The hash and array sets' and the indexed seqs' `-reduce` slots
// (light-cljs-1059) answer as `reduce` did without them, for every value
// of the class: a public constructor's (an indexed seq over the caller's
// array or a string), one whose `-seq` or `-iterator` is its own, an empty
// one, a set's or a queue's seq, and a reduction a `reduced` value stops.
// Since light-cljs-1072 they no longer guard against a value made by
// reflection (rescoped, docs/value-layout.md section 5), and each answers
// as the old path of a fresh runtime that demands declarations.
{
  const reduce2 = 'cljs$core$IReduce$_reduce$arity$2$LKEY', reduce3 = 'cljs$core$IReduce$_reduce$arity$3$LKEY', seq = 'cljs$core$ISeqable$_seq$arity$1$LKEY';
  const oracle = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  oracle.setDeclarationDemand(null);
  const outcome = (r, thunk) => { try { return 'ok ' + r.prStr(thunk()); } catch (error) { return 'error ' + error.message; } };
  const kit = (c, runtime) => {
    const pair = function (a, b) { return arguments.length === 0 ? 'none' : c.vector(a, b); };
    const upTo2 = (a, x) => c.count(a) >= 2 ? c.reduced(c.conj(a, 'stop')) : c.conj(a, x);
    const ownSeq = value => { value[seq] = () => c.list('own-seq'); return value; };
    const ownIterator = value => {
      value.cljs$core$IIterable$_iterator$arity$1$LKEY = () => { let done = false; return {hasNext: () => !done, next: () => { done = true; return 'it'; }}; };
      return value;
    };
    const queueSeq = () => c.seq(c.conj(runtime.queueFromArray([1]), 2));
    const sets = [c.hashSet(), c.hashSet(1, 2, 3), c.set(c.range(20)), c.disj(c.set(c.range(20)), 3), c.conj(c.set(c.range(9)), null),
      c.withMeta(c.hashSet(1), c.hashMap('m', 1)), c.PersistentHashSet(null, c.PersistentArrayMap(null, 2, ['a', null, 'b', null], null), null),
      ownSeq(c.hashSet(1, 2)), ownIterator(c.hashSet(1, 2))];
    const indexed = [c.seq(c.vector(1, 2, 3)), c.rest(c.vector(1, 2, 3)), c.IndexedSeq([1, 2, 3], 1, null), c.IndexedSeq([1, 2], 2, null), c.IndexedSeq('abc', 0, null),
      c.seq(c.hashSet(1, 2, 3)), queueSeq(), c.withMeta(c.seq(c.vector(1, 2)), c.hashMap('m', 1)),
      ownSeq(c.seq(c.vector(1, 2))), ownIterator(c.seq(c.vector(1, 2))), ownIterator(queueSeq())];
    const reductions = [[reduce2, [pair]], [reduce3, [pair, 'init']], [reduce3, [upTo2, c.vector()]]];
    const operations = new Map([[reduce2, (v, rf) => c.reduce(rf, v)], [reduce3, (v, rf, init) => c.reduce(rf, init, v)]]);
    return {pair, ownSeq, ownIterator, queueSeq, sets, indexed, values: [...sets, ...indexed], reductions, operations};
  };
  const mine = kit(c, runtime), old = kit(oracle.core, oracle), {pair, ownSeq, ownIterator, queueSeq, sets, indexed} = mine;
  let checked = 0;
  for (const [i, value] of mine.values.entries()) {
    for (const [s, [slot, args]] of mine.reductions.entries()) {
      const method = value[slot];
      assert.equal(typeof method, 'function', `${slot} of ${c.prStr(value)}`);
      const expected = outcome(oracle.core, () => old.operations.get(slot)(old.values[i], ...old.reductions[s][1]));
      assert.equal(outcome(c, () => method.call(value, value, ...args)), expected, `${slot} of ${c.prStr(value)}`);
      assert.equal(outcome(c, () => mine.operations.get(slot)(value, ...args)), expected, `the operation of ${slot} of ${c.prStr(value)}`);
      checked++;
    }
  }
  assert.equal(checked, 60);
  // Their answers, as before the slots: a set's members, an own `-seq` or
  // `-iterator` walked, a public constructor's set of its map's keys, an
  // indexed seq of a string's characters, and one over the caller's array,
  // read as the walk reaches each item.
  const shared = [1, 2, 3];
  assert.deepEqual([c.prStr(c.reduce(c.conj, c.vector(), c.hashSet(1, 2, 3))), c.prStr(c.reduce(pair, 'i', ownSeq(c.hashSet(1, 2)))),
    c.prStr(c.reduce(pair, 'i', ownIterator(c.hashSet(1, 2)))), c.prStr(c.reduce(c.conj, c.vector(), sets[6])), c.prStr(c.reduce(c.conj, c.vector(), indexed[4])),
    c.prStr(c.reduce((a, x) => { shared[2] = 9; return c.conj(a, x); }, c.vector(), c.IndexedSeq(shared, 0, null))), c.prStr(c.reduce(pair, 'i', ownIterator(queueSeq())))],
  ['[1 2 3]', '["i" "own-seq"]', '["i" "it"]', '["a" "b"]', '["a" "b" "c"]', '[1 2 9]', '["i" "it"]']);
}
console.log('set and indexed seq reduce slots answer as their operations');

// The transients' `-conj!`, `-assoc!` (but a set's) and `-persistent!` slots
// (light-cljs-1065) answer as `conj!`, `assoc!` and `persistent!` do without
// them, for every transient of the class: a vector's of a short vector and
// of ones whose tail fills, an array map's whose ninth key promotes it, a
// hash map's, an array and a hash set's, and one that is no longer
// editable, whose slots throw as the operations do; a value made by
// reflection gets `noBranch`. Each call takes a fresh transient, as the
// operations change it.
{
  const conjBang = 'cljs$core$ITransientCollection$_conj_BANG_$arity$2$LKEY', assocBang = 'cljs$core$ITransientAssociative$_assoc_BANG_$arity$3$LKEY';
  const persistentBang = 'cljs$core$ITransientCollection$_persistent_BANG_$arity$1$LKEY';
  const persisted = make => () => { const t = make(); c.persistentBang(t); return t; };
  const eight = () => c.arrayMap('a', 1, 'b', 2, 'c', 3, 'd', 4, 'e', 5, 'f', 6, 'g', 7, 'h', 8);
  const vectors = [() => c.transient(c.vector(1, 2)), () => c.transient(c.vec(c.range(32))), () => c.transient(c.vec(c.range(1056))), persisted(() => c.transient(c.vector(1)))];
  const maps = [() => c.transient(c.arrayMap('a', 1)), () => c.transient(eight()), () => c.transient(c.zipmap(c.range(20), c.range(20))),
    persisted(() => c.transient(c.arrayMap('a', 1))), persisted(() => c.transient(c.zipmap(c.range(20), c.range(20))))];
  const sets = [() => c.transient(c.hashSet(1)), () => c.transient(c.set(c.range(20))), persisted(() => c.transient(c.hashSet(1)))];
  const kinds = [
    [vectors, [[conjBang, ['x']], [assocBang, [0, 'y']], [assocBang, [2, 'z']], [assocBang, ['k', 1]], [assocBang, [99, 1]], [persistentBang, []]]],
    [maps, [[conjBang, [c.vector('k', 2)]], [conjBang, [c.first(c.hashMap('e', 3))]], [conjBang, [c.hashMap('m', 4, 'n', 5)]], [conjBang, [c.vector('k')]],
      [assocBang, ['k', 2]], [assocBang, ['a', 9]], [assocBang, [null, 'nil']], [persistentBang, []]]],
    [sets, [[conjBang, ['x']], [conjBang, [1]], [conjBang, [null]], [persistentBang, []]]]
  ];
  const operations = new Map([[conjBang, (t, x) => c.conjBang(t, x)], [assocBang, (t, k, v) => c.assocBang(t, k, v)], [persistentBang, t => c.persistentBang(t)]]);
  // What a call gave: `persistent!`'s collection; else whether it gave the
  // transient itself and what its result persists to; or the message of
  // what it threw.
  const outcome = (make, call, slot = conjBang) => {
    try {
      const t = make(), result = call(t);
      return slot === persistentBang ? 'ok ' + c.prStr(result) : 'ok ' + (result === t) + ' ' + c.prStr(c.persistentBang(result));
    } catch (error) { return 'error ' + error.message; }
  };
  let checked = 0;
  for (const [makers, slots] of kinds) {
    const proto = Object.getPrototypeOf(makers[0]());
    for (const slot of [conjBang, assocBang, persistentBang])
      assert.equal(Object.prototype.hasOwnProperty.call(proto, slot), slots.some(([s]) => s === slot), `${c.prStr(makers[0]())}: own ${slot}`);
    for (const make of makers) {
      for (const [slot, args] of slots) {
        const value = make(), method = value[slot];
        assert.equal(typeof method, 'function', `${slot} of ${c.prStr(value)}`);
        const own = Object.getPrototypeOf(value), forged = Object.create(own), noBranch = method.call(forged, forged, ...args);
        assert.ok(noBranch !== null && typeof noBranch === 'object' && Object.isFrozen(noBranch), `${slot} of a forged value`);
        // The operation's own path: the slot taken off the prototype.
        const expected = (() => {
          const kept = own[slot];
          delete own[slot];
          try { return outcome(make, t => operations.get(slot)(t, ...args), slot); } finally { own[slot] = kept; }
        })();
        assert.equal(outcome(make, t => t[slot].call(t, t, ...args), slot), expected, `${slot} ${c.prStr(args)} of ${c.prStr(make())}`);
        assert.equal(outcome(make, t => operations.get(slot)(t, ...args), slot), expected, `the operation of ${slot} ${c.prStr(args)}`);
        checked++;
      }
    }
  }
  assert.equal(checked, 76);
  // Their answers, as before the slots.
  assert.deepEqual([outcome(vectors[1], t => c.conjBang(t, 'x')), outcome(maps[1], t => c.assocBang(t, 'i', 9)), outcome(maps[0], t => c.conjBang(t, c.hashMap('m', 4))),
    outcome(sets[0], t => c.conjBang(t, 2)), outcome(vectors[3], t => c.conjBang(t, 1)), outcome(maps[4], t => c.persistentBang(t), persistentBang),
    outcome(vectors[0], t => c.assocBang(t, 'k', 1))],
  ['ok true [0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 "x"]',
    'ok false {"d" 4, "f" 6, "e" 5, "a" 1, "i" 9, "b" 2, "g" 7, "h" 8, "c" 3}', 'ok true {"a" 1, "m" 4}', 'ok true #{1 2}', 'error conj! after persistent!',
    'error persistent! called twice', 'error TransientVector\'s key for assoc! must be a number.']);
}
console.log('transient conj!, assoc! and persistent! slots answer as their operations');

// The editable collections' `-as-transient` and `-with-meta` slots
// (light-cljs-1067) answer as `transient` and `-with-meta` do without them,
// for every value of the class: a vector short, with a full tail and deeper,
// an array map of one and of eight keys, a hash map, an array and a hash
// set, each also with metadata: the transient, persisted at once, the value
// with its own metadata (itself), another and none, and `into` of the
// value, with and without a transducer, which keeps its metadata.
{
  const asTransient = 'cljs$core$IEditableCollection$_as_transient$arity$1$LKEY', withMeta = 'cljs$core$IWithMeta$_with_meta$arity$2$LKEY';
  const m = c.hashMap('m', 1), other = c.hashMap('n', 2);
  const values = [c.vector(1, 2), c.vec(c.range(32)), c.vec(c.range(1056)), c.withMeta(c.vector(1), m), c.arrayMap('a', 1),
    c.arrayMap('a', 1, 'b', 2, 'c', 3, 'd', 4, 'e', 5, 'f', 6, 'g', 7, 'h', 8), c.zipmap(c.range(20), c.range(20)), c.withMeta(c.hashMap('a', 1), m),
    c.hashSet(1), c.set(c.range(20)), c.withMeta(c.hashSet(1, 2), m)];
  const outcome = call => { try { const r = call(); return 'ok ' + c.prStr(r) + ' ' + c.prStr(c.meta(r)); } catch (error) { return 'error ' + error.message; } };
  // What a call gives with the class's slots taken off its prototype.
  const without = (value, slots, call) => {
    const own = Object.getPrototypeOf(value), kept = slots.map(slot => own[slot]);
    for (const slot of slots) { assert.equal(typeof own[slot], 'function'); delete own[slot]; }
    try { return call(); } finally { slots.forEach((slot, i) => { own[slot] = kept[i]; }); }
  };
  let checked = 0;
  for (const value of values) {
    const calls = [[[asTransient], () => c.persistentBang(c.transient(value))], [[asTransient], () => c.persistentBang(c.asTransientProtocol(value))],
      [[withMeta], () => c.withMetaProtocol(value, c.meta(value))], [[withMeta], () => c.withMetaProtocol(value, other)],
      [[withMeta], () => c.withMetaProtocol(value, null)], [[withMeta], () => c.withMeta(value, other)],
      [[asTransient, withMeta], () => c.into(value, c.vector())], [[asTransient, withMeta], () => c.into(value, c.map(c.identity), c.vector())]];
    for (const [slots, call] of calls) {
      assert.equal(outcome(call), without(value, slots, () => outcome(call)), `${c.prStr(value)}: ${call}`);
      checked++;
    }
    assert.equal(c.withMetaProtocol(value, c.meta(value)), value);
    assert.notEqual(c.withMetaProtocol(value, other), value);
  }
  assert.equal(checked, 88);
}
console.log('editable collection -as-transient and -with-meta slots answer as their operations');

// Keywords and symbols of two copies of one build (docs/value-layout.md,
// sections 1 and 3, light-cljs-1011): each copy interns its own, so they are
// never identical, but equality reads the keyed kind and `fqn` (`str`), never
// `instanceof`, so they are equal, hash alike, and find each other's entries
// in array maps and hash maps; a host object holding the same field names
// without the keyed kind is no keyword.
{
  const other = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  const a = runtime.core, b = other.core;
  const ka = a.keyword('n', 'k'), kb = b.keyword('n', 'k'), sa = a.symbol('n', 's'), sb = b.symbol('n', 's');
  assert.notEqual(ka, kb);
  assert.equal(a.equal(ka, kb), true);
  assert.equal(b.equal(kb, ka), true);
  assert.equal(a.equal(sa, sb), true);
  assert.equal(a.equal(ka, b.keyword('n', 'j')), false);
  assert.equal(a.equal(ka, sb), false);
  assert.equal(a.hash(ka), b.hash(kb));
  assert.equal(a.get(a.arrayMap(a.keyword('x'), 0, ka, 1), kb), 1);
  assert.equal(a.get(a.hashMap(ka, 2), kb), 2);
  assert.equal(a.isKeyword(kb), true);
  assert.equal(a.isSymbol(sb), true);
  assert.equal(a.name(kb), 'k');
  assert.equal(a.namespace(sb), 'n');
  const host = {ns: 'n', name: 'k', fqn: 'n/k', ns$LKEY: 'n', name$LKEY: 'k', fqn$LKEY: 'n/k', hash$LKEY: null};
  assert.equal(a.isKeyword(host), false);
  assert.equal(a.equal(ka, host), false);
  assert.equal(a.get(a.arrayMap(ka, 1), host, 'none'), 'none');
  // A symbol holds its metadata in its keyed `meta` field (light-cljs-1031),
  // so either copy reads what the other gave it, and gives it anew.
  const sm = b.withMeta(b.symbol(null, 's'), 17);
  assert.equal(b.meta(sm), 17);
  assert.equal(a.meta(sm), 17);
  assert.equal(sm._meta, 17);
  assert.equal(b.meta(a.withMeta(sm, 18)), 18);
  assert.equal(a.meta(sm), 17);
  assert.equal(b.meta(a.withMeta(sa, 19)), 19);
  assert.equal(a.meta(sb), null);
  assert.equal(a.meta(b.withMeta(sm, null)), null);
  assert.equal(a.meta(new b.Symbol(null, 't', 't', null, 20)), 20);
  // Upstream's public `_meta` field writes the keyed field too.
  const sw = b.symbol(null, 'w');
  for (const value of [23, null, undefined]) {
    sw._meta = value;
    assert.equal(sw._meta, value);
    assert.equal(a.meta(sw), value);
    assert.equal(b.meta(sw), value);
  }
  throwsError(() => { Object.create(Object.getPrototypeOf(sw))._meta = 1; });
}
console.log('keywords and symbols of two copies of one build compare by kind and fqn');

// A lazy seq's and a chunked cons's public fields keep an undefined value as
// given, as their payloads did (the Sol review of light-cljs-1029, finding
// 2): the class tests ask whether the field is present, not what it holds.
{
  const c = runtime.core;
  const xs = new c.LazySeq(null, undefined, c.list(1), null), ys = new c.LazySeq(null, () => c.list(2, 3), null, null);
  assert.equal(xs.fn, undefined);
  assert.equal(c.prStr(c.vec(xs)), '[1]');
  ys.fn = undefined;
  assert.equal(ys.fn, undefined);
  assert.equal(c.prStr(c.vec(ys)), '[]');
  assert.equal(c.isSeq(ys), true);
  const cc = new c.ChunkedCons(undefined, c.list(9), null, null);
  assert.equal(cc.chunk, undefined);
  assert.equal(c.isChunkedSeq(cc), true);
}
console.log('lazy seq and chunked cons fields keep undefined');

// The page-wide runtime key registry (docs/value-layout.md, section 1,
// light-cljs-1025): this file keeps the placeholder as its key and
// registers nothing; a copy whose placeholders the output writer replaced
// registers its key with its hash as it loads, a load that finds its key
// with another hash throws before any value exists, naming `:runtime-key`,
// and the same text loaded twice finds its own hash.
{
  const vm = require('node:vm');
  const source = fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8');
  const registry = Symbol.for('light-cljs.runtime-keys');
  assert.equal(Object.getOwnPropertySymbols(globalThis).includes(registry), false);
  // Placeholders end names, as src/runtime_key.rs substitutes them.
  const written = (key, hash) =>
    source.replace(/\$LKEY(?![\p{ID_Continue}$])/gu, '$' + key).replace(/"\$LHASH"/g, JSON.stringify(hash));
  const realm = vm.createContext({});
  const load = text => vm.runInContext(text, realm);
  const a = load(written('abcd1234', 'aaaaaaaaaaaaaaaa'));
  const keys = vm.runInContext('globalThis', realm)[registry];
  assert.ok(keys instanceof vm.runInContext('Map', realm));
  assert.deepEqual(Array.from(keys, ([key, hash]) => [key, hash]), [['$abcd1234', 'aaaaaaaaaaaaaaaa']]);
  assert.equal(a.core.count(a.vector(1, 2)), 2);
  const twice = load(written('abcd1234', 'aaaaaaaaaaaaaaaa'));
  assert.equal(twice.core.count(a.vector(1, 2, 3)), 3);
  assert.throws(() => load(written('abcd1234', 'bbbbbbbbbbbbbbbb')),
    error => error.message === 'Two light-cljs builds share the runtime key abcd1234: give one a different :runtime-key');
  const other = load(written('wxyz5678', 'bbbbbbbbbbbbbbbb'));
  assert.equal(keys.size, 2);
  // Different keys: neither runtime recognises the other's vector, nor its
  // keywords and symbols (light-cljs-1011), which are no keys of its maps.
  assert.equal(other.core.isVector(a.vector(1)), false);
  assert.equal(a.core.isVector(a.vector(1)), true);
  const [ka, ko, sa, so] = [a.core.keyword('n', 'k'), other.core.keyword('n', 'k'), a.core.symbol('n', 's'), other.core.symbol('n', 's')];
  for (const [mine, theirs, isKind] of [[a, ko, 'isKeyword'], [other, ka, 'isKeyword'], [a, so, 'isSymbol'], [other, sa, 'isSymbol']])
    assert.equal(mine.core[isKind](theirs), false, isKind);
  assert.equal(a.core.equal(ka, ko), false);
  assert.equal(other.core.equal(ko, ka), false);
  assert.equal(a.core.equal(sa, so), false);
  assert.equal(a.core.get(a.core.arrayMap(ka, 1), ko, 'none'), 'none');
  assert.equal(a.core.get(a.core.hashMap(ka, 1), ko, 'none'), 'none');
  assert.equal(other.core.get(other.core.arrayMap(ko, 1), ka, 'none'), 'none');
}
console.log('runtime_key_registry: keys register page-wide and collisions throw');

// Literal keywords are interned by keys that no two keywords share
// (light-cljs-1017): a name without a namespace that starts with a slash, as
// a macro can build one, never finds a namespaced keyword, in either order.
{
  for (const [first, second] of [[[null, "/1/ab"], ["a", "b"]], [["c", "d"], [null, "/1/cd"]], [[null, "/"], ["", "/"]], [[null, "//x"], [null, "/x"]]]) {
    const one = runtime.keyword(...first), two = runtime.keyword(...second);
    assert.notEqual(one, two, JSON.stringify([first, second]));
    for (const [[namespace, name], value] of [[first, one], [second, two]]) {
      assert.deepEqual(runtime.inspect(value), {kind: "keyword", namespace, name, spelling: namespace == null ? name : namespace + "/" + name});
      assert.equal(runtime.keyword(namespace, name), value);
    }
  }
}
console.log('keyword_intern_keys: unqualified and qualified literals never share a key');

// Map transients' own fields and the readers of the maps' fields
// (light-cljs-1036), at the public constructors' edges.
{
  // A public array of odd length ends in a key without a value; its
  // transient pads it, so `assoc!` keeps keys at even indexes.
  const t = c.assocBang(c.transient(new c.PersistentArrayMap(null, 1, ['a'], null)), 'b', 2);
  assert.equal(c.count(t), 2);
  const persisted = c.persistentBang(t);
  assert.equal(c.get(persisted, 'b'), 2);
  assert.equal(c.get(persisted, 'a', 'none'), undefined);
  // A public sorted set of an array map's keys.
  const sortedKeys = c.PersistentTreeSet(null, c.arrayMap(1, null), null);
  assert.equal(c.count(sortedKeys), 1);
  assert.equal(c.get(sortedKeys, 1), 1);
  // A map iterator reads a public constructor's array as it was when made.
  const backing = ['a', 1], values = new c.PersistentArrayMap(null, 1, backing, null).values();
  backing[1] = 99;
  assert.equal(values.next().value, 1);
  // An undefined public hash map count stays undefined.
  assert.equal(c.count(new c.PersistentHashMap(null, undefined, null, false, null, null)), undefined);
  // A hash map built of a public array map reads each key once.
  let reads = 0;
  const arr = [];
  Object.defineProperty(arr, 0, {enumerable: true, get: () => { reads++; return 'k'; }});
  arr[1] = 1;
  const root = new c.PersistentArrayMap(null, 1, arr, null);
  reads = 0;
  const built = new c.PersistentHashMap(null, 1, root, false, null, null);
  assert.equal(reads, 1);
  assert.equal(c.get(built, 'k'), 1);
}
console.log('map transients and public map constructors read their fields once');

// Built-in sorted sets store keys in B+ leaves. Check every page after
// splits, merges and redistributions. The model is independent of the maps.
{
  function verify(set, model) {
    const store = set.treeMap$LKEY, expected = [...model].sort(store.comp$LKEY);
    assert.equal(store.map$LKEY, null, 'normal operations never realize a red-black map');
    assert.equal(c.count(set), model.size);
    let depth;
    function walk(page, level) {
      assert.ok(page.k.length <= 32);
      if (level) assert.ok(page.k.length >= 16);
      if (!page.c) {
        depth ??= level;
        assert.equal(level, depth);
        return page.k;
      }
      assert.ok(page.c.length >= 2);
      assert.deepEqual(page.k, page.c.map(child => child.k.at(-1)));
      return page.c.flatMap(child => walk(child, level + 1));
    }
    assert.deepEqual(walk(store.bRoot$LKEY, 0), expected);
    assert.deepEqual(c.toArray(set), expected);
    assert.deepEqual(c.toArray(c.rseq(set)), expected.slice().reverse());
    assert.deepEqual([...set], expected);
    for (const bound of [-1, 0, 30.5, 123, 1024.5, 3000, 4096]) {
      for (const forward of [false, true]) {
        const keys = forward ? expected : expected.slice().reverse();
        const wanted = keys.filter(k => (forward ? 1 : -1) * store.comp$LKEY(k, bound) >= 0);
        assert.deepEqual(c.toArray(c.sortedSeqFromProtocol(set, bound, forward)), wanted);
      }
      assert.equal(c.get(set, bound, 'absent'), model.has(bound) ? bound : 'absent');
    }
    assert.equal(store.map$LKEY, null);
  }
  for (const cmp of [c.compare, (a, b) => b - a]) {
    let seed = 421;
    const next = n => { seed = (Math.imul(1664525, seed) + 1013904223) >>> 0; return Math.floor(seed * n / 2 ** 32); };
    const keys = Array.from({length: 4096}, (_, i) => i);
    for (let i = keys.length - 1; i > 0; i--) {
      const j = next(i + 1);
      [keys[i], keys[j]] = [keys[j], keys[i]];
    }
    for (const bulk of [false, true]) {
      let set = bulk ? c.sortedSetBy(cmp, ...keys, ...keys) : c.sortedSetBy(cmp);
      if (!bulk) for (const k of keys) set = c.conj(set, k);
      const saved = set, model = new Set(keys), cursor = c.seq(set);
      verify(set, model);
      const inserted = c.conj(set, 4097);
      const old = saved.treeMap$LKEY.bRoot$LKEY.c;
      assert.ok(inserted.treeMap$LKEY.bRoot$LKEY.c.some(child => old.includes(child)));
      for (let i = 0; i < 6000; i++) {
        const k = next(4096);
        if (next(2)) { set = c.conj(set, k); model.add(k); }
        else { set = c.disj(set, k); model.delete(k); }
        if (i % 1000 === 0) verify(set, model);
      }
      for (const k of keys) {
        set = c.disj(set, k);
        if (model.delete(k) && model.size % 500 === 0) verify(set, model);
      }
      assert.equal(c.count(set), 0);
      verify(saved, new Set(keys));
      assert.deepEqual(c.toArray(cursor), keys.slice().sort(cmp));
    }
  }
  // Array.sort normally moves undefined to the end without consulting cmp.
  const order = [undefined, null, false, 0, 'x'];
  const special = c.sortedSetBy((a, b) => order.indexOf(a) - order.indexOf(b), ...order.slice().reverse());
  assert.deepEqual(c.toArray(special), order);
  for (const key of order) {
    assert.equal(c.get(special, key, 'absent'), key);
    assert.equal(c.get(c.disj(special, key), key, 'absent'), 'absent');
  }
  const first = Array.from({length: 1100}, (_, id) => ({id}));
  const reps = c.sortedSetBy((a, b) => a.id - b.id, ...first, ...first.map(({id}) => ({id})));
  for (const key of first) {
    assert.equal(c.get(reps, {id: key.id}), key);
    assert.equal(c.conj(reps, {id: key.id}), reps);
  }
  // Branch maxima are actual representatives. A hit needs no second
  // comparison or descent, even when the query is a different object.
  const probes = [];
  const byId = c.sortedSetBy((a, b) => { probes.push(b); return a.id - b.id; }, ...first);
  const bounds = byId.treeMap$LKEY.bRoot$LKEY.k, pivot = bounds[bounds.length >>> 1];
  probes.length = 0;
  assert.equal(c.get(byId, {id: pivot.id}), pivot);
  assert.deepEqual(probes, [pivot]);
  assert.equal(c.get(c.disj(byId, {id: pivot.id}), pivot, 'missing'), 'missing');
  assert.equal(c.get(byId, pivot), pivot);
  assert.ok(Object.is(c.get(c.sortedSet(-0), 0), -0));
  assert.equal(c.get(c.sortedSet(0), NaN), 0);
  assert.equal(c.get(c.sortedSetBy((a, b) => Math.abs(a) - Math.abs(b), -5, 5), 5), -5);
  assert.throws(() => c.get(c.sortedSet(1), '1'), /Cannot compare/);
  // Exercise both sides of each separator, including a non-numeric
  // first leaf, a NaN query and numeric keys with a custom comparator.
  for (const n of [31, 32, 33, 34, 49, 50, 128, 1025]) {
    const xs = Array.from({length: n}, (_, i) => i ? i * 2 : -0);
    const ascending = xs.reduce((s, x) => c.conj(s, x), c.sortedSet());
    const mixed = c.sortedSet(null, ...xs);
    const byMagnitude = c.sortedSetBy((a, b) => Math.abs(a) - Math.abs(b), ...xs);
    for (const s of [ascending, mixed, byMagnitude]) {
      for (const x of xs) {
        assert.ok(Object.is(c.get(s, s === byMagnitude ? -x : x, 'missing'), x));
        assert.equal(c.get(s, x + 1, 'missing'), 'missing');
      }
      assert.equal(c.get(s, -0.5, 'missing'), 'missing');
    }
    assert.equal(c.get(mixed, null, 'missing'), null);
    const maxima = ascending.treeMap$LKEY.bRoot$LKEY.k;
    assert.equal(c.get(ascending, NaN), maxima[maxima.length >>> 1]);
    assert.throws(() => c.get(c.sortedSet(...xs.map(String)), 1), /Cannot compare/);
  }
  // Monotone insertions in either direction should leave completed
  // leaves with room to delete once without touching a sibling.
  for (const direction of [1, -1]) {
    let s = c.sortedSet();
    for (let i = 0; i < 100; i++) {
      s = c.conj(s, direction * i);
      if (i === 32) {
        const other = c.disj(s, direction * 32);
        assert.equal(other.treeMap$LKEY.bRoot$LKEY.c, null);
        assert.equal(c.count(other), 32);
        assert.equal(c.count(s), 33);
      }
    }
    const children = s.treeMap$LKEY.bRoot$LKEY.c;
    for (let i = 0; i < 100; i++) {
      const edited = c.disj(s, direction * i);
      const pages = edited.treeMap$LKEY.bRoot$LKEY.c;
      assert.equal(pages.length, children.length);
      assert.equal(pages.filter((page, j) => page !== children[j]).length, 1);
      assert.equal(c.get(s, direction * i), direction * i);
    }
  }
}
console.log('B+ sorted sets preserve snapshots, occupancy and bounded traversal');

// A sorted map is a red-black tree whose nodes are map entries
// (light-cljs-1035): random `assoc` and `dissoc` keep upstream's invariants
// (a black root, no red node under a red one, as many black nodes on every
// path) and give the entries, seqs, `rseq`, `subseq` and `reduce-kv` a
// sorted array of the same keys gives.
{
  const core = runtime.core;
  const check = (node, red) => {
    if (node === null) return 1;
    assert.equal(core.isMapEntry(node), true);
    if (red) assert.equal(node.red$LKEY, false, 'no red node under a red one');
    const left = check(node.left$LKEY, node.red$LKEY), right = check(node.right$LKEY, node.red$LKEY);
    assert.equal(left, right, 'black height');
    return left + (node.red$LKEY ? 0 : 1);
  };
  let seed = 7;
  const random = n => { seed = (seed * 1103515245 + 12345) % 2147483648; return seed % n; };
  let map = core.sortedMap(), model = new Map();
  for (let step = 0; step < 4000; step++) {
    const key = random(300);
    if (random(3) === 0) { map = core.dissoc(map, key); model.delete(key); }
    else { map = core.assoc(map, key, step); model.set(key, step); }
    if (step % 97 === 0 || step > 3990) {
      const tree = map.tree$LKEY;
      if (tree !== null) assert.equal(tree.red$LKEY, false, 'black root');
      check(tree, false);
      const keys = [...model.keys()].sort((a, b) => a - b);
      assert.equal(core.count(map), keys.length);
      assert.deepEqual(core.toArray(core.keys(map) ?? core.list()), keys);
      assert.deepEqual(core.toArray(core.vals(map) ?? core.list()), keys.map(k => model.get(k)));
      assert.deepEqual(core.toArray(core.mapSeq(core.keyProtocol, core.rseq(map) ?? core.list())), [...keys].reverse());
      assert.deepEqual(core.toArray(core.mapSeq(core.keyProtocol, core.subseq(map, core.greaterEqual, 150) ?? core.list())), keys.filter(k => k >= 150));
      assert.deepEqual(core.toArray(core.mapSeq(core.keyProtocol, core.rsubseq(map, core.less, 150) ?? core.list())), keys.filter(k => k < 150).reverse());
      assert.deepEqual(core.reduceKv((xs, k, v) => (xs.push(k, v), xs), [], map), keys.flatMap(k => [k, model.get(k)]));
      for (const k of [0, 77, 150, 299, 300]) assert.equal(core.get(map, k, 'none'), model.has(k) ? model.get(k) : 'none');
    }
  }
  // An equal value keeps the map, a key not there too; `find` gives the node.
  const small = core.sortedMap(2, 'b', 1, 'a', 3, 'c');
  assert.equal(core.assoc(small, 2, 'b'), small);
  assert.equal(core.dissoc(small, 9), small);
  assert.equal(core.find(small, 2), core.first(core.rest(core.seq(small))));
  assert.equal(core.keyProtocol(core.find(small, 2)), 2);
  assert.equal(core.count(core.dissoc(core.dissoc(core.dissoc(small, 1), 2), 3)), 0);
}
console.log('sorted maps are red-black trees of map entries');

// A public constructor's tree of other objects is read by upstream's names,
// and rebuilt of nodes, balanced, before an update, which keeps the count it
// was given (the Sol review of light-cljs-1035); a write of a map entry's
// public field gives it an own field and changes neither entry nor tree.
{
  const core = runtime.core;
  const leaf = (key, val) => ({key, val, left: null, right: null});
  const tree = {key: 4, val: 'd', left: {key: 2, val: 'b', left: leaf(1, 'a'), right: leaf(3, 'c')}, right: {key: 6, val: 'f', left: leaf(5, 'e'), right: null}};
  const m = new core.PersistentTreeMap(core.compare, tree, 9, core.hashMap('m', 1), null);
  assert.equal(m.tree, tree);
  assert.equal(core.count(m), 9);
  assert.equal(core.get(m, 3), 'c');
  const black = node => {
    if (node === null) return 1;
    if (node.red$LKEY) for (const child of [node.left$LKEY, node.right$LKEY]) assert.equal(child === null || !child.red$LKEY, true);
    const left = black(node.left$LKEY), right = black(node.right$LKEY);
    assert.equal(left, right);
    return left + (node.red$LKEY ? 0 : 1);
  };
  const added = core.assoc(m, 7, 'g'), removed = core.dissoc(m, 2), replaced = core.assoc(m, 5, 'E');
  for (const [map, count, keys] of [[added, 10, [1, 2, 3, 4, 5, 6, 7]], [removed, 8, [1, 3, 4, 5, 6]], [replaced, 9, [1, 2, 3, 4, 5, 6]]]) {
    assert.equal(core.count(map), count);
    assert.deepEqual(core.toArray(core.keys(map)), keys);
    assert.equal(map.tree$LKEY.red$LKEY, false);
    black(map.tree$LKEY);
    assert.equal(core.equal(core.meta(map), core.hashMap('m', 1)), true);
  }
  assert.equal(core.get(replaced, 5), 'E');
  assert.equal(core.get(m, 5), 'e');
  assert.equal(m.tree, tree);
  assert.equal(core.assoc(m, 3, 'c') === m || core.count(core.assoc(m, 3, 'c')) === 9, true);
  const entry = core.first(core.sortedMap(1, 'a', 2, 'b'));
  for (const name of ['key', 'val', 'left', 'right']) {
    entry[name] = 'shadow';
    assert.equal(entry[name], 'shadow');
    assert.equal(Object.hasOwn(entry, name), true);
  }
  assert.equal(core.keyProtocol(entry), 1);
  assert.equal(core.valProtocol(entry), 'a');
}
console.log('public sorted map trees update as nodes and entry fields take shadow writes');

// Persistent updates keep ordinary leaves for fast repeated slices. A seq
// can retain the original leaf across both persistent and transient edits.
{
  const base = c.conj(c.vector(...Array.from({length: 32}, (_, i) => i)), 32);
  const saved = c.seq(base);
  const changed = c.assoc(base, 0, 100);
  assert.equal(Object.isFrozen(base.root$LKEY[0]), false);
  assert.equal(Object.isFrozen(changed.root$LKEY[0]), false);
  const edited = c.persistentBang(c.assocBang(c.transient(changed), 0, 200));
  c.seq(changed).node[0] = -1;
  assert.equal(c.first(saved), 0);
  assert.equal(c.nth(base, 0), 0);
  assert.equal(c.nth(changed, 0), 100);
  assert.equal(c.nth(edited, 0), 200);
}

// Sol findings #2, #4, #6, #7 (light-cljs-1108): transient vector edit tokens
// stay non-enumerable on public chunk nodes and tails, constructor tails keep
// slice semantics on persistent!, owned leaves move between tail and trie
// without copying, and tail-only updates defer edit-token allocation.
{
  const c = runtime.core;
  // #2: transient_edit_tokens_are_hidden_from_chunk_node_enumeration
  {
    const base = c.persistentBang(Array.from({length: 33}, (_, i) => i).reduce((t, i) => c.conjBang(t, i), c.transient(c.vector())));
    const edited = c.persistentBang(c.assocBang(c.transient(base), 0, 999));
    const chunkNode = c.seq(edited).node;
    assert.deepEqual(Object.keys(chunkNode), Array.from({length: 32}, (_, i) => String(i)));
    const popped = c.persistentBang(c.popBang(c.assocBang(Array.from({length: 33}, (_, i) => i).reduce((t, i) => c.conjBang(t, i), c.transient(c.vector())), 0, 888)));
    assert.deepEqual(Object.keys(popped.tail), Array.from({length: 32}, (_, i) => String(i)));
  }
  // #4: transient_persistence_preserves_constructor_tail_length
  {
    const shortTail = new c.PersistentVector(null, 2, 5, null, [10], null);
    const roundTripped = c.persistentBang(c.transient(shortTail));
    assert.equal(roundTripped.tail.length, 1);
    assert.equal(c.prStr(roundTripped), '[10]');
    const negCnt = new c.PersistentVector(null, -1, 5, null, [10, 20], null);
    const negRoundTripped = c.persistentBang(c.transient(negCnt));
    assert.deepEqual(negRoundTripped.tail$LKEY, [10]);
    assert.deepEqual(negRoundTripped.tail, []);
  }
  // #6: transient_vector_reuses_owned_leaf_across_assoc_and_pop
  {
    const tv = c.transient(c.vector());
    for (let i = 0; i < 33; i++) c.conjBang(tv, i);
    c.assocBang(tv, 0, 'edited');
    const ownedLeaf = tv.root$LKEY[0];
    c.assocBang(tv, 1, 'edited2');
    assert.equal(tv.root$LKEY[0], ownedLeaf);
    assert.equal(ownedLeaf[1], 'edited2');
    c.popBang(tv);
    assert.equal(tv.tail$LKEY, ownedLeaf);
    const persisted = c.persistentBang(tv);
    assert.equal(persisted.tail$LKEY, ownedLeaf);
    assert.equal(c.nth(persisted, 0), 'edited');
    assert.equal(c.nth(persisted, 1), 'edited2');
    // A second transient over a persisted vector must NOT reuse the shared leaf on pop!
    const v33 = c.conj(persisted, 32);
    const sharedLeaf = v33.root$LKEY[0];
    const tv2 = c.transient(v33);
    c.popBang(tv2);
    assert.notEqual(tv2.tail$LKEY, sharedLeaf);
    c.assocBang(tv2, 0, 'other');
    assert.equal(c.nth(v33, 0), 'edited');
  }
  // #7: transient_vector_defers_edit_token_until_trie_write
  {
    const tv = c.transient(c.vector(1, 2, 3));
    assert.equal(tv.edit$LKEY, null);
    c.conjBang(tv, 4);
    assert.equal(tv.edit$LKEY, null);
    c.assocBang(tv, 1, 20);
    assert.equal(tv.edit$LKEY, null);
    c.popBang(tv);
    assert.equal(tv.edit$LKEY, null);
    for (let i = 3; i < 32; i++) c.conjBang(tv, i);
    assert.equal(tv.edit$LKEY, null);
    c.conjBang(tv, 32);
    const token = tv.edit$LKEY;
    assert.notEqual(token, null);
    c.assocBang(tv, 0, 99);
    assert.equal(tv.edit$LKEY, token);
    c.popBang(tv);
    assert.equal(tv.edit$LKEY, token);
    c.persistentBang(tv);
    assert.equal(tv.edit$LKEY, null);
  }
}
console.log('transient vector edit tokens stay hidden, preserve constructor tails, reuse owned leaves, and allocate lazily');
{
  // Sol #3 (light-cljs-1115): single-arity core protocol extensions must keep
  // a null JS `this` receiver even when core consumers call the table entry
  // with the protocol value as `this`.
  const rtCore = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  rtCore.extendType('number', [
    ['ICounted', 0, true],
    ['ICounted/-count', 1, function () { 'use strict'; return this === null ? 1 : 2; }],
  ]);
  assert.equal(rtCore.core.countProtocol(7), 1);
  assert.equal(rtCore.core.count(7), 1);
  console.log('single-arity core protocol extension keeps null receiver');
}
{
  // Sol #1 & #2 (run 2, light-cljs-1115): user protocol host table entries keep
  // a null receiver even on direct member calls `dispatcher.number(7)`, and
  // multi-arity host wrappers preserve `.apply` overrides and throwing `.call`.
  const rtUser = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  const P = rtUser.protocol('demo/NullRecv');
  const f = rtUser.protocolMethod('demo/NullRecv/f', 'demo/f', [1], false, null, null,
    (miss, s1) => function (r0) { return r0 != null && r0[s1] != null ? r0[s1](r0) : miss(r0); });
  rtUser.extendType('number', [
    ['demo/NullRecv', 0, true],
    ['demo/NullRecv/f', 1, function () { 'use strict'; return this === null; }],
  ]);
  assert.equal(f(7), true);
  assert.equal(f.number(7), true);
  const g = rtUser.protocolMethod('demo/NullRecv/g', 'demo/g', [1, 2], false, null, null,
    (miss, s1, s2) => function (r0, a1) {
      if (arguments.length === 1 && r0 != null && r0[s1] != null) return r0[s1](r0);
      if (arguments.length === 2 && r0 != null && r0[s2] != null) return r0[s2](r0, a1);
      return miss.apply(null, arguments);
    });
  const customApply1 = Object.assign(function () { return 1; }, { apply() { return 2; } });
  const throwingCall2 = function (_x, y) { return y + 10; };
  Object.defineProperty(throwingCall2, 'call', { get() { throw new Error('unexpected .call read'); } });
  rtUser.extendType('number', [
    ['demo/NullRecv/g', 1, customApply1],
    ['demo/NullRecv/g', 2, throwingCall2],
  ]);
  assert.equal(g(7), 2);
  assert.equal(g.number(7), 2);
  assert.equal(g(7, 5), 15);
  assert.equal(g.number(7, 5), 15);
  console.log('user_protocol_host_table_entry_keeps_null_receiver');
}
{
  // Sol #3 (run 2, light-cljs-1115): a saved protocol method stays current
  // across declarationTransaction undo, non-transactional redeclaration, and
  // patch replay.
  const rtReplay = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  const makeFast = (miss, s1) => function (r0) { return r0 != null && r0[s1] != null ? r0[s1](r0) : miss(r0); };
  const install = rtReplay.declarationTransaction(() => {
    rtReplay.protocol('demo/Replay');
    rtReplay.protocolMethod('demo/Replay/r', 'demo/r', [1], false, null, null, makeFast);
    rtReplay.extendType('_', [['demo/Replay/r', 1, () => 'tx-default']]);
  }, true);
  rtReplay.applyDeclarationPatches(install.patches, false);
  const saved = rtReplay.protocolMethod('demo/Replay/r', 'demo/r', [1], false, null, null, makeFast);
  rtReplay.extendType('_', [['demo/Replay/r', 1, () => 'plain-default']]);
  assert.equal(saved({}), 'plain-default');
  rtReplay.applyDeclarationPatches(install.patches, true);
  assert.equal(saved({}), 'tx-default');
  console.log('saved_protocol_method_follows_declaration_replay');
}
{
  // cljs.core/*out* root cell starts nil, is writable, and does not affect *print-fn*.
  assert.equal(c.out, null);
  assert.equal(Object.hasOwn(c, 'out'), true);
  const printed = [];
  const savedPrint = c.printFn;
  const savedOut = c.out;
  const buf = {text: '', append(s) { this.text += s; return this; }};
  const writer = c.StringBufferWriter(buf);
  try {
    c.printFn = s => printed.push(s);
    c.out = writer;
    assert.equal(c.out, writer);
    c.write(c.out, 'x');
    assert.equal(buf.text, 'x');
    c.printCore('y');
    assert.deepEqual(printed, ['y']);
    assert.equal(buf.text, 'x');
  } finally {
    c.out = savedOut;
    c.printFn = savedPrint;
  }
  assert.equal(c.out, null);
  console.log('core_out_cell_root_and_independence');
}

{
  // seqToMap (direct implementation) builds array maps for small results,
  // promotes past 8 keys (including 8+1, 7+3, 10+1, and 2+20 array-node
  // expansion), preserves duplicate-key last-wins and nil trailing, and throws
  // the exact upstream bad-entry errors.
  const k = s => runtime.keyword(null, s);
  const empty = c.seqToMap(null);
  assert.equal(c.count(empty), 0);
  assert.equal(c.seqToMap(runtime.listFromArray([null])), null);
  assert.equal(c.get(c.seqToMap(runtime.listFromArray([k('a'), 1, null])), k('a')), 1);
  assert.equal(c.count(c.seqToMap(runtime.listFromArray([k('a'), 1, null]))), 1);

  // Duplicate keys (last-wins) and key order in array-map stay below threshold.
  const trailing = runtime.arrayMapFromArray([k('b'), 2, k('a'), 9]);
  const merged = c.seqToMap(runtime.listFromArray([k('a'), 1, trailing]));
  assert.equal(c.count(merged), 2);
  assert.equal(c.get(merged, k('a')), 9);
  assert.equal(c.get(merged, k('b')), 2);
  assert.equal(c.prStr(c.keys(merged)), '(:a :b)');

  // Promotion at 8+1.
  const pairs8 = [];
  for (let i = 1; i <= 8; i++) pairs8.push(k('k' + i), i);
  pairs8.push(runtime.arrayMapFromArray([k('k9'), 9]));
  const p81 = c.seqToMap(runtime.listFromArray(pairs8));
  assert.equal(c.count(p81), 9);
  assert.equal(c.get(p81, k('k1')), 1);
  assert.equal(c.get(p81, k('k8')), 8);
  assert.equal(c.get(p81, k('k9')), 9);

  // Promotion at 7+3 with duplicate overwrite on existing key.
  const pairs7 = [];
  for (let i = 1; i <= 7; i++) pairs7.push(k('k' + i), i);
  pairs7.push(runtime.arrayMapFromArray([k('k8'), 8, k('k9'), 9, k('k10'), 10, k('k1'), 99]));
  const p73 = c.seqToMap(runtime.listFromArray(pairs7));
  assert.equal(c.count(p73), 10);
  assert.equal(c.get(p73, k('k1')), 99);
  assert.equal(c.get(p73, k('k8')), 8);
  assert.equal(c.get(p73, k('k10')), 10);

  // Promotion from >8 initial pairs (10+1) and >16 root-slot array-node expansion (2+20).
  const pairs10 = [];
  for (let i = 1; i <= 10; i++) pairs10.push(k('k' + i), i);
  pairs10.push(runtime.arrayMapFromArray([k('k11'), 11]));
  const p101 = c.seqToMap(runtime.listFromArray(pairs10));
  assert.equal(c.count(p101), 11);
  assert.equal(c.get(p101, k('k10')), 10);
  assert.equal(c.get(p101, k('k11')), 11);

  const big = [];
  for (let i = 3; i <= 24; i++) big.push(k('k' + i), i);
  const pBig = c.seqToMap(runtime.listFromArray([k('k1'), 1, k('k2'), 2, c.hashMap(...big)]));
  assert.equal(c.count(pBig), 24);
  assert.equal(c.get(pBig, k('k1')), 1);
  assert.equal(c.get(pBig, k('k24')), 24);

  // Non-map trailing and bad-entry errors match `into` verbatim.
  const errOf = fn => { try { fn(); return null; } catch (e) { return e.message; } };
  assert.equal(
    errOf(() => c.seqToMap(runtime.listFromArray([k('a'), 1, 42]))),
    errOf(() => c.into(runtime.arrayMapFromArray([k('a'), 1]), 42)),
  );
  assert.equal(
    errOf(() => c.seqToMap(runtime.listFromArray([k('a'), 1, c.vector(42)]))),
    errOf(() => c.into(runtime.arrayMapFromArray([k('a'), 1]), c.vector(42))),
  );
  assert.equal(
    errOf(() => c.seqToMap(runtime.listFromArray([k('a'), 1, c.vector('ab')]))),
    errOf(() => c.into(runtime.arrayMapFromArray([k('a'), 1]), c.vector('ab'))),
  );

  // Downstream operations on seqToMap-built array and hash maps (sizes 1, 2, 8, 9, 10, 24).
  for (const [m, expectedCount, probeKey] of [
    [c.seqToMap(runtime.listFromArray([k('a'), 1, runtime.arrayMapFromArray([])])), 1, k('a')],
    [merged, 2, k('a')],
    [p81, 9, k('k1')],
    [p73, 10, k('k1')],
    [p101, 11, k('k1')],
    [pBig, 24, k('k1')],
  ]) {
    assert.equal(c.count(m), expectedCount);
    assert.equal(c.count(c.seq(m)), expectedCount);
    assert.equal(c.count(c.assoc(m, k('fresh'), 123)), expectedCount + 1);
    assert.equal(c.get(c.assoc(m, k('fresh'), 123), k('fresh')), 123);
    assert.equal(c.count(c.dissoc(m, probeKey)), expectedCount - 1);
    assert.equal(c.get(c.dissoc(m, probeKey), probeKey, 'gone'), 'gone');
    const sum = c.reduceKv((acc, _k, val) => acc + val, 0, m);
    assert.ok(typeof sum === 'number' && sum > 0);
  }
  console.log('seqToMap_semantics');
}

{
  // ArrayChunk respects both off and end across reduce (2/3-arity, reduced early
  // exit, empty chunks), count, nth (in/out of range), drop-first, chunk-cons,
  // chunk-buffer with fewer than capacity items, vec, into, and mapv.
  const add = Object.assign((a, b) => (arguments.length === 0 ? 0 : a + b), {
    cljs$core$IFn$_invoke$arity$0: () => 0,
    cljs$core$IFn$_invoke$arity$2: (a, b) => a + b,
  });
  const a = [1, 2, 3, 4, 5];
  const full = c.arrayChunk(a);
  const tail = c.arrayChunk(a, 1);
  const mid = c.arrayChunk(a, 1, 3);
  const single = c.arrayChunk([1, 9, 3], 1, 2);
  const emptyZero = c.arrayChunk([]);
  const emptyMid = c.arrayChunk(a, 2, 2);
  const emptyStart = c.arrayChunk(a, 0, 0);
  const emptyNeg = c.arrayChunk(a, 3, 1);

  assert.equal(c.reduce(add, full), 15);
  assert.equal(c.reduce(add, 10, full), 25);
  assert.equal(c.reduce(add, tail), 14);
  assert.equal(c.reduce(add, 10, tail), 24);
  assert.equal(c.reduce(add, mid), 5);
  assert.equal(c.reduce(add, 10, mid), 15);
  assert.equal(c.reduce(add, single), 9);
  assert.equal(c.reduce(add, 10, single), 19);
  assert.equal(c.reduce(add, emptyZero), 0);
  assert.equal(c.reduce(add, 10, emptyZero), 10);
  assert.equal(c.reduce(add, emptyMid), 0);
  assert.equal(c.reduce(add, 10, emptyMid), 10);
  assert.equal(c.reduce(add, emptyStart), 0);
  assert.equal(c.reduce(add, 10, emptyStart), 10);
  assert.equal(c.reduce(add, emptyNeg), 0);
  assert.equal(c.reduce(add, 10, emptyNeg), 10);

  // Single-element chunk must not invoke rf in 2-arity reduce.
  let calls = 0;
  const counting = (acc, x) => { calls++; return acc + x; };
  assert.equal(c.reduce(counting, single), 9);
  assert.equal(calls, 0);

  // Reduced early exit stops before end without touching later elements.
  const seen = [];
  const stopAt3 = (acc, x) => { seen.push(x); return x === 3 ? c.reduced(acc) : acc + x; };
  assert.equal(c.reduce(stopAt3, 0, c.arrayChunk([1, 2, 3, 4, 5], 1, 4)), 2);
  assert.deepEqual(seen, [2, 3]);
  seen.length = 0;
  assert.equal(c.reduce(stopAt3, c.arrayChunk([1, 2, 3, 4, 5], 1, 4)), 2);
  assert.deepEqual(seen, [3]);

  // Partial chunk-buffer produces a 2-item chunk, not 32 nil-padded items.
  const buf = c.chunkBuffer(32);
  c.chunkAppend(buf, 1);
  c.chunkAppend(buf, 2);
  const partial = c.chunk(buf);
  assert.equal(c.count(partial), 2);
  assert.equal(c.prStr(c.vec(partial)), '[1 2]');
  assert.equal(c.prStr(c.into(c.vector(), partial)), '[1 2]');
  assert.equal(c.prStr(c.mapv(x => x * 10, partial)), '[10 20]');
  assert.equal(c.reduce(add, partial), 3);
  assert.equal(c.reduce(add, 10, partial), 13);

  // Empty chunk-buffer reduces cleanly.
  const emptyBuf = c.chunk(c.chunkBuffer(32));
  assert.equal(c.count(emptyBuf), 0);
  assert.equal(c.prStr(c.vec(emptyBuf)), '[]');
  assert.equal(c.reduce(add, emptyBuf), 0);
  assert.equal(c.reduce(add, 10, emptyBuf), 10);

  // vec/into/mapv of sliced ArrayChunk respect off and end.
  assert.equal(c.prStr(c.vec(mid)), '[2 3]');
  assert.equal(c.prStr(c.into(c.vector(), mid)), '[2 3]');
  assert.equal(c.prStr(c.mapv(x => x + 10, mid)), '[12 13]');
  assert.equal(c.prStr(c.vec(emptyMid)), '[]');

  // nth in/out of range and drop-first respect off and end.
  assert.equal(c.nth(mid, 0), 2);
  assert.equal(c.nth(mid, 1), 3);
  assert.equal(c.nth(mid, 2, 'missing'), 'missing');
  assert.equal(c.nth(mid, -1, 'missing'), 'missing');
  assert.equal(c.nth(emptyMid, 0, 'missing'), 'missing');
  const dropped = c.dropFirstProtocol(mid);
  assert.equal(c.count(dropped), 1);
  assert.equal(c.prStr(c.vec(dropped)), '[3]');
  const dropped2 = c.dropFirstProtocol(dropped);
  assert.equal(c.count(dropped2), 0);
  assert.equal(c.prStr(c.vec(dropped2)), '[]');
  console.log('arrayChunk_bounds');
}

{
  // recordMethods.dissoc / recordDissoc.direct decouples declared-field
  // record->map conversion from `into` while matching
  // `dissoc(withMeta(into({}, r), meta(r)), k)` across 0/1/8/9/20 fields,
  // duplicate declared keys in extmap, nil values/keys, hash collisions,
  // metadata, map kind threshold, and key order.
  const k = s => runtime.keyword(null, s);
  const makeRec = (name, fields) => runtime.makeType(fields, [], true, null, name, null,
    function (...args) {
      for (let i = 0; i < fields.length; i++) this[fields[i]] = args[i];
      this.__meta = args[fields.length] ?? null;
      this.__extmap = args[fields.length + 1] ?? null;
      this.__hash = args[fields.length + 2] ?? null;
    });
  const R0 = makeRec('rec.t/R0', []);
  const R1 = makeRec('rec.t/R1', ['a']);
  const R8 = makeRec('rec.t/R8', ['f0', 'f1', 'f2', 'f3', 'f4', 'f5', 'f6', 'f7']);
  const R9 = makeRec('rec.t/R9', ['f0', 'f1', 'f2', 'f3', 'f4', 'f5', 'f6', 'f7', 'f8']);
  const f20 = Array.from({length: 20}, (_, i) => 'f' + i);
  const R20 = makeRec('rec.t/R20', f20);

  const checkParity = (rec, key, expectRecord, expectKind) => {
    const actual = c.dissoc(rec, key);
    assert.equal(c.isRecord(actual), expectRecord);
    assert.equal(c.isMap(actual), true);
    assert.equal(c.equal(c.meta(actual), c.meta(rec)), true);
    if (!expectRecord) {
      const ref = c.dissoc(c.withMeta(c.into(c.arrayMap(), rec), c.meta(rec)), key);
      assert.equal(actual.cljs$lang$kind$$LKEY, expectKind);
      assert.equal(actual.cljs$lang$kind$$LKEY, ref.cljs$lang$kind$$LKEY);
      assert.equal(c.equal(actual, ref), true);
      assert.equal(c.prStr(c.seq(actual)), c.prStr(c.seq(ref)));
    }
    return actual;
  };

  // 0-field record: any dissoc keeps record.
  const r0 = new R0(null, null, null);
  checkParity(r0, k('x'), true);
  const r0e = c.assoc(r0, k('x'), 1);
  assert.equal(checkParity(r0e, k('x'), true).__extmap, null);

  // 1-field record with nil value, extmap, and metadata.
  const m1 = c.arrayMap(k('tag'), 1);
  const r1 = new R1(null, m1, c.arrayMap(k('e'), 2), null);
  const d1 = checkParity(r1, k('a'), false, 28);
  assert.equal(c.count(d1), 1);
  assert.equal(c.get(d1, k('e')), 2);
  assert.equal(c.prStr(c.meta(d1)), '{:tag 1}');
  checkParity(r1, k('e'), true);
  checkParity(r1, k('missing'), true);

  // 8-field record: stays array-map without extmap or with duplicate declared key in extmap, promotes to hash-map with +1 distinct extmap key.
  const r8 = new R8(0, 1, 2, 3, 4, 5, 6, 7, m1, null, null);
  const d8 = checkParity(r8, k('f0'), false, 28);
  assert.equal(c.prStr(c.keys(d8)), '(:f1 :f2 :f3 :f4 :f5 :f6 :f7)');
  const r8dup = new R8(0, 1, 2, 3, 4, 5, 6, 7, m1, c.arrayMap(k('f0'), 99), null);
  const d8dup = checkParity(r8dup, k('f1'), false, 28);
  assert.equal(c.get(d8dup, k('f0')), 99);
  const r8e1 = c.assoc(r8, k('e0'), 100);
  const d8e1 = checkParity(r8e1, k('f0'), false, 29);
  assert.equal(c.count(d8e1), 8);

  // 9-field record: promotes to hash-map (kind 29), preserving seq order.
  const r9 = new R9(0, 1, 2, 3, 4, 5, 6, 7, 8, m1, null, null);
  const d9 = checkParity(r9, k('f4'), false, 29);
  assert.equal(c.count(d9), 8);
  assert.equal(c.contains(d9, k('f4')), false);

  // 20-field record + 10 extmap keys + nil key + hash collision ("Aa"/"BB").
  let r20 = new R20(...Array.from({length: 20}, (_, i) => i), m1, null, null);
  for (let i = 0; i < 10; i++) r20 = c.assoc(r20, k('e' + i), 100 + i);
  r20 = c.assoc(r20, null, 'nv', 'Aa', 'c1', 'BB', 'c2', k('nilv'), null);
  const d20 = checkParity(r20, k('f10'), false, 29);
  assert.equal(c.count(d20), 33);
  assert.equal(c.get(d20, null), 'nv');
  assert.equal(c.get(d20, 'Aa'), 'c1');
  assert.equal(c.get(d20, 'BB'), 'c2');
  assert.equal(c.contains(d20, k('nilv')), true);
  assert.equal(c.get(d20, k('nilv')), null);

  console.log('recordMethods_dissoc_semantics');
}

{
  // light-cljs-1205: 2-arity and 1-arity filter/remove match upstream semantics
  // (chunked and unchunked laziness, non-boolean truthiness, arity errors,
  // transducers, and unchanged complement).
  const isOdd = x => (x & 1) === 1;
  assert.equal(c.prStr(c.filter(isOdd, c.list(1, 2, 3, 4))), '(1 3)');
  assert.equal(c.prStr(c.remove(isOdd, c.list(1, 2, 3, 4))), '(2 4)');
  assert.equal(c.prStr(c.filter(x => x === 2 ? 0 : x === 4 ? '' : false, c.vector(1, 2, 3, 4))), '(2 4)');
  assert.equal(c.prStr(c.remove(x => x === 2 ? 0 : x === 4 ? '' : null, c.vector(1, 2, 3, 4))), '(1 3)');
  assert.equal(c.prStr(c.into(c.vector(), c.filter(isOdd), c.range(6))), '[1 3 5]');
  assert.equal(c.prStr(c.into(c.vector(), c.remove(isOdd), c.range(6))), '[0 2 4]');
  assert.equal(c.isChunkedSeq(c.seq(c.filter(isOdd, c.range(40)))), true);
  assert.equal(c.isChunkedSeq(c.seq(c.remove(isOdd, c.range(40)))), true);
  assert.throws(() => c.filter(), /Invalid arity/);
  assert.throws(() => c.filter(isOdd, c.list(1), c.list(2)), /Invalid arity/);
  assert.throws(() => c.remove(), /Invalid arity/);
  assert.throws(() => c.remove(isOdd, c.list(1), c.list(2)), /Invalid arity/);
  assert.throws(() => c.first(c.remove(123, c.list(1, 2))), /fn\.call is not a function/);
  const notEq = c.complement(c.equal);
  assert.equal(notEq(1, 1), false);
  assert.equal(notEq(1, 2), true);
  assert.equal(notEq(1, 1, 1, 2), true);
  console.log('filter_remove_split_semantics');
}

// Callable ReifyCell (`makeReify` + `IFn`, in both `reifyCells` and `ifnValues`)
// runs `Object.defineProperties` once in `copyWithMeta` after `extraFields`
// (light-cljs-1207).
{
  const c = runtime.core;
  const r = runtime.makeReify([['IFn/-invoke', 2, (_self, x) => x + 1]]);
  Object.defineProperty(r, 'hash$LKEY', {value: 42, writable: false, configurable: true});
  const origDefineProperties = Object.defineProperties;
  let defineCalls = 0;
  Object.defineProperties = function (...args) {
    defineCalls++;
    return origDefineProperties.apply(this, args);
  };
  let r2;
  try {
    r2 = c.withMeta(r, c.arrayMap(c.keyword(null, 'm'), 1));
  } finally {
    Object.defineProperties = origDefineProperties;
  }
  assert.equal(defineCalls, 1);
  assert.equal(r2.call(null, 41), 42);
  assert.equal(r2.hash$LKEY, 42);
  assert.equal(c.prStr(c.meta(r2)), '{:m 1}');
  console.log('reify_with_meta_single_define_properties');
}

// MetaFnCell shares arity 0..21 methods on MetaFnCell.prototype instead of
// creating 44 closures and 22 own properties per with-meta call, while keeping
// makeIFn callers and ifnPrototype.call semantics unchanged (light-cljs-1217).
{
  const c = runtime.core;
  const sum = (...xs) => xs.reduce((a, b) => a + b, 0);
  sum.toJSON = () => 7;
  const mf1 = c.withMeta(sum, c.arrayMap(c.keyword(null, 'a'), 1));
  const mf2 = c.withMeta(mf1, c.arrayMap(c.keyword(null, 'b'), 2));
  assert.equal(mf1.afn$LKEY, sum);
  assert.equal(mf2.afn$LKEY, sum);
  assert.notEqual(mf1, mf2);
  assert.deepEqual(Object.keys(mf1), []);
  assert.equal(JSON.stringify(mf1), '{}');
  assert.equal(mf1.constructor, Object);
  assert.equal(mf1.bind, undefined);
  // Printing delegates to the wrapped function's print path (`#object[...]`)
  // while `str`, `Object.keys`, `js->clj`, `clj->js`, and `JSON.stringify`
  // reflect the prototype-shared arity slots (`[]`, `{}`, `mf1`, `'{}'`).
  const anon = (x => x);
  const mfAnon = c.withMeta(anon, c.arrayMap(c.keyword(null, 'a'), 1));
  const mfMax = c.withMeta(Math.max, c.arrayMap(c.keyword(null, 'm'), 2));
  const metaOpts = c.arrayMap(c.keyword(null, 'meta'), true);
  assert.equal(c.prStr(mf1), '#object[sum]');
  assert.equal(c.prStr(mf2), '#object[sum]');
  assert.equal(c.prStr(mfAnon), '#object[anon]');
  assert.equal(c.prStr(c.withMeta(x => x, c.arrayMap(c.keyword(null, 'a'), 1))), '#object[Function]');
  assert.equal(c.prStr(mfMax), '#object[max]');
  assert.equal(c.prStrWithOpts(c.list(mf1), metaOpts), '^{:a 1} #object[sum]');
  assert.equal(c.prStrWithOpts(c.list(mf2), metaOpts), '^{:b 2} #object[sum]');
  assert.equal(c.prnStr(mfMax), '#object[max]\n');
  assert.equal(c.printlnStr(mfMax), '#object[max]\n');
  assert.equal(c.str(mf1), '[object Object]');
  assert.equal(c.prStr(c.jsToClj(mf1)), '{}');
  assert.equal(c.cljToJs(mf1), mf1);
  assert.equal(c.prStr({}), '#js {}');
  assert.equal(c.prStr(Object.create(Object.getPrototypeOf(mf1))), '#js {}');
  for (let n = 0; n <= 21; n++) {
    const slot = 'cljs$core$IFn$_invoke$arity$' + n;
    assert.equal(Object.hasOwn(mf1, slot), false, slot);
    assert.equal(typeof mf1[slot], 'function', slot);
    assert.equal(mf1[slot], mf2[slot], slot);
  }
  for (let n = 0; n <= 20; n++) {
    const args = Array.from({length: n}, (_, i) => i + 1);
    const expected = (n * (n + 1)) / 2;
    assert.equal(mf1.call(null, ...args), expected, 'call-' + n);
    assert.equal(mf1['cljs$core$IFn$_invoke$arity$' + n](...args), expected, 'slot-' + n);
  }
  const args20 = Array.from({length: 20}, (_, i) => i + 1);
  assert.equal(mf1.call(null, ...args20, 21), 231);
  assert.equal(mf1.call(null, ...args20, 21, 22), 253);
  assert.equal(mf1.cljs$core$IFn$_invoke$arity$21(...args20, c.list(21, 22)), 253);
  assert.equal(mf1.apply(null, [...args20, 21, 22, 23]), 276);
  assert.equal(mf1.call(null, ...args20, 99), 309);
  const strictThis = function () { 'use strict'; return this; };
  const mfThis = c.withMeta(strictThis, c.arrayMap(c.keyword(null, 't'), 1));
  assert.equal(mfThis.call({x: 1}), null);
  assert.equal(mfThis.apply({x: 1}, []), null);
  assert.equal(mfThis.cljs$core$IFn$_invoke$arity$0(), null);
  assert.equal(mfThis.apply({x: 1}, Array(22).fill(0)), strictThis);
  assert.equal(c.meta(c.withMeta(sum, undefined)), undefined);
  assert.equal(c.meta(Object.create(Object.getPrototypeOf(mf1))), null);

  // Two loads of the same build interoperate on MetaFnCell values.
  const other = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  for (const [from, to] of [[runtime, other], [other, runtime]]) {
    const wrapped = from.core.withMeta((x, y) => x * 10 + y, from.core.hashMap(1, 2));
    const rewrapped = to.core.withMeta(wrapped, to.core.hashMap(3, 4));
    assert.equal(to.core.prStr(to.core.meta(wrapped)), '{1 2}');
    assert.equal(to.core.prStr(to.core.meta(rewrapped)), '{3 4}');
    assert.equal(rewrapped.call(null, 2, 5), 25);
    assert.equal(to.core.apply(rewrapped, [3, 6]), 36);
    assert.equal(rewrapped.cljs$core$IFn$_invoke$arity$2(4, 7), 47);
  }

  // Existing makeIFn callers keep exact ifnPrototype.call dispatch semantics
  // (single-method, multi-arity fixed, variadic-only, and overloaded variadic).
  const single = runtime.makeIFn({1: (self, x) => [self === single, x]});
  assert.deepEqual(single.call(null, 9), [true, 9]);
  assert.deepEqual(single.call(null), [true, undefined]);
  const fixed2 = runtime.makeIFn({0: self => [self === fixed2, 0], 2: (self, a, b) => [self === fixed2, a + b]});
  assert.deepEqual(fixed2.call(null), [true, 0]);
  assert.deepEqual(fixed2.call(null, 3, 4), [true, 7]);
  assert.throws(() => fixed2.call(null, 1), /Invalid arity: 1/);
  const varDelegate = function (self, a, more) { return ['var', this, self, a, c.prStr(more)]; };
  const varMethod = function (self, a, ...rest) { return varDelegate.call(this, self, a, rest.length ? c.list(...rest) : null); };
  varMethod.cljs$core$IFn$_invoke$arity$variadic = varDelegate;
  varMethod.cljs$lang$maxFixedArity = 2;
  const rVariadic = runtime.makeReify([
    ['IFn/-invoke', 1, self => ['fixed', self === rVariadic]],
    ['IFn/-invoke', 2, varMethod, varMethod, 1]
  ]);
  assert.deepEqual(rVariadic.call(null), ['fixed', true]);
  assert.deepEqual(rVariadic.call(null, 1, 2), ['var', rVariadic, rVariadic, 1, '(2)']);
  const rVariadicOnly = runtime.makeReify([['IFn/-invoke', 2, varMethod, varMethod, 1]]);
  // Variadic-only calls `variadic` directly (no wrapper): JS `this` is the receiver
  // (compiled IFn methods rebind their explicit receiver parameter from `this`).
  assert.deepEqual(rVariadicOnly.call(null, 1, 2), ['var', rVariadicOnly, null, 1, '(2)']);
  assert.deepEqual(rVariadicOnly.call(null), ['var', rVariadicOnly, null, undefined, 'nil']);
  console.log('meta_fn_prototype_shared_arities');
}

// Multi-key `disj` (2-4 keys) on `specify!`-customised and `extend-type`-extended
// sets matches repeated single-key `disj` in both slot-first (`disjOf`) and
// declaration-demand (`setDeclarationDemand` / `disjPath`) runtimes (light-cljs-1218).
{
  const loadFresh = demand => {
    const rt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
    if (demand) rt.setDeclarationDemand(null);
    return rt;
  };
  const stepByStep = (c, set, keys) => keys.reduce((acc, k) => c.disj(acc, k), set);
  const errorKind = fn => {
    try { fn(); return 'no-throw'; }
    catch (e) { return `${e.name}:${e.message}`; }
  };

  for (const demand of [false, true]) {
    const mode = demand ? 'demand' : 'slot-first';

    // 1. `specify!` on hash sets (small array set + >8-item trie set) and sorted sets
    //    returning a plain set, re-specified set, nil, or non-set (2-4 keys).
    for (const [label, makeSet, makePlain] of [
      ['hash-small', c => c.hashSet(1, 2, 3, 4, 5), c => c.hashSet(10, 20, 30, 40)],
      ['hash-trie', c => c.set(c.range(16)), c => c.hashSet(10, 20, 30, 40)],
      ['sorted', c => c.sortedSet(1, 2, 3, 4, 5), c => c.sortedSet(10, 20, 30, 40)],
      ['sorted-by', c => c.sortedSetBy((a, b) => b - a, 1, 2, 3, 4, 5), c => c.sortedSet(10, 20, 30, 40)]
    ]) {
      // Returning a plain set
      {
        const rt = loadFresh(demand), c = rt.core, log = [];
        const s = makeSet(c);
        rt.extendInstance(s, [['ISet', 0], ['ISet/-disjoin', 2, (_self, k) => { log.push(k); return makePlain(c); }]], true);
        assert.equal(c.disj(s), s, `${mode} ${label} 0-key`);
        for (const ks of [[1, 20], [1, 20, 30], [1, 20, 30, 40]]) {
          log.length = 0;
          const got = c.disj(s, ...ks), gotLog = log.slice();
          log.length = 0;
          const want = stepByStep(c, s, ks), wantLog = log.slice();
          assert.equal(c.prStr(got), c.prStr(want), `${mode} ${label} plain ${ks.length}k`);
          assert.deepEqual(gotLog, wantLog, `${mode} ${label} plain log ${ks.length}k`);
          assert.deepEqual(gotLog, [1], `${mode} ${label} plain single custom call`);
        }
      }
      // Returning a re-specified set (chains across all 2-4 keys)
      {
        const rt = loadFresh(demand), c = rt.core, log = [];
        const wrap = base => {
          const s = base;
          rt.extendInstance(s, [['ISet', 0], ['ISet/-disjoin', 2, (self, k) => {
            log.push(k);
            return wrap(c.set(c.remove(x => c.equal(x, k), self)));
          }]], true);
          return s;
        };
        const s = wrap(makeSet(c));
        for (const ks of [[1, 2], [1, 2, 3], [1, 2, 3, 4]]) {
          log.length = 0;
          const got = c.disj(s, ...ks), gotLog = log.slice();
          log.length = 0;
          const want = stepByStep(c, s, ks), wantLog = log.slice();
          assert.equal(c.prStr(got), c.prStr(want), `${mode} ${label} respec ${ks.length}k`);
          assert.deepEqual(gotLog, ks, `${mode} ${label} respec log ${ks.length}k`);
          assert.deepEqual(gotLog, wantLog, `${mode} ${label} respec log eq`);
        }
      }
      // Returning nil
      {
        const rt = loadFresh(demand), c = rt.core, log = [];
        const s = makeSet(c);
        rt.extendInstance(s, [['ISet', 0], ['ISet/-disjoin', 2, (_self, k) => { log.push(k); return null; }]], true);
        for (const ks of [[1, 2], [1, 2, 3], [1, 2, 3, 4]]) {
          log.length = 0;
          const got = c.disj(s, ...ks), gotLog = log.slice();
          log.length = 0;
          const want = stepByStep(c, s, ks), wantLog = log.slice();
          assert.equal(got, null, `${mode} ${label} nil ${ks.length}k`);
          assert.equal(want, null);
          assert.deepEqual(gotLog, [1]);
          assert.deepEqual(gotLog, wantLog);
        }
      }
      // Returning a non-set throws Error("disj not supported on this type"), not TypeError
      {
        const rt = loadFresh(demand), c = rt.core;
        const s = makeSet(c);
        rt.extendInstance(s, [['ISet', 0], ['ISet/-disjoin', 2, (_self, k) => c.vector(k)]], true);
        assert.equal(c.prStr(c.disj(s, 1)), '[1]', `${mode} ${label} non-set 1k`);
        assert.equal(errorKind(() => c.disj(s, 1, 2)), 'Error:disj not supported on this type', `${mode} ${label} non-set 2k`);
        assert.equal(errorKind(() => c.disj(s, 1, 2, 3)), 'Error:disj not supported on this type', `${mode} ${label} non-set 3k`);
      }
    }

    // 2. `extend-type` on PersistentHashSet and PersistentTreeSet replacing `-disjoin`
    //    (same set type, other set type, nil, and non-set; 2-4 keys).
    for (const [label, targetOf, makeSet, makeSame, makeOther] of [
      ['PersistentHashSet', c => c.PersistentHashSet, c => c.hashSet(1, 2, 3, 4, 5), (c, k) => c.hashSet(100 + k), c => c.sortedSet(10, 20, 30, 40)],
      ['PersistentTreeSet', c => c.PersistentTreeSet, c => c.sortedSet(1, 2, 3, 4, 5), (c, k) => c.sortedSet(200 + k), c => c.hashSet(10, 20, 30, 40)]
    ]) {
      // Returning same set type (calls extended `-disjoin` for every key)
      {
        const rt = loadFresh(demand), c = rt.core, log = [];
        rt.extendType(targetOf(c), [['ISet', 0], ['ISet/-disjoin', 2, (_self, k) => { log.push(k); return makeSame(c, k); }]]);
        const s = makeSet(c);
        for (const ks of [[1, 2], [1, 2, 3], [1, 2, 3, 4]]) {
          log.length = 0;
          const got = c.disj(s, ...ks), gotLog = log.slice();
          log.length = 0;
          const want = stepByStep(c, s, ks), wantLog = log.slice();
          assert.equal(c.prStr(got), c.prStr(want), `${mode} ${label} same ${ks.length}k`);
          assert.deepEqual(gotLog, ks, `${mode} ${label} same log ${ks.length}k`);
          assert.deepEqual(gotLog, wantLog);
        }
      }
      // Returning the other set type (plain built-in disjoin on keys 2..4)
      {
        const rt = loadFresh(demand), c = rt.core, log = [];
        rt.extendType(targetOf(c), [['ISet', 0], ['ISet/-disjoin', 2, (_self, k) => { log.push(k); return makeOther(c); }]]);
        const s = makeSet(c);
        for (const ks of [[1, 20], [1, 20, 30], [1, 20, 30, 40]]) {
          log.length = 0;
          const got = c.disj(s, ...ks), gotLog = log.slice();
          log.length = 0;
          const want = stepByStep(c, s, ks), wantLog = log.slice();
          assert.equal(c.prStr(got), c.prStr(want), `${mode} ${label} other ${ks.length}k`);
          assert.deepEqual(gotLog, [1]);
          assert.deepEqual(gotLog, wantLog);
        }
      }
      // Returning nil
      {
        const rt = loadFresh(demand), c = rt.core, log = [];
        rt.extendType(targetOf(c), [['ISet', 0], ['ISet/-disjoin', 2, (_self, k) => { log.push(k); return null; }]]);
        const s = makeSet(c);
        for (const ks of [[1, 2], [1, 2, 3], [1, 2, 3, 4]]) {
          log.length = 0;
          assert.equal(c.disj(s, ...ks), null, `${mode} ${label} nil ${ks.length}k`);
          assert.deepEqual(log, [1]);
        }
      }
      // Returning a non-set throws Error("disj not supported on this type")
      {
        const rt = loadFresh(demand), c = rt.core;
        rt.extendType(targetOf(c), [['ISet', 0], ['ISet/-disjoin', 2, (_self, k) => c.vector(k)]]);
        const s = makeSet(c);
        assert.equal(c.prStr(c.disj(s, 1)), '[1]', `${mode} ${label} non-set 1k`);
        assert.equal(errorKind(() => c.disj(s, 1, 2)), 'Error:disj not supported on this type', `${mode} ${label} non-set 2k`);
      }
    }
  }
  console.log('multi_key_disj_custom_sets');
}

// VarCell prototype-shared arities and direct varPrototype.call dispatch (light-cljs-1219).
{
  const c = runtime.core;
  const sum = (...xs) => xs.reduce((a, b) => a + b, 0);
  let getterCalls = 0;
  let target = sum;
  const getter = function () { assert.equal(this, null); getterCalls++; return target; };
  const sym = runtime.symbol('demo', 'sum');
  const v1 = runtime.makeVar(getter, sym, c.arrayMap(c.keyword(null, 'a'), 1));
  const v2 = new c.Var(getter, sym, c.arrayMap(c.keyword(null, 'b'), 2));
  assert.deepEqual(Object.keys(v1), []);
  assert.deepEqual(Object.keys(v2), []);
  assert.equal(JSON.stringify(v1), '{}');
  assert.equal(c.prStr(v1), "#'demo/sum");
  assert.equal(c.str(v1), "#'demo/sum");
  assert.equal(c.prStr(c.jsToClj(v1)), "#'demo/sum");
  assert.equal(c.isVar(v1), true);
  assert.equal(c.isIFn(v1), true);
  assert.equal(c.isFn(v1), true);
  for (let n = 0; n <= 21; n++) {
    const slot = 'cljs$core$IFn$_invoke$arity$' + n;
    assert.equal(Object.hasOwn(v1, slot), false, slot);
    assert.equal(typeof v1[slot], 'function', slot);
    assert.equal(v1[slot], v2[slot], slot);
  }
  for (let n = 0; n <= 20; n++) {
    const args = Array.from({length: n}, (_, i) => i + 1);
    const expected = (n * (n + 1)) / 2;
    assert.equal(v1.call(null, ...args), expected, 'var-call-' + n);
    assert.equal(v1['cljs$core$IFn$_invoke$arity$' + n](...args), expected, 'var-slot-' + n);
  }
  const args20 = Array.from({length: 20}, (_, i) => i + 1);
  assert.equal(v1.call(null, ...args20, 21), 231);
  assert.equal(v1.call(null, ...args20, 21, 22), 253);
  assert.equal(v1.cljs$core$IFn$_invoke$arity$21(...args20, c.list(21, 22)), 253);
  assert.equal(v1.apply(null, [...args20, 21, 22, 23]), 276);
  const callsBefore25 = getterCalls;
  assert.equal(v1.call(null, ...args20, 21, 22, 23, 24, 25), 325);
  assert.equal(getterCalls, callsBefore25 + 1, '25-arg Var call invokes getter once');

  // Redefinition and non-function IFn targets (keyword, map, MetaFnCell, nested Var)
  // are seen on the very next call.
  target = c.keyword(null, 'k');
  assert.equal(v1.call(null, c.arrayMap(c.keyword(null, 'k'), 99)), 99);
  assert.equal(v1.cljs$core$IFn$_invoke$arity$1(c.arrayMap(c.keyword(null, 'k'), 88)), 88);
  target = c.withMeta((x, y) => x * 10 + y, c.arrayMap(c.keyword(null, 'm'), 1));
  assert.equal(v1.call(null, 3, 4), 34);
  assert.equal(c.apply(v1, c.vector(5, 6)), 56);
  const strictThis = function () { 'use strict'; return this; };
  target = strictThis;
  assert.equal(v1.call({x: 1}), null);
  assert.equal(v1.call(), null);
  assert.equal(v1.apply({x: 1}, []), null);
  assert.equal(v1.cljs$core$IFn$_invoke$arity$0(), null);

  // definitionVar with omitted metadata and explicit metadata preserves all standard keys.
  const defBare = runtime.definitionVar(() => sum, sym);
  assert.equal(c.equal(c.get(c.meta(defBare), c.keyword(null, 'ns')), runtime.symbol(null, 'demo')), true);
  assert.equal(c.equal(c.get(c.meta(defBare), c.keyword(null, 'name')), runtime.symbol(null, 'sum')), true);
  assert.equal(c.get(c.meta(defBare), c.keyword(null, 'doc')), null);
  assert.equal(c.get(c.meta(defBare), c.keyword(null, 'test')), undefined);
  const defNull = runtime.definitionVar(() => null, sym);
  assert.equal(c.get(c.meta(defNull), c.keyword(null, 'test')), null);
  const defMeta = runtime.definitionVar(() => sum, sym, c.arrayMap(c.keyword(null, 'doc'), 'hi', c.keyword(null, 'ns'), 'ignored'));
  assert.equal(c.get(c.meta(defMeta), c.keyword(null, 'doc')), 'hi');
  assert.equal(c.equal(c.get(c.meta(defMeta), c.keyword(null, 'ns')), runtime.symbol(null, 'demo')), true);
  console.log('var_prototype_shared_arities');
}

{
  // light-cljs-1220: SubvecValue and vector/subvec conj/assoc/pop/empty
  // construct cells with their final meta$LKEY and hash$LKEY upfront while
  // preserving undefined metadata, custom IMeta, error ordering, printing,
  // and property enumeration order.
  const rt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  const c = rt.core;
  const kw = name => c.keyword(null, name);
  const m = c.arrayMap(kw('tag'), 1, kw('k'), 2);
  const v = c.vector(10, 20, 30, 40, 50);

  // SubvecValue: vector-view path with map meta, nil meta, undefined meta, and cached hashes.
  const svPlain = c.subvec(v, 1, 4);
  const svMap = new c.Subvec(m, v, 1, 4, 777);
  const svNil = new c.Subvec(null, v, 1, 4, null);
  const svUndef = new c.Subvec(undefined, v, 1, 4, undefined);
  assert.equal(c.equal(c.meta(svMap), m), true);
  assert.equal(c.hash(svMap), 777);
  assert.equal(c.meta(svNil), null);
  assert.equal(c.meta(svUndef), undefined);
  assert.equal(c.prStr(svMap), '[20 30 40]');
  assert.equal(c.count(svMap), 3);
  assert.equal(c.nth(svMap, 1), 30);
  assert.equal(JSON.stringify(svMap), '{}');
  // Key order on SubvecValue matches SubvecCell construction order + v + slots.
  const plainKeys = Object.keys(svPlain);
  const mapKeys = Object.keys(svMap);
  assert.deepEqual(mapKeys.slice(0, plainKeys.length), plainKeys);
  assert.equal(mapKeys.length, plainKeys.length + 1);

  // SubvecValue: non-vector getter fallback path preserves metadata and cached hash.
  const svFallback = new c.Subvec(m, [100, 200, 300, 400], 1, 3, 888);
  assert.equal(c.equal(c.meta(svFallback), m), true);
  assert.equal(c.hash(svFallback), 888);
  assert.equal(c.prStr(svFallback), '[200 300]');
  assert.equal(c.nth(svFallback, 0), 200);

  // Vector, subvec, and map-entry conj/assoc/pop/empty preserve map and undefined metadata.
  const vm = c.withMeta(v, m);
  const vu = c.withMeta(v, undefined);
  assert.equal(c.equal(c.meta(c.conj(vm, 60)), m), true);
  assert.equal(c.equal(c.meta(c.assoc(vm, 0, 99)), m), true);
  assert.equal(c.equal(c.meta(c.assoc(vm, 0, 99, 1, 88)), m), true);
  assert.equal(c.equal(c.meta(c.pop(vm)), m), true);
  assert.equal(c.equal(c.meta(c.empty(vm)), m), true);
  assert.equal(c.prStr(c.empty(vm)), '[]');
  assert.equal(c.meta(c.conj(vu, 60)), undefined);
  assert.equal(c.meta(c.assoc(vu, 0, 99)), undefined);
  assert.equal(c.meta(c.pop(vu)), undefined);
  assert.equal(c.meta(c.empty(vu)), undefined);
  // Pop to empty preserves metadata.
  const v1m = c.withMeta(c.vector(1), m);
  assert.equal(c.equal(c.meta(c.pop(v1m)), m), true);
  assert.equal(c.count(c.pop(v1m)), 0);

  // Subvec with metadata: assoc/pop produce VectorViewCell with metadata upfront.
  const svm = c.withMeta(svPlain, m);
  const svAssoc = c.assoc(svm, 0, 99);
  const svPop = c.pop(svm);
  const svConj = c.conj(svm, 99);
  assert.equal(c.equal(c.meta(svAssoc), m), true);
  assert.equal(c.equal(c.meta(svPop), m), true);
  assert.equal(c.equal(c.meta(svConj), m), true);
  assert.equal(c.prStr(svAssoc), '[99 30 40]');
  assert.equal(c.prStr(svPop), '[20 30]');
  assert.equal(c.prStr(svConj), '[20 30 40 99]');

  // Error-before-meta ordering on invalid assoc/pop.
  let metaReads = 0;
  const vErr = rt.extendInstance(c.vector(1, 2), [['cljs.core/IMeta', 0], ['cljs.core/IMeta/-meta', 1, () => { metaReads++; return m; }]], true);
  assert.throws(() => c.assoc(vErr, 99, 1), /out of bounds/i);
  assert.throws(() => c.assoc(vErr, 'k', 1), /number/i);
  assert.equal(metaReads, 0, 'invalid assoc must throw before reading custom IMeta');
  const vEmptyErr = rt.extendInstance(c.vector(), [['cljs.core/IMeta', 0], ['cljs.core/IMeta/-meta', 1, () => { metaReads++; return m; }]], true);
  assert.throws(() => c.pop(vEmptyErr), /empty vector/i);
  assert.equal(metaReads, 0, 'empty pop must throw before reading custom IMeta');
  const vOk = c.assoc(vErr, 0, 42);
  assert.equal(metaReads, 1);
  assert.equal(c.equal(c.meta(vOk), m), true);
  console.log('post_construction_meta_and_subvec_upfront');
}

// light-cljs-1225: 20, 21, 22, and 25 literal args and apply (finite + lazy) on
// Vars, MetaFns, fixed 21-param functions, keyword/map/set Vars, IFn types, and MultiFn.
{
  const c = runtime.core;
  const seqRange = n => Array.from({length: n}, (_, i) => i + 1);
  const lazyRange = n => c.mapSeq(x => x, c.range(1, n + 1));
  const variadicFn = (...xs) => [xs.length, xs[0], xs[xs.length - 1]];
  const fixed21 = (a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21) => [a1, a20, a21];
  const sym = runtime.symbol('demo', 'f');
  const vVar = runtime.makeVar(() => variadicFn, sym, null);
  const vFix = runtime.makeVar(() => fixed21, sym, null);
  const mfVar = c.withMeta(variadicFn, c.arrayMap(c.keyword(null, 'a'), 1));
  const mfFix = c.withMeta(fixed21, c.arrayMap(c.keyword(null, 'a'), 1));

  for (const n of [20, 21, 22, 25]) {
    const args = seqRange(n);
    const expected = [n, 1, n];
    assert.deepEqual(variadicFn.call(null, ...args), expected);
    assert.deepEqual(vVar.call(null, ...args), expected);
    assert.deepEqual(mfVar.call(null, ...args), expected);
    const expFix = fixed21.call(null, ...args);
    assert.deepEqual(vFix.call(null, ...args), expFix);
    assert.deepEqual(mfFix.call(null, ...args), expFix);
  }
  for (const n of [20, 21, 25]) {
    const expected = [n, 1, n];
    for (const coll of [c.range(1, n + 1), lazyRange(n)]) {
      assert.deepEqual(c.apply(variadicFn, coll), expected);
      assert.deepEqual(c.apply(vVar, coll), expected);
      assert.deepEqual(c.apply(mfVar, coll), expected);
      const expFix = c.apply(fixed21, coll);
      assert.deepEqual(c.apply(vFix, coll), expFix);
      assert.deepEqual(c.apply(mfFix, coll), expFix);
    }
  }
  // arity$21 protocol slot preserves 20 values + rest-seq ABI.
  assert.deepEqual(vVar.cljs$core$IFn$_invoke$arity$21(...seqRange(20), c.list(21, 22)), [22, 1, 22]);
  assert.deepEqual(mfVar.cljs$core$IFn$_invoke$arity$21(...seqRange(20), c.list(21, 22)), [22, 1, 22]);
  assert.equal(c.satisfies(c.IFn, mfVar), true);
  assert.equal(c.isIFn(mfVar), true);

  // Non-function IFn targets (keyword, map, set) through Var preserve exact master arity errors.
  for (const target of [c.keyword(null, 'k'), c.arrayMap(c.keyword(null, 'k'), 1), c.set(c.vector(c.keyword(null, 'k')))]) {
    const vt = runtime.makeVar(() => target, sym, null);
    for (const n of [20, 21, 22, 25]) {
      const re = new RegExp(`Invalid arity: ${n}$`);
      assert.throws(() => target.call(null, ...seqRange(n)), re);
      assert.throws(() => vt.call(null, ...seqRange(n)), re);
    }
    for (const n of [20, 21, 25]) {
      const re = new RegExp(`Invalid arity: ${n}$`);
      assert.throws(() => c.apply(vt, c.range(1, n + 1)), re);
      assert.throws(() => c.apply(vt, lazyRange(n)), re);
    }
  }

  // Variadic reify IFn receives 21+ args unbundled under apply; fixed-21 reify IFn receives bundled rest.
  const reifyVarDelegate = (_self, more) => [c.count(more), c.first(more), c.last(more)];
  const reifyVarMethod = function (_self, ...args) { return reifyVarDelegate.call(this, this, runtime.fnRest(args, 0)); };
  reifyVarMethod.cljs$core$IFn$_invoke$arity$variadic = reifyVarDelegate;
  reifyVarMethod.cljs$lang$maxFixedArity = 1;
  const rVar = runtime.makeReify([['IFn/-invoke', 2, reifyVarMethod, reifyVarMethod, 0]]);
  const vrVar = runtime.makeVar(() => rVar, sym, null);
  for (const n of [20, 21, 22, 25]) {
    assert.deepEqual(rVar.call(null, ...seqRange(n)), [n, 1, n]);
    assert.deepEqual(vrVar.call(null, ...seqRange(n)), [n, 1, n]);
  }
  for (const n of [20, 21, 25]) {
    assert.deepEqual(c.apply(rVar, c.range(1, n + 1)), [n, 1, n]);
    assert.deepEqual(c.apply(rVar, lazyRange(n)), [n, 1, n]);
    assert.deepEqual(c.apply(vrVar, c.range(1, n + 1)), [n, 1, n]);
  }
  const rFix = runtime.makeReify([
    ['IFn/-invoke', 21, (_s, ...xs) => ['fixed20', xs.length, xs[19]]],
    ['IFn/-invoke', 22, (_s, ...xs) => ['rest21', xs[19], Array.from(xs[20])]]
  ]);
  const vrFix = runtime.makeVar(() => rFix, sym, null);
  assert.deepEqual(c.apply(rFix, c.range(1, 21)), ['fixed20', 20, 20]);
  assert.deepEqual(c.apply(rFix, c.range(1, 22)), ['rest21', 20, [21]]);
  assert.deepEqual(c.apply(rFix, c.range(1, 26)), ['rest21', 20, [21, 22, 23, 24, 25]]);
  assert.deepEqual(c.apply(vrFix, c.range(1, 26)), ['rest21', 20, [21, 22, 23, 24, 25]]);

  // MultiFn directly and through a Var with 20, 21, 22, 25 literal and applied args.
  const mm = new c.MultiFn(runtime.symbol('demo', 'mm'), (k, ..._xs) => k, c.keyword(null, 'default'),
    c.atom(c.makeHierarchy()), c.atom(c.arrayMap()), c.atom(c.arrayMap()), c.atom(c.arrayMap()), c.atom(null));
  c.addMethod(mm, c.keyword(null, 'k'), (_k, ...xs) => [xs.length, xs[0], xs[xs.length - 1]]);
  const vmm = runtime.makeVar(() => mm, sym, null);
  const k = c.keyword(null, 'k');
  for (const n of [20, 21, 22, 25]) {
    const rest = seqRange(n - 1);
    assert.deepEqual(mm.call(null, k, ...rest), [n - 1, 1, n - 1]);
    assert.deepEqual(vmm.call(null, k, ...rest), [n - 1, 1, n - 1]);
  }
  for (const n of [20, 21, 25]) {
    assert.deepEqual(c.apply(mm, k, c.range(1, n)), [n - 1, 1, n - 1]);
    assert.deepEqual(c.apply(vmm, k, lazyRange(n - 1)), [n - 1, 1, n - 1]);
  }
  // Large (>20) apply on Var and MetaFn delegates through apply() and stays off the JS call stack.
  const largeVariadic = (...xs) => xs.length;
  largeVariadic.cljs$lang$maxFixedArity = 0;
  largeVariadic.cljs$core$IFn$_invoke$arity$variadic = xs => c.count(xs);
  largeVariadic.cljs$lang$applyTo = xs => c.count(xs);
  const vLarge = runtime.makeVar(() => largeVariadic, sym, null);
  const mfLarge = c.withMeta(largeVariadic, c.arrayMap(c.keyword(null, 'a'), 1));
  const big = Array(150000).fill(1);
  assert.equal(vLarge.apply(null, big), 150000);
  assert.equal(mfLarge.apply(null, big), 150000);
  assert.equal(c.apply(vLarge, big), 150000);
  assert.equal(c.apply(mfLarge, big), 150000);
  // CLJS-3382: forwarding `arguments` with >20 items to Var/MetaFn .apply produces a seq.
  const argSeqVariadic = (...xs) => c.seq(xs);
  argSeqVariadic.cljs$lang$maxFixedArity = 0;
  argSeqVariadic.cljs$core$IFn$_invoke$arity$variadic = xs => xs;
  argSeqVariadic.cljs$lang$applyTo = xs => c.seq(xs);
  const vArgs = runtime.makeVar(() => argSeqVariadic, sym, null);
  const mfArgs = c.withMeta(argSeqVariadic, c.arrayMap(c.keyword(null, 'a'), 1));
  const ctorV = function () { return vArgs.apply(null, arguments); };
  const ctorMf = function () { return mfArgs.apply(null, arguments); };
  assert.equal(c.equal(c.range(30), ctorV.apply(null, Array.from({length: 30}, (_, i) => i))), true);
  assert.equal(c.equal(c.range(30), ctorMf.apply(null, Array.from({length: 30}, (_, i) => i))), true);
  // MetaFnCell.prototype inherits from frozen ifnPrototype (kind 66) and keeps its kind key non-enumerable.
  const mfProto = Object.getPrototypeOf(mfVar);
  const mfParent = Object.getPrototypeOf(mfProto);
  assert.equal(Object.isFrozen(mfParent), true);
  assert.equal(mfParent.cljs$lang$kind$$LKEY, 66);
  assert.equal(Object.getOwnPropertyDescriptor(mfProto, 'cljs$lang$kind$$LKEY').enumerable, false);
  const mfForIn = [];
  for (const key in mfVar) mfForIn.push(key);
  assert.equal(mfForIn.some(key => key.includes('cljs$lang$kind')), false);
  console.log('var_metafn_21_literal_args');
}

{
  // light-cljs-1222: symbol-keyed VarCell fields (no Object.defineProperties,
  // no post-construction cell writes) and deferred definitionVar metadata.
  const rt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  const other = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  const c = rt.core;
  const kw = name => c.keyword(null, name);
  const sym = rt.symbol('demo', 'f');
  let target = x => x + 1;
  target.cljs$lang$test = () => 'old-test';
  const getter = function () { assert.equal(this, null); return target; };
  const rawMeta = c.arrayMap(kw('doc'), 'd', kw('ns'), 'ignored', kw('name'), 'ignored');

  // definitionVar snapshots root.cljs$lang$test at construction time, defers
  // map construction until meta(v) is read, caches the realized map in the
  // WeakMap without mutating the VarCell, and keeps Object.keys/JSON empty.
  const dv = rt.definitionVar(getter, sym, rawMeta);
  const dv2 = rt.definitionVar(getter, sym, rawMeta);
  assert.notEqual(dv, dv2);
  assert.equal(c.equal(dv, dv2), true);
  assert.equal(c.hash(dv), c.hash(dv2));
  for (const v of [dv, rt.makeVar(getter, sym), new c.Var(getter, sym)]) {
    assert.equal(c.prStr(v), "#'demo/f");
    assert.deepEqual(Object.keys(v), []);
    assert.deepEqual(Object.getOwnPropertyNames(v), []);
    assert.equal(JSON.stringify(v), '{}');
    const ownIn = [];
    for (const k in v) if (Object.hasOwn(v, k)) ownIn.push(k);
    assert.deepEqual(ownIn, []);
  }
  // Mutate target and target.cljs$lang$test AFTER dv construction, BEFORE meta(dv).
  target.cljs$lang$test = () => 'mutated-test';
  target = x => x * 10;
  assert.equal(dv.call(null, 4), 40);
  assert.equal(c.deref(dv)(4), 40);
  const m1 = c.meta(dv);
  const m2 = c.meta(dv);
  assert.equal(m1, m2, 'repeated meta(dv) returns cached identical map');
  assert.equal(dv._meta, m1);
  assert.equal(c.get(m1, kw('test'))(), 'old-test', 'test snapshot taken at definitionVar time');
  assert.equal(c.get(m1, kw('doc')), 'd');
  assert.equal(c.equal(c.get(m1, kw('ns')), rt.symbol(null, 'demo')), true);
  assert.equal(c.equal(c.get(m1, kw('name')), rt.symbol(null, 'f')), true);
  assert.deepEqual(Object.keys(dv), []);
  assert.deepEqual(Object.getOwnPropertyNames(dv), []);
  assert.equal(JSON.stringify(dv), '{}');

  // Deferred definitionVar: with-meta before meta never invokes deferred callback,
  // and with-meta with undefined preserves undefined metadata.
  let defDemands = 0, metaDemands = 0;
  const deferred = rt.definitionVar(
    () => { defDemands++; return target; },
    sym,
    rawMeta,
    () => { metaDemands++; return () => 'deferred-test'; }
  );
  const copiedBeforeMeta = c.withMeta(deferred, c.arrayMap(kw('k'), 1));
  const copiedUndef = c.withMeta(deferred, undefined);
  assert.equal(defDemands, 0);
  assert.equal(metaDemands, 0);
  assert.equal(c.get(c.meta(copiedBeforeMeta), kw('k')), 1);
  assert.equal(c.meta(copiedUndef), undefined);
  assert.equal(copiedBeforeMeta.call(null, 5), 50);
  assert.equal(defDemands, 1);
  assert.equal(metaDemands, 0);
  const realized = c.meta(deferred);
  assert.equal(metaDemands, 1);
  assert.equal(c.meta(deferred), realized);
  assert.equal(metaDemands, 1);
  assert.equal(c.get(realized, kw('test'))(), 'deferred-test');

  // Cross-load interop for both makeVar and unrealized definitionVar.
  for (const [from, to] of [[rt, other], [other, rt]]) {
    const fSym = from.symbol('cross', 'g');
    const fDef = from.definitionVar(() => x => x + 2, fSym, from.core.arrayMap(from.keyword(null, 'doc'), 'cross-doc'));
    assert.equal(to.core.isVar(fDef), true);
    assert.equal(fDef.call(null, 3), 5);
    assert.equal(to.core.deref(fDef)(3), 5);
    assert.equal(to.core.get(to.core.meta(fDef), to.keyword(null, 'doc')), 'cross-doc');
    assert.equal(to.core.prStr(to.core.get(to.core.meta(fDef), to.keyword(null, 'ns'))), 'cross');
    assert.equal(to.core.prStr(to.core.get(to.core.meta(fDef), to.keyword(null, 'name'))), 'g');
    const fCopy = to.core.withMeta(fDef, to.core.arrayMap(to.keyword(null, 'x'), 9));
    assert.equal(to.core.isVar(fCopy), true);
    assert.equal(from.core.get(from.core.meta(fCopy), from.keyword(null, 'x')), 9);
  }

  // Prototype-only fake Var still behaves identically (not a Var, nil meta, copyable with-meta).
  const fakeVar = Object.create(c.Var.prototype);
  assert.equal(c.isVar(fakeVar), false);
  assert.equal(c.meta(fakeVar), null);
  const fakeCopy = c.withMeta(fakeVar, c.arrayMap(kw('f'), 1));
  assert.equal(c.get(c.meta(fakeCopy), kw('f')), 1);

  // reset-meta! / alter-meta! do not change (meta v).
  c.resetMeta(dv, c.arrayMap(kw('r'), 1));
  assert.equal(c.meta(dv), m1);
  c.alterMeta(dv, c.assoc, kw('r'), 2);
  assert.equal(c.meta(dv), m1);

  // specify! IFn on a definitionVar followed by with-meta preserves both
  // specified IFn dispatch and the new metadata without mutating VarCell.
  const spVar = rt.extendInstance(
    rt.definitionVar(getter, sym, rawMeta),
    [['IFn/-invoke', 2, (_self, x) => x + 100]],
    true
  );
  const spCopy = c.withMeta(spVar, c.arrayMap(kw('custom'), 1));
  assert.equal(spVar.call(null, 5), 105);
  assert.equal(spCopy.call(null, 5), 105);
  assert.equal(c.apply(spCopy, c.vector(5)), 105);
  assert.equal(c.get(c.meta(spCopy), kw('custom')), 1);
  assert.equal(c.get(c.meta(spCopy), kw('doc')), null);
  console.log('symbol_keyed_var_cell_and_deferred_definition_meta');
}

// light-cljs-1229: overloaded variadic IFn preserves receiver/fields and throws
// "Invalid arity: N" on under-arity calls; variadic-only specify! preserves receiver.
{
  const c = runtime.core;
  const seqRange = n => Array.from({length: n}, (_, i) => i + 1);
  const lazyRange = n => c.mapSeq(x => x, c.range(1, n + 1));
  const makeVarMethod = (prefixLen, body) => {
    const delegate = function (...args) { return body.apply(this, args); };
    const fn = function (...args) {
      const fixed = args.slice(0, prefixLen + 1);
      while (fixed.length < prefixLen + 1) fixed.push(undefined);
      return delegate.call(this, ...fixed, runtime.fnRest(args, prefixLen + 1));
    };
    fn.cljs$core$IFn$_invoke$arity$variadic = delegate;
    fn.cljs$lang$maxFixedArity = prefixLen + 1;
    fn.cljs$lang$applyTo = runtime.fnApplyTo(delegate, prefixLen + 1);
    return fn;
  };

  // Overloaded deftype-style makeType: fixed 1 + variadic prefix 1
  const vOver1 = makeVarMethod(1, function (self, x, xs) {
    return ['over', this === self, self.tag, x, c.count(xs), c.last(xs)];
  });
  const DOver = runtime.makeType(['tag'], [
    ['IFn', 0, null],
    ['IFn/-invoke', 2, function (self, x) { return ['one', this === self, self.tag, x]; }],
    ['IFn/-invoke', 4, vOver1, vOver1, 2]
  ], false, null, 'demo/DOver', null, function (tag) { this.tag = tag; });
  const d = new DOver('dt');
  const vd = runtime.makeVar(() => d, runtime.symbol('demo', 'd'), null);
  assert.throws(() => d.call(null), /Invalid arity: 0$/);
  assert.throws(() => vd.call(null), /Invalid arity: 0$/);
  assert.throws(() => c.apply(d, c.vector()), /Invalid arity: 0$/);
  assert.throws(() => c.apply(vd, c.vector()), /Invalid arity: 0$/);
  assert.deepEqual(d.call(null, 1), ['one', true, 'dt', 1]);
  assert.deepEqual(d.call(null, 1, 2), ['over', true, 'dt', 1, 1, 2]);
  assert.deepEqual(d.call(null, ...seqRange(25)), ['over', true, 'dt', 1, 24, 25]);
  assert.deepEqual(vd.call(null, ...seqRange(25)), ['over', true, 'dt', 1, 24, 25]);
  assert.deepEqual(c.apply(d, c.range(1, 26)), ['over', true, 'dt', 1, 24, 25]);
  assert.deepEqual(c.apply(d, lazyRange(25)), ['over', true, 'dt', 1, 24, 25]);
  assert.deepEqual(c.apply(vd, lazyRange(25)), ['over', true, 'dt', 1, 24, 25]);

  // Gap between fixed 0 and variadic prefix 2: arity 1 must throw Invalid arity: 1
  const vGap = makeVarMethod(2, function (self, x, y, xs) {
    return ['gap', this === self, self.tag, x, y, c.count(xs)];
  });
  const DGap = runtime.makeType(['tag'], [
    ['IFn', 0, null],
    ['IFn/-invoke', 1, function (self) { return ['zero', this === self, self.tag]; }],
    ['IFn/-invoke', 5, vGap, vGap, 3]
  ], false, null, 'demo/DGap', null, function (tag) { this.tag = tag; });
  const g = new DGap('gap');
  assert.deepEqual(g.call(null), ['zero', true, 'gap']);
  assert.throws(() => g.call(null, 1), /Invalid arity: 1$/);
  assert.throws(() => c.apply(g, c.vector(1)), /Invalid arity: 1$/);
  assert.deepEqual(g.call(null, 1, 2), ['gap', true, 'gap', 1, 2, 0]);
  assert.deepEqual(g.call(null, 1, 2, 3), ['gap', true, 'gap', 1, 2, 1]);

  // Overloaded with 0-arg variadic prefix + fixed 1: 0 args enters variadic without throwing
  const vZero = makeVarMethod(0, function (self, xs) {
    return ['zv', this === self, self.tag, c.count(xs)];
  });
  const spZv = runtime.extendInstance({tag: 'sp-zv'}, [
    ['IFn', 0, null],
    ['IFn/-invoke', 2, function (self, x) { return ['one', this === self, self.tag, x]; }],
    ['IFn/-invoke', 3, vZero, vZero, 1]
  ], true);
  assert.deepEqual(spZv.call(null), ['zv', true, 'sp-zv', 0]);
  assert.deepEqual(spZv.call(null, 9), ['one', true, 'sp-zv', 9]);
  assert.deepEqual(spZv.call(null, 9, 10), ['zv', true, 'sp-zv', 2]);

  // specify! variadic-only calls `variadic` directly with JS `this` as the receiver
  // (compiled specify!/extend-type variadic IFn methods rebind `self = this`).
  const vVarOnly = makeVarMethod(1, function (_self, x, xs) {
    return ['var-only', this.tag, x, c.count(xs), c.last(xs)];
  });
  const spVarOnly = runtime.extendInstance({tag: 'sp-vo'}, [
    ['IFn', 0, null],
    ['IFn/-invoke', 4, vVarOnly, vVarOnly, 2]
  ], true);
  assert.equal(spVarOnly.call, vVarOnly);
  assert.deepEqual(spVarOnly.call(null), ['var-only', 'sp-vo', undefined, 0, null]);
  assert.deepEqual(spVarOnly.call(null, 1, 2), ['var-only', 'sp-vo', 1, 1, 2]);
  assert.deepEqual(c.apply(spVarOnly, lazyRange(25)), ['var-only', 'sp-vo', 1, 24, 25]);
  console.log('overloaded_variadic_ifn_receiver_and_arity');
}

// light-cljs-1233: calling protocol -invoke directly passes each argument once
// across callable types, arities 0..25, host extend-type, and transaction rollback.
{
  const rt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  const c = rt.core;
  const seqRange = n => Array.from({length: n}, (_, i) => i + 1);
  const makeVarMethod = (prefixLen, body) => {
    const delegate = function (...args) { return body.apply(this, args); };
    const fn = function (...args) {
      const fixed = args.slice(0, prefixLen + 1);
      while (fixed.length < prefixLen + 1) fixed.push(undefined);
      return delegate.call(this, ...fixed, rt.fnRest(args, prefixLen + 1));
    };
    fn.cljs$core$IFn$_invoke$arity$variadic = delegate;
    fn.cljs$lang$maxFixedArity = prefixLen + 1;
    fn.cljs$lang$applyTo = rt.fnApplyTo(delegate, prefixLen + 1);
    return fn;
  };

  // Fixed multi-arity and overloaded variadic makeType.
  const D2 = rt.makeType(['x'], [
    ['IFn', 0, null],
    ['IFn/-invoke', 2, function (self, a) { return ['one', this === self, self.x, a]; }],
    ['IFn/-invoke', 3, function (self, a, b) { return ['two', this === self, self.x, a, b]; }]
  ], false, null, 'demo/D2', null, function (x) { this.x = x; });
  const d2 = new D2(1);
  assert.throws(() => c.invokeProtocol(d2), /Invalid arity: 0$/);
  assert.deepEqual(c.invokeProtocol(d2, 5), ['one', true, 1, 5]);
  assert.deepEqual(c.invokeProtocol(d2, 5, 6), ['two', true, 1, 5, 6]);
  assert.throws(() => c.invokeProtocol(d2, 5, 6, 7), /Invalid arity: 3$/);

  const vOver = makeVarMethod(1, function (self, x, xs) {
    return ['over', this === self, self.tag, x, c.count(xs), c.last(xs)];
  });
  const DO = rt.makeType(['tag'], [
    ['IFn', 0, null],
    ['IFn/-invoke', 2, function (self, x) { return ['one', this === self, self.tag, x]; }],
    ['IFn/-invoke', 4, vOver, vOver, 2]
  ], false, null, 'demo/DO', null, function (tag) { this.tag = tag; });
  const dOver = new DO('do');
  assert.throws(() => c.invokeProtocol(dOver), /Invalid arity: 0$/);
  assert.deepEqual(c.invokeProtocol(dOver, 1), ['one', true, 'do', 1]);
  assert.deepEqual(c.invokeProtocol(dOver, 1, 2), ['over', true, 'do', 1, 1, 2]);
  assert.deepEqual(c.invokeProtocol(dOver, 1, 2, 3), ['over', true, 'do', 1, 2, 3]);
  assert.deepEqual(c.invokeProtocol(dOver, ...seqRange(25)), ['over', true, 'do', 1, 24, 25]);

  // specify! on plain function and on MetaFn.
  const vSp = makeVarMethod(1, function (_self, x, xs) {
    return ['sp', this === spFn, x, c.count(xs), c.last(xs)];
  });
  const spFn = rt.extendInstance((...xs) => xs, [
    ['IFn', 0, null],
    ['IFn/-invoke', 4, vSp, vSp, 2]
  ], true);
  assert.deepEqual(c.invokeProtocol(spFn, 1, 2), ['sp', true, 1, 1, 2]);
  assert.deepEqual(c.invokeProtocol(spFn, 1, 2, 3), ['sp', true, 1, 2, 3]);
  assert.deepEqual(c.invokeProtocol(spFn, ...seqRange(25)), ['sp', true, 1, 24, 25]);

  const rawFn = (...xs) => [xs.length, xs[0], xs[xs.length - 1]];
  const mf = c.withMeta(rawFn, c.arrayMap(c.keyword(null, 'm'), 1));
  const v = rt.makeVar(() => rawFn, rt.symbol('demo', 'raw'), null);
  for (const target of [mf, v]) {
    assert.deepEqual(c.invokeProtocol(target), [0, undefined, undefined]);
    assert.deepEqual(c.invokeProtocol(target, 10, 20), [2, 10, 20]);
    assert.deepEqual(c.invokeProtocol(target, ...seqRange(20), [21, 22]), [21, 1, [21, 22]]);
    assert.deepEqual(c.invokeProtocol(target, ...seqRange(25)), [25, 1, 25]);
  }

  // Keyword, map, set, vector.
  const kw = c.keyword(null, 'a');
  const mp = c.arrayMap(kw, 42);
  assert.equal(c.invokeProtocol(kw, mp), 42);
  assert.equal(c.invokeProtocol(kw, c.arrayMap(), 'nf'), 'nf');
  assert.throws(() => c.invokeProtocol(kw), /Invalid arity: 0$/);
  assert.equal(c.invokeProtocol(mp, kw), 42);
  assert.equal(c.invokeProtocol(c.set(c.vector(kw)), kw), kw);
  assert.equal(c.invokeProtocol(c.vector(10, 20), 1), 20);

  // Non-callable and plain functions (including multi-arity slots) throw No protocol method;
  // 0-arg invokeProtocol() throws Invalid arity: 0.
  const multiPlain = function (a, b) { return arguments.length === 1 ? ['a', a] : ['ab', a, b]; };
  multiPlain.cljs$core$IFn$_invoke$arity$1 = a => ['a', a];
  multiPlain.cljs$core$IFn$_invoke$arity$2 = (a, b) => ['ab', a, b];
  assert.throws(() => c.invokeProtocol(), /Invalid arity: 0$/);
  for (const bad of [5, null, rawFn, multiPlain]) {
    assert.throws(() => c.invokeProtocol(bad), /No protocol method IFn\/-invoke defined for this value/);
    assert.throws(() => c.invokeProtocol(bad, 1), /No protocol method IFn\/-invoke defined for this value/);
    assert.throws(() => c.invokeProtocol(bad, ...seqRange(25)), /No protocol method IFn\/-invoke defined for this value/);
  }

  // Host extend-type IFn with overloaded fixed + variadic and declarationTransaction rollback.
  const numVar = makeVarMethod(1, (n, x, xs) => ['nv', n, x, c.count(xs), c.last(xs)]);
  const install = rt.declarationTransaction(() => rt.extendType('number', [
    ['IFn', 0, null],
    ['IFn/-invoke', 2, (n, x) => ['n1', n, x]],
    ['IFn/-invoke', 4, numVar, numVar, 2]
  ]), true);
  assert.throws(() => c.invokeProtocol(5), /Invalid arity: 0$/);
  assert.deepEqual(c.invokeProtocol(5, 1), ['n1', 5, 1]);
  assert.deepEqual(c.invokeProtocol(5, 1, 2), ['nv', 5, 1, 1, 2]);
  assert.deepEqual(c.invokeProtocol(5, ...seqRange(25)), ['nv', 5, 1, 24, 25]);
  rt.applyDeclarationPatches(install.patches, false);
  assert.throws(() => c.invokeProtocol(5, 1), /No protocol method IFn\/-invoke defined for this value/);
  rt.applyDeclarationPatches(install.patches, true);
  assert.deepEqual(c.invokeProtocol(5, 1, 2), ['nv', 5, 1, 1, 2]);
  console.log('protocol_invoke_direct_dispatch');
}

// light-cljs-1234: single fixed IFn arity on host types (string targets and JS
// classes) throws Invalid arity: N on any other count, while single variadic
// IFn and non-IFn single-arity host protocols stay unchecked.
{
  const rt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  const c = rt.core;
  const seqRange = n => Array.from({length: n}, (_, i) => i + 1);
  const makeVarMethod = (fixedUserArgs, delegate) => {
    const fn = function (self, ...args) {
      const fixed = args.slice(0, fixedUserArgs);
      while (fixed.length < fixedUserArgs) fixed.push(undefined);
      const rest = args.length > fixedUserArgs ? c.list(...args.slice(fixedUserArgs)) : null;
      return delegate.call(this, self, ...fixed, rest);
    };
    fn.cljs$core$IFn$_invoke$arity$variadic = delegate;
    fn.cljs$lang$maxFixedArity = fixedUserArgs + 1;
    fn.cljs$lang$applyTo = rt.fnApplyTo(delegate, fixedUserArgs + 1);
    return fn;
  };

  // String host targets: array (1-arg), string (0-arg), number (5-arg), object (1-arg), default (1-arg)
  const arrTx = rt.declarationTransaction(() => rt.extendType('array', [
    ['IFn', 0, null],
    ['IFn/-invoke', 2, (a, x) => ['arr', a.length, x]]
  ]), true);
  assert.throws(() => c.invokeProtocol([1, 2]), /Invalid arity: 0$/);
  assert.deepEqual(c.invokeProtocol([1, 2], 9), ['arr', 2, 9]);
  assert.throws(() => c.invokeProtocol([1, 2], 1, 2), /Invalid arity: 2$/);
  assert.throws(() => c.invokeProtocol([1, 2], ...seqRange(25)), /Invalid arity: 25$/);
  rt.applyDeclarationPatches(arrTx.patches, false);
  assert.throws(() => c.invokeProtocol([1, 2], 9), /No protocol method IFn\/-invoke defined for this value/);
  rt.applyDeclarationPatches(arrTx.patches, true);
  assert.deepEqual(c.invokeProtocol([1, 2], 9), ['arr', 2, 9]);

  rt.extendType('string', [['IFn', 0, null], ['IFn/-invoke', 1, s => ['str0', s]]]);
  assert.deepEqual(c.invokeProtocol('hi'), ['str0', 'hi']);
  assert.throws(() => c.invokeProtocol('hi', 1), /Invalid arity: 1$/);
  assert.throws(() => c.invokeProtocol('hi', 1, 2), /Invalid arity: 2$/);

  rt.extendType('number', [['IFn', 0, null], ['IFn/-invoke', 6, (n, a, b, d, e, f) => ['num5', n, a + b + d + e + f]]]);
  assert.throws(() => c.invokeProtocol(7), /Invalid arity: 0$/);
  assert.throws(() => c.invokeProtocol(7, 1, 2, 3, 4), /Invalid arity: 4$/);
  assert.deepEqual(c.invokeProtocol(7, 1, 2, 3, 4, 5), ['num5', 7, 15]);
  assert.throws(() => c.invokeProtocol(7, 1, 2, 3, 4, 5, 6), /Invalid arity: 6$/);

  rt.extendType('object', [['IFn', 0, null], ['IFn/-invoke', 2, (o, x) => ['obj', o.k, x]]]);
  assert.throws(() => c.invokeProtocol({k: 1}), /Invalid arity: 0$/);
  assert.deepEqual(c.invokeProtocol({k: 1}, 5), ['obj', 1, 5]);
  assert.throws(() => c.invokeProtocol({k: 1}, 5, 6), /Invalid arity: 2$/);

  rt.extendType('_', [['IFn', 0, null], ['IFn/-invoke', 2, (v, x) => ['def', v, x]]]);
  assert.throws(() => c.invokeProtocol(true), /Invalid arity: 0$/);
  assert.deepEqual(c.invokeProtocol(true, 5), ['def', true, 5]);
  assert.throws(() => c.invokeProtocol(true, 5, 6), /Invalid arity: 2$/);

  // JS class single fixed IFn arity: call, apply, invokeProtocol, and rollback
  class HostBox { constructor(v) { this.v = v; } }
  const boxTx = rt.declarationTransaction(() => rt.extendType(HostBox, [
    ['IFn', 0, null],
    ['IFn/-invoke', 2, function (self, x) { return ['box', this === self, self.v, x]; }]
  ]), true);
  const b = new HostBox(10);
  assert.throws(() => b.call(null), /Invalid arity: 0$/);
  assert.deepEqual(b.call(null, 4), ['box', true, 10, 4]);
  assert.throws(() => b.call(null, 4, 5), /Invalid arity: 2$/);
  assert.throws(() => b.apply(null, []), /Invalid arity: 0$/);
  assert.deepEqual(b.apply(null, [4]), ['box', true, 10, 4]);
  assert.throws(() => b.apply(null, seqRange(25)), /Invalid arity: 25$/);
  assert.throws(() => c.invokeProtocol(b), /Invalid arity: 0$/);
  assert.deepEqual(c.invokeProtocol(b, 4), ['box', true, 10, 4]);
  assert.throws(() => c.invokeProtocol(b, 4, 5), /Invalid arity: 2$/);
  assert.throws(() => c.apply(b, c.vector()), /Invalid arity: 0$/);
  assert.deepEqual(c.apply(b, c.vector(4)), ['box', true, 10, 4]);
  assert.throws(() => c.apply(b, c.vector(4, 5)), /Invalid arity: 2$/);
  rt.applyDeclarationPatches(boxTx.patches, false);
  assert.equal(b.call, undefined);
  rt.applyDeclarationPatches(boxTx.patches, true);
  assert.deepEqual(b.call(null, 4), ['box', true, 10, 4]);

  // Single variadic IFn on host type and JS class stays unchecked below prefix
  const varHost = makeVarMethod(2, (s, a, b2, xs) => ['vh', s, a, b2, c.count(xs)]);
  rt.extendType('boolean', [['IFn', 0, null], ['IFn/-invoke', 4, varHost, varHost, 3]]);
  assert.deepEqual(c.invokeProtocol(false), ['vh', false, undefined, undefined, 0]);
  assert.deepEqual(c.invokeProtocol(false, 1), ['vh', false, 1, undefined, 0]);
  assert.deepEqual(c.invokeProtocol(false, 1, 2, 3), ['vh', false, 1, 2, 1]);

  class VarHostBox { constructor(v) { this.v = v; } }
  const varCls = makeVarMethod(2, function (_s, a, b2, xs) { return ['vc', this.v, a, b2, c.count(xs)]; });
  rt.extendType(VarHostBox, [['IFn', 0, null], ['IFn/-invoke', 4, varCls, varCls, 3]]);
  const vb = new VarHostBox(8);
  assert.deepEqual(vb.call(null), ['vc', 8, undefined, undefined, 0]);
  assert.deepEqual(vb.call(null, 1, 2, 3), ['vc', 8, 1, 2, 1]);

  // Non-IFn single-arity user protocol on host type stays unchecked
  const pProto = rt.protocol('demo/P');
  const pMethod = rt.protocolMethod('demo/P/-m', 'demo/-m', [2]);
  rt.extendType('array', [['demo/P', 0, null], ['demo/P/-m', 2, (a, x) => [a.length, x]]]);
  assert.deepEqual(pMethod([1, 2]), [2, undefined]);
  assert.deepEqual(pMethod([1, 2], 9, 10), [2, 9]);
  assert.equal(pProto.array, true);

  // CLJS deftype extended with single fixed IFn stays unchecked
  const CljsType = rt.makeType(['x'], [], false, null, 'demo/CljsType', null, function (x) { this.x = x; });
  rt.extendType(CljsType, [['IFn', 0, null], ['IFn/-invoke', 2, (self, a) => [self.x, a]]]);
  const ct = new CljsType(3);
  assert.deepEqual(ct.call(null), [3, undefined]);
  assert.deepEqual(ct.call(null, 5), [3, 5]);
  console.log('host_single_fixed_ifn_arity');
}

// Lazy sequence tails in `apply` through Vars, MetaFns, `partial`, and `comp`
// (light-cljs-1230).
{
  const rt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  const c = rt.core;

  const makeCountedLazy = (limit, start = 0) => {
    let realized = 0;
    const step = i => new c.LazySeq(null, () => {
      realized++;
      if (realized > limit) throw new Error('over-realized: ' + realized);
      return c.cons(i, step(i + 1));
    }, null, null);
    return {seq: step(start), count: () => realized};
  };

  const makeFiniteLazy = items => {
    let realized = 0;
    const step = i => new c.LazySeq(null, () => {
      if (i >= items.length) return null;
      realized++;
      return c.cons(items[i], step(i + 1));
    }, null, null);
    return {seq: step(0), count: () => realized};
  };

  const makeVariadic = (fixed, body, fixedSlots = {}) => {
    const fn = function (...args) {
      const slot = fixedSlots[args.length];
      if (slot) return slot(...args);
      if (args.length <= fixed) return body(...args, null);
      return body(...args.slice(0, fixed), rt.fnRest(args, fixed));
    };
    for (const [k, v] of Object.entries(fixedSlots)) fn['cljs$core$IFn$_invoke$arity$' + k] = v;
    fn.cljs$lang$maxFixedArity = fixed;
    fn.cljs$core$IFn$_invoke$arity$variadic = body;
    fn.cljs$lang$applyTo = rt.fnApplyTo(body, fixed);
    return fn;
  };

  const f = makeVariadic(2, (a, b, xs) => [a, b, c.first(xs)]);
  const f0 = makeVariadic(0, xs => c.first(xs));
  const fMulti = makeVariadic(
    2,
    (a, b, xs) => ['var', a, b, c.first(xs)],
    {1: a => ['one', a], 2: (a, b) => ['two', a, b]}
  );

  // Measure reference realization counts on the root functions directly.
  const measure = (target, prefix, limit = 10, start = 0) => {
    const lz = makeCountedLazy(limit, start);
    const val = c.apply(target, ...prefix, lz.seq);
    return {val, realized: lz.count()};
  };

  const refF = measure(f, [1, 2]);
  const refF6 = measure(f, [1, 2, 3, 4, 5]);
  const refF0 = measure(f0, []);
  const refFMultiVar = measure(fMulti, [1, 2]);

  let getterCalls = 0;
  let currentTarget = f;
  const vHeld = rt.makeVar(() => { getterCalls++; return currentTarget; }, rt.symbol('demo', 'f'), null);
  const vDef = rt.definitionVar(() => f, rt.symbol('demo', 'fdef'));
  const vMeta = c.withMeta(vHeld, c.arrayMap(c.keyword(null, 'tag'), 1));
  const vNested = rt.makeVar(() => vHeld, rt.symbol('demo', 'v2'), null);
  const mf = c.withMeta(f, c.arrayMap(c.keyword(null, 'm'), 1));
  const mf2 = c.withMeta(mf, c.arrayMap(c.keyword(null, 'm'), 2));
  const vMetaRoot = rt.makeVar(() => mf, rt.symbol('demo', 'mf'), null);
  const vInColl = [vHeld];

  for (const target of [vHeld, vDef, vMeta, vNested, mf, mf2, vMetaRoot, vInColl[0]]) {
    assert.deepEqual(measure(target, [1, 2]), refF);
    assert.deepEqual(measure(target, [1, 2, 3, 4, 5]), refF6);
  }
  assert.equal(mf.cljs$lang$applyTo, undefined);

  // Var getter is called exactly once per apply on both fast path and lazy slow path.
  const g0 = getterCalls;
  assert.deepEqual(c.apply(vHeld, 1, 2, c.vector(3, 4)), [1, 2, 3]);
  assert.equal(getterCalls, g0 + 1, 'fast path vector apply calls getter once');
  const lzOnce = makeCountedLazy(10);
  assert.deepEqual(c.apply(vHeld, 1, 2, lzOnce.seq), [1, 2, 0]);
  assert.equal(getterCalls, g0 + 2, 'lazy slow path (argc <= 5) calls getter once');
  const lzOnce6 = makeCountedLazy(10);
  assert.deepEqual(c.apply(vHeld, 1, 2, 3, 4, 5, lzOnce6.seq), [1, 2, 3]);
  assert.equal(getterCalls, g0 + 3, 'lazy slow path (argc > 5) calls getter once');

  // 0-fixed-arity variadic root and multi-arity root with variadic arm.
  currentTarget = f0;
  assert.deepEqual(measure(vHeld, []), refF0);
  assert.deepEqual(measure(c.withMeta(f0, null), []), refF0);

  currentTarget = fMulti;
  assert.deepEqual(measure(vHeld, [1, 2]), refFMultiVar);
  assert.deepEqual(measure(c.withMeta(fMulti, null), [1, 2]), refFMultiVar);
  const fl1 = makeFiniteLazy([10]), fl1v = makeFiniteLazy([10]);
  assert.deepEqual(c.apply(vHeld, fl1v.seq), c.apply(fMulti, fl1.seq));
  assert.equal(fl1v.count(), fl1.count());
  const fl2 = makeFiniteLazy([10, 20]), fl2v = makeFiniteLazy([10, 20]);
  assert.deepEqual(c.apply(vHeld, fl2v.seq), c.apply(fMulti, fl2.seq));
  assert.equal(fl2v.count(), fl2.count());

  // Fixed-arity root (multi-arity throwing Invalid arity): same error and realization count.
  const fFixed = function (a, b) {
    if (arguments.length === 1) return ['fix1', a];
    if (arguments.length === 2) return ['fix2', a, b];
    throw new Error('Invalid arity: ' + arguments.length);
  };
  fFixed.cljs$core$IFn$_invoke$arity$1 = a => ['fix1', a];
  fFixed.cljs$core$IFn$_invoke$arity$2 = (a, b) => ['fix2', a, b];
  currentTarget = fFixed;
  const flFixR = makeFiniteLazy([1, 2]), flFixV = makeFiniteLazy([1, 2]);
  assert.deepEqual(c.apply(vHeld, flFixV.seq), c.apply(fFixed, flFixR.seq));
  assert.equal(flFixV.count(), flFixR.count());
  const flErrR = makeFiniteLazy([1, 2, 3]), flErrV = makeFiniteLazy([1, 2, 3]);
  assert.throws(() => c.apply(fFixed, flErrR.seq), /Invalid arity: 3$/);
  assert.throws(() => c.apply(vHeld, flErrV.seq), /Invalid arity: 3$/);
  assert.equal(flErrV.count(), flErrR.count());

  // Keyword, map, and set roots in a Var.
  const kw = c.keyword(null, 'a');
  const mp = c.arrayMap(kw, 99);
  const st = c.set(c.vector(kw));
  for (const [root, okArgs] of [[kw, [mp]], [mp, [kw]], [st, [kw]]]) {
    currentTarget = root;
    assert.equal(c.apply(vHeld, c.vector(...okArgs)), c.apply(root, c.vector(...okArgs)));
    assert.throws(() => c.apply(vHeld, c.vector(1, 2, 3)), /Invalid arity: 3$/);
  }

  // Unbound Var (undefined) and nil-rooted Var preserve master's errors (including
  // tail realization / non-seq checks matching lowered literal Var calls).
  currentTarget = undefined;
  assert.throws(() => c.apply(vHeld, c.vector(1, 2)), /Cannot read properties of undefined \(reading 'call'\)/);
  assert.throws(() => c.apply(vHeld, 1, 2, c.vector(3)), /Cannot read properties of undefined \(reading 'call'\)/);
  assert.throws(() => c.apply(vHeld, makeCountedLazy(0).seq), /over-realized: 1/);
  assert.throws(() => c.apply(vHeld, 42), /42 is not ISeqable/);
  currentTarget = null;
  assert.throws(() => c.apply(vHeld, c.vector(1, 2)), /Cannot read properties of null \(reading 'call'\)/);
  assert.throws(() => c.apply(vHeld, 1, 2, c.vector(3)), /Cannot read properties of null \(reading 'call'\)/);

  // Self-referential Var hits stack overflow rather than hanging.
  let selfVar;
  selfVar = rt.makeVar(() => selfVar, rt.symbol('demo', 'cycle'), null);
  assert.throws(() => c.apply(selfVar, c.vector(1)), RangeError);

  // partial and comp with plain fn, Var, MetaFn, and with-meta wrapper all stay lazy.
  currentTarget = f;
  for (const [fn, prefix, expected] of [
    [c.partial(f, 1), [2], [1, 2, 0]],
    [c.partial(vHeld, 1), [2], [1, 2, 0]],
    [c.partial(mf, 1), [2], [1, 2, 0]],
    [c.partial(vHeld, 1, 2, 3, 4), [], [1, 2, 3]],
    [c.withMeta(c.partial(f, 1), null), [2], [1, 2, 0]],
    [c.comp(x => ['c', x], f), [1, 2], ['c', [1, 2, 0]]],
    [c.comp(x => ['c', x], vHeld), [1, 2], ['c', [1, 2, 0]]],
    [c.comp(x => ['c', x], mf), [1, 2], ['c', [1, 2, 0]]],
    [c.comp(x => ['c', x], x => x, x => x, vHeld), [1, 2], ['c', [1, 2, 0]]],
    [c.withMeta(c.comp(x => ['c', x], f), null), [1, 2], ['c', [1, 2, 0]]],
    [c.comp(vHeld), [1, 2], [1, 2, 0]],
    [c.comp(mf), [1, 2], [1, 2, 0]]
  ]) {
    const lz = makeCountedLazy(10);
    assert.deepEqual(c.apply(fn, ...prefix, lz.seq), expected);
  }

  // Slow path with invalidated fast-path flags (hostExt.seq) still unwraps lazily.
  const rtSlow = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  rtSlow.extendType('string', [['ISeqable', 0, null], ['ISeqable/-seq', 1, s => rtSlow.core.seq(s)]]);
  const vSlow = rtSlow.makeVar(() => f, rtSlow.symbol('demo', 's'), null);
  const lzSlow = makeCountedLazy(10);
  assert.deepEqual(rtSlow.core.apply(vSlow, 1, 2, lzSlow.seq), [1, 2, 0]);

  // Cross-load interop: another runtime copy unwraps Var and MetaFn lazily.
  const rt2 = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  const lzCross1 = makeCountedLazy(10), lzCross2 = makeCountedLazy(10);
  assert.deepEqual(rt2.core.apply(vHeld, 1, 2, lzCross1.seq), [1, 2, 0]);
  assert.deepEqual(rt2.core.apply(mf, 1, 2, lzCross2.seq), [1, 2, 0]);

  // specify! IFn on Var / MetaFn and extend-type Var IFn are NOT bypassed by unwrap.
  const spVar = rt.extendInstance(c.withMeta(vHeld, c.arrayMap(c.keyword(null, 's'), 1)), [
    ['IFn', 0, null],
    ['IFn/-invoke', 2, (_s, x) => ['sp-var', x]]
  ], true);
  assert.deepEqual(c.apply(spVar, c.vector(7)), ['sp-var', 7]);
  const spVarCopy = c.withMeta(spVar, c.arrayMap(c.keyword(null, 's'), 2));
  assert.deepEqual(c.apply(spVarCopy, c.vector(8)), ['sp-var', 8]);
  const spMf = rt.extendInstance(c.withMeta(f, null), [
    ['IFn', 0, null],
    ['IFn/-invoke', 2, (_s, x) => ['sp-mf', x]]
  ], true);
  assert.deepEqual(c.apply(spMf, c.vector(9)), ['sp-mf', 9]);

  // Custom cljs$lang$applyTo on a Var is respected rather than unwrapped.
  const customVar = c.withMeta(vHeld, null);
  customVar.cljs$lang$applyTo = args => ['custom', c.first(args)];
  customVar.cljs$lang$maxFixedArity = 0;
  const lzCustom = makeCountedLazy(10);
  assert.deepEqual(c.apply(customVar, lzCustom.seq), ['custom', 0]);

  // extend-type Var IFn in an isolated runtime copy is NOT bypassed; non-IFn extend-type still unwraps.
  const rtExt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  const vExt = rtExt.makeVar(() => f, rtExt.symbol('demo', 'e'), null);
  rtExt.extendType(rtExt.core.Var, [['ICounted', 0, null], ['ICounted/-count', 1, () => 42]]);
  const lzNonIfn = makeCountedLazy(10);
  assert.deepEqual(rtExt.core.apply(vExt, 1, 2, lzNonIfn.seq), [1, 2, 0]);
  rtExt.extendType(rtExt.core.Var, [['IFn', 0, null], ['IFn/-invoke', 2, (_s, x) => ['ext-var', x]]]);
  assert.deepEqual(rtExt.core.apply(vExt, rtExt.core.vector(5)), ['ext-var', 5]);

  // Var and MetaFn wrapping a host JS function keep `this === null` for <= 20 args
  // across fast path, fast-to-slow fallthrough (lazy seq), and argc > 5 applySlow,
  // and `this === fn` for > 20 args (matching metadata-var-host-arity).
  const hostFn = function () { return [arguments.length, this]; };
  const vHost = rt.makeVar(() => hostFn, c.symbol('demo', 'host'), null);
  const mfHost = c.withMeta(hostFn, c.arrayMap(c.keyword(null, 'h'), 1));
  const lazyTwo = () => makeFiniteLazy([1, 2]).seq;
  for (const w of [vHost, mfHost]) {
    assert.deepEqual(c.apply(w, c.vector(1, 2)), [2, null]);
    assert.deepEqual(c.apply(w, lazyTwo()), [2, null]);
    assert.deepEqual(c.apply(w, 1, 2, 3, 4, lazyTwo()), [6, null]);
    const wide = c.apply(w, c.vector(...Array.from({length: 25}, (_, i) => i)));
    assert.equal(wide[0], 25);
    assert.equal(wide[1], hostFn);
  }
  assert.deepEqual(c.apply(hostFn, c.vector(1, 2)), [2, hostFn]);
  assert.deepEqual(c.apply(hostFn, lazyTwo()), [2, hostFn]);

  // Dialect rule: set! during tail realization does not redirect in-flight apply.
  let tailRedefRoot = makeVariadic(1, (a, xs) => ['old', a, c.first(xs)]);
  const tailRedefNew = makeVariadic(1, (a, xs) => ['new', a, c.first(xs)]);
  const vTailRedef = rt.makeVar(() => tailRedefRoot, c.symbol('demo', 'tail-redef'), null);
  const mutatingTail = new c.LazySeq(null, () => { tailRedefRoot = tailRedefNew; return c.list(99); }, null, null);
  assert.deepEqual(c.apply(vTailRedef, 1, mutatingTail), ['old', 1, 99]);
  assert.deepEqual(c.apply(vTailRedef, 1, c.vector(88)), ['new', 1, 88]);

  // Non-callable non-nil Var throws TypeError (pin error type only, not message text).
  const vNonCallable = rt.makeVar(() => 5, c.symbol('demo', 'non-callable'), null);
  assert.throws(() => c.apply(vNonCallable, c.vector(1)), TypeError);
  assert.throws(() => c.apply(vNonCallable, lazyTwo()), TypeError);

  console.log('var_metafn_lazy_apply_tails');
}

{
  // light-cljs-1223: VarCell[varRoot] / varDeref / kindHooks.varDeref semantics:
  // strict this === null for custom getters and called roots, falsy/nullish roots,
  // warm-then-late extend-type Var IDeref / IFn and specify!, with-meta copy,
  // meta/pr-str/equality/21+ args/lazy apply.
  const loadFresh = () => (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));

  // 1. Custom new Var(getter, ...) preserves strict this === null on deref, call, apply, isMacro, and 21+ args.
  const rt = loadFresh();
  const c = rt.core;
  const getterThis = [];
  const strictRoot = function () { 'use strict'; return [this === null, arguments.length, arguments[0], arguments[arguments.length - 1]]; };
  strictRoot.cljs$lang$macro = true;
  const customGetter = function () { 'use strict'; getterThis.push(this === null); return strictRoot; };
  const sym = rt.symbol('demo', 'strict');
  const vCustom = new c.Var(customGetter, sym, c.arrayMap(c.keyword(null, 'a'), 1));
  assert.equal(c.deref(vCustom), strictRoot);
  assert.deepEqual(vCustom.call({bad: 1}, 10, 20), [true, 2, 10, 20]);
  assert.deepEqual(vCustom.cljs$core$IFn$_invoke$arity$2(30, 40), [true, 2, 30, 40]);
  const a25 = Array.from({length: 25}, (_, i) => i + 1);
  assert.deepEqual(vCustom.call(null, ...a25), [true, 25, 1, 25]);
  assert.deepEqual(c.apply(vCustom, c.vector(7, 8)), [true, 2, 7, 8]);
  assert.equal(vCustom.isMacro(), true);
  assert.equal(getterThis.length, 6);
  assert.equal(getterThis.every(Boolean), true);

  // 2. Nullish and falsy roots via definitionVar and new Var.
  for (const [label, val] of [['null', null], ['undef', undefined], ['false', false], ['zero', 0], ['empty', '']]) {
    const vd = rt.definitionVar(() => val, rt.symbol('demo', label));
    const vc = new c.Var(() => val, rt.symbol('demo', label), null);
    assert.strictEqual(c.deref(vd), val, 'definitionVar ' + label);
    assert.strictEqual(c.deref(vc), val, 'Var ' + label);
  }

  // 3. Late extend-type Var IDeref after Vars exist and deref site is warm.
  const rtDeref = loadFresh();
  const cd = rtDeref.core;
  const add1 = x => x + 1;
  const vdWarm = rtDeref.definitionVar(() => add1, rtDeref.symbol('demo', 'add1'));
  let sum = 0;
  for (let i = 0; i < 500; i++) sum += cd.deref(vdWarm).call(null, 1);
  assert.equal(sum, 1000);
  rtDeref.extendType(cd.Var, [['IDeref', 0, null], ['IDeref/-deref', 1, () => 'late-deref']]);
  assert.equal(cd.deref(vdWarm), 'late-deref');
  assert.equal(vdWarm.call(null, 5), 6);

  // 4. Late extend-type Var IFn after Vars exist and call/apply sites are warm.
  const rtIfn = loadFresh();
  const ci = rtIfn.core;
  const viWarm = rtIfn.definitionVar(() => add1, rtIfn.symbol('demo', 'add1'));
  let isum = 0;
  for (let i = 0; i < 500; i++) isum += viWarm.call(null, 1) + ci.apply(viWarm, ci.vector(1));
  assert.equal(isum, 2000);
  rtIfn.extendType(ci.Var, [['IFn', 0, null], ['IFn/-invoke', 2, (_s, x) => x + 100]]);
  assert.equal(viWarm.call(null, 5), 105);
  assert.equal(ci.apply(viWarm, ci.vector(5)), 105);
  assert.equal(ci.deref(viWarm).call(null, 5), 6);

  // 5. Late specify! IDeref and IFn on existing Vars after warm calls, plus with-meta copy.
  const rtSp = loadFresh();
  const cs = rtSp.core;
  const vSp1 = rtSp.definitionVar(() => add1, rtSp.symbol('demo', 'sp1'));
  const vSp2 = rtSp.definitionVar(() => add1, rtSp.symbol('demo', 'sp2'));
  for (let i = 0; i < 200; i++) {
    assert.equal(vSp1.call(null, 1), 2);
    assert.equal(cs.deref(vSp2).call(null, 1), 2);
  }
  rtSp.extendInstance(vSp1, [['IFn', 0, null], ['IFn/-invoke', 2, (_s, x) => x + 200]], true);
  rtSp.extendInstance(vSp2, [['IDeref', 0, null], ['IDeref/-deref', 1, () => 'sp-deref']], true);
  assert.equal(vSp1.call(null, 5), 205);
  assert.equal(cs.apply(vSp1, cs.vector(5)), 205);
  assert.equal(cs.deref(vSp2), 'sp-deref');
  const vSp1Copy = cs.withMeta(vSp1, cs.arrayMap(cs.keyword(null, 'm'), 9));
  assert.equal(vSp1Copy.call(null, 5), 205);
  assert.equal(cs.apply(vSp1Copy, cs.vector(5)), 205);
  assert.equal(cs.get(cs.meta(vSp1Copy), cs.keyword(null, 'm')), 9);
  assert.equal(cs.equal(vSp1, vSp1Copy), true);
  assert.equal(cs.hash(vSp1), cs.hash(vSp1Copy));
  assert.equal(cs.prStr(vSp1Copy), "#'demo/sp1");

  console.log('var_fast_deref_and_late_extensions');
}

// light-cljs-1227: vectorFromArray seeds hash$LKEY in the VectorCell constructor
{
  const rt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  const c = rt.core;
  const smallPlain = rt.vectorFromArray([1, 2]);
  assert.equal(smallPlain.__hash, null);
  const expectedSmall = c.hash(smallPlain);
  const smallSeeded = rt.vectorFromArray([1, 2], expectedSmall);
  assert.equal(smallSeeded.__hash, expectedSmall);
  assert.equal(c.hash(smallSeeded), expectedSmall);
  assert.equal(c.equal(smallPlain, smallSeeded), true);
  assert.deepEqual(Object.keys(smallSeeded), Object.keys(smallPlain));

  const bigItems = Array.from({length: 40}, (_, i) => i);
  const bigPlain = rt.vectorFromArray(bigItems);
  assert.equal(bigPlain.__hash, null);
  const expectedBig = c.hash(bigPlain);
  const bigSeeded = rt.vectorFromArray(bigItems, expectedBig);
  assert.equal(bigSeeded.__hash, expectedBig);
  assert.equal(c.hash(bigSeeded), expectedBig);
  assert.equal(c.equal(bigPlain, bigSeeded), true);
  assert.deepEqual(Object.keys(bigSeeded), Object.keys(bigPlain));

  console.log('vector_from_array_upfront_hash');
}

// light-cljs-1227: UUIDCell accessors live on uuidPrototype rather than per-instance defineProperties
{
  const rt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  const c = rt.core;
  const u1 = c.uuid('550E8400-E29B-41D4-A716-446655440000');
  const u2 = c.uuid('550e8400-e29b-41d4-a716-446655440000');
  assert.equal(Object.hasOwn(u1, 'uuid'), false);
  assert.equal(Object.hasOwn(u1, '__hash'), false);
  assert.deepEqual(Object.keys(u1), ['uuid$LKEY', 'hash$LKEY']);
  const forInKeys = [];
  for (const k in u1) forInKeys.push(k);
  assert.deepEqual(forInKeys, ['uuid$LKEY', 'hash$LKEY', 'cljs$lang$cell$$LKEY', 'cljs$lang$kind$$LKEY', 'toString', 'toJSON']);
  assert.deepEqual(c.jsKeys(u1), forInKeys);
  assert.equal(forInKeys.includes('uuid'), false);
  assert.equal(forInKeys.includes('__hash'), false);
  assert.equal(JSON.stringify(u1), '{}');
  assert.equal(u1.uuid, '550e8400-e29b-41d4-a716-446655440000');
  assert.equal(u1.__hash, null);
  assert.equal(c.equal(u1, u2), true);
  assert.throws(() => { 'use strict'; u1.uuid = 'other'; }, TypeError);
  u1.__hash = 74;
  assert.equal(u1.__hash, 74);
  assert.equal(c.hash(u1), 74);
  u1.__hash = null;
  assert.equal(c.hash(u1), c.hash(u1.uuid));
  assert.equal(u1.__hash, c.hash(u1.uuid));
  const forged = Object.create(c.UUID.prototype);
  assert.equal(c.isUuid(forged), false);
  assert.equal(forged.uuid, undefined);
  assert.equal(forged.__hash, undefined);

  console.log('uuid_prototype_accessors');
}

// light-cljs-1236: lazy sequence tails in `apply` on variadic IFn (`reify`,
// `deftype`, `defrecord`, `extend-type` host class, `specify!`) and `MultiFn`.
{
  const rt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  const c = rt.core;

  const makeCountedLazy = limit => {
    let count = 0;
    const step = i => new c.LazySeq(null, () => {
      if (++count > limit) throw new Error('over-realized: ' + count);
      return c.cons(i, step(i + 1));
    }, null, null);
    return { seq: step(0), count: () => count };
  };

  const makeFiniteLazy = items => {
    let count = 0;
    const step = idx => new c.LazySeq(null, () => {
      if (idx >= items.length) return null;
      count++;
      return c.cons(items[idx], step(idx + 1));
    }, null, null);
    return { seq: step(0), count: () => count };
  };

  const makePlainVariadic = (fixed, delegate) => {
    const fn = function (...args) {
      return delegate(...args.slice(0, fixed), args.length > fixed ? c.list(...args.slice(fixed)) : null);
    };
    fn.cljs$core$IFn$_invoke$arity$variadic = delegate;
    fn.cljs$lang$maxFixedArity = fixed;
    fn.cljs$lang$applyTo = rt.fnApplyTo(delegate, fixed);
    return fn;
  };

  const makeMethodVariadic = (userFixed, delegate) => {
    const fn = function (...args) {
      return delegate.call(this, ...args.slice(0, userFixed + 1), args.length > userFixed + 1 ? c.list(...args.slice(userFixed + 1)) : null);
    };
    fn.cljs$core$IFn$_invoke$arity$variadic = delegate;
    fn.cljs$lang$maxFixedArity = userFixed + 1;
    fn.cljs$lang$applyTo = rt.fnApplyTo(delegate, userFixed + 1);
    return fn;
  };

  const plainRef = makePlainVariadic(2, (a, b, xs) => [a, b, c.first(xs)]);
  const ref2 = makeCountedLazy(10);
  c.apply(plainRef, 10, 20, ref2.seq);
  const ref0 = makeCountedLazy(10);
  c.apply(plainRef, ref0.seq);
  const ref25 = makeCountedLazy(10);
  c.apply(plainRef, ...Array.from({length: 25}, (_, i) => i), ref25.seq);

  const varMethod2 = makeMethodVariadic(2, function (self, a, b, xs) {
    return [this === self, self.tag, a, b, c.first(xs)];
  });
  const fixed1 = function (self, a) { return ['one', this === self, self.tag, a]; };
  const fixed3 = function (self, a, b, d) { return ['three', this === self, self.tag, a, b, d]; };

  // 1. makeReify (variadic-only and overloaded)
  const rVar = rt.makeReify([['IFn', 0, null], ['IFn/-invoke', 5, varMethod2, varMethod2, 3]]);
  rVar.tag = 'reify';
  const rOver = rt.makeReify([
    ['IFn', 0, null],
    ['IFn/-invoke', 2, fixed1, fixed1],
    ['IFn/-invoke', 4, fixed3, fixed3],
    ['IFn/-invoke', 5, varMethod2, varMethod2, 3]
  ]);
  rOver.tag = 'reify-over';

  // 2. deftype and defrecord via makeType
  const DtType = rt.makeType(['tag'], [['IFn', 0, null], ['IFn/-invoke', 5, varMethod2, varMethod2, 3]], false, null, 'demo/Dt', null, function (tag) { this.tag = tag; });
  const dt = new DtType('dt');
  const RecType = rt.makeType(['tag'], [['IFn', 0, null], ['IFn/-invoke', 5, varMethod2, varMethod2, 3]], true, null, 'demo/Rec', null, function (tag) { this.tag = tag; this.__meta = null; this.__extmap = null; this.__hash = null; });
  const rec = new RecType('rec');

  // 3. extendType on a host JS class
  class HostClass { constructor(tag) { this.tag = tag; } }
  rt.extendType(HostClass, [['IFn', 0, null], ['IFn/-invoke', 5, varMethod2, varMethod2, 3]]);
  const host = new HostClass('host');

  // 4. specify! (extendInstance)
  const sp = rt.extendInstance({tag: 'sp'}, [['IFn', 0, null], ['IFn/-invoke', 5, varMethod2, varMethod2, 3]], true);

  // 5. Var and MetaFn wrappers around variadic IFn
  const vDt = rt.makeVar(() => dt, c.symbol('demo', 'dt'), null);
  const mfDt = c.withMeta(vDt, c.arrayMap(c.keyword(null, 'm'), 1));

  for (const [target, tag] of [
    [rVar, 'reify'], [dt, 'dt'], [rec, 'rec'], [host, 'host'], [sp, 'sp'], [vDt, 'dt'], [mfDt, 'dt']
  ]) {
    const lz2 = makeCountedLazy(10);
    assert.deepEqual(c.apply(target, 10, 20, lz2.seq), [true, tag, 10, 20, 0]);
    assert.equal(lz2.count(), ref2.count());
    const lz0 = makeCountedLazy(10);
    assert.deepEqual(c.apply(target, lz0.seq), [true, tag, 0, 1, 2]);
    assert.equal(lz0.count(), ref0.count());
    const lz25 = makeCountedLazy(10);
    assert.deepEqual(c.apply(target, ...Array.from({length: 25}, (_, i) => i), lz25.seq), [true, tag, 0, 1, 2]);
    assert.equal(lz25.count(), ref25.count());
    assert.deepEqual(c.apply(target, 10, 20, [30, 40]), [true, tag, 10, 20, 30]);
    assert.deepEqual(c.apply(target, 10, 20, null), [true, tag, 10, 20, null]);
  }

  // Overloaded IFn: fixed arities (1 and 3) win, arity 0 throws Invalid arity: 0, 4+ is lazy
  assert.throws(() => c.apply(rOver, makeFiniteLazy([]).seq), /Invalid arity: 0$/);
  assert.deepEqual(c.apply(rOver, makeFiniteLazy([7]).seq), ['one', true, 'reify-over', 7]);
  assert.deepEqual(c.apply(rOver, makeFiniteLazy([7, 8]).seq), [true, 'reify-over', 7, 8, null]);
  assert.deepEqual(c.apply(rOver, makeFiniteLazy([7, 8, 9]).seq), ['three', true, 'reify-over', 7, 8, 9]);
  assert.deepEqual(c.apply(rOver, 7, makeFiniteLazy([8, 9]).seq), ['three', true, 'reify-over', 7, 8, 9]);
  assert.deepEqual(c.apply(rOver, 7, 8, makeFiniteLazy([9]).seq), ['three', true, 'reify-over', 7, 8, 9]);
  const lzOver = makeCountedLazy(10);
  assert.deepEqual(c.apply(rOver, 7, 8, lzOver.seq), [true, 'reify-over', 7, 8, 0]);
  assert.ok(lzOver.count() < 6);
  const lzOver0 = makeCountedLazy(10);
  assert.deepEqual(c.apply(rOver, lzOver0.seq), [true, 'reify-over', 0, 1, 2]);
  assert.ok(lzOver0.count() < 8);

  // Own keys of reify (makeReify & rt.reify), defrecord, and specify! target must match master
  // (no lazy$ / applyLazy property added onto instances or user objects; it lives on .call).
  const hasApplyLazy = obj => Object.getOwnPropertyNames(obj).some(k => k.includes('applyLazy') || k.startsWith('lazy$'));
  assert.equal(hasApplyLazy(rVar), false);
  assert.equal(hasApplyLazy(rOver), false);
  assert.equal(hasApplyLazy(rec), false);
  assert.equal(hasApplyLazy(dt), false);
  assert.equal(hasApplyLazy(sp), false);
  assert.equal(hasApplyLazy(HostClass.prototype), false);
  assert.equal(hasApplyLazy(c.MultiFn.prototype), false);
  const compiledReify = rt.reify('own-key-site', ['x'], [42], () => [
    ['IFn', 0, null], ['IFn/-invoke', 5, varMethod2, varMethod2, 3]
  ]);
  assert.equal(hasApplyLazy(compiledReify), false);
  assert.equal(hasApplyLazy(Object.getPrototypeOf(compiledReify)), false);
  assert.deepEqual(Object.keys(sp), ['tag', 'cljs$core$IFn$_invoke$arity$4']);
  assert.deepEqual(
    Object.getOwnPropertyNames(sp).filter(k => !k.startsWith('cljs$core$IFn$$')),
    ['tag', 'call', 'apply', 'cljs$core$IFn$_invoke$arity$4']
  );
  assert.deepEqual(Object.keys(rec), [
    'tag', '__meta', '__extmap', '__hash',
    'cljs$lang$protocol_mask$partition0$$LKEY', 'cljs$lang$protocol_mask$partition1$$LKEY'
  ]);
  assert.deepEqual(Object.getOwnPropertyNames(rec), [
    'tag', '__meta', '__extmap', '__hash',
    'cljs$lang$protocol_mask$partition0$$LKEY', 'cljs$lang$protocol_mask$partition1$$LKEY'
  ]);
  assert.deepEqual(Object.keys(compiledReify), [
    'x', 'cljs$lang$protocol_mask$partition0$$LKEY', 'cljs$lang$protocol_mask$partition1$$LKEY'
  ]);
  assert.deepEqual(
    Object.getOwnPropertyNames(compiledReify).filter(k => !k.startsWith('meta$')),
    ['x', 'cljs$lang$protocol_mask$partition0$$LKEY', 'cljs$lang$protocol_mask$partition1$$LKEY']
  );

  // Receiver identity check (this === target) on every lazy path
  const makeSelfCheckVar = () => {
    let seen = null;
    const del = function (self, a, xs) { seen = [this, self]; return [this === self, a, c.first(xs)]; };
    return { fn: makeMethodVariadic(1, del), seen: () => seen };
  };
  const scReify = makeSelfCheckVar();
  const scR = rt.makeReify([['IFn', 0, null], ['IFn/-invoke', 4, scReify.fn, scReify.fn, 2]]);
  const scDt = makeSelfCheckVar();
  const ScDtType = rt.makeType([], [['IFn', 0, null], ['IFn/-invoke', 4, scDt.fn, scDt.fn, 2]], false, null, 'demo/ScDt', null, function () {});
  const scD = new ScDtType();
  const scRec = makeSelfCheckVar();
  const ScRecType = rt.makeType([], [['IFn', 0, null], ['IFn/-invoke', 4, scRec.fn, scRec.fn, 2]], true, null, 'demo/ScRec', null, function () { this.__meta = null; this.__extmap = null; this.__hash = null; });
  const scRc = new ScRecType();
  const scHost = makeSelfCheckVar();
  class ScHost { }
  rt.extendType(ScHost, [['IFn', 0, null], ['IFn/-invoke', 4, scHost.fn, scHost.fn, 2]]);
  const scH = new ScHost();
  const scSp = makeSelfCheckVar();
  const scS = rt.extendInstance({k: 1}, [['IFn', 0, null], ['IFn/-invoke', 4, scSp.fn, scSp.fn, 2]], true);
  for (const [obj, tracker] of [[scR, scReify], [scD, scDt], [scRc, scRec], [scH, scHost], [scS, scSp]]) {
    const lz = makeCountedLazy(10);
    assert.deepEqual(c.apply(obj, 7, lz.seq), [true, 7, 0]);
    assert.strictEqual(tracker.seen()[0], obj);
    assert.strictEqual(tracker.seen()[1], obj);
  }

  // Falsy and undefined returns from variadic IFn do not fall through to toArray
  const falsyVar = makeMethodVariadic(1, (_s, k, _xs) => k);
  const rFalsy = rt.makeReify([['IFn', 0, null], ['IFn/-invoke', 4, falsyVar, falsyVar, 2]]);
  for (const val of [undefined, null, false, 0, '']) {
    const lz = makeCountedLazy(10);
    assert.strictEqual(c.apply(rFalsy, val, lz.seq), val);
    assert.ok(lz.count() < 5);
  }

  // Manual non-installMethods object with a plain variadic fn as .call falls through safely
  const manual = { call: makePlainVariadic(1, (a, xs) => ['manual', a, c.first(xs)]) };
  assert.deepEqual(c.apply(manual, makeFiniteLazy([1, 2]).seq), ['manual', manual, 1]);

  // Custom cljs$lang$applyTo on a variadic IFn is respected
  const customIfn = rt.makeReify([['IFn', 0, null], ['IFn/-invoke', 5, varMethod2, varMethod2, 3]]);
  customIfn.cljs$lang$applyTo = args => ['custom-ifn', c.first(args)];
  customIfn.cljs$lang$maxFixedArity = 0;
  const lzCust = makeCountedLazy(10);
  assert.deepEqual(c.apply(customIfn, lzCust.seq), ['custom-ifn', 0]);

  // MultiFn: lazy dispatch + lazy method + default + Var wrapper + falsy return
  const disp = makePlainVariadic(1, (a, _xs) => a);
  const mK = makePlainVariadic(1, (a, xs) => ['k', a, c.first(xs)]);
  const mDef = makePlainVariadic(1, (a, xs) => ['def', a, c.first(xs)]);
  const mFalsy = makePlainVariadic(1, (a, _xs) => a === 'u' ? undefined : a);
  const mf = new c.MultiFn(c.symbol('demo', 'm'), disp, c.keyword(null, 'default'),
    c.atom(c.makeHierarchy()), c.atom(c.arrayMap()), c.atom(c.arrayMap()), c.atom(c.arrayMap()), c.atom(null));
  c.addMethod(mf, 'k', mK);
  c.addMethod(mf, c.keyword(null, 'default'), mDef);
  c.addMethod(mf, false, mFalsy);
  c.addMethod(mf, 'u', mFalsy);
  const vMf = rt.makeVar(() => mf, c.symbol('demo', 'mf'), null);
  for (const target of [mf, vMf]) {
    const lzM = makeCountedLazy(10);
    assert.deepEqual(c.apply(target, 'k', lzM.seq), ['k', 'k', 0]);
    assert.ok(lzM.count() < 5);
    const lzD = makeCountedLazy(10);
    assert.deepEqual(c.apply(target, 'other', lzD.seq), ['def', 'other', 0]);
    assert.ok(lzD.count() < 5);
    const lzF = makeCountedLazy(10);
    assert.strictEqual(c.apply(target, false, lzF.seq), false);
    const lzU = makeCountedLazy(10);
    assert.strictEqual(c.apply(target, 'u', lzU.seq), undefined);
    const lz25 = makeCountedLazy(10);
    assert.deepEqual(c.apply(target, 'k', ...Array.from({length: 24}, (_, i) => i), lz25.seq), ['k', 'k', 0]);
    assert.ok(lz25.count() < 5);
  }

  // MultiFn on bounded Range/Repeat/Cycle/Iterate sequences that throw if over-realized
  const boomTail = () => new c.LazySeq(null, () => { throw new Error('over-realized'); }, null, null);
  const boundedRange = () => c.concat(c.range(0, 5), boomTail());
  const boundedChunkedRange = () => c.mapSeq(x => { if (x >= 40) throw new Error('over-realized'); return x; }, c.range());
  const boundedRepeat = v => c.concat(c.repeat(5, v), boomTail());
  const boundedCycle = () => c.cycle(c.cons(10, c.cons(20, c.cons(30, boomTail()))));
  const boundedIterate = () => c.iterate(x => { if (x >= 105) throw new Error('over-realized'); return x + 1; }, 100);
  assert.deepEqual(c.apply(mf, 'k', boundedRange()), ['k', 'k', 0]);
  assert.deepEqual(c.apply(mf, 'k', boundedChunkedRange()), ['k', 'k', 0]);
  assert.deepEqual(c.apply(mf, 'k', boundedRepeat('rep')), ['k', 'k', 'rep']);
  assert.deepEqual(c.apply(mf, 'k', boundedCycle()), ['k', 'k', 10]);
  assert.deepEqual(c.apply(mf, 'k', boundedIterate()), ['k', 'k', 100]);

  // Fixed-dispatch MultiFn with finite lazy tail works cleanly via fallthrough
  const mfFix = new c.MultiFn(c.symbol('demo', 'mfix'), (a, b, d) => a, c.keyword(null, 'default'),
    c.atom(c.makeHierarchy()), c.atom(c.arrayMap()), c.atom(c.arrayMap()), c.atom(c.arrayMap()), c.atom(null));
  c.addMethod(mfFix, 'k', (a, b, d) => ['fix', a, b, d]);
  assert.deepEqual(c.apply(mfFix, makeFiniteLazy(['k', 2, 3]).seq), ['fix', 'k', 2, 3]);

  // MultiFn cache invalidation after defmethod/derive/remove-method/prefer-method following apply dispatch
  const hRef = c.atom(c.makeHierarchy());
  const mfInv = new c.MultiFn(c.symbol('demo', 'minv'), disp, c.keyword(null, 'default'),
    hRef, c.atom(c.arrayMap()), c.atom(c.arrayMap()), c.atom(c.arrayMap()), c.atom(null));
  const kA = c.keyword(null, 'a'), kB = c.keyword(null, 'b'), kChild = c.keyword(null, 'child'), kDef = c.keyword(null, 'default');
  c.addMethod(mfInv, kDef, makePlainVariadic(1, (d, xs) => ['def', d, c.first(xs)]));
  c.addMethod(mfInv, kA, makePlainVariadic(1, (d, xs) => ['a1', d, c.first(xs)]));
  // Warm cache on kA and kChild via apply with bounded Range tail
  assert.deepEqual(c.apply(mfInv, kA, boundedRange()), ['a1', kA, 0]);
  assert.deepEqual(c.apply(mfInv, kChild, boundedRange()), ['def', kChild, 0]);
  // defmethod replacement invalidates cache
  c.addMethod(mfInv, kA, makePlainVariadic(1, (d, xs) => ['a2', d, c.first(xs)]));
  assert.deepEqual(c.apply(mfInv, kA, boundedRange()), ['a2', kA, 0]);
  // derive invalidates cache
  c.swap(hRef, h => c.derive(h, kChild, kA));
  assert.deepEqual(c.apply(mfInv, kChild, boundedRange()), ['a2', kChild, 0]);
  // prefer-method invalidates cache when ambiguous hierarchy arises
  c.addMethod(mfInv, kB, makePlainVariadic(1, (d, xs) => ['b1', d, c.first(xs)]));
  c.swap(hRef, h => c.derive(h, kChild, kB));
  c.preferMethod(mfInv, kB, kA);
  assert.deepEqual(c.apply(mfInv, kChild, boundedRange()), ['b1', kChild, 0]);
  // remove-method invalidates cache
  c.removeMethod(mfInv, kB);
  assert.deepEqual(c.apply(mfInv, kChild, boundedRange()), ['a2', kChild, 0]);
  c.removeMethod(mfInv, kA);
  assert.deepEqual(c.apply(mfInv, kChild, boundedRange()), ['def', kChild, 0]);

  // Slow path with invalidated fast-path flags (hostExt.seq) still stays lazy
  const rtSlow = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  rtSlow.extendType('string', [['ISeqable', 0, null], ['ISeqable/-seq', 1, s => rtSlow.core.seq(s)]]);
  const slowVar = function (...args) {
    return slowDel.call(this, ...args.slice(0, 2), args.length > 2 ? rtSlow.core.list(...args.slice(2)) : null);
  };
  const slowDel = function (self, a, xs) { return [this === self, a, rtSlow.core.first(xs)]; };
  slowVar.cljs$core$IFn$_invoke$arity$variadic = slowDel;
  slowVar.cljs$lang$maxFixedArity = 2;
  slowVar.cljs$lang$applyTo = rtSlow.fnApplyTo(slowDel, 2);
  const rSlow = rtSlow.makeReify([['IFn', 0, null], ['IFn/-invoke', 4, slowVar, slowVar, 2]]);
  let slowCnt = 0;
  const slowStep = i => new rtSlow.core.LazySeq(null, () => {
    if (++slowCnt > 10) throw new Error('over-realized');
    return rtSlow.core.cons(i, slowStep(i + 1));
  }, null, null);
  assert.deepEqual(rtSlow.core.apply(rSlow, 9, slowStep(0)), [true, 9, 0]);
  assert.ok(slowCnt < 5);

  console.log('lazy_variadic_ifn_and_multifn_apply');
}

// light-cljs-1240: apply with >20 arguments (and <=20 on specify! Var/MetaFn)
// passes the IFn value as both `self` (first arg) and JS `this` for every
// tail kind, leading count, and wrapper, without altering plain/fixed/host semantics.
{
  const rt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  const c = rt.core;

  const makeMethodVariadic = (userFixed, delegate) => {
    const fn = function (...args) {
      return delegate.call(this, ...args.slice(0, userFixed + 1), args.length > userFixed + 1 ? c.list(...args.slice(userFixed + 1)) : null);
    };
    fn.cljs$core$IFn$_invoke$arity$variadic = delegate;
    fn.cljs$lang$maxFixedArity = userFixed + 1;
    fn.cljs$lang$applyTo = rt.fnApplyTo(delegate, userFixed + 1);
    return fn;
  };

  const makeBoundedFiniteLazy = items => {
    let count = 0;
    const step = idx => new c.LazySeq(null, () => {
      if (idx >= items.length) return null;
      if (++count > items.length + 1) throw new Error('over-realized');
      return c.cons(items[idx], step(idx + 1));
    }, null, null);
    return { seq: step(0), count: () => count };
  };

  const varMethod2 = makeMethodVariadic(2, function (self, a, b, xs) {
    return [this === self, self ? self.tag : null, a, b, c.count(xs)];
  });
  const fixed1 = function (self, a) { return ['f1', this === self, self ? self.tag : null, a]; };
  const fixed3 = function (self, a, b, d) { return ['f3', this === self, self ? self.tag : null, a, b, d]; };

  const rVar = rt.makeReify([['IFn', 0, null], ['IFn/-invoke', 5, varMethod2, varMethod2, 3]]);
  rVar.tag = 'reify';
  const rVarMeta = c.withMeta(rVar, c.arrayMap(c.keyword(null, 'm'), 1));
  rVarMeta.tag = 'reify-meta';
  const rOver = rt.makeReify([
    ['IFn', 0, null],
    ['IFn/-invoke', 2, fixed1, fixed1],
    ['IFn/-invoke', 4, fixed3, fixed3],
    ['IFn/-invoke', 5, varMethod2, varMethod2, 3]
  ]);
  rOver.tag = 'reify-over';

  const DtType = rt.makeType(['tag'], [['IFn', 0, null], ['IFn/-invoke', 5, varMethod2, varMethod2, 3]], false, null, 'demo/Dt1240', null, function (tag) { this.tag = tag; });
  const dt = new DtType('dt');
  const RecType = rt.makeType(['tag'], [['IFn', 0, null], ['IFn/-invoke', 5, varMethod2, varMethod2, 3]], true, null, 'demo/Rec1240', null, function (tag) { this.tag = tag; this.__meta = null; this.__extmap = null; this.__hash = null; });
  const rec = new RecType('rec');
  const recMeta = c.withMeta(rec, c.arrayMap(c.keyword(null, 'm'), 1));

  class HostVar1240 { constructor(tag) { this.tag = tag; } }
  rt.extendType(HostVar1240, [['IFn', 0, null], ['IFn/-invoke', 5, varMethod2, varMethod2, 3]]);
  const host = new HostVar1240('host');

  class HostFixed1240 { constructor(tag) { this.tag = tag; } }
  rt.extendType(HostFixed1240, [['IFn', 0, null], ['IFn/-invoke', 2, fixed1, fixed1]]);
  const hostFixed = new HostFixed1240('host-fix');

  const sp = rt.extendInstance({tag: 'sp'}, [['IFn', 0, null], ['IFn/-invoke', 5, varMethod2, varMethod2, 3]], true);
  const spVar = rt.extendInstance(rt.makeVar(() => () => 0, c.symbol('demo', 'spv1240'), null), [['IFn', 0, null], ['IFn/-invoke', 5, varMethod2, varMethod2, 3]], true);
  spVar.tag = 'sp-var';
  const spMf = rt.extendInstance(c.withMeta(function () {}, c.arrayMap(c.keyword(null, 'm'), 1)), [['IFn', 0, null], ['IFn/-invoke', 5, varMethod2, varMethod2, 3]], true);
  spMf.tag = 'sp-mf';

  const vDt = rt.makeVar(() => dt, c.symbol('demo', 'dt1240'), null);
  const mfDt = c.withMeta(vDt, c.arrayMap(c.keyword(null, 'm'), 1));

  const arr30 = Array.from({length: 30}, (_, i) => i);
  const v30 = c.vector(...arr30);
  const v35 = c.vector(...Array.from({length: 35}, (_, i) => i));
  const sv30 = c.subvec(v35, 2, 32);
  const l30 = c.list(...arr30);
  const ix30 = c.seq(arr30);
  const leadCounts = [0, 1, 2, 3, 4, 5, 20, 21, 25];

  const tails = [
    ['vec3', () => c.vector(10, 11, 12), 3, 10, 11],
    ['vec30', () => v30, 30, 0, 1],
    ['vec35', () => v35, 35, 0, 1],
    ['subvec30', () => sv30, 30, 2, 3],
    ['list3', () => c.list(10, 11, 12), 3, 10, 11],
    ['list30', () => l30, 30, 0, 1],
    ['arr30', () => arr30.slice(), 30, 0, 1],
    ['ix30', () => ix30, 30, 0, 1],
    ['lazy30', () => makeBoundedFiniteLazy(arr30).seq, 30, 0, 1],
    ['nil', () => null, 0, 0, 1],
    ['empty', () => c.emptyList, 0, 0, 1],
  ];

  for (const [name, target, tag] of [
    ['rVar', rVar, 'reify'],
    ['rVarMeta', rVarMeta, 'reify-meta'],
    ['rOver', rOver, 'reify-over'],
    ['dt', dt, 'dt'],
    ['rec', rec, 'rec'],
    ['recMeta', recMeta, 'rec'],
    ['host', host, 'host'],
    ['sp', sp, 'sp'],
    ['spVar', spVar, 'sp-var'],
    ['spMf', spMf, 'sp-mf'],
    ['vDt', vDt, 'dt'],
    ['mfDt', mfDt, 'dt'],
  ]) {
    for (const [tailName, mkTail, tailLen, t0, t1] of tails) {
      for (const lc of leadCounts) {
        const total = lc + tailLen;
        if (total < 2) continue;
        if (name === 'rOver' && total === 3) {
          const lead = Array.from({length: lc}, (_, i) => i);
          const expected = lc === 0 ? ['f3', true, tag, t0, t1, 12] : ['f3', true, tag, 0, 1, 2];
          assert.deepEqual(c.apply(target, ...lead, mkTail()), expected, `${name}/${tailName}/lc=${lc}`);
          continue;
        }
        const lead = Array.from({length: lc}, (_, i) => i);
        const ea = lc >= 1 ? 0 : t0;
        const eb = lc >= 2 ? 1 : (lc === 1 ? t0 : t1);
        assert.deepEqual(
          c.apply(target, ...lead, mkTail()),
          [true, tag, ea, eb, total - 2],
          `${name}/${tailName}/lc=${lc}`
        );
      }
    }
  }

  // Unchanged Invalid arity: N on overloaded IFn and single-fixed host class
  assert.throws(() => c.apply(rOver, null), /Invalid arity: 0$/);
  assert.throws(() => c.apply(hostFixed, v30), /Invalid arity: 30$/);
  assert.throws(() => c.apply(hostFixed, 1, 2, null), /Invalid arity: 2$/);
  assert.deepEqual(c.apply(hostFixed, c.vector(7)), ['f1', true, 'host-fix', 7]);

  // Unchanged plain function, Var root, MetaFn root, bound fn, Math.max, and method taken from object
  const strictPlain = (() => {
    'use strict';
    return function strictPlain(...args) {
      return [this === null, this === strictPlain, args.length, args[0], args[args.length - 1]];
    };
  })();
  const vPlain = rt.makeVar(() => strictPlain, c.symbol('demo', 'plain1240'), null);
  const mfPlain = c.withMeta(strictPlain, c.arrayMap(c.keyword(null, 'm'), 1));
  assert.deepEqual(c.apply(vPlain, c.vector(1, 2, 3)), [true, false, 3, 1, 3]);
  assert.deepEqual(c.apply(mfPlain, c.vector(1, 2, 3)), [true, false, 3, 1, 3]);
  assert.deepEqual(c.apply(strictPlain, v30), [false, true, 30, 0, 29]);
  assert.deepEqual(c.apply(vPlain, v30), [false, true, 30, 0, 29]);
  assert.deepEqual(c.apply(mfPlain, v30), [false, true, 30, 0, 29]);
  const boundObj = { k: 99 };
  const boundFn = (function (...args) { return [this.k, args.length]; }).bind(boundObj);
  assert.deepEqual(c.apply(boundFn, v30), [99, 30]);
  assert.equal(c.apply(Math.max, v30), 29);
  const holder = (() => {
    'use strict';
    const obj = { m(...args) { return [this === obj, args.length]; } };
    return obj;
  })();
  const detached = holder.m;
  assert.deepEqual(c.apply(detached, v30), [false, 30]);

  console.log('variadic_ifn_apply_over_20_receiver');
}

// light-cljs-1237: IFn methods resolve across multi-level JS class prototype
// chains for single fixed, single variadic, overloaded fixed, overloaded
// variadic, nearest-wins overrides (both orders), late subclasses, and
// declarationTransaction rollback/redo.
{
  const rt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  const c = rt.core;
  const seqRange = n => Array.from({length: n}, (_, i) => i + 1);
  const makeVarMethod = (fixedUserArgs, delegate) => {
    const fn = function (self, ...args) {
      const fixed = args.slice(0, fixedUserArgs);
      while (fixed.length < fixedUserArgs) fixed.push(undefined);
      const rest = args.length > fixedUserArgs ? c.list(...args.slice(fixedUserArgs)) : null;
      return delegate.call(this, self, ...fixed, rest);
    };
    fn.cljs$core$IFn$_invoke$arity$variadic = delegate;
    fn.cljs$lang$maxFixedArity = fixedUserArgs + 1;
    fn.cljs$lang$applyTo = rt.fnApplyTo(delegate, fixedUserArgs + 1);
    return fn;
  };

  class Base { constructor(v) { this.v = v; } }
  class Sub1 extends Base {}
  class Sub2 extends Sub1 {}
  class Sub3 extends Sub2 {}
  const baseTx = rt.declarationTransaction(() => rt.extendType(Base, [
    ['IFn', 0, null],
    ['IFn/-invoke', 2, function (self, x) { return ['b1', this === self, self.v, x]; }],
    ['IFn/-invoke', 3, function (self, x, y) { return ['b2', this === self, self.v, x, y]; }]
  ]), true);

  for (const inst of [new Base(1), new Sub1(2), new Sub2(3), new Sub3(4)]) {
    assert.equal(c.isIFn(inst), true);
    assert.equal(c.satisfies(c.IFn, inst), true);
    assert.equal(c.implements(c.IFn, inst), true);
    assert.deepEqual(inst.call(null, 9), ['b1', true, inst.v, 9]);
    assert.deepEqual(inst.call(null, 9, 10), ['b2', true, inst.v, 9, 10]);
    assert.throws(() => inst.call(null), /Invalid arity: 0$/);
    assert.throws(() => inst.call(null, 1, 2, 3), /Invalid arity: 3$/);
    assert.deepEqual(c.invokeProtocol(inst, 9), ['b1', true, inst.v, 9]);
    assert.deepEqual(c.invokeProtocol(inst, 9, 10), ['b2', true, inst.v, 9, 10]);
    assert.throws(() => c.invokeProtocol(inst), /Invalid arity: 0$/);
    assert.deepEqual(c.apply(inst, c.vector(9)), ['b1', true, inst.v, 9]);
    assert.deepEqual(c.apply(inst, c.vector(9, 10)), ['b2', true, inst.v, 9, 10]);
    assert.throws(() => c.apply(inst, c.vector(1, 2, 3)), /Invalid arity: 3$/);
  }

  // Late subclass created after extend-type.
  class LateSub extends Sub2 {}
  const ls = new LateSub(5);
  assert.deepEqual(ls.call(null, 7), ['b1', true, 5, 7]);
  assert.deepEqual(c.invokeProtocol(ls, 7, 8), ['b2', true, 5, 7, 8]);

  // Nearest wins on Sub1 (single fixed arity 1), inherited by Sub2/Sub3,
  // via per-prototype guarded arity slots (no null shadows written to Sub1.prototype);
  // rollback restores Base's IFn cleanly.
  const subKeys0 = Object.getOwnPropertyNames(Sub1.prototype);
  const subTx = rt.declarationTransaction(() => rt.extendType(Sub1, [
    ['IFn', 0, null],
    ['IFn/-invoke', 2, function (self, x) { return ['s1', this === self, self.v, x]; }]
  ]), true);
  const subAdded = Object.getOwnPropertyNames(Sub1.prototype).filter(k => !subKeys0.includes(k)).sort();
  assert.deepEqual(subAdded, ['apply', 'call', 'cljs$core$IFn$$LKEY', 'cljs$core$IFn$_invoke$arity$1', 'ifn$LKEY']);
  assert.equal(Object.prototype.hasOwnProperty.call(Sub1.prototype, 'cljs$core$IFn$_invoke$arity$2'), false);
  assert.equal(Object.getOwnPropertyDescriptor(Sub1.prototype, 'ifn$LKEY').enumerable, false);
  const forInKeys = obj => { const ks = []; for (const k in obj) ks.push(k); return ks; };
  const isArityErr = n => err => !(err instanceof TypeError) && err.message === `Invalid arity: ${n}`;
  for (const inst of [new Sub1(10), new Sub2(20), new Sub3(30)]) {
    assert.equal(c.isIFn(inst), true);
    assert.equal(c.isFn(inst), false);
    assert.deepEqual(inst.call(null, 9), ['s1', true, inst.v, 9]);
    assert.throws(() => inst.call(null, 9, 10), isArityErr(2));
    assert.deepEqual(c.invokeProtocol(inst, 9), ['s1', true, inst.v, 9]);
    assert.throws(() => c.invokeProtocol(inst, 9, 10), isArityErr(2));
    assert.deepEqual(c.apply(inst, c.vector(9)), ['s1', true, inst.v, 9]);
    assert.throws(() => c.apply(inst, c.vector(9, 10)), isArityErr(2));
    assert.throws(() => c.apply(inst, c.list(9, 10)), isArityErr(2));
    assert.throws(() => c.apply(inst, new c.LazySeq(null, () => c.list(9, 10), null, null)), isArityErr(2));
    assert.equal(Object.keys(inst).includes('cljs$core$IFn$_invoke$arity$2'), false);
    assert.equal(Object.keys(inst).includes('ifn$LKEY'), false);
    assert.equal(forInKeys(inst).includes('ifn$LKEY'), false);
    assert.equal(forInKeys(inst).includes('call'), false);
    assert.equal(JSON.stringify(inst).includes('cljs$core$IFn$_invoke$arity$2'), false);
    assert.equal(JSON.stringify(inst).includes('ifn$LKEY'), false);
    assert.equal(c.prStr(inst).includes('cljs$core$IFn$_invoke$arity$2'), false);
    assert.equal(c.prStr(inst).includes('ifn$LKEY'), false);
  }
  assert.equal(Object.keys(Sub1.prototype).includes('cljs$core$IFn$_invoke$arity$2'), false);
  assert.equal(Object.keys(Sub1.prototype).includes('ifn$LKEY'), false);
  // A later extension of Sub1 that adds arity 2 installs it, and rolling it back
  // restores the single-arity Sub1 extension cleanly.
  const subAdd2Tx = rt.declarationTransaction(() => rt.extendType(Sub1, [
    ['IFn', 0, null],
    ['IFn/-invoke', 2, function (self, x) { return ['s1b', this === self, self.v, x]; }],
    ['IFn/-invoke', 3, function (self, x, y) { return ['s2b', this === self, self.v, x, y]; }]
  ]), true);
  for (const inst of [new Sub1(10), new Sub2(20), new Sub3(30)]) {
    assert.deepEqual(inst.call(null, 9, 10), ['s2b', true, inst.v, 9, 10]);
    assert.deepEqual(c.invokeProtocol(inst, 9, 10), ['s2b', true, inst.v, 9, 10]);
    assert.deepEqual(c.apply(inst, c.vector(9, 10)), ['s2b', true, inst.v, 9, 10]);
    assert.deepEqual(c.apply(inst, c.list(9, 10)), ['s2b', true, inst.v, 9, 10]);
  }
  rt.applyDeclarationPatches(subAdd2Tx.patches, false);
  assert.equal(Object.prototype.hasOwnProperty.call(Sub1.prototype, 'cljs$core$IFn$_invoke$arity$2'), false);
  assert.throws(() => c.apply(new Sub3(30), c.vector(9, 10)), isArityErr(2));
  rt.applyDeclarationPatches(subTx.patches, false);
  assert.equal(Object.getOwnPropertyNames(Sub1.prototype).length, subKeys0.length);
  assert.deepEqual(new Sub3(30).call(null, 9, 10), ['b2', true, 30, 9, 10]);
  assert.deepEqual(c.apply(new Sub3(30), c.vector(9, 10)), ['b2', true, 30, 9, 10]);
  rt.applyDeclarationPatches(subTx.patches, true);
  assert.throws(() => c.apply(new Sub3(30), c.vector(9, 10)), isArityErr(2));

  // Full rollback of Base restores non-callable behaviour on Base and LateSub.
  rt.applyDeclarationPatches(subTx.patches, false);
  rt.applyDeclarationPatches(baseTx.patches, false);
  assert.equal(c.isIFn(new Sub3(4)), false);
  assert.throws(() => c.invokeProtocol(new Sub3(4), 1), /No protocol method IFn\/-invoke defined for this value/);
  rt.applyDeclarationPatches(baseTx.patches, true);
  assert.deepEqual(c.invokeProtocol(new Sub3(4), 9), ['b1', true, 4, 9]);

  // Single variadic and overloaded variadic across 3 subclass levels.
  class VBase { constructor(v) { this.v = v; } }
  class VSub1 extends VBase {}
  class VSub2 extends VSub1 {}
  class VSub3 extends VSub2 {}
  const vFn = makeVarMethod(1, function (_s, a, xs) { return ['v', this.v, a, c.count(xs), c.last(xs)]; });
  rt.extendType(VBase, [
    ['IFn', 0, null],
    ['IFn/-invoke', 2, function (self, a) { return ['v1', this === self, self.v, a]; }],
    ['IFn/-invoke', 4, vFn, vFn, 2]
  ]);
  const vs3 = new VSub3(99);
  assert.throws(() => vs3.call(null), /Invalid arity: 0$/);
  assert.deepEqual(vs3.call(null, 1), ['v1', true, 99, 1]);
  assert.deepEqual(vs3.call(null, 1, 2, 3), ['v', 99, 1, 2, 3]);
  assert.deepEqual(c.invokeProtocol(vs3, 1, 2, 3), ['v', 99, 1, 2, 3]);
  assert.deepEqual(c.apply(vs3, c.range(1, 26)), ['v', 99, 1, 24, 25]);

  // Null-prototype, non-callable values, and the three value-Proxy cases
  // (over an extended instance, over a plain object, and revoked) match master
  // without invoking a value-Proxy get trap with the internal IFn table key.
  assert.equal(c.isIFn(Object.create(null)), false);
  assert.equal(c.isIFn({}), false);
  assert.equal(c.isIFn(42), false);
  assert.equal(c.isIFn(null), false);
  let symbolGets = 0;
  const wildcardProxy = new Proxy({}, { get(_t, k) { if (typeof k === 'symbol') { symbolGets++; return () => 1; } return undefined; } });
  assert.equal(c.isIFn(wildcardProxy), false);
  assert.equal(symbolGets, 0);

  const extProxyGets = [];
  const extProxy = new Proxy(new Base(7), {
    get(t, k, r) { extProxyGets.push(String(k)); return Reflect.get(t, k, r); }
  });
  assert.equal(c.isIFn(extProxy), true);
  assert.equal(extProxyGets.some(k => k.includes('ifn')), false);
  assert.deepEqual(extProxy.call(null, 9), ['b1', true, 7, 9]);
  assert.deepEqual(c.invokeProtocol(extProxy, 9, 10), ['b2', true, 7, 9, 10]);
  assert.deepEqual(c.apply(extProxy, c.vector(9)), ['b1', true, 7, 9]);

  const plainProxyGets = [];
  const plainProxy = new Proxy({}, {
    get(t, k, r) { plainProxyGets.push(String(k)); return Reflect.get(t, k, r); }
  });
  assert.equal(c.isIFn(plainProxy), false);
  assert.equal(plainProxyGets.some(k => k.includes('ifn')), false);

  const revocable = Proxy.revocable({}, {});
  revocable.revoke();
  assert.throws(() => c.isIFn(revocable.proxy), TypeError);

  // specify! on an extended class instance writes ONLY the 4 defined IFn slots
  // (exact match with master: no null shadows, no ifn$LKEY, shared ifnPrototype.call)
  // and apply reaches the specify! arity via Base.prototype's guarded arity$2.
  const spBase = new Base(12);
  const spBaseKeys0 = Object.getOwnPropertyNames(spBase);
  rt.extendInstance(spBase, [
    ['IFn', 0, null],
    ['IFn/-invoke', 2, (_s, x) => ['sp-base', x]]
  ], true);
  const spBaseAdded = Object.getOwnPropertyNames(spBase).filter(k => !spBaseKeys0.includes(k)).sort();
  assert.deepEqual(spBaseAdded, ['apply', 'call', 'cljs$core$IFn$$LKEY', 'cljs$core$IFn$_invoke$arity$1']);
  assert.equal(Object.keys(spBase).includes('cljs$core$IFn$_invoke$arity$2'), false);
  assert.equal(forInKeys(spBase).includes('ifn$LKEY'), false);
  assert.equal(JSON.stringify(spBase).includes('cljs$core$IFn$_invoke$arity$2'), false);
  assert.equal(c.prStr(spBase).includes('cljs$core$IFn$_invoke$arity$2'), false);
  assert.equal(Object.prototype.hasOwnProperty.call(spBase, 'ifn$LKEY'), false);
  assert.deepEqual(spBase.call(null, 1, 2), ['sp-base', 1]);
  assert.deepEqual(c.apply(spBase, c.vector(1, 2)), ['sp-base', 1]);
  // Shared ifnPrototype.call identity across specify! and makeReify values (same as master).
  const spPlainA = rt.extendInstance({}, [['IFn', 0, null], ['IFn/-invoke', 2, (_s, x) => x]], true);
  const mrA = rt.makeReify([['IFn', 0, null], ['IFn/-invoke', 2, (_s, x) => x]]);
  assert.equal(spBase.call, spPlainA.call);
  assert.equal(spPlainA.call, mrA.call);
  assert.notEqual(spBase.call, Base.prototype.call);

  // specify! on a vector writes only the 4 defined IFn slots (never ifn$LKEY on
  // the existing vector cell), and withMeta preserves IFn dispatch.
  const spVar = rt.extendInstance(rt.makeVar(() => (x => x), rt.symbol('demo', 'sv'), null), [
    ['IFn', 0, null],
    ['IFn/-invoke', 2, (_s, x) => ['spv', x]]
  ], true);
  const spVarMeta = c.withMeta(spVar, c.arrayMap(c.keyword(null, 'm'), 1));
  assert.deepEqual(spVarMeta.call(null, 5), ['spv', 5]);
  assert.deepEqual(c.invokeProtocol(spVarMeta, 5), ['spv', 5]);

  const rawVec = c.vector(1, 2);
  const vecKeys0 = Object.getOwnPropertyNames(rawVec);
  const spVec = rt.extendInstance(rawVec, [
    ['IFn', 0, null],
    ['IFn/-invoke', 2, (_s, x) => ['spvec', x]]
  ], true);
  const vecAdded = Object.getOwnPropertyNames(spVec).filter(k => !vecKeys0.includes(k));
  assert.equal(vecAdded.length, 4);
  assert.equal(vecAdded.some(k => k.includes('ifn')), false);
  const spVecMeta = c.withMeta(spVec, c.arrayMap(c.keyword(null, 'm'), 2));
  assert.deepEqual(spVecMeta.call(null, 6), ['spvec', 6]);
  assert.deepEqual(c.invokeProtocol(spVecMeta, 6), ['spvec', 6]);

  // Extending Object adds only 4 own keys (no cljs$core$IFn$_invoke$arity$N
  // slots on Object.prototype) and Array adds only 5 own keys (no 22 shadow
  // slots), specify! on plain objects/arrays still adds only 4 own keys, apply
  // on plain fns/maps/sets/vectors still dispatches to themselves, and rollback
  // restores Object.prototype and Array.prototype cleanly.
  const objKeys0 = Object.getOwnPropertyNames(Object.prototype);
  const objTx = rt.declarationTransaction(() => rt.extendType(Object, [
    ['IFn', 0, null],
    ['IFn/-invoke', 2, (_s, x) => ['obj', x]]
  ]), true);
  const objAdded = Object.getOwnPropertyNames(Object.prototype).filter(k => !objKeys0.includes(k)).sort();
  assert.deepEqual(objAdded, ['apply', 'call', 'cljs$core$IFn$$LKEY', 'ifn$LKEY']);
  assert.equal(Object.keys(Object.prototype).includes('ifn$LKEY'), false);
  assert.equal(forInKeys({}).includes('ifn$LKEY'), false);
  assert.equal('cljs$core$IFn$_invoke$arity$1' in {}, false);
  assert.equal('cljs$core$IFn$_invoke$arity$5' in {}, false);
  assert.deepEqual(c.invokeProtocol(new Error('e'), 9), ['obj', 9]);
  assert.deepEqual(c.apply(new Error('e'), c.vector(9)), ['obj', 9]);
  assert.equal(c.isIFn(42), true);
  assert.deepEqual((42).call(42, 9), ['obj', 9]);
  assert.deepEqual(c.invokeProtocol(42, 9), ['obj', 9]);
  assert.deepEqual(c.apply(42, c.vector(9)), ['obj', 9]);
  assert.equal(c.isIFn('hi'), true);
  assert.deepEqual('hi'.call('hi', 9), ['obj', 9]);
  assert.deepEqual(c.invokeProtocol('hi', 9), ['obj', 9]);
  assert.deepEqual(c.apply('hi', c.vector(9)), ['obj', 9]);
  assert.equal(c.invokeProtocol(x => x + 1, 9), 10);
  const kwA = c.keyword(null, 'a');
  assert.equal(c.apply(c.vector(10, 20), c.vector(0)), 10);
  assert.equal(c.apply(c.vector(10, 20), c.list(0)), 10);
  assert.equal(c.invokeProtocol(c.vector(10, 20), 0), 10);
  assert.equal(c.apply(c.arrayMap(kwA, 1), c.vector(kwA)), 1);
  assert.equal(c.apply(c.arrayMap(kwA, 1), c.list(kwA)), 1);
  assert.equal(c.invokeProtocol(c.arrayMap(kwA, 1), kwA), 1);
  assert.equal(c.apply(c.set([kwA]), c.vector(kwA)), kwA);
  assert.equal(c.apply(c.set([kwA]), c.list(kwA)), kwA);
  assert.equal(c.invokeProtocol(c.set([kwA]), kwA), kwA);
  assert.equal(c.apply(x => x + 10, c.vector(0)), 10);
  assert.equal(c.apply(x => x + 10, c.list(0)), 10);
  const plainSp = {};
  rt.extendInstance(plainSp, [['IFn', 0, null], ['IFn/-invoke', 2, (_s, x) => ['po', x]]], true);
  assert.equal(Object.getOwnPropertyNames(plainSp).length, 4);
  rt.applyDeclarationPatches(objTx.patches, false);
  assert.equal(Object.getOwnPropertyNames(Object.prototype).length, objKeys0.length);

  // Reverse-order override (Sub extended before Base) and specify!-then-extendType
  // agree across call, -invoke, and apply with zero shadow writes to RevSub.prototype.
  class RevBase { constructor(v) { this.v = v; } }
  class RevSub extends RevBase {}
  rt.extendType(RevSub, [['IFn', 0, null], ['IFn/-invoke', 2, (s, x) => ['rs1', s.v, x]]]);
  const revBaseTx = rt.declarationTransaction(() => rt.extendType(RevBase, [
    ['IFn', 0, null],
    ['IFn/-invoke', 2, (s, x) => ['rb1', s.v, x]],
    ['IFn/-invoke', 3, (s, x, y) => ['rb2', s.v, x, y]]
  ]), true);
  assert.equal(Object.prototype.hasOwnProperty.call(RevSub.prototype, 'cljs$core$IFn$_invoke$arity$2'), false);
  assert.equal(Object.keys(RevSub.prototype).includes('cljs$core$IFn$_invoke$arity$2'), false);
  assert.deepEqual(c.apply(new RevSub(3), c.vector(9)), ['rs1', 3, 9]);
  assert.throws(() => c.apply(new RevSub(3), c.vector(9, 10)), isArityErr(2));
  assert.deepEqual(c.apply(new RevBase(3), c.vector(9, 10)), ['rb2', 3, 9, 10]);
  rt.applyDeclarationPatches(revBaseTx.patches, false);
  assert.equal(Object.prototype.hasOwnProperty.call(RevSub.prototype, 'cljs$core$IFn$_invoke$arity$2'), false);
  assert.equal(c.isIFn(new RevBase(3)), false);
  rt.applyDeclarationPatches(revBaseTx.patches, true);
  assert.throws(() => c.apply(new RevSub(3), c.vector(9, 10)), isArityErr(2));

  class SpFirst { constructor(v) { this.v = v; } }
  const sf = new SpFirst(4);
  rt.extendInstance(sf, [['IFn', 0, null], ['IFn/-invoke', 2, (s, x) => ['sf1', s.v, x]]], true);
  rt.extendType(SpFirst, [
    ['IFn', 0, null],
    ['IFn/-invoke', 2, (s, x) => ['spb1', s.v, x]],
    ['IFn/-invoke', 3, (s, x, y) => ['spb2', s.v, x, y]]
  ]);
  assert.deepEqual(c.apply(sf, c.vector(9, 10)), ['sf1', 4, 9]);
  assert.deepEqual(c.apply(new SpFirst(4), c.vector(9, 10)), ['spb2', 4, 9, 10]);

  // Cross-realm JS functions and JS functions with replaced own `.call` keep
  // using their `cljs$core$IFn$_invoke$arity$N` slots under apply
  // (directly, via Var, and via with-meta), both in a fresh runtime and after
  // reverse-order and js/Object IFn extensions.
  const vm = require('node:vm');
  const checkCustomCallFns = (targetRt) => {
    const tc = targetRt.core;
    const xFn = vm.runInNewContext('(function(x) { return x + 1; })');
    xFn.cljs$core$IFn$_invoke$arity$1 = x => x + 200;
    const xVar = targetRt.makeVar(() => xFn, targetRt.symbol('demo', 'xfn'), null);
    const xMeta = tc.withMeta(xFn, tc.arrayMap(tc.keyword(null, 'k'), 1));
    const rFn = x => x + 1;
    rFn.call = function (_s, x) { return x + 50; };
    rFn.cljs$core$IFn$_invoke$arity$1 = x => x + 300;
    const rVar = targetRt.makeVar(() => rFn, targetRt.symbol('demo', 'rfn'), null);
    const rMeta = tc.withMeta(rFn, tc.arrayMap(tc.keyword(null, 'k'), 2));
    for (const [f, expected] of [[xFn, 205], [xVar, 205], [xMeta, 205], [rFn, 305], [rVar, 305], [rMeta, 305]]) {
      assert.equal(tc.apply(f, tc.vector(5)), expected);
      assert.equal(tc.apply(f, tc.list(5)), expected);
    }
  };
  checkCustomCallFns(rt);
  {
    const freshSrc = fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8')
      .replace(/\$LKEY(?![\p{ID_Continue}$])/gu, '$xrlm1237')
      .replace(/"\$LHASH"/g, '"cccccccccccccccc"');
    const freshRt = vm.runInNewContext(freshSrc, {});
    checkCustomCallFns(freshRt);
  }

  // Null-prototype class extended with IFn (after another IFn class) must not
  // throw on prototype inspection, and subclasses of it work in both orders.
  {
    class PrevCls {}
    rt.extendType(PrevCls, [['IFn', 0, null], ['IFn/-invoke', 2, (_s, x) => ['prev', x]]]);
    function NullProtoFn(v) { this.v = v; }
    NullProtoFn.prototype = Object.create(null);
    rt.extendType(NullProtoFn, [
      ['Object/toString', 1, s => 'NP:' + s.v],
      ['IFn', 0, null],
      ['IFn/-invoke', 2, (s, x) => ['np1', s.v, x]],
      ['IFn/-invoke', 3, (s, x, y) => ['np2', s.v, x, y]]
    ]);
    function NullSub(v) { this.v = v; }
    NullSub.prototype = Object.create(NullProtoFn.prototype);
    const nf = new NullProtoFn(7), ns = new NullSub(8);
    assert.equal(nf.toString(), 'NP:7');
    assert.deepEqual(nf.call(null, 1), ['np1', 7, 1]);
    assert.deepEqual(c.apply(nf, c.vector(1, 2)), ['np2', 7, 1, 2]);
    assert.deepEqual(ns.call(null, 1), ['np1', 8, 1]);
    assert.deepEqual(c.apply(ns, c.vector(1, 2)), ['np2', 8, 1, 2]);
    rt.extendType(NullSub, [['IFn', 0, null], ['IFn/-invoke', 2, (s, x) => ['ns1', s.v, x]]]);
    assert.deepEqual(c.apply(ns, c.vector(1)), ['ns1', 8, 1]);
    assert.throws(() => c.apply(ns, c.vector(1, 2)), /Invalid arity: 2$/);
  }

  // Re-extending an IFn class dropping an arity installs a fresh call closure so
  // the dropped guarded arity slot defers to the new call; rollback restores both.
  {
    class ReloadCls { constructor(v) { this.v = v; } }
    rt.extendType(ReloadCls, [
      ['IFn', 0, null],
      ['IFn/-invoke', 2, (s, x) => ['r1', s.v, x]],
      ['IFn/-invoke', 3, (s, x, y) => ['r2', s.v, x, y]]
    ]);
    const rc = new ReloadCls(5);
    assert.deepEqual(c.apply(rc, c.vector(1, 2)), ['r2', 5, 1, 2]);
    const reTx = rt.declarationTransaction(() => rt.extendType(ReloadCls, [
      ['IFn', 0, null],
      ['IFn/-invoke', 2, (s, x) => ['r1b', s.v, x]]
    ]), true);
    assert.deepEqual(rc.call(null, 1), ['r1b', 5, 1]);
    assert.deepEqual(c.apply(rc, c.vector(1)), ['r1b', 5, 1]);
    assert.throws(() => rc.call(null, 1, 2), isArityErr(2));
    assert.throws(() => c.invokeProtocol(rc, 1, 2), isArityErr(2));
    assert.throws(() => c.apply(rc, c.vector(1, 2)), isArityErr(2));
    rt.applyDeclarationPatches(reTx.patches, false);
    assert.deepEqual(c.apply(rc, c.vector(1)), ['r1', 5, 1]);
    assert.deepEqual(c.apply(rc, c.vector(1, 2)), ['r2', 5, 1, 2]);
  }

  // Applying non-IFn objects throws a clean TypeError (not "(intermediate value)...").
  for (const [target, args] of [
    [{}, c.vector(1)],
    [Object.create(null), c.vector(1)],
    [{}, c.vector(1, 2, 3, 4, 5)],
    [{}, new c.LazySeq(null, () => c.list(1), null, null)]
  ]) {
    assert.throws(
      () => c.apply(target, args),
      err => err instanceof TypeError && !err.message.includes('intermediate value')
    );
  }

  const arrKeys0 = Object.getOwnPropertyNames(Array.prototype);
  const arrTx = rt.declarationTransaction(() => rt.extendType(Array, [
    ['IFn', 0, null],
    ['IFn/-invoke', 2, (_s, x) => ['arr', x]]
  ]), true);
  const arrAdded = Object.getOwnPropertyNames(Array.prototype).filter(k => !arrKeys0.includes(k)).sort();
  assert.deepEqual(arrAdded, ['apply', 'call', 'cljs$core$IFn$$LKEY', 'cljs$core$IFn$_invoke$arity$1', 'ifn$LKEY']);
  assert.equal('cljs$core$IFn$_invoke$arity$5' in [], false);
  const arrSp = [];
  const arrSpKeys0 = Object.getOwnPropertyNames(arrSp).length;
  rt.extendInstance(arrSp, [['IFn', 0, null], ['IFn/-invoke', 2, (_s, x) => ['pa', x]]], true);
  assert.equal(Object.getOwnPropertyNames(arrSp).length - arrSpKeys0, 4);
  rt.applyDeclarationPatches(arrTx.patches, false);
  assert.equal(Object.getOwnPropertyNames(Array.prototype).length, arrKeys0.length);

  const made = rt.makeIFn({1: (_s, x) => ['made', x]});
  const madeChild = Object.create(made);
  assert.deepEqual(made.call(null, 3), ['made', 3]);
  assert.deepEqual(madeChild.call(null, 4), ['made', 4]);
  assert.deepEqual(c.invokeProtocol(madeChild, 4), ['made', 4]);

  // Multi-arity specify! on subclass instance before ancestor extend-type (plus
  // arity$21 and rollback/redo) agrees across call, invokeProtocol, and apply.
  {
    class SpAnc { constructor(v) { this.v = v; } }
    class SpChild extends SpAnc {}
    const sc1 = new SpChild(11), sc2 = new SpChild(12);
    rt.extendInstance(sc1, [
      ['IFn', 0, null],
      ['IFn/-invoke', 2, (s, x) => ['sc1', s.v, x]],
      ['IFn/-invoke', 4, (s, x, y, z) => ['sc3', s.v, x, y, z]]
    ], true);
    rt.extendInstance(sc2, [
      ['IFn', 0, null],
      ['IFn/-invoke', 2, (s, x) => ['sc2-1', s.v, x]]
    ], true);
    const ancTx = rt.declarationTransaction(() => rt.extendType(SpAnc, [
      ['IFn', 0, null],
      ['IFn/-invoke', 2, (s, x) => ['anc1', s.v, x]],
      ['IFn/-invoke', 3, (s, x, y) => ['anc2', s.v, x, y]],
      ['IFn/-invoke', 22, (s, ...args) => ['anc21', s.v, args.length]]
    ]), true);
    assert.deepEqual(sc1.call(null, 9), ['sc1', 11, 9]);
    assert.throws(() => sc1.call(null, 9, 10), isArityErr(2));
    assert.throws(() => c.invokeProtocol(sc1, 9, 10), isArityErr(2));
    assert.throws(() => c.apply(sc1, c.vector(9, 10)), isArityErr(2));
    assert.throws(() => c.apply(sc1, c.list(9, 10)), isArityErr(2));
    assert.throws(() => c.apply(sc1, c.range(1, 26)), isArityErr(25));
    assert.deepEqual(sc2.call(null, 9, 10), ['sc2-1', 12, 9]);
    assert.deepEqual(c.invokeProtocol(sc2, 9, 10), ['sc2-1', 12, 9]);
    assert.deepEqual(c.apply(sc2, c.vector(9, 10)), ['sc2-1', 12, 9]);
    assert.deepEqual(c.apply(sc2, c.range(1, 26)), ['sc2-1', 12, 1]);
    assert.deepEqual(c.apply(new SpChild(13), c.vector(9, 10)), ['anc2', 13, 9, 10]);
    assert.deepEqual(c.apply(new SpChild(13), c.range(1, 26)), ['anc21', 13, 21]);
    // Re-extending SpAnc with a new arity 4 still keeps sc1/sc2 on their specify! call.
    const ancReTx = rt.declarationTransaction(() => rt.extendType(SpAnc, [
      ['IFn', 0, null],
      ['IFn/-invoke', 2, (s, x) => ['anc1b', s.v, x]],
      ['IFn/-invoke', 5, (s, a, b, d, e) => ['anc4', s.v, a, b, d, e]]
    ]), true);
    assert.throws(() => c.apply(sc1, c.vector(1, 2, 3, 4)), isArityErr(4));
    assert.deepEqual(c.apply(sc2, c.vector(1, 2, 3, 4)), ['sc2-1', 12, 1]);
    assert.deepEqual(c.apply(new SpChild(13), c.vector(1, 2, 3, 4)), ['anc4', 13, 1, 2, 3, 4]);
    rt.applyDeclarationPatches(ancReTx.patches, false);
    assert.deepEqual(c.apply(new SpChild(13), c.vector(9, 10)), ['anc2', 13, 9, 10]);
    assert.throws(() => c.apply(sc1, c.vector(9, 10)), isArityErr(2));
    rt.applyDeclarationPatches(ancTx.patches, false);
    assert.equal(c.isIFn(new SpChild(13)), false);
    assert.deepEqual(c.apply(sc2, c.vector(9, 10)), ['sc2-1', 12, 9]);
    rt.applyDeclarationPatches(ancTx.patches, true);
    assert.throws(() => c.apply(sc1, c.vector(9, 10)), isArityErr(2));
  }

  // Object.setPrototypeOf after IFn extension also agrees across call, -invoke,
  // and apply because Z.prototype's arity$2 checks this.call === callZ.
  {
    class Z {}
    class S {}
    rt.extendType(Z, [
      ['IFn', 0, null],
      ['IFn/-invoke', 2, () => 'z1'],
      ['IFn/-invoke', 3, () => 'z2']
    ]);
    rt.extendType(S, [
      ['IFn', 0, null],
      ['IFn/-invoke', 2, () => 's1']
    ]);
    Object.setPrototypeOf(S.prototype, Z.prototype);
    const s = new S();
    assert.throws(() => s.call(null, 1, 2), isArityErr(2));
    assert.throws(() => c.invokeProtocol(s, 1, 2), isArityErr(2));
    assert.throws(() => c.apply(s, c.vector(1, 2)), isArityErr(2));
    assert.equal(c.apply(s, c.vector(1)), 's1');
  }

  // All 6 extension orders of a 3-level chain A -> B -> C (plus child D and
  // instances created before any extension), two unrelated hierarchies,
  // subclasses of Map/Error/Function, Object.create chains, Proxy prototypes,
  // lazy-tail realization counts, and zero WeakRef/registry overhead.
  {
    const perms = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
    for (const order of perms) {
      class A { constructor(v) { this.v = v; } }
      class B extends A {}
      class C extends B {}
      class D extends C {}
      const preA = new A(1), preB = new B(2), preC = new C(3), preD = new D(4);
      const exts = [
        () => rt.extendType(A, [
          ['IFn', 0, null],
          ['IFn/-invoke', 2, (s, x) => ['a1', s.v, x]],
          ['IFn/-invoke', 3, (s, x, y) => ['a2', s.v, x, y]],
          ['IFn/-invoke', 4, (s, x, y, z) => ['a3', s.v, x, y, z]]
        ]),
        () => rt.extendType(B, [
          ['IFn', 0, null],
          ['IFn/-invoke', 2, (s, x) => ['b1', s.v, x]],
          ['IFn/-invoke', 3, (s, x, y) => ['b2', s.v, x, y]]
        ]),
        () => rt.extendType(C, [
          ['IFn', 0, null],
          ['IFn/-invoke', 2, (s, x) => ['c1', s.v, x]]
        ])
      ];
      for (const idx of order) exts[idx]();
      assert.deepEqual(c.apply(preA, c.vector(1, 2, 3)), ['a3', 1, 1, 2, 3]);
      assert.deepEqual(c.apply(preB, c.vector(1, 2)), ['b2', 2, 1, 2]);
      assert.throws(() => c.apply(preB, c.vector(1, 2, 3)), isArityErr(3));
      for (const inst of [preC, preD, new C(5), new D(6)]) {
        assert.equal(c.isIFn(inst), true);
        assert.equal(c.isFn(inst), false);
        assert.deepEqual(inst.call(null, 9), ['c1', inst.v, 9]);
        assert.deepEqual(c.invokeProtocol(inst, 9), ['c1', inst.v, 9]);
        assert.deepEqual(c.apply(inst, c.vector(9)), ['c1', inst.v, 9]);
        assert.throws(() => inst.call(null, 9, 10), isArityErr(2));
        assert.throws(() => c.invokeProtocol(inst, 9, 10), isArityErr(2));
        assert.throws(() => c.apply(inst, c.vector(9, 10)), isArityErr(2));
        assert.throws(() => c.apply(inst, c.list(9, 10)), isArityErr(2));
        assert.throws(() => c.apply(inst, c.vector(9, 10, 11)), isArityErr(3));
      }
    }

    // Two unrelated hierarchies stay independent.
    class H1Base { constructor(v) { this.v = v; } }
    class H1Sub extends H1Base {}
    class H2Base { constructor(v) { this.v = v; } }
    class H2Sub extends H2Base {}
    rt.extendType(H1Base, [['IFn', 0, null], ['IFn/-invoke', 2, (s, x) => ['h1', s.v, x]]]);
    rt.extendType(H2Base, [['IFn', 0, null], ['IFn/-invoke', 3, (s, x, y) => ['h2', s.v, x, y]]]);
    assert.deepEqual(c.apply(new H1Sub(1), c.vector(9)), ['h1', 1, 9]);
    assert.throws(() => c.apply(new H1Sub(1), c.vector(9, 10)), isArityErr(2));
    assert.deepEqual(c.apply(new H2Sub(2), c.vector(9, 10)), ['h2', 2, 9, 10]);
    assert.throws(() => c.apply(new H2Sub(2), c.vector(9)), isArityErr(1));

    // Subclasses of Map, Error, and Function (multi-level + override).
    class SubMap extends Map {}
    class SubMap2 extends SubMap {}
    const mapTx = rt.declarationTransaction(() => rt.extendType(Map, [
      ['IFn', 0, null],
      ['IFn/-invoke', 2, (m, k) => m.get(k)],
      ['IFn/-invoke', 3, (m, k, nf) => m.has(k) ? m.get(k) : nf]
    ]), true);
    const sm2 = new SubMap2([['k', 42]]);
    assert.equal(c.isIFn(sm2), true);
    assert.equal(c.isFn(sm2), false);
    assert.equal(sm2.call(null, 'k'), 42);
    assert.equal(c.invokeProtocol(sm2, 'missing', 99), 99);
    assert.equal(c.apply(sm2, c.vector('k')), 42);
    assert.throws(() => c.apply(sm2, c.vector()), isArityErr(0));
    rt.applyDeclarationPatches(mapTx.patches, false);

    class SubErr extends Error {}
    class SubErr2 extends SubErr {}
    const errTx = rt.declarationTransaction(() => rt.extendType(Error, [
      ['IFn', 0, null],
      ['IFn/-invoke', 2, (e, tag) => [tag, e.message]]
    ]), true);
    const se2 = new SubErr2('boom');
    assert.equal(c.isIFn(se2), true);
    assert.deepEqual(se2.call(null, 'e'), ['e', 'boom']);
    assert.deepEqual(c.invokeProtocol(se2, 'e'), ['e', 'boom']);
    assert.deepEqual(c.apply(se2, c.vector('e')), ['e', 'boom']);
    assert.throws(() => c.apply(se2, c.vector('e', 'extra')), isArityErr(2));
    rt.applyDeclarationPatches(errTx.patches, false);

    class SubFn extends Function {}
    class SubFn2 extends SubFn {}
    rt.extendType(SubFn, [
      ['IFn', 0, null],
      ['IFn/-invoke', 2, (f, x) => ['sf1', f.tag, x]],
      ['IFn/-invoke', 3, (f, x, y) => ['sf2', f.tag, x, y]]
    ]);
    const sf2 = new SubFn2('return 0');
    sf2.tag = 'fn2';
    assert.equal(c.isIFn(sf2), true);
    assert.equal(c.isFn(sf2), true);
    assert.deepEqual(sf2.call(null, 1), ['sf1', 'fn2', 1]);
    assert.deepEqual(c.invokeProtocol(sf2, 1, 2), ['sf2', 'fn2', 1, 2]);
    assert.deepEqual(c.apply(sf2, c.vector(1, 2)), ['sf2', 'fn2', 1, 2]);
    rt.extendType(SubFn2, [['IFn', 0, null], ['IFn/-invoke', 2, (f, x) => ['sf2-only', f.tag, x]]]);
    assert.deepEqual(c.apply(sf2, c.vector(1)), ['sf2-only', 'fn2', 1]);
    assert.throws(() => c.apply(sf2, c.vector(1, 2)), isArityErr(2));

    // Multi-level Object.create(proto) chain and Proxy prototypes (no crash, no hang).
    const o1 = Object.create(Base.prototype); o1.v = 77;
    const o2 = Object.create(o1);
    const o3 = Object.create(o2);
    assert.equal(c.isIFn(o3), true);
    assert.deepEqual(o3.call(null, 5), ['b1', true, 77, 5]);
    assert.deepEqual(c.invokeProtocol(o3, 5, 6), ['b2', true, 77, 5, 6]);
    assert.deepEqual(c.apply(o3, c.vector(5, 6)), ['b2', true, 77, 5, 6]);

    const transProtoProxy = new Proxy(Base.prototype, {});
    const fromTransProxy = Object.create(transProtoProxy); fromTransProxy.v = 88;
    assert.equal(c.isIFn(fromTransProxy), true);
    assert.deepEqual(fromTransProxy.call(null, 3), ['b1', true, 88, 3]);
    assert.deepEqual(c.apply(fromTransProxy, c.vector(3, 4)), ['b2', true, 88, 3, 4]);
    assert.equal(c.isIFn(Object.create(new Proxy({}, {}))), false);
    assert.equal(typeof c.isIFn(Object.create(new Proxy({}, { get() { return 1; } }))), 'boolean');
    function ProxyProtoCls() {}
    ProxyProtoCls.prototype = new Proxy({}, {});
    rt.extendType(ProxyProtoCls, [['IFn', 0, null], ['IFn/-invoke', 2, (_s, x) => ['pp', x]]]);
    assert.deepEqual(c.apply(new ProxyProtoCls(), c.vector(9)), ['pp', 9]);
    const nullGetProtoProxy = new Proxy({}, { getPrototypeOf() { return null; } });
    assert.equal(c.isIFn(nullGetProtoProxy), false);
    const infiniteProtoProxy = new Proxy({}, {
      getPrototypeOf() { return new Proxy({}, { get() { return undefined; } }); }
    });
    assert.equal(c.isIFn(infiniteProtoProxy), false);

    // Lazy-tail realization count on variadic subclass matches parent (only consumed prefix realized).
    let realized = 0;
    const makeLazy = (k, lim) => k >= lim ? null : new c.LazySeq(null, () => {
      realized++;
      return c.cons(k, makeLazy(k + 1, lim));
    }, null, null);
    class LazyVBase { constructor(v) { this.v = v; } }
    class LazyVSub extends LazyVBase {}
    const lvFn = makeVarMethod(1, function (_s, a, xs) { return [this.v, a, c.first(xs)]; });
    rt.extendType(LazyVBase, [['IFn', 0, null], ['IFn/-invoke', 3, lvFn, lvFn, 1]]);
    realized = 0;
    assert.deepEqual(c.apply(new LazyVSub(5), makeLazy(10, 1000)), [5, 10, 11]);
    assert.ok(realized <= 3, `expected lazy tail to realize <= 3 items, got ${realized}`);
  }

  // specify! on prototypes (including after extendType and Object.create(specified))
  // plus transaction rollback of extendType over a specify!-ed prototype.
  {
    class PB { constructor(v) { this.v = v; } }
    class PS extends PB {}
    class PS2 extends PS {}
    rt.extendType(PB, [['IFn', 0, null], ['IFn/-invoke', 2, (s, x) => ['pb-ext', s.v, x]]]);
    rt.extendInstance(PS.prototype, [['IFn', 0, null], ['IFn/-invoke', 2, (s, x) => ['ps-spec', s.v, x]]], true);
    assert.deepEqual(new PS(1).call(null, 9), ['ps-spec', 1, 9]);
    rt.extendInstance(PB.prototype, [['IFn', 0, null], ['IFn/-invoke', 2, (s, x) => ['pb-spec', s.v, x]]], true);
    assert.deepEqual(new PB(2).call(null, 8), ['pb-spec', 2, 8]);
    // Subclass PS2 inherits PB.prototype's updated ifn$LKEY when PS doesn't shadow it:
    class PBOnlySub extends PB {}
    assert.deepEqual(new PBOnlySub(3).call(null, 7), ['pb-spec', 3, 7]);
    // Transaction rollback of extendType over a specify!-ed prototype restores specify! dispatch.
    class PR { constructor(v) { this.v = v; } }
    rt.extendInstance(PR.prototype, [['IFn', 0, null], ['IFn/-invoke', 2, (s, x) => ['pr-spec', s.v, x]]], true);
    const tx = rt.declarationTransaction(() => rt.extendType(PR, [['IFn', 0, null], ['IFn/-invoke', 2, (s, x) => ['pr-ext', s.v, x]]]), true);
    assert.deepEqual(new PR(4).call(null, 6), ['pr-ext', 4, 6]);
    rt.applyDeclarationPatches(tx.patches, false);
    assert.deepEqual(new PR(4).call(null, 6), ['pr-spec', 4, 6]);
    rt.applyDeclarationPatches(tx.patches, true);
    assert.deepEqual(new PR(4).call(null, 6), ['pr-ext', 4, 6]);
    // Object.create of a specify!-ed plain object works for direct call and ifn?.
    const spProto = rt.extendInstance({v: 5}, [['IFn', 0, null], ['IFn/-invoke', 2, (s, x) => ['sp-p', s.v, x]]], true);
    const spChild = Object.create(spProto);
    assert.equal(c.isIFn(spChild), true);
    assert.deepEqual(spChild.call(null, 10), ['sp-p', 5, 10]);
    assert.deepEqual(c.apply(spChild, c.vector(10)), ['sp-p', 5, 10]);
  }

  // Regression: zero WeakRefs created for specify!, makeReify, or subclass extendType,
  // and linear O(N) extension for 2,000 subclasses under one extended ancestor.
  {
    const baseSrc = fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8');
    let weakRefCreated = 0;
    const realm = vm.createContext({});
    const NativeWeakRef = vm.runInContext('WeakRef', realm);
    realm.WeakRef = function TrackedWeakRef(target) {
      weakRefCreated++;
      return new NativeWeakRef(target);
    };
    const prt = vm.runInContext(baseSrc, realm);

    const SpecBox = vm.runInContext('(class SpecBox { constructor(v) { this.v = v; } })', realm);
    weakRefCreated = 0;
    let firstSp = null, lastSp = null;
    for (let i = 0; i < 2000; i++) {
      lastSp = prt.extendInstance(new SpecBox(i), [['IFn', 0, null], ['IFn/-invoke', 2, (s, x) => s.v + x]], true);
      if (!firstSp) firstSp = lastSp;
    }
    assert.equal(weakRefCreated, 0);
    assert.equal(firstSp.call, lastSp.call);

    let firstR = null, lastR = null;
    for (let i = 0; i < 2000; i++) {
      lastR = prt.makeReify([['IFn', 0, null], ['IFn/-invoke', 2, (_s, x) => x + i]]);
      if (!firstR) firstR = lastR;
    }
    assert.equal(weakRefCreated, 0);
    assert.equal(firstR.call, lastR.call);
    assert.equal(firstR.call, firstSp.call);
    assert.equal(lastR.call(null, 5), 2004);

    const Anc = vm.runInContext('(class Anc { constructor(v) { this.v = v; } })', realm);
    prt.extendType(Anc, [['IFn', 0, null], ['IFn/-invoke', 2, (s, x) => s.v + x], ['IFn/-invoke', 3, (s, x, y) => s.v + x + y]]);
    const makeSub = vm.runInContext('(A => class extends A {})', realm);
    for (let i = 0; i < 2000; i++) {
      const Sub = makeSub(Anc);
      prt.extendType(Sub, [['IFn', 0, null], ['IFn/-invoke', 2, (s, x) => s.v + x]]);
    }
    assert.equal(weakRefCreated, 0);
  }
  console.log('ifn_subclass_prototype_chain');
}

// Regression tests for re-frame-200k runtime fast paths & protocol invalidation:
// 1) Amortized O(1) PersistentQueue (QueueCell front/rear lists, branching persistence,
//    reversals, with-meta, count, peek, first, seq).
// 2) VectorCell.copy fast path + invalidation on extend-type IWithMeta/IMeta & specify!.
// 3) seqReduceFrom on ChunkedCons (ArrayChunk), ListCell, ConsCell + reduced + invalidation.
// 4) Small vectors in every, get-in, assoc-in, update-in + ISeqable invalidation.
// 5) predicateCombination (some-fn / every-pred) and lazy predicate sequences.
{
  const loadFresh = () => (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  // 1) Amortized O(1) PersistentQueue
  {
    const rt = loadFresh(), c = rt.core;
    let q = c.PersistentQueue.EMPTY;
    assert.equal(c.count(q), 0);
    assert.equal(c.peek(q), null);
    assert.equal(c.seq(q), null);
    assert.equal(c.count(c.pop(q)), 0);
    // Push 200 items, branch at 100, pop across multiple front/rear reversals
    let mid = null;
    for (let i = 0; i < 200; i++) {
      q = c.conj(q, i);
      if (i === 99) mid = q;
    }
    assert.equal(c.count(q), 200);
    assert.equal(c.count(mid), 100);
    assert.equal(c.peek(q), 0);
    assert.equal(c.first(q), 0);
    const qMeta = c.withMeta(q, c.hashMap('tag', 1));
    assert.equal(c.get(c.meta(qMeta), 'tag'), 1);
    assert.equal(c.get(c.meta(c.pop(qMeta)), 'tag'), 1);
    assert.equal(c.get(c.meta(c.conj(qMeta, 200)), 'tag'), 1);
    // Pop 150 items from q, verifying FIFO order and that mid/q remain intact
    let cur = q;
    for (let i = 0; i < 150; i++) {
      assert.equal(c.peek(cur), i);
      assert.equal(c.count(cur), 200 - i);
      cur = c.pop(cur);
    }
    assert.equal(c.count(cur), 50);
    assert.equal(c.peek(cur), 150);
    // Interleaved conj + pop across reversal boundary
    cur = c.conj(c.conj(cur, 200), 201);
    const restArr = c.toArray(cur);
    assert.equal(restArr.length, 52);
    assert.equal(restArr[0], 150);
    assert.equal(restArr[49], 199);
    assert.equal(restArr[50], 200);
    assert.equal(restArr[51], 201);
    // Original snapshots untouched (structural sharing)
    assert.equal(c.count(q), 200);
    assert.equal(c.peek(q), 0);
    assert.equal(c.count(mid), 100);
    assert.equal(c.toArray(mid)[99], 99);
    // Pop all remaining to empty
    while (c.count(cur) > 0) cur = c.pop(cur);
    assert.equal(c.peek(cur), null);
    assert.equal(c.seq(cur), null);
    assert.equal(c.count(c.pop(cur)), 0);
  }
  // 2) VectorCell.copy fast path + IWithMeta / IMeta / specify! invalidation
  {
    const rt = loadFresh(), c = rt.core;
    const v = c.vector(1, 2, 3);
    const m = c.hashMap('k', 42);
    const vm = c.withMeta(v, m);
    assert.equal(c.equal(vm, v), true);
    assert.equal(c.meta(vm), m);
    assert.equal(c.withMeta(vm, m), vm); // same meta returns identical vector
    assert.equal(c.meta(v), null);
    // specify! invalidates fast path on that instance
    const sp = rt.extendInstance(c.vector(7, 8), [
      ['IWithMeta', 0, null],
      ['IWithMeta/-with-meta', 2, (_s, meta) => ['spec-wm', meta]],
    ], true);
    assert.deepEqual(c.withMeta(sp, m), ['spec-wm', m]);
    // extend-type PersistentVector IWithMeta invalidates fast path globally
    rt.extendType(c.PersistentVector, [
      ['IWithMeta', 0, null],
      ['IWithMeta/-with-meta', 2, (_s, meta) => ['ext-wm', meta]],
    ]);
    assert.deepEqual(c.withMeta(c.vector(9), m), ['ext-wm', m]);
  }
  // 3) seqReduceFrom on ChunkedCons, ListCell, ConsCell + reduced + invalidation
  {
    const rt = loadFresh(), c = rt.core;
    // ChunkedCons via (map inc [0..99])
    const chunked = c.mapSeq(x => x + 1, c.vec(Array.from({length: 100}, (_, i) => i)));
    assert.equal(c.reduce((a, b) => a + b, 0, chunked), 5050);
    // Early termination with reduced inside ChunkedCons
    assert.equal(c.reduce((a, b) => b === 10 ? c.reduced(a) : a + b, 0, chunked), 45);
    // ListCell & ConsCell
    assert.equal(c.reduce((a, b) => a + b, 0, c.list(1, 2, 3, 4)), 10);
    assert.equal(c.reduce((a, b) => a + b, 0, c.cons(10, c.list(1, 2))), 13);
    // Chunk traversal honors an extended count.
    rt.extendType(c.ArrayChunk, [
      ['ICounted', 0, null],
      ['ICounted/-count', 1, _s => 1],
    ]);
    const ch2 = c.chunkCons(c.arrayChunk([10, 20, 30]), null);
    assert.equal(c.reduce((a, b) => a + b, 0, ch2), 10);
  }
  // 4) Small vectors in every, getIn, assocIn, updateIn + ISeqable invalidation
  {
    const rt = loadFresh(), c = rt.core;
    assert.equal(c.every(x => x > 0, c.vector()), true);
    assert.equal(c.every(x => x > 0, c.vector(1, 2, 3)), true);
    assert.equal(c.every(x => x > 0, c.vector(1, -1, 3)), false);
    const v33 = c.vec(Array.from({length: 33}, (_, i) => i + 1));
    assert.equal(c.every(x => x > 0, v33), true);
    const nested = c.hashMap('a', c.hashMap('b', 10));
    assert.equal(c.getIn(nested, c.vector('a', 'b')), 10);
    assert.equal(c.getIn(nested, c.vector('a', 'missing'), 'nf'), 'nf');
    assert.equal(c.getIn(c.assocIn(nested, c.vector('a', 'c'), 20), c.vector('a', 'c')), 20);
    assert.equal(c.getIn(c.updateIn(nested, c.vector('a', 'b'), (x, y) => x + y, 5), c.vector('a', 'b')), 15);
    // An extended vector must use the replacement sequence.
    rt.extendType(c.PersistentVector, [
      ['ISeqable', 0, null],
      ['ISeqable/-seq', 1, _s => c.list('a', 'b')],
    ]);
    assert.equal(c.getIn(nested, c.vector('x')), 10);
  }
  // 5) predicateCombination (some-fn / every-pred)
  {
    const rt = loadFresh(), c = rt.core;
    const sf2 = c.someFn(x => x === 1 ? 'one' : false, x => x === 2 ? 'two' : null);
    assert.equal(sf2.call(null), null);
    assert.equal(sf2.call(null, 1), 'one');
    assert.equal(sf2.call(null, 2), 'two');
    assert.equal(sf2.call(null, 3), null);
    assert.equal(sf2.call(null, 3, 2), 'two');
    const sf4 = c.someFn(x => x === 1, x => x === 2, x => x === 3, x => x === 4 ? 'four' : false);
    assert.equal(sf4.call(null, 4), 'four');
    assert.equal(sf4.call(null, 5), null);
    const ep2 = c.everyPred(x => x > 0, x => x < 10);
    assert.equal(ep2.call(null), true);
    assert.equal(ep2.call(null, 5), true);
    assert.equal(ep2.call(null, 5, 11), false);
    const ep4 = c.everyPred(x => x > 0, x => x < 10, x => x !== 5, x => x % 2 === 0);
    assert.equal(ep4.call(null, 2, 4, 6, 8), true);
    assert.equal(ep4.call(null, 2, 4, 5, 8), false);
    // An extended predicate tail must retain its sequence behavior.
    rt.extendType(c.IndexedSeq, [
      ['ISeqable', 0, null],
      ['ISeqable/-seq', 1, _s => c.list(x => x === 99)],
    ]);
    const sfExt = c.someFn(x => x === 1, x => x === 2, x => x === 3, x => x === 4);
    assert.equal(sfExt.call(null, 99), true);
    assert.equal(sfExt.call(null, 4), null);
  }
  // 6) PersistentQueue empty-pop meta, JSON stripping, public constructor & countPath
  {
    const rt = loadFresh(), c = rt.core;
    const em = c.withMeta(c.PersistentQueue.EMPTY, c.hashMap('tag', 'empty'));
    const emPop = c.pop(em);
    assert.equal(c.count(emPop), 0);
    assert.equal(c.get(c.meta(emPop), 'tag'), 'empty');
    const q = c.conj(c.conj(c.PersistentQueue.EMPTY, 'x'), 'y');
    assert.equal(JSON.stringify(q), '{}');
    const pub = c.PersistentQueue(c.hashMap('k', 1), 2, c.list(10), c.vector(20), null);
    assert.equal(c.count(pub), 2);
    assert.equal(c.peek(pub), 10);
    assert.equal(c.peek(c.pop(pub)), 20);
    assert.equal(c.count(c.conj(pub, 30)), 3);
  }
  // 7) swap! / reset! on Atom (2..5+ args) and custom ISwap / IReset
  {
    const rt = loadFresh(), c = rt.core;
    const a = c.atom(1);
    assert.equal(c.swap(a, x => x + 1), 2);
    assert.equal(c.swap(a, (x, y) => x + y, 3), 5);
    assert.equal(c.swap(a, (x, y, z) => x + y + z, 4, 5), 14);
    assert.equal(c.swap(a, (x, y, z, w) => x + y + z + w, 1, 2, 3), 20);
    assert.equal(c.reset(a, 0), 0);
    const custom = rt.reify('swap_custom_test', [], [], () => [
      ['IReset', 0, null],
      ['IReset/-reset!', 2, (self, v) => { self.v = v; return v; }],
      ['ISwap', 0, null],
      ['ISwap/-swap!', 2, (self, f) => { self.v = f.call(null, self.v); return self.v; }],
      ['ISwap/-swap!', 3, (self, f, x) => { self.v = f.call(null, self.v, x); return self.v; }],
      ['ISwap/-swap!', 4, (self, f, x, y) => { self.v = f.call(null, self.v, x, y); return self.v; }],
      ['ISwap/-swap!', 5, (self, f, x, y, more) => { self.v = c.apply(f, self.v, x, y, more); return self.v; }],
    ]);
    assert.equal(c.reset(custom, 10), 10);
    assert.equal(c.swap(custom, x => x + 1), 11);
    assert.equal(c.swap(custom, (x, y) => x + y, 4), 15);
    assert.equal(c.swap(custom, (x, y, z) => x + y + z, 5, 6), 26);
    assert.equal(c.swap(custom, (x, y, z, w) => x + y + z + w, 1, 2, 3), 32);
    // Non-atom swap! walks the argument seq before invoking the method.
    rt.extendType(c.IndexedSeq, [
      ['ISeqable', 0, null], ['ISeqable/-seq', 1, () => c.list(81)],
    ]);
    assert.equal(c.swap(custom, (_, x) => x, 3), 81);
  }
  // 8) firstOf on PersistentVector with callerTail & ISeqable extension
  {
    const rt = loadFresh(), c = rt.core;
    const rawArr = ['first-val', 'second-val'];
    const pv = c.PersistentVector(null, 2, 5, null, rawArr, null);
    assert.equal(c.first(pv), 'first-val');
    rt.extendType(c.PersistentVector, [
      ['ISeqable', 0, null],
      ['ISeqable/-seq', 1, _s => c.list('override')],
    ]);
    assert.equal(c.first(c.vector(1, 2, 3)), 'override');
  }
  console.log('re_frame_200k_fast_paths_and_invalidations');
}

// A callback can change dispatch for the very next step of a traversal.
{
  const fresh = () => (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  for (const kind of ['List', 'Cons', 'ChunkedCons']) {
    const rt = fresh(), c = rt.core;
    const xs = kind === 'List' ? c.list(1, 2, 3) : kind === 'Cons' ? c.cons(1, c.list(2, 3))
      : c.chunkCons(c.arrayChunk([0, 1, 2, 3], 1), c.list(4));
    const seen = [];
    const stop = kind === 'ChunkedCons' ? 2 : 1;
    const sum = c.reduce((a, x) => {
      seen.push(x);
      if (x === stop) rt.extendType(c[kind], [
        ['INext', 0, null], ['INext/-next', 1, s => { assert.equal(c.first(s), stop); return null; }]
      ]);
      return a + x;
    }, 0, xs);
    assert.deepEqual(seen, stop === 1 ? [1] : [1, 2], kind);
    assert.equal(sum, stop === 1 ? 1 : 3);
  }
  {
    const rt = fresh(), c = rt.core;
    const xs = c.chunkCons(c.arrayChunk([1, 2, 3]), c.list(4));
    assert.equal(c.reduce((a, x) => {
      if (x === 1) rt.extendType(c.ArrayChunk, [['ICounted', 0, null], ['ICounted/-count', 1, () => 1]]);
      return a + x;
    }, 0, xs), 5);
  }
  {
    const rt = fresh(), c = rt.core;
    const pred = Object.defineProperty(() => true, 'call', {get() { throw Error('unused predicate'); }});
    assert.equal(c.every(pred, c.vector()), true);
    assert.equal(c.every(pred, null), true);
  }
  for (const op of ['every', 'map1', 'map2', 'map3']) {
    const rt = fresh(), c = rt.core, events = [];
    const f = Object.defineProperty(() => true, 'call', {get() {
      events.push('call');
      return (_, ...xs) => { events.push(xs); return true; };
    }});
    rt.extendType(c.List, [['ISeq', 0, null], ['ISeq/-first', 1, s => {
      events.push('first'); return s.first$LKEY;
    }]]);
    const args = [1, 2, 3].slice(0, op === 'every' ? 1 : Number(op[3]));
    const lists = args.map(x => c.list(x));
    if (op === 'every') assert.equal(c.every(f, ...lists), true);
    else {
      const mapped = c.mapSeq(f, ...lists);
      assert.deepEqual(events, []);
      assert.equal(c.first(mapped), true);
    }
    assert.deepEqual(events, ['call', ...args.map(() => 'first'), args], op);
  }
  {
    const rt = fresh(), c = rt.core;
    const pred = c.everyPred(() => false);
    rt.extendType(c.List, [['ISeq', 0, null], ['ISeq/-first', 1, () => () => true]]);
    assert.equal(pred(1), true);
    assert.equal(c.everyPred(() => false)(1), true);
  }
  for (const arity of [2, 4]) {
    const rt = fresh(), c = rt.core, seen = [];
    const p = x => {
      seen.push(x);
      if (x === 1) rt.extendType(arity === 2 ? c.List : c.Cons, [
        ['INext', 0, null], ['INext/-next', 1, () => null]
      ]);
      return false;
    };
    const some = c.someFn(p, ...Array(arity - 1).fill(() => true));
    assert.equal(some(1, 2, 3, 4), null);
    assert.deepEqual(seen, [1, 2, 3, 4]);
  }
}

// Reading .call can itself replace the chunk's indexed lookup. Each lookup
// must follow the getter and precede the corresponding invocation.
{
  const rt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  const c = rt.core, events = [];
  const chunk = c.arrayChunk([1, 2]), xs = c.chunkCons(chunk, null);
  const f = Object.defineProperty(() => 0, 'call', {get() {
    events.push('get');
    rt.extendInstance(chunk, [['IIndexed', 0, null], ['IIndexed/-nth', 2, (_, i) => {
      events.push(['nth', i]); return i + 10;
    }]], true);
    return (_, x) => { events.push(['invoke', x]); return x; };
  }});
  assert.equal(c.first(c.mapSeq(f, xs)), 10);
  assert.deepEqual(events, ['get', ['nth', 0], ['invoke', 10], 'get', ['nth', 1], ['invoke', 11]]);
}

// Persistent HAMT multi-pair assoc batching with a private edit token (light-cljs-1277).
{
  const rt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  const rc = rt.core;
  const kw = name => rt.keyword(null, name);

  // Build a 64-key HAMT (root array node + level-1 bitmap nodes).
  let base64 = rc.hashMap();
  const keys64 = [];
  for (let i = 0; i < 64; i++) {
    const k = kw('k' + i);
    keys64.push(k);
    base64 = rc.assoc(base64, k, i);
  }

  // Find 4 existing keys sharing one level-1 bucket and 4 keys in disjoint buckets.
  const byBucket = new Map();
  for (const k of keys64) {
    const b = rc.hash(k) & 31;
    if (!byBucket.has(b)) byBucket.set(b, []);
    byBucket.get(b).push(k);
  }
  const sharedBucketKeys = [...byBucket.values()].find(arr => arr.length >= 3);
  assert.ok(sharedBucketKeys && sharedBucketKeys.length >= 3);
  const sharedB = rc.hash(sharedBucketKeys[0]) & 31;
  const sharedKeys = [...sharedBucketKeys.slice(0, 3)];
  for (let i = 0; sharedKeys.length < 4 && i < 2000; i++) {
    const cand = kw('sh' + i);
    if ((rc.hash(cand) & 31) === sharedB) sharedKeys.push(cand);
  }
  assert.equal(sharedKeys.length, 4);
  const disjointKeys = [...byBucket.values()].slice(0, 4).map(arr => arr[0]);

  const countSlices = fn => {
    const origSlice = Array.prototype.slice;
    let n = 0;
    Array.prototype.slice = function (...args) { n++; return origSlice.apply(this, args); };
    try { return { value: fn(), slices: n }; } finally { Array.prototype.slice = origSlice; }
  };

  // Only batches that can avoid repeated metadata installation are
  // profitable. Keep the plain and two-pair cases on ordinary assoc.
  const tag = rc.hashMap(kw('tag'), true);
  const plain = base64;
  base64 = rc.withMeta(base64, tag);
  const plainBatch = countSlices(() => rc.assoc(plain, sharedKeys[0], 1, sharedKeys[1], 2, sharedKeys[2], 3));
  assert.equal(plainBatch.slices, 6);
  const two = countSlices(() => rc.assoc(base64, sharedKeys[0], 1, sharedKeys[1], 2));
  assert.equal(two.slices, 4);
  assert.strictEqual(rc.meta(two.value), tag);

  // Shared-path batch copies root once + shared child once (2 slices vs 8 sequential).
  const sharedBatch = countSlices(() => rc.assoc(base64, sharedKeys[0], 101, sharedKeys[1], 102, sharedKeys[2], 103, sharedKeys[3], 104));
  const sharedSeq = countSlices(() => {
    let m = base64;
    m = rc.assoc(m, sharedKeys[0], 101);
    m = rc.assoc(m, sharedKeys[1], 102);
    m = rc.assoc(m, sharedKeys[2], 103);
    m = rc.assoc(m, sharedKeys[3], 104);
    return m;
  });
  assert.equal(rc.equal(sharedBatch.value, sharedSeq.value), true);
  assert.ok(sharedBatch.slices < sharedSeq.slices, `expected fewer shared slices: ${sharedBatch.slices} vs ${sharedSeq.slices}`);
  assert.equal(sharedBatch.slices, 2);
  assert.strictEqual(rc.meta(sharedBatch.value), tag);

  // Disjoint-path batch copies root once + 4 children (5 slices vs 8 sequential).
  const disjointBatch = countSlices(() => rc.assoc(base64, disjointKeys[0], 201, disjointKeys[1], 202, disjointKeys[2], 203, disjointKeys[3], 204));
  const disjointSeq = countSlices(() => {
    let m = base64;
    m = rc.assoc(m, disjointKeys[0], 201);
    m = rc.assoc(m, disjointKeys[1], 202);
    m = rc.assoc(m, disjointKeys[2], 203);
    m = rc.assoc(m, disjointKeys[3], 204);
    return m;
  });
  assert.equal(rc.equal(disjointBatch.value, disjointSeq.value), true);
  assert.ok(disjointBatch.slices < disjointSeq.slices, `expected fewer disjoint slices: ${disjointBatch.slices} vs ${disjointSeq.slices}`);
  assert.equal(disjointBatch.slices, 5);

  // Duplicate keys in one batch reuse owned path (2 slices vs 6 sequential).
  const dupBatch = countSlices(() => rc.assoc(base64, disjointKeys[0], 1, disjointKeys[0], 2, disjointKeys[0], 3));
  assert.equal(dupBatch.slices, 2);
  assert.equal(rc.get(dupBatch.value, disjointKeys[0]), 3);
  assert.equal(rc.count(dupBatch.value), 64);

  // Empty hash-map batch makes 0 slice copies.
  const emptyBatch = countSlices(() => rc.assoc(rc.withMeta(rc.hashMap(), tag), kw('a'), 1, kw('b'), 2, kw('c'), 3, kw('d'), 4));
  assert.equal(emptyBatch.slices, 0);
  assert.equal(rc.count(emptyBatch.value), 4);

  // Independent derived versions from one input + cleared edit token fields.
  const d1 = rc.assoc(base64, keys64[0], 111, kw('d1a'), 1, kw('d1b'), 2);
  const d2 = rc.assoc(base64, keys64[0], 222, kw('d2a'), 3, kw('d2b'), 4);
  const d1b = rc.assoc(d1, keys64[0], 112, kw('d1a'), 10, kw('d1c'), 30);
  const d2b = rc.assoc(d2, keys64[0], 223, kw('d2a'), 30, kw('d2c'), 40);
  const b2 = rc.assoc(base64, keys64[0], 999, kw('b2a'), 5);
  assert.equal(rc.get(base64, keys64[0]), 0);
  assert.equal(rc.get(d1, keys64[0]), 111);
  assert.equal(rc.get(d2, keys64[0]), 222);
  assert.equal(rc.get(d1b, keys64[0]), 112);
  assert.equal(rc.get(d2b, keys64[0]), 223);
  assert.equal(rc.get(b2, keys64[0]), 999);
  assert.equal(rc.get(d1, kw('d1a')), 1);
  assert.equal(rc.get(d1b, kw('d1a')), 10);
  assert.equal(rc.get(d2, kw('d2a')), 3);
  assert.equal(rc.get(d2b, kw('d2a')), 30);
  const rootKey = Object.keys(d1).find(k => k.startsWith('root$'));
  assert.ok(rootKey);
  assert.notEqual(d1[rootKey].edit, d2[rootKey].edit);
  assert.equal('old' in d1[rootKey].edit, false);
  assert.equal('entry' in d1[rootKey].edit, false);

  // Bitmap-to-array-node expansion at 16 -> 17 entries within a single batch
  // matches persistent semantics (ArrayNode + ArrayNodeSeq + retained hash order).
  const expandLog = [];
  class ExpKey {
    constructor(id, h) { this.id = id; this.h = h; }
  }
  rt.extendType(ExpKey, [
    ['IHash', 0, null],
    ['IHash/-hash', 1, s => { expandLog.push(s.id); return s.h; }],
    ['IEquiv', 0, null],
    ['IEquiv/-equiv', 2, (s, o) => o instanceof ExpKey && s.id === o.id],
  ]);
  // 15 keys in distinct top-level slots 0..14.
  let bm15 = rc.hashMap();
  for (let i = 0; i < 15; i++) bm15 = rc.assoc(bm15, new ExpKey(i, i), i);
  const k15 = new ExpKey(15, 15), k16 = new ExpKey(16, 16);
  expandLog.length = 0;
  const expBatch = rc.assoc(bm15, k15, 15, k16, 16);
  const batchHashOrder = expandLog.slice();
  expandLog.length = 0;
  const expSeq = rc.assoc(rc.assoc(bm15, k15, 15), k16, 16);
  const seqHashOrder = expandLog.slice();
  assert.deepEqual(batchHashOrder, seqHashOrder);
  assert.equal(expBatch[rootKey].kind, 'array');
  assert.equal(expSeq[rootKey].kind, 'array');
  assert.equal(rc.seq(expBatch).constructor, rc.seq(expSeq).constructor);
  assert.equal(rc.equal(expBatch, expSeq), true);
  assert.equal(bm15[rootKey].kind, 'bitmap');
  assert.equal(rc.count(bm15), 15);
  expandLog.length = 0;
  const expanded = rc.assoc(rc.withMeta(bm15, tag), k15, 15, k16, 16, null, 17);
  assert.deepEqual(expandLog, seqHashOrder);
  assert.equal(expanded[rootKey].kind, 'array');
  assert.equal(rc.count(expanded), 18);

  // Transient-built 18-entry bitmap node (capacity 19) expands on persistent batch insert.
  let tbm = rc.transient(bm15);
  tbm = rc.assocBang(tbm, new ExpKey(15, 15), 15);
  tbm = rc.assocBang(tbm, new ExpKey(16, 16), 16);
  tbm = rc.assocBang(tbm, new ExpKey(17, 17), 17);
  const fromTrans = rc.persistentBang(tbm);
  assert.equal(fromTrans[rootKey].kind, 'bitmap');
  const fromTransBatch = rc.assoc(fromTrans, new ExpKey(18, 18), 18, new ExpKey(19, 19), 19);
  assert.equal(fromTransBatch[rootKey].kind, 'array');
  assert.equal(fromTrans[rootKey].kind, 'bitmap');
  assert.equal(rc.count(fromTransBatch), 20);
  const expandedTransient = rc.assoc(rc.withMeta(fromTrans, tag), null, 0,
    new ExpKey(18, 18), 18, new ExpKey(19, 19), 19);
  assert.equal(expandedTransient[rootKey].kind, 'array');
  assert.equal(rc.count(expandedTransient), 21);
  assert.equal(fromTrans[rootKey].kind, 'bitmap');

  // Persistent collision value equality: retains original value object and metadata,
  // invokes custom IEquiv, and preserves base on throw.
  const valLog = [];
  class TraceVal {
    constructor(v, tag, boom = false) { this.v = v; this.tag = tag; this.boom = boom; }
  }
  rt.extendType(TraceVal, [
    ['IEquiv', 0, null],
    ['IEquiv/-equiv', 2, (s, o) => {
      valLog.push([s.tag, o instanceof TraceVal ? o.tag : o]);
      if (s.boom || (o instanceof TraceVal && o.boom)) throw new Error('val-equiv-boom');
      return o instanceof TraceVal && s.v === o.v;
    }],
  ]);
  const ck1a = new ExpKey('c1a', 777), ck1b = new ExpKey('c1a', 777), ck2 = new ExpKey('c2', 777);
  const vOrig = new TraceVal(1, 'orig');
  const vSame = new TraceVal(1, 'same');
  const vBoom = new TraceVal(1, 'boom', true);
  const colBase = rc.assoc(rc.assoc(base64, ck1a, vOrig), ck2, 'v2');
  valLog.length = 0;
  const colBatch = rc.assoc(colBase, ck1b, vSame, kw('k0'), 555);
  assert.equal(rc.get(colBatch, ck1b), vOrig);
  assert.deepEqual(valLog, [['orig', 'same']]);
  assert.equal(rc.get(colBatch, kw('k0')), 555);
  assert.equal(rc.get(colBase, kw('k0')), 0);
  valLog.length = 0;
  const same = rc.assoc(colBase, kw('k0'), 1, ck1b, vSame, kw('k0'), 2);
  assert.equal(rc.get(same, ck1b), vOrig);
  assert.deepEqual(valLog, [['orig', 'same']]);
  assert.strictEqual(rc.nth(rc.find(same, ck1b), 0), ck1a);
  assert.throws(() => rc.assoc(colBase, kw('k0'), 999, ck1b, vBoom, kw('k1'), 888), /val-equiv-boom/);
  assert.equal(rc.get(colBase, kw('k0')), 0);
  assert.equal(rc.get(colBase, ck1a), vOrig);

  // Nil keys (undefined vs null retention) and odd trailing key.
  const nil1 = rc.assoc(base64, undefined, 'u1', null, 'n2', kw('odd'));
  assert.equal(rc.count(nil1), 66);
  assert.equal(rc.get(nil1, null), 'n2');
  assert.equal(rc.get(nil1, kw('odd')), null);
  assert.equal(rc.contains(nil1, kw('odd')), true);
  const nilEntry = rc.find(nil1, null);
  assert.equal(rc.nth(nilEntry, 0), undefined);
  assert.equal(rc.nth(nilEntry, 1), 'n2');

  // Each isolated runtime needs a branded map with its own metadata field.
  function taggedHamt(rt, n = 10) {
    const c = rt.core;
    let m = c.hashMap();
    for (let i = 0; i < n; i++) m = c.assoc(m, rt.keyword(null, 'k' + i), i);
    return c.withMeta(m, c.hashMap(rt.keyword(null, 'tag'), true));
  }

  // Mid-batch protocol override without replaying earlier pairs.
  const reentRt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  const rrc = reentRt.core;
  const rBase = taggedHamt(reentRt, 12);
  const midLog = [];
  class MidExtKey { constructor(id) { this.id = id; } }
  reentRt.extendType(MidExtKey, [
    ['IHash', 0, null],
    ['IHash/-hash', 1, s => {
      midLog.push(['hash', s.id]);
      if (s.id === 'trigger') {
        reentRt.extendType(rrc.PersistentHashMap, [
          ['IAssociative', 0, null],
          ['IAssociative/-assoc', 3, (m, k, v) => { midLog.push(['ext-assoc', k, v]); return ['intercepted', rrc.count(m), k, v]; }],
        ]);
      }
      return 12345;
    }],
    ['IEquiv', 0, null],
    ['IEquiv/-equiv', 2, (s, o) => o instanceof MidExtKey && s.id === o.id],
  ]);
  const midRes = rrc.assoc(rBase, reentRt.keyword(null, 'k0'), 42,
    new MidExtKey('trigger'), 'v1', reentRt.keyword(null, 'k2'), 'v2');
  assert.deepEqual(midLog, [['hash', 'trigger'], ['ext-assoc', reentRt.keyword(null, 'k2'), 'v2']]);
  assert.deepEqual(midRes, ['intercepted', 13, reentRt.keyword(null, 'k2'), 'v2']);
  assert.equal(rrc.count(rBase), 12);

  // Mid-batch IMeta extension triggered during pair 1 observes each pre-edit map.
  const metaRt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
  const mrc = metaRt.core;
  const mBase = taggedHamt(metaRt);
  const metaLog = [];
  class MidMetaKey { constructor(id) { this.id = id; } }
  metaRt.extendType(MidMetaKey, [
    ['IHash', 0, null],
    ['IHash/-hash', 1, s => {
      metaLog.push(['hash', s.id]);
      metaRt.extendType(mrc.PersistentHashMap, [
        ['IMeta', 0, null],
        ['IMeta/-meta', 1, m => { metaLog.push(['meta', mrc.count(m)]); return mrc.hashMap(metaRt.keyword(null, 'seen'), mrc.count(m)); }],
      ]);
      return 54321;
    }],
    ['IEquiv', 0, null],
    ['IEquiv/-equiv', 2, (s, o) => o instanceof MidMetaKey && s.id === o.id],
  ]);
  const metaRes = mrc.assoc(mBase, new MidMetaKey('m1'), 'v1', metaRt.keyword(null, 'k99'), 'v2',
    metaRt.keyword(null, 'k0'), 42);
  assert.deepEqual(metaLog, [['hash', 'm1'], ['meta', 10], ['meta', 11], ['meta', 12]]);
  assert.equal(mrc.get(mrc.meta(metaRes), metaRt.keyword(null, 'seen')), 12);

  // Mid-batch IMeta extension triggered during pair 2 in -hash
  // observes the exact pre-pair-2 map (with pair 1 applied and original metadata).
  {
    const meta2Rt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
    const m2c = meta2Rt.core;
    const mk = name => meta2Rt.keyword(null, name);
    let m2Base = m2c.hashMap();
    for (let i = 0; i < 10; i++) m2Base = m2c.assoc(m2Base, mk('k' + i), i);
    m2Base = m2c.withMeta(m2Base, m2c.hashMap(mk('orig'), true));
    const log = [];
    class Pair2MetaKey { constructor(id, trigger = true) { this.id = id; this.trigger = trigger; } }
    meta2Rt.extendType(Pair2MetaKey, [
      ['IHash', 0, null],
      ['IHash/-hash', 1, s => {
        if (s.trigger) {
          log.push(['hash', s.id]);
          meta2Rt.extendType(m2c.PersistentHashMap, [
            ['IMeta', 0, null],
            ['IMeta/-meta', 1, m => {
              const probe = new Pair2MetaKey('p2', false);
              log.push(['meta', m2c.count(m), m2c.get(m, mk('p1')), m2c.get(m, probe)]);
              return m2c.hashMap(mk('seen'), m2c.count(m));
            }],
          ]);
        }
        return 7777;
      }],
      ['IEquiv', 0, null],
      ['IEquiv/-equiv', 2, (s, o) => o instanceof Pair2MetaKey && s.id === o.id],
    ]);
    const pk = new Pair2MetaKey('p2');
    const res = m2c.assoc(m2Base, mk('p1'), 'v1', pk, 'v2', mk('p3'), 'v3');
    assert.deepEqual(log, [
      ['hash', 'p2'],
      ['meta', 11, 'v1', null],
      ['meta', 12, 'v1', 'v2'],
    ]);
    assert.equal(m2c.count(res), 13);
    assert.equal(m2c.get(res, mk('p1')), 'v1');
    assert.equal(m2c.get(res, pk), 'v2');
    assert.equal(m2c.get(res, mk('p3')), 'v3');
    assert.equal(m2c.count(m2Base), 10);
  }

  // Mid-batch IMeta extension triggered inside -equiv on a batch-owned node
  // (last pair of a 64-key HAMT) must not mutate the pre-edit map before -meta runs.
  {
    const metaEqRt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
    const eqc = metaEqRt.core;
    const ek = name => metaEqRt.keyword(null, name);
    const eqBase = taggedHamt(metaEqRt, 64);
    const log = [];
    let previous;
    class EquivMetaKey { constructor(id, trigger) { this.id = id; this.trigger = trigger; } }
    metaEqRt.extendType(EquivMetaKey, [
      ['IHash', 0, null],
      ['IHash/-hash', 1, () => 424242],
      ['IEquiv', 0, null],
      ['IEquiv/-equiv', 2, (s, o) => {
        if (s.trigger) {
          log.push(['equiv-trigger', s.id]);
          metaEqRt.extendType(eqc.PersistentHashMap, [
            ['IMeta', 0, null],
            ['IMeta/-meta', 1, m => {
              previous = m;
              log.push(['meta', eqc.count(m), eqc.get(m, new EquivMetaKey('same', false))]);
              return eqc.hashMap(ek('seen'), eqc.get(m, new EquivMetaKey('same', false)));
            }],
          ]);
        }
        return o instanceof EquivMetaKey && s.id === o.id;
      }],
    ]);
    const kFirst = new EquivMetaKey('same', false);
    const kDup = new EquivMetaKey('same', true);
    const res = eqc.assoc(eqBase, ek('k0'), 42, kFirst, 'v1', kDup, 'v2');
    assert.deepEqual(log, [
      ['equiv-trigger', 'same'],
      ['meta', 65, 'v1'],
    ]);
    assert.equal(eqc.get(res, kFirst), 'v2');
    assert.equal(previous[rootKey].edit.persistent, true);
    assert.equal(eqc.get(previous, kFirst), 'v1');
    assert.equal(eqc.get(previous, ek('k0')), 42);
    assert.equal(eqc.get(eqBase, ek('k0')), 0);
    assert.equal(eqc.count(res), 65);
    assert.equal(eqc.get(eqBase, kFirst), null);
  }

  // Mid-batch extend-type js/Object IMeta on pair 2 and explicit undefined metadata.
  {
    const objMetaRt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
    const omc = objMetaRt.core;
    const ok = name => objMetaRt.keyword(null, name);
    let uBase = omc.hashMap();
    for (let i = 0; i < 10; i++) uBase = omc.assoc(uBase, ok('k' + i), i);
    uBase = omc.withMeta(uBase, undefined);
    const uBatch = omc.assoc(uBase, ok('a'), 1, ok('b'), 2);
    assert.strictEqual(omc.meta(uBatch), undefined);
    assert.equal(omc.count(uBatch), 12);

    const log = [];
    class ObjMetaKey { constructor(id) { this.id = id; } }
    objMetaRt.extendType(ObjMetaKey, [
      ['IHash', 0, null],
      ['IHash/-hash', 1, s => {
        objMetaRt.extendType(Object, [
          ['IMeta', 0, null],
          ['IMeta/-meta', 1, m => { log.push(['obj-meta', omc.count(m)]); return omc.hashMap(ok('obj'), omc.count(m)); }],
        ]);
        return 31337;
      }],
      ['IEquiv', 0, null],
      ['IEquiv/-equiv', 2, (s, o) => o instanceof ObjMetaKey && s.id === o.id],
    ]);
    const omRes = (() => {
      try {
        return omc.assoc(uBase, ok('p1'), 1, new ObjMetaKey('t'), 2, ok('p3'), 3);
      } finally {
        delete Object.prototype.cljs$core$IMeta$$LKEY;
        delete Object.prototype.cljs$core$IMeta$_meta$arity$1$LKEY;
      }
    })();
    assert.deepEqual(log, [['obj-meta', 11], ['obj-meta', 12]]);
    assert.equal(omc.get(omc.meta(omRes), ok('obj')), 12);
    assert.equal(omc.count(omRes), 13);
  }

  // Mid-batch specify! IMeta on self during pair 1 affects pair 1 only.
  {
    const spMetaRt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
    const smc = spMetaRt.core;
    const sk = name => spMetaRt.keyword(null, name);
    const smBase = taggedHamt(spMetaRt);
    const log = [];
    class SelfSpecifyKey { constructor(id) { this.id = id; } }
    spMetaRt.extendType(SelfSpecifyKey, [
      ['IHash', 0, null],
      ['IHash/-hash', 1, () => {
        spMetaRt.extendInstance(smBase, [
          ['IMeta', 0, null],
          ['IMeta/-meta', 1, m => { log.push(['self-meta', smc.count(m)]); return smc.hashMap(sk('from'), 'self'); }],
        ], true);
        return 9090;
      }],
      ['IEquiv', 0, null],
      ['IEquiv/-equiv', 2, (s, o) => o instanceof SelfSpecifyKey && s.id === o.id],
    ]);
    const smRes = smc.assoc(smBase, new SelfSpecifyKey('s'), 1, sk('p2'), 2, sk('p3'), 3);
    assert.deepEqual(log, [['self-meta', 10]]);
    assert.equal(smc.get(smc.meta(smRes), sk('from')), 'self');
    assert.equal(smc.count(smRes), 13);
  }

  // Unsupported reflection instance (Object.create without cnt$LKEY) matches ordinary path.
  const fakeHm = Object.create(rc.PersistentHashMap.prototype);
  const fakeBatch = rc.assoc(fakeHm, kw('a'), 1, kw('b'), 2);
  const fakeSeq = rc.assoc(rc.assoc(fakeHm, kw('a'), 1), kw('b'), 2);
  assert.equal(Number.isNaN(rc.count(fakeBatch)), true);
  assert.equal(Number.isNaN(rc.count(fakeSeq)), true);
  assert.equal(rc.get(fakeBatch, kw('a')), 1);
  assert.equal(rc.get(fakeBatch, kw('b')), 2);

  // A tagged instance with specify! dispatches the first pair once and resumes ordinary assoc.
  const specLog = [];
  const specHm = rt.extendInstance(rc.assoc(base64, kw('sp'), 0), [
    ['IAssociative', 0, null],
    ['IAssociative/-assoc', 3, (_m, k, v) => { specLog.push([k, v]); return rc.hashMap(kw('from-spec'), v); }],
  ], true);
  const specRes = rc.assoc(specHm, kw('x'), 1, kw('y'), 2, kw('z'), 3);
  assert.deepEqual(specLog, [[kw('x'), 1]]);
  assert.equal(rc.get(specRes, kw('from-spec')), 1);
  assert.equal(rc.get(specRes, kw('y')), 2);
  assert.equal(rc.get(specRes, kw('z')), 3);

  // Protocol getter lookup semantics, Proxy trap order,
  // metadata accessors, and reentrancy.
  const assocSlotKey = 'cljs$core$IAssociative$_assoc$arity$3$LKEY';
  const metaSlotKey = 'cljs$core$IMeta$_meta$arity$1$LKEY';

  // Falsy instance slots fall back to the class method for the first pair.
  for (const method of [false, null, undefined]) {
    const m = taggedHamt(rt);
    m[assocSlotKey] = method;
    const res = rc.assoc(m, kw('k0'), 100, kw('b'), 2, kw('c'), 3);
    assert.equal(rc.get(m, kw('k0')), 0);
    assert.equal(rc.count(m), 10);
    assert.equal(rc.count(res), 12);
    assert.equal(rc.get(res, kw('k0')), 100);
    assert.equal(rc.get(res, kw('b')), 2);
    assert.equal(rc.get(res, kw('c')), 3);
    assert.strictEqual(rc.meta(res), rc.meta(m));
  }

  // 1. Initial instance _assoc getter returning custom method first, then saved builtin.
  {
    const gRt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
    const gc = gRt.core;
    const gk = name => gRt.keyword(null, name);
    const m = taggedHamt(gRt);
    const saved = gc.PersistentHashMap.prototype[assocSlotKey];
    let getterReads = 0, customCalls = 0;
    Object.defineProperty(m, assocSlotKey, {
      configurable: true,
      get() {
        getterReads++;
        if (getterReads === 1) {
          return (_self, _k, _v) => {
            customCalls++;
            return gc.hashMap(gk('intercepted'), true);
          };
        }
        return saved;
      },
    });
    const res = gc.assoc(m, gk('b'), 2, gk('c'), 3, gk('d'), 4);
    assert.equal(getterReads, 1);
    assert.equal(customCalls, 1);
    assert.equal(gc.get(res, gk('intercepted')), true);
    assert.equal(gc.get(res, gk('c')), 3);
    assert.equal(gc.get(res, gk('b')), null);
    assert.equal(gc.get(res, gk('d')), 4);
    assert.equal(gc.count(res), 3);
  }

  // 2. Initial prototype _assoc getter returning custom method first (checking `this === m`), then saved builtin.
  {
    const gRt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
    const gc = gRt.core;
    const gk = name => gRt.keyword(null, name);
    const m = taggedHamt(gRt);
    const proto = gc.PersistentHashMap.prototype;
    const saved = proto[assocSlotKey];
    let getterReads = 0, receiverMatches = false;
    Object.defineProperty(proto, assocSlotKey, {
      configurable: true,
      get() {
        getterReads++;
        if (getterReads === 1) {
          receiverMatches = this === m;
          return () => gc.hashMap(gk('proto-intercepted'), true);
        }
        return saved;
      },
    });
    const res = gc.assoc(m, gk('b'), 2, gk('c'), 3, gk('d'), 4);
    // Pair 1 invokes getter once (custom returns a 1-entry hash map); pairs 2 and 3 each read the saved builtin once.
    assert.equal(getterReads, 3);
    assert.equal(receiverMatches, true);
    assert.equal(gc.get(res, gk('proto-intercepted')), true);
    assert.equal(gc.get(res, gk('c')), 3);
    assert.equal(gc.get(res, gk('d')), 4);
    assert.equal(gc.count(res), 3);
  }

  // 3. Mid-batch prototype _assoc getter installed during pair 1 returning custom method first, then saved builtin.
  {
    const gRt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
    const gc = gRt.core;
    const gk = name => gRt.keyword(null, name);
    const m = taggedHamt(gRt);
    const proto = gc.PersistentHashMap.prototype;
    const saved = proto[assocSlotKey];
    let getterReads = 0;
    const log = [];
    class MidAssocGetterKey {}
    gRt.extendType(MidAssocGetterKey, [
      ['IHash', 0, null],
      ['IHash/-hash', 1, () => {
        log.push('hash-trigger');
        Object.defineProperty(proto, assocSlotKey, {
          configurable: true,
          get() {
            getterReads++;
            log.push(['assoc-getter', getterReads]);
            if (getterReads === 1) {
              return (self, k, v) => {
                log.push(['custom-assoc', gc.count(self), k, v]);
                return gc.hashMap(gk('mid-intercepted'), gc.count(self));
              };
            }
            return saved;
          },
        });
        return 12345;
      }],
      ['IEquiv', 0, null],
      ['IEquiv/-equiv', 2, (s, o) => s === o],
    ]);
    const res = gc.assoc(m, new MidAssocGetterKey(), 1, gk('b'), 2, gk('c'), 3);
    assert.deepEqual(log, [
      'hash-trigger',
      ['assoc-getter', 1],
      ['custom-assoc', 11, gk('b'), 2],
      ['assoc-getter', 2],
    ]);
    assert.equal(gc.get(res, gk('mid-intercepted')), 11);
    assert.equal(gc.get(res, gk('c')), 3);
    assert.equal(gc.count(res), 2);
    assert.equal(gc.count(m), 10);
  }

  // 4. Initial instance IMeta getter: not invoked before _assoc or before hash(k1),
  //    not invoked at all if hash(k1) throws, and not consumed before dispatch.
  {
    const gRt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
    const gc = gRt.core;
    const gk = name => gRt.keyword(null, name);
    const m = taggedHamt(gRt);
    const savedMeta = gc.PersistentHashMap.prototype[metaSlotKey];
    const log = [];
    let metaReads = 0;
    Object.defineProperty(m, metaSlotKey, {
      configurable: true,
      get() {
        metaReads++;
        log.push(['meta-getter', metaReads, this === m]);
        if (metaReads === 1) {
          return self => {
            log.push(['custom-meta', gc.count(self)]);
            return gc.hashMap(gk('meta-intercepted'), true);
          };
        }
        return savedMeta;
      },
    });
    class ThrowHashKey {}
    gRt.extendType(ThrowHashKey, [
      ['IHash', 0, null],
      ['IHash/-hash', 1, () => { log.push('throw-hash'); throw new Error('hash-boom'); }],
    ]);
    assert.throws(() => gc.assoc(m, new ThrowHashKey(), 1, gk('b'), 2, gk('c'), 3), /hash-boom/);
    assert.equal(metaReads, 0);
    assert.deepEqual(log, ['throw-hash']);

    class LogHashKey {}
    gRt.extendType(LogHashKey, [
      ['IHash', 0, null],
      ['IHash/-hash', 1, () => { log.push('log-hash'); return 5555; }],
      ['IEquiv', 0, null],
      ['IEquiv/-equiv', 2, (s, o) => s === o],
    ]);
    log.length = 0;
    const res = gc.assoc(m, new LogHashKey(), 1, gk('b'), 2, gk('c'), 3);
    assert.deepEqual(log, [
      'log-hash',
      ['meta-getter', 1, true],
      ['custom-meta', 10],
    ]);
    assert.equal(gc.get(gc.meta(res), gk('meta-intercepted')), true);
    assert.equal(gc.count(res), 13);
  }

  // 5. Prototype IMeta getter installed during pair 2's hash (empty slot on an
  //    owned bitmap node) sees the untouched pre-edit map.
  {
    const gRt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
    const gc = gRt.core;
    const gk = name => gRt.keyword(null, name);
    const m = taggedHamt(gRt, 64);
    const proto = gc.PersistentHashMap.prototype;
    const savedMeta = proto[metaSlotKey];
    let metaReads = 0;
    const log = [];
    class OwnedSlotKey { constructor(h, trigger) { this.h = h; this.trigger = trigger; } }
    gRt.extendType(OwnedSlotKey, [
      ['IHash', 0, null],
      ['IHash/-hash', 1, s => {
        if (s.trigger) {
          s.trigger = false;
          log.push('p2-hash');
          Object.defineProperty(proto, metaSlotKey, {
            configurable: true,
            get() {
              metaReads++;
              log.push(['proto-meta-getter', metaReads]);
              if (metaReads === 1) {
                return prev => {
                  log.push(['mid-meta', gc.count(prev), gc.get(prev, kA), gc.get(prev, kB)]);
                  return gc.hashMap(gk('mid-meta-cnt'), gc.count(prev));
                };
              }
              return savedMeta;
            },
          });
        }
        return s.h;
      }],
      ['IEquiv', 0, null],
      ['IEquiv/-equiv', 2, (s, o) => s === o],
    ]);
    // kA creates/owns a branch at low bits 3; kB hits an empty slot in that same owned bitmap node (same low 5 bits, different next 5 bits).
    const kA = new OwnedSlotKey(3 | (1 << 5) | (1 << 10), false);
    const kB = new OwnedSlotKey(3 | (2 << 5) | (1 << 10), true);
    const res = gc.assoc(m, kA, 'va', kB, 'vb', gk('p3'), 'vc');
    assert.deepEqual(log, [
      'p2-hash',
      ['proto-meta-getter', 1],
      ['mid-meta', 65, 'va', null],
      ['proto-meta-getter', 2],
    ]);
    assert.equal(gc.get(gc.meta(res), gk('mid-meta-cnt')), 65);
    assert.equal(gc.get(res, kA), 'va');
    assert.equal(gc.get(res, kB), 'vb');
    assert.equal(gc.get(res, gk('p3')), 'vc');
    assert.equal(gc.count(m), 64);
  }

  // 6. Prototype IMeta getter returning saved metaSlot on pair 1, custom -meta on pair 2 (nil key), saved on pair 3.
  {
    const gRt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
    const gc = gRt.core;
    const gk = name => gRt.keyword(null, name);
    const m = taggedHamt(gRt);
    const proto = gc.PersistentHashMap.prototype;
    const savedMeta = proto[metaSlotKey];
    let metaReads = 0;
    const log = [];
    Object.defineProperty(proto, metaSlotKey, {
      configurable: true,
      get() {
        metaReads++;
        log.push(['nil-meta-getter', metaReads]);
        if (metaReads === 2) {
          return prev => {
            log.push(['nil-custom-meta', gc.count(prev), gc.get(prev, null)]);
            return gc.hashMap(gk('from-nil-pair'), gc.count(prev));
          };
        }
        return savedMeta;
      },
    });
    const res = gc.assoc(m, gk('p1'), 1, null, 'nil-v', gk('p3'), 3);
    assert.deepEqual(log, [
      ['nil-meta-getter', 1],
      ['nil-meta-getter', 2],
      ['nil-custom-meta', 11, null],
      ['nil-meta-getter', 3],
    ]);
    assert.equal(gc.get(gc.meta(res), gk('from-nil-pair')), 11);
    assert.equal(gc.get(res, null), 'nil-v');
    assert.equal(gc.count(res), 13);
  }

  // 7. Object.prototype IMeta getter returning custom -meta on pair 2, undefined otherwise.
  {
    const gRt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
    const gc = gRt.core;
    const gk = name => gRt.keyword(null, name);
    const m = taggedHamt(gRt);
    let objReads = 0;
    const log = [];
    const res = (() => {
      Object.defineProperty(Object.prototype, metaSlotKey, {
        configurable: true,
        get() {
          objReads++;
          log.push(['obj-meta-getter', objReads]);
          if (objReads === 2) {
            return prev => {
              log.push(['obj-custom-meta', gc.count(prev)]);
              return gc.hashMap(gk('from-obj-getter'), gc.count(prev));
            };
          }
          return undefined;
        },
      });
      try {
        return gc.assoc(m, gk('p1'), 1, gk('p2'), 2, gk('p3'), 3);
      } finally {
        delete Object.prototype[metaSlotKey];
      }
    })();
    assert.deepEqual(log, [
      ['obj-meta-getter', 1],
      ['obj-meta-getter', 2],
      ['obj-custom-meta', 11],
      ['obj-meta-getter', 3],
    ]);
    assert.equal(gc.get(gc.meta(res), gk('from-obj-getter')), 11);
    assert.equal(gc.count(res), 13);
  }

  // 8. Proxy wrapping a PersistentHashMap: verify trap order, no speculative traps,
  //    custom _assoc trap skips field/meta reads, and metadata preservation (ordinary & undefined).
  {
    const pRt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
    const pc = pRt.core;
    const pk = name => pRt.keyword(null, name);
    let base = pc.hashMap();
    for (let i = 0; i < 12; i++) base = pc.assoc(base, pk('k' + i), i);
    base = pc.withMeta(base, pc.hashMap(pk('tag'), 'proxy'));

    const traps = [];
    class TrackKey {}
    pRt.extendType(TrackKey, [
      ['IHash', 0, null],
      ['IHash/-hash', 1, () => { traps.push(['hash', 'k1']); return 9999; }],
      ['IEquiv', 0, null],
      ['IEquiv/-equiv', 2, (s, o) => s === o],
    ]);
    const proxy = new Proxy(base, {
      get(t, prop, r) { traps.push(['get', String(prop)]); return Reflect.get(t, prop, r); },
      has(t, prop) { traps.push(['has', String(prop)]); return Reflect.has(t, prop); },
      getOwnPropertyDescriptor(t, prop) { traps.push(['gopd', String(prop)]); return Reflect.getOwnPropertyDescriptor(t, prop); },
      getPrototypeOf(t) { traps.push(['gpo']); return Reflect.getPrototypeOf(t); },
    });
    const res = pc.assoc(proxy, new TrackKey(), 1, pk('p2'), 2, pk('p3'), 3);
    assert.deepEqual(traps, [
      ['get', 'cljs$lang$kind$$LKEY'],
      ['get', 'cljs$lang$kind$$LKEY'],
      ['get', assocSlotKey],
      ['get', 'cnt$LKEY'],
      ['get', 'root$LKEY'],
      ['get', 'nil$LKEY'],
      ['hash', 'k1'],
      ['get', 'cljs$lang$kind$$LKEY'],
      ['get', metaSlotKey],
      ['get', 'meta$LKEY'],
    ]);
    assert.equal(pc.count(res), 15);
    assert.equal(pc.get(pc.meta(res), pk('tag')), 'proxy');

    // Proxy returning custom _assoc method never touches cnt, root, nil, or IMeta.
    const customTraps = [];
    const customProxy = new Proxy(base, {
      get(t, prop, r) {
        customTraps.push(['get', String(prop)]);
        if (prop === assocSlotKey) return () => pc.hashMap(pk('from-proxy'), true);
        return Reflect.get(t, prop, r);
      },
      has(t, prop) { customTraps.push(['has', String(prop)]); return Reflect.has(t, prop); },
    });
    const customRes = pc.assoc(customProxy, pk('a'), 1, pk('b'), 2);
    assert.deepEqual(customTraps, [
      ['get', 'cljs$lang$kind$$LKEY'],
      ['get', 'cljs$lang$kind$$LKEY'],
      ['get', assocSlotKey],
    ]);
    assert.equal(pc.get(customRes, pk('from-proxy')), true);
    assert.equal(pc.get(customRes, pk('b')), 2);
    assert.equal(pc.count(customRes), 2);

    // Proxy wrapping a hash map with explicit undefined metadata preserves undefined metadata.
    const uProxy = new Proxy(pc.withMeta(base, undefined), {});
    const uRes = pc.assoc(uProxy, pk('a'), 1, pk('b'), 2);
    assert.strictEqual(pc.meta(uRes), undefined);
    assert.equal(pc.count(uRes), 14);
  }

  // 9. Reentrancy: nested batch inside the outer batch's _assoc getter.
  {
    const rRt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
    const rc2 = rRt.core;
    const rk = name => rRt.keyword(null, name);
    const m1 = taggedHamt(rRt, 16), m2 = taggedHamt(rRt, 16);
    const saved = rc2.PersistentHashMap.prototype[assocSlotKey];
    let innerRes = null;
    Object.defineProperty(m1, assocSlotKey, {
      configurable: true,
      get() {
        innerRes = rc2.assoc(m2, rk('x'), 10, rk('y'), 20, rk('z'), 30);
        return saved;
      },
    });
    const outerRes = rc2.assoc(m1, rk('p'), 1, rk('q'), 2, rk('r'), 3);
    assert.equal(rc2.count(m1), 16);
    assert.equal(rc2.count(m2), 16);
    assert.equal(rc2.count(innerRes), 19);
    assert.equal(rc2.count(outerRes), 19);
    assert.equal(rc2.get(innerRes, rk('z')), 30);
    assert.equal(rc2.get(outerRes, rk('r')), 3);
  }

  console.log('hamt_batch_assoc_private_edit_token');
}

// Each hook can observe and retain the preceding persistent version, even
// when it returns the built-in method. Use a fresh runtime per mutation.
{
  const assocKey = 'cljs$core$IAssociative$_assoc$arity$3$LKEY';
  const metaKey = 'cljs$core$IMeta$_meta$arity$1$LKEY';
  const kindKey = 'cljs$lang$kind$$LKEY';
  function fixture(install) {
    const rt = (0, eval)(fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8'));
    const c = rt.core, base = c.hashMap(0, 0), proto = Object.getPrototypeOf(base);
    class Trigger {}
    rt.extendType(Trigger, [
      ['IHash', 0, null],
      ['IHash/-hash', 1, () => { install(proto); return 2; }],
    ]);
    return {c, base, trigger: new Trigger()};
  }

  // A replacement cell prototype participates in construction, but assoc
  // never needs to reflect on it. Compare the actual dispatches as well.
  for (const when of ['initial', 'second']) {
    function run(batch) {
      const log = [];
      const {c, base, trigger} = fixture(() => { if (when === 'second') replace(); });
      const tagged = c.withMeta(base, 'tag'), Cell = base.cljs$lang$cell$$LKEY;
      function replace() {
        Cell.prototype = new Proxy(Cell.prototype, {
          getPrototypeOf() { throw Error('unexpected prototype probe'); },
          get(t, k, r) { log.push(k); return Reflect.get(t, k, r); }
        });
      }
      if (when === 'initial') replace();
      const result = batch ? c.assoc(tagged, 1, 1, trigger, 2, 3, 3)
        : c.assoc(c.assoc(c.assoc(tagged, 1, 1), trigger, 2), 3, 3);
      return [c.count(tagged), c.count(result), c.get(result, 3), c.meta(result), log];
    }
    const sequential = run(false);
    assert.deepEqual(sequential.slice(0, 4), [1, 4, 3, 'tag']);
    assert.deepEqual(run(true), sequential);
  }

  // The builtin itself can have a custom .call. Its receiver is just as
  // observable as the receiver of a protocol getter.
  for (const slot of [assocKey, metaKey]) {
    const seen = [];
    function intercept(proto) {
      const method = proto[slot];
      method.call = function (receiver, ...args) {
        seen.push(receiver);
        return Reflect.apply(method, receiver, args);
      };
    }
    const {c, base, trigger} = fixture(intercept);
    const tagged = c.withMeta(base, 'tag');
    if (slot === assocKey) intercept(Object.getPrototypeOf(base));
    const result = c.assoc(tagged, 1, 1, trigger, 2, 3, 3);
    assert.deepEqual(seen.map(m => c.count(m)), slot === assocKey ? [1, 2, 3] : [2, 3]);
    assert.equal(c.get(seen.at(-1), 3), null);
    assert.equal(c.count(result), 4);
  }

  // Inherited .call can change after runtime initialization, even while
  // hashing the last key, when only metadata dispatch remains.
  for (const slot of [assocKey, metaKey]) {
    for (const when of ['initial', 'second', 'last']) {
      const seen = [];
      function intercept() {
        Object.setPrototypeOf(method, {
          __proto__: Function.prototype,
          call(receiver, ...args) {
            seen.push(receiver);
            if (slot === metaKey) return 'intercepted';
            args[2] = 'intercepted';
            return Reflect.apply(this, receiver, args);
          }
        });
      }
      const {c, base, trigger} = fixture(intercept);
      const method = Object.getPrototypeOf(base)[slot];
      const tagged = c.withMeta(base, slot === metaKey ? undefined : 'tag');
      const last = when === 'last' ? trigger : 3;
      if (when === 'initial') intercept();
      const result = c.assoc(tagged, 1, 1, when === 'second' ? trigger : 2, 2, last, 3);
      Object.setPrototypeOf(method, Function.prototype);
      const start = when === 'initial' ? 0 : (when === 'second' ? 1 : 2) + (slot === assocKey ? 1 : 0);
      assert.deepEqual(seen.map(m => c.count(m)), [1, 2, 3].slice(start), slot + ' ' + when);
      for (const m of seen) assert.equal(c.get(m, last), null);
      if (slot === metaKey) assert.equal(c.meta(result), 'intercepted');
      else assert.equal(c.get(result, last), when === 'last' ? 3 : 'intercepted');
    }
  }

  // A getter returning the intrinsic is itself observable. Read it only
  // for real dispatch, with the method as its receiver.
  {
    const {c, base} = fixture();
    const tagged = c.withMeta(base, undefined);
    const proto = Object.getPrototypeOf(base);
    const seen = [];
    for (const slot of [assocKey, metaKey]) {
      Object.defineProperty(proto[slot], 'call', {get() {
        if (this === proto[assocKey]) seen.push('assoc');
        if (this === proto[metaKey]) seen.push('meta');
        return Function.prototype.call;
      }});
    }
    const result = c.assoc(tagged, 1, 1, 2, 2, 3, 3);
    assert.deepEqual(seen, ['assoc', 'meta', 'assoc', 'meta', 'assoc', 'meta']);
    assert.equal(c.count(result), 4);
  }

  // Reenter during an owned edit, deriving a second batch from the same input.
  {
    let nested;
    const {c, base, trigger} = fixture(() => {
      nested = c.assoc(tagged, 1, 'inner', 3, 3, 4, 4);
    });
    const tagged = c.withMeta(base, 'tag');
    const outer = c.assoc(tagged, 1, 'outer', trigger, 2, 5, 5);
    assert.equal(c.get(outer, 1), 'outer');
    assert.equal(c.get(nested, 1), 'inner');
    assert.equal(c.get(nested, 5), null);
    assert.equal(c.get(outer, 4), null);
    assert.equal(c.count(tagged), 1);
  }

  for (const more of [false, true]) {
    const {c, base, trigger} = fixture(proto => { proto[assocKey] = () => undefined; });
    const result = c.assoc(base, trigger, 1, 3, 3, ...(more ? [4, 4] : []));
    if (more) {
      assert.equal(c.count(result), 1);
      assert.equal(c.get(result, 4), 4);
    } else assert.strictEqual(result, undefined);
  }

  for (const more of [false, true]) {
    const {c, base, trigger} = fixture(proto => { proto[assocKey] = () => undefined; });
    const result = c.assoc(c.withMeta(base, 'tag'), 1, 1, trigger, 2, 3, 3, ...(more ? [4, 4] : []));
    if (more) {
      assert.equal(c.count(result), 1);
      assert.equal(c.get(result, 4), 4);
    } else assert.strictEqual(result, undefined);
  }

  for (const slot of [assocKey, metaKey, kindKey]) {
    const seen = [];
    const {c, base, trigger} = fixture(proto => {
      const saved = proto[slot];
      Object.defineProperty(proto, slot, {configurable: true, get() {
        seen.push(this);
        if (this.cnt$LKEY !== 2) return saved;
        if (slot === assocKey) return self => self;
        if (slot === metaKey) return () => 'previous';
        return saved;
      }});
    });
    const result = slot === assocKey ? c.assoc(base, trigger, 1, 3, 3) : c.assoc(base, 1, 1, trigger, 2);
    const prev = seen[0];
    assert.equal(prev.cnt$LKEY, 2);
    assert.equal(c.get(prev, slot === assocKey ? 3 : trigger), null);
    if (slot === assocKey) assert.strictEqual(result, prev);
    if (slot === metaKey) assert.equal(c.meta(result), 'previous');
  }

  // Repeat with an eligible batch. Even an accessor that returns the
  // builtin can retain its receiver while later pairs edit the same path.
  for (const slot of [assocKey, metaKey, kindKey]) {
    const seen = [];
    const {c, base, trigger} = fixture(proto => {
      const saved = proto[slot];
      Object.defineProperty(proto, slot, {configurable: true, get() {
        seen.push(this);
        return saved;
      }});
    });
    const result = c.assoc(c.withMeta(base, 'tag'), 1, 1, trigger, 2, 1, 3, 1, 4);
    const previous = seen[0];
    assert.equal(previous.cnt$LKEY, slot === assocKey ? 3 : 2);
    assert.equal(c.get(previous, 1), 1);
    assert.equal(c.get(result, 1), 4);
    assert.equal(c.meta(result), 'tag');
  }

  {
    const {c, base} = fixture();
    const log = [];
    const proxy = new Proxy(c.withMeta(base, 'tag'), {get(t, k, r) {
      log.push(k);
      if (k === assocKey && log.length === 3) return () => c.hashMap('custom', true);
      return Reflect.get(t, k, r);
    }});
    const result = c.assoc(proxy, 1, 1, 2, 2, 3, 3);
    assert.deepEqual(log, [kindKey, kindKey, assocKey]);
    assert.equal(c.get(result, 'custom'), true);
  }

  {
    const log = [];
    const {c, base, trigger} = fixture(proto => {
      Object.defineProperty(proto, 'meta$LKEY', {
        get() { log.push(['get', this.cnt$LKEY]); return this.cnt$LKEY; },
        set(value) {
          log.push(['set', this.cnt$LKEY, value]);
          Object.defineProperty(this, 'meta$LKEY', {value, writable: true});
        }
      });
    });
    const result = c.assoc(base, 1, 1, trigger, 2);
    assert.deepEqual(log, [['get', 2], ['set', 3, 2]]);
    assert.equal(c.meta(result), 2);
  }

  {
    const seen = [];
    const {c, base, trigger} = fixture(proto => {
      Object.defineProperty(proto, 'meta$LKEY', {set(value) {
        seen.push(this);
        Object.defineProperty(this, 'meta$LKEY', {value, writable: true});
      }});
    });
    const result = c.assoc(c.withMeta(base, 'tag'), 1, 1, trigger, 2, 1, 3);
    assert.equal(seen.length, 2);
    assert.equal(c.get(seen[0], 1), 1);
    assert.strictEqual(seen[1], result);
    assert.equal(c.meta(result), 'tag');
  }
}

// light-cljs-1268: Variadic vector conj batches in-tail appends with at most
// one tail copy and one VectorCell, while preserving order, metadata, previous
// versions, overflow/subvec/public-constructor fallbacks, protocol getter
// lookup timing, and pre-edit metadata receivers.
{
  const vm = require('node:vm');
  const baseSrc = fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8');
  const instrumentedSrc = baseSrc
    .replace(
      'function VectorCell(meta, cnt, shift, root, tail, hash) {',
      'function VectorCell(meta, cnt, shift, root, tail, hash) { globalThis.__vecCellCount && globalThis.__vecCellCount();'
    )
    .replaceAll(
      'new Array(',
      'new (globalThis.__tailArrCount && globalThis.__tailArrCount(), Array)('
    );

  const batchItems = Array.from({length: 16}, (_, i) => i + 3);
  const steps = (c, v) => batchItems.reduce((r, x) => c.conj(r, x), v);
  // Omit the full runtime’s escaped protocol initializers as in an advanced slice.
  const slicedSrc = instrumentedSrc.replaceAll('hostExt.p0 = hostExt.p1 = -1; hostExt.fn = hostExt.seq = hostExt.imeta.on = hostExt.imeta.seq = hostExt.imeta.wm = true;', '');
  assert.notEqual(slicedSrc, instrumentedSrc);
  {
    const probe = {};
    const src = slicedSrc
      .replace('function conjMany(c, x, args) {', '$& globalThis.many++;')
      .replace('(c, x, args, fn, key) => {', '$& globalThis.batch++;');
    const {core: c} = vm.runInNewContext(src, Object.assign(probe, {
      __vecCellCount() { probe.cells++; },
    }));
    require('./vector_conj_guards')(
      (n, tail) => c.PersistentVector(null, n, 5, null, tail, null),
      () => c.pop(c.subvec(c.vector(0, 1, 2, 3), 1, 4)),
      v => c.conj(v, 3, 4, 5, 6, 7, 8, 9),
      c.conj,
      probe);
  }
  for (const imetaOff of [false, true]) {
    let vecCells = 0, tailArrays = 0, slices = 0, active = false;
    const realm = vm.createContext({
      __vecCellCount: () => { if (active) vecCells++; },
      __tailArrCount: () => { if (active) tailArrays++; },
    });
    const src = imetaOff ? slicedSrc : instrumentedSrc;
    const rt = vm.runInContext(src, realm);
    const c = rt.core;
    const RealmArray = vm.runInContext('Array', realm);
    const origSlice = RealmArray.prototype.slice;
    RealmArray.prototype.slice = function (...args) {
      if (active) slices++;
      return origSlice.apply(this, args);
    };

    const vecOf = n => {
      let v = c.vector();
      for (let i = 0; i < n; i++) v = c.conj(v, i);
      return v;
    };
    const measure = fn => {
      vecCells = 0; tailArrays = 0; slices = 0; active = true;
      const res = fn();
      active = false;
      return { res, vecCells, tailArrays, slices };
    };

    // Check both sides of the cutoff, including an exact fill at trie depth two.
    const hitCases = [
      ['empty+6', c.vector(), batchItems.slice(0, 6)],
      ['empty+7', c.vector(), batchItems.slice(0, 7)],
      ['fill-25+7', vecOf(25), batchItems.slice(0, 7)],
      ['empty+16', c.vector(), batchItems],
      ['len3+15', vecOf(3), batchItems.slice(1)],
      ['len3+16', c.withMeta(vecOf(3), c.arrayMap('tag', 2)), batchItems],
      ['fill-16+16', vecOf(16), batchItems],
      ['fill-48+16', vecOf(48), batchItems],
      ['fill-1040+16', vecOf(1040), batchItems],
      ['empty+2', c.vector(), ['a', 'b']],
      ['empty+3', c.vector(), ['a', 'b', 'c']],
      ['empty+5', c.vector(), [1, 2, 3, 4, 5]],
      ['empty+32', c.vector(), Array.from({length: 32}, (_, i) => i)],
      ['len3+2', c.withMeta(c.vector(1, 2, 3), c.arrayMap('tag', 1)), [4, 5]],
      ['len3+3', c.withMeta(c.vector(1, 2, 3), c.arrayMap('tag', 2)), [4, 5, 6]],
      ['fill-30+2', c.withMeta(vecOf(30), c.arrayMap('m', 30)), [30, 31]],
      ['fill-29+3', vecOf(29), [29, 30, 31]],
      ['fill-62+2', c.withMeta(vecOf(62), c.arrayMap('m', 62)), [62, 63]],
      ['fill-1054+2', vecOf(1054), [1054, 1055]],
      ['1-elem', vecOf(10), [99]],
    ];
    for (const [label, base, items] of hitCases) {
      const beforeStr = c.prStr(base);
      const beforeHash = c.hash(base);
      const beforeMeta = c.meta(base);
      const { res, vecCells: vc, tailArrays: ta, slices: sl } = measure(() => c.conj(base, ...items));
      const copies = items.length < 7 ? items.length : 1;
      assert.equal(vc, copies, label + ' VectorCell count');
      assert.equal(ta, copies, label + ' tail array count');
      assert.equal(sl, 0, `${label} (imetaOff=${imetaOff}) expected 0 slices, got ${sl}`);
      let expected = base;
      for (const x of items) expected = c.conj(expected, x);
      assert.equal(c.equal(res, expected), true, `${label} value mismatch`);
      assert.equal(c.meta(res), beforeMeta, `${label} meta identity mismatch`);
      assert.equal(c.prStr(base), beforeStr, `${label} mutated base`);
      assert.equal(c.hash(base), beforeHash, `${label} mutated base hash`);
      assert.equal(c.hash(res), c.hash(expected), `${label} hash mismatch`);
      // Follow-up conj after exact tail fill overflows cleanly.
      const next = c.conj(res, 'after');
      assert.equal(c.equal(next, c.conj(expected, 'after')), true, `${label} follow-up conj mismatch`);
    }

    // Overflow & non-ordinary fallbacks match step-by-step conj.
    const sv = c.subvec(vecOf(10), 2, 6);
    const viewAssoc = c.assoc(sv, 0, 999);
    const viewPop = c.pop(sv);
    const entry = c.first(c.arrayMap('k', 'v'));
    const pubSubvec = c.Subvec(c.arrayMap('sv', 1), vecOf(10), 2, 5, null);
    const callerTail = [10, 20];
    let getterReads = 0;
    Object.defineProperty(callerTail, 0, { enumerable: true, get() { getterReads++; return 10; } });
    const pubVec = c.PersistentVector(c.arrayMap('pv', 1), 2, 5, null, callerTail, null);

    for (const [label, base, items] of [
      ['overflow-26+7', vecOf(26), batchItems.slice(0, 7)],
      ['overflow-17+16', vecOf(17), batchItems],
      ['overflow-32+16', vecOf(32), batchItems],
      ['subvec+16', sv, batchItems],
      ['view+16', viewAssoc, batchItems],
      ['map-entry+16', entry, batchItems],
      ['public+16', pubVec, batchItems],
      ['overflow-30+3', vecOf(30), [30, 31, 32]],
      ['overflow-31+2', vecOf(31), [31, 32]],
      ['overflow-32+2', vecOf(32), [32, 33]],
      ['overflow-62+3', vecOf(62), [62, 63, 64]],
      ['overflow-1054+3', vecOf(1054), [1054, 1055, 1056]],
      ['overflow-empty+33', c.vector(), Array.from({length: 33}, (_, i) => i)],
      ['subvec+2', sv, ['x', 'y']],
      ['subvec+3', sv, ['x', 'y', 'z']],
      ['view-assoc+2', viewAssoc, ['a', 'b']],
      ['view-pop+3', viewPop, ['a', 'b', 'c']],
      ['map-entry+2', entry, ['x', 'y']],
      ['pub-subvec+2', pubSubvec, ['x', 'y']],
    ]) {
      const got = c.conj(base, ...items);
      let want = base;
      for (const x of items) want = c.conj(want, x);
      assert.equal(c.equal(got, want), true, `${label} mismatch`);
      assert.equal(c.equal(c.meta(got), c.meta(want)), true, `${label} meta mismatch`);
    }
    // A public tail is copied once even when its elements are accessors.
    getterReads = 0;
    const pvBatch = c.conj(pubVec, ...batchItems);
    const readsBatch = getterReads;
    getterReads = 0;
    const pvStep = steps(c, pubVec);
    assert.equal(c.equal(pvBatch, pvStep), true);
    assert.equal(readsBatch, 1);
    assert.equal(readsBatch, getterReads, 'callerTail getter read count must match step-by-step');
  }

  // 2. Protocol getter lookup timing, accessor-backed builtin rejection,
  //    dispatch-before-storage-access, and pre-edit metadata receivers across
  //    normal (with IMeta tracking both off and on) and declaration-demand runtimes.
  const loadFreshVec = (demand, imetaOff = false, onVecConj) => {
    let vecCells = 0, active = false;
    const realm = vm.createContext({
      __vecCellCount: () => { if (active) vecCells++; },
      __tailArrCount: () => {},
      onVecConj,
    });
    let src = imetaOff ? slicedSrc : instrumentedSrc;
    if (onVecConj) src = src.replace(
      'kindHooks.vecConj = builtinSlot(function (self, item) {', '$& onVecConj(self);'
    );
    const rt = vm.runInContext(src, realm);
    if (demand) rt.setDeclarationDemand(() => {});
    const countCells = fn => { vecCells = 0; active = true; const r = fn(); active = false; return { r, vecCells }; };
    return { rt, countCells, RealmObject: vm.runInContext('Object', realm) };
  };
  const metaKey = 'cljs$core$IMeta$_meta$arity$1$LKEY';
  // An unrelated extension enables IMeta. An instance method runs once,
  // then ordinary vectors inherit its metadata without further dispatch.
  {
    const {rt, countCells} = loadFreshVec(false, true), c = rt.core;
    rt.extendType(c.Symbol, [['IMeta', 0], ['IMeta/-meta', 1, () => 42]]);
    const v = c.vector(1, 2), tag = {}, log = [];
    v[metaKey] = self => { log.push(self); return tag; };
    const {r, vecCells} = countCells(() => c.conj(v, ...batchItems));
    assert.equal(vecCells, 1);
    assert.deepEqual(log, [v]);
    assert.equal(c.meta(r), tag);
  }
  // IMeta can expose every pre-append receiver, even if the first lookup
  // still finds the builtin. Make the change on the last tail read.
  for (const change of ['method', 'own call', 'inherited call', 'Object']) {
    const run = batch => {
      const {rt, countCells, RealmObject} = loadFreshVec(false), c = rt.core;
      const proto = c.PersistentVector.prototype, method = proto[metaKey];
      const log = [], v = c.vector(1, 2);
      Object.defineProperty(v.tail$LKEY, 1, {get() {
        if (change === 'method') {
          Object.defineProperty(proto, metaKey, {get() { log.push(this.cnt$LKEY); return method; }});
        } else if (change === 'Object') {
          Object.defineProperty(RealmObject.prototype, metaKey, {get() {
            log.push('object');
            return self => self.cnt$LKEY;
          }});
        } else {
          const target = change === 'own call' ? method : Object.create(Object.getPrototypeOf(method));
          if (target !== method) Object.setPrototypeOf(method, target);
          Object.defineProperty(target, 'call', {get() {
            log.push('call');
            return (_, self) => self.cnt$LKEY;
          }});
        }
        return 2;
      }});
      const {r, vecCells} = countCells(() => batch ? c.conj(v, ...batchItems) : steps(c, v));
      assert.equal(log.length, batchItems.length - 1);
      return [r.meta$LKEY, log, vecCells];
    };
    assert.deepEqual(run(true), run(false), 'late IMeta ' + change);
  }
  // Only the public input has this method. Once it enables declaration
  // demand, subsequent appends must consult the compiler on each receiver.
  {
    const run = batch => {
      const {rt} = loadFreshVec(false), c = rt.core, v = c.vector(1, 2), log = [];
      v[metaKey] = self => {
        log.push(['input', self.cnt$LKEY]);
        rt.setDeclarationDemand((key, receiver) => log.push([key, receiver.cnt$LKEY]));
        return 42;
      };
      const r = batch ? c.conj(v, ...batchItems) : steps(c, v);
      assert.deepEqual(log.filter(([k]) => k === 'ICollection').map(([, n]) => n), batchItems.slice(0, -1));
      return [r.meta$LKEY, log];
    };
    assert.deepEqual(run(true), run(false));
  }
  // A method.call getter runs before preservedMeta, a storage getter after
  // dispatch. Either can turn off slot-first dispatch or install IMeta.
  for (const [change, field] of [['IMeta', 'call'], ['IMeta', 'meta$LKEY'],
                                 ['demand', 'call'], ['demand', 'meta$LKEY'], ['count', 'cnt$LKEY']]) {
    const run = batch => {
      const calls = [], reads = [];
      const demandOnCall = change === 'demand' && field === 'call';
      const {rt, countCells} = loadFreshVec(false, true, demandOnCall ? self => calls.push(self) : null);
      const c = rt.core, v = c.vector(1, 2);
      if (change === 'count') {
        // A non-numeric count must be coerced only by the original append.
        v.cnt$LKEY = { valueOf() { reads.push(2); return 2; } };
      } else {
        const target = field === 'call' ? c.PersistentVector.prototype.cljs$core$ICollection$_conj$arity$2$LKEY : v;
        const original = target[field];
        Object.defineProperty(target, field, { configurable: true, get() {
          delete target[field];
          if (change === 'demand') rt.setDeclarationDemand((key, receiver) => reads.push([key, receiver?.cnt$LKEY]));
          else rt.extendType(c.PersistentVector, [['IMeta', 0], ['IMeta/-meta', 1, self => {
            reads.push(self.cnt$LKEY);
            return self.cnt$LKEY;
          }]]);
          return original;
        } });
      }
      const {r, vecCells} = countCells(() => batch ? c.conj(v, ...batchItems) : steps(c, v));
      const appendReads = reads.slice();
      if (change === 'demand') {
        assert.deepEqual(appendReads[0], demandOnCall ? ['IMeta', 2] : ['ICollection', 3]);
      }
      // Both paths use preservedMeta, so check the early fallback separately.
      // Only the first append invokes the already selected vector method.
      if (demandOnCall) {
        assert.equal(calls.length, 1, 'demand from call must invoke the selected vector method once');
        assert.equal(calls[0], v);
      }
      return [c.prStr(r), r.meta$LKEY, appendReads, vecCells];
    };
    assert.deepEqual(run(true), run(false), change + ' from ' + field);
  }
  for (const [demand, imetaOff] of [[false, true], [false, false], [true, false]]) {
    const mode = demand ? 'demand' : imetaOff ? 'imeta-off' : 'normal';
    // Construction of the first result can change the second dispatch.
    {
      const { core: c } = loadFreshVec(demand, imetaOff).rt;
      const p = c.PersistentVector.prototype, key = 'cljs$core$ICollection$_conj$arity$2$LKEY';
      const builtin = p[key], v = c.vector(1, 2);
      for (const field of ['hash$LKEY', 'cnt$LKEY', 'shift$LKEY', 'root$LKEY', 'tail$LKEY', 'meta$LKEY']) {
        const append = items => {
          Object.defineProperty(p, field, { configurable: true, set(value) {
            delete p[field];
            this[field] = value;
            p[key] = (_self, x) => c.vector(99, x);
          } });
          try { return c.prStr(items ? c.conj(v, ...items) : c.conj(c.conj(v, 3), 4)); }
          finally { delete p[field]; p[key] = builtin; }
        };
        assert.equal(append(null), '[99 4]');
        assert.equal(append(batchItems), '[99 18]', mode + ' batch ' + field);
        assert.equal(append([3, 4]), '[99 4]', `${mode} ${field} setter`);
      }
    }

    // Slot-first dispatch looks up method.call before metadata and storage.
    // Declaration demand uses conjPath instead of method.call for both arities.
    if (!demand) {
      const { core: c } = loadFreshVec(demand, imetaOff).rt;
      const method = c.PersistentVector.prototype.cljs$core$ICollection$_conj$arity$2$LKEY;
      const v = c.vector(1, 2), log = [];
      Object.defineProperty(v, 'meta$LKEY', { get() { throw Error('storage'); } });
      Object.defineProperty(method, 'call', { configurable: true, get() { throw Error('method.call'); } });
      assert.throws(() => c.conj(v, 3), /method\.call/);
      assert.throws(() => c.conj(v, 3, 4), /method\.call/);
      assert.throws(() => c.conj(v, ...batchItems), /method\.call/);
      delete method.call;
      function custom(receiver, self, x) {
        assert.equal(this, method);
        assert.equal(receiver, self);
        log.push(x);
        return c.vector(99, x);
      }
      method.call = custom;
      assert.equal(c.prStr(c.conj(v, 3, 4, 5)), '[99 5]');
      assert.deepEqual(log, [3, 4, 5]);
      delete method.call;
      const changing = c.vector(1, 2);
      Object.defineProperty(changing, 'meta$LKEY', { get() { method.call = custom; return null; } });
      assert.equal(c.prStr(c.conj(changing, 6, 7)), '[99 7]');
      assert.deepEqual(log, [3, 4, 5, 7]);
      delete method.call;
      const native = method.call;
      let calls = 0;
      Object.defineProperty(method, 'call', { configurable: true, get() {
        assert.equal(this, method);
        return ++calls === 1 ? native : custom;
      } });
      assert.equal(c.prStr(c.conj(c.vector(1), 8, 9)), '[99 9]');
      assert.equal(calls, 2);
      assert.deepEqual(log, [3, 4, 5, 7, 9]);
      calls = 0;
      log.length = 0;
      assert.equal(c.prStr(c.conj(c.vector(1), ...batchItems)), '[99 18]');
      assert.equal(calls, batchItems.length);
      assert.deepEqual(log, batchItems.slice(1));
      delete method.call;
      log.length = 0;
      assert.equal(c.prStr(c.conj(changing, ...batchItems)), '[99 18]');
      assert.deepEqual(log, batchItems.slice(1));
    }

    // The kind slot remains an ordinary property, even without a variadic call.
    {
      const { core: c } = loadFreshVec(demand, imetaOff).rt;
      const p = c.PersistentVector.prototype, k = 'cljs$lang$kind$$LKEY', kind = p[k];
      const v = c.vector(1, 2), reads = [];
      assert.deepEqual(Object.getOwnPropertyDescriptor(p, k),
        { value: kind, writable: true, configurable: true, enumerable: true });
      Object.defineProperty(p, k, { get() { reads.push(this.cnt$LKEY); return kind; } });
      const result = c.conj(v, 3, 4, 5);
      // Declaration demand and IMeta dispatch can consult kind repeatedly.
      assert.deepEqual(imetaOff ? reads : [...new Set(reads)], [2, 3, 4]);
      assert.equal(c.prStr(result), '[1 2 3 4 5]');
      reads.length = 0;
      c.conj(v, ...batchItems);
      assert.deepEqual(imetaOff ? reads : [...new Set(reads)], batchItems.map(x => x - 1));
    }

    // Own getter on instance for ICollection/-conj (custom fn and falsy): read once!
    for (const [label, ret] of [['custom', (_s, x) => ['custom', x]], ['undef', undefined], ['null', null], ['false', false]]) {
      const { rt } = loadFreshVec(demand, imetaOff), c = rt.core;
      const conjKey = Object.getOwnPropertyNames(c.PersistentVector.prototype).find(k => k.includes('ICollection$_conj$arity$2'));
      for (const items of [['a', 'b'], ['a', 'b', 'c'], ['a', 'b', 'c', 'd', 'e'], batchItems]) {
        const v1 = c.vector(1, 2), v2 = c.vector(1, 2);
        let reads1 = 0, reads2 = 0;
        const makeGetter = counter => ({
          configurable: true,
          get() {
            counter();
            return typeof ret === 'function' ? (self, x) => c.vector(ret(self, x)) : ret;
          }
        });
        Object.defineProperty(v1, conjKey, makeGetter(() => reads1++));
        Object.defineProperty(v2, conjKey, makeGetter(() => reads2++));
        const got = c.conj(v1, ...items);
        let want = v2;
        for (const x of items) want = c.conj(want, x);
        assert.equal(c.prStr(got), c.prStr(want), `${mode} own-getter ${label} ${items.length}`);
        assert.equal(reads1, reads2, `${mode} own-getter ${label} ${items.length} read count`);
        if (label === 'custom') assert.equal(reads1, 1, `${mode} own-getter ${label} ${items.length} expected 1 read`);
      }
    }

    // Prototype getter on PersistentVector.prototype returning original builtin slot
    // (and one that switches implementation on subsequent calls):
    // must fire once per conj step with the exact pre-edit vector receiver (never proto),
    // even when IMeta tracking is off (batching fast path active beforehand).
    {
      const { rt, countCells } = loadFreshVec(demand, imetaOff), c = rt.core;
      const proto = c.PersistentVector.prototype;
      const conjKey = Object.getOwnPropertyNames(proto).find(k => k.includes('ICollection$_conj$arity$2'));
      const origDesc = Object.getOwnPropertyDescriptor(proto, conjKey);
      if (imetaOff) {
        const probeBase = c.vector(1, 2);
        const probe = countCells(() => c.conj(probeBase, ...batchItems));
        assert.equal(probe.vecCells, 1, `${mode} fast path must be active before getter install`);
      }
      const log = [];
      Object.defineProperty(proto, conjKey, {
        configurable: true,
        get() {
          log.push(this === proto ? 'proto' : c.count(this));
          return origDesc.value;
        }
      });
      try {
        for (const items of [['a', 'b'], ['a', 'b', 'c'], ['a', 'b', 'c', 'd', 'e'], batchItems]) {
          const base = c.vector(1, 2);
          log.length = 0;
          const got = c.conj(base, ...items), gotLog = log.slice();
          log.length = 0;
          let want = base;
          for (const x of items) want = c.conj(want, x);
          const wantLog = log.slice();
          assert.equal(c.prStr(got), c.prStr(want), `${mode} proto-getter ${items.length}`);
          assert.deepEqual(gotLog, wantLog, `${mode} proto-getter log ${items.length}`);
          assert.equal(gotLog.length, items.length, `${mode} proto-getter call count ${items.length}`);
        }
      } finally {
        Object.defineProperty(proto, conjKey, origDesc);
      }

      // Prototype getter returning builtin on call 1 and a changed custom impl on call 2+.
      let step = 0;
      const changedLog = [];
      Object.defineProperty(proto, conjKey, {
        configurable: true,
        get() {
          step++;
          changedLog.push(this === proto ? 'proto' : [step, c.count(this)]);
          return step === 1 ? origDesc.value : (_self, x) => c.vector('changed', x);
        }
      });
      try {
        for (const items of [['a', 'b'], ['a', 'b', 'c'], ['a', 'b', 'c', 'd', 'e'], batchItems]) {
          const base = c.vector(1, 2);
          step = 0; changedLog.length = 0;
          const got = c.conj(base, ...items), gotLog = changedLog.slice();
          step = 0; changedLog.length = 0;
          let want = base;
          for (const x of items) want = c.conj(want, x);
          const wantLog = changedLog.slice();
          assert.equal(c.prStr(got), c.prStr(want), `${mode} proto-getter-switch ${items.length}`);
          assert.deepEqual(gotLog, wantLog, `${mode} proto-getter-switch log ${items.length}`);
        }
      } finally {
        Object.defineProperty(proto, conjKey, origDesc);
      }

      // Own getter returning builtin that mutates proto[conjKey] on step 1, and own data
      // builtin shadowing a custom proto[conjKey]: step 2 must observe proto[conjKey].
      {
        for (const items of [['a', 'b'], ['a', 'b', 'c'], ['a', 'b', 'c', 'd', 'e'], batchItems]) {
          const v1 = c.vector(1, 2), v2 = c.vector(1, 2);
          const installOwn = (v, onGet) => Object.defineProperty(v, conjKey, {
            configurable: true,
            get() { onGet(); return origDesc.value; }
          });
          let got, want;
          installOwn(v1, () => { proto[conjKey] = (_self, x) => c.vector('mutated', x); });
          try { got = c.conj(v1, ...items); } finally { Object.defineProperty(proto, conjKey, origDesc); }
          installOwn(v2, () => { proto[conjKey] = (_self, x) => c.vector('mutated', x); });
          try {
            want = v2;
            for (const x of items) want = c.conj(want, x);
          } finally { Object.defineProperty(proto, conjKey, origDesc); }
          assert.equal(c.prStr(got), c.prStr(want), `${mode} own-builtin-getter-mutates-proto ${items.length}`);
        }
      }

      // Setter-only accessor on proto[conjKey] must not be treated as a data descriptor.
      {
        Object.defineProperty(proto, conjKey, { configurable: true, set() {} });
        try {
          const base = c.vector(1, 2);
          let gotErr = null, wantErr = null, got = null, want = null;
          try { got = c.conj(base, ...batchItems); } catch (e) { gotErr = e.message; }
          try { want = steps(c, base); } catch (e) { wantErr = e.message; }
          assert.equal(gotErr, wantErr, `${mode} setter-only proto err`);
          if (!gotErr) assert.equal(c.prStr(got), c.prStr(want), `${mode} setter-only proto val`);
        } finally {
          Object.defineProperty(proto, conjKey, origDesc);
        }
      }

      // Sub-prototype inheriting PersistentVector.prototype with getter returning builtin.
      {
        const sub = Object.create(proto);
        const subLog = [];
        Object.defineProperty(sub, conjKey, {
          configurable: true,
          get() { subLog.push(c.count(this)); return origDesc.value; }
        });
        for (const items of [['a', 'b'], ['a', 'b', 'c'], ['a', 'b', 'c', 'd', 'e'], batchItems]) {
          const v1 = c.vector(1, 2), v2 = c.vector(1, 2);
          Object.setPrototypeOf(v1, sub);
          Object.setPrototypeOf(v2, sub);
          subLog.length = 0;
          const got = c.conj(v1, ...items), gotLog = subLog.slice();
          subLog.length = 0;
          let want = v2;
          for (const x of items) want = c.conj(want, x);
          const wantLog = subLog.slice();
          assert.equal(c.prStr(got), c.prStr(want), `${mode} subproto-getter ${items.length}`);
          assert.deepEqual(gotLog, wantLog, `${mode} subproto-getter log ${items.length}`);
        }
      }
    }

    // Dispatch-before-storage-access: a vector with custom -conj and a reflected
    // throwing tail$LKEY (or cnt$LKEY / callerTail$LKEY) getter must succeed under
    // variadic conj just as chained conj succeeds.
    {
      const { rt } = loadFreshVec(demand, imetaOff), c = rt.core;
      const proto = c.PersistentVector.prototype;
      const conjKey = Object.getOwnPropertyNames(proto).find(k => k.includes('ICollection$_conj$arity$2'));
      const origDesc = Object.getOwnPropertyDescriptor(proto, conjKey);
      const trapStorage = v => {
        Object.defineProperty(v, 'tail$LKEY', { configurable: true, get() { throw new Error('tail-boom'); } });
        Object.defineProperty(v, 'callerTail$LKEY', { configurable: true, get() { throw new Error('callerTail-boom'); } });
        Object.defineProperty(v, 'cnt$LKEY', { configurable: true, get() { throw new Error('cnt-boom'); } });
        return v;
      };
      for (const items of [['a', 'b'], ['a', 'b', 'c'], ['a', 'b', 'c', 'd', 'e'], batchItems]) {
        // 1. specify! custom -conj + throwing tail getter
        const vs1 = trapStorage(rt.extendInstance(c.vector(1, 2), [['ICollection', 0], ['ICollection/-conj', 2, (_s, x) => c.vector('spec', x)]], true));
        const vs2 = trapStorage(rt.extendInstance(c.vector(1, 2), [['ICollection', 0], ['ICollection/-conj', 2, (_s, x) => c.vector('spec', x)]], true));
        let wantS = vs2;
        for (const x of items) wantS = c.conj(wantS, x);
        assert.equal(c.prStr(c.conj(vs1, ...items)), c.prStr(wantS), `${mode} throwing-tail specify ${items.length}`);

        // 2. Own getter custom -conj + throwing tail getter
        const vg1 = trapStorage(c.vector(1, 2)), vg2 = trapStorage(c.vector(1, 2));
        let gReads1 = 0, gReads2 = 0;
        Object.defineProperty(vg1, conjKey, { configurable: true, get() { gReads1++; return (_s, x) => c.vector('own-get', x); } });
        Object.defineProperty(vg2, conjKey, { configurable: true, get() { gReads2++; return (_s, x) => c.vector('own-get', x); } });
        let wantG = vg2;
        for (const x of items) wantG = c.conj(wantG, x);
        assert.equal(c.prStr(c.conj(vg1, ...items)), c.prStr(wantG), `${mode} throwing-tail own-getter ${items.length}`);
        assert.equal(gReads1, gReads2, `${mode} throwing-tail own-getter reads ${items.length}`);

        // 3. Prototype custom data -conj + throwing tail getter
        const vp1 = trapStorage(c.vector(1, 2)), vp2 = trapStorage(c.vector(1, 2));
        Object.defineProperty(proto, conjKey, { configurable: true, writable: true, value: (_s, x) => c.vector('proto-custom', x) });
        try {
          let wantP = vp2;
          for (const x of items) wantP = c.conj(wantP, x);
          assert.equal(c.prStr(c.conj(vp1, ...items)), c.prStr(wantP), `${mode} throwing-tail proto-custom ${items.length}`);
        } finally {
          Object.defineProperty(proto, conjKey, origDesc);
        }

        // 4. Prototype getter returning custom -conj + throwing tail getter
        const vpg1 = trapStorage(c.vector(1, 2)), vpg2 = trapStorage(c.vector(1, 2));
        Object.defineProperty(proto, conjKey, { configurable: true, get() { return (_s, x) => c.vector('proto-getter', x); } });
        try {
          let wantPG = vpg2;
          for (const x of items) wantPG = c.conj(wantPG, x);
          assert.equal(c.prStr(c.conj(vpg1, ...items)), c.prStr(wantPG), `${mode} throwing-tail proto-getter ${items.length}`);
        } finally {
          Object.defineProperty(proto, conjKey, origDesc);
        }
      }
    }

    // Pre-edit metadata receivers: extend-type PersistentVector IMeta, Object IMeta, specify! IMeta.
    {
      const { rt } = loadFreshVec(demand, imetaOff), c = rt.core, log = [];
      rt.extendType(c.PersistentVector, [['IMeta', 0], ['IMeta/-meta', 1, self => {
        const n = self.cnt$LKEY;
        log.push(n);
        return c.arrayMap('len', n);
      }]]);
      for (const items of [['a', 'b'], ['a', 'b', 'c'], ['a', 'b', 'c', 'd', 'e'], batchItems]) {
        const base = c.vector(1, 2);
        log.length = 0;
        const got = c.conj(base, ...items), gotLog = log.slice();
        log.length = 0;
        let want = base;
        for (const x of items) want = c.conj(want, x);
        const wantLog = log.slice();
        assert.equal(c.prStr(got), c.prStr(want), `${mode} ext-imeta ${items.length}`);
        assert.deepEqual(gotLog, wantLog, `${mode} ext-imeta receivers ${items.length}`);
        assert.equal(got.meta$LKEY.arr$LKEY[1], want.meta$LKEY.arr$LKEY[1], `${mode} ext-imeta final meta ${items.length}`);
      }
    }
    {
      const { rt, RealmObject } = loadFreshVec(demand, imetaOff), c = rt.core, log = [];
      rt.extendType(RealmObject, [['IMeta', 0], ['IMeta/-meta', 1, self => {
        const n = self.cnt$LKEY;
        log.push(n);
        return c.arrayMap('obj', n);
      }]]);
      const base = c.vector(1, 2);
      log.length = 0;
      const got = c.conj(base, ...batchItems), gotLog = log.slice();
      log.length = 0;
      const want = steps(c, base), wantLog = log.slice();
      assert.equal(c.prStr(got), c.prStr(want), `${mode} obj-imeta`);
      if (!demand) assert.deepEqual(gotLog, batchItems.map(x => x - 1));
      assert.deepEqual(gotLog, wantLog, `${mode} obj-imeta receivers`);
    }
    {
      const { rt } = loadFreshVec(demand, imetaOff), c = rt.core, log = [];
      const base = c.vector(1, 2);
      rt.extendInstance(base, [['IMeta', 0], ['IMeta/-meta', 1, self => {
        log.push(self.cnt$LKEY);
        return c.arrayMap('spec', self.cnt$LKEY);
      }]], true);
      log.length = 0;
      const got = c.conj(base, ...batchItems), gotLog = log.slice();
      log.length = 0;
      const want = steps(c, base), wantLog = log.slice();
      assert.equal(c.prStr(got), c.prStr(want), `${mode} specify-imeta`);
      assert.deepEqual(gotLog, wantLog, `${mode} specify-imeta receivers`);
      assert.equal(c.prStr(c.meta(got)), c.prStr(c.meta(want)), `${mode} specify-imeta meta`);
    }

    // 3. Metadata & storage getter side effects, accessor trap order,
    //    prototype field accessors, intermediate method changes, and externally
    //    supplied Proxies.
    {
      const { rt, countCells } = loadFreshVec(demand, imetaOff), c = rt.core;
      const proto = c.PersistentVector.prototype;
      const conjKey = Object.getOwnPropertyNames(proto).find(k => k.includes('ICollection$_conj$arity$2'));
      const origDesc = Object.getOwnPropertyDescriptor(proto, conjKey);
      if (imetaOff) {
        const probeBase = c.vector(1, 2);
        const probe = countCells(() => c.conj(probeBase, ...batchItems));
        assert.equal(probe.vecCells, 1, `${mode} batching fast path active before getter tests`);
      }

      // 3a. A metadata getter on [1 2] installs prototype -conj returning [99 x]
      //     (and same for cnt/shift/root/tail/sub storage getters and tail[0] element getter).
      for (const field of ['meta$LKEY', 'sub$LKEY', 'cnt$LKEY', 'shift$LKEY', 'root$LKEY', 'tail$LKEY', 'tail[0]']) {
        for (const items of [[3, 4], [3, 4, 5], [3, 4, 5, 6, 7], batchItems]) {
          const install = (v, log) => {
            if (field === 'tail[0]') {
              const t = v.tail$LKEY.slice();
              Object.defineProperty(t, 0, {
                configurable: true, enumerable: true,
                get() { log.push(field); proto[conjKey] = (_s, x) => c.vector(99, x); return 1; }
              });
              v.tail$LKEY = t;
            } else {
              const origVal = v[field];
              Object.defineProperty(v, field, {
                configurable: true, enumerable: true,
                get() { log.push(field); proto[conjKey] = (_s, x) => c.vector(99, x); return origVal; }
              });
            }
            return v;
          };
          const gotLog = [], wantLog = [];
          let got, want;
          const v1 = install(c.vector(1, 2), gotLog);
          try { got = c.conj(v1, ...items); } finally { Object.defineProperty(proto, conjKey, origDesc); }
          const v2 = install(c.vector(1, 2), wantLog);
          try {
            want = v2;
            for (const x of items) want = c.conj(want, x);
          } finally { Object.defineProperty(proto, conjKey, origDesc); }
          assert.equal(c.prStr(got), c.prStr(want), `${mode} ${field}-mutates-proto ${items.length}`);
          assert.equal(c.prStr(got), c.prStr(c.vector(99, items[items.length - 1])), `${mode} ${field} must observe [99 last]`);
          assert.deepEqual(gotLog, wantLog, `${mode} ${field} getter count`);
        }
      }

      // 3b. Metadata getter installs a prototype *getter* on proto[conjKey] returning builtin,
      //     or mutates v.tail$LKEY before step 1 reads it, or extends IMeta.
      {
        const gLog1 = [], gLog2 = [];
        const installProtoGetter = (v, gLog) => Object.defineProperty(v, 'meta$LKEY', {
          configurable: true,
          get() {
            Object.defineProperty(proto, conjKey, {
              configurable: true,
              get() { gLog.push(c.count(this)); return origDesc.value; }
            });
            return null;
          }
        });
        let got, want;
        try { got = c.conj(installProtoGetter(c.vector(1, 2), gLog1), ...batchItems); }
        finally { Object.defineProperty(proto, conjKey, origDesc); }
        try {
          want = steps(c, installProtoGetter(c.vector(1, 2), gLog2));
        } finally { Object.defineProperty(proto, conjKey, origDesc); }
        assert.equal(c.prStr(got), c.prStr(want), `${mode} meta-installs-proto-getter`);
        assert.deepEqual(gLog1, gLog2, `${mode} meta-installs-proto-getter log`);
      }
      {
        const mutateTail = v => Object.defineProperty(v, 'meta$LKEY', {
          configurable: true,
          get() { v.tail$LKEY = [10, 20]; return null; }
        });
        const got = c.conj(mutateTail(c.vector(1, 2)), ...batchItems);
        const want = steps(c, mutateTail(c.vector(1, 2)));
        assert.equal(c.prStr(got), c.prStr(c.vector(10, 20, ...batchItems)), `${mode} meta-mutates-tail`);
        assert.equal(c.prStr(got), c.prStr(want), `${mode} meta-mutates-tail match`);
      }
      {
        // Own data builtin -conj shadowing a custom proto[conjKey]: step 2 must hit custom proto[conjKey].
        for (const items of [[3, 4], [3, 4, 5], [3, 4, 5, 6, 7], batchItems]) {
          const v1 = c.vector(1, 2), v2 = c.vector(1, 2);
          Object.defineProperty(v1, conjKey, { configurable: true, writable: true, value: origDesc.value });
          Object.defineProperty(v2, conjKey, { configurable: true, writable: true, value: origDesc.value });
          proto[conjKey] = (_s, x) => c.vector(77, x);
          let got, want;
          try {
            got = c.conj(v1, ...items);
            want = v2;
            for (const x of items) want = c.conj(want, x);
          } finally { Object.defineProperty(proto, conjKey, origDesc); }
          assert.equal(c.prStr(got), c.prStr(want), `${mode} own-data-builtin-shadows-custom-proto ${items.length}`);
        }
      }

      // 3c. Accessor trap order across meta/sub/cnt/shift/root/tail (normal and throwing tail).
      for (const throwOnTail of [false, true]) {
        const order1 = [], order2 = [];
        const wrapAll = (v, log) => {
          for (const [k, val] of [['meta$LKEY', null], ['sub$LKEY', undefined], ['cnt$LKEY', 2], ['shift$LKEY', 5], ['root$LKEY', []], ['tail$LKEY', [1, 2]]]) {
            Object.defineProperty(v, k, {
              configurable: true,
              get() {
                log.push(k);
                if (throwOnTail && k === 'tail$LKEY') throw new Error('tail-order-boom');
                return val;
              }
            });
          }
          return v;
        };
        let got = null, want = null, err1 = null, err2 = null;
        try { got = c.conj(wrapAll(c.vector(1, 2), order1), 3, 4); } catch (e) { err1 = e.message; }
        try { want = c.conj(c.conj(wrapAll(c.vector(1, 2), order2), 3), 4); } catch (e) { err2 = e.message; }
        assert.equal(err1, err2, `${mode} trap-order throw=${throwOnTail} err`);
        if (!err1) assert.equal(c.prStr(got), c.prStr(want), `${mode} trap-order val`);
        assert.deepEqual(order1, order2, `${mode} trap-order throw=${throwOnTail} log`);
        order1.length = order2.length = 0;
        err1 = err2 = null;
        try { got = c.conj(wrapAll(c.vector(1, 2), order1), ...batchItems); } catch (e) { err1 = e.message; }
        try { want = batchItems.reduce((r, x) => c.conj(r, x), wrapAll(c.vector(1, 2), order2)); } catch (e) { err2 = e.message; }
        assert.equal(err1, err2, `${mode} batch trap-order error`);
        if (!err1) assert.equal(c.prStr(got), c.prStr(want), `${mode} batch trap-order value`);
        assert.deepEqual(order1, order2, `${mode} batch trap-order log`);
      }

      // 3d. Prototype sub$LKEY getter and meta$LKEY setter must match sequential conj.
      {
        const sLog1 = [], sLog2 = [];
        let activeLog = sLog1;
        Object.defineProperty(proto, 'sub$LKEY', {
          configurable: true,
          get() { activeLog.push(c.count(this)); return undefined; }
        });
        try {
          const got = c.conj(c.vector(1, 2), ...batchItems);
          activeLog = sLog2;
          const want = steps(c, c.vector(1, 2));
          assert.equal(c.prStr(got), c.prStr(want), `${mode} proto-sub-getter val`);
          assert.deepEqual(sLog1, sLog2, `${mode} proto-sub-getter log`);
        } finally {
          delete proto.sub$LKEY;
        }
      }

      // 3e. Externally supplied Proxies: trap order, no spurious getPrototypeOf/gopd/has,
      //     custom -conj via get trap, meta-trap mutating proto, undefined kind, Proxy tail, revoked Proxy.
      for (const items of [[3, 4], [3, 4, 5], [3, 4, 5, 6, 7], batchItems]) {
        // Transparent logging Proxy
        const tLog1 = [], tLog2 = [];
        const mkTransparent = log => new Proxy(c.vector(1, 2), {
          get(t, k, r) { log.push('get:' + String(k)); return Reflect.get(t, k, r); },
          getPrototypeOf(t) { log.push('getPrototypeOf'); return Reflect.getPrototypeOf(t); },
          getOwnPropertyDescriptor(t, k) { log.push('gopd:' + String(k)); return Reflect.getOwnPropertyDescriptor(t, k); },
          has(t, k) { log.push('has:' + String(k)); return Reflect.has(t, k); },
        });
        const gT = c.conj(mkTransparent(tLog1), ...items);
        let wT = mkTransparent(tLog2);
        for (const x of items) wT = c.conj(wT, x);
        assert.equal(c.prStr(gT), c.prStr(wT), `${mode} proxy-transparent ${items.length}`);
        if (!demand) assert.deepEqual(tLog1, tLog2, `${mode} proxy-transparent traps ${items.length}`);

        // Throwing getPrototypeOf / getOwnPropertyDescriptor / has Proxy
        const mkStrict = () => new Proxy(c.vector(1, 2), {
          getPrototypeOf() { throw new Error('unexpected-getPrototypeOf'); },
          getOwnPropertyDescriptor() { throw new Error('unexpected-gopd'); },
          has() { throw new Error('unexpected-has'); },
        });
        const gS = c.conj(mkStrict(), ...items);
        let wS = mkStrict();
        for (const x of items) wS = c.conj(wS, x);
        assert.equal(c.prStr(gS), c.prStr(wS), `${mode} proxy-throwing-meta-traps ${items.length}`);

        // Proxy intercepting -conj
        const cLog1 = [], cLog2 = [];
        const mkConjProxy = log => new Proxy(c.vector(1, 2), {
          get(t, k, r) {
            log.push('get:' + String(k));
            if (k === conjKey) return (_s, x) => c.vector(88, x);
            return Reflect.get(t, k, r);
          },
          getPrototypeOf() { throw new Error('unexpected-getPrototypeOf'); },
          getOwnPropertyDescriptor() { throw new Error('unexpected-gopd'); },
        });
        const gC = c.conj(mkConjProxy(cLog1), ...items);
        let wC = mkConjProxy(cLog2);
        for (const x of items) wC = c.conj(wC, x);
        assert.equal(c.prStr(gC), c.prStr(wC), `${mode} proxy-custom-conj ${items.length}`);
        if (!demand) assert.deepEqual(cLog1, cLog2, `${mode} proxy-custom-conj traps ${items.length}`);

        // Proxy intercepting meta$LKEY to install proto -conj
        const mkMetaMutProxy = () => new Proxy(c.vector(1, 2), {
          get(t, k, r) {
            if (k === 'meta$LKEY') proto[conjKey] = (_s, x) => c.vector(99, x);
            return Reflect.get(t, k, r);
          }
        });
        let gM, wM;
        try { gM = c.conj(mkMetaMutProxy(), ...items); } finally { Object.defineProperty(proto, conjKey, origDesc); }
        try {
          wM = mkMetaMutProxy();
          for (const x of items) wM = c.conj(wM, x);
        } finally { Object.defineProperty(proto, conjKey, origDesc); }
        assert.equal(c.prStr(gM), c.prStr(wM), `${mode} proxy-meta-mutates-proto ${items.length}`);

        // Proxy wrapping tail array whose get trap on '0' mutates proto -conj
        const mkTailProxy = () => {
          const v = c.vector(1, 2);
          v.tail$LKEY = new Proxy([1, 2], {
            get(t, k, r) {
              if (k === '0') proto[conjKey] = (_s, x) => c.vector(99, x);
              return Reflect.get(t, k, r);
            }
          });
          return v;
        };
        let gPT, wPT;
        try { gPT = c.conj(mkTailProxy(), ...items); } finally { Object.defineProperty(proto, conjKey, origDesc); }
        try {
          wPT = mkTailProxy();
          for (const x of items) wPT = c.conj(wPT, x);
        } finally { Object.defineProperty(proto, conjKey, origDesc); }
        assert.equal(c.prStr(gPT), c.prStr(wPT), `${mode} proxy-tail-mutates-proto ${items.length}`);
      }
      // Revoked Proxy throws TypeError matching sequential conj
      {
        const { proxy: rev1, revoke: revoke1 } = Proxy.revocable(c.vector(1, 2), {});
        const { proxy: rev2, revoke: revoke2 } = Proxy.revocable(c.vector(1, 2), {});
        revoke1(); revoke2();
        let e1 = null, e2 = null;
        try { c.conj(rev1, ...batchItems); } catch (e) { e1 = e.name; }
        try { steps(c, rev2); } catch (e) { e2 = e.name; }
        assert.equal(e1, 'TypeError', `${mode} revoked-proxy throws TypeError`);
        assert.equal(e1, e2, `${mode} revoked-proxy err matches sequential`);
      }
    }
  }
  console.log('variadic_vector_conj_single_tail_copy');
}

// A variadic array-map assoc may write only into its own fresh array (light-cljs-1266).
{
  const source = fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8');
  const arr = 'arr$LKEY', slot = 'cljs$core$IAssociative$_assoc$arity$3$LKEY';
  const steps = (c, base, pairs) => {
    for (let i = 0; i < pairs.length; i += 2)
      base = c.assoc(base, pairs[i], i + 1 < pairs.length ? pairs[i + 1] : null);
    return base;
  };

  // Count the actual backing arrays passed to cells, including a nil start.
  // An accidental trip through a transient or the HAMT edit code fails here.
  {
    const copies = new Set();
    const instrumented = source
      .replace('function ArrayMapCell(cnt, arr) {', '$& copies.add(arr);')
      .replace(/function (Transient(?:Array|Hash)MapCell|editableTransient|hashMapBatchStep|hashNodeAssoc)\([^)]*\) \{/g,
        '$& throw Error("unexpected $1");');
    const {core: c} = eval(instrumented);
    const tag = {}, original = c.vector(1), equal = c.vector(1);
    const base = c.withMeta(c.arrayMap(original, 0, 'a', 1), tag);
    const before = Object.freeze(base[arr]);
    const pairs = [equal, 1, 2, 3, 'a', 4, 2, 5, 'b'];
    for (const input of [base, null]) {
      copies.clear();
      const result = c.assoc(input, ...pairs);
      assert.equal(copies.size, 1);
      assert.ok(copies.has(result[arr]));
      assert.notEqual(result[arr], before);
      assert.deepEqual(result[arr], input ? [original, 1, 'a', 4, 2, 5, 'b', null] : [equal, 1, 2, 5, 'a', 4, 'b', null]);
      assert.equal(result[arr][0], input ? original : equal);
      assert.equal(c.meta(result), input ? tag : null);
      assert.deepEqual(before, [original, 0, 'a', 1]);
      assert.equal(base[arr], before);
    }
    // Short calls and keys that can run application code keep ordinary dispatch.
    copies.clear();
    c.assoc(base, 1, 1, 2, 2, 3, 3, 4, 4);
    assert.equal(copies.size, 4);
    copies.clear();
    c.assoc(base, 1, 1, equal, 2, 3, 3, 4, 4, 5, 5);
    assert.equal(copies.size, 5);

    // An ordinary insertion can also copy straight into the final storage.
    // A full slice followed by push would grow the just-copied backing.
    const slice = Array.prototype.slice;
    let slices = 0, added;
    copies.clear();
    Array.prototype.slice = function (...args) { slices++; return slice.apply(this, args); };
    try { added = c.assoc(base, 2, 3); } finally { Array.prototype.slice = slice; }
    assert.equal(slices, 0);
    assert.equal(copies.size, 1);
    assert.ok(copies.has(added[arr]));
    assert.deepEqual(added[arr], [original, 0, 'a', 1, 2, 3]);
    assert.equal(c.meta(added), tag);
    assert.deepEqual(before, [original, 0, 'a', 1]);
  }

  for (const demand of [false, true]) {
    const rt = (0, eval)(source), c = rt.core;
    if (demand) rt.setDeclarationDemand(() => {});
    const tag = {}, base = c.withMeta(c.arrayMap(-0, 0, undefined, 1), tag);
    const result = c.assoc(base, 0, 2, null, 3, NaN, 4, NaN, 5, 0, 6, 'last');
    assert.deepEqual(result[arr], [-0, 6, undefined, 3, NaN, 4, NaN, 5, 'last', null]);
    assert.deepEqual(base[arr], [-0, 0, undefined, 1]);
    assert.equal(c.meta(result), tag);
    const tagged = c.withMeta(c.arrayMap(), undefined);
    assert.equal(c.meta(c.assoc(tagged, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6)), undefined);

    const eight = Array.from({length: 8}, (_, i) => [i, i]).flat();
    for (const m of [c.withMeta(c.arrayMap(...eight), tag), new c.PersistentArrayMap(tag, 8, eight, null)]) {
      for (const pos of [-1, 0, 1, 3, 4, 5]) {
        const pairs = Array.from({length: 6}, (_, i) => [pos === i ? 8 : 0, 100 + i]).flat();
        const got = c.assoc(m, ...pairs), expected = steps(c, m, pairs);
        assert.ok(got instanceof (pos < 0 ? c.PersistentArrayMap : c.PersistentHashMap));
        assert.equal(c.prStr(got), c.prStr(expected));
        assert.equal(c.meta(got), tag);
        assert.equal(c.get(m, 0), 0);
        assert.equal(c.count(m), 8);
        if (pos >= 0) assert.ok(c.dissoc(got, 8) instanceof c.PersistentHashMap);
      }
    }
    const pairs = [0, 'a', 0, 'b', 1, 1, 2, 2, 3, 3];
    const raw = [0, 0, 0, 1], pub = new c.PersistentArrayMap(tag, 2, raw, 7);
    assert.deepEqual(c.assoc(pub, ...pairs)[arr], steps(c, pub, pairs)[arr]);
    assert.deepEqual(raw, [0, 0, 0, 1]);
  }

  // Observable inputs get exactly the reads of the original operation.
  // A custom slice or species can expose its output after just one edit.
  for (const mode of ['slice', 'species', 'ordinary']) {
    const {core: c} = (0, eval)(source);
    const run = op => {
      const log = [], m = c.arrayMap(0, 1, 1, 2), a = m[arr];
      delete a[3];
      let seen;
      if (mode === 'slice') a.slice = function () {
        log.push('slice');
        return seen = Array.prototype.slice.call(this);
      };
      if (mode === 'species') a.constructor = {
        get [Symbol.species]() { log.push('species'); return function (n) { return seen = new Array(n); }; }
      };
      const input = m[arr] = new Proxy(a, {
        get(t, k, r) { log.push(['get', k]); return Reflect.get(t, k, r); },
        has(t, k) { log.push(['has', k]); return k in t; },
      });
      // Compare a three-argument insertion with the original slice and push.
      if (op === 'insert' || op === 'native') {
        let result;
        if (op === 'native') {
          for (let i = 0, n = input.length; i < n; i += 2) void input[i];
          void input.length; // promotion check
          result = input.slice();
          result.push(2, 3);
        } else result = c.assoc(m, 2, 3)[arr];
        if (seen) assert.equal(result, seen);
        assert.equal(3 in result, false);
        assert.equal(a.length, 4);
        return [log, result];
      }
      const receiver = new Proxy(m, {
        get(t, k, r) { log.push(['map', k]); return Reflect.get(t, k, r); },
        getPrototypeOf() { throw Error('unexpected prototype probe'); },
        getOwnPropertyDescriptor() { throw Error('unexpected descriptor probe'); },
      });
      const batch = op === 'batch', pairs = [0, 11, 0, 22, 2, 33, 3, 44, 4, 55];
      // assocOf reads the receiver kind before the first ordinary dispatch.
      if (!batch) void receiver.cljs$lang$kind$$LKEY;
      const edited = batch ? c.assoc(receiver, ...pairs) : steps(c, receiver, pairs);
      if (seen) {
        assert.equal(seen.length, 4);
        assert.equal(seen[1], 11);
        assert.notEqual(seen, edited[arr]);
      }
      assert.equal(3 in edited[arr], false);
      return [log, edited[arr]];
    };
    assert.deepEqual(run('insert'), run('native'), mode);
    assert.deepEqual(run('batch'), run('steps'), mode);
  }

  // Getters and callbacks can retain earlier versions or change the next
  // dispatch. Compare their ordered observations to separate assoc calls.
  for (const mode of ['slot', 'call', 'metadata', 'setter', 'equality', 'IMeta']) {
    const run = batch => {
      const rt = (0, eval)(source), c = rt.core, m = c.arrayMap(0, 0);
      const p = Object.getPrototypeOf(m), saved = p[slot], log = [], versions = [];
      const observe = (self, k, v) => {
        log.push(['assoc', k, v]);
        versions.push(self);
        return Reflect.apply(saved, self, [self, k, v]);
      };
      const pairs = [0, 10, 1, 11, 2, 12, 3, 13, 4, 14, 5, 15, 6, 16];
      if (mode === 'slot') Object.defineProperty(m, slot, {get() { log.push('slot'); return false; }});
      if (mode === 'call') Object.defineProperty(saved, 'call', {get() {
        log.push('call');
        return (_this, ...args) => observe(...args);
      }});
      if (mode === 'metadata') Object.defineProperty(m, 'meta$LKEY', {get() {
        log.push('meta');
        p[slot] = observe;
        return 42;
      }});
      if (mode === 'IMeta') rt.extendType(c.PersistentArrayMap, [
        ['IMeta', 0, null],
        ['IMeta/-meta', 1, self => { versions.push(self); return versions.length; }],
      ]);
      if (mode === 'setter') Object.defineProperty(p, arr, {configurable: true, set(a) {
        versions.push(this);
        delete p[arr];
        this[arr] = a;
      }});
      if (mode === 'equality') {
        class K {}
        rt.extendType(K, [['IEquiv', 0, null], ['IEquiv/-equiv', 2, (_, k) => {
          log.push(['equal', k]);
          p[slot] = observe;
          return k === 2;
        }]]);
        pairs[10] = new K();
      }
      const r = batch ? c.assoc(m, ...pairs) : steps(c, m, pairs);
      assert.ok(log.length || versions.length);
      return [log, versions.map(v => v[arr]), r[arr], c.meta(r), m[arr]];
    };
    assert.deepEqual(run(true), run(false), mode);
  }

  // The ninth distinct insertion hashes the keys seen so far, including
  // overwrites at size eight. Its callbacks can change dispatch for pair six.
  {
    const rt = (0, eval)(source), c = rt.core, log = [];
    class Key {}
    rt.extendType(Key, [['IHash', 0, null], ['IHash/-hash', 1, () => {
      log.push('hash');
      c.PersistentHashMap.prototype[slot] = (m, k, v) => {
        log.push([c.count(m), c.get(m, 0), c.get(m, 7), k, v]);
        return m;
      };
      return 77;
    }]]);
    const m = c.arrayMap(new Key(), 0, 0, 0, 1, 1, 2, 2, 3, 3);
    const edited = c.assoc(m, 4, 40, 5, 50, 6, 60, 0, 10, 7, 70, 8, 80);
    assert.deepEqual(log, ['hash', [9, 10, 70, 8, 80]]);
    assert.equal(c.count(edited), 9);
    assert.equal(c.count(m), 5);
  }
  console.log('variadic_array_map_assoc_single_copy');
}

// A miss still returns a fresh map. Count distinct arrays, including the
// first missed or repeated key, without counting the input (light-cljs-1267).
{
  const source = fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8');
  const sliced = source.replaceAll('hostExt.p0 = hostExt.p1 = -1; hostExt.fn = hostExt.seq = hostExt.imeta.on = hostExt.imeta.seq = hostExt.imeta.wm = true;', '');
  assert.notEqual(sliced, source);
  const arr = 'arr$LKEY', slot = 'cljs$core$IMap$_dissoc$arity$2$LKEY';
  const steps = (c, m, keys) => keys.reduce((v, k) => c.dissoc(v, k), m);
  {
    const copies = new Set();
    const rt = eval(sliced
      .replace('function ArrayMapCell(cnt, arr) {', '$& copies.add(arr);')
      .replace(/function (Transient(?:Array|Hash)MapCell|editableTransient|hashNodeRemove)\([^)]*\) \{/g,
        '$& throw Error("unexpected $1");'));
    const c = rt.core, tag = {}, keep = {}, val = {};
    const base = c.withMeta(c.arrayMap('a', 1, keep, val, undefined, 2, -0, 3, 'z', 4, 5, 5, 6, 6, 7, 7), tag);
    const before = Object.freeze(base[arr]);
    const dup = rt.mapFromShape({keys: [1, 2, 2, 3, 4, 2]}, ['a', 'b', 'c', 'd', 'e', 'f']);
    for (const [m, keys, expected] of [
      [base, ['a', 0, null, 'a', 5, 7], [keep, val, 'z', 4, 6, 6]],
      [base, ['?', 0, undefined, NaN, 'z', 6], ['a', 1, keep, val, 5, 5, 7, 7]],
      [base, ['?', NaN, 8, 8, 8, 9], before],
      [dup, [9, 2, 9, 9, 9, 9], [1, 'a', 3, 'd', 4, 'e', undefined, undefined, undefined, undefined]],
      [dup, [1, 2, null, undefined, 4, 3, 3], []],
    ]) {
      const separate = steps(c, m, keys);
      copies.clear();
      const r = c.dissoc(m, ...keys);
      assert.equal(copies.size, 1);
      assert.ok(copies.has(r[arr]));
      assert.notEqual(r, m);
      assert.notEqual(r[arr], m[arr]);
      assert.deepEqual(r[arr], expected);
      assert.deepEqual(r[arr], separate[arr]);
      assert.equal(c.count(r), expected.length / 2);
      assert.equal(c.meta(r), c.meta(m));
      if (m === base) assert.equal(c.get(r, keep), val);
    }
    assert.equal(base[arr], before);
    assert.deepEqual(dup[arr], [1, 'a', 2, 'b', 2, 'c', 3, 'd', 4, 'e', 2, 'f']);
    for (const nil of [null, undefined]) assert.equal(c.dissoc(nil, 1, 2, 3, 4, 5, 6), nil);
    const tagged = c.withMeta(c.arrayMap('x', 1, 'y', 2), undefined);
    copies.clear();
    const empty = c.dissoc(tagged, 'x', 'x', 'y');
    assert.equal(copies.size, 1);
    assert.equal(c.count(empty), 0);
    assert.equal(c.meta(empty), undefined);
    copies.clear();
    c.dissoc(base, 'a', 'z');
    assert.equal(copies.size, 2);
    for (const size of [3, 4]) {
      const input = c.arrayMap(...[0, 0, 1, 1, 2, 2, 3, 3].slice(0, size * 2));
      copies.clear();
      const r = c.dissoc(input, 2, 0, 1);
      assert.equal(copies.size, size === 3 ? 3 : 1);
      assert.deepEqual(r[arr], size === 3 ? [] : [3, 3]);
    }
    // Short runs that start with a miss use the ordinary slice. A long
    // run can pay for checking that the first copy is private.
    const one = c.arrayMap(0, 1);
    copies.clear();
    const missed = c.dissoc(one, 1, 2, 3);
    assert.equal(copies.size, 3);
    assert.notEqual(missed, one);
    assert.notEqual(missed[arr], one[arr]);
    assert.deepEqual(missed[arr], [0, 1]);
    for (const n of [3, 5, 6]) {
      const keys = [99, 5, 6, 7, 0, 'a'].slice(0, n);
      const separate = steps(c, base, keys);
      copies.clear();
      const r = c.dissoc(base, ...keys);
      assert.equal(copies.size, n === 6 ? 1 : n);
      assert.deepEqual(r[arr], separate[arr]);
      assert.equal(c.meta(r), tag);
    }
  }

  // Native slice coerces length before IsArray. Revocation during that
  // coercion must throw before the outer proxy can observe a constructor read.
  // A non-array borrowing slice also skips constructor, without rereading length.
  for (const revoke of [true, false]) {
    const {core: c} = (0, eval)(sliced), keys = [1, 2, 3, 4, 5, 6];
    const run = variadic => {
      const m = c.arrayMap(0, 1), log = [];
      const inner = Proxy.revocable(revoke ? m[arr] : {0: 0, 1: 1, length: 2, slice: Array.prototype.slice}, {});
      let lengths = 0;
      m[arr] = new Proxy(inner.proxy, {
        get(t, k, r) {
          log.push(k);
          if (k === 'length' && ++lengths === 3) return {valueOf() {
            log.push('coerce');
            if (revoke) inner.revoke();
            return 2;
          }};
          if (k === 'constructor') throw Error('unexpected constructor read');
          return Reflect.get(t, k, r);
        },
      });
      const edit = () => variadic ? c.dissoc(m, ...keys) : steps(c, m, keys);
      if (revoke) assert.throws(edit, TypeError);
      else assert.deepEqual(edit()[arr], [0, 1]);
      return log;
    };
    const separate = run(false);
    assert.deepEqual(run(true), separate);
  }

  // An extension from another copy of the runtime reaches the same boxed
  // primitive prototype without updating our host extension flags.
  {
    const vm = require('node:vm'), realm = vm.createContext({});
    const {core: c} = vm.runInContext(sliced, realm), other = vm.runInContext(sliced, realm);
    const m = c.arrayMap(0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6);
    other.extendType(vm.runInContext('Number', realm), [
      ['IEquiv', 0, null], ['IEquiv/-equiv', 2, (x, y) => x === 2 && y === 6],
    ]);
    const result = c.dissoc(m, 0, 1, 2);
    assert.deepEqual(result[arr], steps(c, m, [0, 1, 2])[arr]);
    assert.equal(c.get(result, 6, 'removed'), 'removed');
  }
  // Compare dispatch and all exposed versions with separate calls. The
  // first search, the copy itself and metadata can each change the next call.
  for (const mode of ['receiver', 'slot', 'call', 'setter', 'metadata', 'IMeta', 'IEquiv',
    'first', 'later', 'throw', 'public', 'slice', 'species', 'hole']) {
    const run = variadic => {
      const rt = (0, eval)(sliced), c = rt.core, log = [], versions = [];
      const tag = {}, keys = [0, 1, 2, 3, 4, 5, 6], raw = [0, 'a', 1, 'b', 1, 'c', 2, 'd'];
      let m = c.withMeta(c.arrayMap(0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6), tag);
      const p = Object.getPrototypeOf(m), saved = p[slot];
      const observe = (v, k) => {
        log.push(['dissoc', k]);
        versions.push(v[arr]);
        return Reflect.apply(saved, v, [v, k]);
      };
      if (mode === 'receiver') m = new Proxy(m, {
        get(t, k, r) { log.push(k); return Reflect.get(t, k, r); },
        getPrototypeOf() { throw Error('unexpected prototype probe'); },
        getOwnPropertyDescriptor() { throw Error('unexpected descriptor probe'); },
      });
      if (mode === 'slot') Object.defineProperty(m, slot, {get() { log.push('slot'); return false; }});
      if (mode === 'call') Object.defineProperty(saved, 'call', {get() {
        log.push('call');
        return (_this, ...args) => observe(...args);
      }});
      if (mode === 'setter') Object.defineProperty(p, arr, {configurable: true, set(a) {
        versions.push(a);
        delete p[arr];
        this[arr] = a;
      }});
      if (mode === 'metadata') Object.defineProperty(m, 'meta$LKEY', {get() {
        log.push('meta');
        p[slot] = observe;
        return tag;
      }});
      if (mode === 'IMeta') rt.extendType(c.PersistentArrayMap, [
        ['IMeta', 0, null], ['IMeta/-meta', 1, v => versions.push(v[arr])],
      ]);
      if (mode === 'IEquiv') Object.defineProperty(m, 'meta$LKEY', {get() {
        rt.extendType('number', [['IEquiv', 0, null], ['IEquiv/-equiv', 2, (x, y) => {
          log.push([x, y]);
          return y === 6;
        }]]);
        return tag;
      }});
      if (mode === 'first' || mode === 'later' || mode === 'throw') {
        const probe = rt.keyword(null, 'probe');
        probe.cljs$core$IEquiv$_equiv$arity$2$LKEY = (_, k) => {
          log.push(['equiv', k]);
          if (mode === 'throw') throw Error('probe');
          p[slot] = observe;
          return k === (mode === 'first' ? 0 : 5);
        };
        keys[mode === 'first' ? 0 : 5] = probe;
      }
      const traced = a => new Proxy(a, {
        get(t, k, r) { log.push(['get', k]); return Reflect.get(t, k, r); },
        has(t, k) { log.push(['has', k]); return k in t; },
      });
      if (mode === 'public') m = new c.PersistentArrayMap(tag, 4, traced(raw), 42);
      if (mode === 'slice' || mode === 'species' || mode === 'hole') {
        keys[0] = 99;
        const a = m[arr];
        if (mode === 'slice') a.slice = function () {
          const copy = Array.prototype.slice.call(this);
          versions.push(copy);
          return copy;
        };
        if (mode === 'species') a.constructor = {
          get [Symbol.species]() { log.push('species'); return function (n) {
            const copy = new Array(n);
            versions.push(copy);
            return copy;
          }; }
        };
        if (mode === 'hole') delete a[1];
        m[arr] = traced(a);
      }
      const edit = () => variadic ? c.dissoc(m, ...keys) : steps(c, m, keys);
      if (mode === 'throw') { assert.throws(edit, /probe/); return log; }
      const r = edit();
      assert.ok(log.length || versions.length);
      return [log.slice(), versions, r[arr], c.count(r), c.meta(r), Array.from(m[arr]), raw];
    };
    assert.deepEqual(run(true), run(false), mode);
  }
  console.log('variadic_array_map_dissoc_single_copy');
}

// Shared record defaults belong to the slice. Overrides belong to one type.
{
  const source = fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8');
  const r = (0, eval)(source.replace('return Object.freeze({setDeclarationDemand, ',
    'return Object.freeze({defineType, installUserMethods, setDeclarationDemand, '));
  const core = r.core, k = name => r.keyword(null, name);
  const lookup = 'cljs$core$ILookup$_lookup$arity$3$LKEY';
  const a = k('a'), b = k('b');
  const A = r.defineType(function (x) { this.a = x; }, 'sample/A a', [
    ['ILookup/-lookup', 3, () => 'body'], ['IHash/-hash', 1, () => 71],
    ['IEquiv/-equiv', 2, () => false], ['Object/toString', 1, self => String(self.a)],
    ['IFn', 0, null], ['IFn/-invoke', 1, self => self.a]
  ], 1);
  const B = r.defineType(function (x) { this.b = x; }, 'sample/B b', [], 1, null, null, true);
  const Plain = r.defineType(function () {}, 'sample/Plain', []);
  const x = new A(7), y = new B(8);
  assert.equal(x.constructor, A);
  assert.equal(core.isRecord(x), true);
  assert.equal(core.isRecord(new Plain()), false);
  assert.equal(Object.getPrototypeOf(A.prototype), Object.getPrototypeOf(B.prototype));
  assert.equal(core.first(core.bases(A.prototype)), Object.prototype);
  assert.equal(core.first(core.bases(x)), A.prototype);
  assert.equal(Object.hasOwn(A.prototype, lookup), false);
  assert.equal(x[lookup], y[lookup]);
  assert.equal(declares(x, 'IRecord'), true);
  assert.equal(x['cljs$core$IRecord$$LKEY'], undefined);
  assert.ok(y['cljs$core$IRecord$$LKEY']);
  assert.equal(core.get(x, a), 7);
  assert.equal(core.get(y, b), 8);
  assert.equal(core.equal(x, new A(7)), true);
  assert.equal(core.equal(x, y), false);
  assert.notEqual(r.hash(x), 71);
  assert.equal(x.call(null), 7);
  assert.equal(String(x), '7');
  const change = () => r.extendType(A, [['ILookup/-lookup', 3, () => 'extended']]);
  const {patches} = r.declarationTransaction(change, true);
  assert.equal(core.get(x, a, 0), 'extended');
  assert.equal(Object.getOwnPropertyDescriptor(A.prototype, lookup).enumerable, false);
  r.applyDeclarationPatches(patches, false);
  assert.equal(core.get(x, a, 0), 7);
  change();
  assert.equal(core.get(x, a, 0), 'extended');
  assert.equal(core.get(y, b, 0), 8);
  const marker = 'sample$P$$LKEY';
  r.installUserMethods(B.prototype, [[marker]]);
  assert.equal(core.satisfies(r.protocol('sample/P'), y), true);
  const f = r.protocolMethod('sample/P/f', null, [1, 2], false, null, null, true, ['p1', 'p2'], true);
  r.installUserMethods(B.prototype, [['p1', 1, function () { return this.b; }], ['p2', 2, (self, v) => self.b + v]]);
  assert.equal(f(y), 8);
  assert.equal(f(y, 2), 10);
  assert.equal(Object.getOwnPropertyDescriptor(B.prototype, 'p1').enumerable, true);
  const journal = r.declarationTransaction(() => r.installUserMethods(B.prototype, [['p3', 3, () => 3]]), true);
  assert.equal(Object.getOwnPropertyDescriptor(B.prototype, 'p3').enumerable, false);
  r.applyDeclarationPatches(journal.patches, false);
  assert.equal(Object.hasOwn(B.prototype, 'p3'), false);
  for (const Host of [Object, String, Number, Boolean, Symbol, BigInt, Array, Function, RegExp, Date, Error, Map, Set]) {
    const slot = 'sample$Host$method$arity$1$LKEY';
    try {
      r.installUserMethods(Host.prototype, [[slot, 1, () => 1]]);
      assert.equal(Object.getOwnPropertyDescriptor(Host.prototype, slot).enumerable, false);
      delete Host.prototype[slot];
      r.extendType(Host, [[slot, 1, () => 1]]);
      assert.equal(Object.getOwnPropertyDescriptor(Host.prototype, slot).enumerable, false);
    } finally {
      delete Host.prototype[slot];
    }
  }
  assert.throws(() => f(x), /No protocol method sample\/f /);
  assert.throws(() => f(y, 1, 2), /Invalid arity/);
  const reified = r.reify('special', ['__proto__', 'x'], [42, 7], () => []);
  assert.equal(Object.hasOwn(reified, '__proto__'), true);
  assert.equal(reified.__proto__, 42);
  assert.equal(reified.x, 7);
  for (let n = 0; n <= 5; n++) {
    const fields = Array.from({length: n}, (_, i) => 'f' + i);
    const Type = r.makeType(fields, [], true, null, 'sample/R' + n, null, function (...args) {
      fields.forEach((field, i) => { this[field] = args[i]; });
      [this.__meta, this.__extmap, this.__hash] = args.slice(n);
    });
    const map = core.hashMap(...fields.flatMap((field, i) => [k(field), i]));
    const value = r.recordFromMap(Type, map);
    assert.equal(value.__extmap, null);
    assert.equal(core.get(r.recordFromMap(Type, core.assoc(map, a, 42)), a), 42);
    fields.forEach((field, i) => assert.equal(core.get(value, k(field)), i));
  }
}

// A supplied marker slot must agree with a direct predicate even when
// no protocol object has been constructed yet.
{
  const key = "checks/Marker", slot = "$abcd1234x";
  const receiver = {};
  runtime.extendInstance(receiver, [[slot]], true);
  assert.equal(runtime.protocolPredicate(null, key, receiver, slot), true);
  const proto = runtime.protocol(key, slot);
  assert.equal(runtime.protocolPredicate(proto, key, receiver, false), true);
  assert.equal(runtime.protocolPredicate(proto, key, {}, false), false);
}

// Replacing a hash-trie leaf must also replace its literal-position
// reference. Nil and undefined compare equal and keep the first key.
{
  const m = runtime.mapFromArray([kw, 1, null, 2, kw, 3, undefined, 4], "hash-map");
  assert.equal(c.count(m), 2);
  assert.equal(runtime.get(m, kw), 3);
  assert.equal(runtime.get(m, null), 4);
  assert.deepEqual(m.lit$LKEY.map(e => [e.key, e.value]), [[kw, 3], [null, 4]]);
}

// A leading slash must not alias the encoded namespace length of a
// qualified keyword in the intern table shared by scalar and batch literals.
{
  const source = fs.readFileSync(path.join(__dirname, '../../runtime/js_runtime.js'), 'utf8');
  const r = (0, eval)(source.replace('return Object.freeze({setDeclarationDemand, ',
    'return Object.freeze({keywordBatch, setDeclarationDemand, '));
  const a = r.keyword(null, "a"), qualified = r.keyword("a", "b");
  const batch = r.keywordBatch("a /1/ab / /1/ab");
  assert.equal(batch[0], a);
  assert.notEqual(batch[1], qualified);
  assert.equal(batch[1], r.keyword(null, "/1/ab"));
  assert.equal(batch[2], r.keyword(null, "/"));
  assert.equal(batch[3], batch[1]);
}

// Parallel literals keep the first representative even when a collision
// replaces its leaf. A subsequent insertion must not reuse that result.
{
  const first = c.vector("Aa"), other = c.vector("BB"), equal = c.list("Aa");
  assert.equal(runtime.hash(first), runtime.hash(other));
  const keys = [first, undefined, other, equal, kw, null, kw, 42];
  const values = keys.map((_, i) => i);
  const m = runtime.mapFromArrays(keys, values);
  const paired = runtime.mapFromArray(keys.flatMap((key, i) => [key, i]), "hash-map");
  assert.equal(c.equal(m, paired), true);
  assert.equal(c.count(m), 5);
  assert.equal(m.lit$LKEY[0].key, first);
  assert.equal(m.lit$LKEY[1].key, undefined);
  assert.deepEqual(m.lit$LKEY.map(e => e.value), [3, 5, 2, 6, 7]);
  assert.equal(c.get(m, equal), 3);
  assert.equal(c.get(m, other), 2);
  assert.equal(c.get(m, null), 5);
}

// cljs.reader/read-string supports #= via :default or :readers {'= ...},
// while rejecting #= without a handler and in clojure.edn/read-string.
{
  const defOpts = runtime.mapFromArray([c.keyword(null, 'default'), (tag, val) => '#' + tag + val], 'array-map');
  assert.equal(c.readerReadString(defOpts, '#=(+ 1 2)'), '#=(+ 1 2)');
  const eqReader = runtime.mapFromArray([c.symbol(null, '='), val => c.vector(c.keyword(null, 'eq'), val)], 'array-map');
  const eqOpts = runtime.mapFromArray([c.keyword(null, 'readers'), eqReader], 'array-map');
  assert.equal(c.equal(c.readerReadString(eqOpts, '#=(+ 1 2)'), c.vector(c.keyword(null, 'eq'), c.list(c.symbol(null, '+'), 1, 2))), true);
  assert.throws(() => c.readerReadString('#=(+ 1 2)'), /Unsupported dispatch syntax/);
  assert.throws(() => c.ednReadString(defOpts, '#=(+ 1 2)'), /Unsupported dispatch syntax/);
}
