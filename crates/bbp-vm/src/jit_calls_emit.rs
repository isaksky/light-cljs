// Emitted from crates/big-boy-pants-js/src/jit_calls_emit.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Exit {
    pub at: i64,
    pub condition: i64,
}
unsafe impl bbp_rt::Pod for Exit {}
impl Default for Exit {
    fn default() -> Self {
        Self {
            at: 0i64,
            condition: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct FrameWrite {
    pub row: i64,
    pub index: i64,
    pub operand: bool,
}
unsafe impl bbp_rt::Pod for FrameWrite {}
impl Default for FrameWrite {
    fn default() -> Self {
        Self {
            row: 0i64,
            index: 0i64,
            operand: false,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Emitter {
    pub arm: bool,
    pub bytes: bbp_rt::ArenaVec<u8>,
    pub exits: bbp_rt::ArenaVec<Exit>,
    pub locals: i64,
    pub depth: i64,
    pub writes: bbp_rt::InlineVec<FrameWrite, 128>,
    pub uses: [u16; 128],
    pub last_slot: i64,
    pub last_begin: i64,
    pub last_end: i64,
}
impl Default for Emitter {
    fn default() -> Self {
        Self {
            arm: false,
            bytes: bbp_rt::ArenaVec::new(),
            exits: bbp_rt::ArenaVec::new(),
            locals: 0i64,
            depth: 0i64,
            writes: bbp_rt::InlineVec::new(),
            uses: [0u16; 128i64 as usize],
            last_slot: (((-(1i64))) as i64),
            last_begin: (((-(1i64))) as i64),
            last_end: (((-(1i64))) as i64),
        }
    }
}

pub const capture_base: i64 = 127i64;
pub const frame_start: i64 = 2i64;
pub const layout__Size: i64 = 48i64;
pub const layout__Kind: i64 = 0i64;
pub const layout__Flags: i64 = 1i64;
pub const layout__ParentRow: i64 = 4i64;
pub const layout__Shape: i64 = 8i64;
pub const layout__Function: i64 = 16i64;
pub const layout__Length: i64 = 20i64;
pub const layout__Start: i64 = 24i64;
pub const layout__Count: i64 = 28i64;
pub const layout__Keys: i64 = 12i64;
pub const layout__KeyCount: i64 = 8i64;
pub const layout__Value: i64 = 32i64;
pub const layout__Namespace: i64 = 40i64;
pub const layout__PropertySize: i64 = 24i64;

pub fn layout_ok() -> bool {
    let mut pair: crate::source_vm::Node = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), };
    let mut extras: bbp_rt::ArenaVec<crate::source_vm::NodeExtra> = bbp_rt::ArenaVec::new();
    { let _a0 = crate::source_vm::object_link(43981i64); let _a1 = crate::source_vm::object_link(4660i64); crate::source_vm::write_links(&mut pair, &mut extras, 0i64, _a0, _a1, 0u32) };
    if (!(crate::source_vm::packed_pair(&pair)) || !(u32_at(bbp_rt::bytes_of(&([pair])[..]), 4i64, 305441741u32))) {
        return false;
    }
    let mut row: crate::source_vm::Node = crate::source_vm::with_parent(crate::source_vm::Node { kind: 3i8, flags: 5u8, small: 99u8, tail: 0u8, link: 0u32, shape_or_count: 77u32, keys: 44u32, function: 11u32, length: 144u32, start: 22u32, count: 33u32, value: crate::value::object(55i64), namespace_value: crate::value::string_value(66i64), }, crate::source_vm::object_link(88i64));
    let mut property: [crate::source_vm::Property; 1] = [crate::source_vm::Property { key: row.namespace_value, value: row.value, attrs: 0u8, }];
    let (mut key, mut key_ok) = crate::gs_std_binary::read_u64le(bbp_rt::bytes_of(&(property)[..]), 0i64);
    let (mut data, mut data_ok) = crate::gs_std_binary::read_u64le(bbp_rt::bytes_of(&(property)[..]), 8i64);
    if (((((((bbp_rt::bytes_of(&(property)[..])).len() as i64) != 24i64) || !(key_ok)) || !(data_ok)) || (key != row.namespace_value.word)) || (data != row.value.word)) {
        return false;
    }
    let mut probe: [crate::source_vm::Node; 1] = [row];
    let mut zero: [crate::source_vm::Node; 1] = [crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }];
    let b: &[u8] = bbp_rt::bytes_of(&(probe)[..]);
    if ((((b).len() as i64) != 48i64) || (((bbp_rt::bytes_of(&([row.value])[..])).len() as i64) != 8i64)) {
        return false;
    }
    let (mut value, mut ok) = crate::gs_std_binary::read_u64le(b, 32i64);
    let (mut ns, mut valid) = crate::gs_std_binary::read_u64le(b, 40i64);
    return (((((((((((((((((ok && valid) && (value == row.value.word)) && (ns == row.namespace_value.word)) && (bbp_rt::idx_nobc(&(b)[..], (0i64) as usize) == 3u8)) && (bbp_rt::idx_nobc(&(b)[..], (1i64) as usize) == row.flags)) && (bbp_rt::bytes_of(&(zero)[..])[(1i64) as usize] == 0u8)) && { let _a2 = row.function; u32_at(b, 16i64, _a2) }) && { let _a3 = row.start; u32_at(b, 24i64, _a3) }) && { let _a4 = row.count; u32_at(b, 28i64, _a4) }) && { let _a5 = row.keys; u32_at(b, 12i64, _a5) }) && { let _a6 = crate::source_vm::key_count(&row); u32_at(b, 8i64, _a6) }) && { let _a7 = row.length; u32_at(b, 20i64, _a7) }) && { let _a8 = row.shape_or_count; u32_at(b, 8i64, _a8) }) && ((bbp_rt::idx_nobc(&(b)[..], (1i64) as usize) & 48u8) == 32u8)) && u32_at(b, 4i64, 88u32)) && ((bbp_rt::bytes_of(&(zero)[..])[(1i64) as usize] & 48u8) == 0u8)) && (crate::source_vm::inline_slots__i64(0i64) == 4i64));
}

pub fn u32_at(b: &[u8], at: i64, expected: u32) -> bool {
    let (mut v, mut ok) = crate::gs_std_binary::read_u32le(b, at);
    return (ok && (v == expected));
}

pub fn lower(e: &mut Emitter, p: &crate::jit_calls_plan::Plan, capacity: i64) -> bool {
    if ((e.locals == 0i64) && (p.result < 0i64)) {
        return false;
    }
    if (p.result >= 0i64) {
        e.uses[(p.result) as usize] = (e.uses[(p.result) as usize]).wrapping_add(1u16);
    }
    for &w in (e.writes)[..].iter() {
        e.uses[(w.row) as usize] = (e.uses[(w.row) as usize]).wrapping_add(1u16);
    }
    for &op in (p.code)[..].iter() {
        if (op.left >= 0i64) {
            e.uses[(op.left) as usize] = (e.uses[(op.left) as usize]).wrapping_add(1u16);
        }
        if ((((op.action == crate::jit_calls_plan::Action::Indexed) || (op.action == crate::jit_calls_plan::Action::Identical)) || (op.action == crate::jit_calls_plan::Action::Arithmetic)) || (op.action == crate::jit_calls_plan::Action::Compare)) {
            e.uses[(op.right) as usize] = (e.uses[(op.right) as usize]).wrapping_add(1u16);
        }
    }
    if e.arm {
        crate::jit_arm64::emit(&mut e.bytes, 3573752927i64);
    } else {
        (e.bytes).append_slice(&(&(crate::jit_x64::endbr64)[..])[..]);
    }
    for i in 0i64..((e.locals).wrapping_add(e.depth)) {
        if (e.uses[((2i64).wrapping_add(i)) as usize] > 0u16) {
            { let _a0 = if (i < e.locals) {
                i
            } else { (i).wrapping_sub(e.locals) }; let _a1 = (i >= e.locals); frame_move(e, _a0, _a1, false) };
            { let _a2 = (2i64).wrapping_add(i); save(e, _a2) };
        }
    }
    {
        let mut _fi3: usize = 0;
        while _fi3 < (p.code).len() {
            let _cur4 = _fi3; _fi3 += 1;
            let op: crate::jit_calls_plan::Step = (p.code)[_cur4];
            if (((e.bytes).len() as i64) > capacity) {
                return false;
            }
            match op.action {
                crate::jit_calls_plan::Action::Literal => if (e.uses[(op.out) as usize] > 0u16) {
                    { let _a5 = op.word; immediate(e, _a5, false) };
                    { let _a6 = op.out; save(e, _a6) };
                },
                crate::jit_calls_plan::Action::Constant => {
                    if (e.uses[(op.out) as usize] == 0u16) {
                        continue;
                    }
                    if (op.index > 268435455i64) {
                        return false;
                    }
                    if e.arm {
                        { let _a7 = ((op.index) as u64); arm_constant(&mut e.bytes, 9i64, _a7) };
                        crate::jit_arm64::emit(&mut e.bytes, 4167661673i64);
                    } else {
                        (e.bytes).append_slice(&(&[72u8, 139u8, 129u8])[..]);
                        { let _a8 = (((op.index).wrapping_mul(8i64)) as u32); crate::gs_std_binary::write_u32le(&mut e.bytes, _a8) };
                    }
                    { let _a9 = op.out; save(e, _a9) };
                },
                crate::jit_calls_plan::Action::CheckWord => {
                    { let _a10 = op.left; load(e, _a10, false) };
                    { let _a11 = op.word; immediate(e, _a11, true) };
                    compare(e);
                    exit_if(e, 1i64);
                },
                crate::jit_calls_plan::Action::CheckReference => {
                    { let _a12 = op.left; load(e, _a12, false) };
                    { let _a13 = op.index; node_address(e, _a13) };
                },
                crate::jit_calls_plan::Action::CheckObject => {
                    { let _a14 = op.left; load(e, _a14, false) };
                    guard_object(e);
                },
                crate::jit_calls_plan::Action::CheckNumber => {
                    { let _a15 = op.left; load(e, _a15, false) };
                    guard_number(e);
                },
                crate::jit_calls_plan::Action::FunctionMember | crate::jit_calls_plan::Action::FunctionParent | crate::jit_calls_plan::Action::CheckCall | crate::jit_calls_plan::Action::CheckClosure | crate::jit_calls_plan::Action::Cell | crate::jit_calls_plan::Action::Capture | crate::jit_calls_plan::Action::Field | crate::jit_calls_plan::Action::Dictionary | crate::jit_calls_plan::Action::Parent | crate::jit_calls_plan::Action::PackedParent | crate::jit_calls_plan::Action::DefaultParent | crate::jit_calls_plan::Action::Absent | crate::jit_calls_plan::Action::Length | crate::jit_calls_plan::Action::Element | crate::jit_calls_plan::Action::Indexed => if !(read(e, op)) {
                    return false;
                },
                crate::jit_calls_plan::Action::Identical => {
                    { let _a16 = op.left; load(e, _a16, false) };
                    { let _a17 = op.right; load(e, _a17, true) };
                    compare(e);
                    set_if(e, 0i64);
                    { let _a18 = op.out; save(e, _a18) };
                },
                crate::jit_calls_plan::Action::IsNumber => {
                    { let _a19 = op.left; load(e, _a19, false) };
                    immediate(e, 18442240478377148416u64, true);
                    compare(e);
                    set_if(e, 3i64);
                    { let _a20 = op.out; save(e, _a20) };
                },
                crate::jit_calls_plan::Action::IsKind => {
                    { let _a21 = op.left; load(e, _a21, false) };
                    high(e);
                    { let _a22 = ((op.index) as u64); immediate(e, _a22, false) };
                    compare(e);
                    set_if(e, 0i64);
                    { let _a23 = op.out; save(e, _a23) };
                },
                crate::jit_calls_plan::Action::CheckKind => {
                    { let _a24 = op.left; load(e, _a24, false) };
                    high(e);
                    { let _a25 = op.index; check_u32(e, _a25, 1i64) };
                },
                crate::jit_calls_plan::Action::Nullish => {
                    { let _a26 = op.left; load(e, _a26, false) };
                    nullish(e);
                    { let _a27 = op.out; save(e, _a27) };
                },
                crate::jit_calls_plan::Action::Invert => {
                    { let _a28 = op.left; load(e, _a28, false) };
                    if e.arm {
                        crate::jit_arm64::emit(&mut e.bytes, 3527409961i64);
                    } else {
                        (e.bytes).append_slice(&(&[72u8, 131u8, 240u8, 1u8])[..]);
                    }
                    { let _a29 = op.out; save(e, _a29) };
                },
                crate::jit_calls_plan::Action::Arithmetic | crate::jit_calls_plan::Action::Compare => {
                    double_step(e, op);
                    { let _a30 = op.out; save(e, _a30) };
                },
            }
        }
    }
    { let _a31 = p.result; finish(e, _a31) };
    return (((e.bytes).len() as i64) <= capacity);
}

pub fn frame_move(e: &mut Emitter, index: i64, operand: bool, store: bool) {
    bbp_rt::goose_assert(((index >= 0i64) && (index < 128i64)), 437);
    if e.arm {
        let mut base: i64 = if operand {
            7i64
        } else { 6i64 };
        let mut code: i64 = if store {
            4177526793i64
        } else { 4181721097i64 };
        { let _a0 = ((code | (base).wrapping_shl((5i64) as u32)) | (index).wrapping_shl((10i64) as u32)); crate::jit_arm64::emit(&mut e.bytes, _a0) };
    } else {
        (e.bytes).append_slice(&(&[76u8, 139u8, 92u8, 36u8])[..]);
        { let _pv1 = if operand {
            16u8
        } else { 8u8 }; (e.bytes).push(_pv1) };
        (e.bytes).append_slice(&(&[73u8, if store {
                137u8
            } else { 139u8 }, 131u8])[..]);
        { let _a2 = (((index).wrapping_mul(8i64)) as u32); crate::gs_std_binary::write_u32le(&mut e.bytes, _a2) };
    }
}

pub fn save(e: &mut Emitter, slot: i64) {
    bbp_rt::goose_assert(((slot >= 0i64) && (slot < 128i64)), 106);
    e.last_slot = slot;
    e.last_begin = ((e.bytes).len() as i64);
    if e.arm {
        { let _a0 = (4177526793i64 | (slot).wrapping_shl((10i64) as u32)); crate::jit_arm64::emit(&mut e.bytes, _a0) };
    } else {
        (e.bytes).append_slice(&(&[72u8, 137u8, 135u8])[..]);
        { let _a1 = (((slot).wrapping_mul(8i64)) as u32); crate::gs_std_binary::write_u32le(&mut e.bytes, _a1) };
    }
    e.last_end = ((e.bytes).len() as i64);
}

pub fn immediate(e: &mut Emitter, word: u64, second: bool) {
    if e.arm {
        { let _a0 = if second {
            10i64
        } else { 9i64 }; arm_constant(&mut e.bytes, _a0, word) };
    } else {
        if second {
            (e.bytes).append_slice(&(&[73u8, 186u8])[..]);
        } else {
            (e.bytes).append_slice(&(&[72u8, 184u8])[..]);
        }
        crate::gs_std_binary::write_u64le(&mut e.bytes, word);
    }
}

pub fn arm_constant(out: &mut bbp_rt::ArenaVec<u8>, reg: i64, value: u64) {
    let mut first: bool = true;
    for i in 0i64..(4i64) {
        let mut part: i64 = ((((value).wrapping_shr(((16i64).wrapping_mul(i)) as u32) & 65535u64)) as i64);
        if ((part == 0i64) && ((i < 3i64) || !(first))) {
            continue;
        }
        let mut op: i64 = if first {
            3531603968i64
        } else { 4068474880i64 };
        { let _a0 = (((op | (i).wrapping_shl((21i64) as u32)) | (part).wrapping_shl((5i64) as u32)) | reg); crate::jit_arm64::emit(out, _a0) };
        first = false;
    }
}

pub fn load(e: &mut Emitter, slot: i64, second: bool) {
    bbp_rt::goose_assert(((slot >= 0i64) && (slot < 128i64)), 91);
    if ((!(second) && (slot == e.last_slot)) && (e.last_end == ((e.bytes).len() as i64))) {
        if (bbp_rt::idx_nobc(&(e.uses)[..], (slot) as usize) == 1u16) {
            { let _rn0 = (e.last_begin) as usize; (e.bytes).truncate_checked(_rn0) };
        }
        e.last_slot = -1i64;
        return;
    }
    if e.arm {
        { let _a1 = ((4181721088i64 | (slot).wrapping_shl((10i64) as u32)) | if second {
            10i64
        } else { 9i64 }); crate::jit_arm64::emit(&mut e.bytes, _a1) };
    } else {
        if second {
            (e.bytes).append_slice(&(&[76u8, 139u8, 151u8])[..]);
        } else {
            (e.bytes).append_slice(&(&[72u8, 139u8, 135u8])[..]);
        }
        { let _a2 = (((slot).wrapping_mul(8i64)) as u32); crate::gs_std_binary::write_u32le(&mut e.bytes, _a2) };
    }
}

pub fn compare(e: &mut Emitter) {
    if e.arm {
        crate::jit_arm64::emit(&mut e.bytes, 3943301439i64);
    } else {
        (e.bytes).append_slice(&(&[76u8, 57u8, 208u8])[..]);
    }
}

pub fn exit_if(e: &mut Emitter, condition: i64) {
    if e.arm {
        { let _pv0 = Exit { at: ((e.bytes).len() as i64), condition: condition, }; (e.exits).push(_pv0) };
        crate::jit_arm64::emit(&mut e.bytes, 1409286144i64);
    } else {
        let mut cc: u8 = match condition {
            0i64 => 132u8,
            1i64 => 133u8,
            3i64 => 130u8,
            2i64 => 131u8,
            9i64 => 134u8,
            _ => {
                bbp_rt::goose_abort(&(b"invalid call exit condition" as &[u8])[..]);
            },
        };
        let mut pos: i64 = crate::jit_x64::branch(&mut e.bytes, cc);
        { let _pv1 = Exit { at: pos, condition: 0i64, }; (e.exits).push(_pv1) };
    }
}

pub fn node_address(e: &mut Emitter, kind: i64) {
    guard_object(e);
    if e.arm {
        crate::jit_arm64::emit(&mut e.bytes, 705233897i64);
        crate::jit_arm64::emit(&mut e.bytes, 3942908223i64);
    } else {
        (e.bytes).append_slice(&(&[137u8, 192u8, 76u8, 57u8, 192u8])[..]);
    }
    exit_if(e, 2i64);
    if e.arm {
        arm_constant(&mut e.bytes, 10i64, 48u64);
        crate::jit_arm64::emit(&mut e.bytes, 2601125161i64);
    } else {
        (e.bytes).append_slice(&(&[72u8, 107u8, 192u8, 48u8, 72u8, 1u8, 240u8])[..]);
    }
    check_byte(e, 0i64, kind);
}

pub fn guard_object(e: &mut Emitter) {
    high(e);
    check_u32(e, 4293918728i64, 1i64);
}

pub fn high(e: &mut Emitter) {
    if e.arm {
        crate::jit_arm64::emit(&mut e.bytes, 3546348842i64);
    } else {
        (e.bytes).append_slice(&(&[73u8, 137u8, 194u8, 73u8, 193u8, 234u8, 32u8])[..]);
    }
}

pub fn check_u32(e: &mut Emitter, n: i64, fail: i64) {
    if e.arm {
        if (n < 4096i64) {
            { let _a0 = (1895825759i64 | (n).wrapping_shl((10i64) as u32)); crate::jit_arm64::emit(&mut e.bytes, _a0) };
        } else {
            { let _a1 = ((n) as u64); arm_constant(&mut e.bytes, 11i64, _a1) };
            crate::jit_arm64::emit(&mut e.bytes, 1795883359i64);
        }
    } else {
        (e.bytes).append_slice(&(&[65u8, 129u8, 250u8])[..]);
        { let _a2 = ((n) as u32); crate::gs_std_binary::write_u32le(&mut e.bytes, _a2) };
    }
    exit_if(e, fail);
}

pub fn check_byte(e: &mut Emitter, at: i64, value: i64) {
    if e.arm {
        { let _a0 = (960495914i64 | (at).wrapping_shl((10i64) as u32)); crate::jit_arm64::emit(&mut e.bytes, _a0) };
    } else {
        (e.bytes).append_slice(&(&[68u8, 15u8, 182u8, 80u8, ((at) as u8)])[..]);
    }
    check_u32(e, value, 1i64);
}

pub fn guard_number(e: &mut Emitter) {
    immediate(e, 18442240478377148416u64, true);
    compare(e);
    exit_if(e, 2i64);
}

pub fn read(e: &mut Emitter, mut op: crate::jit_calls_plan::Step) -> bool {
    if (((e.locals > 0i64) && (op.action == crate::jit_calls_plan::Action::Capture)) && (op.left == 0i64)) {
        if (op.index >= 4096i64) {
            return false;
        }
        load(e, 127i64, false);
        { let _a0 = op.index; indexed_value(e, _a0) };
        check_visible(e);
        { let _a1 = op.out; save(e, _a1) };
        return true;
    }
    { let _a2 = op.left; load(e, _a2, false) };
    match op.action {
        crate::jit_calls_plan::Action::FunctionParent => {
            node_address(e, 2i64);
            check_flags(e, 49u8, 0u8);
            { let _a3 = op.index; check_field(e, 8i64, _a3, 1i64) };
            { let _a4 = op.right; check_field(e, 16i64, _a4, 1i64) };
            { let _a5 = crate::value::object(crate::realm::function_prototype_row()).word; immediate(e, _a5, false) };
        },
        crate::jit_calls_plan::Action::FunctionMember => {
            if (op.right >= 4096i64) {
                return false;
            }
            node_address(e, 4i64);
            check_flags(e, 1u8, 0u8);
            { let _a6 = op.index; check_field(e, 8i64, _a6, 1i64) };
            { let _a7 = op.right; slot_value(e, 12i64, _a7) };
        },
        crate::jit_calls_plan::Action::CheckCall => {
            node_address(e, 4i64);
            { let _a8 = ((crate::realm::code(crate::realm::Builtin::FunctionPrototypeCall)) as i64); check_field(e, 16i64, _a8, 1i64) };
            return true;
        },
        crate::jit_calls_plan::Action::CheckClosure => {
            if e.arm {
                crate::jit_arm64::emit(&mut e.bytes, 705233898i64);
            } else {
                (e.bytes).append_slice(&(&[65u8, 137u8, 194u8])[..]);
            }
            if (op.right >= 0i64) {
                { let _a9 = op.right; check_u32(e, _a9, 1i64) };
            } else if (op.word > 0u64) {
                { let _a10 = ((op.word) as i64); check_u32(e, _a10, 3i64) };
            }
            node_address(e, 2i64);
            { let _a11 = op.index; check_field(e, 16i64, _a11, 1i64) };
            return true;
        },
        crate::jit_calls_plan::Action::Capture => {
            if (op.index >= 4096i64) {
                return false;
            }
            node_address(e, 2i64);
            { let _a12 = op.index; check_field(e, 28i64, _a12, 9i64) };
            { let _a13 = op.index; slot_value(e, 24i64, _a13) };
        },
        crate::jit_calls_plan::Action::Cell => {
            node_address(e, 3i64);
            check_flags(e, 1u8, 1u8);
            inline_value(e, 32i64);
        },
        crate::jit_calls_plan::Action::Length => {
            node_address(e, 1i64);
            load_u32(e, 20i64);
            if e.arm {
                crate::jit_arm64::operation(&mut e.bytes, 509804544i64, 0i64, 9i64, 0i64);
                crate::jit_arm64::operation(&mut e.bytes, 2657484800i64, 9i64, 0i64, 0i64);
            } else {
                (e.bytes).append_slice(&(&[
                    242u8, 72u8, 15u8, 42u8, 192u8, 102u8, 72u8, 15u8, 126u8, 192u8
                ])[..]);
            }
        },
        crate::jit_calls_plan::Action::Element | crate::jit_calls_plan::Action::Indexed => {
            node_address(e, 1i64);
            check_flags(e, 53u8, 0u8);
            check_field(e, 16i64, 0i64, 1i64);
            if (op.action == crate::jit_calls_plan::Action::Indexed) {
                { let _a14 = op.right; indexed_element(e, _a14) };
            } else {
                { let _a15 = op.index; check_field(e, 28i64, _a15, 9i64) };
                { let _a16 = op.index; check_field(e, 20i64, _a16, 9i64) };
                { let _a17 = op.index; slot_value(e, 24i64, _a17) };
            }
        },
        crate::jit_calls_plan::Action::Dictionary => {
            if (((e.locals == 0i64) || (op.index >= 4096i64)) || (op.right > 268435455i64)) {
                return false;
            }
            { let _a18 = op.index; let _a19 = op.right; dictionary_value(e, _a18, _a19) };
        },
        crate::jit_calls_plan::Action::Field | crate::jit_calls_plan::Action::Parent | crate::jit_calls_plan::Action::PackedParent | crate::jit_calls_plan::Action::DefaultParent | crate::jit_calls_plan::Action::Absent => {
            node_address(e, 0i64);
            if (op.action == crate::jit_calls_plan::Action::Field) {
                check_flags(e, 9u8, 0u8);
            } else if (op.action == crate::jit_calls_plan::Action::PackedParent) {
                check_flags(e, 185u8, 176u8);
            } else {
                let mut tag: u8 = if (op.action == crate::jit_calls_plan::Action::Absent) {
                    16u8
                } else if (op.action == crate::jit_calls_plan::Action::Parent) {
                    32u8
                } else { 0u8 };
                check_flags(e, 57u8, tag);
            }
            { let _a20 = op.index; check_field(e, 8i64, _a20, 1i64) };
            if (op.action == crate::jit_calls_plan::Action::Absent) {
                { let _a21 = crate::value::js_undefined().word; immediate(e, _a21, false) };
            } else if (op.action == crate::jit_calls_plan::Action::DefaultParent) {
                { let _a22 = crate::value::object(crate::realm::object_prototype_row()).word; immediate(e, _a22, false) };
            } else if ((op.action == crate::jit_calls_plan::Action::Parent) || (op.action == crate::jit_calls_plan::Action::PackedParent)) {
                if (op.action == crate::jit_calls_plan::Action::Parent) {
                    load_u32(e, 4i64);
                } else if e.arm {
                    crate::jit_arm64::emit(&mut e.bytes, 2017476905i64);
                } else {
                    (e.bytes).append_slice(&(&[15u8, 183u8, 64u8, 4u8])[..]);
                }
                { let _a23 = crate::value::object(0i64).word; immediate(e, _a23, true) };
                if e.arm {
                    crate::jit_arm64::emit(&mut e.bytes, 2852782377i64);
                } else {
                    (e.bytes).append_slice(&(&[76u8, 9u8, 208u8])[..]);
                }
            } else if (op.right == 0i64) {
                inline_value(e, 32i64);
            } else if (op.right == 1i64) {
                inline_value(e, 40i64);
            } else if (op.right == 2i64) {
                inline_value(e, 16i64);
            } else if (op.right == 3i64) {
                inline_value(e, 24i64);
            } else if (op.right < 4096i64) {
                { let _a24 = (op.right).wrapping_sub(4i64); slot_value(e, 12i64, _a24) };
            } else {
                return false;
            }
        },
        _ => {
            return false;
        },
    }
    check_visible(e);
    { let _a25 = op.out; save(e, _a25) };
    return true;
}

pub fn indexed_value(e: &mut Emitter, offset: i64) {
    bbp_rt::goose_assert(((offset >= 0i64) && (offset < 4096i64)), 188);
    if e.arm {
        if (offset > 0i64) {
            { let _a0 = (2432696617i64 | (offset).wrapping_shl((10i64) as u32)); crate::jit_arm64::emit(&mut e.bytes, _a0) };
        }
        crate::jit_arm64::emit(&mut e.bytes, 3942973759i64);
    } else {
        if (offset > 0i64) {
            (e.bytes).append_slice(&(&[72u8, 5u8])[..]);
            { let _a1 = ((offset) as u32); crate::gs_std_binary::write_u32le(&mut e.bytes, _a1) };
        }
        (e.bytes).append_slice(&(&[76u8, 57u8, 200u8])[..]);
    }
    exit_if(e, 2i64);
    if e.arm {
        crate::jit_arm64::emit(&mut e.bytes, 4167661641i64);
    } else {
        (e.bytes).append_slice(&(&[72u8, 139u8, 4u8, 194u8])[..]);
    }
}

pub fn check_visible(e: &mut Emitter) {
    high(e);
    check_u32(e, 4293918721i64, 0i64);
    check_u32(e, 4293918722i64, 0i64);
}

pub fn check_flags(e: &mut Emitter, mask: u8, expected: u8) {
    if e.arm {
        crate::jit_arm64::emit(&mut e.bytes, 960496938i64);
        arm_constant(&mut e.bytes, 11i64, ((mask) as u64));
        crate::jit_arm64::emit(&mut e.bytes, 168493386i64);
    } else {
        (e.bytes).append_slice(&(&[
            68u8, 15u8, 182u8, 80u8, 1u8, 65u8, 131u8, 226u8, mask
        ])[..]);
    }
    check_u32(e, ((expected) as i64), 1i64);
}

pub fn check_field(e: &mut Emitter, at: i64, value: i64, fail: i64) {
    if e.arm {
        { let _a0 = (3091202346i64 | (at).wrapping_shl((12i64) as u32)); crate::jit_arm64::emit(&mut e.bytes, _a0) };
    } else {
        (e.bytes).append_slice(&(&[68u8, 139u8, 80u8, ((at) as u8)])[..]);
    }
    check_u32(e, value, fail);
}

pub fn slot_value(e: &mut Emitter, at: i64, offset: i64) {
    load_u32(e, at);
    indexed_value(e, offset);
}

pub fn load_u32(e: &mut Emitter, at: i64) {
    if e.arm {
        { let _a0 = (3091202345i64 | (at).wrapping_shl((12i64) as u32)); crate::jit_arm64::emit(&mut e.bytes, _a0) };
    } else {
        (e.bytes).append_slice(&(&[139u8, 64u8, ((at) as u8)])[..]);
    }
}

pub fn inline_value(e: &mut Emitter, at: i64) {
    if e.arm {
        { let _a0 = (4164944169i64 | (at).wrapping_shl((12i64) as u32)); crate::jit_arm64::emit(&mut e.bytes, _a0) };
    } else {
        (e.bytes).append_slice(&(&[72u8, 139u8, 64u8, ((at) as u8)])[..]);
    }
}

pub fn indexed_element(e: &mut Emitter, index: i64) {
    if e.arm {
        { let _a0 = (4248829952i64 | (index).wrapping_shl((10i64) as u32)); crate::jit_arm64::emit(&mut e.bytes, _a0) };
        crate::jit_arm64::operation(&mut e.bytes, 511180800i64, 11i64, 0i64, 0i64);
        crate::jit_arm64::operation(&mut e.bytes, 509804544i64, 1i64, 11i64, 0i64);
        crate::jit_arm64::operation(&mut e.bytes, 509616128i64, 0i64, 0i64, 1i64);
        exit_if(e, 1i64);
    } else {
        crate::jit_x64::access(&mut e.bytes, 16u8, 0i64, index);
        (e.bytes).append_slice(&(&[
            242u8, 68u8, 15u8, 44u8, 216u8, 242u8, 73u8, 15u8, 42u8, 203u8
        ])[..]);
        (e.bytes).append_slice(&(&[
            242u8, 15u8, 194u8, 200u8, 0u8, 102u8, 65u8, 15u8, 126u8, 202u8
        ])[..]);
        check_u32(e, 0i64, 0i64);
        (e.bytes).append_slice(&(&[69u8, 133u8, 219u8])[..]);
        let mut edge: i64 = crate::jit_x64::branch(&mut e.bytes, 136u8);
        { let _pv1 = Exit { at: edge, condition: 0i64, }; (e.exits).push(_pv1) };
    }
    for &at in ([28i64, 20i64])[..].iter() {
        if e.arm {
            { let _a2 = (3091202346i64 | (at).wrapping_shl((12i64) as u32)); crate::jit_arm64::emit(&mut e.bytes, _a2) };
            crate::jit_arm64::emit(&mut e.bytes, 1795883359i64);
        } else {
            (e.bytes).append_slice(&(&[68u8, 139u8, 80u8, ((at) as u8), 69u8, 57u8, 218u8])[..]);
        }
        exit_if(e, 9i64);
    }
    load_u32(e, 24i64);
    if e.arm {
        crate::jit_arm64::emit(&mut e.bytes, 2332754217i64);
    } else {
        (e.bytes).append_slice(&(&[76u8, 1u8, 216u8])[..]);
    }
    indexed_value(e, 0i64);
}

pub fn dictionary_value(e: &mut Emitter, pos: i64, constant: i64) {
    node_address(e, 0i64);
    check_flags(e, 9u8, 1u8);
    check_field(e, 8i64, pos, 9i64);
    load_u32(e, 12i64);
    if e.arm {
        if (pos > 0i64) {
            { let _a0 = (2432696617i64 | (pos).wrapping_shl((10i64) as u32)); crate::jit_arm64::emit(&mut e.bytes, _a0) };
        }
        crate::jit_arm64::emit(&mut e.bytes, 2839556074i64);
        crate::jit_arm64::emit(&mut e.bytes, 3943366975i64);
        exit_if(e, 2i64);
        arm_constant(&mut e.bytes, 11i64, 24u64);
        crate::jit_arm64::emit(&mut e.bytes, 2601199913i64);
        { let _a1 = ((constant) as u64); arm_constant(&mut e.bytes, 10i64, _a1) };
        crate::jit_arm64::emit(&mut e.bytes, 4167727210i64);
        crate::jit_arm64::emit(&mut e.bytes, 4181721387i64);
        crate::jit_arm64::emit(&mut e.bytes, 3943367007i64);
    } else {
        if (pos > 0i64) {
            (e.bytes).append_slice(&(&[72u8, 5u8])[..]);
            { let _a2 = ((pos) as u32); crate::gs_std_binary::write_u32le(&mut e.bytes, _a2) };
        }
        (e.bytes).append_slice(&(&[72u8, 59u8, 68u8, 36u8, 32u8])[..]);
        exit_if(e, 2i64);
        (e.bytes).append_slice(&(&[
            72u8, 107u8, 192u8, 24u8, 72u8, 3u8, 68u8, 36u8, 24u8
        ])[..]);
        (e.bytes).append_slice(&(&[76u8, 139u8, 145u8])[..]);
        { let _a3 = (((constant).wrapping_mul(8i64)) as u32); crate::gs_std_binary::write_u32le(&mut e.bytes, _a3) };
        (e.bytes).append_slice(&(&[76u8, 57u8, 16u8])[..]);
    }
    exit_if(e, 1i64);
    inline_value(e, 8i64);
}

pub fn set_if(e: &mut Emitter, cc: i64) {
    if e.arm {
        { let _a0 = (2594113513i64 | ((cc ^ 1i64)).wrapping_shl((12i64) as u32)); crate::jit_arm64::emit(&mut e.bytes, _a0) };
    } else {
        if (cc == 0i64) {
            (e.bytes).append_slice(&(&[15u8, 148u8, 192u8])[..]);
        } else {
            bbp_rt::goose_assert((cc == 3i64), 378);
            (e.bytes).append_slice(&(&[15u8, 146u8, 192u8])[..]);
        }
        (e.bytes).append_slice(&(&[15u8, 182u8, 192u8])[..]);
    }
    make_bool(e);
}

pub fn make_bool(e: &mut Emitter) {
    { let _a0 = crate::value::boolean(false).word; immediate(e, _a0, true) };
    if e.arm {
        crate::jit_arm64::emit(&mut e.bytes, 2852782377i64);
    } else {
        (e.bytes).append_slice(&(&[76u8, 9u8, 208u8])[..]);
    }
}

pub fn nullish(e: &mut Emitter) {
    if e.arm {
        crate::jit_arm64::emit(&mut e.bytes, 3546348841i64);
        arm_constant(&mut e.bytes, 10i64, 4293918723u64);
        crate::jit_arm64::emit(&mut e.bytes, 3406430505i64);
        crate::jit_arm64::emit(&mut e.bytes, 4043311423i64);
    } else {
        (e.bytes).append_slice(&(&[72u8, 193u8, 232u8, 32u8, 45u8])[..]);
        crate::gs_std_binary::write_u32le(&mut e.bytes, 4293918723u32);
        (e.bytes).append_slice(&(&[131u8, 248u8, 2u8])[..]);
    }
    set_if(e, 3i64);
}

pub fn double_step(e: &mut Emitter, mut op: crate::jit_calls_plan::Step) {
    let mut code: i64 = op.index;
    if e.arm {
        { let _a0 = (4248829952i64 | (op.left).wrapping_shl((10i64) as u32)); crate::jit_arm64::emit(&mut e.bytes, _a0) };
        { let _a1 = ((4248829952i64 | (op.right).wrapping_shl((10i64) as u32)) | 1i64); crate::jit_arm64::emit(&mut e.bytes, _a1) };
        if (op.action == crate::jit_calls_plan::Action::Compare) {
            crate::jit_arm64::operation(&mut e.bytes, 509616128i64, 0i64, 0i64, 1i64);
            let mut cc: i64 = match code {
                10i64 | 74i64 => 4i64,
                39i64 | 76i64 => 9i64,
                38i64 | 75i64 => 12i64,
                40i64 | 77i64 => 10i64,
                _ => 0i64,
            };
            set_if(e, cc);
            return;
        }
        let mut inst: i64 = match code {
            8i64 => 509622272i64,
            9i64 => 509609984i64,
            33i64 => 509614080i64,
            _ => 509618176i64,
        };
        crate::jit_arm64::operation(&mut e.bytes, inst, 0i64, 0i64, 1i64);
        crate::jit_arm64::operation(&mut e.bytes, 2657484800i64, 9i64, 0i64, 0i64);
    } else {
        let mut reverse: bool = ((((code == 38i64) || (code == 40i64)) || (code == 75i64)) || (code == 77i64));
        { let _a2 = if reverse {
            op.right
        } else { op.left }; crate::jit_x64::access(&mut e.bytes, 16u8, 0i64, _a2) };
        { let _a3 = if reverse {
            op.left
        } else { op.right }; crate::jit_x64::access(&mut e.bytes, 16u8, 1i64, _a3) };
        if (op.action == crate::jit_calls_plan::Action::Compare) {
            crate::jit_x64::register(&mut e.bytes, 242u8, 194u8, 0i64, 1i64, false);
            { let _pv4 = match code {
                10i64 | 74i64 | 38i64 | 75i64 => 1u8,
                39i64 | 76i64 | 40i64 | 77i64 => 2u8,
                _ => 0u8,
            }; (e.bytes).push(_pv4) };
            (e.bytes).append_slice(&(&[102u8, 72u8, 15u8, 126u8, 192u8, 72u8, 247u8, 216u8])[..]);
            make_bool(e);
            return;
        }
        let mut inst: u8 = match code {
            8i64 => 92u8,
            9i64 => 89u8,
            33i64 => 94u8,
            _ => 88u8,
        };
        crate::jit_x64::register(&mut e.bytes, 242u8, inst, 0i64, 1i64, false);
        (e.bytes).append_slice(&(&[102u8, 72u8, 15u8, 126u8, 192u8])[..]);
    }
    guard_number(e);
}

pub fn finish(e: &mut Emitter, result: i64) {
    {
        let mut _fi0: usize = 0;
        while _fi0 < (e.writes).len() {
            let _cur1 = _fi0; _fi0 += 1;
            let w: FrameWrite = (e.writes)[_cur1];
            { let _a2 = w.row; load(e, _a2, false) };
            { let _a3 = w.index; let _a4 = w.operand; frame_move(e, _a3, _a4, true) };
        }
    }
    if (result > 0i64) {
        load(e, result, false);
        save(e, 0i64);
    }
    if e.arm {
        crate::jit_arm64::emit(&mut e.bytes, 3531604000i64);
        crate::jit_arm64::emit(&mut e.bytes, 3596551104i64);
    } else {
        (e.bytes).append_slice(&(&[184u8, 1u8, 0u8, 0u8, 0u8, 195u8])[..]);
    }
    let mut miss: i64 = ((e.bytes).len() as i64);
    if e.arm {
        crate::jit_arm64::emit(&mut e.bytes, 3531603968i64);
        crate::jit_arm64::emit(&mut e.bytes, 3596551104i64);
    } else {
        (e.bytes).append_slice(&(&[49u8, 192u8, 195u8])[..]);
    }
    for &edge in (e.exits)[..].iter() {
        if e.arm {
            let mut word: i64 = crate::jit_arm64::jump((miss).wrapping_sub(edge.at), edge.condition);
            for i in 0i64..(4i64) {
                { let _ix5 = ((edge.at).wrapping_add(i)) as usize; let _rhs6 = (((word).wrapping_shr(((8i64).wrapping_mul(i)) as u32)) as u8); e.bytes[_ix5] = _rhs6; }
            }
        } else {
            { let _a7 = edge.at; crate::jit_x64::resolve(&mut e.bytes, _a7, miss) };
        }
    }
}

