// bbp-authored conformance case (light-cljs-939).
// Derives from: none (ECMAScript backward matching and the planner's examples).
// Return the number of checks, or minus the first failing row.
var rows = 0, failed = 0;
function row(ok) { rows++; if (ok !== true && failed === 0) failed = rows; }

row(/(?<=\$)\d+/.exec('cost $42')[0] === '42');
row(/(?<!\$)\b\d+/.exec('$4 7')[0] === '7');
row(/(?<=(\d)(\d))x/.exec('12x').join() === 'x,1,2');
row(/(?<=(?<n>a+))b/.exec('aaab').groups.n === 'aaa');
row(/(?<=^|,)x/g[Symbol.replace]('x,x', 'y') === 'y,y');
row(/(?<=a)/u.exec('a😀').index === 1);
row(/(?<=[a-z]{2})\d/i.exec('AB1')[0] === '1');

// Rightmost term first, but alternatives keep source order. A successful
// assertion is atomic even if the following backreference fails.
row(/(?<=([ab]+)([bc]+))$/.exec('abc').join() === ',a,bc');
row(/(?<=([ab]+)([bc]+?))$/.exec('abc').join() === ',ab,c');
row(/(?<=(b|ab))c/.exec('abc')[1] === 'b');
row(/(?<=(ab|b))c/.exec('abc')[1] === 'ab');
row(!/(?<=(b|ab))\1$/.test('abab'));
row(/(?<=([ab])+)c/.exec('abc')[1] === 'a');
row(/(?<=((a)|(b))+)c/.exec('abc')[3] === undefined);
row(/(?<=^a(?:|b)*)c/.test('abbc'));
row(/(?<=)x/.test('x') && !/(?<!)x/.test('x'));
row(/(?<!a(b+))c/.exec('bbc')[1] === undefined);
row(/(?:(?<=(a))z|b)/.exec('ab')[1] === undefined);

// Read a completed capture backwards. A group to the left of the
// reference has not participated yet, so its reference is empty.
row(/(?<=\1(a))b/.exec('aab').join() === 'b,a' && !/(?<=\1(a))b/.test('ab'));
row(/(?<=(a)\1)b/.test('ab'));
row(new RegExp('(?<=^\\k<n>(?<n>ab))c', 'i').test('ABabc'));
row(/(?<=^a(?=(bc))b)c/.exec('abc')[1] === 'bc');
row(/(?=b(?<=(ab))c)b/.exec('abc')[1] === 'ab');
row(/(?<=a(?<!x)b)c/.test('abc') && !/(?<=a(?<!a)b)c/.test('abc'));
row(/(?<=^a\b.)b/ms.test('a\nb') && !/(?<=^a\b.)b/m.test('a\nb'));

// Indices remain code-unit offsets outside the match. Surrogate pairs
// combine only in Unicode mode, lone surrogates remain matchable.
{ let r = /(?<=(.))b/duy; r.lastIndex = 2; let m = r.exec('😀b');
  row(m.index === 2 && m[1] === '😀' && m.indices[1].join() === '0,2' && r.lastIndex === 3); }
row(/(?<=😀)b/u.test('😀b') && /(?<=[😀])b/v.test('😀b'));
row(/(?<=(.))b/.exec('😀b')[1] === '\ude00' && !/(?<=\ude00)b/u.test('😀b'));
row(/(?<=\ud800)b/u.test('\ud800b') && /(?<=\udc00)b/u.test('\udc00b'));
row(/(?<=^\1(.a))b/u.test('😀a😀ab') && !/(?<=^\1(.a))b/u.test('😃a😀ab'));
row(/(?<=^\1(.))x/iu.test('𐐀𐐨x'));
row(/(?<=\p{Letter}+)x/u.test('πx'));
for (let s of ['(?<=a)?', '(?<!a)+', '(?<=a){2}', '(?<=a']) {
  let syntax = false;
  try { new RegExp(s); } catch (e) { syntax = e instanceof SyntaxError; }
  row(syntax);
}
rows = failed === 0 ? rows : -failed;
rows;
