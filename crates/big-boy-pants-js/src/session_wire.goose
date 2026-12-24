import std;
import binary;
import .source_vm;
import .number_text;
import .js_lexer;
import .form_bridge;
import .regexp_object;

namespace session_wire;

// Compact binary wire (BBW1) value tags shared with src/goose/application.rs.
let bin_tag::Null: u8 = 0;
let bin_tag::False: u8 = 1;
let bin_tag::True: u8 = 2;
let bin_tag::I32: u8 = 3;
let bin_tag::F64: u8 = 4;
let bin_tag::Latin1: u8 = 5;
let bin_tag::Utf16: u8 = 6;
let bin_tag::Token: u8 = 7;
let bin_tag::Array: u8 = 8;
let bin_tag::LeafRef: u8 = 9;

// Compact snapshot node codes (low nibble); high nibble encodes provenance:
//   0x10 = cursor + 1 (sequential), 0x20 = null (0), 0x30 = explicit u32le id.
let snap_code::LeafRef: u8 = 0;
let snap_code::Nil: u8 = 1;
let snap_code::False: u8 = 2;
let snap_code::True: u8 = 3;
let snap_code::Number: u8 = 4;
let snap_code::String: u8 = 5;
let snap_code::Keyword: u8 = 6;
let snap_code::Symbol: u8 = 7;
let snap_code::List: u8 = 8;
let snap_code::Vector: u8 = 9;
let snap_code::Map: u8 = 10;
let snap_code::Set: u8 = 11;
let snap_code::None: u8 = 255;

// The existing light-cljs service ABI uses arrays of data, ASCII-escaped
// UTF-16 and four tagged numbers. Never evaluate requests as JavaScript,
// enumerate arbitrary objects or invoke a getter while crossing the pipe.
let max_bytes: i64 = 67108864;
let max_depth: i64 = 1024;
fn word(s: const u8[:], at: i64&, w: const u8[:]) -> bool {
    if at + w.len > s.len || s[at..(at + w.len)] != w { return false; }
    at += w.len; return true;
}

// Keep references out of arbitrary result arrays (including a malformed
// snapshot list produced by an overridden map). Only a position that the
// compiler decodes as a descriptor accepts this private representation.
enum Reply { Plain, Single, Batch, LegacySingle, LegacyBatch, Snapshots, Snapshot, Forms, Form }
fn reply_kind(h: source::Heap&, service: source::Value, compact: bool = false) -> Reply {
    if source::key_is(h, service, "importSnapshot") { return if compact { Reply.Single } else { Reply.LegacySingle }; }
    if source::key_is(h, service, "macroArguments") || source::key_is(h, service, "importEnvironment") { return if compact { Reply.Batch } else { Reply.LegacyBatch }; }
    if source::key_is(h, service, "exportForm") { return Reply.Form; }
    return Reply.Plain;
}
fn child_kind(h: source::Heap&, kind: Reply, row: const source::Node&, i: i64) -> Reply {
    if kind == Reply.Snapshots || kind == Reply.Single && i == 1 { return Reply.Snapshot; }
    if kind == Reply.Batch && i == 1 { return Reply.Snapshots; }
    if kind == Reply.LegacyBatch && i == 1 { return Reply.Forms; }
    if kind == Reply.Forms || kind == Reply.LegacySingle && i == 1 { return Reply.Form; }
    if kind == Reply.Form || kind == Reply.Snapshot {
        if i == 2 { return kind; }
        if i == 3 && !row.initialized() && row.count > 0 {
            let tag = source::array_slot(h, row, 0);
            if source::key_is(h, tag, "list") || source::key_is(h, tag, "vector") ||
                source::key_is(h, tag, "map") || source::key_is(h, tag, "set") { return if kind == Reply.Snapshot { Reply.Snapshots } else { Reply.Forms }; }
        }
    }
    return Reply.Plain;
}
// Private, unregistered provenance symbols have no Symbol.for link.
// Keep a weak hint to the original UTF-16 payload there. Unlike an
// array, a string cannot be changed by a JS callback. If the payload
// dies, reclamation clears the hint and we send the full descriptor.
// The description and all JavaScript-visible fields stay unchanged.
fn remember_leaf(heap: source::Heap&, fields: const source::Value[:]) {
    if fields.len < 4 || !fields[1].is_symbol() || !fields[2].is_null() { return; }
    let o = source::symbol_node(fields[1]);
    if o < 0 || source::node(heap, o).function == 0 { return; }
    let tag = fields[0];
    let token .= source::node_mut(heap, o);
    if fields[3].is_string() && source::key_is(heap, tag, "string") {
        token.length = form_tag::String;
        token.namespace_value = fields[3];
    } else if fields.len >= 5 && fields[3].is_null() && fields[4].is_string() {
        if source::key_is(heap, tag, "symbol") { token.length = form_tag::Symbol; }
        else if source::key_is(heap, tag, "keyword") { token.length = form_tag::Keyword; }
        else { return; }
        token.namespace_value = fields[4];
    }
}

// Compare the *final* descriptor after all callbacks, including any
// mutations of earlier snapshots. Only a dense exact leaf may travel by
// reference. No assumptions about the value's class or identity survive
// the JS call. The enclosing reply is still charged its full ABI size.
fn leaf_reference(heap: source::Heap&, row: const source::Node&, out: u8[>..]&, saved: i64&, cursor: i64&, snapshot: bool) -> bool {
    let o = source::symbol_node(source::array_slot(heap, row, 1));
    if o < 0 || !source::array_slot(heap, row, 2).is_null() { return false; }
    let token .= source::node(heap, o);
    if token.function == 0 || !token.namespace_value.is_string() { return false; }
    let tag = source::array_slot(heap, row, 0);
    let a = source::array_slot(heap, row, 3); let b = source::array_slot(heap, row, 4);
    let string = token.length == form_tag::String;
    if string {
        if !b.is_undefined() || !source::key_is(heap, tag, "string") { return false; }
    } else if !a.is_null() || !source::key_is(heap, tag, if token.length == form_tag::Symbol { "symbol" } else { "keyword" }) { return false; }
    let payload = if string { a } else { b };
    if !payload.is_string() || !source::same_text(heap, payload, token.namespace_value) { return false; }
    let before = out.len;
    if snapshot { edge(out, cursor, token.function, 'R'); }
    else { out.append("{\"$r\":"); format(out, token.function); out.push('}'); }
    saved += "[\"\",,null,null,\"\"]".len + source::str_len(heap, tag) + digits(token.function) - (out.len - before);
    for i in source::str_len(heap, payload) {
        let c = source::unit(heap, payload, i);
        saved += if c < 32 || c >= 127 { 6 } else if c == '"' || c == '\\' { 2 } else { 1 };
    }
    return true;
}

recursive fn read_value(heap: source::Heap&, s: const u8[:], at: i64&, elements: source::Value[>..]&, level: i64) -> source::Value, bool {
    let bad = source::js_undefined();
    if at >= s.len || level > max_depth || heap.fault != source::Fault.None { return bad, false; }
    if s[at] == '[' {
        at += 1; let start = elements.len;
        if !word(s, at, "]") {
            loop {
                let v, ok = read_value(heap, s, at, elements, level + 1);
                if !ok || elements.len >= heap.limits.values { return bad, false; }
                elements.push(v);
                if word(s, at, "]") { break; }
                if !word(s, at, ",") { return bad, false; }
            }
        }
        remember_leaf(heap, elements[start..]);
        let v = source::new_array(heap, elements[start..]); elements.resize(start); return v, heap.fault == source::Fault.None;
    }
    if s[at] == '"' {
        at += 1; let first = at; var simple = true;
        while at < s.len && s[at] != '"' {
            if s[at] < 32 { return bad, false; }
            if s[at] >= 128 { simple = false; }
            if s[at] == '\\' { simple = false; at += 1; }
            at += 1;
        }
        if at >= s.len { return bad, false; }
        // Compiler names, paths and most descriptors are unescaped ASCII.
        // Copy them straight to the VM's Latin-1 store. Escapes and UTF-8
        // still go through the exact same UTF-16 decoder as source literals.
        if simple {
            // Compiler tags and common names already have immutable key strings.
            let found = if at - first <= 32 { source::find_key(heap, s[first..at]) } else { source::js_undefined() };
            if found.is_string() {
                let ok = source::charge(heap, at - first);
                at += 1; return found, ok;
            }
            let v = source::text(heap, s[first..at]); at += 1; return v, heap.fault == source::Fault.None;
        }
        var units: u16[>..] = []; let valid = js::decode(units, s[first..at]); at += 1;
        if !valid { return bad, false; }
        let v = source::string(heap, units); return v, heap.fault == source::Fault.None;
    }
    if word(s, at, "null") { return source::js_null(), true; }
    if word(s, at, "false") { return source::boolean(false), true; }
    if word(s, at, "true") { return source::boolean(true), true; }
    if word(s, at, "{\"$p\":") {
        // Opaque bridge provenance. A private symbol has identity even
        // when different compiler values have identical printed text.
        let first = at;
        while at < s.len && s[at] >= '0' && s[at] <= '9' { at += 1; }
        let id, valid = parse_int(s[first..at]);
        if !valid || id <= 0 || id > 4294967295 || !word(s, at, "}") { return bad, false; }
        let token = source::allocate(heap, source::Node { kind: node_kind::JsSymbol, function: id as u32, namespace_value: source::js_null() });
        if !token.is_object() { return bad, false; }
        heap.tokens.push(token.id());
        return source::symbol_at(token.id()), true;
    }
    if word(s, at, "{\"$n\":\"") {
        if word(s, at, "NaN\"}") { return source::number(0.0 / 0.0), true; }
        if word(s, at, "-0\"}") { return source::number(-0.0), true; }
        if word(s, at, "Infinity\"}") { return source::number(1.0 / 0.0), true; }
        if word(s, at, "-Infinity\"}") { return source::number(-1.0 / 0.0), true; }
        return bad, false;
    }
    let first = at;
    while at < s.len && s[at] != ']' && s[at] != ',' { at += 1; }
    if at <= first || !number::decimal_literal(s[first..at]) { return bad, false; }
    return source::number(number::parse_literal(s[first..at])), true;
}
fn arguments(heap: source::Heap&, s: const u8[:], out: source::Value[>..]&) -> bool {
    var elements: source::Value[>..] = [];
    var at:       i64                = 0; if !word(s, at, "[") { return false; }
    if !word(s, at, "]") {
        loop {
            let v, ok = read_value(heap, s, at, elements, 0); if !ok || out.len >= 65536 { return false; }
            out.push(v);
            if word(s, at, "]") { break; }
            if !word(s, at, ",") { return false; }
        }
    }
    return at == s.len;
}
fn quoted(heap: const source::Heap&, value: source::Value, out: u8[>..]&) -> bool {
    out.push('"'); let hex = "0123456789abcdef";
    for i in source::str_len(heap, value) {
        if out.len >= max_bytes { return false; }
        let c = source::unit(heap, value, i);
        if c >= 32 && c < 127 {
            if c == '"' || c == '\\' { out.push('\\'); }
            out.push(c as u8);
        } else {
            out.append("\\u"); out.push(hex[c >> 12]); out.push(hex[(c >> 8) & 15]); out.push(hex[(c >> 4) & 15]); out.push(hex[c & 15]);
        }
    }
    out.push('"'); return true;
}
// Private snapshot stream. The cursor counts only explicit compact edges
// in this reply. Repeated, old and nonconsecutive IDs are signed deltas.
// A null edge does not advance it. Charge the original decimal width.
fn digits(n: i64) -> i64 {
    var value = n; var width: i64 = 1;
    while value >= 10 { value /= 10; width += 1; }
    return width;
}
fn edge(out: u8[>..]&, cursor: i64&, id: i64, code: u8) {
    if id == 0 { out.push('!'); }
    else {
        if id != cursor + 1 { out.push('~'); format(out, id - cursor); }
        cursor = id;
    }
    out.push(code);
}

// Scalar tags were just quoted on the old path. Inspecting them must
// not consume extra VM work. Collections still use the same charged
// checks as child_kind, in the same order.
fn scalar_tag(h: const source::Heap&, tag: source::Value, text: const u8[:]) -> bool {
    if source::str_len(h, tag) != text.len { return false; }
    for byte, i in text { if source::unit(h, tag, i) != byte { return false; } }
    return true;
}

// Inspect only final data slots. Never infer a child, order or payload
// from its parent. Unusual shapes retain the ordinary descriptor path.
fn snapshot_code(h: source::Heap&, row: const source::Node&) -> u8 {
    if !source::array_slot(h, row, 2).is_null() { return 0; }
    let tag = source::array_slot(h, row, 0);
    let a = source::array_slot(h, row, 3); let b = source::array_slot(h, row, 4);
    if b.is_string() && (a.is_string() || a.is_null()) {
        if scalar_tag(h, tag, "keyword") { return 'K'; }
        if scalar_tag(h, tag, "symbol") { return 'Y'; }
    }
    if !b.is_undefined() && !b.is_null() { return 0; }
    if a.is_object() && source::node(h, a.id()).kind == node_kind::Array {
        // A malformed tag must fall through without charging twice.
        if !scalar_tag(h, tag, "list") && !scalar_tag(h, tag, "vector") &&
            !scalar_tag(h, tag, "map") && !scalar_tag(h, tag, "set") { return 0; }
        if source::key_is(h, tag, "list") { return 'L'; }
        if source::key_is(h, tag, "vector") { return 'V'; }
        if source::key_is(h, tag, "map") { return 'M'; }
        if source::key_is(h, tag, "set") { return 'S'; }
    }
    if a.is_number() && scalar_tag(h, tag, "number") { return 'D'; }
    if a.is_string() && scalar_tag(h, tag, "string") { return 'U'; }
    if a.is_bool() && scalar_tag(h, tag, "bool") { return if a.flag() { 'T' } else { 'F' }; }
    if (a.is_undefined() || a.is_null()) && scalar_tag(h, tag, "nil") { return 'N'; }
    return 0;
}

fn encode(heap: source::Heap&, v: source::Value, out: u8[>..]&, kind: Reply = Reply.Plain) -> bool {
    var saved:  i64 = 0;
    var cursor: i64 = 0;
    return encode_value(heap, v, out, 0, kind, saved, cursor) && out.len + saved <= max_bytes;
}
recursive fn encode_value(heap: source::Heap&, v: source::Value, out: u8[>..]&, level: i64, kind: Reply, saved: i64&, cursor: i64&) -> bool {
    if out.len + saved >= max_bytes || level > max_depth || heap.fault != source::Fault.None { return false; }
    match v.parts() {
        Undefined, Null => { out.append("null"); },
        Bool => { out.append(if v.flag() { "true" } else { "false" }); },
        String => { return quoted(heap, v, out); },
        Symbol => {
            let o = source::symbol_node(v);
            if o < 0 || source::node(heap, o).function == 0 { return false; }
            format(out, source::node(heap, o).function);
        },
        Number => {
            let n = v.num();
            if n != n { out.append("{\"$n\":\"NaN\"}"); }
            else if n == 0 && 1.0 / n < 0 { out.append("{\"$n\":\"-0\"}"); }
            else if n == 1.0 / 0.0 { out.append("{\"$n\":\"Infinity\"}"); }
            else if n == -1.0 / 0.0 { out.append("{\"$n\":\"-Infinity\"}"); }
            else { number::append_decimal(out, n); }
        },
        Object => {
            let row .= source::node(heap, v.id());
            if row.kind != node_kind::Array { return false; }
            if (kind == Reply.Form || kind == Reply.Snapshot) && row.length == 5 && !row.initialized() && row.count >= 5 && level < max_depth {
                if leaf_reference(heap, row, out, saved, cursor, kind == Reply.Snapshot) { return out.len + saved <= max_bytes; }
                if kind == Reply.Snapshot {
                    let token = source::array_slot(heap, row, 1);
                    let o = source::symbol_node(token);
                    let id: i64 = if o < 0 { 0 } else { source::node(heap, o).function };
                    let code = if id > 0 || token.is_null() { snapshot_code(heap, row) } else { 0 };
                    if code != 0 {
                        let before = out.len;
                        edge(out, cursor, id, code);
                        let width = if id == 0 { 4 } else { digits(id) };
                        saved += "[\"\",,null,,]".len + source::str_len(heap, source::array_slot(heap, row, 0)) + width - (out.len - before);
                        let a = source::array_slot(heap, row, 3);
                        if code == 'N' || code == 'F' || code == 'T' { saved += if code == 'F' { 5 } else { 4 }; }
                        else if !encode_value(heap, a, out, level + 1, Reply.Snapshots, saved, cursor) { return false; }
                        if code == 'K' || code == 'Y' {
                            if !quoted(heap, source::array_slot(heap, row, 4), out) { return false; }
                        } else { saved += 4; }
                        return out.len + saved <= max_bytes;
                    }
                }
            }

            out.push('[');
            for i in row.length {
                if i > 0 { out.push(','); }
                let element, found = source::own_element(heap, v, i);
                let child = if element.is_object() { child_kind(heap, kind, row, i) } else { Reply.Plain };
                if !found || !encode_value(heap, element, out, level + 1, child, saved, cursor) { return false; }
            }
            out.push(']');
        },
        _ => { return false; },
    }
    return out.len <= max_bytes;
}

// ---- Compact Binary Wire (BBW1) ----

recursive fn read_bin_value(heap: source::Heap&, s: const u8[:], at: i64&, elements: source::Value[>..]&, level: i64) -> source::Value, bool {
    let bad = source::js_undefined();
    if at >= s.len || level > max_depth || heap.fault != source::Fault.None { return bad, false; }
    let tag = s[at]; at += 1;
    if tag == bin_tag::Null { return source::js_null(), true; }
    if tag == bin_tag::False { return source::boolean(false), true; }
    if tag == bin_tag::True { return source::boolean(true), true; }
    if tag == bin_tag::I32 {
        let v, ok = binary::read_i32le(s, at);
        if !ok { return bad, false; }
        at += 4;
        return source::number(v), true;
    }
    if tag == bin_tag::F64 {
        let v, ok = binary::read_f64le(s, at);
        if !ok { return bad, false; }
        at += 8;
        return source::number(v), true;
    }
    if tag == bin_tag::Latin1 {
        let len_u, ok = binary::read_u32le(s, at);
        let len: i64 = len_u;
        if !ok || len > s.len - at - 4 { return bad, false; }
        at += 4;
        let slice = s[at..(at + len)];
        at += len;
        if len <= 32 {
            let found = source::find_key(heap, slice);
            if found.is_string() {
                return found, source::charge(heap, len);
            }
        }
        let v = source::text(heap, slice);
        return v, heap.fault == source::Fault.None;
    }
    if tag == bin_tag::Utf16 {
        let count_u, ok = binary::read_u32le(s, at);
        let count: i64 = count_u;
        if !ok || count > (s.len - at - 4) / 2 { return bad, false; }
        at += 4;
        var units: u16[>..] = [];
        for i in count {
            units.push(binary::u16le(s, at + i * 2));
        }
        at += count * 2;
        let v = source::string(heap, units);
        return v, heap.fault == source::Fault.None;
    }
    if tag == bin_tag::Token {
        let id, ok = binary::read_u32le(s, at);
        if !ok || id == 0 { return bad, false; }
        at += 4;
        let token = source::allocate(heap, source::Node { kind: node_kind::JsSymbol, function: id, namespace_value: source::js_null() });
        if !token.is_object() { return bad, false; }
        heap.tokens.push(token.id());
        return source::symbol_at(token.id()), true;
    }
    if tag == bin_tag::Array {
        let count_u, ok = binary::read_u32le(s, at);
        let count: i64 = count_u;
        if !ok || count > heap.limits.values { return bad, false; }
        at += 4;
        let start = elements.len;
        for _ in count {
            let v, vok = read_bin_value(heap, s, at, elements, level + 1);
            if !vok || elements.len >= heap.limits.values { return bad, false; }
            elements.push(v);
        }
        remember_leaf(heap, elements[start..]);
        let v = source::new_array(heap, elements[start..]);
        elements.resize(start);
        return v, heap.fault == source::Fault.None;
    }
    return bad, false;
}

fn read_bin(heap: source::Heap&, s: const u8[:]) -> source::Value, bool {
    var elements: source::Value[>..] = [];
    var at:       i64                = 0;
    let v, ok = read_bin_value(heap, s, at, elements, 0);
    return v, ok && at == s.len;
}

fn encode_bin_string(heap: const source::Heap&, value: source::Value, out: u8[>..]&) -> bool {
    let s = source::header(heap, value.sid());
    if !s.wide {
        if out.len + 5 + s.len > max_bytes { return false; }
        out.push(bin_tag::Latin1);
        binary::write_u32le(out, s.len);
        out.append(source::narrow_run(heap, s));
    } else {
        if out.len + 5 + s.len * 2 > max_bytes { return false; }
        out.push(bin_tag::Utf16);
        binary::write_u32le(out, s.len);
        out.append(bytes_of(source::wide_run(heap, s)));
    }
    return true;
}

fn encode_bin_number(n: f64, out: u8[>..]&) {
    if n >= -2147483648.0 && n <= 2147483647.0 {
        let iv = n as i32;
        if iv == n && (iv != 0 || 1.0 / n > 0.0) {
            out.push(bin_tag::I32);
            binary::write_i32le(out, iv);
            return;
        }
    }
    out.push(bin_tag::F64);
    binary::write_f64le(out, n);
}

fn snap_edge(out: u8[>..]&, cursor: i64&, id: i64, code: u8) {
    if id == 0 {
        out.push(0x20 | code);
    } else if id == cursor + 1 {
        cursor = id;
        out.push(0x10 | code);
    } else {
        cursor = id;
        out.push(0x30 | code);
        binary::write_u32le(out, id as u32);
    }
}

fn leaf_reference_bin(heap: source::Heap&, row: const source::Node&, out: u8[>..]&, cursor: i64&, snapshot: bool) -> bool {
    let o = source::symbol_node(source::array_slot(heap, row, 1));
    if o < 0 || !source::array_slot(heap, row, 2).is_null() { return false; }
    let token .= source::node(heap, o);
    if token.function == 0 || !token.namespace_value.is_string() { return false; }
    let tag = source::array_slot(heap, row, 0);
    let a = source::array_slot(heap, row, 3); let b = source::array_slot(heap, row, 4);
    let string = token.length == form_tag::String;
    if string {
        if !b.is_undefined() || !source::key_is(heap, tag, "string") { return false; }
    } else if !a.is_null() || !source::key_is(heap, tag, if token.length == form_tag::Symbol { "symbol" } else { "keyword" }) { return false; }
    let payload = if string { a } else { b };
    if !payload.is_string() || !source::same_text(heap, payload, token.namespace_value) { return false; }
    if snapshot {
        snap_edge(out, cursor, token.function, snap_code::LeafRef);
    } else {
        out.push(bin_tag::LeafRef);
        binary::write_u32le(out, token.function);
    }
    return true;
}

fn snapshot_code_bin(h: source::Heap&, row: const source::Node&) -> u8 {
    let c = snapshot_code(h, row);
    if c == 0 { return snap_code::None; }
    if c == 'N' { return snap_code::Nil; }
    if c == 'F' { return snap_code::False; }
    if c == 'T' { return snap_code::True; }
    if c == 'D' { return snap_code::Number; }
    if c == 'U' { return snap_code::String; }
    if c == 'K' { return snap_code::Keyword; }
    if c == 'Y' { return snap_code::Symbol; }
    if c == 'L' { return snap_code::List; }
    if c == 'V' { return snap_code::Vector; }
    if c == 'M' { return snap_code::Map; }
    if c == 'S' { return snap_code::Set; }
    return snap_code::None;
}

fn encode_bin(heap: source::Heap&, v: source::Value, out: u8[>..]&, kind: Reply = Reply.Plain) -> bool {
    var cursor: i64 = 0;
    return encode_bin_value(heap, v, out, 0, kind, cursor) && out.len <= max_bytes;
}

recursive fn encode_bin_value(heap: source::Heap&, v: source::Value, out: u8[>..]&, level: i64, kind: Reply, cursor: i64&) -> bool {
    if out.len >= max_bytes || level > max_depth || heap.fault != source::Fault.None { return false; }
    match v.parts() {
        Undefined, Null => { out.push(bin_tag::Null); },
        Bool => { out.push(if v.flag() { bin_tag::True } else { bin_tag::False }); },
        String => { return encode_bin_string(heap, v, out); },
        Symbol => {
            let o = source::symbol_node(v);
            if o < 0 || source::node(heap, o).function == 0 { return false; }
            out.push(bin_tag::Token);
            binary::write_u32le(out, source::node(heap, o).function);
        },
        Number => { encode_bin_number(v.num(), out); },
        Object => {
            let row .= source::node(heap, v.id());
            if row.kind != node_kind::Array { return false; }
            if (kind == Reply.Form || kind == Reply.Snapshot) && row.length == 5 && !row.initialized() && row.count >= 5 && level < max_depth {
                if leaf_reference_bin(heap, row, out, cursor, kind == Reply.Snapshot) { return out.len <= max_bytes; }
                if kind == Reply.Snapshot {
                    let token = source::array_slot(heap, row, 1);
                    let o = source::symbol_node(token);
                    let id: i64 = if o < 0 { 0 } else { source::node(heap, o).function };
                    let code = if id > 0 || token.is_null() { snapshot_code_bin(heap, row) } else { snap_code::None };
                    if code != snap_code::None {
                        snap_edge(out, cursor, id, code);
                        let a = source::array_slot(heap, row, 3);
                        if code == snap_code::Nil || code == snap_code::False || code == snap_code::True {
                            return out.len <= max_bytes;
                        }
                        if code == snap_code::Number {
                            encode_bin_number(a.num(), out);
                            return out.len <= max_bytes;
                        }
                        if code == snap_code::String {
                            return encode_bin_string(heap, a, out) && out.len <= max_bytes;
                        }
                        if code == snap_code::Keyword || code == snap_code::Symbol {
                            if a.is_null() { out.push(bin_tag::Null); }
                            else if !encode_bin_string(heap, a, out) { return false; }
                            return encode_bin_string(heap, source::array_slot(heap, row, 4), out) && out.len <= max_bytes;
                        }
                        // Collection (List, Vector, Map, Set): a is an Array of children.
                        let arr .= source::node(heap, a.id());
                        binary::write_u32le(out, arr.length);
                        for i in arr.length {
                            let element, found = source::own_element(heap, a, i);
                            if !found || !encode_bin_value(heap, element, out, level + 1, Reply.Snapshot, cursor) { return false; }
                        }
                        return out.len <= max_bytes;
                    }
                }
            }
            out.push(bin_tag::Array);
            binary::write_u32le(out, row.length);
            for i in row.length {
                let element, found = source::own_element(heap, v, i);
                let child = if element.is_object() { child_kind(heap, kind, row, i) } else { Reply.Plain };
                if !found || !encode_bin_value(heap, element, out, level + 1, child, cursor) { return false; }
            }
        },
        _ => { return false; },
    }
    return out.len <= max_bytes;
}
