// bbp-authored conformance case.
// Derives from: none (typed array set reads array-like sources in order). Completes with "ok" or the first failed check.
(function () {
  function fails(kind, f) {
    try { f(); } catch (e) { return e instanceof kind; }
    return false;
  }
  const bytes = new Uint8Array(7);
  const out = new Uint8ClampedArray(bytes.buffer, 1, 5);
  const a = [-1, 1.5, 2.5, 300];
  Object.defineProperty(a, Symbol.iterator, { get() { throw 1; } });
  if (out.set(a, "1.9") !== undefined || bytes.join() !== "0,0,0,2,2,255,0") return 1;

  let log = "";
  const offset = { valueOf() { log += "o"; return 1; } };
  const src = new Proxy({
    length: { valueOf() { log += "l"; return "3.8"; } },
    0: { [Symbol.toPrimitive](hint) { log += hint; return 8; } },
    get 1() { return out[1] + 1; },
    2: Symbol()
  }, { get(t, k) { log += k; return t[k]; } });
  if (!fails(TypeError, () => out.set(src, offset))) return 2;
  if (log !== "olengthl0number12" || out.join() !== "0,8,9,2,255") return 3;
  log = "";
  if (!fails(RangeError, () => out.set(src, 3)) || log !== "lengthl") return 4;
  if (!fails(RangeError, () => out.set(src, -1)) || log !== "lengthl") return 5;
  if (!fails(TypeError, () => out.set.call({}, src, offset)) || log !== "lengthl") return 6;
  if (!fails(TypeError, () => out.set(src, Symbol())) || log !== "lengthl") return 7;
  if (!fails(TypeError, () => out.set({ length: Symbol() }))) return 8;

  const inherited = Object.create({ 1: "7" });
  inherited.length = 3;
  inherited[0] = true;
  out.set(inherited);
  out.set("45", 3);
  if (out.join() !== "1,7,0,4,5") return 9;
  const changing = [{ valueOf() { changing.length = 1; return 6; } }, 4];
  out.set(changing);
  if (out.join() !== "6,0,0,4,5") return 10;

  const buf = new ArrayBuffer(8);
  const small = new Uint8Array(buf, 1, 3);
  small.set([11, 12, 13]);
  small[Symbol.iterator] = function () { throw 2; };
  const wide = new Uint16Array(4);
  wide.set(small, 1);
  if (wide[1] !== 11 || wide[2] !== 12 || wide[3] !== 13) return 11;
  wide.set(wide.subarray(1), 0);
  if (wide.join() !== "11,12,13,13") return 12;

  wide.set(wide.subarray(0, 3), 1);
  if (wide.join() !== "11,11,12,13") return 13;

  // An abrupt read leaves the preceding write visible and skips later reads.
  let seen = "";
  try {
    out.set({length: 3, 0: 3, get 1() { seen += out[0]; throw 7; }, get 2() { seen += "!"; }});
    return 14;
  } catch (e) { if (e !== 7 || seen !== "3" || out[0] !== 3) return 15; }
  return "ok";
})();
