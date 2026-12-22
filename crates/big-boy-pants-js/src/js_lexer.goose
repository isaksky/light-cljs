import std;
import .js_identifiers;

namespace js;

// Positions in the lexer, the tree and the image are byte offsets into
// the same unmodified source. String values, including lone surrogates,
// are decoded separately. A Token is also a complete lookahead cursor.
enum Lexeme { End, Invalid, Identifier, Number, BigInt, String, Punctuation, RegExp, Template }
struct Token { kind: Lexeme = Lexeme.End, start: i64 = 0, end: i64 = 0, newline: bool = false, escaped: bool = false, external: bool = false }

inline fn byte_at(s: const u8[:], i: i64) -> u8 { return if i < s.len { s[i] } else { 0 }; }
inline fn digit(c: i64) -> i64 {
    if '0' <= c && c <= '9' { return c - '0'; }
    if 'a' <= c && c <= 'f' { return c - 'a' + 10; }
    if 'A' <= c && c <= 'F' { return c - 'A' + 10; }
    return 16;
}
// program::source_text checks the encoding before lexing starts.
fn code_point(s: const u8[:], pos: i64&) -> i64 {
    let b: i64 = s[pos]; pos += 1;
    if b < 128 { return b; }
    let count: i64 = if b < 224 { 1 } else if b < 240 { 2 } else { 3 };
    var code = b & (63 >> count);
    for i in count {
        if pos >= s.len { return -1; }
        code = (code << 6) | (s[pos] & 63); pos += 1;
    }
    return code;
}
fn append_point(units: u16[>..]&, cp: i64) {
    if cp <= 0xffff { units.push(cp as u16); }
    else { units.push((0xd800 + ((cp - 0x10000) >> 10)) as u16); units.push((0xdc00 + (cp & 1023)) as u16); }
}
fn append_wtf8(out: u8[>..]&, cp: i64) {
    if cp < 128 { out.push(cp as u8); return; }
    if cp < 0x800 { out.push((0xc0 | (cp >> 6)) as u8); }
    else {
        if cp < 0x10000 { out.push((0xe0 | (cp >> 12)) as u8); }
        else { out.push((0xf0 | (cp >> 18)) as u8); out.push((0x80 | ((cp >> 12) & 63)) as u8); }
        out.push((0x80 | ((cp >> 6) & 63)) as u8);
    }
    out.push((0x80 | (cp & 63)) as u8);
}
fn encode_source(out: u8[>..]&, units: const u16[:]) {
    var i: i64 = 0;
    while i < units.len {
        var cp: i64 = units[i]; i += 1;
        if cp >= 0xd800 && cp < 0xdc00 && i < units.len && units[i] >= 0xdc00 && units[i] < 0xe000 {
            cp = 0x10000 + ((cp - 0xd800) << 10) + (units[i] - 0xdc00); i += 1;
        }
        append_wtf8(out, cp);
    }
}
fn in_ranges(ranges: const u32[:], c: i64) -> bool {
    var lo: i64 = 0; var hi = ranges.len / 2;
    while lo < hi {
        let mid = (lo + hi) / 2;
        if c < ranges[2 * mid] { hi = mid; } else if c > ranges[2 * mid + 1] { lo = mid + 1; } else { return true; }
    }
    return false;
}
fn identifier_char(c: i64, first: bool) -> bool {
    if c < 128 { return (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || c == '$' || c == '_' || (!first && digit(c) < 10); }
    if first { return in_ranges(ID_START, c); }
    return c == 0x200c || c == 0x200d || in_ranges(ID_CONTINUE, c);
}
fn newline(c: i64) -> bool { return c == '\n' || c == '\r' || c == 0x2028 || c == 0x2029; }
fn whitespace(c: i64) -> bool {
    return c == 32 || (c >= 9 && c <= 13) || c == 0xa0 || c == 0x1680 || c == 0xfeff ||
        (c >= 0x2000 && c <= 0x200a) || c == 0x2028 || c == 0x2029 || c == 0x202f || c == 0x205f || c == 0x3000;
}
fn hex_value(s: const u8[:], pos: i64&, count: i64) -> i64 {
    let braced = count == 4 && byte_at(s, pos) == '{';
    if braced { pos += 1; }
    let start = pos; var n: i64 = 0;
    while (braced || pos - start < count) && pos < s.len {
        let d = digit(s[pos]); if d >= 16 { break; }
        n = n * 16 + d; pos += 1;
        if n > 0x10ffff { return -1; }
    }
    if braced {
        if pos == start || byte_at(s, pos) != '}' { return -1; }
        pos += 1;
    } else if pos - start != count { return -1; }
    return n;
}
// Decode an unquoted StringLiteral, template part or identifier. Raw
// template text normalizes CR and CRLF, but retains its escape sequences.
fn decode(out: u16[>..]&, s: const u8[:], escapes: bool = true, strict: bool = true) -> bool {
    var i: i64 = 0;
    while i < s.len {
        var c = code_point(s, i);
        if c == '\r' { if byte_at(s, i) == '\n' { i += 1; } c = '\n'; }
        if escapes && c == '\\' {
            if i >= s.len { return false; }
            c = code_point(s, i);
            if newline(c) { if c == '\r' && byte_at(s, i) == '\n' { i += 1; } continue; }
            if c == 'u' || c == 'x' {
                c = hex_value(s, i, if c == 'u' { 4 } else { 2 });
                if c < 0 { return false; }
            } else if c == '0' && digit(byte_at(s, i)) >= 10 { c = 0; }
            else if digit(c) < 10 {
                if strict { return false; }
                if digit(c) < 8 {
                    c -= '0'; let more: i64 = if c < 4 { 2 } else { 1 };
                    for j in more { let d = digit(byte_at(s, i)); if d >= 8 { break; } c = c * 8 + d; i += 1; }
                }
            } else {
                c = match c { 'n' => 10, 'r' => 13, 't' => 9, 'b' => 8, 'v' => 11, 'f' => 12, _ => c };
            }
        }
        append_point(out, c);
    }
    return true;
}

fn lex_digits(s: const u8[:], i: i64&, radix: i64, separator: bool = true) -> bool {
    let start = i;
    while i < s.len && digit(s[i]) < radix {
        i += 1;
        if byte_at(s, i) == '_' {
            if !separator || digit(byte_at(s, i + 1)) >= radix { return false; }
            i += 1;
        }
    }
    return i > start;
}
fn numeric_token(s: const u8[:], t: Token&) -> bool {
    var i = t.start; let first = s[i]; let second = byte_at(s, i + 1);
    var integral = true; var leading_zero = false;
    let radix: i64 = if first != '0' { 10 } else { match second { 'x', 'X' => 16, 'b', 'B' => 2, 'o', 'O' => 8, _ => 10 } };
    if radix != 10 {
        i += 2; if !lex_digits(s, i, radix) { return false; }
    } else {
        leading_zero = first == '0' && digit(second) < 10;
        if first == '0' && second == '_' { return false; }
        if first != '.' && !lex_digits(s, i, 10, !leading_zero) { return false; }
        if byte_at(s, i) == '.' {
            i += 1; integral = false;
            if digit(byte_at(s, i)) < 10 && !lex_digits(s, i, 10) { return false; }
        }
        if byte_at(s, i) == 'E' || byte_at(s, i) == 'e' {
            i += 1; integral = false;
            if byte_at(s, i) == '+' || byte_at(s, i) == '-' { i += 1; }
            if !lex_digits(s, i, 10) { return false; }
        }
    }
    if byte_at(s, i) == 'n' {
        if !integral || leading_zero { return false; }
        t.kind = Lexeme.BigInt; i += 1;
    } else { t.kind = Lexeme.Number; }
    if i < s.len {
        var j = i; let c = code_point(s, j);
        if identifier_char(c, true) || c == '\\' || digit(c) < 10 { return false; }
    }
    t.end = i; return true;
}
fn punct_len(s: const u8[:], i: i64) -> i64 {
    let a = s[i]; let b = byte_at(s, i + 1); let c = byte_at(s, i + 2);
    if a == '>' && b == '>' && c == '>' { return if byte_at(s, i + 3) == '=' { 4 } else { 3 }; }
    if a == '.' && b == '.' && c == '.' { return 3; }
    if a == '?' && b == '.' && digit(c) >= 10 { return 2; }
    if a == '=' && b == '>' { return 2; }
    if (a == '+' || a == '-') && a == b { return 2; }
    if a == b && (a == '&' || a == '|' || a == '?' || a == '*' || a == '<' || a == '>') { return if c == '=' { 3 } else { 2 }; }
    if b == '=' {
        if a == '=' || a == '!' { return if c == '=' { 3 } else { 2 }; }
        if a == '+' || a == '-' || a == '*' || a == '/' || a == '%' || a == '<' || a == '>' || a == '&' || a == '|' || a == '^' { return 2; }
    }
    return 1;
}
fn scan(s: const u8[:], from: i64) -> Token {
    var i = from; var line = false;
    while i < s.len {
        let at = i; let c = code_point(s, i);
        if whitespace(c) { line = line || newline(c); continue; }
        let b = byte_at(s, i);
        if (c == '/' && b == '/') || (at == 0 && c == '#' && b == '!') {
            i += 1; while i < s.len { if newline(code_point(s, i)) { line = true; break; } }
            continue;
        }
        if c == '/' && b == '*' {
            i += 1; var closed = false;
            while i < s.len {
                let ch = code_point(s, i);
                if ch == '*' && byte_at(s, i) == '/' { i += 1; closed = true; break; }
                line = line || newline(ch);
            }
            if !closed { return Token { kind: Lexeme.Invalid, start: at, end: i }; }
            continue;
        }
        var t = Token { kind: Lexeme.Invalid, start: at, end: i, newline: line };
        if (digit(c) < 10) || (c == '.' && digit(b) < 10) {
            if !numeric_token(s, t) { t.kind = Lexeme.Invalid; }
            return t;
        }
        if c == '"' || c == '\'' {
            while i < s.len {
                let ch = s[i]; i += 1;
                if ch == c { t.kind = Lexeme.String; t.end = i; return t; }
                if ch == '\r' || ch == '\n' { break; }
                if ch == '\\' && i < s.len {
                    t.escaped = true;
                    if s[i] == '\r' && byte_at(s, i + 1) == '\n' { i += 1; }
                    i += 1;
                }
            }
            return t;
        }
        if identifier_char(c, true) || c == '\\' {
            i = at;
            while i < s.len {
                let pos = i; let ch = code_point(s, i);
                if ch == '\\' {
                    if byte_at(s, i) != 'u' { return t; }
                    i += 1; let value = hex_value(s, i, 4);
                    if value < 0 || !identifier_char(value, pos == at) { return t; }
                    t.escaped = true;
                } else if !identifier_char(ch, pos == at) { i = pos; break; }
            }
            t.kind = Lexeme.Identifier; t.end = i; return t;
        }
        if c > 127 || c == 0 { return t; }
        t.kind = Lexeme.Punctuation; t.end = at + punct_len(s, at); return t;
    }
    return Token { start: s.len, end: s.len, newline: line };
}

// At expression start the lexical goal changes from division to a
// regular expression. Character classes and escaped slashes shield '/'.
fn scan_regexp(s: const u8[:], start: i64) -> Token {
    var i = start + 1; var in_class = false;
    while i < s.len {
        let c = code_point(s, i);
        if newline(c) { break; }
        if c == '\\' { if i == s.len || newline(code_point(s, i)) { break; } continue; }
        if c == '[' { in_class = true; } else if c == ']' { in_class = false; }
        else if c == '/' && !in_class {
            while i < s.len { var j = i; if !identifier_char(code_point(s, j), false) { break; } i = j; }
            return Token { kind: Lexeme.RegExp, start: start, end: i };
        }
    }
    return Token { kind: Lexeme.Invalid, start: start, end: i };
}
fn scan_template(s: const u8[:], start: i64) -> Token {
    var i = start + 1;
    while i < s.len {
        let c = s[i]; i += 1;
        if c == 96 || (c == '$' && byte_at(s, i) == '{') {
            if c == '$' { i += 1; }
            return Token { kind: Lexeme.Template, start: start, end: i };
        }
        if c == '\\' && i < s.len { i += 1; }
    }
    return Token { kind: Lexeme.Invalid, start: start, end: i };
}
