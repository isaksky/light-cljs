// Additional measurements using the same compiled sorted.probe functions.
// Keep the original source root live across every single-key removal.
const assert = require("node:assert/strict");
require("../out/" + process.argv[2] + ".js");
const [build, , , , remove, lookup, , , sum, count] = globalThis.sortedOps;
const samples = {};
let seed = 421;
function cost(run, expected, divisor) {
  for (let i = 0; i < 3; i++) assert.equal(run(), expected);
  const times = Array.from({ length: 5 }, () => {
    const start = performance.now();
    const value = run();
    const elapsed = performance.now() - start;
    assert.equal(value, expected);
    return (elapsed * 1e6) / divisor;
  });
  return times.sort((a, b) => a - b)[2];
}
for (const n of [15, 16, 17, 31, 32, 33, 34, 48, 49, 50, 63, 64, 65, 100, 128, 256, 1024, 4096]) {
  const source = build(Array.from({ length: n }, (_, i) => i));
  const queries = Array.from({ length: 32768 }, () => {
    seed = (Math.imul(1664525, seed) + 1013904223) >>> 0;
    return Math.floor((n * seed) / 2 ** 32);
  });
  const one = [0];
  function disj() {
    let total = 0;
    for (const key of queries) {
      one[0] = key;
      total += count(remove(source, one));
    }
    return total;
  }
  samples[n + " hit"] = cost(() => lookup(source, queries), queries.reduce((a, b) => a + b), queries.length);
  samples[n + " disj"] = cost(disj, (n - 1) * queries.length, queries.length);
  assert.equal(sum(source), (n * (n - 1)) / 2);
  assert.equal(sum(remove(source, one)), sum(source) - one[0]);
}
console.log(JSON.stringify(samples));
