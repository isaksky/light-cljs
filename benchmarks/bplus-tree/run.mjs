import assert from 'node:assert/strict';
import {cpus, release} from 'node:os';
import {collections, random, shuffle} from './collections.mjs';
import {WIDTH} from './tree.mjs';

if (!global.gc) throw new Error('Run with node --expose-gc');
const sizes = [32, 4096, 100000], seed = 0x5eed1234, trials = 7, warmups = 2;
const median = xs => [...xs].sort((a, b) => a - b)[xs.length >> 1];
const mix = (hash, x) => Math.imul(hash ^ x, 16777619);
const value = k => 3 * k + 1;
const repeats = n => Math.ceil(32768 / n);

function workload(set, n) {
  const rand = random(seed ^ n);
  const sorted = Array.from({length: n}, (_, i) => 2 * i);
  const keys = shuffle(sorted.slice(), rand), edits = shuffle(sorted.slice(), rand).slice(0, n / 2);
  const pairs = [], input = [];
  for (const k of sorted) pairs.push(k, set ? null : value(k));
  for (const k of keys) {
    input.push(k);
    if (!set) input.push(value(k));
  }
  const probes = Array.from({length: Math.max(n, 65536)}, () => rand(2 * n));
  const starts = Array.from({length: 4096}, () => rand(2 * n));
  return {set, n, keys, edits, input, pairs, probes, starts};
}

function incremental(api, data) {
  let tree = api.empty();
  for (const k of data.keys) tree = api.put(tree, k, value(k));
  return tree;
}

// Both scans consume persistent cursors and return an order-sensitive digest.
function scan(api, tree, start, limit, set) {
  let hash = 0;
  for (let it = api.seek(tree, start); it; it = api.next(it)) {
    hash = mix(hash, api.key(it));
    if (!set) hash = mix(hash, api.value(it));
    if (--limit === 0) break;
  }
  return hash;
}

function cases(api, data, base) {
  const {set, n, input, pairs, probes, starts, edits} = data;
  const jobs = [];
  function add(name, units, run, size, loops = repeats(units)) {
    jobs.push({name, units, run, size, loops});
  }
  add('incremental', n, () => incremental(api, data), n);
  add('bulk', n, () => api.build(input), n);
  add('pack', n, () => api.pack(pairs), n, Math.ceil(262144 / n));
  add('lookup', probes.length, () => {
    let hash = 0;
    for (const k of probes) hash = mix(hash, api.get(base, k, -1));
    return hash;
  });
  if (!set) add('replace', edits.length, () => {
    let tree = base;
    for (const k of edits) tree = api.put(tree, k, -value(k));
    return tree;
  }, n);
  add('churn', edits.length, () => {
    let tree = base;
    for (const k of edits) tree = api.put(api.delete(tree, k), k + 1, value(k + 1));
    return tree;
  }, n);
  add('remove', edits.length, () => {
    let tree = base;
    for (const k of edits) tree = api.delete(tree, k);
    return tree;
  }, n / 2);
  add('traverse', n, () => scan(api, base, 0, n, set), undefined, repeats(n) * 4);
  add('seek16', starts.length, () => {
    let hash = 0;
    for (const k of starts) hash = mix(hash, scan(api, base, k, 16, set));
    return hash;
  }, undefined, 8);
  return jobs;
}

// Stop the timer before checking counts and hashing the final edited tree.
// Read workloads hash every result inside the timer.
function sample(api, job, set) {
  global.gc();
  let result;
  const start = process.hrtime.bigint();
  for (let i = 0; i < job.loops; i++) result = job.run();
  const ns = Number(process.hrtime.bigint() - start) / (job.loops * job.units);
  if (job.size !== undefined) {
    assert.equal(api.size(result), job.size);
    result = scan(api, result, 0, Infinity, set);
  }
  return {ns, result};
}

function heap() {
  global.gc();
  global.gc();
  return process.memoryUsage().heapUsed;
}

// Keep many independent roots for small collections. The input arrays
// and the array of references already exist when taking the baseline.
function retained(api, data) {
  const roots = new Array(repeats(data.n)).fill(null);
  const before = heap();
  for (let i = 0; i < roots.length; i++) roots[i] = incremental(api, data);
  const delta = heap() - before;
  for (const tree of roots) assert.equal(api.size(tree), data.n);
  return delta / (roots.length * data.n);
}

// Baseline includes the original tree. Keep every result of a remove/add
// pair, restarting from the base when the list of unique edits runs out.
function history(api, data, base) {
  const roots = new Array(2048).fill(null);
  const before = heap();
  let tree = base;
  for (let i = 0; i < roots.length; i++) {
    const j = i % data.edits.length, k = data.edits[j];
    if (!j) tree = base;
    tree = api.put(api.delete(tree, k), k + 1, value(k + 1));
    roots[i] = tree;
  }
  const delta = heap() - before;
  for (const root of roots) assert.equal(api.size(root), data.n);
  return delta / roots.length;
}

function report(kind, n, op, samples, checksum) {
  const [rb, bp] = samples.map(median);
  const fmt = x => x.toFixed(2);
  console.log([kind, n, op, fmt(rb), fmt(bp), (bp / rb).toFixed(3), checksum,
    ...samples.map(xs => xs.map(fmt).join(','))].join('\t'));
}

console.error({node: process.version, v8: process.versions.v8, cpu: cpus()[0].model,
  platform: process.platform, arch: process.arch, release: release(), seed, trials, warmups, WIDTH});
console.log('kind\tn\toperation\tRB\tB+\tB+/RB\tchecksum\tRB_samples\tB+_samples');
for (const set of [false, true]) {
  const kind = set ? 'set' : 'map', apis = collections(set);
  for (const n of sizes) {
    const data = workload(set, n);
    const bases = apis.map(api => incremental(api, data));
    const suites = apis.map((api, i) => cases(api, data, bases[i]));
    for (const [index, job] of suites[0].entries()) {
      const samples = [[], []];
      let checksum;
      for (let r = -warmups; r < trials; r++) {
        for (const i of (r + index) % 2 ? [1, 0] : [0, 1]) {
          const {ns, result} = sample(apis[i], suites[i][index], set);
          checksum ??= result;
          assert.equal(result, checksum, kind + ' ' + n + ' ' + job.name);
          if (r >= 0) samples[i].push(ns);
        }
      }
      report(kind, n, job.name, samples, checksum);
    }
    for (const [label, measure] of [['retained_B/entry', retained], ['history_B/edit', history]]) {
      const samples = [[], []];
      for (let r = -1; r < trials; r++) {
        for (const i of r % 2 ? [1, 0] : [0, 1]) {
          const bytes = measure(apis[i], data, bases[i]);
          if (r >= 0) samples[i].push(bytes);
        }
      }
      report(kind, n, label, samples, '-');
    }
  }
}
