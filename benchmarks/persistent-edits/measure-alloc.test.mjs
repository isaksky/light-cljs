import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { measureCase } from './measure-alloc.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));
const measureAllocScript = path.join(here, 'measure-alloc.mjs');

// Helper: script pair outcomes per batch size.
// Each entry in plan[batchK] is [aResult, bResult] for pair r.
function scriptedMeasureOnce(plan) {
  const seenBatches = [];
  const pairIndexByBatch = new Map();
  let pendingA = null;

  const measureOnce = async (_fn, n) => {
    if (pendingA === null) {
      const batchK = n;
      const idx = pairIndexByBatch.get(batchK) ?? 0;
      if (idx === 0) seenBatches.push(batchK);
      const pairs = plan[batchK];
      assert.ok(pairs && idx < pairs.length, `unexpected measurement for batchK=${batchK} pair=${idx}`);
      pendingA = { batchK, idx, pair: pairs[idx] };
      return pairs[idx][0];
    }
    const { batchK, idx, pair } = pendingA;
    assert.equal(n, batchK * 2, `expected 2K=${batchK * 2}, got ${n}`);
    pendingA = null;
    pairIndexByBatch.set(batchK, idx + 1);
    return pair[1];
  };

  return { measureOnce, seenBatches };
}

function okPair(batchK, bytesPerOp, checksum = 1000) {
  const base = 1000;
  return [
    { bytes: base, gcDelta: 0, checksum },
    { bytes: base + bytesPerOp * batchK, gcDelta: 0, checksum: checksum * 2 },
  ];
}

// --- Unit tests for measureCase ---

// 1. Partially successful final attempt at batchK=125 (1 valid pair then a.gcDelta=1) must reject.
{
  const { measureOnce, seenBatches } = scriptedMeasureOnce({
    1000: [[{ bytes: 100, gcDelta: 1, checksum: 1 }, { bytes: 200, gcDelta: 0, checksum: 2 }]],
    500: [[{ bytes: 100, gcDelta: 1, checksum: 1 }, { bytes: 200, gcDelta: 0, checksum: 2 }]],
    250: [[{ bytes: 100, gcDelta: 1, checksum: 1 }, { bytes: 200, gcDelta: 0, checksum: 2 }]],
    125: [
      okPair(125, 64),
      [{ bytes: 100, gcDelta: 1, checksum: 1 }, { bytes: 200, gcDelta: 0, checksum: 2 }],
    ],
  });
  await assert.rejects(
    () => measureCase({ name: 'partial-gc-a', fn: () => 42, seed: 7, measureOnce }),
    /smallest batch.*partial-gc-a/,
  );
  assert.deepEqual(seenBatches, [1000, 500, 250, 125]);
}

// 2. Partially successful final attempt at batchK=125 (2 valid pairs then b.gcDelta=1) must reject.
{
  const { measureOnce, seenBatches } = scriptedMeasureOnce({
    1000: [[{ bytes: 100, gcDelta: 0, checksum: 1 }, { bytes: 200, gcDelta: 1, checksum: 2 }]],
    500: [[{ bytes: 100, gcDelta: 0, checksum: 1 }, { bytes: 200, gcDelta: 1, checksum: 2 }]],
    250: [[{ bytes: 100, gcDelta: 0, checksum: 1 }, { bytes: 200, gcDelta: 1, checksum: 2 }]],
    125: [
      okPair(125, 64),
      okPair(125, 72),
      [{ bytes: 100, gcDelta: 0, checksum: 1 }, { bytes: 200, gcDelta: 1, checksum: 2 }],
    ],
  });
  await assert.rejects(
    () => measureCase({ name: 'partial-gc-b', fn: () => 42, seed: 7, measureOnce }),
    /smallest batch.*partial-gc-b/,
  );
  assert.deepEqual(seenBatches, [1000, 500, 250, 125]);
}

// 3. Partially successful final attempt at batchK=125 (4 valid pairs, 5th fails with b.bytes < a.bytes) must reject.
{
  const { measureOnce, seenBatches } = scriptedMeasureOnce({
    1000: [[{ bytes: 500, gcDelta: 0, checksum: 1 }, { bytes: 400, gcDelta: 0, checksum: 2 }]],
    500: [[{ bytes: 500, gcDelta: 0, checksum: 1 }, { bytes: 400, gcDelta: 0, checksum: 2 }]],
    250: [[{ bytes: 500, gcDelta: 0, checksum: 1 }, { bytes: 400, gcDelta: 0, checksum: 2 }]],
    125: [
      okPair(125, 64),
      okPair(125, 64),
      okPair(125, 64),
      okPair(125, 64),
      [{ bytes: 500, gcDelta: 0, checksum: 1 }, { bytes: 499, gcDelta: 0, checksum: 2 }],
    ],
  });
  await assert.rejects(
    () => measureCase({ name: 'partial-fifth-nonmono', fn: () => 42, seed: 7, measureOnce }),
    /smallest batch.*partial-fifth-nonmono/,
  );
  assert.deepEqual(seenBatches, [1000, 500, 250, 125]);
}

// 4. All attempts failing immediately on pair 0 must reject.
{
  const { measureOnce, seenBatches } = scriptedMeasureOnce({
    1000: [[{ bytes: 100, gcDelta: 1, checksum: 1 }, { bytes: 200, gcDelta: 0, checksum: 2 }]],
    500: [[{ bytes: 100, gcDelta: 1, checksum: 1 }, { bytes: 200, gcDelta: 0, checksum: 2 }]],
    250: [[{ bytes: 100, gcDelta: 1, checksum: 1 }, { bytes: 200, gcDelta: 0, checksum: 2 }]],
    125: [[{ bytes: 100, gcDelta: 1, checksum: 1 }, { bytes: 200, gcDelta: 0, checksum: 2 }]],
  });
  await assert.rejects(
    () => measureCase({ name: 'all-failed', fn: () => 42, seed: 7, measureOnce }),
    /smallest batch.*all-failed/,
  );
  assert.deepEqual(seenBatches, [1000, 500, 250, 125]);
}

// 5. Fully successful initial attempt at batchK=1000 reports batch 1000 and preserves falsy checksum 0.
{
  let fallbackCalls = 0;
  const { measureOnce, seenBatches } = scriptedMeasureOnce({
    1000: [
      okPair(1000, 40, 0),
      okPair(1000, 10, 0),
      okPair(1000, 30, 0),
      okPair(1000, 50, 0),
      okPair(1000, 20, 0),
    ],
  });
  const res = await measureCase({
    name: 'ok-1000',
    fn: () => {
      fallbackCalls += 1;
      return 999;
    },
    seed: 7,
    measureOnce,
  });
  assert.deepEqual(seenBatches, [1000]);
  assert.equal(res.batchK, 1000);
  assert.equal(res.bytesPerOp, 30);
  assert.equal(res.checksum, 0);
  assert.equal(fallbackCalls, 0);
}

// 6. Partial failure at 1000 does not leak samples or checksum into a later successful 250 attempt.
{
  const fnCalls = [];
  const { measureOnce, seenBatches } = scriptedMeasureOnce({
    1000: [
      okPair(1000, 9999, 777),
      okPair(1000, 9999, 777),
      [{ bytes: 100, gcDelta: 1, checksum: 777 }, { bytes: 200, gcDelta: 0, checksum: 777 }],
    ],
    500: [[{ bytes: 200, gcDelta: 0, checksum: 1 }, { bytes: 100, gcDelta: 0, checksum: 2 }]],
    250: [
      okPair(250, 88),
      okPair(250, 80),
      okPair(250, 84),
      okPair(250, 92),
      okPair(250, 82),
    ],
  });
  const res = await measureCase({
    name: 'ok-250',
    fn: (n, seed) => {
      fnCalls.push([n, seed]);
      return n + seed;
    },
    seed: 7,
    measureOnce,
  });
  assert.deepEqual(seenBatches, [1000, 500, 250]);
  assert.equal(res.batchK, 250);
  assert.equal(res.bytesPerOp, 84);
  assert.equal(res.checksum, 1007);
  assert.deepEqual(fnCalls, [[1000, 7]]);
}

// 7. Fully successful attempt at smallest valid batch (125) reports batch 125 (never 62).
{
  const { measureOnce, seenBatches } = scriptedMeasureOnce({
    1000: [[{ bytes: 100, gcDelta: 1, checksum: 1 }, { bytes: 200, gcDelta: 0, checksum: 2 }]],
    500: [[{ bytes: 100, gcDelta: 1, checksum: 1 }, { bytes: 200, gcDelta: 0, checksum: 2 }]],
    250: [[{ bytes: 100, gcDelta: 1, checksum: 1 }, { bytes: 200, gcDelta: 0, checksum: 2 }]],
    125: [
      okPair(125, 112),
      okPair(125, 104),
      okPair(125, 120),
      okPair(125, 108),
      okPair(125, 116),
    ],
  });
  const res = await measureCase({
    name: 'ok-125',
    fn: (n, seed) => n * 2 + seed,
    seed: 7,
    measureOnce,
  });
  assert.deepEqual(seenBatches, [1000, 500, 250, 125]);
  assert.equal(res.batchK, 125);
  assert.equal(res.bytesPerOp, 112);
  assert.equal(res.checksum, 2007);
}

// --- End-to-end CLI tests ---

function runMeasureAllocCli(fixtureSource, caseName) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'measure-alloc-test-'));
  try {
    const modPath = path.join(dir, 'fixture.mjs');
    const tracePath = path.join(dir, 'trace.json');
    fs.writeFileSync(modPath, fixtureSource, 'utf8');
    const env = { ...process.env, MEASURE_ALLOC_TRACE: tracePath };
    let result;
    try {
      const stdout = execFileSync(
        process.execPath,
        [
          '--expose-gc',
          '--min-semi-space-size=64',
          '--max-semi-space-size=64',
          measureAllocScript,
          'light',
          modPath,
          '7',
          caseName,
        ],
        { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], env },
      );
      result = { status: 0, stdout, stderr: '' };
    } catch (err) {
      result = {
        status: err.status ?? 1,
        stdout: err.stdout ?? '',
        stderr: err.stderr ?? '',
      };
    }
    const trace = fs.existsSync(tracePath)
      ? JSON.parse(fs.readFileSync(tracePath, 'utf8'))
      : [];
    return { ...result, trace };
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

const fixtureSource = `
import fs from 'node:fs';

const tracePath = process.env.MEASURE_ALLOC_TRACE;
const trace = [];
function record(n) {
  trace.push(n);
  fs.writeFileSync(tracePath, JSON.stringify(trace));
}

function alloc(n) {
  const arr = new Array(n * 8);
  for (let i = 0; i < arr.length; i++) arr[i] = { x: i };
  globalThis.__allocSink = arr;
}

// Call sequence in measure-alloc.mjs:
//   call 1: warmup fn(5000, seed)
//   calls 2-3: batchK=1000 pair 0 (a=1000, b=2000)
//   calls 4-5: batchK=500  pair 0 (a=500,  b=1000)
//   calls 6-7: batchK=250  pair 0 (a=250,  b=500)
//   calls 8-9: batchK=125  pair 0 (a=125,  b=250)
//   calls 10-11: batchK=125 pair 1 (a=125, b=250) ...
function makePartialFinalGc() {
  let calls = 0;
  return (n, seed) => {
    calls += 1;
    record(n);
    if (calls === 1) return seed; // warmup
    if (calls === 2 || calls === 4 || calls === 6 || calls === 10) {
      globalThis.gc();
      return n + seed;
    }
    alloc(n);
    return n + seed;
  };
}

function makePartialFinalNonMonotonic() {
  let calls = 0;
  return (n, seed) => {
    calls += 1;
    record(n);
    if (calls === 1) return seed; // warmup
    if (calls === 2 || calls === 4 || calls === 6) {
      globalThis.gc();
      return n + seed;
    }
    // At batchK=125: pair 0 (calls 8,9) succeeds; pair 1 (calls 10,11) has b.bytes < a.bytes.
    if (calls === 10) {
      alloc(4000);
      return n + seed;
    }
    if (calls === 11) {
      globalThis.__allocSink = null;
      return n + seed;
    }
    alloc(n);
    return n + seed;
  };
}

function makeRetrySuccess125() {
  let calls = 0;
  return (n, seed) => {
    calls += 1;
    record(n);
    if (calls === 1) return seed; // warmup
    if (calls === 2 || calls === 4 || calls === 6) {
      globalThis.gc();
      return n + seed;
    }
    alloc(n);
    return n * 10 + seed;
  };
}

export default function main(cmd) {
  if (cmd !== 'register') return;
  const cases = {
    'partial-final-gc': { fn: makePartialFinalGc() },
    'partial-final-nonmono': { fn: makePartialFinalNonMonotonic() },
    'retry-success-125': { fn: makeRetrySuccess125() },
  };
  globalThis.__peBench = {
    names: Object.keys(cases),
    byName: cases,
  };
}
`;

// 8. CLI: partially successful final attempt failing via GC exits non-zero and prints no row.
{
  const res = runMeasureAllocCli(fixtureSource, 'partial-final-gc');
  assert.notEqual(
    res.status,
    0,
    `expected non-zero exit for partial-final-gc, got status=0 stdout=${JSON.stringify(res.stdout)}`,
  );
  assert.equal(res.stdout.trim(), '');
  assert.match(res.stderr, /smallest batch.*partial-final-gc/);
  // Must have passed pair 0 at batch 125 and failed on pair 1 at batch 125 without attempting 62.
  assert.deepEqual(res.trace, [5000, 1000, 2000, 500, 1000, 250, 500, 125, 250, 125, 250]);
}

// 9. CLI: partially successful final attempt failing via b.bytes < a.bytes exits non-zero and prints no row.
{
  const res = runMeasureAllocCli(fixtureSource, 'partial-final-nonmono');
  assert.notEqual(
    res.status,
    0,
    `expected non-zero exit for partial-final-nonmono, got status=0 stdout=${JSON.stringify(res.stdout)}`,
  );
  assert.equal(res.stdout.trim(), '');
  assert.match(res.stderr, /smallest batch.*partial-final-nonmono/);
  assert.deepEqual(res.trace, [5000, 1000, 2000, 500, 1000, 250, 500, 125, 250, 125, 250]);
}

// 10. CLI: fully successful 5-pair attempt at batchK=125 reports actual batch 125 and 1000-op checksum.
{
  const res = runMeasureAllocCli(fixtureSource, 'retry-success-125');
  assert.equal(res.status, 0, `unexpected failure: ${res.stderr}`);
  const lines = res.stdout.trim().split('\n');
  assert.equal(lines.length, 1);
  const [name, bytesPerOp, batchK, checksum] = lines[0].split('\t');
  assert.equal(name, 'retry-success-125');
  assert.ok(Number.isFinite(Number.parseFloat(bytesPerOp)) && Number.parseFloat(bytesPerOp) > 0);
  assert.equal(batchK, '125');
  assert.equal(checksum, '10007');
  assert.deepEqual(res.trace, [
    5000,
    1000, 2000,
    500, 1000,
    250, 500,
    125, 250,
    125, 250,
    125, 250,
    125, 250,
    125, 250,
    1000,
  ]);
}

console.log('measure-alloc.test.mjs: all 10 assertions passed');
