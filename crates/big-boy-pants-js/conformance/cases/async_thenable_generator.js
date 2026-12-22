// bbp-authored conformance case.
// Derives from: none (ECMAScript AsyncGeneratorCompleteStep and Promise Resolve Functions).
(function () {
  let log = "";
  async function* values() { yield 1; return 2; }
  const it = values();
  const error = {};
  let nested;
  async function* more() { yield 3; log += "r"; }
  const other = more();
  Object.defineProperty(Object.prototype, "then", {
    configurable: true,
    get() {
      log += this.done ? "d" : "y";
      if (this.value === 3) {
        nested = other.next();
        log += "!";
      } else if (!this.done) throw error;
      if (this.value === 2) {
        nested = it.next();
        log += "!";
      }
    }
  });
  const a = it.next();
  const b = it.next();
  log += "|";
  async function check() {
    try {
      try { await a; throw "missing rejection"; }
      catch (e) { if (e !== error) throw e; }
      const second = await b;
      const third = await nested;
      if (!second.done || second.value !== 2 || !third.done || third.value !== undefined ||
          log !== "|ydd!") throw "requests " + log;

      // Reentry with a request already queued must start that request
      // immediately. The generator ends synchronously after the yield.
      log = "";
      const first = other.next();
      const queued = other.next();
      if ((await first).value !== 3 || !(await queued).done || !(await nested).done ||
          log !== "yrdd!") throw "reentry " + log;
    } finally {
      delete Object.prototype.then;
    }
  }
  check();
  return log;
})();
