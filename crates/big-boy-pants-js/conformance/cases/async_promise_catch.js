// bbp-authored conformance case.
// Derives from: none (ECMAScript Promise.prototype.catch).
(function () {
  const run = Promise.prototype.catch;
  const token = {};
  let log = "";
  const inner = { then(a, b) { log += "i"; return b; } };
  const target = Object.create({
    get then() {
      if (this !== proxy || run.call(inner, token) !== token) throw "receiver";
      log += "g";
      return function (a, b) {
        if (arguments.length !== 2 || a !== undefined || b !== token || this !== proxy) throw "arguments";
        log += "c";
        return token;
      };
    }
  });
  const proxy = new Proxy(target, {
    get(t, k, receiver) { log += k; return Reflect.get(t, k, receiver); }
  });
  if (run.call(proxy, token, 42) !== token || log !== "thenigc") throw log;
  const p = Promise.resolve(1);
  p.then = function (a, b) { return this === p && b === 42; };
  if (p.catch(42) !== true) throw "override";
  for (const value of [null, undefined, {then: 0}]) {
    try { run.call(value); throw "missing type error"; }
    catch (e) { if (!(e instanceof TypeError)) throw e; }
  }
  for (const value of [{get then() {throw token;}}, {then() {throw token;}}]) {
    try { run.call(value); throw "missing throw"; }
    catch (e) { if (e !== token) throw e; }
  }
  Number.prototype.then = function (a, b) { return this === 4 && a === undefined && b === token; };
  if (!run.call(4, token)) throw "primitive";
  return log;
})();
