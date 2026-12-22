// bbp-authored conformance case.
// Derives from: none (ECMAScript SpeciesConstructor and Promise reaction jobs).
(function () {
  class P extends Promise {}
  const p = P.resolve(5);
  if (!(p instanceof P) || P.resolve(p) !== p || P[Symbol.species] !== P) throw "subclass";
  const q = Promise.resolve(p);
  if (q === p || q instanceof P || !(p.then() instanceof P)) throw "wrapping";
  const r = P.reject(6).catch(x => x + 1);
  if (!(r instanceof P)) throw "catch species";

  const other = Promise.resolve(1);
  other.constructor = {[Symbol.species]: null};
  if (!(other.then() instanceof Promise)) throw "default";
  other.constructor = {[Symbol.species]: 7};
  try { other.then(); throw "invalid species"; }
  catch (e) { if (!(e instanceof TypeError)) throw e; }

  let log = "";
  function C(exec) { log += "C"; exec(x => { log += "r" + x; }, x => { log += "e" + x; }); }
  let resolve;
  const wait = new Promise(f => { resolve = f; });
  Object.defineProperty(wait, "constructor", {
    get() { log += "g"; return {get [Symbol.species]() { log += "s"; return C; }}; }
  });
  if (!(wait.then(x => { log += "f"; throw x; }) instanceof C)) throw "species";
  wait.then();
  resolve(8);
  log += "|";
  const a = Promise.resolve(1);
  const error = {};
  Object.defineProperty(a, "constructor", {
    get() { log += "a"; return {get [Symbol.species]() { log += "x"; throw error; }}; }
  });
  const adopted = Promise.resolve(a);
  if (adopted === a || log !== "gsCgsC|a") throw log;
  async function check() {
    try { await adopted; throw "adoption"; }
    catch (e) { if (e !== error || log !== "gsCgsC|afe8r8ax") throw log; }
    if (await q !== 5 || await r !== 7) throw "settlement";

    // The job uses the captured then method and the current species.
    const source = Promise.resolve(4);
    const copy = new Promise((ok, fail) => { ok(source); fail(0); });
    source.then = null;
    source.constructor = { get [Symbol.species]() { throw error; } };
    try { await copy; throw "late species"; }
    catch (e) { if (e !== error) throw e; }
  }
  check();
  return log;
})();
