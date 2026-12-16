// Run from out/pages with all three compiled verify.pages programs.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { spawnSync } = require("node:child_process");
const sizes = [8, 16, 31, 32, 33, 48, 64, 99, 100, 101, 128, 512, 4096];
const builds = ["redblack", "bplus", "optimized"];

function median(xs) {
  return xs.slice().sort((a, b) => a - b)[Math.floor(xs.length / 2)];
}

function measure(buildName) {
  require(path.resolve(buildName + ".js"));
  let seed = 421;
  function rand(n) {
    seed = (Math.imul(1664525, seed) + 1013904223) >>> 0;
    return Math.floor(n * seed / 4294967296);
  }
  const [build, lookup, drop, items] = global.pagesOps;
  const out = {};
  for (const order of ["ascending", "shuffled"]) {
    for (const size of sizes) {
      const keys = Array.from({ length: size }, (_, i) => 2 * i);
      const arr = keys.slice();
      if (order === "shuffled") {
        for (let i = size - 1; i > 0; i--) {
          const j = rand(i + 1);
          [arr[i], arr[j]] = [arr[j], arr[i]];
        }
      }
      const s = build(arr);
      const hits = Array.from({ length: 4096 }, () => keys[rand(size)]);
      const mixed = hits.map((x, i) => x + (i % 2));
      for (const [label, fn, qs, reps] of [
        ["lookup", lookup, hits, 24],
        ["mixed", lookup, mixed, 24],
        ["delete", drop, hits, 6],
      ]) {
        const expected = reps * qs.reduce(
          (t, k) => t + (fn === drop ? size - 1 : (k % 2 ? -1 : k)), 0
        );
        function trial() {
          const start = performance.now();
          const result = fn(s, qs, reps * qs.length);
          const elapsed = performance.now() - start;
          assert.equal(result, expected);
          return elapsed * 1e6 / (reps * qs.length);
        }
        trial();
        trial();
        out[order + " " + size + " " + label] = median(Array.from({ length: 5 }, trial));
      }
      assert.deepEqual(items(s), keys);
    }
  }
  return out;
}

if (process.argv[2]) {
  console.log(JSON.stringify(measure(process.argv[2])));
} else {
  const data = Object.fromEntries(builds.map(k => [k, []]));
  for (let r = 0; r < 5; r++) {
    const i = r % builds.length;
    for (const b of builds.slice(i).concat(builds.slice(0, i))) {
      const p = spawnSync(process.execPath, [__filename, b], { encoding: "utf8" });
      assert.equal(p.status, 0, p.stderr.slice(-1200));
      data[b].push(JSON.parse(p.stdout));
    }
  }
  fs.writeFileSync("pages.json", JSON.stringify(data));
  console.log("order size operation", ...builds);
  for (const k of Object.keys(data.redblack[0]))
    console.log(k, ...builds.map(b => median(data[b].map(row => row[k])).toFixed(1)));
}
