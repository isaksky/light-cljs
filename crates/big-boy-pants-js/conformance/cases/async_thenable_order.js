// bbp-authored conformance case.
// Derives from: none (ECMAScript Promise Resolve Functions and Await).
// Get runs before returning. NewPromiseResolveThenableJob calls then later.
(function () {
  let log = "";
  const x = Object.create({
    get then() {
      log += this === x ? "g" : "!";
      return function (resolve) {
        log += this === x ? "c" : "!";
        resolve(7);
        throw "ignored";
      };
    }
  });
  async function wait(v) {
    try {
      const n = await v;
      log += n;
    } catch (e) {
      log += e;
    }
  }
  async function give(v) { return v; }
  const a = wait(x);
  const b = give(x).then(n => { log += n; });
  const c = wait(new Proxy({}, {
    get(target, key, receiver) {
      log += key;
      throw "E";
    }
  }));
  log += "|";
  const early = log;
  Promise.resolve().then(() => { log += "t"; });
  async function check() {
    await a;
    await b;
    await c;
    if (log !== "ggthen|ccEt77") throw "order " + log;

    log = "";
    const proxy = new Proxy({}, {
      get(target, key, receiver) {
        log += receiver === proxy ? key : "!";
        wait(x);
        return function (resolve) {
          log += this === proxy ? "p" : "!";
          resolve(9);
        };
      }
    });
    const result = Promise.resolve().then(() => proxy);
    Promise.resolve().then(() => { log += "t"; });
    const value = await result;
    if (value !== 9 || log !== "thengtcp7") throw "nested " + log;
  }
  check();
  return early;
})();
