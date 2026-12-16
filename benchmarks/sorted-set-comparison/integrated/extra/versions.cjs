const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
if (process.argv[2]) {
  require("./" + process.argv[2] + "/history.js");
  const [start, churn, sum] = globalThis.historyOps;
  const n = 100000,
    edits = 8192,
    items = Array.from({ length: n }, (_, i) => 2 * i);
  let seed = 420;
  for (let i = n - 1; i > 0; i--) {
    seed = (1664525 * seed + 1013904223) >>> 0;
    const j = Math.floor((seed * (i + 1)) / 2 ** 32);
    [items[i], items[j]] = [items[j], items[i]];
  }
  const old = start(items),
    expected = n * (n - 1);
  assert.equal(sum(old), expected);
  function heap() {
    global.gc();
    global.gc();
    return process.memoryUsage().heapUsed;
  }
  function run() {
    const versions = new Array(edits);
    const h = heap(),
      begin = performance.now();
    const end = churn(old, items, versions);
    let ns = ((performance.now() - begin) * 1e6) / edits;
    const bytes = (heap() - h) / edits;
    for (let k = 0; k < edits; k += 1023)
      assert.equal(sum(versions[k]), expected + k + 1);
    assert.equal(sum(end), expected + edits);
    assert.equal(sum(old), expected);
    return [ns, bytes];
  }
  run();
  console.log(JSON.stringify(run()));
} else {
  const data = { before: [], after: [] };
  for (let i = 0; i < 7; i++)
    for (const v of i % 2 ? ["before", "after"] : ["after", "before"]) {
      const p = spawnSync(process.execPath, ["--expose-gc", __filename, v], {
        encoding: "utf8",
      });
      assert.equal(p.status, 0, p.stderr.slice(-1000));
      data[v].push(JSON.parse(p.stdout));
    }
  require("node:fs").writeFileSync("versions.json", JSON.stringify(data));
  for (const [kind, rows] of Object.entries(data))
    console.log(
      kind,
      "ns and bytes per retained edit pair",
      [0, 1].map((i) => rows.map((r) => r[i]).sort((a, b) => a - b)[3]),
    );
}
