// Run the existing harnesses in child mode. Only the compiler and the
// order of the processes vary. Run from benchmarks/sorted-set-comparison.
const assert = require("node:assert/strict");
const { execFileSync } = require("node:child_process");
const fs = require("node:fs");
const core = "../core-ops";
const output = "out/tuned";
const compilers = {
  redblack: process.env.REDBLACK,
  bplus: process.env.BPLUS,
  tuned: process.env.LIGHT,
};
const order = [...Object.keys(compilers), "shadow"];
const ops = [
  "keys-small", "vals-small", "keys-hash100", "vals-hash100", "into-vec-keys-small",
  "sorted-map-assoc-100", "str-sorted-map-20", "into-sorted-map-small", "disj-sorted-set-100",
];
const run = (exe, args, options = {}) =>
  execFileSync(exe, args, { encoding: "utf8", maxBuffer: 4 << 20, ...options });
const node = (args, options) => run(process.execPath, args, options);
const median = (a) => a.slice().sort((a, b) => a - b)[a.length >> 1];
fs.mkdirSync(output, { recursive: true });

function prepare() {
  const build = (cwd, task) =>
    run("clojure", ["-M:shadow", "release", task], { cwd, stdio: "inherit" });
  run("clojure", ["-P", "-M:shadow"], { stdio: "inherit" });
  run("bb", ["port.bb"], { stdio: "inherit" });
  build(".", "bench");
  build(".", "keys");
  build(core, "bench");
}

function compile() {
  for (const [id, compiler] of Object.entries(compilers)) {
    assert(compiler, "Set absolute REDBLACK, BPLUS and LIGHT paths");
    for (const [main, path, suffix] of [["probe", "src", ""], ["keys", "extra", "-keys"]]) {
      const js = run(compiler, [
        "release", "--init-fn", "sorted." + main + "/main", "--source-paths", path,
        "--source-paths", "out/port", "--no-cache",
      ]);
      fs.writeFileSync("out/" + id + suffix + ".js", js);
    }
    run(compiler, ["release", "bench"], { cwd: core, stdio: "inherit" });
    fs.cpSync(core + "/out/light", core + "/out/tuned-" + id, { recursive: true });
  }
  for (const id of ["redblack", "bplus"]) {
    const sizes = node(["sizes.cjs"], { env: { ...process.env, BEFORE_LIGHT: compilers[id] } });
    fs.writeFileSync(output + "/sizes-vs-" + id + ".tsv", sizes);
  }
}

function controls(id) {
  const result = node([
    id === "shadow" ? "out/shadow.js" : "run-light.mjs", "7", "5", ops.join(","), "1",
  ], {
    cwd: core,
    env: { ...process.env, CORE_OPS_LIGHT_OUT: "out/tuned-" + id, NODE_NO_WARNINGS: "1" },
  });
  const rows = result.trim().split("\n").map((line) => line.split("\t"));
  assert.deepEqual(rows.map(([name]) => name).sort(), ops.slice().sort());
  return Object.fromEntries(rows.map(([name, ns, sum]) => {
    assert(Number.isFinite(+ns) && Number.isFinite(+sum));
    return [name, [+ns, +sum]];
  }));
}

function measure() {
  const samples = {};
  const rows = [["operation", ...order]];
  function group(name, rounds, trial, metrics) {
    const data = samples[name] = Object.fromEntries(order.map((id) => [id, []]));
    for (let i = 0; i < rounds; i++) {
      console.error(name, i + 1, "of", rounds);
      const start = i % order.length;
      for (const id of order.slice(start).concat(order.slice(0, start))) data[id].push(trial(id));
    }
    for (const [key, cost] of Object.entries(metrics(data.redblack[0]))) {
      rows.push([name + " " + key, ...order.map((id) => {
        const times = data[id].map(cost);
        assert(times.every(Number.isFinite), name + " " + key);
        return median(times).toFixed(2);
      })]);
    }
    fs.writeFileSync(output + "/samples.json", JSON.stringify(samples, null, 2) + "\n");
    fs.writeFileSync(output + "/medians.tsv", rows.map((r) => r.join("\t")).join("\n") + "\n");
  }
  const child = (script, ...args) => JSON.parse(node(["--expose-gc", script, ...args]));
  const fields = (row) => Object.fromEntries(Object.keys(row).map((k) => [k, (r) => r[k]]));
  group("controls", 5, controls, (ref) => Object.fromEntries(ops.map((op) => [op, (row) => {
    assert.equal(row[op][1], ref[op][1], op);
    return row[op][0];
  }])));
  group("integers", 5, (id) => child("run.cjs", id, "core"), fields);
  for (const mode of ["default", "numeric", "string", "object"]) {
    group(mode, 3, (id) => child("keys.cjs", id, "core", mode),
      () => ({ build: (r) => r[0], hit: (r) => r[1], heap: (r) => r[2] }));
  }
  group("ascending", 5, (id) => child("tuned/boundaries.cjs", id), fields);
}
const tasks = { prepare, compile, measure };
for (const name of process.argv.length > 2 ? process.argv.slice(2) : Object.keys(tasks)) tasks[name]();
