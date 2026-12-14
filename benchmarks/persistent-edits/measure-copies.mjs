// Separate, un-timed structural copy-count instrumentation for light-cljs's
// `:profile` (`--pseudo-names`, same :advanced optimizations) build.
//
// Instruments a temporary copy in `out/light-instrumented/` — NEVER touches
// the timed `:bench` output. Uses `(counts(2K) - counts(K)) / K` so setup
// fixture allocations cancel out exactly, leaving steady-state per-op counts.
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const [, , profilePath, outDir, seedArg = '7', opsArg = 'all'] = process.argv;
const seed = Number.parseInt(seedArg, 10);

const src = fs.readFileSync(profilePath, 'utf8');

const counters = {
  slices: 0,
  amapCells: 0,
  hmapCells: 0,
  trieNodes: 0,
  vecCells: 0,
  transients: 0,
};
let active = false;
globalThis.__peCount = (k) => { if (active) counters[k]++; };

// Patch a temporary copy of the readable :advanced bundle to increment
// counters inside the core runtime collection constructors.
function injectAfter(code, pattern, key) {
  const next = code.replace(pattern, (m) => `${m} globalThis.__peCount("${key}");`);
  return next;
}

let patched = src;
patched = injectAfter(patched, /function ArrayMapCell\([^)]*\)\s*\{/, 'amapCells');
patched = injectAfter(patched, /function HashMapCell\([^)]*\)\s*\{/, 'hmapCells');
patched = injectAfter(patched, /function bitmapNode\([^)]*\)\s*\{/, 'trieNodes');
patched = injectAfter(patched, /function VectorCell\([^)]*\)\s*\{/, 'vecCells');
patched = injectAfter(patched, /function TransientArrayMapCell\([^)]*\)\s*\{/, 'transients');
patched = injectAfter(patched, /function TransientHashMapCell\([^)]*\)\s*\{/, 'transients');
patched = injectAfter(patched, /function TransientVectorCell\([^)]*\)\s*\{/, 'transients');
patched = patched.replace(/kind:\s*"array"/g, 'kind: (globalThis.__peCount("trieNodes"), "array")');
patched = patched.replace(/kind:\s*"collision"/g, 'kind: (globalThis.__peCount("trieNodes"), "collision")');

fs.mkdirSync(outDir, { recursive: true });
fs.writeFileSync(path.join(outDir, 'package.json'), '{"type":"module"}\n');
const patchedPath = path.join(outDir, 'persistent-edits.main.js');
fs.writeFileSync(patchedPath, patched);

const origSlice = Array.prototype.slice;
Array.prototype.slice = function (...args) {
  if (active) counters.slices++;
  return origSlice.apply(this, args);
};

function resetCounters() {
  for (const k of Object.keys(counters)) counters[k] = 0;
}

function measureBatch(fn, n) {
  resetCounters();
  active = true;
  const checksum = fn(n, seed);
  active = false;
  return { counts: { ...counters }, checksum };
}

try {
  const { default: main } = await import(pathToFileURL(patchedPath).href);
  main('register');
  const bench = globalThis.__peBench;
  if (!bench) throw new Error('Failed to register instrumented benchmark table');

  const selected = opsArg === 'all'
    ? Array.from(bench.names)
    : opsArg.split(',').filter(Boolean);

  const K = 200;
  for (const name of selected) {
    const entry = bench.byName[name];
    if (!entry) throw new Error(`Unknown case: ${name}`);
    const a = measureBatch(entry.fn, K);
    const b = measureBatch(entry.fn, K * 2);
    const check1000 = entry.fn(1000, seed);
    const perOp = (k) => ((b.counts[k] - a.counts[k]) / K).toFixed(2);
    console.log([
      name,
      perOp('slices'),
      perOp('amapCells'),
      perOp('hmapCells'),
      perOp('trieNodes'),
      perOp('vecCells'),
      perOp('transients'),
      check1000,
    ].join('\t'));
  }
} finally {
  Array.prototype.slice = origSlice;
}
