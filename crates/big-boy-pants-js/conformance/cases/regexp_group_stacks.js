// bbp-authored conformance case for iterative group parsing and emission.
// Derives from: none (regression for deep groups, quantifier syntax and reversed Unicode sets).
var rows = 0, failed = 0;
function row(ok) { rows++; if (!ok && !failed) failed = rows; }
function invalid(pattern, flags) {
  try { new RegExp(pattern, flags); return false; }
  catch (e) { return e instanceof SyntaxError; }
}
for (let pattern of ['{1}', 'a|{2,}', '(?:{1,2})', 'a*{2}', '(a){1}{2}',
                     '(?:a){2,1}', '(?<=a)?', '(?<!a){0}', '(a)++']) {
  row(invalid(pattern, ''));
}
row(invalid('(?=a)?', 'u') && invalid('(?=a)?', 'v'));
row(/(?=a)?a/.test('a') && /a{2,/.test('a{2,'));
let open = '(?:'.repeat(2000), close = ')'.repeat(2000);
row(invalid(open + 'a' + close + '{1}*', ''));
row(invalid(open + 'a' + close.slice(1), 'v'));
// The inner lookahead goes forward and the outer capture resumes backwards.
// The next iteration of the repeated group clears the earlier (b) capture.
let source = '(?<=^' + open + '((?=ab)[[a-z]--x]b)' + close + ')((b)|c)+';
let m = new RegExp(source, 'dv').exec('abbc');
row(m && m.index === 2 && m[0] === 'bc' && m[1] === 'ab' && m[2] === 'c' && m[3] === undefined);
row(m && m.indices[1][0] === 0 && m.indices[1][1] === 2 && m.indices[3] === undefined);
row(new RegExp('(?<=^' + open + '\\1(a|b)' + close + ')x').test('bbx'));
failed ? -failed : rows;
