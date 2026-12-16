// Supplemental probes using the unmodified compiled verify.pages loop.
// Run in the same out/pages directory as tuned/pages.cjs.
const assert = require("node:assert/strict");
const { execFileSync } = require("node:child_process");
const fs = require("node:fs");
const path = require("node:path");
const median = xs => xs.slice().sort((a, b) => a - b)[xs.length >> 1];
function sample(name) {
  require(path.resolve(name + ".js"));
  const [build, lookup, , items] = global.pagesOps;
  let seed = 421;
  const rand = n => {
    seed = (Math.imul(1664525, seed) + 1013904223) >>> 0;
    return Math.floor(n * seed / 2 ** 32);
  };
  const rows = {};
  for (const order of ["ascending", "shuffled"]) {
    // Ascending insertion splits at 33, 50 and then every 17 keys.
    // At 560 keys the root has to split again.
    for (const n of [30, 31, 32, 33, 34, 35, 48, 49, 50, 51, 64, 100, 128, 559, 560, 561, 4096]) {
      const keys = Array.from({ length: n }, (_, i) => i * 2);
      const input = keys.slice();
      if (order === "shuffled") {
        for (let i = n - 1; i > 0; i--) {
          const j = rand(i + 1);
          [input[i], input[j]] = [input[j], input[i]];
        }
      }
      const s = build(input);
      const hits = Array.from({ length: 4096 }, () => 2 * rand(n));
      const gaps = Array.from({ length: 4096 }, () => 2 * rand(n + 1) - 1);
      for (const [op, qs] of [["hit", hits], ["miss", gaps]]) {
        const reps = 24, calls = qs.length * reps;
        const want = op === "hit" ? reps * qs.reduce((a, b) => a + b) : -calls;
        function trial() {
          const start = performance.now();
          const sum = lookup(s, qs, calls);
          const elapsed = performance.now() - start;
          assert.equal(sum, want);
          return elapsed * 1e6 / calls;
        }
        trial();
        trial();
        rows[[order, n, op].join(" ")] = median(Array.from({ length: 5 }, trial));
      }
      assert.deepEqual(items(s), keys);
    }
  }
  return rows;
}
if (process.argv[2]) {
  console.log(JSON.stringify(sample(process.argv[2])));
} else {
  const builds = ["redblack", "bplus", "optimized"];
  const data = Object.fromEntries(builds.map(b => [b, []]));
  for (let r = 0; r < 5; r++) {
    const start = r % builds.length;
    for (const b of builds.slice(start).concat(builds.slice(0, start))) {
      data[b].push(JSON.parse(execFileSync(process.execPath, [__filename, b])));
    }
  }
  fs.writeFileSync("gaps.json", JSON.stringify(data));
  console.log("order size operation", ...builds);
  for (const key of Object.keys(data.redblack[0])) {
    console.log(key, ...builds.map(b => median(data[b].map(row => row[key])).toFixed(1)));
  }
}
