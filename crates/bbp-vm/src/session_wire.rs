// Emitted from crates/big-boy-pants-js/src/session_wire.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum Reply {
    Plain,
    Single,
    Batch,
    LegacySingle,
    LegacyBatch,
    Snapshots,
    Snapshot,
    Forms,
    Form,
}
unsafe impl bbp_rt::Pod for Reply {}
impl bbp_rt::GooseDisplay for Reply {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            Reply::Plain => b"Reply.Plain",
            Reply::Single => b"Reply.Single",
            Reply::Batch => b"Reply.Batch",
            Reply::LegacySingle => b"Reply.LegacySingle",
            Reply::LegacyBatch => b"Reply.LegacyBatch",
            Reply::Snapshots => b"Reply.Snapshots",
            Reply::Snapshot => b"Reply.Snapshot",
            Reply::Forms => b"Reply.Forms",
            Reply::Form => b"Reply.Form",
        };
        out.append_slice(tag);
    }
}

pub const bin_tag__Null: u8 = 0u8;
pub const bin_tag__False: u8 = 1u8;
pub const bin_tag__True: u8 = 2u8;
pub const bin_tag__I32: u8 = 3u8;
pub const bin_tag__F64: u8 = 4u8;
pub const bin_tag__Latin1: u8 = 5u8;
pub const bin_tag__Utf16: u8 = 6u8;
pub const bin_tag__Token: u8 = 7u8;
pub const bin_tag__Array: u8 = 8u8;
pub const bin_tag__LeafRef: u8 = 9u8;
pub const snap_code__LeafRef: u8 = 0u8;
pub const snap_code__Nil: u8 = 1u8;
pub const snap_code__False: u8 = 2u8;
pub const snap_code__True: u8 = 3u8;
pub const snap_code__Number: u8 = 4u8;
pub const snap_code__String: u8 = 5u8;
pub const snap_code__Keyword: u8 = 6u8;
pub const snap_code__Symbol: u8 = 7u8;
pub const snap_code__List: u8 = 8u8;
pub const snap_code__Vector: u8 = 9u8;
pub const snap_code__Map: u8 = 10u8;
pub const snap_code__Set: u8 = 11u8;
pub const snap_code__None: u8 = 255u8;
pub const max_bytes: i64 = 67108864i64;
pub const max_depth: i64 = 1024i64;

pub fn read_bin(heap: &mut crate::source_vm::Heap, s: &[u8]) -> (crate::value::Value, bool) {
    let mut elements: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    let mut at: i64 = 0i64;
    let (mut v, mut ok) = read_bin_value(heap, s, &mut at, &mut elements, 0i64);
    return (v, (ok && (at == ((s).len() as i64))));
}

pub fn read_bin_value(heap: &mut crate::source_vm::Heap, s: &[u8], at: &mut i64, elements: &mut bbp_rt::ArenaVec<crate::value::Value>, level: i64) -> (crate::value::Value, bool) {
    let mut bad: crate::value::Value = crate::value::js_undefined();
    if ((((*at) >= ((s).len() as i64)) || (level > 1024i64)) || (heap.fault != crate::source_vm::Fault::None)) {
        return (bad, false);
    }
    let mut tag: u8 = s[((*at)) as usize];
    *at = (*at).wrapping_add(1i64);
    if (tag == 0u8) {
        return (crate::value::js_null(), true);
    }
    if (tag == 1u8) {
        return (crate::value::boolean(false), true);
    }
    if (tag == 2u8) {
        return (crate::value::boolean(true), true);
    }
    if (tag == 3u8) {
        let (mut v, mut ok) = crate::gs_std_binary::read_i32le(s, (*at));
        if !(ok) {
            return (bad, false);
        }
        *at = (*at).wrapping_add(4i64);
        return (crate::value::number(((v) as f64)), true);
    }
    if (tag == 4u8) {
        let (mut v, mut ok) = crate::gs_std_binary::read_f64le(s, (*at));
        if !(ok) {
            return (bad, false);
        }
        *at = (*at).wrapping_add(8i64);
        return (crate::value::number(v), true);
    }
    if (tag == 5u8) {
        let (mut len_u, mut ok) = crate::gs_std_binary::read_u32le(s, (*at));
        let mut len: i64 = ((len_u) as i64);
        if (!(ok) || (len > ((((s).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return (bad, false);
        }
        *at = (*at).wrapping_add(4i64);
        let slice: &[u8] = &(s)[((*at)) as usize..(((*at)).wrapping_add(len)) as usize];
        *at = (*at).wrapping_add(len);
        if (len <= 32i64) {
            let mut found: crate::value::Value = crate::source_vm::find_key(&*(heap), slice);
            if crate::value::is_string(found) {
                return (found, crate::source_vm::charge(heap, len));
            }
        }
        let mut v: crate::value::Value = crate::source_vm::text(heap, slice);
        return (v, (heap.fault == crate::source_vm::Fault::None));
    }
    if (tag == 6u8) {
        let (mut count_u, mut ok) = crate::gs_std_binary::read_u32le(s, (*at));
        let mut count: i64 = ((count_u) as i64);
        if (!(ok) || (count > (((((s).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64) / 2i64))) {
            return (bad, false);
        }
        *at = (*at).wrapping_add(4i64);
        let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
        for i in 0i64..(count) {
            { let _pv0 = { let _a1 = ((*at)).wrapping_add((i).wrapping_mul(2i64)); crate::gs_std_binary::u16le(s, _a1) }; (units).push(_pv0) };
        }
        *at = (*at).wrapping_add((count).wrapping_mul(2i64));
        let mut v: crate::value::Value = crate::source_vm::string(heap, &(units)[..]);
        return (v, (heap.fault == crate::source_vm::Fault::None));
    }
    if (tag == 7u8) {
        let (mut id, mut ok) = crate::gs_std_binary::read_u32le(s, (*at));
        if (!(ok) || (id == 0u32)) {
            return (bad, false);
        }
        *at = (*at).wrapping_add(4i64);
        let mut token: crate::value::Value = { let _a2 = crate::source_vm::Node { kind: 28i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: id, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(heap, _a2) };
        if !(crate::value::is_object(token)) {
            return (bad, false);
        }
        { let _pv3 = crate::value::id(token); (heap.tokens).push(_pv3) };
        return (crate::source_vm::symbol_at(((crate::value::id(token)) as i64)), true);
    }
    if (tag == 8u8) {
        let (mut count_u, mut ok) = crate::gs_std_binary::read_u32le(s, (*at));
        let mut count: i64 = ((count_u) as i64);
        if (!(ok) || (count > heap.limits.values)) {
            return (bad, false);
        }
        *at = (*at).wrapping_add(4i64);
        let mut start: i64 = ((elements).len() as i64);
        for _ in 0i64..(count) {
            let (mut v, mut vok) = { let _a4 = (level).wrapping_add(1i64); read_bin_value(heap, s, at, elements, _a4) };
            if (!(vok) || (((elements).len() as i64) >= heap.limits.values)) {
                return (bad, false);
            }
            (elements).push(v);
        }
        remember_leaf(heap, &(elements)[(start) as usize..]);
        let mut v: crate::value::Value = crate::regexp_object::new_array(heap, &(elements)[(start) as usize..]);
        (elements).truncate_checked((start) as usize);
        return (v, (heap.fault == crate::source_vm::Fault::None));
    }
    return (bad, false);
}

pub fn remember_leaf(heap: &mut crate::source_vm::Heap, fields: &[crate::value::Value]) {
    if (((((fields).len() as i64) < 4i64) || !(crate::value::is_symbol(bbp_rt::idx_nobc(&(fields)[..], (1i64) as usize)))) || !(crate::value::is_null(bbp_rt::idx_nobc(&(fields)[..], (2i64) as usize)))) {
        return;
    }
    let mut o: i64 = crate::source_vm::symbol_node(bbp_rt::idx_nobc(&(fields)[..], (1i64) as usize));
    if ((o < 0i64) || (crate::source_vm::node(&*(heap), o).function == 0u32)) {
        return;
    }
    let mut tag: crate::value::Value = bbp_rt::idx_nobc(&(fields)[..], (0i64) as usize);
    if (crate::value::is_string(bbp_rt::idx_nobc(&(fields)[..], (3i64) as usize)) && crate::source_vm::key_is(heap, tag, b"string" as &[u8])) {
        let token = crate::source_vm::node_mut(heap, o);
        token.length = 3u32;
        token.namespace_value = bbp_rt::idx_nobc(&(fields)[..], (3i64) as usize);
    } else if (((((fields).len() as i64) >= 5i64) && crate::value::is_null(bbp_rt::idx_nobc(&(fields)[..], (3i64) as usize))) && crate::value::is_string(bbp_rt::idx_nobc(&(fields)[..], (4i64) as usize))) {
        let kind_len = if crate::source_vm::key_is(heap, tag, b"symbol" as &[u8]) {
            4u32
        } else if crate::source_vm::key_is(heap, tag, b"keyword" as &[u8]) {
            5u32
        } else {
            return;
        };
        let token = crate::source_vm::node_mut(heap, o);
        token.length = kind_len;
        token.namespace_value = bbp_rt::idx_nobc(&(fields)[..], (4i64) as usize);
    }
}

pub fn read_value(heap: &mut crate::source_vm::Heap, s: &[u8], at: &mut i64, elements: &mut bbp_rt::ArenaVec<crate::value::Value>, level: i64) -> (crate::value::Value, bool) {
    let mut bad: crate::value::Value = crate::value::js_undefined();
    if ((((*at) >= ((s).len() as i64)) || (level > 1024i64)) || (heap.fault != crate::source_vm::Fault::None)) {
        return (bad, false);
    }
    if (s[((*at)) as usize] == 91u8) {
        *at = (*at).wrapping_add(1i64);
        let mut start: i64 = ((elements).len() as i64);
        if !(word(s, at, b"]" as &[u8])) {
            loop {
                let (mut v, mut ok) = { let _a0 = (level).wrapping_add(1i64); read_value(heap, s, at, elements, _a0) };
                if (!(ok) || (((elements).len() as i64) >= heap.limits.values)) {
                    return (bad, false);
                }
                (elements).push(v);
                if word(s, at, b"]" as &[u8]) {
                    break;
                }
                if !(word(s, at, b"," as &[u8])) {
                    return (bad, false);
                }
            }
        }
        remember_leaf(heap, &(elements)[(start) as usize..]);
        let mut v: crate::value::Value = crate::regexp_object::new_array(heap, &(elements)[(start) as usize..]);
        (elements).truncate_checked((start) as usize);
        return (v, (heap.fault == crate::source_vm::Fault::None));
    }
    if (s[((*at)) as usize] == 34u8) {
        *at = (*at).wrapping_add(1i64);
        let mut first: i64 = (*at);
        let mut simple: bool = true;
        while (((*at) < ((s).len() as i64)) && (s[((*at)) as usize] != 34u8)) {
            if (s[((*at)) as usize] < 32u8) {
                return (bad, false);
            }
            if (s[((*at)) as usize] >= 128u8) {
                simple = false;
            }
            if (s[((*at)) as usize] == 92u8) {
                simple = false;
                *at = (*at).wrapping_add(1i64);
            }
            *at = (*at).wrapping_add(1i64);
        }
        if ((*at) >= ((s).len() as i64)) {
            return (bad, false);
        }
        if simple {
            let mut found: crate::value::Value = if (((*at)).wrapping_sub(first) <= 32i64) {
                crate::source_vm::find_key(&*(heap), &(s)[(first) as usize..((*at)) as usize])
            } else { crate::value::js_undefined() };
            if crate::value::is_string(found) {
                let mut ok: bool = { let _a1 = ((*at)).wrapping_sub(first); crate::source_vm::charge(heap, _a1) };
                *at = (*at).wrapping_add(1i64);
                return (found, ok);
            }
            let mut v: crate::value::Value = crate::source_vm::text(heap, &(s)[(first) as usize..((*at)) as usize]);
            *at = (*at).wrapping_add(1i64);
            return (v, (heap.fault == crate::source_vm::Fault::None));
        }
        let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
        let mut valid: bool = crate::js_lexer::decode(&mut units, &(s)[(first) as usize..((*at)) as usize], true, true);
        *at = (*at).wrapping_add(1i64);
        if !(valid) {
            return (bad, false);
        }
        let mut v: crate::value::Value = crate::source_vm::string(heap, &(units)[..]);
        return (v, (heap.fault == crate::source_vm::Fault::None));
    }
    if word(s, at, b"null" as &[u8]) {
        return (crate::value::js_null(), true);
    }
    if word(s, at, b"false" as &[u8]) {
        return (crate::value::boolean(false), true);
    }
    if word(s, at, b"true" as &[u8]) {
        return (crate::value::boolean(true), true);
    }
    if word(s, at, b"{\"$p\":" as &[u8]) {
        let mut first: i64 = (*at);
        while ((((*at) < ((s).len() as i64)) && (s[((*at)) as usize] >= 48u8)) && (s[((*at)) as usize] <= 57u8)) {
            *at = (*at).wrapping_add(1i64);
        }
        let (mut id, mut valid) = crate::gs_std_std::parse_int(&(s)[(first) as usize..((*at)) as usize], 10i64);
        if (((!(valid) || (id <= 0i64)) || (id > 4294967295i64)) || !(word(s, at, b"}" as &[u8]))) {
            return (bad, false);
        }
        let mut token: crate::value::Value = { let _a2 = crate::source_vm::Node { kind: 28i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: ((id) as u32), length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(heap, _a2) };
        if !(crate::value::is_object(token)) {
            return (bad, false);
        }
        { let _pv3 = crate::value::id(token); (heap.tokens).push(_pv3) };
        return (crate::source_vm::symbol_at(((crate::value::id(token)) as i64)), true);
    }
    if word(s, at, b"{\"$n\":\"" as &[u8]) {
        if word(s, at, b"NaN\"}" as &[u8]) {
            return (crate::value::number(f64::NAN), true);
        }
        if word(s, at, b"-0\"}" as &[u8]) {
            return (crate::value::number(-0.0f64), true);
        }
        if word(s, at, b"Infinity\"}" as &[u8]) {
            return (crate::value::number(f64::INFINITY), true);
        }
        if word(s, at, b"-Infinity\"}" as &[u8]) {
            return (crate::value::number(f64::NEG_INFINITY), true);
        }
        return (bad, false);
    }
    let mut first: i64 = (*at);
    while ((((*at) < ((s).len() as i64)) && (s[((*at)) as usize] != 93u8)) && (s[((*at)) as usize] != 44u8)) {
        *at = (*at).wrapping_add(1i64);
    }
    if (((*at) <= first) || !(crate::number_text::decimal_literal(&(s)[(first) as usize..((*at)) as usize]))) {
        return (bad, false);
    }
    return (crate::value::number(crate::number_text::parse_literal(&(s)[(first) as usize..((*at)) as usize])), true);
}

pub fn word(s: &[u8], at: &mut i64, w: &[u8]) -> bool {
    if ((((*at)).wrapping_add(((w).len() as i64)) > ((s).len() as i64)) || (&(&(s)[((*at)) as usize..(((*at)).wrapping_add(((w).len() as i64))) as usize])[..] != &(w)[..])) {
        return false;
    }
    *at = (*at).wrapping_add(((w).len() as i64));
    return true;
}

pub fn reply_kind(h: &mut crate::source_vm::Heap, mut service: crate::value::Value, compact: bool) -> Reply {
    if crate::source_vm::key_is(h, service, b"importSnapshot" as &[u8]) {
        return if compact {
            Reply::Single
        } else { Reply::LegacySingle };
    }
    if (crate::source_vm::key_is(h, service, b"macroArguments" as &[u8]) || crate::source_vm::key_is(h, service, b"importEnvironment" as &[u8])) {
        return if compact {
            Reply::Batch
        } else { Reply::LegacyBatch };
    }
    if crate::source_vm::key_is(h, service, b"exportForm" as &[u8]) {
        return Reply::Form;
    }
    return Reply::Plain;
}

pub fn encode_bin(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value, out: &mut bbp_rt::ArenaVec<u8>, mut kind: Reply) -> bool {
    let mut cursor: i64 = 0i64;
    return (encode_bin_value(heap, v, out, 0i64, kind, &mut cursor) && (((out).len() as i64) <= 67108864i64));
}

pub fn encode_bin_value(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value, out: &mut bbp_rt::ArenaVec<u8>, level: i64, mut kind: Reply, cursor: &mut i64) -> bool {
    if (((((out).len() as i64) >= 67108864i64) || (level > 1024i64)) || (heap.fault != crate::source_vm::Fault::None)) {
        return false;
    }
    match crate::value::parts(v) {
        crate::value::ValueParts::Undefined | crate::value::ValueParts::Null => {
            (out).push(0u8);
        },
        crate::value::ValueParts::Bool { .. } => {
            { let _pv0 = if crate::value::flag(v) {
                2u8
            } else { 1u8 }; (out).push(_pv0) };
        },
        crate::value::ValueParts::String { .. } => {
            return encode_bin_string(&*(heap), v, out);
        },
        crate::value::ValueParts::Symbol { .. } => {
            let mut o: i64 = crate::source_vm::symbol_node(v);
            if ((o < 0i64) || (crate::source_vm::node(&*(heap), o).function == 0u32)) {
                return false;
            }
            (out).push(7u8);
            { let _a1 = crate::source_vm::node(&*(heap), o).function; crate::gs_std_binary::write_u32le(out, _a1) };
        },
        crate::value::ValueParts::Number { .. } => {
            { let _a2 = crate::value::num(v); encode_bin_number(_a2, out) };
        },
        crate::value::ValueParts::Object { .. } => {
            let row: crate::source_vm::Node = *({ let _a3 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(heap), _a3) });
            if (row.kind != 1i8) {
                return false;
            }
            if ((((((kind == Reply::Form) || (kind == Reply::Snapshot)) && (row.length == 5u32)) && !(crate::source_vm::initialized(&row))) && (row.count >= 5u32)) && (level < 1024i64)) {
                if { let _a4 = (kind == Reply::Snapshot); leaf_reference_bin(heap, &row, out, cursor, _a4) } {
                    return (((out).len() as i64) <= 67108864i64);
                }
                if (kind == Reply::Snapshot) {
                    let mut token: crate::value::Value = crate::source_vm::array_slot(&*(heap), &row, 1i64);
                    let mut o: i64 = crate::source_vm::symbol_node(token);
                    let mut id: i64 = if (o < 0i64) {
                        0i64
                    } else { ((crate::source_vm::node(&*(heap), o).function) as i64) };
                    let mut code: u8 = if ((id > 0i64) || crate::value::is_null(token)) {
                        snapshot_code_bin(heap, &row)
                    } else { 255u8 };
                    if (code != 255u8) {
                        snap_edge(out, cursor, id, code);
                        let mut a: crate::value::Value = crate::source_vm::array_slot(&*(heap), &row, 3i64);
                        if (((code == 1u8) || (code == 2u8)) || (code == 3u8)) {
                            return (((out).len() as i64) <= 67108864i64);
                        }
                        if (code == 4u8) {
                            { let _a5 = crate::value::num(a); encode_bin_number(_a5, out) };
                            return (((out).len() as i64) <= 67108864i64);
                        }
                        if (code == 5u8) {
                            return (encode_bin_string(&*(heap), a, out) && (((out).len() as i64) <= 67108864i64));
                        }
                        if ((code == 6u8) || (code == 7u8)) {
                            if crate::value::is_null(a) {
                                (out).push(0u8);
                            } else if !(encode_bin_string(&*(heap), a, out)) {
                                return false;
                            }
                            return ({ let _a6 = crate::source_vm::array_slot(&*(heap), &row, 4i64); encode_bin_string(&*(heap), _a6, out) } && (((out).len() as i64) <= 67108864i64));
                        }
                        let arr: crate::source_vm::Node = *({ let _a7 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(heap), _a7) });
                        { let _a8 = arr.length; crate::gs_std_binary::write_u32le(out, _a8) };
                        for i in 0u32..(arr.length) {
                            let (mut element, mut found) = crate::source_vm::own_element(heap, a, ((i) as i64));
                            if (!(found) || !({ let _a9 = (level).wrapping_add(1i64); let _a10 = Reply::Snapshot; encode_bin_value(heap, element, out, _a9, _a10, cursor) })) {
                                return false;
                            }
                        }
                        return (((out).len() as i64) <= 67108864i64);
                    }
                }
            }
            (out).push(8u8);
            { let _a11 = row.length; crate::gs_std_binary::write_u32le(out, _a11) };
            for i in 0u32..(row.length) {
                let (mut element, mut found) = crate::source_vm::own_element(heap, v, ((i) as i64));
                let mut child: Reply = if crate::value::is_object(element) {
                    child_kind(heap, kind, &row, ((i) as i64))
                } else { Reply::Plain };
                if (!(found) || !({ let _a12 = (level).wrapping_add(1i64); encode_bin_value(heap, element, out, _a12, child, cursor) })) {
                    return false;
                }
            }
        },
        _ => {
            return false;
        },
    }
    return (((out).len() as i64) <= 67108864i64);
}

pub fn encode_bin_string(heap: &crate::source_vm::Heap, mut value: crate::value::Value, out: &mut bbp_rt::ArenaVec<u8>) -> bool {
    let mut s: crate::source_vm::Str = { let _a0 = ((crate::value::sid(value)) as i64); crate::source_vm::header(heap, _a0) };
    if !(s.wide) {
        if (((((out).len() as i64)).wrapping_add(5i64)).wrapping_add(((s.len) as i64)) > 67108864i64) {
            return false;
        }
        (out).push(5u8);
        { let _a1 = s.len; crate::gs_std_binary::write_u32le(out, _a1) };
        (out).append_slice(&(crate::source_vm::narrow_run(heap, s))[..]);
    } else {
        if (((((out).len() as i64)).wrapping_add(5i64)).wrapping_add((((s.len).wrapping_mul(2u32)) as i64)) > 67108864i64) {
            return false;
        }
        (out).push(6u8);
        { let _a2 = s.len; crate::gs_std_binary::write_u32le(out, _a2) };
        (out).append_slice(&(bbp_rt::bytes_of(&(crate::source_vm::wide_run(heap, s))[..]))[..]);
    }
    return true;
}

pub fn encode_bin_number(n: f64, out: &mut bbp_rt::ArenaVec<u8>) {
    if ((n >= -2147483648.0f64) && (n <= 2147483647.0f64)) {
        let mut iv: i32 = ((n) as i32);
        if ((((iv) as f64) == n) && ((iv != 0i32) || ((1.0f64 / n) > 0.0f64))) {
            (out).push(3u8);
            crate::gs_std_binary::write_i32le(out, iv);
            return;
        }
    }
    (out).push(4u8);
    crate::gs_std_binary::write_f64le(out, n);
}

pub fn leaf_reference_bin(heap: &mut crate::source_vm::Heap, row: &crate::source_vm::Node, out: &mut bbp_rt::ArenaVec<u8>, cursor: &mut i64, snapshot: bool) -> bool {
    let mut o: i64 = crate::source_vm::symbol_node(crate::source_vm::array_slot(&*(heap), row, 1i64));
    if ((o < 0i64) || !(crate::value::is_null(crate::source_vm::array_slot(&*(heap), row, 2i64)))) {
        return false;
    }
    let token: crate::source_vm::Node = *(crate::source_vm::node(&*(heap), o));
    if ((token.function == 0u32) || !(crate::value::is_string(token.namespace_value))) {
        return false;
    }
    let mut tag: crate::value::Value = crate::source_vm::array_slot(&*(heap), row, 0i64);
    let mut a: crate::value::Value = crate::source_vm::array_slot(&*(heap), row, 3i64);
    let mut b: crate::value::Value = crate::source_vm::array_slot(&*(heap), row, 4i64);
    let mut string: bool = (token.length == 3u32);
    if string {
        if (!(crate::value::is_undefined(b)) || !(crate::source_vm::key_is(heap, tag, b"string" as &[u8]))) {
            return false;
        }
    } else if (!(crate::value::is_null(a)) || !({ let _a0 = if (token.length == 4u32) {
        b"symbol" as &[u8]
    } else { b"keyword" as &[u8] }; crate::source_vm::key_is(heap, tag, _a0) })) {
        return false;
    }
    let mut payload: crate::value::Value = if string {
        a
    } else { b };
    if (!(crate::value::is_string(payload)) || !({ let _a1 = token.namespace_value; crate::source_vm::same_text(&*(heap), payload, _a1) })) {
        return false;
    }
    if snapshot {
        { let _a2 = ((token.function) as i64); snap_edge(out, cursor, _a2, 0u8) };
    } else {
        (out).push(9u8);
        { let _a3 = token.function; crate::gs_std_binary::write_u32le(out, _a3) };
    }
    return true;
}

pub fn snap_edge(out: &mut bbp_rt::ArenaVec<u8>, cursor: &mut i64, id: i64, code: u8) {
    if (id == 0i64) {
        { let _pv0 = (32u8 | code); (out).push(_pv0) };
    } else if (id == ((*cursor)).wrapping_add(1i64)) {
        *cursor = id;
        { let _pv1 = (16u8 | code); (out).push(_pv1) };
    } else {
        *cursor = id;
        { let _pv2 = (48u8 | code); (out).push(_pv2) };
        { let _a3 = ((id) as u32); crate::gs_std_binary::write_u32le(out, _a3) };
    }
}

pub fn snapshot_code_bin(h: &mut crate::source_vm::Heap, row: &crate::source_vm::Node) -> u8 {
    let mut c: u8 = snapshot_code(h, row);
    if (c == 0u8) {
        return 255u8;
    }
    if (c == 78u8) {
        return 1u8;
    }
    if (c == 70u8) {
        return 2u8;
    }
    if (c == 84u8) {
        return 3u8;
    }
    if (c == 68u8) {
        return 4u8;
    }
    if (c == 85u8) {
        return 5u8;
    }
    if (c == 75u8) {
        return 6u8;
    }
    if (c == 89u8) {
        return 7u8;
    }
    if (c == 76u8) {
        return 8u8;
    }
    if (c == 86u8) {
        return 9u8;
    }
    if (c == 77u8) {
        return 10u8;
    }
    if (c == 83u8) {
        return 11u8;
    }
    return 255u8;
}

pub fn snapshot_code(h: &mut crate::source_vm::Heap, row: &crate::source_vm::Node) -> u8 {
    if !(crate::value::is_null(crate::source_vm::array_slot(&*(h), row, 2i64))) {
        return 0u8;
    }
    let mut tag: crate::value::Value = crate::source_vm::array_slot(&*(h), row, 0i64);
    let mut a: crate::value::Value = crate::source_vm::array_slot(&*(h), row, 3i64);
    let mut b: crate::value::Value = crate::source_vm::array_slot(&*(h), row, 4i64);
    if (crate::value::is_string(b) && (crate::value::is_string(a) || crate::value::is_null(a))) {
        if scalar_tag(&*(h), tag, b"keyword" as &[u8]) {
            return 75u8;
        }
        if scalar_tag(&*(h), tag, b"symbol" as &[u8]) {
            return 89u8;
        }
    }
    if (!(crate::value::is_undefined(b)) && !(crate::value::is_null(b))) {
        return 0u8;
    }
    if (crate::value::is_object(a) && ({ let _a0 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(h), _a0) }.kind == 1i8)) {
        if (((!(scalar_tag(&*(h), tag, b"list" as &[u8])) && !(scalar_tag(&*(h), tag, b"vector" as &[u8]))) && !(scalar_tag(&*(h), tag, b"map" as &[u8]))) && !(scalar_tag(&*(h), tag, b"set" as &[u8]))) {
            return 0u8;
        }
        if crate::source_vm::key_is(h, tag, b"list" as &[u8]) {
            return 76u8;
        }
        if crate::source_vm::key_is(h, tag, b"vector" as &[u8]) {
            return 86u8;
        }
        if crate::source_vm::key_is(h, tag, b"map" as &[u8]) {
            return 77u8;
        }
        if crate::source_vm::key_is(h, tag, b"set" as &[u8]) {
            return 83u8;
        }
    }
    if (crate::value::is_number(a) && scalar_tag(&*(h), tag, b"number" as &[u8])) {
        return 68u8;
    }
    if (crate::value::is_string(a) && scalar_tag(&*(h), tag, b"string" as &[u8])) {
        return 85u8;
    }
    if (crate::value::is_bool(a) && scalar_tag(&*(h), tag, b"bool" as &[u8])) {
        return if crate::value::flag(a) {
            84u8
        } else { 70u8 };
    }
    if ((crate::value::is_undefined(a) || crate::value::is_null(a)) && scalar_tag(&*(h), tag, b"nil" as &[u8])) {
        return 78u8;
    }
    return 0u8;
}

pub fn scalar_tag(h: &crate::source_vm::Heap, mut tag: crate::value::Value, text: &[u8]) -> bool {
    if (crate::source_vm::str_len(h, tag) != ((text).len() as i64)) {
        return false;
    }
    for (_i0, &byte) in (text)[..].iter().enumerate() {
        let i: i64 = _i0 as i64;
        if (crate::source_vm::unit(h, tag, i) != ((byte) as u16)) {
            return false;
        }
    }
    return true;
}

pub fn child_kind(h: &mut crate::source_vm::Heap, mut kind: Reply, row: &crate::source_vm::Node, i: i64) -> Reply {
    if ((kind == Reply::Snapshots) || ((kind == Reply::Single) && (i == 1i64))) {
        return Reply::Snapshot;
    }
    if ((kind == Reply::Batch) && (i == 1i64)) {
        return Reply::Snapshots;
    }
    if ((kind == Reply::LegacyBatch) && (i == 1i64)) {
        return Reply::Forms;
    }
    if ((kind == Reply::Forms) || ((kind == Reply::LegacySingle) && (i == 1i64))) {
        return Reply::Form;
    }
    if ((kind == Reply::Form) || (kind == Reply::Snapshot)) {
        if (i == 2i64) {
            return kind;
        }
        if (((i == 3i64) && !(crate::source_vm::initialized(row))) && (row.count > 0u32)) {
            let mut tag: crate::value::Value = crate::source_vm::array_slot(&*(h), row, 0i64);
            if (((crate::source_vm::key_is(h, tag, b"list" as &[u8]) || crate::source_vm::key_is(h, tag, b"vector" as &[u8])) || crate::source_vm::key_is(h, tag, b"map" as &[u8])) || crate::source_vm::key_is(h, tag, b"set" as &[u8])) {
                return if (kind == Reply::Snapshot) {
                    Reply::Snapshots
                } else { Reply::Forms };
            }
        }
    }
    return Reply::Plain;
}

pub fn encode(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value, out: &mut bbp_rt::ArenaVec<u8>, mut kind: Reply) -> bool {
    let mut saved: i64 = 0i64;
    let mut cursor: i64 = 0i64;
    return (encode_value(heap, v, out, 0i64, kind, &mut saved, &mut cursor) && ((((out).len() as i64)).wrapping_add(saved) <= 67108864i64));
}

pub fn encode_value(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value, out: &mut bbp_rt::ArenaVec<u8>, level: i64, mut kind: Reply, saved: &mut i64, cursor: &mut i64) -> bool {
    if ((((((out).len() as i64)).wrapping_add((*saved)) >= 67108864i64) || (level > 1024i64)) || (heap.fault != crate::source_vm::Fault::None)) {
        return false;
    }
    match crate::value::parts(v) {
        crate::value::ValueParts::Undefined | crate::value::ValueParts::Null => {
            (out).append_slice(&(b"null" as &[u8])[..]);
        },
        crate::value::ValueParts::Bool { .. } => {
            (out).append_slice(&(if crate::value::flag(v) {
                b"true" as &[u8]
            } else { b"false" as &[u8] })[..]);
        },
        crate::value::ValueParts::String { .. } => {
            return quoted(&*(heap), v, out);
        },
        crate::value::ValueParts::Symbol { .. } => {
            let mut o: i64 = crate::source_vm::symbol_node(v);
            if ((o < 0i64) || (crate::source_vm::node(&*(heap), o).function == 0u32)) {
                return false;
            }
            { let _out = &mut *(out); bbp_rt::fmt_write(_out, &(crate::source_vm::node(&*(heap), o).function)); };
        },
        crate::value::ValueParts::Number { .. } => {
            let mut n: f64 = crate::value::num(v);
            if (n != n) {
                (out).append_slice(&(b"{\"$n\":\"NaN\"}" as &[u8])[..]);
            } else if ((n == 0.0f64) && ((1.0f64 / n) < 0.0f64)) {
                (out).append_slice(&(b"{\"$n\":\"-0\"}" as &[u8])[..]);
            } else if (n == f64::INFINITY) {
                (out).append_slice(&(b"{\"$n\":\"Infinity\"}" as &[u8])[..]);
            } else if (n == f64::NEG_INFINITY) {
                (out).append_slice(&(b"{\"$n\":\"-Infinity\"}" as &[u8])[..]);
            } else {
                crate::number_text::append_decimal(out, n);
            }
        },
        crate::value::ValueParts::Object { .. } => {
            let row: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(heap), _a0) });
            if (row.kind != 1i8) {
                return false;
            }
            if ((((((kind == Reply::Form) || (kind == Reply::Snapshot)) && (row.length == 5u32)) && !(crate::source_vm::initialized(&row))) && (row.count >= 5u32)) && (level < 1024i64)) {
                if { let _a1 = (kind == Reply::Snapshot); leaf_reference(heap, &row, out, saved, cursor, _a1) } {
                    return ((((out).len() as i64)).wrapping_add((*saved)) <= 67108864i64);
                }
                if (kind == Reply::Snapshot) {
                    let mut token: crate::value::Value = crate::source_vm::array_slot(&*(heap), &row, 1i64);
                    let mut o: i64 = crate::source_vm::symbol_node(token);
                    let mut id: i64 = if (o < 0i64) {
                        0i64
                    } else { ((crate::source_vm::node(&*(heap), o).function) as i64) };
                    let mut code: u8 = if ((id > 0i64) || crate::value::is_null(token)) {
                        snapshot_code(heap, &row)
                    } else { 0u8 };
                    if (code != 0u8) {
                        let mut before: i64 = ((out).len() as i64);
                        edge(out, cursor, id, code);
                        let mut width: i64 = if (id == 0i64) {
                            4i64
                        } else { digits(id) };
                        *saved = (*saved).wrapping_add((((12i64).wrapping_add({ let _a2 = crate::source_vm::array_slot(&*(heap), &row, 0i64); crate::source_vm::str_len(&*(heap), _a2) })).wrapping_add(width)).wrapping_sub((((out).len() as i64)).wrapping_sub(before)));
                        let mut a: crate::value::Value = crate::source_vm::array_slot(&*(heap), &row, 3i64);
                        if (((code == 78u8) || (code == 70u8)) || (code == 84u8)) {
                            *saved = (*saved).wrapping_add(if (code == 70u8) {
                                5i64
                            } else { 4i64 });
                        } else if !({ let _a3 = (level).wrapping_add(1i64); let _a4 = Reply::Snapshots; encode_value(heap, a, out, _a3, _a4, saved, cursor) }) {
                            return false;
                        }
                        if ((code == 75u8) || (code == 89u8)) {
                            if !({ let _a5 = crate::source_vm::array_slot(&*(heap), &row, 4i64); quoted(&*(heap), _a5, out) }) {
                                return false;
                            }
                        } else {
                            *saved = (*saved).wrapping_add(4i64);
                        }
                        return ((((out).len() as i64)).wrapping_add((*saved)) <= 67108864i64);
                    }
                }
            }
            (out).push(91u8);
            for i in 0u32..(row.length) {
                if (i > 0u32) {
                    (out).push(44u8);
                }
                let (mut element, mut found) = crate::source_vm::own_element(heap, v, ((i) as i64));
                let mut child: Reply = if crate::value::is_object(element) {
                    child_kind(heap, kind, &row, ((i) as i64))
                } else { Reply::Plain };
                if (!(found) || !({ let _a6 = (level).wrapping_add(1i64); encode_value(heap, element, out, _a6, child, saved, cursor) })) {
                    return false;
                }
            }
            (out).push(93u8);
        },
        _ => {
            return false;
        },
    }
    return (((out).len() as i64) <= 67108864i64);
}

pub fn quoted(heap: &crate::source_vm::Heap, mut value: crate::value::Value, out: &mut bbp_rt::ArenaVec<u8>) -> bool {
    (out).push(34u8);
    let hex: &[u8] = b"0123456789abcdef" as &[u8];
    for i in 0i64..(crate::source_vm::str_len(heap, value)) {
        if (((out).len() as i64) >= 67108864i64) {
            return false;
        }
        let mut c: u16 = crate::source_vm::unit(heap, value, i);
        if ((c >= 32u16) && (c < 127u16)) {
            if ((c == 34u16) || (c == 92u16)) {
                (out).push(92u8);
            }
            { let _pv0 = ((c) as u8); (out).push(_pv0) };
        } else {
            (out).append_slice(&(b"\\u" as &[u8])[..]);
            { let _pv1 = hex[((c).wrapping_shr((12i64) as u32)) as usize]; (out).push(_pv1) };
            { let _pv2 = hex[(((c).wrapping_shr((8i64) as u32) & 15u16)) as usize]; (out).push(_pv2) };
            { let _pv3 = hex[(((c).wrapping_shr((4i64) as u32) & 15u16)) as usize]; (out).push(_pv3) };
            { let _pv4 = hex[((c & 15u16)) as usize]; (out).push(_pv4) };
        }
    }
    (out).push(34u8);
    return true;
}

pub fn leaf_reference(heap: &mut crate::source_vm::Heap, row: &crate::source_vm::Node, out: &mut bbp_rt::ArenaVec<u8>, saved: &mut i64, cursor: &mut i64, snapshot: bool) -> bool {
    let mut o: i64 = crate::source_vm::symbol_node(crate::source_vm::array_slot(&*(heap), row, 1i64));
    if ((o < 0i64) || !(crate::value::is_null(crate::source_vm::array_slot(&*(heap), row, 2i64)))) {
        return false;
    }
    let token: crate::source_vm::Node = *(crate::source_vm::node(&*(heap), o));
    if ((token.function == 0u32) || !(crate::value::is_string(token.namespace_value))) {
        return false;
    }
    let mut tag: crate::value::Value = crate::source_vm::array_slot(&*(heap), row, 0i64);
    let mut a: crate::value::Value = crate::source_vm::array_slot(&*(heap), row, 3i64);
    let mut b: crate::value::Value = crate::source_vm::array_slot(&*(heap), row, 4i64);
    let mut string: bool = (token.length == 3u32);
    if string {
        if (!(crate::value::is_undefined(b)) || !(crate::source_vm::key_is(heap, tag, b"string" as &[u8]))) {
            return false;
        }
    } else if (!(crate::value::is_null(a)) || !({ let _a0 = if (token.length == 4u32) {
        b"symbol" as &[u8]
    } else { b"keyword" as &[u8] }; crate::source_vm::key_is(heap, tag, _a0) })) {
        return false;
    }
    let mut payload: crate::value::Value = if string {
        a
    } else { b };
    if (!(crate::value::is_string(payload)) || !({ let _a1 = token.namespace_value; crate::source_vm::same_text(&*(heap), payload, _a1) })) {
        return false;
    }
    let mut before: i64 = ((out).len() as i64);
    if snapshot {
        { let _a2 = ((token.function) as i64); edge(out, cursor, _a2, 82u8) };
    } else {
        (out).append_slice(&(b"{\"$r\":" as &[u8])[..]);
        { let _out = &mut *(out); bbp_rt::fmt_write(_out, &(token.function)); };
        (out).push(125u8);
    }
    *saved = (*saved).wrapping_add((((18i64).wrapping_add(crate::source_vm::str_len(&*(heap), tag))).wrapping_add(digits(((token.function) as i64)))).wrapping_sub((((out).len() as i64)).wrapping_sub(before)));
    for i in 0i64..(crate::source_vm::str_len(&*(heap), payload)) {
        let mut c: u16 = crate::source_vm::unit(&*(heap), payload, i);
        *saved = (*saved).wrapping_add(if ((c < 32u16) || (c >= 127u16)) {
            6i64
        } else if ((c == 34u16) || (c == 92u16)) {
            2i64
        } else { 1i64 });
    }
    return true;
}

pub fn edge(out: &mut bbp_rt::ArenaVec<u8>, cursor: &mut i64, id: i64, code: u8) {
    if (id == 0i64) {
        (out).push(33u8);
    } else {
        if (id != ((*cursor)).wrapping_add(1i64)) {
            (out).push(126u8);
            { let _out = &mut *(out); bbp_rt::fmt_write(_out, &((id).wrapping_sub((*cursor)))); };
        }
        *cursor = id;
    }
    (out).push(code);
}

pub fn digits(n: i64) -> i64 {
    let mut value: i64 = n;
    let mut width: i64 = 1i64;
    while (value >= 10i64) {
        value /= 10i64;
        width = (width).wrapping_add(1i64);
    }
    return width;
}

