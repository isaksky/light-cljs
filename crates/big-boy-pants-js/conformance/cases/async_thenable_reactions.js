// bbp-authored conformance case.
// Derives from: none (ECMAScript Promise Resolve Functions and Promise reactions).
(function () {
  let log = "";
  const thenable = {
    get then() {
      log += "g";
      return function (resolve) { log += "c"; resolve(9); };
    }
  };
  const a = Promise.resolve(3).finally(() => { log += "f"; return thenable; });
  const b = Promise.resolve().then(() => { log += "r"; return thenable; });
  Promise.resolve().then(() => { log += "t"; });
  async function check() {
    const values = await Promise.all([a, b]);
    if (values[0] !== 3 || values[1] !== 9 || log !== "fgrgtcc") throw "order " + log;

    // A non-callable result fulfills with the original object. Each
    // resolution reads it once, even when the property is inherited.
    log = "";
    const object = Object.create({ get then() { log += "g"; return 1; } });
    async function give() { return await object; }
    const p = give();
    log += "|";
    Promise.resolve().then(() => { log += "t"; });
    if (await p !== object || log !== "g|gt") throw "non-callable " + log;

    const error = {};
    async function reject() { return { get then() { log += "x"; throw error; } }; }
    const q = reject();
    log += "|";
    try { await q; throw "missing rejection"; }
    catch (e) { if (e !== error || log !== "g|gtx|") throw "rejection " + log; }

    // Forwarding a fulfillment without a callback resolves the new promise
    // in the draining job. A throw on its second lookup rejects only that promise.
    log = "";
    let count = 0;
    const forwarded = { get then() { log += "g"; if (++count === 2) throw error; } };
    const next = Promise.resolve(forwarded).then();
    log += "|";
    Promise.resolve().then(() => { log += "t"; });
    try { await next; throw "missing forwarded rejection"; }
    catch (e) { if (e !== error || log !== "g|gt") throw "forwarded " + log; }
  }
  check();
  return log;
})();
