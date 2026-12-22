// bbp-authored conformance case.
// Derives from: none (ECMAScript PromiseResolve and NewPromiseCapability).
(function () {
  const p = Promise.resolve(1);
  const fake = {};
  let log = "";
  Object.defineProperty(p, "constructor", {get() { log += "g"; return fake; }});
  if (Promise.resolve.call(fake, p) !== p || log !== "g") throw "identity";
  try { Promise.resolve.call(null, p); throw "primitive"; }
  catch (e) { if (!(e instanceof TypeError) || log !== "g") throw e; }
  const q = Promise.resolve(2);
  Object.defineProperty(q, "constructor", {get() { throw fake; }});
  try { Promise.resolve(q); throw "constructor"; }
  catch (e) { if (e !== fake) throw e; }
  let save;
  function C(exec) {
    if (exec.length !== 2) throw "executor";
    save = exec;
    exec(undefined, undefined);
    exec(function (x) {
      if (this !== undefined || arguments.length !== 1) throw "receiver";
      log += "r" + x;
    }, x => { log += "e" + x; });
    return fake;
  }
  if (Promise.resolve.call(C, 3) !== fake || Promise.reject.call(C, 4) !== fake) throw "result";
  try { save(); throw "duplicate"; }
  catch (e) { if (!(e instanceof TypeError)) throw e; }
  // Either non-undefined field locks the executor, even before validation.
  let duplicate = false;
  function Partial(exec) {
    exec(undefined, 1);
    try { exec(() => {}, () => {}); }
    catch (e) { duplicate = e instanceof TypeError; }
  }
  try { Promise.reject.call(Partial, 0); throw "partial capability"; }
  catch (e) { if (!duplicate || !(e instanceof TypeError)) throw e; }
  function Broken(exec) { exec(1, 2); log += "b"; }
  try { Promise.resolve.call(Broken, 0); throw "malformed"; }
  catch (e) { if (!(e instanceof TypeError)) throw e; }
  function Throws(exec) { exec(() => {throw fake;}, () => {}); }
  try { Promise.resolve.call(Throws, 0); throw "callback"; }
  catch (e) { if (e !== fake) throw e; }

  // constructor is read before then. A throw from then rejects the wrapper.
  const source = Promise.resolve(1);
  Object.defineProperty(source, "constructor", {get() { log += "c"; return C; }});
  Object.defineProperty(source, "then", {get() { log += "t"; throw fake; }});
  const wrapped = Promise.resolve(source);
  if (wrapped === source || log !== "gr3e4bct") throw log;
  wrapped.then(() => { throw "unexpected fulfillment"; }, e => { if (e !== fake) throw e; });
  return log;
})();
