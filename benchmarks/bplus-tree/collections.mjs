import {readFileSync} from 'node:fs';
import {Tree} from './tree.mjs';

// As in tests/support/js_runtime.test.js, evaluate the checkout's factory.
// Also expose internal entry points to avoid spread limits and to compare
// tree cursors and sorted builders without generic sequence dispatch.
const source = readFileSync(new URL('../../runtime/js_runtime.js', import.meta.url), 'utf8');
const {core, internals: rb} = (0, eval)(source.replace(
  /\/\/@exports\s+return Object.freeze\(\{/, `//@exports
  return Object.freeze({internals: {compareKeys, buildSortedMap,
    treeOfPairs, TreeMapCell, TreeSetCell, sortedSeqFrom, treeSeqNext,
    treeMapLookup, treeMapAssoc, treeMapDissoc, treeSetMember, setConjSlot,
    treeSetDisjoin},`));

export const compare = rb.compareKeys;

export function collections(set, cmp = compare) {
  const mapOf = set ? s => s.treeMap$LKEY : m => m;
  const redBlack = {
    name: 'RB',
    // Keep the original red-black reference even after sorted-set switched
    // to B+ pages. The public constructor still accepts the backing map.
    empty: () => set ? new rb.TreeSetCell(core.sortedMapBy(cmp)) : core.sortedMapBy(cmp),
    build(input) {
      if (!set) return rb.buildSortedMap(cmp, input);
      const pairs = [];
      for (const key of input) pairs.push(key, null);
      return new rb.TreeSetCell(rb.buildSortedMap(cmp, pairs));
    },
    pack(pairs) {
      const map = new rb.TreeMapCell(cmp, rb.treeOfPairs(pairs), pairs.length / 2);
      return set ? new rb.TreeSetCell(map) : map;
    },
    size: tree => mapOf(tree).cnt$LKEY,
    put: set ? (s, k) => rb.setConjSlot(s, k) : rb.treeMapAssoc,
    delete: set ? rb.treeSetDisjoin : rb.treeMapDissoc,
    get: set ? rb.treeSetMember : rb.treeMapLookup,
    seek: (tree, start) => rb.sortedSeqFrom(mapOf(tree), start, true),
    next: rb.treeSeqNext,
    key: cursor => cursor.stack$LKEY.first$LKEY.tail$LKEY[0],
    value: cursor => cursor.stack$LKEY.first$LKEY.tail$LKEY[1],
  };
  const bplus = {
    name: 'B+',
    empty: () => new Tree(cmp, set),
    build: input => Tree.build(cmp, set, input),
    pack: pairs => Tree.pack(cmp, set, pairs),
    size: tree => tree.size,
    put: (tree, k, v) => tree.put(k, v),
    delete: (tree, k) => tree.delete(k),
    get: (tree, k, missing) => tree.get(k, missing),
    seek: (tree, start) => tree.seek(start),
    next: cursor => cursor.next(),
    key: cursor => cursor.node.keys[cursor.index],
    value: cursor => cursor.node.values ? cursor.node.values[cursor.index] : null,
  };
  return [redBlack, bplus];
}

export function random(seed) {
  return n => {
    seed ^= seed << 13;
    seed ^= seed >>> 17;
    seed ^= seed << 5;
    return Math.floor((seed >>> 0) * n / 2 ** 32);
  };
}

export function shuffle(keys, rand) {
  for (let i = keys.length - 1; i > 0; i--) {
    const j = rand(i + 1);
    [keys[i], keys[j]] = [keys[j], keys[i]];
  }
  return keys;
}
