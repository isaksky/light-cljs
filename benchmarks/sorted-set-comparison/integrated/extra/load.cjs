const { spawnSync } = require("node:child_process");
const assert = require("node:assert/strict");
if (process.argv[2]) {
  const start = performance.now();
  import("./" + process.argv[2] + ".mjs").then(({ default: main }) => {
    const initialized = performance.now();
    main("42", "3");
    const result = performance.now();
    console.log(JSON.stringify([initialized - start, result - start]));
  });
} else {
  const raw = { before: [], after: [] };
  function run(dir) {
    const r = spawnSync(process.execPath, [__filename, dir + "/sets"], {
      encoding: "utf8",
      env: { ...process.env, NODE_DISABLE_COMPILE_CACHE: "1" },
    });
    assert.equal(r.status, 0, r.stderr.slice(-1000));
    const [checksum, times] = r.stdout.trim().split("\n");
    assert.equal(checksum, "183853 1536 1577216 42 2047 183853 512 1024");
    return JSON.parse(times);
  }
  for (const d of Object.keys(raw)) run(d);
  for (let i = 0; i < 21; i++)
    for (const d of i % 2 ? ["before", "after"] : ["after", "before"])
      raw[d].push(run(d));
  for (const [name, samples] of Object.entries(raw))
    for (let phase of [0, 1]) {
      const sorted = samples.map((p) => p[phase]).sort((a, b) => a - b);
      console.log(
        name,
        phase ? "firstResult" : "import",
        [0, 5, 10, 15, 20].map((i) => sorted[i].toFixed(1)),
      );
    }
  require("node:fs").writeFileSync("load.json", JSON.stringify(raw));
}
