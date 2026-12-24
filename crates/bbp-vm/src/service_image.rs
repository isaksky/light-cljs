// Emitted from crates/big-boy-pants-js/src/service_image.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub fn encode(s: &crate::snapshot::Snapshot, heights: &[u32], out: &mut bbp_rt::ArenaVec<u8>) {
    bbp_rt::goose_assert((((heights).len() as i64) == ((s.functions).len() as i64)), 92);
    { let _a0: [crate::snapshot::Header; 1] = [s.header]; pack__Header(out, &_a0[..]) };
    pack__u8(out, &(s.code_bytes)[..]);
    pack__Function(out, &(s.functions)[..]);
    pack__u32(out, heights);
    pack__Value(out, &(s.code_constants)[..]);
    pack__u32(out, &(s.children)[..]);
    let mut packed: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    let mut offsets: bbp_rt::ArenaVec<u32> = bbp_rt::ArenaVec::new();
    for &f in (s.functions)[..].iter() {
        { let _pv1 = ((((packed).len() as i64)) as u32); (offsets).push(_pv1) };
        write_ops(&mut packed, &(s.ops)[(f.start) as usize..((f.start).wrapping_add(f.count)) as usize]);
    }
    pack__u32(out, &(offsets)[..]);
    { let _a2 = ((((packed).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a2) };
    (out).append_slice(&(&(packed)[..])[..]);
    pack__u16(out, &(s.code_units)[..]);
    pack__Node(out, &(s.nodes)[..]);
    pack__NodeExtra(out, &(s.extras)[..]);
    pack__Value(out, &(s.values)[..]);
    pack__Property(out, &(s.properties)[..]);
    pack__u16(out, &(s.units)[..]);
    pack__Value(out, &(s.constants)[..]);
    pack__u8(out, &(s.bytes)[..]);
    pack__SourceRange(out, &(s.sources)[..]);
    pack__Binding(out, &(s.bindings)[..]);
    pack__Str(out, &(s.code_strings)[..]);
    pack__Str(out, &(s.strings)[..]);
    pack__u8(out, &(s.latin1)[..]);
    pack__Shape(out, &(s.shapes)[..]);
    pack__Pair(out, &(s.accessors)[..]);
    pack__KeySlot(out, &(s.keys)[..]);
    pack__Cont(out, &(s.conts)[..]);
    pack__Site(out, &(s.sites)[..]);
    pack__SiteSource(out, &(s.site_sources)[..]);
    pack__u8(out, &(s.site_records)[..]);
    pack__Pattern(out, &(s.patterns)[..]);
    pack__PatternOp(out, &(s.pattern_ops)[..]);
    pack__u8(out, &(s.buffer_data)[..]);
    pack__Location(out, &(s.locations)[..]);
}

pub fn pack__Header(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::snapshot::Header]) {
    bbp_rt::goose_assert(pack_bounded__Header(out, rows, 9223372036854775807i64), 12);
}

pub fn pack_bounded__Header(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::snapshot::Header], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn pack__u8(out: &mut bbp_rt::ArenaVec<u8>, rows: &[u8]) {
    bbp_rt::goose_assert(pack_bounded__u8(out, rows, 9223372036854775807i64), 12);
}

pub fn pack_bounded__u8(out: &mut bbp_rt::ArenaVec<u8>, rows: &[u8], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn pack__Function(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::Function]) {
    bbp_rt::goose_assert(pack_bounded__Function(out, rows, 9223372036854775807i64), 12);
}

pub fn pack_bounded__Function(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::Function], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn pack__u32(out: &mut bbp_rt::ArenaVec<u8>, rows: &[u32]) {
    bbp_rt::goose_assert(pack_bounded__u32(out, rows, 9223372036854775807i64), 12);
}

pub fn pack_bounded__u32(out: &mut bbp_rt::ArenaVec<u8>, rows: &[u32], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn pack__Value(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::value::Value]) {
    bbp_rt::goose_assert(pack_bounded__Value(out, rows, 9223372036854775807i64), 12);
}

pub fn pack_bounded__Value(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::value::Value], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn write_ops(out: &mut bbp_rt::ArenaVec<u8>, ops: &[crate::source_vm::Op]) {
    let mut previous: i64 = 0i64;
    for &op in (ops)[..].iter() {
        { let _pv0 = op.code; (out).push(_pv0) };
        { let _a1 = ((2i64).wrapping_mul((((op.depth) as i64)).wrapping_add(1i64))).wrapping_add(if op.direct_eval {
            1i64
        } else { 0i64 }); write_word(out, _a1) };
        { let _a2 = ((op.arg) as i64); write_word(out, _a2) };
        { let _a3 = ((op.offset) as i64); write_word(out, _a3) };
        let mut delta: i64 = (((op.start) as i64)).wrapping_sub(previous);
        { let _a4 = if (delta < 0i64) {
            ((-2i64).wrapping_mul(delta)).wrapping_sub(1i64)
        } else { (2i64).wrapping_mul(delta) }; write_word(out, _a4) };
        { let _a5 = (((op.end).wrapping_sub(op.start)) as i64); write_word(out, _a5) };
        previous = ((op.start) as i64);
    }
}

pub fn write_word(out: &mut bbp_rt::ArenaVec<u8>, value: i64) {
    let mut word: i64 = value;
    while (word >= 128i64) {
        { let _pv0 = ((((word & 127i64) | 128i64)) as u8); (out).push(_pv0) };
        word = (word).wrapping_shr((7i64) as u32);
    }
    { let _pv1 = ((word) as u8); (out).push(_pv1) };
}

pub fn pack__u16(out: &mut bbp_rt::ArenaVec<u8>, rows: &[u16]) {
    bbp_rt::goose_assert(pack_bounded__u16(out, rows, 9223372036854775807i64), 12);
}

pub fn pack_bounded__u16(out: &mut bbp_rt::ArenaVec<u8>, rows: &[u16], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn pack__Node(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::Node]) {
    bbp_rt::goose_assert(pack_bounded__Node(out, rows, 9223372036854775807i64), 12);
}

pub fn pack_bounded__Node(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::Node], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn pack__NodeExtra(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::NodeExtra]) {
    bbp_rt::goose_assert(pack_bounded__NodeExtra(out, rows, 9223372036854775807i64), 12);
}

pub fn pack_bounded__NodeExtra(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::NodeExtra], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn pack__Property(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::Property]) {
    bbp_rt::goose_assert(pack_bounded__Property(out, rows, 9223372036854775807i64), 12);
}

pub fn pack_bounded__Property(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::Property], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn pack__SourceRange(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::SourceRange]) {
    bbp_rt::goose_assert(pack_bounded__SourceRange(out, rows, 9223372036854775807i64), 12);
}

pub fn pack_bounded__SourceRange(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::SourceRange], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn pack__Binding(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::snapshot::Binding]) {
    bbp_rt::goose_assert(pack_bounded__Binding(out, rows, 9223372036854775807i64), 12);
}

pub fn pack_bounded__Binding(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::snapshot::Binding], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn pack__Str(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::Str]) {
    bbp_rt::goose_assert(pack_bounded__Str(out, rows, 9223372036854775807i64), 12);
}

pub fn pack_bounded__Str(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::Str], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn pack__Shape(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::Shape]) {
    bbp_rt::goose_assert(pack_bounded__Shape(out, rows, 9223372036854775807i64), 12);
}

pub fn pack_bounded__Shape(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::Shape], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn pack__Pair(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::Pair]) {
    bbp_rt::goose_assert(pack_bounded__Pair(out, rows, 9223372036854775807i64), 12);
}

pub fn pack_bounded__Pair(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::Pair], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn pack__KeySlot(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::KeySlot]) {
    bbp_rt::goose_assert(pack_bounded__KeySlot(out, rows, 9223372036854775807i64), 12);
}

pub fn pack_bounded__KeySlot(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::KeySlot], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn pack__Cont(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::continuations::Cont]) {
    bbp_rt::goose_assert(pack_bounded__Cont(out, rows, 9223372036854775807i64), 12);
}

pub fn pack_bounded__Cont(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::continuations::Cont], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn pack__Site(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::Site]) {
    bbp_rt::goose_assert(pack_bounded__Site(out, rows, 9223372036854775807i64), 12);
}

pub fn pack_bounded__Site(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::Site], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn pack__SiteSource(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::SiteSource]) {
    bbp_rt::goose_assert(pack_bounded__SiteSource(out, rows, 9223372036854775807i64), 12);
}

pub fn pack_bounded__SiteSource(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::SiteSource], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn pack__Pattern(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::program::Pattern]) {
    bbp_rt::goose_assert(pack_bounded__Pattern(out, rows, 9223372036854775807i64), 12);
}

pub fn pack_bounded__Pattern(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::program::Pattern], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn pack__PatternOp(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::program::PatternOp]) {
    bbp_rt::goose_assert(pack_bounded__PatternOp(out, rows, 9223372036854775807i64), 12);
}

pub fn pack_bounded__PatternOp(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::program::PatternOp], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn pack__Location(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::Location]) {
    bbp_rt::goose_assert(pack_bounded__Location(out, rows, 9223372036854775807i64), 12);
}

pub fn pack_bounded__Location(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::Location], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn indexed_bodies(c: &mut crate::source_vm::Code, total: i64) -> bool {
    let mut site: i64 = 0i64;
    let mut pattern: i64 = 0i64;
    let mut start: i64 = 0i64;
    {
        let mut _fi0: usize = 0;
        while _fi0 < (c.functions).len() {
            let _cur1 = _fi0; _fi0 += 1;
            let f: crate::source_vm::Function = (c.functions)[_cur1];
            let id: i64 = _cur1 as i64;
            if ((((f.start) as i64) != start) || (((f.count) as i64) > (total).wrapping_sub(start))) {
                return false;
            }
            start = (start).wrapping_add(((f.count) as i64));
            if (((site >= ((c.sites).len() as i64)) || (((c.sites[(site) as usize].op) as i64) >= start)) && ((pattern >= ((c.patterns).len() as i64)) || (((c.patterns[(pattern) as usize].op) as i64) >= start))) {
                continue;
            }
            let mut base: i64 = ((c.ins).len() as i64);
            while ((site < ((c.sites).len() as i64)) && (((c.sites[(site) as usize].op) as i64) < start)) {
                { let _ix2 = (site) as usize; let _rhs3 = (((base).wrapping_add((((c.sites[(site) as usize].op).wrapping_sub(f.start)) as i64))) as u32); c.sites[_ix2].op = _rhs3; }
                site = (site).wrapping_add(1i64);
            }
            while ((pattern < ((c.patterns).len() as i64)) && (((c.patterns[(pattern) as usize].op) as i64) < start)) {
                { let _ix4 = (pattern) as usize; let _rhs5 = (((base).wrapping_add((((c.patterns[(pattern) as usize].op).wrapping_sub(f.start)) as i64))) as u32); c.patterns[_ix4].op = _rhs5; }
                pattern = (pattern).wrapping_add(1i64);
            }
            if !(crate::service_code::thaw(c, id)) {
                return false;
            }
        }
    }
    while (pattern < ((c.patterns).len() as i64)) {
        if ((((c.patterns[(pattern) as usize].op) as i64) != total) || c.patterns[(pattern) as usize].literal) {
            return false;
        }
        { let _ix6 = (pattern) as usize; let _rhs7 = ((((c.ins).len() as i64)) as u32); c.patterns[_ix6].op = _rhs7; }
        pattern = (pattern).wrapping_add(1i64);
    }
    return ((start == total) && (site == ((c.sites).len() as i64)));
}

pub fn pack_bounded__Header_2(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::application_fork::Header], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn pack_bounded__Body(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::application_fork::Body], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn pack_bounded__TemplateSite(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::templates::TemplateSite], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn pack_bounded__Op(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::Op], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn pack_bounded__ArrayFill(out: &mut bbp_rt::ArenaVec<u8>, rows: &[crate::source_vm::ArrayFill], cap: i64) -> bool {
    if (((rows).len() as i64) == 0i64) {
        return true;
    }
    let mut batch: i64 = crate::gs_std_std::max__i64(1i64, (65536i64 / (((bbp_rt::bytes_of(&(rows)[..])).len() as i64) / ((rows).len() as i64))));
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut next: i64 = crate::gs_std_std::min__i64((i).wrapping_add(batch), ((rows).len() as i64));
        let mut data: bbp_rt::ArenaVec<u8> = bbp_rt::to_bytes(&(&(rows)[(i) as usize..(next) as usize])[..]);
        if ((((data).len() as i64)).wrapping_add(4i64) > (cap).wrapping_sub(((out).len() as i64))) {
            return false;
        }
        { let _a0 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
        (out).append_slice(&(&(data)[..])[..]);
        i = next;
    }
    return true;
}

pub fn read__Header(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::application_fork::Header>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::application_fork::Header>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__Body(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::application_fork::Body>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::application_fork::Body>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__TemplateSite(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::templates::TemplateSite>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::templates::TemplateSite>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__u8(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<u8>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<u8>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__Function(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::Function>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::Function>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__Value(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::value::Value>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::value::Value>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__u32(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<u32>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<u32>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__Op(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::Op>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::Op>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__u16(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<u16>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<u16>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__Node(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::Node>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::Node>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__NodeExtra(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::NodeExtra>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::NodeExtra>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__ArrayFill(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::ArrayFill>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::ArrayFill>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__Property(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::Property>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::Property>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__SourceRange(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::SourceRange>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::SourceRange>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__Binding(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::snapshot::Binding>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::snapshot::Binding>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__Str(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::Str>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::Str>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__Shape(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::Shape>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::Shape>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__Pair(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::Pair>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::Pair>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__KeySlot(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::KeySlot>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::KeySlot>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__Cont(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::continuations::Cont>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::continuations::Cont>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__Site(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::Site>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::Site>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__SiteSource(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::SiteSource>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::SiteSource>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__Pattern(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::program::Pattern>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::program::Pattern>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__PatternOp(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::program::PatternOp>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::program::PatternOp>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read__Location(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::Location>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::Location>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn install(image: &[u8], heap: &mut crate::source_vm::Heap, roots: &mut bbp_rt::ArenaVec<crate::snapshot::Binding>) -> bool {
    let mut at: i64 = 0i64;
    let mut headers: bbp_rt::ArenaVec<crate::snapshot::Header> = bbp_rt::ArenaVec::new();
    if !(read__Header_2(image, &mut at, 1i64, &mut headers, 0i64)) {
        return false;
    }
    let mut header: crate::snapshot::Header = headers[(0i64) as usize];
    if ((header.version != 20i64) || (header.allocator != 1i64)) {
        return false;
    }
    let mut n: [i64; 28] = header.ends;
    if !({ let _a0 = bbp_rt::idx_nobc(&(n)[..], (0i64) as usize); read__u8(image, &mut at, _a0, &mut heap.code.source_bytes, 0i64) }) {
        return false;
    }
    if (!({ let _a1 = bbp_rt::idx_nobc(&(n)[..], (1i64) as usize); read__Function(image, &mut at, _a1, &mut heap.code.functions, 0i64) }) || !({ let _a2 = bbp_rt::idx_nobc(&(n)[..], (1i64) as usize); read__u32(image, &mut at, _a2, &mut heap.code.heights, 0i64) })) {
        return false;
    }
    if !({ let _a3 = bbp_rt::idx_nobc(&(n)[..], (2i64) as usize); read__Value(image, &mut at, _a3, &mut heap.code.constants, 0i64) }) {
        return false;
    }
    if !({ let _a4 = bbp_rt::idx_nobc(&(n)[..], (3i64) as usize); read__u32(image, &mut at, _a4, &mut heap.code.children, 0i64) }) {
        return false;
    }
    if !({ let _a5 = bbp_rt::idx_nobc(&(n)[..], (1i64) as usize); read__u32(image, &mut at, _a5, &mut heap.code.cold, 0i64) }) {
        return false;
    }
    { let _rn6 = (((heap.code.functions).len() as i64)) as usize; let _rv7 = crate::source_vm::SpanMeta { offset: 0u32, base: 0u32, }; (heap.code.span_meta).resize_with_val(_rn6, _rv7) };
    let (mut size, mut ok) = crate::gs_std_binary::read_u32le(image, at);
    if ((!(ok) || (((size) as i64) > ((((image).len() as i64)).wrapping_sub(at)).wrapping_sub(4i64))) || (((image).len() as i64) > 4294967295i64)) {
        return false;
    }
    at = (at).wrapping_add(4i64);
    for i in 0i64..(((heap.code.cold).len() as i64)) {
        if (bbp_rt::idx_nobc(&(heap.code.cold)[..], (i) as usize) >= size) {
            return false;
        }
        heap.code.cold[(i) as usize] = (heap.code.cold[(i) as usize]).wrapping_add(1u32);
    }
    if !bbp_rt::externs::bbp_share_code_image_slice(image, at, size as i64, &mut heap.code.image) {
        (heap.code.image).push(0u8);
        (heap.code.image).append_slice(&(&(image)[(at) as usize..((at).wrapping_add(((size) as i64))) as usize])[..]);
    }
    at = (at).wrapping_add(((size) as i64));
    if !({ let _a8 = bbp_rt::idx_nobc(&(n)[..], (5i64) as usize); read__u16(image, &mut at, _a8, &mut heap.code.units, 0i64) }) {
        return false;
    }
    if ((((header.extras < 0i64) || (header.extras > bbp_rt::idx_nobc(&(n)[..], (6i64) as usize))) || !({ let _a9 = bbp_rt::idx_nobc(&(n)[..], (6i64) as usize); read__Node(image, &mut at, _a9, &mut heap.nodes, 0i64) })) || !({ let _a10 = header.extras; read__NodeExtra(image, &mut at, _a10, &mut heap.extras, 0i64) })) {
        return false;
    }
    let mut extended: i64 = 0i64;
    for (_i11, &row) in (heap.nodes)[..].iter().enumerate() {
        let i: i64 = _i11 as i64;
        if !({ let _a12: crate::source_vm::Node = *(&row); crate::snapshot::storage_fits(&_a12, &(heap.extras)[..], i, &(n)[..]) }) {
            return false;
        }
        if crate::source_vm::extended(&row) {
            extended = (extended).wrapping_add(1i64);
        }
    }
    if (extended != ((heap.extras).len() as i64)) {
        return false;
    }
    if !({ let _a13 = bbp_rt::idx_nobc(&(n)[..], (7i64) as usize); read__Value(image, &mut at, _a13, &mut heap.values, 0i64) }) {
        return false;
    }
    if !({ let _a14 = bbp_rt::idx_nobc(&(n)[..], (8i64) as usize); read__Property(image, &mut at, _a14, &mut heap.properties, 0i64) }) {
        return false;
    }
    if !({ let _a15 = bbp_rt::idx_nobc(&(n)[..], (9i64) as usize); read__u16(image, &mut at, _a15, &mut heap.units, 0i64) }) {
        return false;
    }
    if !({ let _a16 = bbp_rt::idx_nobc(&(n)[..], (10i64) as usize); read__Value(image, &mut at, _a16, &mut heap.constants, 0i64) }) {
        return false;
    }
    if !({ let _a17 = bbp_rt::idx_nobc(&(n)[..], (11i64) as usize); read__u8(image, &mut at, _a17, &mut heap.source_bytes, 0i64) }) {
        return false;
    }
    if !({ let _a18 = bbp_rt::idx_nobc(&(n)[..], (12i64) as usize); read__SourceRange(image, &mut at, _a18, &mut heap.source_ranges, 0i64) }) {
        return false;
    }
    if !({ let _a19 = bbp_rt::idx_nobc(&(n)[..], (13i64) as usize); read__Binding(image, &mut at, _a19, roots, 0i64) }) {
        return false;
    }
    if !({ let _a20 = bbp_rt::idx_nobc(&(n)[..], (14i64) as usize); read__Str(image, &mut at, _a20, &mut heap.code.strings, 0i64) }) {
        return false;
    }
    if !({ let _a21 = bbp_rt::idx_nobc(&(n)[..], (15i64) as usize); read__Str(image, &mut at, _a21, &mut heap.strings, 0i64) }) {
        return false;
    }
    if !({ let _a22 = bbp_rt::idx_nobc(&(n)[..], (16i64) as usize); read__u8(image, &mut at, _a22, &mut heap.latin1, 0i64) }) {
        return false;
    }
    if !({ let _a23 = bbp_rt::idx_nobc(&(n)[..], (17i64) as usize); read__Shape(image, &mut at, _a23, &mut heap.shapes, 0i64) }) {
        return false;
    }
    if !({ let _a24 = bbp_rt::idx_nobc(&(n)[..], (18i64) as usize); read__Pair(image, &mut at, _a24, &mut heap.accessors, 0i64) }) {
        return false;
    }
    if !({ let _a25 = bbp_rt::idx_nobc(&(n)[..], (19i64) as usize); read__KeySlot(image, &mut at, _a25, &mut heap.keys, 0i64) }) {
        return false;
    }
    if !({ let _a26 = bbp_rt::idx_nobc(&(n)[..], (20i64) as usize); read__Cont(image, &mut at, _a26, &mut heap.conts, 0i64) }) {
        return false;
    }
    if !({ let _a27 = bbp_rt::idx_nobc(&(n)[..], (21i64) as usize); read__Site(image, &mut at, _a27, &mut heap.code.sites, 0i64) }) {
        return false;
    }
    if !({ let _a28 = bbp_rt::idx_nobc(&(n)[..], (22i64) as usize); read__SiteSource(image, &mut at, _a28, &mut heap.code.site_sources, 0i64) }) {
        return false;
    }
    if !({ let _a29 = bbp_rt::idx_nobc(&(n)[..], (23i64) as usize); read__u8(image, &mut at, _a29, &mut heap.code.site_records, 0i64) }) {
        return false;
    }
    if !({ let _a30 = bbp_rt::idx_nobc(&(n)[..], (24i64) as usize); read__Pattern(image, &mut at, _a30, &mut heap.code.patterns, 0i64) }) {
        return false;
    }
    if !({ let _a31 = bbp_rt::idx_nobc(&(n)[..], (25i64) as usize); read__PatternOp(image, &mut at, _a31, &mut heap.code.pattern_ops, 0i64) }) {
        return false;
    }
    if (!({ let _a32 = bbp_rt::idx_nobc(&(n)[..], (26i64) as usize); read__u8(image, &mut at, _a32, &mut heap.buffer_data, 0i64) }) || (header.buffer_end < ((heap.buffer_data).len() as i64))) {
        return false;
    }
    if !({ let _a33 = bbp_rt::idx_nobc(&(n)[..], (27i64) as usize); read__Location(image, &mut at, _a33, &mut heap.locations, 0i64) }) {
        return false;
    }
    if ((at != ((image).len() as i64)) || !({ let _a34 = bbp_rt::idx_nobc(&(n)[..], (4i64) as usize); indexed_bodies(&mut heap.code, _a34) })) {
        return false;
    }
    heap.code.decoded = ((heap.code.functions).len() as i64);
    heap.code.valid = true;
    let mut id: i64 = crate::source_vm::reserve_identity();
    while ((id == header.base) || (id == header.checkpoint)) {
        id = crate::source_vm::reserve_identity();
    }
    { let _a35: crate::snapshot::Header = *(&header); crate::snapshot::state(&_a35, id, heap, false) };
    heap.interned = crate::snapshot::interned(&*(heap));
    return true;
}

pub fn read__Header_2(data: &[u8], at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::snapshot::Header>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(data, (*at));
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((((data).len() as i64)).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::snapshot::Header>(&(&(data)[((*at)) as usize..(((*at)).wrapping_add(((size) as i64))) as usize])[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

