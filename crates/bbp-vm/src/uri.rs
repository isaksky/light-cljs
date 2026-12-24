// Emitted from crates/big-boy-pants-js/src/uri.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub fn uri_builtin(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, args: &[crate::value::Value]) -> crate::value::Value {
    let mut v: crate::value::Value = { let _a0 = crate::realm::arg(args, 0i64); crate::realm::primitive_string(job, b, _a0) };
    
    if ((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a1 = crate::source_vm::str_len(&*(job.heap), v); crate::source_vm::charge(job.heap, _a1) })) {
        return crate::value::js_undefined();
    }
    let mut legacy: bool = ((b == crate::realm::Builtin::Escape) || (b == crate::realm::Builtin::Unescape));
    let mut component: bool = ((b == crate::realm::Builtin::EncodeURIComponent) || (b == crate::realm::Builtin::DecodeURIComponent));
    let mut encode: bool = (((b == crate::realm::Builtin::EncodeURI) || (b == crate::realm::Builtin::EncodeURIComponent)) || (b == crate::realm::Builtin::Escape));
    let mut out: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    let mut ok: bool = if encode {
        encode_uri(job.heap, v, legacy, component, &mut out)
    } else { decode_uri(job.heap, v, legacy, component, &mut out) };
    if !(ok) {
        if (job.heap.fault == crate::source_vm::Fault::None) {
            job.heap.fault = crate::source_vm::Fault::URIError;
        }
        return crate::value::js_undefined();
    }
    if !({ let _a2 = ((out).len() as i64); crate::source_vm::charge(job.heap, _a2) }) {
        return crate::value::js_undefined();
    }
    return crate::source_vm::string(job.heap, &(out)[..]);
}

pub fn encode_uri(h: &mut crate::source_vm::Heap, mut v: crate::value::Value, legacy: bool, component: bool, out: &mut bbp_rt::ArenaVec<u16>) -> bool {
    let mut i: i64 = 0i64;
    while (i < crate::source_vm::str_len(&*(h), v)) {
        if !({ let _a0 = (((out).len() as i64)).wrapping_add(1i64); crate::source_vm::units_fit(&*(h), _a0) }) {
            crate::source_vm::memory(h);
            return false;
        }
        let mut c: i64 = ((crate::source_vm::unit(&*(h), v, i)) as i64);
        i = (i).wrapping_add(1i64);
        if uri_plain(c, component, legacy) {
            { let _pv1 = ((c) as u16); (out).push(_pv1) };
            continue;
        }
        if legacy {
            { let _a2 = if (c > 255i64) {
                4i64
            } else { 2i64 }; uri_pct(out, c, _a2) };
            continue;
        }
        if ((c >= 55296i64) && (c <= 57343i64)) {
            if ((c > 56319i64) || (i >= crate::source_vm::str_len(&*(h), v))) {
                return false;
            }
            let mut lo: u16 = crate::source_vm::unit(&*(h), v, i);
            i = (i).wrapping_add(1i64);
            if ((lo < 56320u16) || (lo > 57343u16)) {
                return false;
            }
            c = ((65536i64).wrapping_add(((c).wrapping_sub(55296i64)).wrapping_shl((10i64) as u32))).wrapping_add((((lo).wrapping_sub(56320u16)) as i64));
        }
        if (c < 128i64) {
            uri_pct(out, c, 2i64);
            continue;
        }
        let mut n: i64 = if (c < 2048i64) {
            1i64
        } else if (c < 65536i64) {
            2i64
        } else { 3i64 };
        let mut lead: i64 = if (n == 1i64) {
            192i64
        } else if (n == 2i64) {
            224i64
        } else { 240i64 };
        { let _a3 = (lead | (c).wrapping_shr(((6i64).wrapping_mul(n)) as u32)); uri_pct(out, _a3, 2i64) };
        for k in 0i64..(n) {
            { let _a4 = (128i64 | ((c).wrapping_shr(((6i64).wrapping_mul(((n).wrapping_sub(1i64)).wrapping_sub(k))) as u32) & 63i64)); uri_pct(out, _a4, 2i64) };
        }
    }
    return true;
}

pub fn uri_plain(c: i64, component: bool, legacy: bool) -> bool {
    if ((((uri_alpha_num(c) || (c == 45i64)) || (c == 95i64)) || (c == 46i64)) || (c == 42i64)) {
        return true;
    }
    if legacy {
        return (((c == 64i64) || (c == 43i64)) || (c == 47i64));
    }
    return ((((((c == 33i64) || (c == 126i64)) || (c == 39i64)) || (c == 40i64)) || (c == 41i64)) || (!(component) && uri_reserved(c)));
}

#[inline(always)]
pub const fn uri_alpha_num(c: i64) -> bool {
    return ((((c >= 97i64) && (c <= 122i64)) || ((c >= 65i64) && (c <= 90i64))) || ((c >= 48i64) && (c <= 57i64)));
}

#[inline(always)]
pub fn uri_reserved(c: i64) -> bool {
    return match c {
        59i64 | 47i64 | 63i64 | 58i64 | 64i64 | 38i64 | 61i64 | 43i64 | 36i64 | 44i64 | 35i64 => true,
        _ => false,
    };
}

pub fn uri_pct(out: &mut bbp_rt::ArenaVec<u16>, c: i64, n: i64) {
    (out).push(37u16);
    if (n == 4i64) {
        (out).push(117u16);
    }
    for j in 0i64..(n) {
        let mut d: i64 = ((c).wrapping_shr(((4i64).wrapping_mul(((n).wrapping_sub(1i64)).wrapping_sub(j))) as u32) & 15i64);
        { let _pv0 = ((if (d < 10i64) {
            (48i64).wrapping_add(d)
        } else { ((65i64).wrapping_add(d)).wrapping_sub(10i64) }) as u16); (out).push(_pv0) };
    }
}

pub fn decode_uri(h: &mut crate::source_vm::Heap, mut v: crate::value::Value, legacy: bool, component: bool, out: &mut bbp_rt::ArenaVec<u16>) -> bool {
    let mut i: i64 = 0i64;
    let mut len: i64 = crate::source_vm::str_len(&*(h), v);
    while (i < len) {
        let mut c: u16 = crate::source_vm::unit(&*(h), v, i);
        i = (i).wrapping_add(1i64);
        if (c != 37u16) {
            (out).push(c);
            continue;
        }
        if ((legacy && (i < len)) && (crate::source_vm::unit(&*(h), v, i) == 117u16)) {
            let mut code: i64 = { let _a0 = (i).wrapping_add(1i64); uri_number(&*(h), v, _a0, 4i64) };
            if (code >= 0i64) {
                { let _pv1 = ((code) as u16); (out).push(_pv1) };
                i = (i).wrapping_add(5i64);
                continue;
            }
        }
        let mut b: i64 = uri_number(&*(h), v, i, 2i64);
        if legacy {
            if (b < 0i64) {
                (out).push(c);
            } else {
                { let _pv2 = ((b) as u16); (out).push(_pv2) };
                i = (i).wrapping_add(2i64);
            }
            continue;
        }
        if (b < 0i64) {
            return false;
        }
        if (b < 128i64) {
            if (!(component) && uri_reserved(b)) {
                (out).push(37u16);
                { let _pv3 = crate::source_vm::unit(&*(h), v, i); (out).push(_pv3) };
                { let _pv4 = { let _a5 = (i).wrapping_add(1i64); crate::source_vm::unit(&*(h), v, _a5) }; (out).push(_pv4) };
            } else {
                { let _pv6 = ((b) as u16); (out).push(_pv6) };
            }
            i = (i).wrapping_add(2i64);
            continue;
        }
        if ((b < 194i64) || (b > 244i64)) {
            return false;
        }
        let mut n: i64 = if (b < 224i64) {
            1i64
        } else if (b < 240i64) {
            2i64
        } else { 3i64 };
        let mut cp: i64 = (b & (63i64).wrapping_shr((n) as u32));
        i = (i).wrapping_add(2i64);
        for j in 0i64..(n) {
            if ((i >= len) || (crate::source_vm::unit(&*(h), v, i) != 37u16)) {
                return false;
            }
            let mut tail: i64 = { let _a7 = (i).wrapping_add(1i64); uri_number(&*(h), v, _a7, 2i64) };
            if ((tail < 128i64) || (tail > 191i64)) {
                return false;
            }
            cp = ((cp).wrapping_shl((6i64) as u32) | (tail & 63i64));
            i = (i).wrapping_add(3i64);
        }
        if (((((n == 2i64) && (cp < 2048i64)) || ((n == 3i64) && (cp < 65536i64))) || ((cp >= 55296i64) && (cp <= 57343i64))) || (cp > 1114111i64)) {
            return false;
        }
        if (cp < 65536i64) {
            { let _pv8 = ((cp) as u16); (out).push(_pv8) };
        } else {
            let mut code: i64 = (cp).wrapping_sub(65536i64);
            { let _pv9 = (((55296i64).wrapping_add((code).wrapping_shr((10i64) as u32))) as u16); (out).push(_pv9) };
            { let _pv10 = (((56320i64).wrapping_add((code & 1023i64))) as u16); (out).push(_pv10) };
        }
    }
    return true;
}

pub fn uri_number(h: &crate::source_vm::Heap, mut v: crate::value::Value, i: i64, n: i64) -> i64 {
    if ((i).wrapping_add(n) > crate::source_vm::str_len(h, v)) {
        return -1i64;
    }
    let mut result: i64 = 0i64;
    for j in 0i64..(n) {
        let mut digit: i64 = uri_hex((({ let _a0 = (i).wrapping_add(j); crate::source_vm::unit(h, v, _a0) }) as i64));
        if (digit < 0i64) {
            return -1i64;
        }
        result = ((result).wrapping_mul(16i64)).wrapping_add(digit);
    }
    return result;
}

pub fn uri_hex(c: i64) -> i64 {
    if ((c >= 48i64) && (c <= 57i64)) {
        return (c).wrapping_sub(48i64);
    }
    if ((c >= 65i64) && (c <= 70i64)) {
        return ((c).wrapping_sub(65i64)).wrapping_add(10i64);
    }
    if ((c >= 97i64) && (c <= 102i64)) {
        return ((c).wrapping_sub(97i64)).wrapping_add(10i64);
    }
    return -1i64;
}

pub fn regexp_escape(job: &mut crate::source_vm::Job<'_>, mut value: crate::value::Value) -> crate::value::Value {
    if !(crate::value::is_string(value)) {
        return crate::realm::type_error(job, b"RegExp.escape requires a string" as &[u8]);
    }
    
    let mut len: i64 = crate::source_vm::str_len(&*(job.heap), value);
    if !(crate::source_vm::charge(job.heap, len)) {
        return crate::value::js_undefined();
    }
    let mut out: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    let mut i: i64 = 0i64;
    while (i < len) {
        if !({ let _a0 = (((out).len() as i64)).wrapping_add(1i64); crate::source_vm::units_fit(&*(job.heap), _a0) }) {
            crate::source_vm::memory(job.heap);
            return crate::value::js_undefined();
        }
        let mut c: u16 = crate::source_vm::unit(&*(job.heap), value, i);
        i = (i).wrapping_add(1i64);
        if (((((c >= 55296u16) && (c <= 56319u16)) && (i < len)) && (crate::source_vm::unit(&*(job.heap), value, i) >= 56320u16)) && (crate::source_vm::unit(&*(job.heap), value, i) <= 57343u16)) {
            (out).push(c);
            { let _pv1 = crate::source_vm::unit(&*(job.heap), value, i); (out).push(_pv1) };
            i = (i).wrapping_add(1i64);
            continue;
        }
        let mut syntax: bool = match c {
            94u16 | 36u16 | 92u16 | 46u16 | 42u16 | 43u16 | 63u16 | 40u16 | 41u16 | 91u16 | 93u16 | 123u16 | 125u16 | 124u16 | 47u16 => true,
            _ => false,
        };
        if syntax {
            (out).push(92u16);
            (out).push(c);
            continue;
        }
        let mut esc: u16 = match c {
            9u16 => 116u16,
            10u16 => 110u16,
            11u16 => 118u16,
            12u16 => 102u16,
            13u16 => 114u16,
            _ => 0u16,
        };
        if (esc != 0u16) {
            (out).push(92u16);
            (out).push(esc);
            continue;
        }
        let mut punct: bool = match c {
            44u16 | 45u16 | 61u16 | 60u16 | 62u16 | 35u16 | 38u16 | 33u16 | 37u16 | 58u16 | 59u16 | 64u16 | 126u16 | 39u16 | 34u16 | 96u16 => true,
            _ => false,
        };
        if (((((i == 1i64) && uri_alpha_num(((c) as i64))) || punct) || crate::source_vm::str_white_space(c)) || ((c >= 55296u16) && (c <= 57343u16))) {
            (out).push(92u16);
            { let _pv2 = if (c <= 255u16) {
                120u16
            } else { 117u16 }; (out).push(_pv2) };
            let mut digits: i64 = if (c <= 255u16) {
                2i64
            } else { 4i64 };
            for j in 0i64..(digits) {
                { let _pv3 = ((crate::source_vm::hex_digit(((((c).wrapping_shr(((4i64).wrapping_mul(((digits).wrapping_sub(j)).wrapping_sub(1i64))) as u32) & 15u16)) as i64))) as u16); (out).push(_pv3) };
            }
        } else {
            (out).push(c);
        }
    }
    if !({ let _a4 = ((out).len() as i64); crate::source_vm::charge(job.heap, _a4) }) {
        return crate::value::js_undefined();
    }
    return crate::source_vm::string(job.heap, &(out)[..]);
}

