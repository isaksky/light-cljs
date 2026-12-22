import std;
import .regexp_compile;
import .regexp_match;

// Focused matcher, budget and shared image/snapshot validator tests.
// In particular, QuickJS 7d1c13c takes the shorter match for overlapping
// strings in lookbehind, so cover longest-first here independently.
fn expect(pattern: const u8[:], text: const u8[:], start: i64, end: i64) {
    var units: u16[>..] = []; js::decode(units, pattern, false);
    var bytes: u8[>..]  = []; regexp::compile_runtime(bytes, units, ['v', 'i']);
    let layout = program::pattern_layout(bytes, 0);
    assert(program::validate_patterns(bytes, layout, 0, false) == program::Error.None);
    let p = program::pattern_at(bytes, layout, 0);
    assert(p.failure == regexp_failure::None);
    var ops: program::PatternOp[>..] = [];
    for i in (p.instructions + p.members + p.names) { ops.push(program::pattern_op(bytes, layout, i)); }
    var input: u16[>..] = []; js::decode(input, text, false);
    var m = source::Matcher { allowance: source::max_match_steps() };
    assert(source::search(m, ops, p, input, 0) == match_status::Matched);
    assert(m.caps[2] == start && m.caps[3] == end);
    let used = m.used;
    print(pattern, " rows=", ops.len, " steps=", used);
    m.allowance = used - 1;
    assert(source::search(m, ops, p, input, 0) == match_status::Limit);
    m.allowance = used;
    assert(source::search(m, ops, p, input, 0) == match_status::Matched);
    assert(program::pattern_valid(p, ops, []));
    var invalid = p; invalid.flags = regexp_flag::Unicode;
    assert(!program::pattern_valid(invalid, ops, []));
    for i in ops.len {
        let old = ops[i];
        let k: i64 = old.kind;
        if k != regexp_op::Set && k != regexp_op::ReverseSet && k < regexp_op::SetRanges { continue; }
        ops[i].flags = regexp_op_flag::Inverted;
        assert(!program::pattern_valid(p, ops, []));
        ops[i] = old; ops[i].a = 1 << 30;
        assert(!program::pattern_valid(p, ops, []));
        ops[i] = old;
        if k == regexp_op::SetUnion || k == regexp_op::SetIntersect || k == regexp_op::SetSubtract {
            ops[i].kind = regexp_op::SetComplement;
            assert(!program::pattern_valid(p, ops, [])); ops[i] = old;
        }
    }
}
fn reject(pattern: const u8[:]) {
    var units: u16[>..] = []; js::decode(units, pattern, false);
    var out = js::Output {};
    assert(regexp::compile(out, units, ['v'], pattern_row::Runtime) == regexp_failure::Syntax);
}
// Every truncated compile must leave a valid failure row, even midway
// through a set, a reversed branch, a repeat or a named reference.
fn compile_limits() {
    var units: u16[>..] = [];
    js::decode(units, "(?<=^(?<x>[\\q{ab|c}]|d)+)\\k<x>", false);
    var full: u8[>..] = [];
    let used = regexp::compile_runtime_budgeted(full, units, ['v'], regexp::max_compile_steps());
    for budget in (used + 1) {
        var bytes: u8[>..] = [];
        let spent = regexp::compile_runtime_budgeted(bytes, units, ['v'], budget);
        let layout = program::pattern_layout(bytes, 0);
        assert(program::validate_patterns(bytes, layout, 0, false) == program::Error.None);
        let p = program::pattern_at(bytes, layout, 0);
        if budget < used {
            assert(spent > budget && p.failure == regexp_failure::Limit);
            assert(p.instructions == 0 && p.members == 0 && p.names == 0);
        } else { assert(spent == used && p.failure == regexp_failure::None && bytes == full); }
    }
}
fn main() {
    expect("(?<=^((?=ab)[\\q{ab|xy}]))x", "abx", 0, 2);
    compile_limits();
    expect("(?<=([\\q{c|bc|abc}]))x", "abcx", 0, 3);
    expect("(?<=^ab([\\q{c|bc|abc}]))x", "abcx", 2, 3);
    expect("(?<=(\\p{RGI_Emoji}))x", "!👩🏽‍🚀x", 1, 8);
    expect("(?<=(\\p{RGI_Emoji}))x", "ⓜ️x", 0, 2);
    expect("^(\\p{RGI_Emoji})\\u{1f3fd}$", "👍🏽", 0, 2);
    expect("^([\\q{ab|a|}])ab$", "ab", 0, 0);
    expect("([\\p{L}&&[^x]])", "xK", 1, 2);
    expect("([\\q{ſa|x}--x])", "xSa", 1, 3);
    reject("[\\q{a-b}]");
    reject("[^\\q{ab}--\\q{ab}]");
}
