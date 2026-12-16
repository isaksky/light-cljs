// Aggregate V8 self samples by frame across inlining contexts.
const fs = require("node:fs");
for (const file of process.argv.slice(2)) {
  const data = JSON.parse(fs.readFileSync(file, "utf8"));
  const hits = new Map();
  for (const { hitCount: n, callFrame: f } of data.nodes) {
    const name =
      (f.functionName || "anonymous") +
      " " +
      (f.url.split("/").at(-1) || "") +
      ":" +
      (f.lineNumber + 1);
    hits.set(name, (hits.get(name) || 0) + n);
  }
  console.log(file);
  for (const [name, n] of [...hits.entries()]
    .sort((a, b) => b[1] - a[1])
    .slice(0, 12))
    console.log(((100 * n) / data.samples.length).toFixed(1), name);
}
