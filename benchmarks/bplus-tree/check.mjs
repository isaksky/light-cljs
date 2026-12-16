import assert from 'node:assert/strict';
import {collections, compare, random, shuffle} from './collections.mjs';
import {Tree, WIDTH} from './tree.mjs';

function invariants(tree) {
  let count = 0, depth;
  function visit(node, level) {
    const n = node.keys.length;
    assert(n <= WIDTH);
    if (level) assert(n >= WIDTH / 2);
    for (let i = 1; i < n; i++) assert(tree.compare(node.keys[i - 1], node.keys[i]) < 0);
    if (node.children) {
      assert(n >= 2);
      assert.equal(node.children.length, n);
      node.children.forEach((child, i) => {
        assert.equal(child.keys.at(-1), node.keys[i]);
        visit(child, level + 1);
      });
    } else {
      depth ??= level;
      assert.equal(level, depth);
      assert.equal(tree.set ? node.values : node.values.length, tree.set ? null : n);
      count += n;
    }
  }
  visit(tree.root, 0);
  assert.equal(count, tree.size);
}

function check(api, tree, entries, start) {
  if (tree instanceof Tree) invariants(tree);
  assert.equal(api.size(tree), entries.length);
  let cursor = api.seek(tree, start);
  for (const [k, v] of entries) {
    assert.equal(api.key(cursor), k);
    assert.equal(api.value(cursor), v);
    assert.equal(api.get(tree, k, -1), v ?? k);
    cursor = api.next(cursor);
  }
  assert.equal(cursor, null);
}

for (const set of [false, true]) {
  for (const cmp of [compare, (a, b) => b - a]) {
    const first = cmp(0, 1) < 0 ? -1 : Infinity;
    for (const api of collections(set, cmp)) {
      const rand = random(1937), model = new Map(), saved = [];
      const entries = () => [...model].sort(([a], [b]) => cmp(a, b));
      let tree = api.empty();
      const put = (k, v) => {
        tree = api.put(tree, k, v);
        model.set(k, set ? null : v);
      };
      const drop = k => {
        tree = api.delete(tree, k);
        model.delete(k);
      };
      const verify = () => {
        const expected = entries();
        check(api, tree, expected, first);
        for (const start of [-1, 0, 111.5, 3000, 4097]) {
          const k = expected.find(([k]) => cmp(k, start) >= 0)?.[0];
          const cursor = api.seek(tree, start);
          assert.equal(cursor ? api.key(cursor) : undefined, k);
        }
      };
      for (let i = 0; i < 4096; i++) put(i, i);
      verify();
      saved.push([tree, entries()]);
      for (let i = 0; i < 12000; i++) {
        const k = rand(4096);
        if (rand(2)) put(k, i);
        else drop(k);
        if (i % 401 === 0) verify();
      }
      saved.push([tree, entries()]);
      for (const k of shuffle([...model.keys()], rand)) {
        drop(k);
        if (model.size % 101 === 0) verify();
      }
      verify();
      for (const [old, expected] of saved) check(api, old, expected, first);
      for (const n of [0, 1, 31, 32, 33, 1024, 1025, 4096]) {
        const expected = Array.from({length: n}, (_, k) => [k, set ? null : k]).sort(([a], [b]) => cmp(a, b));
        const pairs = expected.flat();
        const packed = api.pack(pairs);
        check(api, packed, expected, first);
        tree = packed;
        for (const [k] of expected) tree = api.delete(tree, k);
        check(api, tree, [], first);
        check(api, packed, expected, first);
      }
    }
  }

  // Distinct objects with equal ranks. Preserve the original key on replace,
  // return it on set lookup and find it with a fresh, equivalent lower bound.
  const byRank = (a, b) => b.rank - a.rank;
  for (const api of collections(set, byRank)) {
    const keys = Array.from({length: 100}, (_, rank) => ({rank}));
    const input = [];
    let tree = api.empty();
    for (const key of [...keys, ...keys.map(k => ({...k}))]) {
      const value = key === keys[key.rank] ? 1 : 2;
      tree = api.put(tree, key, value);
      input.push(key);
      if (!set) input.push(value);
    }
    for (const t of [tree, api.build(input)]) {
      check(api, t, keys.map(k => [k, set ? null : 2]).reverse(), {rank: 101});
      const k = {rank: 57};
      assert.equal(api.get(t, k), set ? keys[57] : 2);
      assert.equal(api.key(api.seek(t, k)), keys[57]);
      assert.equal(api.put(t, k, 2), t);
      assert.equal(api.delete(t, {rank: -1}), t);
      assert.equal(api.get(api.delete(t, k), k, 'missing'), 'missing');
    }
  }
}
console.log('Passed map/set model, structure, snapshots, bulk, seek and comparator checks.');
