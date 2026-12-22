import std;
import .js_syntax;
import .number_text;
import .export_schema;

namespace js;

// GSP is also the boundary for eval and Function. No parser pointers,
// intern tables, or caller-owned values occur in it. Instruction operands
// are relative to a function, jumps are byte offsets within that function.
struct Instruction { descriptor: u32, operand: u32, start: u32, end: u32, pc: u32 }
struct Jump { instruction: i64, level: i64, continuing: bool }
struct Control { loop_body: bool, switch_body: bool, label: Token, handlers: i64, iterator: bool = false }
enum Handler { Catch, Finally, Pending }
root struct Output {
    rows:            u32[>..]         = [], constants: u32[>..] = [], children: u32[>..] = [],
    ops:             Instruction[>..] = [], units: u16[>..] = [],
    sites:           u32[>..]         = [], sources: u32[>..] = [], records: u8[>..] = [],
    patterns:        u32[>..]         = [], pattern_ops: u32[>..] = [], pattern_units: u16[>..] = [],
    id:              i64              = 0, pc: i64 = 0, locals: i64 = 0, strict: bool = false,
    constants_start: i64              = 0, children_start: i64 = 0, ops_start: i64 = 0,
    token:           Token            = Token {}, jumps: Jump[>..] = [], controls: Control[>..] = [],
    early:           i64[>..]         = [], excluded: i64[>..] = [], handlers: Handler[>..] = [], invalid: bool = false,
}
fn temp(o: Output&) -> i64 { let i = o.locals; o.locals += 1; return i; }
fn emit(o: Output&, op: i64, arg: i64 = 0) -> i64 {
    let at = o.ops.len; let code = export_descriptor(op);
    if code < 0 || arg < 0 || (code >> 16 == 2 && arg > 65535) || at >= 1048576 { o.invalid = true; return -1; }
    o.ops.push(Instruction { descriptor: code as u32, operand: arg as u32, start: o.token.start as u32, end: o.token.end as u32, pc: o.pc as u32 });
    o.pc += 1 + (code >> 16); return at;
}
fn patch(o: Output&, instruction: i64, pc: i64 = -1) {
    if instruction >= 0 { o.ops[instruction].operand = (if pc >= 0 { pc } else { o.pc }) as u32; }
}
fn constant_index(o: Output&, tag: i64, a: i64 = 0, b: i64 = 0) -> i64 {
    let i = o.constants.len / 3 - o.constants_start;
    o.constants.push(tag as u32); o.constants.push(a as u32); o.constants.push(b as u32); return i;
}
fn push_number(o: Output&, n: f64) {
    let bits = number::bits(n);
    let index = constant_index(o, constant::Number, (bits & 0xffffffff) as i64, (bits >> 32) as i64);
    emit(o, opcode::Const, index);
}
fn push_boolean(o: Output&, b: bool) {
    let i = constant_index(o, constant::Bool, if b { 1 } else { 0 }); emit(o, opcode::Const, i);
}
fn push_null(o: Output&) { let i = constant_index(o, constant::Null); emit(o, opcode::Const, i); }
fn finish_string(o: Output&, first: i64) -> i64 {
    let count = o.units.len - first;
    // Repeated nearby property names are common in emitted compiler code.
    // A bounded search keeps the cost linear even for giant literals.
    let limit = max(o.constants_start, o.constants.len / 3 - 24);
    var i = o.constants.len / 3;
    while i > limit {
        i -= 1; let row = i * 3;
        if o.constants[row] != constant::String || o.constants[row + 2] != count { continue; }
        let base: i64 = o.constants[row + 1];
        if o.units[base..(base + count)] == o.units[first..] {
            o.units.resize(first); return i - o.constants_start;
        }
    }
    return constant_index(o, constant::String, first, count);
}
fn string_index(o: Output&, text: const u8[:]) -> i64 {
    let first = o.units.len;
    if !decode(o.units, text, false) { o.invalid = true; }
    return finish_string(o, first);
}
fn named(o: Output&, op: i64, name: const u8[:]) { let index = string_index(o, name); emit(o, op, index); }
fn numeric_value(p: Tree&, tok: Token, strict: bool) -> f64 {
    let s = text(p, tok); var t: u8[>..] = [];
    if s.len > 1 && s[0] == '0' && digit(s[1]) < 10 {
        if strict { fail_at(p, tok, "Leading zero in strict numeric literal"); return 0.0; }
        var octal = true; for c in s { if digit(c) >= 8 { octal = false; break; } }
        if octal { t.append("0o"); }
    }
    for c in s { if c != '_' { t.push(c); } }
    let value = number::parse_literal(t);
    if value != value { fail_at(p, tok, "Invalid numeric literal"); }
    return value;
}
fn add_name(p: Tree&, o: Output&, t: Token) {
    let s = text(p, t);
    if t.kind == Lexeme.String {
        if !decode(o.units, s[1..(s.len - 1)], true, o.strict) { fail_at(p, t, "Invalid string escape"); }
    } else if t.kind == Lexeme.Number {
        let n = numeric_value(p, t, o.strict); var digits: u8[>..] = []; number::append_decimal(digits, n); decode(o.units, digits, false);
    } else if !decode(o.units, s, t.escaped) { fail_at(p, t, "Invalid identifier escape"); }
}
fn name_index(p: Tree&, o: Output&, t: Token) -> i64 {
    let first = o.units.len; add_name(p, o, t); return finish_string(o, first);
}
fn name_op(p: Tree&, o: Output&, op: i64, t: Token) { let k = name_index(p, o, t); emit(o, op, k); }
fn bigint_literal(p: Tree&, o: Output&, t: Token) {
    let s = text(p, t); let first = o.units.len; o.units.push(0);
    var base: i64 = 10; var pos: i64 = 0;
    if s.len > 2 && s[0] == '0' {
        base = match s[1] { 'x', 'X' => 16, 'o', 'O' => 8, 'b', 'B' => 2, _ => 10 };
        if base != 10 { pos = 2; }
    }
    for c in s[pos..(s.len - 1)] {
        if c == '_' { continue; }
        var carry = digit(c);
        for i in (first + 1)..o.units.len {
            carry += base * o.units[i]; o.units[i] = (carry & 65535) as u16; carry >>= 16;
        }
        if carry != 0 { o.units.push(carry as u16); }
    }
    let k = constant_index(o, constant::BigInt, first, o.units.len - first); emit(o, opcode::Const, k);
}
fn begin_function(p: Tree&, o: Output&, id: i64) {
    let f = p.functions[id]; o.id = id; o.pc = 0; o.strict = f.strict; o.locals = f.locals;
    o.constants_start = o.constants.len / 3; o.children_start = o.children.len; o.ops_start = o.ops.len;
    o.token = p.nodes[f.node].tok;
}
fn finish_function(p: Tree&, o: Output&) {
    let f = p.functions[o.id]; let x = p.nodes[f.node];
    var flags: i64 = if f.strict { 1 } else { 0 };
    if f.simple { flags |= function_row::SimpleParameters; }
    var lo: i64 = 0; var hi: i64 = 0;
    if x.kind == Kind.Function {
        lo = x.tok.start; hi = x.d; flags |= function_row::SourceText;
        if f.class_node != 0 { let class_node = p.nodes[f.class_node]; lo = class_node.tok.start; hi = class_node.end; }
        if x.flags & flag::Generator != 0 { flags |= 1 << 16; }
        if x.flags & flag::Async != 0 { flags |= 1 << 17; }
        if x.flags & flag::Constructor != 0 {
            flags |= (if x.flags & (flag::Derived | flag::DefaultConstructor) == (flag::Derived | flag::DefaultConstructor) { constructor::DefaultDerivedClass } else if x.flags & flag::Derived != 0 { constructor::DerivedClass } else { constructor::BaseClass }) << 8;
        } else if x.flags & (flag::Arrow | flag::Method | flag::Async | flag::Generator) == 0 { flags |= constructor::Ordinary << 8; }
    }
    let name = o.units.len;
    if x.flags & flag::Getter != 0 { decode(o.units, "get "); }
    if x.flags & flag::Setter != 0 { decode(o.units, "set "); }
    if f.name.end > f.name.start { add_name(p, o, f.name); }
    let count = o.constants.len / 3 - o.constants_start;
    if o.invalid || o.locals > 65535 || count > 65536 || o.units.len > 1048576 || o.constants.len > 3145728 {
        fail_at(p, x.tok, "JavaScript program exceeds image limits", true); return;
    }
    for v in [o.ops_start, o.ops.len - o.ops_start, o.constants_start, count, o.children_start, o.children.len - o.children_start,
              f.params, o.locals, f.captures, name, o.units.len - name, f.length, flags, lo, hi] { o.rows.push(v as u32); }
}
fn write_word(bytes: u8[>..]&, value: i64) {
    bytes.push((value & 255) as u8); bytes.push(((value >> 8) & 255) as u8);
    bytes.push(((value >> 16) & 255) as u8); bytes.push(((value >> 24) & 255) as u8);
}
fn words(bytes: u8[>..]&, values: const u32[:]) { for value in values { write_word(bytes, value); } }
fn write_units(bytes: u8[>..]&, values: const u16[:]) {
    for value in values { bytes.push((value & 255) as u8); bytes.push((value >> 8) as u8); }
}
fn write_patterns(bytes: u8[>..]&, o: const Output&) {
    write_word(bytes, o.patterns.len / pattern_row::Words); write_word(bytes, o.pattern_ops.len / 5); write_word(bytes, o.pattern_units.len);
    words(bytes, o.patterns); words(bytes, o.pattern_ops); write_units(bytes, o.pattern_units);
}
fn write_image(bytes: u8[>..]&, p: const Tree&, o: const Output&) {
    bytes.append("GSP\0"); write_word(bytes, 7);
    for n in [p.source.len, p.functions.len, o.constants.len / 3, o.children.len, o.ops.len, o.units.len] { write_word(bytes, n); }
    bytes.append(p.source); words(bytes, o.rows); words(bytes, o.constants); words(bytes, o.children);
    for ins in o.ops { write_word(bytes, ins.descriptor); write_word(bytes, ins.operand); write_word(bytes, ins.start); write_word(bytes, ins.end); write_word(bytes, ins.pc); }
    write_units(bytes, o.units);
    write_word(bytes, o.sites.len / 5); write_word(bytes, o.sources.len / 3); write_word(bytes, o.records.len);
    words(bytes, o.sites); words(bytes, o.sources); bytes.append(o.records);
    write_patterns(bytes, o);
}
