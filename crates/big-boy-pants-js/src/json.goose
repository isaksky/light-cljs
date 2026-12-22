import std;
import .source_vm;
import .realm;
import .js_lexer;
import .number_text;
import .array_callbacks;
import .array_methods;
import .object_statics;
import .function_calls;
import .regexp_object;

namespace source;

// ECMAScript JSON uses UTF-16 code units, including unpaired surrogates.
// Parsing has no user-code calls. Objects get own data properties even for
// "__proto__". Whitespace, escapes and number syntax are JSON's narrower
// grammar. A reviver only runs after the entire input has been validated.
inline fn json_peek(s: const u16[:], pos: i64) -> i64 {
    return if pos < s.len { s[pos] } else { -1 };
}
fn json_space(s: const u16[:], pos: i64&) {
    while pos < s.len {
        let c = s[pos];
        if c != ' ' && c != 9 && c != 10 && c != 13 { break; }
        pos += 1;
    }
}
fn json_bad(h: Heap&) -> Value {
    if h.fault == Fault.None { h.fault = Fault.SyntaxError; }
    return Value.Undefined;
}
fn json_text(h: Heap&, s: const u16[:], pos: i64&) -> Value {
    if json_peek(s, pos) != '"' { return json_bad(h); }
    pos += 1;
    var units: u16[>..] = [];
    while pos < s.len {
        let c = s[pos]; pos += 1;
        if c == '"' { return string(h, units); }
        if c < 32 { return json_bad(h); }
        if c != '\\' { units.push(c); continue; }
        if pos == s.len { return json_bad(h); }
        let e = s[pos]; pos += 1;
        match e {
            '"', '\\', '/' => { units.push(e); },
            'b' => { units.push(8); }, 'f' => { units.push(12); },
            'n' => { units.push(10); }, 'r' => { units.push(13); }, 't' => { units.push(9); },
            'u' => {
                if s.len - pos < 4 { return json_bad(h); }
                var u: i64 = 0;
                for i in 4 {
                    let n = js::digit(s[pos]); pos += 1;
                    if n == 16 { return json_bad(h); }
                    u = u * 16 + n;
                }
                units.push(u as u16);
            },
            _ => { return json_bad(h); },
        }
    }
    return json_bad(h);
}

fn json_digits(s: const u16[:], pos: i64&) -> bool {
    let start = pos;
    while pos < s.len && s[pos] >= '0' && s[pos] <= '9' { pos += 1; }
    return pos > start;
}

fn json_number(h: Heap&, s: const u16[:], pos: i64&) -> Value {
    let start = pos;
    if json_peek(s, pos) == '-' { pos += 1; }
    if json_peek(s, pos) == '0' { pos += 1; }
    else if !json_digits(s, pos) { return json_bad(h); }
    if json_peek(s, pos) == '.' {
        pos += 1;
        if !json_digits(s, pos) { return json_bad(h); }
    }
    let e = json_peek(s, pos);
    if e == 'e' || e == 'E' {
        pos += 1;
        let sign = json_peek(s, pos);
        if sign == '-' || sign == '+' { pos += 1; }
        if !json_digits(s, pos) { return json_bad(h); }
    }
    var bytes: u8[>..] = [];
    for c in s[start..pos] { bytes.push(c as u8); }
    return number(number::parse_literal(bytes));
}

recursive fn json_value(h: Heap&, s: const u16[:], pos: i64&, items: Value[>..]&, depth: i64) -> Value {
    if depth < 0 { h.fault = Fault.StackLimit; return Value.Undefined; }
    json_space(s, pos);
    let c = json_peek(s, pos);
    if c == '"' { return json_text(h, s, pos); }
    if c == 't' || c == 'f' || c == 'n' {
        let word: u8[] = if c == 't' { "true" } else if c == 'f' { "false" } else { "null" };
        for u in word { if json_peek(s, pos) != u { return json_bad(h); } pos += 1; }
        return if c == 'n' { Value.Null } else { boolean(c == 't') };
    }
    if c != '[' && c != '{' { return json_number(h, s, pos); }
    let array = c == '[';
    let end = if array { ']' } else { '}' };
    let start = items.len;
    let obj = if array { Value.Undefined } else { allocate(h, Node { kind: node_kind::Object }) };
    if h.fault != Fault.None { return Value.Undefined; }
    pos += 1; json_space(s, pos);
    if json_peek(s, pos) != end {
        loop {
            var name = Value.Undefined;
            if !array {
                name = json_text(h, s, pos);
                if h.fault != Fault.None { return Value.Undefined; }
                name = intern(h, name); json_space(s, pos);
                if h.fault != Fault.None || json_peek(s, pos) != ':' { return json_bad(h); }
                pos += 1;
            }
            let v = json_value(h, s, pos, items, depth - 1);
            if h.fault != Fault.None { return Value.Undefined; }
            if array {
                if items.len >= h.limits.values { memory(h); return Value.Undefined; }
                items.push(v);
            } else if !define_own(h, obj.id(), name, v, attrs_data()) { return Value.Undefined; }
            json_space(s, pos);
            if json_peek(s, pos) != ',' { break; }
            pos += 1; json_space(s, pos);
        }
        if json_peek(s, pos) != end { return json_bad(h); }
    }
    pos += 1;
    if !array { return obj; }
    let v = new_array(h, items[start..]); items.resize(start); return v;
}
fn parse_json(job: Job&, input: Value) -> Value {
    let h .= job.heap;
    let text = to_string(h, form_value(h, input));
    if h.fault != Fault.None || !charge(h, str_len(h, text)) { return Value.Undefined; }
    var s:     u16[>..]   = []; append_utf16(h, text, s);
    var items: Value[>..] = []; var pos: i64 = 0;
    let v = json_value(h, s, pos, items, min(1024, h.limits.frames - job.frames.len));
    json_space(s, pos);
    if pos != s.len { json_bad(h); }
    if h.fault == Fault.SyntaxError {
        job.detail.clear();
        let message = str("Invalid JSON at position ", pos);
        for c in message { job.detail.push(c); }
    }
    return v;
}

// QuoteJSONString. Valid pairs stay literal. Isolated surrogates and
// controls without a named escape use four lowercase hexadecimal digits.
fn json_quote(h: Heap&, v: Value, out: u16[>..]&) -> bool {
    let hex = "0123456789abcdef"; let len = str_len(h, v);
    out.push('"');
    for i in len {
        if out.len > h.limits.units { return memory(h); }
        let c = unit(h, v, i);
        let named = match c {
            '"' => '"', '\\' => '\\', 8 => 'b', 9 => 't', 10 => 'n', 12 => 'f', 13 => 'r', _ => 0,
        };
        if named != 0 { out.push('\\'); out.push(named as u16); continue; }
        let high = c >= 0xd800 && c <= 0xdbff;
        let low = c >= 0xdc00 && c <= 0xdfff;
        if c < 32 || (high && (i + 1 == len || unit(h, v, i + 1) < 0xdc00 || unit(h, v, i + 1) > 0xdfff))
            || (low && (i == 0 || unit(h, v, i - 1) < 0xd800 || unit(h, v, i - 1) > 0xdbff)) {
            out.push('\\'); out.push('u');
            for j in 4 { out.push(hex[(c >> (12 - j * 4)) & 15]); }
        } else { out.push(c); }
    }
    out.push('"'); return true;
}

// A single frame walks one property. Its callee is a callback, a private
// property list, or undefined. Its receiver, input and output hold the
// holder, key and current value. The immutable gap, indentation depth,
// key list and completed child strings live on the VM operand stack.
// Consequently a getter, proxy trap or callback can suspend anywhere.
let json_pc::Parse = 0;
let json_pc::FilterLength = 1;
let json_pc::FilterItem = 2;
let json_pc::FilterText = 3;
let json_pc::Space = 4;
let json_pc::Value = 5;
let json_pc::Method = 6;
let json_pc::Replace = 7;
let json_pc::Emit = 8;
let json_pc::Unboxed = 9;
let json_pc::Length = 10;
let json_pc::Keys = 11;
let json_pc::Walk = 12;
let json_pc::Child = 13;
let json_pc::Revived = 14;

fn json_builtin(b: Builtin) -> bool { return b == Builtin.JsonParse || b == Builtin.JsonStringify; }
fn json_get(job: Job&, obj: Value, k: Value) {
    if job.heap.fault == Fault.None && push_operand(job, obj) { get_property(job, k, false); }
}
fn json_gap(h: Heap&, space: Value) -> Value {
    if space.is_string() {
        let n = str_len(h, space);
        if n <= 10 { return space; }
        var prefix: u16[..10] = [];
        for i in 10 { prefix.push(unit(h, space, i)); }
        return string(h, prefix);
    }
    if space.is_number() && space.num() >= 1 {
        let n = min(space.num(), 10.0) as i64;
        return text(h, "          "[..n]);
    }
    return Value.Undefined;
}
fn json_wrapper(h: const Heap&, v: Value) -> Value {
    if v.is_object() && node(h, v.id()).kind == node_kind::Wrapper { return node(h, v.id()).value; }
    return Value.Undefined;
}
fn json_frame(job: Job&, b: Builtin, base: i64, pc: i64, callback: Value, holder: Value, k: Value = Value.Undefined) -> i64 {
    if job.frames.len >= job.heap.limits.frames { job.heap.fault = Fault.StackLimit; return -1; }
    job.frames.push(Frame { function: -1, pc: pc, local_base: job.locals.len, operand_base: base, callee: callback,
        receiver: holder, input: k, native: Native.Json { which: b } });
    return job.frames.len - 1;
}
fn json_root(job: Job&, at: i64, v: Value, gap: Value) {
    let h .= job.heap;
    let holder = allocate(h, Node { kind: node_kind::Object });
    let empty = key_named(h, "");
    if h.fault != Fault.None || !add_own(h, holder.id(), empty, v, attrs_data()) { return; }
    let frame .= job.frames[at];
    job.operands.resize(frame.operand_base);
    if !push_operand(job, gap) || !push_operand(job, number(0)) { return; }
    frame.receiver = holder; frame.input = empty; frame.output = Value.Undefined;
    frame.pc = json_pc::Value; frame.argument_count = 0; frame.index = 0;
    push_operand(job, v);
}
fn json_space_value(job: Job&, at: i64) {
    let frame .= job.frames[at]; let space = job.operands[frame.operand_base];
    frame.pc = json_pc::Space;
    let wrapped = json_wrapper(job.heap, space);
    if wrapped.is_number() || wrapped.is_string() {
        start_convert(job, if wrapped.is_number() { Hint.Number } else { Hint.String }, true, 1, 1);
    }
}
fn start_json(job: Job&, b: Builtin, args: const Value[:], base: i64) {
    let h .= job.heap;
    let value = form_value(h, arg(args, 0)); let replacer = arg(args, 1); let space = arg(args, 2);
    if h.fault != Fault.None { return; }
    let callback = if callable(h, replacer) { replacer } else { Value.Undefined };
    job.operands.resize(base);
    if b == Builtin.JsonParse {
        if json_frame(job, b, base, json_pc::Parse, callback, Value.Undefined) < 0 || !push_operand(job, value) { return; }
        if convertible(h, value) { start_convert(job, Hint.String, true, 1, 1); }
        return;
    }
    let at = json_frame(job, b, base, json_pc::Space, callback, value);
    if at < 0 || !push_operand(job, space) { return; }
    if callback.is_undefined() && is_array(h, replacer) {
        job.frames[at].pc = json_pc::FilterLength;
        job.frames[at].input = replacer;
        job.frames[at].callee = new_array(h, []);
        job.frames[at].output = allocate(h, Node { kind: node_kind::Object, parent_link: NodeLink.Null });
        if h.fault == Fault.None { json_get(job, replacer, key_named(h, "length")); }
    } else { json_space_value(job, at); }
}

// Build a snapshot of string/number keys in first-occurrence order. A
// getter on a later replacer entry can mutate the source array.
fn json_filter(job: Job&, at: i64) {
    let frame .= job.frames[at];
    if frame.index == frame.argument_count { json_space_value(job, at); return; }
    let k = index_key(job.heap, frame.index); frame.pc = json_pc::FilterItem;
    json_get(job, frame.input, k);
}

fn json_replace(job: Job&, at: i64, v: Value) {
    let frame .= job.frames[at]; frame.pc = json_pc::Emit;
    if callable(job.heap, frame.callee) {
        start_bound(job, frame.callee, frame.receiver, [frame.input, v], job.operands.len);
    } else { push_operand(job, v); }
}
fn json_object(job: Job&, at: i64, b: Builtin, v: Value) {
    let h .= job.heap; let frame .= job.frames[at];
    frame.output = v;
    if b == Builtin.JsonStringify {
        // A callback may start a distinct stringify. Stop at the first
        // intervening frame, and allow a shared (non-cyclic) subtree.
        var i = at;
        while i > 0 {
            i -= 1; let parent = job.frames[i];
            if parent.native != (Native.Json { which: Builtin.JsonStringify }) || parent.pc != json_pc::Child { break; }
            if parent.output == v { type_error(job, "Converting circular structure to JSON"); return; }
        }
    }
    if is_array(h, v) {
        frame.pc = json_pc::Length;
        json_get(job, v, key_named(h, "length"));
        return;
    }
    frame.pc = json_pc::Keys;
    if b == Builtin.JsonStringify && is_array(h, frame.callee) { push_operand(job, frame.callee); }
    else { start_keys(job, Builtin.ObjectKeys, v, job.operands.len); }
}

fn json_emit(job: Job&, at: i64, v: Value) {
    let h .= job.heap;
    let frame = job.frames[at];
    var result = Value.Undefined;
    if v.is_object() && !callable(h, v) {
        let x = json_wrapper(h, v);
        if x.is_number() || x.is_string() {
            job.frames[at].pc = json_pc::Unboxed;
            if push_operand(job, v) { start_convert(job, if x.is_number() { Hint.Number } else { Hint.String }, true, 1, 1); }
            return;
        }
        if x.is_bigint() { type_error(job, "Do not know how to serialize a BigInt"); return; }
        if !x.is_bool() { json_object(job, at, Builtin.JsonStringify, v); return; }
        result = to_string(h, x);
    } else if v.is_string() {
        var units: u16[>..] = [];
        if !json_quote(h, v, units) { return; }
        result = string(h, units);
    } else if v.is_number() && !(v.num() - v.num() == 0) {
        result = text(h, "null");
    } else if v.is_null() || v.is_bool() || v.is_number() {
        result = to_string(h, v);
    } else if v.is_bigint() { type_error(job, "Do not know how to serialize a BigInt"); return; }
    if h.fault == Fault.None { finish_native(job, frame, result); }
}

fn json_key(h: Heap&, list: Value, i: i64) -> Value {
    if list.is_undefined() { return index_key(h, i); }
    if !list.is_object() || node(h, list.id()).kind != node_kind::Array { h.fault = Fault.InvalidState; return Value.Undefined; }
    let k, ok = own_element(h, list, i);
    if !ok || !k.is_string() { if h.fault == Fault.None { h.fault = Fault.InvalidState; } return Value.Undefined; }
    return k;
}
fn json_indent(h: Heap&, gap: Value, depth: i64, out: u16[>..]&) -> bool {
    if !gap.is_string() || str_len(h, gap) == 0 { return true; }
    if depth < 0 || depth > (h.limits.units - out.len) / str_len(h, gap) { return memory(h); }
    out.push(10);
    for i in depth { append_utf16(h, gap, out); }
    return true;
}
fn json_join(job: Job&, frame: Frame, gap: Value, depth: i64, list: Value) -> Value {
    let h .= job.heap; let array = list.is_undefined();
    var out: u16[>..] = []; out.push(if array { '[' } else { '{' });
    var any = false;
    for i in frame.argument_count {
        let value = job.operands[frame.operand_base + 3 + i];
        if !array && value.is_undefined() { continue; }
        if any { out.push(','); }
        any = true;
        if !json_indent(h, gap, depth + 1, out) { return Value.Undefined; }
        if !array {
            let k = json_key(h, list, i);
            if h.fault != Fault.None || !json_quote(h, k, out) { return Value.Undefined; }
            out.push(':');
            if gap.is_string() && str_len(h, gap) > 0 { out.push(' '); }
        }
        if value.is_undefined() { for u in "null" { out.push(u); } }
        else if value.is_string() { append_utf16(h, value, out); }
        else { h.fault = Fault.InvalidState; return Value.Undefined; }
        if out.len > h.limits.units { memory(h); return Value.Undefined; }
    }
    if any && !json_indent(h, gap, depth, out) { return Value.Undefined; }
    out.push(if array { ']' } else { '}' });
    return string(h, out);
}

fn json_revive(job: Job&, at: i64, v: Value) {
    let f .= job.frames[at]; f.pc = json_pc::Revived;
    start_bound(job, f.callee, f.receiver, [f.input, v], job.operands.len);
}
fn json_walk(job: Job&, at: i64, b: Builtin) {
    let h .= job.heap; let f = job.frames[at]; let base = f.operand_base;
    let parsing = b == Builtin.JsonParse;
    let n = if parsing { 0 } else { f.index };
    if job.operands.len != base + 3 + n || !f.output.is_object() || f.index > f.argument_count || f.index < 0 { h.fault = Fault.InvalidState; return; }
    let gap = job.operands[base]; let depth_value = job.operands[base + 1]; let list = job.operands[base + 2];
    if !depth_value.is_number() || !(depth_value.num() >= 0 && depth_value.num() <= h.limits.frames) { h.fault = Fault.InvalidState; return; }
    let depth = depth_value.num() as i64;
    if f.index == f.argument_count {
        if parsing { json_revive(job, at, f.output); return; }
        let v = json_join(job, f, gap, depth, list);
        if h.fault == Fault.None { finish_native(job, f, v); }
        return;
    }
    let o = f.output; let k = json_key(h, list, f.index);
    if h.fault != Fault.None { return; }
    job.frames[at].pc = json_pc::Child;
    if json_frame(job, b, job.operands.len, json_pc::Value, f.callee, o, k) < 0 { return; }
    if !push_operand(job, gap) || !push_operand(job, number(depth + 1)) { return; }
    json_get(job, o, k);
}
fn json_step(job: Job&, f: Frame, b: Builtin) {
    let h .= job.heap; let at = job.frames.len - 1; let base = f.operand_base;
    let frame .= job.frames[at];
    let count = job.operands.len - base;
    if count < 1 { h.fault = Fault.InvalidState; return; }
    match f.pc {
        json_pc::Parse => {
            let input = job.operands.pop();
            let v = parse_json(job, input);
            if h.fault != Fault.None { return; }
            if f.callee.is_undefined() { finish_native(job, f, v); }
            else { json_root(job, at, v, Value.Undefined); }
        },
        json_pc::FilterLength, json_pc::Length => {
            let n, ok = length_value(job, b); if !ok { return; }
            frame.argument_count = n as i64;
            if f.pc == json_pc::FilterLength { json_filter(job, at); return; }
            frame.pc = json_pc::Walk;
            push_operand(job, Value.Undefined);
        },
        json_pc::FilterItem, json_pc::FilterText => {
            let item = job.operands.pop();
            let boxed = json_wrapper(h, item);
            if f.pc == json_pc::FilterItem && (boxed.is_number() || boxed.is_string()) {
                frame.pc = json_pc::FilterText;
                job.operands.push(item); start_convert(job, Hint.String, true, 1, 1); return;
            }
            if item.is_number() || item.is_string() {
                let k = intern(h, to_string(h, item));
                if h.fault != Fault.None { return; }
                let v, found = own_property(h, f.output, k);
                if !found && (!add_own(h, f.output.id(), k, boolean(true), attrs_data()) || !push_element(h, f.callee, k)) { return; }
            }
            frame.index += 1; json_filter(job, at);
        },
        json_pc::Space => {
            let gap = json_gap(h, form_value(h, job.operands[base]));
            if h.fault == Fault.None { json_root(job, at, f.receiver, gap); }
        },
        json_pc::Value => {
            let v = form_value(h, job.operands.pop());
            if h.fault != Fault.None { return; }
            if b == Builtin.JsonParse {
                if v.is_object() { json_object(job, at, b, v); }
                else { json_revive(job, at, v); }
            } else if v.is_object() || v.is_bigint() {
                frame.output = v; frame.pc = json_pc::Method;
                json_get(job, v, key_named(h, "toJSON"));
            } else { json_replace(job, at, v); }
        },
        json_pc::Method => {
            let method = job.operands.pop();
            if callable(h, method) {
                frame.pc = json_pc::Replace;
                start_bound(job, method, f.output, [f.input], job.operands.len);
            } else { json_replace(job, at, f.output); }
        },
        json_pc::Replace => { let value = job.operands.pop(); json_replace(job, at, value); },
        json_pc::Emit, json_pc::Unboxed => {
            let v = form_value(h, job.operands.pop());
            if h.fault == Fault.None { json_emit(job, at, v); }
        },
        json_pc::Keys => {
            let keys = job.operands[job.operands.len - 1];
            if !keys.is_object() || node(h, keys.id()).kind != node_kind::Array { h.fault = Fault.InvalidState; return; }
            frame.argument_count = node(h, keys.id()).length; frame.pc = json_pc::Walk;
        },
        json_pc::Walk => { json_walk(job, at, b); },
        json_pc::Child => {
            if b == Builtin.JsonParse {
                if count != 4 || !f.output.is_object() { h.fault = Fault.InvalidState; return; }
                let v = job.operands.pop();
                let k = json_key(h, job.operands[base + 2], f.index);
                if h.fault != Fault.None { return; }
                if v.is_undefined() { delete_property(h, f.output, k); }
                else { define_property(h, f.output, k, v, attrs_data()); }
            }
            frame.index += 1; frame.pc = json_pc::Walk;
        },
        json_pc::Revived => { let v = job.operands.pop(); finish_native(job, f, v); },
        _ => { h.fault = Fault.InvalidState; },
    }
}
