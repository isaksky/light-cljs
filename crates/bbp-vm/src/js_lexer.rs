// Emitted from crates/big-boy-pants-js/src/js_lexer.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum Lexeme {
    End,
    Invalid,
    Identifier,
    Number,
    BigInt,
    String,
    Punctuation,
    RegExp,
    Template,
}
unsafe impl bbp_rt::Pod for Lexeme {}
impl bbp_rt::GooseDisplay for Lexeme {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            Lexeme::End => b"Lexeme.End",
            Lexeme::Invalid => b"Lexeme.Invalid",
            Lexeme::Identifier => b"Lexeme.Identifier",
            Lexeme::Number => b"Lexeme.Number",
            Lexeme::BigInt => b"Lexeme.BigInt",
            Lexeme::String => b"Lexeme.String",
            Lexeme::Punctuation => b"Lexeme.Punctuation",
            Lexeme::RegExp => b"Lexeme.RegExp",
            Lexeme::Template => b"Lexeme.Template",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Token {
    pub kind: Lexeme,
    pub start: i64,
    pub end: i64,
    pub newline: bool,
    pub escaped: bool,
    pub external: bool,
}
unsafe impl bbp_rt::Pod for Token {}
impl Default for Token {
    fn default() -> Self {
        Self {
            kind: Lexeme::End,
            start: 0i64,
            end: 0i64,
            newline: false,
            escaped: false,
            external: false,
        }
    }
}

pub fn encode_source(out: &mut bbp_rt::ArenaVec<u8>, units: &[u16]) {
    let mut i: i64 = 0i64;
    while (i < ((units).len() as i64)) {
        let mut cp: i64 = ((bbp_rt::idx_nobc(&(units)[..], (i) as usize)) as i64);
        i = (i).wrapping_add(1i64);
        if (((((cp >= 55296i64) && (cp < 56320i64)) && (i < ((units).len() as i64))) && (bbp_rt::idx_nobc(&(units)[..], (i) as usize) >= 56320u16)) && (bbp_rt::idx_nobc(&(units)[..], (i) as usize) < 57344u16)) {
            cp = ((65536i64).wrapping_add(((cp).wrapping_sub(55296i64)).wrapping_shl((10i64) as u32))).wrapping_add((((bbp_rt::idx_nobc(&(units)[..], (i) as usize)).wrapping_sub(56320u16)) as i64));
            i = (i).wrapping_add(1i64);
        }
        append_wtf8(out, cp);
    }
}

pub fn append_wtf8(out: &mut bbp_rt::ArenaVec<u8>, cp: i64) {
    if (cp < 128i64) {
        { let _pv0 = ((cp) as u8); (out).push(_pv0) };
        return;
    }
    if (cp < 2048i64) {
        { let _pv1 = (((192i64 | (cp).wrapping_shr((6i64) as u32))) as u8); (out).push(_pv1) };
    } else {
        if (cp < 65536i64) {
            { let _pv2 = (((224i64 | (cp).wrapping_shr((12i64) as u32))) as u8); (out).push(_pv2) };
        } else {
            { let _pv3 = (((240i64 | (cp).wrapping_shr((18i64) as u32))) as u8); (out).push(_pv3) };
            { let _pv4 = (((128i64 | ((cp).wrapping_shr((12i64) as u32) & 63i64))) as u8); (out).push(_pv4) };
        }
        { let _pv5 = (((128i64 | ((cp).wrapping_shr((6i64) as u32) & 63i64))) as u8); (out).push(_pv5) };
    }
    { let _pv6 = (((128i64 | (cp & 63i64))) as u8); (out).push(_pv6) };
}

pub fn scan(s: &[u8], from: i64) -> Token {
    let mut i: i64 = from;
    let mut line: bool = false;
    while (i < ((s).len() as i64)) {
        let mut at: i64 = i;
        let mut c: i64 = code_point(s, &mut i);
        if whitespace(c) {
            line = (line || newline(c));
            continue;
        }
        let mut b: u8 = byte_at(s, i);
        if (((c == 47i64) && (b == 47u8)) || (((at == 0i64) && (c == 35i64)) && (b == 33u8))) {
            i = (i).wrapping_add(1i64);
            while (i < ((s).len() as i64)) {
                if newline(code_point(s, &mut i)) {
                    line = true;
                    break;
                }
            }
            continue;
        }
        if ((c == 47i64) && (b == 42u8)) {
            i = (i).wrapping_add(1i64);
            let mut closed: bool = false;
            while (i < ((s).len() as i64)) {
                let mut ch: i64 = code_point(s, &mut i);
                if ((ch == 42i64) && (byte_at(s, i) == 47u8)) {
                    i = (i).wrapping_add(1i64);
                    closed = true;
                    break;
                }
                line = (line || newline(ch));
            }
            if !(closed) {
                return Token { kind: Lexeme::Invalid, start: at, end: i, newline: false, escaped: false, external: false, };
            }
            continue;
        }
        let mut t: Token = Token { kind: Lexeme::Invalid, start: at, end: i, newline: line, escaped: false, external: false, };
        if ((digit(c) < 10i64) || ((c == 46i64) && (digit(((b) as i64)) < 10i64))) {
            if !(numeric_token(s, &mut t)) {
                t.kind = Lexeme::Invalid;
            }
            return t;
        }
        if ((c == 34i64) || (c == 39i64)) {
            while (i < ((s).len() as i64)) {
                let mut ch: u8 = s[(i) as usize];
                i = (i).wrapping_add(1i64);
                if (((ch) as i64) == c) {
                    t.kind = Lexeme::String;
                    t.end = i;
                    return t;
                }
                if ((ch == 13u8) || (ch == 10u8)) {
                    break;
                }
                if ((ch == 92u8) && (i < ((s).len() as i64))) {
                    t.escaped = true;
                    if ((bbp_rt::idx_nobc(&(s)[..], (i) as usize) == 13u8) && ({ let _a0 = (i).wrapping_add(1i64); byte_at(s, _a0) } == 10u8)) {
                        i = (i).wrapping_add(1i64);
                    }
                    i = (i).wrapping_add(1i64);
                }
            }
            return t;
        }
        if (identifier_char(c, true) || (c == 92i64)) {
            i = at;
            while (i < ((s).len() as i64)) {
                let mut pos: i64 = i;
                let mut ch: i64 = code_point(s, &mut i);
                if (ch == 92i64) {
                    if (byte_at(s, i) != 117u8) {
                        return t;
                    }
                    i = (i).wrapping_add(1i64);
                    let mut value: i64 = hex_value(s, &mut i, 4i64);
                    if ((value < 0i64) || !(identifier_char(value, (pos == at)))) {
                        return t;
                    }
                    t.escaped = true;
                } else if !(identifier_char(ch, (pos == at))) {
                    i = pos;
                    break;
                }
            }
            t.kind = Lexeme::Identifier;
            t.end = i;
            return t;
        }
        if ((c > 127i64) || (c == 0i64)) {
            return t;
        }
        t.kind = Lexeme::Punctuation;
        t.end = (at).wrapping_add(punct_len(s, at));
        return t;
    }
    return Token { kind: Lexeme::End, start: ((s).len() as i64), end: ((s).len() as i64), newline: line, escaped: false, external: false, };
}

pub fn code_point(s: &[u8], pos: &mut i64) -> i64 {
    let mut b: i64 = ((s[((*pos)) as usize]) as i64);
    *pos = (*pos).wrapping_add(1i64);
    if (b < 128i64) {
        return b;
    }
    let mut count: i64 = if (b < 224i64) {
        1i64
    } else if (b < 240i64) {
        2i64
    } else { 3i64 };
    let mut code: i64 = (b & (63i64).wrapping_shr((count) as u32));
    for i in 0i64..(count) {
        if ((*pos) >= ((s).len() as i64)) {
            return -1i64;
        }
        code = ((code).wrapping_shl((6i64) as u32) | (((s[((*pos)) as usize] & 63u8)) as i64));
        *pos = (*pos).wrapping_add(1i64);
    }
    return code;
}

pub const fn whitespace(c: i64) -> bool {
    return (((((((((((c == 32i64) || ((c >= 9i64) && (c <= 13i64))) || (c == 160i64)) || (c == 5760i64)) || (c == 65279i64)) || ((c >= 8192i64) && (c <= 8202i64))) || (c == 8232i64)) || (c == 8233i64)) || (c == 8239i64)) || (c == 8287i64)) || (c == 12288i64));
}

pub const fn newline(c: i64) -> bool {
    return ((((c == 10i64) || (c == 13i64)) || (c == 8232i64)) || (c == 8233i64));
}

#[inline(always)]
pub fn byte_at(s: &[u8], i: i64) -> u8 {
    return if (i < ((s).len() as i64)) {
        s[(i) as usize]
    } else { 0u8 };
}

#[inline(always)]
pub fn digit(c: i64) -> i64 {
    if ((48i64 <= c) && (c <= 57i64)) {
        return (c).wrapping_sub(48i64);
    }
    if ((97i64 <= c) && (c <= 102i64)) {
        return ((c).wrapping_sub(97i64)).wrapping_add(10i64);
    }
    if ((65i64 <= c) && (c <= 70i64)) {
        return ((c).wrapping_sub(65i64)).wrapping_add(10i64);
    }
    return 16i64;
}

pub fn numeric_token(s: &[u8], t: &mut Token) -> bool {
    let mut i: i64 = t.start;
    let mut first: u8 = s[(i) as usize];
    let mut second: u8 = { let _a0 = (i).wrapping_add(1i64); byte_at(s, _a0) };
    let mut integral: bool = true;
    let mut leading_zero: bool = false;
    let mut radix: i64 = if (first != 48u8) {
        10i64
    } else { match second {
            120u8 | 88u8 => 16i64,
            98u8 | 66u8 => 2i64,
            111u8 | 79u8 => 8i64,
            _ => 10i64,
        } };
    if (radix != 10i64) {
        i = (i).wrapping_add(2i64);
        if !(lex_digits(s, &mut i, radix, true)) {
            return false;
        }
    } else {
        leading_zero = ((first == 48u8) && (digit(((second) as i64)) < 10i64));
        if ((first == 48u8) && (second == 95u8)) {
            return false;
        }
        if ((first != 46u8) && !({ let _a1 = !(leading_zero); lex_digits(s, &mut i, 10i64, _a1) })) {
            return false;
        }
        if (byte_at(s, i) == 46u8) {
            i = (i).wrapping_add(1i64);
            integral = false;
            if ((digit(((byte_at(s, i)) as i64)) < 10i64) && !(lex_digits(s, &mut i, 10i64, true))) {
                return false;
            }
        }
        if ((byte_at(s, i) == 69u8) || (byte_at(s, i) == 101u8)) {
            i = (i).wrapping_add(1i64);
            integral = false;
            if ((byte_at(s, i) == 43u8) || (byte_at(s, i) == 45u8)) {
                i = (i).wrapping_add(1i64);
            }
            if !(lex_digits(s, &mut i, 10i64, true)) {
                return false;
            }
        }
    }
    if (byte_at(s, i) == 110u8) {
        if (!(integral) || leading_zero) {
            return false;
        }
        t.kind = Lexeme::BigInt;
        i = (i).wrapping_add(1i64);
    } else {
        t.kind = Lexeme::Number;
    }
    if (i < ((s).len() as i64)) {
        let mut j: i64 = i;
        let mut c: i64 = code_point(s, &mut j);
        if ((identifier_char(c, true) || (c == 92i64)) || (digit(c) < 10i64)) {
            return false;
        }
    }
    t.end = i;
    return true;
}

pub fn lex_digits(s: &[u8], i: &mut i64, radix: i64, separator: bool) -> bool {
    let mut start: i64 = (*i);
    while (((*i) < ((s).len() as i64)) && (digit(((s[((*i)) as usize]) as i64)) < radix)) {
        *i = (*i).wrapping_add(1i64);
        if (byte_at(s, (*i)) == 95u8) {
            if (!(separator) || (digit((({ let _a0 = ((*i)).wrapping_add(1i64); byte_at(s, _a0) }) as i64)) >= radix)) {
                return false;
            }
            *i = (*i).wrapping_add(1i64);
        }
    }
    return ((*i) > start);
}

pub fn identifier_char(c: i64, first: bool) -> bool {
    if (c < 128i64) {
        return ((((((c >= 97i64) && (c <= 122i64)) || ((c >= 65i64) && (c <= 90i64))) || (c == 36i64)) || (c == 95i64)) || (!(first) && (digit(c) < 10i64)));
    }
    if first {
        return in_ranges(&(crate::js_identifiers::js__ID_START)[..], c);
    }
    return (((c == 8204i64) || (c == 8205i64)) || in_ranges(&(crate::js_identifiers::js__ID_CONTINUE)[..], c));
}

pub fn in_ranges(ranges: &[u32], c: i64) -> bool {
    let mut lo: i64 = 0i64;
    let mut hi: i64 = (((ranges).len() as i64) / 2i64);
    while (lo < hi) {
        let mut mid: i64 = ((lo).wrapping_add(hi) / 2i64);
        if (c < ((ranges[((2i64).wrapping_mul(mid)) as usize]) as i64)) {
            hi = mid;
        } else if (c > ((ranges[(((2i64).wrapping_mul(mid)).wrapping_add(1i64)) as usize]) as i64)) {
            lo = (mid).wrapping_add(1i64);
        } else {
            return true;
        }
    }
    return false;
}

pub fn hex_value(s: &[u8], pos: &mut i64, count: i64) -> i64 {
    let mut braced: bool = ((count == 4i64) && (byte_at(s, (*pos)) == 123u8));
    if braced {
        *pos = (*pos).wrapping_add(1i64);
    }
    let mut start: i64 = (*pos);
    let mut n: i64 = 0i64;
    while ((braced || (((*pos)).wrapping_sub(start) < count)) && ((*pos) < ((s).len() as i64))) {
        let mut d: i64 = digit(((s[((*pos)) as usize]) as i64));
        if (d >= 16i64) {
            break;
        }
        n = ((n).wrapping_mul(16i64)).wrapping_add(d);
        *pos = (*pos).wrapping_add(1i64);
        if (n > 1114111i64) {
            return -1i64;
        }
    }
    if braced {
        if (((*pos) == start) || (byte_at(s, (*pos)) != 125u8)) {
            return -1i64;
        }
        *pos = (*pos).wrapping_add(1i64);
    } else if (((*pos)).wrapping_sub(start) != count) {
        return -1i64;
    }
    return n;
}

pub fn punct_len(s: &[u8], i: i64) -> i64 {
    let mut a: u8 = s[(i) as usize];
    let mut b: u8 = { let _a0 = (i).wrapping_add(1i64); byte_at(s, _a0) };
    let mut c: u8 = { let _a1 = (i).wrapping_add(2i64); byte_at(s, _a1) };
    if (((a == 62u8) && (b == 62u8)) && (c == 62u8)) {
        return if ({ let _a2 = (i).wrapping_add(3i64); byte_at(s, _a2) } == 61u8) {
            4i64
        } else { 3i64 };
    }
    if (((a == 46u8) && (b == 46u8)) && (c == 46u8)) {
        return 3i64;
    }
    if (((a == 63u8) && (b == 46u8)) && (digit(((c) as i64)) >= 10i64)) {
        return 2i64;
    }
    if ((a == 61u8) && (b == 62u8)) {
        return 2i64;
    }
    if (((a == 43u8) || (a == 45u8)) && (a == b)) {
        return 2i64;
    }
    if ((a == b) && ((((((a == 38u8) || (a == 124u8)) || (a == 63u8)) || (a == 42u8)) || (a == 60u8)) || (a == 62u8))) {
        return if (c == 61u8) {
            3i64
        } else { 2i64 };
    }
    if (b == 61u8) {
        if ((a == 61u8) || (a == 33u8)) {
            return if (c == 61u8) {
                3i64
            } else { 2i64 };
        }
        if ((((((((((a == 43u8) || (a == 45u8)) || (a == 42u8)) || (a == 47u8)) || (a == 37u8)) || (a == 60u8)) || (a == 62u8)) || (a == 38u8)) || (a == 124u8)) || (a == 94u8)) {
            return 2i64;
        }
    }
    return 1i64;
}

pub fn scan_regexp(s: &[u8], start: i64) -> Token {
    let mut i: i64 = (start).wrapping_add(1i64);
    let mut in_class: bool = false;
    while (i < ((s).len() as i64)) {
        let mut c: i64 = code_point(s, &mut i);
        if newline(c) {
            break;
        }
        if (c == 92i64) {
            if ((i == ((s).len() as i64)) || newline(code_point(s, &mut i))) {
                break;
            }
            continue;
        }
        if (c == 91i64) {
            in_class = true;
        } else if (c == 93i64) {
            in_class = false;
        } else if ((c == 47i64) && !(in_class)) {
            while (i < ((s).len() as i64)) {
                let mut j: i64 = i;
                if !(identifier_char(code_point(s, &mut j), false)) {
                    break;
                }
                i = j;
            }
            return Token { kind: Lexeme::RegExp, start: start, end: i, newline: false, escaped: false, external: false, };
        }
    }
    return Token { kind: Lexeme::Invalid, start: start, end: i, newline: false, escaped: false, external: false, };
}

pub fn scan_template(s: &[u8], start: i64) -> Token {
    let mut i: i64 = (start).wrapping_add(1i64);
    while (i < ((s).len() as i64)) {
        let mut c: u8 = s[(i) as usize];
        i = (i).wrapping_add(1i64);
        if ((c == 96u8) || ((c == 36u8) && (byte_at(s, i) == 123u8))) {
            if (c == 36u8) {
                i = (i).wrapping_add(1i64);
            }
            return Token { kind: Lexeme::Template, start: start, end: i, newline: false, escaped: false, external: false, };
        }
        if ((c == 92u8) && (i < ((s).len() as i64))) {
            i = (i).wrapping_add(1i64);
        }
    }
    return Token { kind: Lexeme::Invalid, start: start, end: i, newline: false, escaped: false, external: false, };
}

pub fn decode(out: &mut bbp_rt::ArenaVec<u16>, s: &[u8], escapes: bool, strict: bool) -> bool {
    let mut i: i64 = 0i64;
    while (i < ((s).len() as i64)) {
        let mut c: i64 = code_point(s, &mut i);
        if (c == 13i64) {
            if (byte_at(s, i) == 10u8) {
                i = (i).wrapping_add(1i64);
            }
            c = 10i64;
        }
        if (escapes && (c == 92i64)) {
            if (i >= ((s).len() as i64)) {
                return false;
            }
            c = code_point(s, &mut i);
            if newline(c) {
                if ((c == 13i64) && (byte_at(s, i) == 10u8)) {
                    i = (i).wrapping_add(1i64);
                }
                continue;
            }
            if ((c == 117i64) || (c == 120i64)) {
                c = { let _a0 = if (c == 117i64) {
                    4i64
                } else { 2i64 }; hex_value(s, &mut i, _a0) };
                if (c < 0i64) {
                    return false;
                }
            } else if ((c == 48i64) && (digit(((byte_at(s, i)) as i64)) >= 10i64)) {
                c = 0i64;
            } else if (digit(c) < 10i64) {
                if strict {
                    return false;
                }
                if (digit(c) < 8i64) {
                    c = (c).wrapping_sub(48i64);
                    let mut more: i64 = if (c < 4i64) {
                        2i64
                    } else { 1i64 };
                    for j in 0i64..(more) {
                        let mut d: i64 = digit(((byte_at(s, i)) as i64));
                        if (d >= 8i64) {
                            break;
                        }
                        c = ((c).wrapping_mul(8i64)).wrapping_add(d);
                        i = (i).wrapping_add(1i64);
                    }
                }
            } else {
                c = match c {
                    110i64 => 10i64,
                    114i64 => 13i64,
                    116i64 => 9i64,
                    98i64 => 8i64,
                    118i64 => 11i64,
                    102i64 => 12i64,
                    _ => c,
                };
            }
        }
        append_point(out, c);
    }
    return true;
}

pub fn append_point(units: &mut bbp_rt::ArenaVec<u16>, cp: i64) {
    if (cp <= 65535i64) {
        { let _pv0 = ((cp) as u16); (units).push(_pv0) };
    } else {
        { let _pv1 = (((55296i64).wrapping_add(((cp).wrapping_sub(65536i64)).wrapping_shr((10i64) as u32))) as u16); (units).push(_pv1) };
        { let _pv2 = (((56320i64).wrapping_add((cp & 1023i64))) as u16); (units).push(_pv2) };
    }
}

