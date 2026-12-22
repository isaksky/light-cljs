import std;
import .source_vm;
import .number_text;
import .js_lexer;
import .regexp_object;

namespace session_wire;

// The existing light-cljs service ABI uses arrays of data, ASCII-escaped
// UTF-16 and four tagged numbers. Never evaluate requests as JavaScript,
// enumerate arbitrary objects or invoke a getter while crossing the pipe.
let max_bytes: i64 = 67108864;
let max_depth: i64 = 1024;
fn word(s: const u8[:], at: i64&, w: const u8[:]) -> bool {
    if at + w.len > s.len || s[at..(at + w.len)] != w { return false; }
    at += w.len; return true;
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
recursive fn encode(heap: source::Heap&, v: source::Value, out: u8[>..]&, level: i64 = 0) -> bool {
    if out.len >= max_bytes || level > max_depth || heap.fault != source::Fault.None { return false; }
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
            let row = source::node(heap, v.id());
            if row.kind != node_kind::Array { return false; }
            out.push('[');
            for i in row.length {
                if i > 0 { out.push(','); }
                let element, found = source::own_element(heap, v, i);
                if !found || !encode(heap, element, out, level + 1) { return false; }
            }
            out.push(']');
        },
        _ => { return false; },
    }
    return out.len <= max_bytes;
}
