const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const fs = require("node:fs");
function shuffled(n) {
  let state = 421;
  const xs = Array.from({ length: n }, (_, i) => i);
  for (let i = n - 1; i > 0; i--) {
    state = (Math.imul(1664525, state) + 1013904223) >>> 0;
    let j = Math.floor(((i + 1) * state) / 4294967296);
    [xs[i], xs[j]] = [xs[j], xs[i]];
  }
  return xs;
}
const sizes = [32, 4096, 65536];
const median = (xs) =>
  xs.slice().sort((a, b) => a - b)[Math.floor(xs.length / 2)];
function measure(compiler, kind) {
  require("./out/" + compiler + ".js");
  const lib = kind === "pss",
    a = globalThis.sortedOps;
  const [, , , , remove, look, walk, seek, sum, count, values] = a;
  const build = a[+lib],
    bulk = a[2 + +lib];
  const results = {};
  const profile = process.env.PROFILE;
  for (const n of sizes) {
    const xs = shuffled(n);
    const sorted = Array.from({ length: n }, (_, i) => i);
    const rest = xs.filter((_, i) => i % 2).sort((a, b) => a - b);
    const expected = (n * (n - 1)) / 2;
    const seekSum = xs.reduce((s, x, i) => (i % 16 === 0 ? s + x : s), 0);
    const s = build(xs);
    const dup = xs.map((x) => x % (n / 2));
    const removals = [];
    for (let i = 0; i < 4; i++) for (const x of xs) removals.push(x, 0);
    const check = (set, arr) => assert.deepEqual(Array.from(values(set)), arr);
    check(s, sorted);
    check(bulk(xs), sorted);
    check(remove(s, xs), rest);
    check(build(dup), sorted.slice(0, n / 2));
    check(remove(s, removals), []);
    check(s, sorted);
    const tests = {
      build: [() => build(xs), n, n, count],
      bulk: [() => bulk(xs), n, n, count],
      duplicates: [() => build(dup), n, n / 2, count],
      repeat: [() => remove(s, removals), 4 * n, 0, count],
      get: [() => look(s, xs), n, expected],
      remove: [() => remove(s, xs), n / 2, n / 2, count],
      seq: [() => walk(s), n, expected],
      reduce: [() => sum(s), n, expected],
      seek: [() => seek(s, xs, lib), n / 16, seekSum],
    };
    for (const [key, [run, ops, want, consume]] of Object.entries(tests)) {
      if (profile && (key !== profile || n !== 65536)) continue;
      const reps = Math.max(1, Math.ceil(8192 / n));
      function batch() {
        let v;
        const start = performance.now();
        for (let i = 0; i < reps; i++) v = run();
        const time = performance.now() - start;
        assert.equal(consume ? consume(v) : v, want, key);
        return (time * 1e6) / (ops * reps);
      }
      batch();
      batch();
      if (profile) {
        const end = performance.now() + 3500;
        while (performance.now() < end) batch();
      }
      results[n + " " + key] = median(Array.from({ length: 5 }, batch));
    }
    if (!profile && n === 65536) {
      const heap = () => {
        global.gc();
        global.gc();
        return process.memoryUsage().heapUsed;
      };
      let copies = [];
      const before = heap();
      for (let i = 0; i < 5; i++) copies.push(build(xs));
      results[n + " heap"] = (heap() - before) / (n * copies.length);
      for (const copy of copies) assert.equal(sum(copy), expected);
    }
  }
  console.log(JSON.stringify(results));
}
if (process.argv[2]) measure(...process.argv.slice(2));
else {
  const order = ["light core", "shadow core", "shadow pss", "light pss"];
  const samples = Object.fromEntries(order.map((k) => [k, []]));
  for (let r = 0; r < 5; r++) {
    const rotated = order.slice(r % 4).concat(order.slice(0, r % 4));
    for (const name of rotated) {
      const p = spawnSync(
        process.execPath,
        ["--expose-gc", __filename, ...name.split(" ")],
        { encoding: "utf8" },
      );
      if (p.status !== 0) throw Error(p.stderr.slice(-1800));
      samples[name].push(JSON.parse(p.stdout));
      console.error(r + 1, name);
    }
  }
  fs.writeFileSync("out/results.json", JSON.stringify(samples, null, 2));
  console.log("Size op", ...order);
  for (const key of Object.keys(samples[order[0]][0])) {
    console.log(
      key,
      ...order.map((name) =>
        median(samples[name].map((row) => row[key])).toFixed(1),
      ),
    );
  }
}
