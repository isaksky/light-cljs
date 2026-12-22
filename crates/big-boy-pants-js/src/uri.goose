import std;
import .source_vm;
import .realm;

namespace source;

// URI functions operate on UTF-16 string values. Unlike escaped source
// text, a URI with an unpaired surrogate or non-shortest UTF-8 is invalid.
// Annex B escape/unescape instead preserve each 16-bit code unit.
inline fn uri_alpha_num(c: i64) -> bool {
    return c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z' || c >= '0' && c <= '9';
}
inline fn uri_reserved(c: i64) -> bool {
    return match c { ';', '/', '?', ':', '@', '&', '=', '+', '$', ',', '#' => true, _ => false };
}
fn uri_plain(c: i64, component: bool, legacy: bool) -> bool {
    if uri_alpha_num(c) || c == '-' || c == '_' || c == '.' || c == '*' { return true; }
    if legacy { return c == '@' || c == '+' || c == '/'; }
    return c == '!' || c == '~' || c == 39 || c == '(' || c == ')' || !component && uri_reserved(c);
}
fn uri_hex(c: i64) -> i64 {
    if c >= '0' && c <= '9' { return c - '0'; }
    if c >= 'A' && c <= 'F' { return c - 'A' + 10; }
    if c >= 'a' && c <= 'f' { return c - 'a' + 10; }
    return -1;
}
fn uri_number(h: const Heap&, v: Value, i: i64, n: i64) -> i64 {
    if i + n > str_len(h, v) { return -1; }
    var result: i64 = 0;
    for j in n {
        let digit = uri_hex(unit(h, v, i + j)); if digit < 0 { return -1; }
        result = result * 16 + digit;
    }
    return result;
}
fn uri_pct(out: u16[>..]&, c: i64, n: i64 = 2) {
    out.push('%'); if n == 4 { out.push('u'); }
    for j in n {
        let d = (c >> (4 * (n - 1 - j))) & 15;
        out.push((if d < 10 { '0' + d } else { 'A' + d - 10 }) as u16);
    }
}
fn encode_uri(h: Heap&, v: Value, legacy: bool, component: bool, out: u16[>..]&) -> bool {
    var i: i64 = 0;
    while i < str_len(h, v) {
        if !units_fit(h, out.len + 1) { memory(h); return false; }
        var c: i64 = unit(h, v, i); i += 1;
        if uri_plain(c, component, legacy) { out.push(c as u16); continue; }
        if legacy { uri_pct(out, c, if c > 255 { 4 } else { 2 }); continue; }
        if c >= 0xd800 && c <= 0xdfff {
            if c > 0xdbff || i >= str_len(h, v) { return false; }
            let lo = unit(h, v, i); i += 1;
            if lo < 0xdc00 || lo > 0xdfff { return false; }
            c = 0x10000 + ((c - 0xd800) << 10) + (lo - 0xdc00);
        }
        if c < 128 { uri_pct(out, c); continue; }
        let n:    i64 = if c < 2048 { 1 } else if c < 65536 { 2 } else { 3 };
        let lead: i64 = if n == 1 { 0xc0 } else if n == 2 { 0xe0 } else { 0xf0 };
        uri_pct(out, lead | (c >> (6 * n)));
        for k in n { uri_pct(out, 0x80 | ((c >> (6 * (n - 1 - k))) & 63)); }
    }
    return true;
}
fn decode_uri(h: Heap&, v: Value, legacy: bool, component: bool, out: u16[>..]&) -> bool {
    var i: i64 = 0; let len = str_len(h, v);
    while i < len {
        let c = unit(h, v, i); i += 1;
        if c != '%' { out.push(c); continue; }
        if legacy && i < len && unit(h, v, i) == 'u' {
            let code = uri_number(h, v, i + 1, 4);
            if code >= 0 { out.push(code as u16); i += 5; continue; }
        }
        let b = uri_number(h, v, i, 2);
        if legacy {
            if b < 0 { out.push(c); } else { out.push(b as u16); i += 2; }
            continue;
        }
        if b < 0 { return false; }
        if b < 128 {
            if !component && uri_reserved(b) { out.push('%'); out.push(unit(h, v, i)); out.push(unit(h, v, i + 1)); }
            else { out.push(b as u16); }
            i += 2; continue;
        }
        if b < 0xc2 || b > 0xf4 { return false; }
        let n: i64 = if b < 0xe0 { 1 } else if b < 0xf0 { 2 } else { 3 };
        var cp = b & (63 >> n); i += 2;
        for j in n {
            if i >= len || unit(h, v, i) != '%' { return false; }
            let tail = uri_number(h, v, i + 1, 2);
            if tail < 128 || tail > 191 { return false; }
            cp = (cp << 6) | (tail & 63); i += 3;
        }
        if n == 2 && cp < 0x800 || n == 3 && cp < 0x10000 || cp >= 0xd800 && cp <= 0xdfff || cp > 0x10ffff { return false; }
        if cp < 65536 { out.push(cp as u16); }
        else { let code = cp - 65536; out.push((0xd800 + (code >> 10)) as u16); out.push((0xdc00 + (code & 1023)) as u16); }
    }
    return true;
}
fn uri_builtin(job: Job&, b: Builtin, args: const Value[:]) -> Value {
    let v = primitive_string(job, b, arg(args, 0)); let h .= job.heap;
    if h.fault != Fault.None || !charge(h, str_len(h, v)) { return Value.Undefined; }
    let legacy = b == Builtin.Escape || b == Builtin.Unescape;
    let component = b == Builtin.EncodeURIComponent || b == Builtin.DecodeURIComponent;
    let encode = b == Builtin.EncodeURI || b == Builtin.EncodeURIComponent || b == Builtin.Escape;
    var out: u16[>..] = [];
    let ok = if encode { encode_uri(h, v, legacy, component, out) } else { decode_uri(h, v, legacy, component, out) };
    if !ok {
        if h.fault == Fault.None { h.fault = Fault.URIError; }
        return Value.Undefined;
    }
    if !charge(h, out.len) { return Value.Undefined; }
    return string(h, out);
}

// RegExp.escape cannot leave an initial ASCII letter or digit adjacent to
// a preceding escape, or use identity escapes for punctuators in u mode.
fn regexp_escape(job: Job&, value: Value) -> Value {
    if !value.is_string() { return type_error(job, "RegExp.escape requires a string"); }
    let h .= job.heap;
    let len = str_len(h, value); if !charge(h, len) { return Value.Undefined; }
    var out: u16[>..] = []; var i: i64 = 0;
    while i < len {
        if !units_fit(h, out.len + 1) { memory(h); return Value.Undefined; }
        let c = unit(h, value, i); i += 1;
        if c >= 0xd800 && c <= 0xdbff && i < len && unit(h, value, i) >= 0xdc00 && unit(h, value, i) <= 0xdfff {
            out.push(c); out.push(unit(h, value, i)); i += 1; continue;
        }
        let syntax = match c { '^', '$', '\\', '.', '*', '+', '?', '(', ')', '[', ']', '{', '}', '|', '/' => true, _ => false };
        if syntax { out.push('\\'); out.push(c); continue; }
        let esc: u16 = match c { 9 => 't', 10 => 'n', 11 => 'v', 12 => 'f', 13 => 'r', _ => 0 };
        if esc != 0 { out.push('\\'); out.push(esc); continue; }
        let punct = match c { ',', '-', '=', '<', '>', '#', '&', '!', '%', ':', ';', '@', '~', 39, 34, 96 => true, _ => false };
        if i == 1 && uri_alpha_num(c) || punct || str_white_space(c) || c >= 0xd800 && c <= 0xdfff {
            out.push('\\'); out.push(if c <= 255 { 'x' } else { 'u' });
            let digits: i64 = if c <= 255 { 2 } else { 4 };
            for j in digits { out.push(hex_digit((c >> (4 * (digits - j - 1))) & 15)); }
        } else { out.push(c); }
    }
    if !charge(h, out.len) { return Value.Undefined; }
    return string(h, out);
}
