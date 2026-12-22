// Compare two light builds on identical inputs and include the shadow
// releases for context. Run bb run.bb bench keys first.
const { execFileSync } = require("node:child_process");
const { readFileSync } = require("node:fs");
const { gzipSync, brotliCompressSync, constants } = require("node:zlib");
const { BEFORE_LIGHT, LIGHT } = process.env;
if (!BEFORE_LIGHT || !LIGHT) throw Error("Set BEFORE_LIGHT and LIGHT");
const probe = (app, path) => [
  "release", "--init-fn", "sorted." + app + "/main",
  "--source-paths", path, "--source-paths", "out/port", "--no-cache",
];
const expr = (form) => ["debug", "compile", "--optimize", "advanced", "-e", form];
const cases = {
  probe: probe("probe", "src"),
  keys: probe("keys", "extra"),
  "sorted-set": expr(`(fn [xs k]
    (let [s (apply sorted-set xs) t (disj (conj s k) 1)]
      [(count s) (get t k) (first (subseq t >= k)) (first (rseq s)) (reduce + 0 t)]))`),
  "exposed-map": expr("(fn [xs] (.-tree-map (apply sorted-set xs)))"),
  "sorted-map": expr("(fn [xs k] (get (apply sorted-map xs) k))"),
  "hash-set": expr("(fn [xs k] (conj (set xs) k))"),
};
function measure(js) {
  return [
    js.length, gzipSync(js, { level: 9 }).length,
    brotliCompressSync(js, { params: { [constants.BROTLI_PARAM_QUALITY]: 11 } }).length,
  ];
}
const shadowFiles = { probe: "out/shadow.js", keys: "out/shadow-keys.js" };
console.log("program\tencoding\tbefore\tafter\tdelta\tshadow");
for (const [name, args] of Object.entries(cases)) {
  const before = measure(execFileSync(BEFORE_LIGHT, args));
  const after = measure(execFileSync(LIGHT, args));
  const shadow = shadowFiles[name] && measure(readFileSync(shadowFiles[name]));
  ["raw", "gzip-9", "brotli-11"].forEach((encoding, i) => {
    console.log([name, encoding, before[i], after[i], after[i] - before[i], shadow?.[i] ?? "-"].join("\t"));
  });
}
