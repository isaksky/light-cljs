const assert = require('node:assert/strict');
const fs = require('node:fs');
const zlib = require('node:zlib');
const {spawnSync} = require('node:child_process');
const path = require('node:path');
const sizes = [32, 4096, 32768];

function shuffled(n) {
  let state = 421;
  const xs = Array.from({length: n}, (_, i) => i);
  for (let i = n - 1; i > 0; i--) {
    state = (Math.imul(1664525, state) + 1013904223) >>> 0;
    const j = Math.floor((i + 1) * state / 4294967296);
    [xs[i], xs[j]] = [xs[j], xs[i]];
  }
  return xs;
}

function worker(file, kind, n) {
  const start = performance.now();
  require(path.resolve(file));
  const [build, bulk, get, assoc, dissoc, reduce, range, count, put, verify, at, del, keyword, shape] = globalThis.mapOps;
  const initialized = performance.now();
  assert.equal(at(build([2, 1]), 1), 1);
  if (kind === 'load') return [initialized - start, performance.now() - start];
  if (kind === 'shape') return shape();
  if (kind === 'verify') {
    const xs = shuffled(2049), versions = [], expected = new Map();
    let m = build([]);
    for (const k of xs) {
      m = put(m, k, -k);
      expected.set(k, -k);
      if (expected.size % 127 === 0) versions.push([m, new Map(expected)]);
    }
    for (const k of xs) {
      m = del(m, k);
      expected.delete(k);
      if (expected.size % 127 === 0) versions.push([m, new Map(expected)]);
    }
    for (const [snapshot, ref] of versions) {
      assert.equal(count(snapshot), ref.size);
      for (const k of xs) assert.equal(at(snapshot, k), ref.get(k) ?? null);
    }
    for (const size of [0, 1, 15, 16, 17, 31, 32, 33, 511, 512, 1024, 1025, 4097]) {
      const keys = shuffled(size), original = bulk(keys.flatMap(k => [k, k + 1]));
      let edited = original;
      for (let k = size - 1; k >= 0; k--) {
        assert.equal(at(edited, k), k + 1);
        edited = del(edited, k);
        assert.equal(count(edited), k);
        assert.equal(at(edited, k), null);
      }
      assert.equal(reduce(original), size * (size + 1) / 2);
    }
    return verify();
  }
  const key = i => {
    if (kind === 'integer') return i;
    const label = 'record/' + String(i).padStart(6, '0');
    return kind === 'keyword' ? keyword(label) : label;
  };
  const ids = shuffled(n), xs = ids.map(key), pairs = xs.flatMap((k, i) => [k, i]);
  const expected = n * (n - 1) / 2, m = build(xs);
  const lo = n / 2, hi = Math.min(n - 1, lo + 31);
  const rangeSum = ids.reduce((s, id, i) => s + (id >= lo && id <= hi ? i : 0), 0);
  const lowKey = key(lo), highKey = key(hi);
  const scan = map => range(map, lowKey, highKey);
  const samples = {};
  const tests = [
    ['build', () => build(xs), n, count, n],
    ['bulk', () => bulk(pairs), n, count, n],
    ['get', () => get(m, xs), n, Number, expected],
    ['assoc', () => assoc(m, xs), n, reduce, expected + n],
    ['dissoc', () => dissoc(m, xs), n / 2, count, n / 2],
    ['reduce', () => reduce(m), n, Number, expected],
    ['rangeWarm', () => scan(m), 1, Number, rangeSum],
  ];
  assert.equal(get(bulk(pairs), xs), expected);
  for (const [name, run, ops, consume, want] of tests) {
    const reps = name === 'rangeWarm' ? 128 : Math.max(1, Math.ceil(4096 / n));
    function batch() {
      let v;
      const t = performance.now();
      for (let i = 0; i < reps; i++) v = run();
      const elapsed = performance.now() - t;
      assert.equal(consume(v), want);
      return elapsed * 1e6 / (ops * reps);
    }
    batch(); batch();
    samples[name] = Array.from({length: 5}, batch);
  }
  samples.rangeCold = Array.from({length: 5}, () => {
    const fresh = build(xs), t = performance.now(), v = scan(fresh);
    const dt = performance.now() - t;
    assert.equal(v, rangeSum);
    return dt * 1e6;
  });
  function heap() { global.gc(); global.gc(); return process.memoryUsage().heapUsed; }
  globalThis.heapInputs = [m, ids, xs, pairs, lowKey, highKey];
  const copies = Math.max(5, Math.ceil(8192 / n));
  function buildRoots(mode) {
    const roots = [];
    for (let j = 0; j < copies; j++) {
      let current = build(xs);
      for (let i = 0; i < n; i++) {
        current = put(current, xs[i], -i - 1);
        if (mode === "retained" && i % 32 === 0) roots.push(current);
      }
      if (mode === "projected") scan(current);
      roots.push(current);
    }
    return roots;
  }
  function heapSample(mode) {
    const before = heap();
    globalThis.heapRoots = buildRoots(mode);
    const bytes = heap() - before;
    for (const root of globalThis.heapRoots) assert.equal(count(root), n);
    delete globalThis.heapRoots;
    return bytes / (copies * n);
  }
  for (const mode of ["latest", "retained", "projected"])
    samples[mode] = Array.from({length: 3}, () => heapSample(mode));
  delete globalThis.heapInputs;
  return samples;
}

if (process.argv[2] === 'worker') {
  console.log(JSON.stringify(worker(process.argv[3], process.argv[4], Number(process.argv[5]))));
} else {
  const [base, candidate] = process.argv.slice(2);
  const results = {node: process.version, v8: process.versions.v8, variants: {}};
  function one(file, kind, n = 0) {
    const r = spawnSync(process.execPath, ['--expose-gc', __filename, 'worker', file, kind, String(n)],
      {encoding: 'utf8', env: {...process.env, NODE_DISABLE_COMPILE_CACHE: '1'}});
    assert.equal(r.status, 0, r.stderr.slice(-3000));
    return JSON.parse(r.stdout);
  }
  for (const [label, file] of [['base', base], ['candidate', candidate]]) {
    const bytes = fs.readFileSync(file);
    results.variants[label] = {bytes: bytes.length, gzip9: zlib.gzipSync(bytes, {level: 9}).length,
      brotli11: zlib.brotliCompressSync(bytes).length, shape: one(file, 'shape'), verify: one(file, 'verify'), load: [], workloads: {}};
  }
  assert.equal(results.variants.candidate.verify, results.variants.base.verify);
  for (let i = 0; i < 15; i++) for (const name of i % 2 ? ['base', 'candidate'] : ['candidate', 'base'])
    results.variants[name].load.push(one(name === 'base' ? base : candidate, 'load'));
  for (const n of sizes) for (const kind of ['integer', 'string', 'keyword']) {
    for (const name of (n === 4096) !== (kind === 'string') ? ['base', 'candidate'] : ['candidate', 'base'])
      results.variants[name].workloads[kind + '-' + n] = one(name === 'base' ? base : candidate, kind, n);
  }
  console.log(JSON.stringify(results, null, 2));
}
