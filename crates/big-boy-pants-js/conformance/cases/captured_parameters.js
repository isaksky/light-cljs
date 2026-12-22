// bbp-authored conformance case.
// Derives from: none (simple parameters captured by nested functions).
// Sloppy mode covers mapped arguments. A strict function must see its
// own value even after an assignment to the arguments object.
(function () {
  function shared(a) {
    const read = () => () => a;
    const write = b => { a = b; };
    const first = read();
    write(2);
    return first();
  }
  function hoisted(a) { return read(); function read() { return a; } }
  function declared(a) { const read = () => a; var a = 4; return read(); }
  function mapped(a) { const read = () => a; arguments[0] = 5; return read(); }
  function strict(a) { "use strict"; const read = () => a; arguments[0] = 9; return read(); }
  function evaluated(a) { const read = () => a; eval("a = 7"); return read(); }
  function destructured(a) { const read = () => a; ({next:a} = {next:8}); return read(); }
  function iterated(a) { const read = () => a; for (a of [8, 9]) {} return read(); }
  function byValue(a) { return () => () => a; }
  return [byValue(1)()(), shared(0), hoisted(3), declared(0), mapped(0),
          strict(6), evaluated(0), destructured(0), iterated(0)].join("");
})();
