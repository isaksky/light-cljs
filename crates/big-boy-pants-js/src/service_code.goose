import std;
import .source_vm;
import .export_schema;

namespace source;

// A statically linked service image was validated at build time. Give a
// body its final, append-only PC range on first call. Breakpoints and
// exceptions keep the original source spans. New JS, direct eval and
// already active frames never have to move when a cold body is entered.
inline fn read_word(data: const u8[:], at: i64&) -> i64 {
    var word: i64 = 0;
    for i in 5 {
        if at >= data.len { return -1; }
        let b = data[at]; at += 1;
        word |= ((b & 127) as i64) << (7 * i);
        if b < 128 { return word; }
    }
    return -1;
}

fn thaw(c: Code&, id: i64) -> bool {
    let f = c.functions[id]; let base = c.ops.len;
    let data = c.image; var at: i64 = c.cold[id];
    if at == 0 || at > data.len || f.count > (data.len - at) / 6 || base + f.count > 4294967295 { return false; }
    var previous: i64 = 0;
    for i in f.count {
        if at >= data.len { return false; }
        let code = data[at]; at += 1;
        let flags = read_word(data, at);
        let arg = read_word(data, at);
        let offset = read_word(data, at);
        let delta = read_word(data, at);
        let width = read_word(data, at);
        let start = previous + (if (delta & 1) == 0 { delta / 2 } else { -1 - delta / 2 });
        if flags < 0 || flags > 131075 || arg < 0 || arg > 4294967295 || offset < 0 || offset > 4294967295 || delta < 0 || width < 0 || start < 0 || start + width > 4294967295 { return false; }
        var op = Op { code: code, direct_eval: (flags & 1) == 1, arg: arg as u32, offset: offset as u32, start: start as u32, end: (start + width) as u32, depth: (flags / 2 - 1) as i32 };
        if branches(op.code) {
            if op.arg < f.start || op.arg >= f.start + f.count { return false; }
            op.arg = (base + (op.arg - f.start)) as u32;
        }
        c.ops.push(op); c.ins.push(instruction(op));
        if op.code == opcode::JumpIfFalse { record_branch(c, base, f.constants, c.ops.len - 1); }
        previous = start;
    }
    c.functions[id].start = base as u32;
    c.cold[id] = 0;
    return true;
}
