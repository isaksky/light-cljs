// Separate, un-timed V8 allocation-proxy measurement for unmodified :advanced
// bundles of light-cljs and shadow-cljs.
//
// Must be invoked with:
//   node --expose-gc --min-semi-space-size=64 --max-semi-space-size=64 measure-alloc.mjs TOOL PATH SEED OPS
//
// Uses the finite-difference estimator `(alloc(2K) - alloc(K)) / K` with
// `--min-semi-space-size=64` (a 64 MiB nursery from startup) and
// `PerformanceObserver` (`entryTypes: ["gc"]`) flushed via `setImmediate` so
// fixture setup outside the loop cancels out and any GC invalidates the sample.
import { createRequire } from 'node:module';
import { pathToFileURL } from 'node:url';
import { PerformanceObserver } from 'node:perf_hooks';

if (typeof globalThis.gc !== 'function') {
  throw new Error('measure-alloc.mjs requires node --expose-gc');
}

const [, , tool, modPath, seedArg = '7', opsArg = 'all'] = process.argv;
const seed = Number.parseInt(seedArg, 10);

let gcCount = 0;
const obs = new PerformanceObserver((list) => {
  gcCount += list.getEntries().length;
});
obs.observe({ entryTypes: ['gc'] });

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

async function gcAndDrain() {
  const before = gcCount;
  globalThis.gc();
  // Wait for PerformanceObserver to deliver the manual GC entry before measuring.
  for (let i = 0; i < 50 && gcCount === before; i++) {
    await sleep(1);
  }
}

async function loadBench() {
  if (tool === 'light') {
    const { default: main } = await import(pathToFileURL(modPath).href);
    main('register');
  } else {
    process.argv = [process.argv[0], modPath, 'register'];
    const require = createRequire(import.meta.url);
    require(modPath);
  }
  if (!globalThis.__peBench) {
    throw new Error(`Failed to register benchmark table for ${tool}`);
  }
  return globalThis.__peBench;
}

async function measureOnce(fn, n) {
  await gcAndDrain();
  const gc0 = gcCount;
  const h0 = process.memoryUsage().heapUsed;
  const checksum = fn(n, seed);
  const h1 = process.memoryUsage().heapUsed;
  await sleep(1);
  const gc1 = gcCount;
  return { bytes: h1 - h0, gcDelta: gc1 - gc0, checksum };
}

function median(xs) {
  const s = xs.slice().sort((a, b) => a - b);
  return s[s.length >> 1];
}

const bench = await loadBench();
const selected = opsArg === 'all'
  ? Array.from(bench.names)
  : opsArg.split(',').filter(Boolean);

for (const name of selected) {
  const entry = bench.byName[name];
  if (!entry) throw new Error(`Unknown case: ${name}`);
  const fn = entry.fn;
  // Warm up so V8 tiers up & stabilizes ICs before measuring nursery bytes.
  fn(5000, seed);
  await gcAndDrain();

  let batchK = 1000;
  let samples = [];
  let check1000 = null;
  while (batchK >= 64) {
    samples = [];
    let hadGc = false;
    for (let r = 0; r < 5; r++) {
      const a = await measureOnce(fn, batchK);
      const b = await measureOnce(fn, batchK * 2);
      if (a.gcDelta !== 0 || b.gcDelta !== 0 || b.bytes < a.bytes) {
        hadGc = true;
        break;
      }
      samples.push((b.bytes - a.bytes) / batchK);
      if (batchK === 1000) check1000 = a.checksum;
    }
    if (!hadGc) break;
    batchK = Math.floor(batchK / 2);
  }
  if (samples.length === 0) {
    throw new Error(`GC occurred even at smallest batch for ${name}`);
  }
  if (check1000 === null) check1000 = fn(1000, seed);
  const bytesPerOp = median(samples);
  console.log(`${name}\t${bytesPerOp.toFixed(1)}\t${batchK}\t${check1000}`);
}
obs.disconnect();
