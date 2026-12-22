// bbp-authored conformance case for Unicode sets.
// Derives from: none (set operations, class strings and properties of strings).
// A failing check returns its negative row number.
var rows = 0, failed = 0;
function row(ok) { rows++; if (!ok && !failed) failed = rows; }
function syntax(source, flags) {
    try { new RegExp(source, flags); } catch (e) { return e instanceof SyntaxError; }
    return false;
}
row(/^[\p{L}--\p{Lu}]+$/v.test("aβ") && !/^[\p{L}--\p{Lu}]+$/v.test("aΒ"));
row(/^[[a-z]&&[^aeiou]&&\w]+$/vi.test("KſB") && !/^[[a-z]--[aeiou]]+$/vi.test("A"));
row(!/\P{Lower}/iv.test("B") && /\P{Lower}/iu.test("B"));
row(/^[\q{ABC|K}&&\q{abc|k}]$/iv.test("AbC") && !/^[\q{ABC|K}&&\q{abc|k}]$/v.test("abc"));
row(/^[\q{a|}--a]$/v.test("") && !/^[\q{a|}--a]$/v.test("a"));
row(/[\q{a|ab|abc}]/v.exec("abcd")[0] === "abc");
row(/^([\q{a|ab|abc}])bc$/v.exec("abc")[1] === "a");
row(/^(?:[\q{|a}])*$/v.test("aaa"));
row(/[^[\q{ab}]&&a]/v.test("b") && /[^a--\q{ab}]/v.test("b"));
row(/^\p{Basic_Emoji}$/v.test("©️") && !/^\p{Basic_Emoji}$/v.test("©"));
row(/^\p{Basic_Emoji}$/iv.test("ⓜ️") && !/^\p{Basic_Emoji}$/v.test("ⓜ️"));
row(/^[\p{RGI_Emoji}&&\q{ⓜ️}]$/iv.test("Ⓜ️"));
row(/^\p{Emoji_Keycap_Sequence}$/v.test("1️⃣"));
row(/^\p{RGI_Emoji_Flag_Sequence}$/v.test("🇬🇧") && !/^\p{RGI_Emoji_Flag_Sequence}$/v.test("🇦🇦"));
row(/^\p{RGI_Emoji_Modifier_Sequence}$/v.test("👍🏽"));
row(/^\p{RGI_Emoji_Tag_Sequence}$/v.test("🏴\u{e0067}\u{e0062}\u{e0065}\u{e006e}\u{e0067}\u{e007f}"));
row(/^\p{RGI_Emoji_ZWJ_Sequence}$/v.test("👩🏽‍🚀"));
row(/^([\p{RGI_Emoji}--\p{Basic_Emoji}])$/v.exec("👍🏽")[1] === "👍🏽");
row(/^(\p{RGI_Emoji})\u{1f3fd}$/v.exec("👍🏽")[1] === "👍");
row(/^[\p{RGI_Emoji}\q{👩🏽‍🚀!}]$/v.test("👩🏽‍🚀!"));
row(/(?<=^ab([\q{c|bc|abc}]))x/v.exec("abcx")[1] === "c");
var m = /(\p{RGI_Emoji})x/dv.exec("!👩🏽‍🚀x");
row(m[1] === "👩🏽‍🚀" && m.indices[1].join() === "1,8" && m.index === 1);
var re = new RegExp("[\\p{RGI_Emoji}&&\\q{👍🏽|x}]", "dgv");
row(re.exec("x👍🏽").indices[0].join() === "1,5" && re.lastIndex === 5);
for (let flags of ["uv", "vu", "vv", "vuv", "uvg!", "vZ"]) row(syntax("", flags));
for (let source of ["[a&&]", "[a--]", "[a&&&b]", "[ab&&c]", "[a-z--b]", "[a--b&&c]",
                    "[a&&b-c]", "[!!]", "[/]", "[\\q{\\d}]", "[^\\q{}]",
                    "[^\\p{RGI_Emoji}]", "\\P{RGI_Emoji}"]) row(syntax(source, "v"));
row(syntax("\\p{RGI_Emoji}", "u") && syntax("[\\q{xy}]", "u"));
rows = failed ? -failed : rows;
rows;
