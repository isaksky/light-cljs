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
const n = 65536;
const median = (xs) =>
  xs.slice().sort((a, b) => a - b)[Math.floor(xs.length / 2)];
const inputs = {
  default: [0, (x) => x],
  numeric: [2, (x) => x],
  string: [0, (x) => "key-" + x],
  object: [4, (x) => ({ id: x })],
};
if (process.argv[2]) {
  const [compiler, kind, mode] = process.argv.slice(2);
  require("./out/" + compiler + "-keys.js");
  const ops = global.keyOps;
  const [offset, make] = inputs[mode];
  const build = ops[offset + Number(kind === "pss")];
  const lookup = ops[6];
  const xs = shuffled(n).map(make);
  let s = build(xs);
  assert.equal(lookup(s, xs), n);
  function time(f) {
    const t = performance.now();
    const val = f();
    const cost = ((performance.now() - t) * 1e6) / n;
    assert.equal(typeof val === "number" ? val : lookup(val, xs), n);
    return cost;
  }
  function run(f) {
    time(f);
    time(f);
    return median(Array.from({ length: 5 }, () => time(f)));
  }
  const put = run(() => build(xs)),
    get = run(() => lookup(s, xs));
  function heap() {
    global.gc();
    global.gc();
    return process.memoryUsage().heapUsed;
  }
  const copies = [];
  const before = heap();
  for (let i = 0; i < 5; i++) copies.push(build(xs));
  const bytes = (heap() - before) / (n * copies.length);
  for (const val of copies) assert.equal(lookup(val, xs), n);
  console.log(JSON.stringify([put, get, bytes]));
} else {
  const samples = {};
  for (let r = 0; r < 3; r++) {
    const order = ["light core", "shadow core", "shadow pss", "light pss"];
    for (const mode of Object.keys(inputs))
      for (const name of order.slice(r).concat(order.slice(0, r))) {
        const p = spawnSync(
          process.execPath,
          ["--expose-gc", __filename, ...name.split(" "), mode],
          { encoding: "utf8" },
        );
        if (p.status !== 0) throw Error(p.stderr.slice(-1800));
        (samples[mode + " " + name] ??= []).push(JSON.parse(p.stdout));
      }
  }
  fs.writeFileSync("out/keys.json", JSON.stringify(samples, null, 2));
  for (const [key, rows] of Object.entries(samples))
    console.log(
      key,
      ...[0, 1, 2].map((idx) => median(rows.map((row) => row[idx])).toFixed(1)),
    );
}
