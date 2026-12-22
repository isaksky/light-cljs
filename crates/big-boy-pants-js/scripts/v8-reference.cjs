// The V8 oracle runs in a fresh process. Only the observed primitive, error
// class or object category crosses the boundary. Code under test runs as a
// script, with no CommonJS wrapper and no access to this driver's bindings.
const fs = require("node:fs");
const vm = require("node:vm");
const {pathToFileURL} = require("node:url");
const [file, mode] = process.argv.slice(2);
let rejection;
process.on("unhandledRejection", reason => { rejection = {reason}; });

function canonical(v) {
  if (v === null || v === undefined) return String(v);
  switch (typeof v) {
    case "number": return "number:" + (Object.is(v, -0) ? "-0" : String(v));
    case "string": {
      const units = [];
      for (let i = 0; i < v.length; i++) units.push(v.charCodeAt(i));
      return "utf16:[" + units.join(",") + "]";
    }
    case "boolean": return "boolean:" + v;
    case "bigint": return "bigint:" + v;
    case "symbol": return "symbol";
    default: return "object:" + typeof v;
  }
}

(async () => {
  let status = "returned", value;
  const print = (...values) => console.log(...values);
  const realm = vm.createContext({print, std: {gc: global.gc}, os: {setTimeout}});
  const ErrorType = vm.runInContext("Error", realm);
  try {
    if (mode === "module") {
      await import(pathToFileURL(file).href);
      value = "undefined";
    } else {
      const text = fs.readFileSync(file, "utf8");
      const directive = mode === "strict" ? '"use strict"; void 0;' : "";
      value = canonical(vm.runInContext(directive + text, realm, {filename: file}));
    }
  } catch (err) {
    status = "thrown";
    try {
      value = err instanceof ErrorType || err instanceof Error
        ? "error:" + String(err.name).replace(/[^\w]/g, "") : canonical(err);
    } catch { value = "object:object"; }
  }
  setImmediate(() => {
    if (rejection) { status = "rejected"; value = canonical(rejection.reason); }
    console.log('{:status :' + status + ' :value "' + value + '"}');
  });
})();
