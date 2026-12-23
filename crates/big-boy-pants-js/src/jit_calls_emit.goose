import std;
import binary;
import .jit_calls_plan;
import .jit_arm64;
import .jit_x64;
import .source_vm;
import .realm;
import .export_schema;

namespace calls;

// A mapping is entered with a fresh bank and three read-only byte slices.
// Fragments also receive locals and operands for a final commit.
// For the entire leaf, the first six argument
// registers hold bank, nodes, values, constants, node count and value count.
// A is x9 / rax. B is x10 / r10. The constant scratch is x11 / r11.
// No stack frame, callbacks, patches to executable pages or saved pointers.
struct Exit { at: i64, condition: i64 = 0 }
// Reserve the final bank word for the current closure's capture base.
// Fragment input rows start after the callee and the receiver.
let capture_base = max_rows - 1;
let frame_start = 2;
struct FrameWrite { row: i64, index: i64, operand: bool }
root struct Emitter {
    arm:    bool, bytes: u8[>..] = [], exits: Exit[>..] = [],
    locals: i64                  = 0, depth: i64 = 0, writes: FrameWrite[..128] = [],
    uses:   u16[128]             = [0; 128], last_slot: i64 = -1, last_begin: i64 = -1, last_end: i64 = -1,
}

// Prove the byte offsets against the current Goose layout before enabling
// this tier. Each prototype load guards the layout that determines its width.
let layout::Size = 48;
let layout::Kind = 0;
let layout::Flags = 1;
let layout::ParentRow = 4;
let layout::Shape = 8;
let layout::Function = 16;
let layout::Length = 20;
let layout::Start = 24;
let layout::Count = 28;
let layout::Keys = 12;
let layout::KeyCount = 8;
let layout::Value = 32;
let layout::Namespace = 40;
let layout::PropertySize = 17;

fn u32_at(b: const u8[:], at: i64, expected: u32) -> bool {
    let v, ok = binary::read_u32le(b, at);
    return ok && v == expected;
}
fn layout_ok() -> bool {
    var pair = source::Node { kind: node_kind::Object };
    var extras: source::NodeExtra[>..] = [];
    source::write_links(pair, extras, 0, source::object_link(0xabcd), source::object_link(0x1234), 0);
    if !pair.packed_pair() || !u32_at(bytes_of([pair]), layout::ParentRow, 0x1234abcd) { return false; }
    let row = source::Node { kind: node_kind::Binding, flags: node_flag::Initialized | node_flag::NonExtensible, small: 99, shape_or_count: 77, keys: 44, function: 11, length: 144, start: 22, count: 33, value: source::object(55), namespace_value: source::string_value(66) }.with_parent(source::object_link(88));
    let property = [source::Property { key: row.namespace_value, value: row.value }];
    let key, key_ok = binary::read_u64le(bytes_of(property), 0);
    let data, data_ok = binary::read_u64le(bytes_of(property), 8);
    if bytes_of(property).len != layout::PropertySize || !key_ok || !data_ok || key != row.namespace_value.word || data != row.value.word { return false; }
    let probe = [row]; let zero = [source::Node { kind: node_kind::Object }];
    let b = bytes_of(probe);
    if b.len != layout::Size || bytes_of([row.value]).len != 8 { return false; }
    let value, ok = binary::read_u64le(b, layout::Value);
    let ns, valid = binary::read_u64le(b, layout::Namespace);
    return ok && valid && value == row.value.word && ns == row.namespace_value.word &&
        b[layout::Kind] == node_kind::Binding && b[layout::Flags] == row.flags && bytes_of(zero)[layout::Flags] == 0 &&
        u32_at(b, layout::Function, row.function) && u32_at(b, layout::Start, row.start) &&
        u32_at(b, layout::Count, row.count) && u32_at(b, layout::Keys, row.keys) &&
        u32_at(b, layout::KeyCount, row.key_count()) && u32_at(b, layout::Length, row.length) && u32_at(b, layout::Shape, row.shape_or_count) &&
        b[layout::Flags] & parent_bits::Mask == parent_bits::Object && u32_at(b, layout::ParentRow, 88) &&
        bytes_of(zero)[layout::Flags] & parent_bits::Mask == parent_bits::Implicit && source::inline_slots(node_kind::Object) == 4;
}
fn arm_constant(out: u8[>..]&, reg: i64, value: u64) {
    var first = true;
    for i in 4 {
        let part = ((value >> (16 * i)) & 65535) as i64;
        if part == 0 && (i < 3 || !first) { continue; }
        let op = if first { 0xd2800000 } else { 0xf2800000 }; // movz, movk
        arm64::emit(out, op | (i << 21) | (part << 5) | reg); first = false;
    }
}
fn immediate(e: Emitter&, word: u64, second: bool = false) {
    if e.arm { arm_constant(e.bytes, if second { 10 } else { 9 }, word); }
    else {
        if second { e.bytes.append([0x49, 0xba]); } else { e.bytes.append([0x48, 0xb8]); }
        binary::write_u64le(e.bytes, word);
    }
}
fn load(e: Emitter&, slot: i64, second: bool = false) {
    assert(slot >= 0 && slot < max_rows);
    // An immediately preceding save still has the value in A. Keep
    // the store if any other instruction or frame output needs it.
    if !second && slot == e.last_slot && e.last_end == e.bytes.len {
        if e.uses[slot] == 1 { e.bytes.resize(e.last_begin); }
        e.last_slot = -1;
        return;
    }
    if e.arm { arm64::emit(e.bytes, 0xf9400000 | (slot << 10) | (if second { 10 } else { 9 })); }
    else {
        if second { e.bytes.append([0x4c, 0x8b, 0x97]); } else { e.bytes.append([0x48, 0x8b, 0x87]); }
        binary::write_u32le(e.bytes, (slot * 8) as u32);
    }
}
fn save(e: Emitter&, slot: i64) {
    assert(slot >= 0 && slot < max_rows);
    e.last_slot = slot; e.last_begin = e.bytes.len;
    if e.arm { arm64::emit(e.bytes, 0xf9000009 | (slot << 10)); }
    else { e.bytes.append([0x48, 0x89, 0x87]); binary::write_u32le(e.bytes, (slot * 8) as u32); }
    e.last_end = e.bytes.len;
}
fn exit_if(e: Emitter&, condition: i64) {
    if e.arm {
        e.exits.push(Exit { at: e.bytes.len, condition: condition });
        arm64::emit(e.bytes, arm64::branch);
    } else {
        let cc = match condition {
            arm64::eq => x64::equal, arm64::ne => x64::unequal, arm64::lo => x64::below,
            arm64::hs => x64::above_equal, arm64::ls => 0x86 as u8, _ => { abort("invalid call exit condition"); x64::equal },
        };
        let pos = x64::branch(e.bytes, cc);
        e.exits.push(Exit { at: pos });
    }
}
fn compare(e: Emitter&) {
    if e.arm { arm64::emit(e.bytes, 0xeb0a013f); } // cmp x9, x10
    else { e.bytes.append([0x4c, 0x39, 0xd0]); }
}
// Compare B's low word to an unsigned immediate.
fn check_u32(e: Emitter&, n: i64, fail: i64 = arm64::ne) {
    if e.arm {
        if n < 4096 { arm64::emit(e.bytes, 0x7100015f | (n << 10)); } // cmp w10, #n
        else { arm_constant(e.bytes, 11, n as u64); arm64::emit(e.bytes, 0x6b0b015f); }
    } else { e.bytes.append([0x41, 0x81, 0xfa]); binary::write_u32le(e.bytes, n as u32); }
    exit_if(e, fail);
}
fn high(e: Emitter&) {
    if e.arm { arm64::emit(e.bytes, 0xd360fd2a); } // lsr x10, x9, #32
    else { e.bytes.append([0x49, 0x89, 0xc2, 0x49, 0xc1, 0xea, 32]); }
}
fn guard_object(e: Emitter&) { high(e); check_u32(e, high_word::Object); }
fn guard_number(e: Emitter&) {
    immediate(e, (high_word::First as u64) << 32, true);
    compare(e); exit_if(e, arm64::hs);
}
fn check_byte(e: Emitter&, at: i64, value: i64) {
    if e.arm { arm64::emit(e.bytes, 0x3940012a | (at << 10)); }
    else { e.bytes.append([0x44, 0x0f, 0xb6, 0x50, at as u8]); }
    check_u32(e, value);
}
// Test only the layout bits this load relies on. Binding immutability and
// object extensibility in particular do not change the payload offsets.
fn check_flags(e: Emitter&, mask: u8, expected: u8 = 0) {
    if e.arm {
        arm64::emit(e.bytes, 0x3940012a | (layout::Flags << 10));
        arm_constant(e.bytes, 11, mask);
        arm64::emit(e.bytes, 0x0a0b014a); // and w10,w10,w11
    } else {
        e.bytes.append([0x44, 0x0f, 0xb6, 0x50, layout::Flags, 0x41, 0x83, 0xe2, mask]);
    }
    check_u32(e, expected);
}
fn check_field(e: Emitter&, at: i64, value: i64, fail: i64 = arm64::ne) {
    if e.arm { arm64::emit(e.bytes, 0xb840012a | (at << 12)); } // ldur w10, [x9, #at]
    else { e.bytes.append([0x44, 0x8b, 0x50, at as u8]); }
    check_u32(e, value, fail);
}
fn node_address(e: Emitter&, kind: i64) {
    guard_object(e);
    if e.arm { arm64::emit(e.bytes, 0x2a0903e9); arm64::emit(e.bytes, 0xeb04013f); } // mov w9,w9; cmp x9,x4
    else { e.bytes.append([0x89, 0xc0, 0x4c, 0x39, 0xc0]); }
    exit_if(e, arm64::hs);
    if e.arm {
        arm_constant(e.bytes, 10, layout::Size);
        arm64::emit(e.bytes, 0x9b0a0529); // madd x9,x9,x10,x1
    } else { e.bytes.append([0x48, 0x6b, 0xc0, layout::Size, 0x48, 0x01, 0xf0]); }
    check_byte(e, layout::Kind, kind);
}
fn inline_value(e: Emitter&, at: i64) {
    if e.arm { arm64::emit(e.bytes, 0xf8400129 | (at << 12)); }
    else { e.bytes.append([0x48, 0x8b, 0x40, at as u8]); }
}
fn slot_value(e: Emitter&, at: i64, offset: i64) {
    load_u32(e, at);
    indexed_value(e, offset);
}
fn indexed_value(e: Emitter&, offset: i64) {
    assert(offset >= 0 && offset < 4096);
    if e.arm {
        if offset > 0 { arm64::emit(e.bytes, 0x91000129 | (offset << 10)); }
        arm64::emit(e.bytes, 0xeb05013f);
    } else {
        if offset > 0 { e.bytes.append([0x48, 0x05]); binary::write_u32le(e.bytes, offset as u32); }
        e.bytes.append([0x4c, 0x39, 0xc8]);
    }
    exit_if(e, arm64::hs);
    if e.arm { arm64::emit(e.bytes, 0xf8697849); } // ldr x9,[x2,x9,lsl #3]
    else { e.bytes.append([0x48, 0x8b, 0x04, 0xc2]); }
}

fn check_visible(e: Emitter&) {
    high(e);
    check_u32(e, high_word::Accessor, arm64::eq);
    check_u32(e, high_word::Empty, arm64::eq);
}
fn load_u32(e: Emitter&, at: i64) {
    if e.arm { arm64::emit(e.bytes, 0xb8400129 | (at << 12)); }
    else { e.bytes.append([0x8b, 0x40, at as u8]); }
}
// A is an already guarded dense array node. Round-trip the index
// through a signed 32-bit integer and back as unsigned. Fractional,
// negative, NaN and tagged words miss. Both signs of zero address 0.
// Keep the checked index in x11/r11 until the bounds are proved.
fn indexed_element(e: Emitter&, index: i64) {
    if e.arm {
        arm64::emit(e.bytes, arm64::load | (index << 10));
        arm64::operation(e.bytes, arm64::fcvtzs_w, 11, 0);
        arm64::operation(e.bytes, arm64::ucvtf_w, 1, 11);
        arm64::operation(e.bytes, arm64::fcmp, 0, 0, 1);
        exit_if(e, arm64::ne);
    } else {
        x64::access(e.bytes, x64::load, 0, index);
        e.bytes.append([0xf2, 0x44, 0x0f, 0x2c, 0xd8, 0xf2, 0x49, 0x0f, 0x2a, 0xcb]); // cvttsd2si r11d,xmm0; cvtsi2sd xmm1,r11
        e.bytes.append([0xf2, 0x0f, 0xc2, 0xc8, 0, 0x66, 0x41, 0x0f, 0x7e, 0xca]); // cmpeqsd xmm1,xmm0; movd r10d,xmm1
        check_u32(e, 0, arm64::eq);
        // CVTTSD2SI also returns 0x80000000 for positive overflow.
        e.bytes.append([0x45, 0x85, 0xdb]); // test r11d,r11d
        let edge = x64::branch(e.bytes, 0x88); // js
        e.exits.push(Exit { at: edge });
    }
    for at in [layout::Count, layout::Length] {
        if e.arm {
            arm64::emit(e.bytes, 0xb840012a | (at << 12));
            arm64::emit(e.bytes, 0x6b0b015f); // cmp w10,w11
        } else { e.bytes.append([0x44, 0x8b, 0x50, at as u8, 0x45, 0x39, 0xda]); }
        exit_if(e, arm64::ls);
    }
    load_u32(e, layout::Start);
    if e.arm { arm64::emit(e.bytes, 0x8b0b0129); } else { e.bytes.append([0x4c, 0x01, 0xd8]); }
    indexed_value(e, 0);
}
// Fragment arguments nine and ten are the current Property table
// and its row count. Neither the run base nor the key's string row is
// stable across collection. A deletion can also move a different key
// into the recorded position without changing the dictionary size.
fn dictionary_value(e: Emitter&, pos: i64, constant: i64) {
    node_address(e, node_kind::Object);
    check_flags(e, node_flag::Initialized | node_flag::Indexed, node_flag::Initialized);
    check_field(e, layout::KeyCount, pos, arm64::ls);
    load_u32(e, layout::Keys);
    if e.arm {
        if pos > 0 { arm64::emit(e.bytes, 0x91000129 | (pos << 10)); }
        arm64::emit(e.bytes, 0xa9402fea); // ldp x10,x11,[sp]
        arm64::emit(e.bytes, 0xeb0b013f); // cmp x9,x11
        exit_if(e, arm64::hs);
        arm_constant(e.bytes, 11, layout::PropertySize);
        arm64::emit(e.bytes, 0x9b0b2929); // madd x9,x9,x11,x10
        arm_constant(e.bytes, 10, constant as u64);
        arm64::emit(e.bytes, 0xf86a786a); // ldr x10,[x3,x10,lsl #3]
        arm64::emit(e.bytes, 0xf940012b); // ldr x11,[x9]
        arm64::emit(e.bytes, 0xeb0b015f); // cmp x10,x11
    } else {
        if pos > 0 { e.bytes.append([0x48, 0x05]); binary::write_u32le(e.bytes, pos as u32); }
        e.bytes.append([0x48, 0x3b, 0x44, 0x24, 32]); // cmp rax,[rsp+32]
        exit_if(e, arm64::hs);
        e.bytes.append([0x48, 0x6b, 0xc0, layout::PropertySize, 0x48, 0x03, 0x44, 0x24, 24]); // imul; add rax,[rsp+24]
        e.bytes.append([0x4c, 0x8b, 0x91]); binary::write_u32le(e.bytes, (constant * 8) as u32);
        e.bytes.append([0x4c, 0x39, 0x10]); // cmp [rax],r10
    }
    exit_if(e, arm64::ne);
    inline_value(e, 8);
}
fn read(e: Emitter&, op: Step) -> bool {
    if e.locals > 0 && op.action == Action.Capture && op.left == 0 {
        if op.index >= 4096 { return false; }
        load(e, capture_base); indexed_value(e, op.index);
        check_visible(e); save(e, op.out); return true;
    }
    load(e, op.left);
    match op.action {
        FunctionParent => {
            node_address(e, node_kind::Closure);
            check_flags(e, node_flag::Initialized | parent_bits::Mask); check_field(e, layout::Shape, op.index);
            check_field(e, layout::Function, op.right);
            immediate(e, source::object(source::function_prototype_row()).word);
        },
        FunctionMember => {
            if op.right >= 4096 { return false; }
            node_address(e, node_kind::Builtin);
            check_flags(e, node_flag::Initialized); check_field(e, layout::Shape, op.index);
            slot_value(e, layout::Keys, op.right);
        },
        CheckCall => {
            node_address(e, node_kind::Builtin);
            check_field(e, layout::Function, source::code(source::Builtin.FunctionPrototypeCall)); return true;
        },
        CheckClosure => {
            if e.arm { arm64::emit(e.bytes, 0x2a0903ea); } else { e.bytes.append([0x41, 0x89, 0xc2]); }
            if op.right >= 0 { check_u32(e, op.right); }
            else if op.word > 0 { check_u32(e, op.word as i64, arm64::lo); }
            node_address(e, node_kind::Closure);
            check_field(e, layout::Function, op.index); return true;
        },
        Capture => {
            if op.index >= 4096 { return false; }
            node_address(e, node_kind::Closure); check_field(e, layout::Count, op.index, arm64::ls);
            slot_value(e, layout::Start, op.index);
        },
        Cell => {
            node_address(e, node_kind::Binding); check_flags(e, node_flag::Initialized, node_flag::Initialized);
            inline_value(e, layout::Value);
        },
        Length => {
            node_address(e, node_kind::Array); load_u32(e, layout::Length);
            if e.arm {
                arm64::operation(e.bytes, arm64::ucvtf_w, 0, 9);
                arm64::operation(e.bytes, arm64::fmov_to_x, 9, 0);
            } else { e.bytes.append([0xf2, 0x48, 0x0f, 0x2a, 0xc0, 0x66, 0x48, 0x0f, 0x7e, 0xc0]); }
        },
        Element, Indexed => {
            // Match dense_access. Other numeric reads may construct and intern a key.
            node_address(e, node_kind::Array); check_flags(e, node_flag::Initialized | node_flag::NonExtensible | parent_bits::Mask);
            check_field(e, layout::Function, 0);
            if op.action == Action.Indexed { indexed_element(e, op.right); }
            else {
                check_field(e, layout::Count, op.index, arm64::ls);
                check_field(e, layout::Length, op.index, arm64::ls);
                slot_value(e, layout::Start, op.index);
            }
        },
        Dictionary => {
            if e.locals == 0 || op.index >= 4096 || op.right > 0x0fffffff { return false; }
            dictionary_value(e, op.index, op.right);
        },
        Field, Parent, PackedParent, DefaultParent, Absent => {
            node_address(e, node_kind::Object);
            let mask = node_flag::Initialized | node_flag::Indexed;
            if op.action == Action.Field { check_flags(e, mask); }
            else if op.action == Action.PackedParent {
                // Object and Symbol share the high metadata bit. Neither
                // a spill nor Extended with Null has it set.
                check_flags(e, mask | parent_bits::Mask | meta_bits::Object, parent_bits::Extended | meta_bits::Object);
            } else {
                let tag = if op.action == Action.Absent { parent_bits::Null } else if op.action == Action.Parent { parent_bits::Object } else { parent_bits::Implicit };
                check_flags(e, mask | parent_bits::Mask, tag);
            }
            check_field(e, layout::Shape, op.index);
            if op.action == Action.Absent {
                immediate(e, source::js_undefined().word);
            } else if op.action == Action.DefaultParent {
                immediate(e, source::object(source::object_prototype_row()).word);
            } else if op.action == Action.Parent || op.action == Action.PackedParent {
                if op.action == Action.Parent { load_u32(e, layout::ParentRow); }
                else if e.arm { arm64::emit(e.bytes, 0x78400129 | (layout::ParentRow << 12)); } // ldurh w9,[x9,#at]
                else { e.bytes.append([0x0f, 0xb7, 0x40, layout::ParentRow]); } // movzx eax,word [rax+at]
                immediate(e, source::object(0).word, true);
                if e.arm { arm64::emit(e.bytes, 0xaa0a0129); } else { e.bytes.append([0x4c, 0x09, 0xd0]); }
            } else if op.right == 0 { inline_value(e, layout::Value); }
            else if op.right == 1 { inline_value(e, layout::Namespace); }
            else if op.right == 2 { inline_value(e, layout::Function); }
            else if op.right == 3 { inline_value(e, layout::Start); }
            else if op.right < 4096 { slot_value(e, layout::Keys, op.right - 4); }
            else { return false; }
        },
        _ => { return false; },
    }
    check_visible(e); save(e, op.out); return true;
}
fn make_bool(e: Emitter&) {
    immediate(e, source::boolean(false).word, true);
    if e.arm { arm64::emit(e.bytes, 0xaa0a0129); } // orr x9,x9,x10
    else { e.bytes.append([0x4c, 0x09, 0xd0]); }
}
fn set_if(e: Emitter&, cc: i64) {
    if e.arm { arm64::emit(e.bytes, 0x9a9f07e9 | ((cc ^ 1) << 12)); }
    else {
        if cc == arm64::eq { e.bytes.append([0x0f, 0x94, 0xc0]); }
        else { assert(cc == arm64::lo); e.bytes.append([0x0f, 0x92, 0xc0]); }
        e.bytes.append([0x0f, 0xb6, 0xc0]);
    }
    make_bool(e);
}
fn nullish(e: Emitter&) {
    // Null and undefined have consecutive high words. All sentinels
    // reaching the VM have canonical low words.
    assert(high_word::Null == high_word::Undefined + 1);
    if e.arm {
        arm64::emit(e.bytes, 0xd360fd29);
        arm_constant(e.bytes, 10, high_word::Undefined);
        arm64::emit(e.bytes, 0xcb0a0129); arm64::emit(e.bytes, 0xf100093f);
    } else {
        e.bytes.append([0x48, 0xc1, 0xe8, 32, 0x2d]); binary::write_u32le(e.bytes, high_word::Undefined);
        e.bytes.append([0x83, 0xf8, 2]);
    }
    set_if(e, arm64::lo);
}
fn double_step(e: Emitter&, op: Step) {
    let code = op.index;
    if e.arm {
        arm64::emit(e.bytes, arm64::load | (op.left << 10));
        arm64::emit(e.bytes, arm64::load | (op.right << 10) | 1);
        if op.action == Action.Compare {
            arm64::operation(e.bytes, arm64::fcmp, 0, 0, 1);
            let cc = match code {
                opcode::Lt, opcode::CompareLt => arm64::mi, opcode::Le, opcode::CompareLe => arm64::ls,
                opcode::Gt, opcode::CompareGt => arm64::gt, opcode::Ge, opcode::CompareGe => arm64::ge,
                _ => arm64::eq,
            };
            set_if(e, cc); return;
        }
        let inst = match code { opcode::Sub => arm64::fsub, opcode::Mul => arm64::fmul, opcode::Div => arm64::fdiv, _ => arm64::fadd };
        arm64::operation(e.bytes, inst, 0, 0, 1);
        arm64::operation(e.bytes, arm64::fmov_to_x, 9, 0);
    } else {
        let reverse = code == opcode::Gt || code == opcode::Ge || code == opcode::CompareGt || code == opcode::CompareGe;
        x64::access(e.bytes, x64::load, 0, if reverse { op.right } else { op.left });
        x64::access(e.bytes, x64::load, 1, if reverse { op.left } else { op.right });
        if op.action == Action.Compare {
            x64::register(e.bytes, x64::scalar, x64::cmpsd, 0, 1);
            e.bytes.push(match code {
                opcode::Lt, opcode::CompareLt, opcode::Gt, opcode::CompareGt => 1,
                opcode::Le, opcode::CompareLe, opcode::Ge, opcode::CompareGe => 2, _ => 0,
            });
            e.bytes.append([0x66, 0x48, 0x0f, 0x7e, 0xc0, 0x48, 0xf7, 0xd8]); // neg the comparison mask
            make_bool(e); return;
        }
        let inst = match code { opcode::Sub => x64::subsd, opcode::Mul => x64::mulsd, opcode::Div => x64::divsd, _ => x64::addsd };
        x64::register(e.bytes, x64::scalar, inst, 0, 1);
        e.bytes.append([0x66, 0x48, 0x0f, 0x7e, 0xc0]);
    }
    // A NaN in the reserved range needs the VM's number constructor.
    guard_number(e);
}
// Arguments seven and eight are x6/x7 on ARM64 and [rsp+8]/[rsp+16]
// under the x86-64 System V ABI. The leaf never adjusts the stack.
fn frame_move(e: Emitter&, index: i64, operand: bool, store: bool) {
    assert(index >= 0 && index < max_rows);
    if e.arm {
        let base = if operand { 7 } else { 6 };
        let code = if store { 0xf9000009 } else { 0xf9400009 };
        arm64::emit(e.bytes, code | (base << 5) | (index << 10));
    } else {
        e.bytes.append([0x4c, 0x8b, 0x5c, 0x24]); e.bytes.push(if operand { 16 } else { 8 });
        e.bytes.append([0x49, if store { 0x89 } else { 0x8b }, 0x83]);
        binary::write_u32le(e.bytes, (index * 8) as u32);
    }
}
fn finish(e: Emitter&, result: i64) {
    // No exits after this point. Read from the bank so parallel writes,
    // including swaps and duplicated stack entries, cannot clobber inputs.
    for w in e.writes { load(e, w.row); frame_move(e, w.index, w.operand, true); }
    if result > 0 { load(e, result); save(e, 0); }
    if e.arm { arm64::emit(e.bytes, 0xd2800020); arm64::emit(e.bytes, arm64::ret); }
    else { e.bytes.append([0xb8, 1, 0, 0, 0, x64::ret]); }
    let miss = e.bytes.len;
    if e.arm { arm64::emit(e.bytes, 0xd2800000); arm64::emit(e.bytes, arm64::ret); }
    else { e.bytes.append([0x31, 0xc0, x64::ret]); }
    for edge in e.exits {
        if e.arm {
            let word = arm64::jump(miss - edge.at, edge.condition);
            for i in 4 { e.bytes[edge.at + i] = (word >> (8 * i)) as! u8; }
        } else { x64::resolve(e.bytes, edge.at, miss); }
    }
}
fn lower(e: Emitter&, p: const Plan&, capacity: i64) -> bool {
    if e.locals == 0 && p.result < 0 { return false; }
    if p.result >= 0 { e.uses[p.result] += 1; }
    for w in e.writes { e.uses[w.row] += 1; }
    for op in p.code {
        if op.left >= 0 { e.uses[op.left] += 1; }
        if op.action == Action.Indexed || op.action == Action.Identical || op.action == Action.Arithmetic || op.action == Action.Compare { e.uses[op.right] += 1; }
    }
    if e.arm { arm64::emit(e.bytes, arm64::bti_c); } else { e.bytes.append(x64::endbr64); }
    for i in e.locals + e.depth {
        if e.uses[frame_start + i] > 0 {
            frame_move(e, if i < e.locals { i } else { i - e.locals }, i >= e.locals, false);
            save(e, frame_start + i);
        }
    }
    for op in p.code {
        if e.bytes.len > capacity { return false; }
        match op.action {
            Literal => { if e.uses[op.out] > 0 { immediate(e, op.word); save(e, op.out); } },
            Constant => {
                if e.uses[op.out] == 0 { continue; }
                if op.index > 0x0fffffff { return false; }
                if e.arm {
                    arm_constant(e.bytes, 9, op.index as u64);
                    arm64::emit(e.bytes, 0xf8697869); // ldr x9,[x3,x9,lsl #3]
                } else { e.bytes.append([0x48, 0x8b, 0x81]); binary::write_u32le(e.bytes, (op.index * 8) as u32); }
                save(e, op.out);
            },
            CheckWord => { load(e, op.left); immediate(e, op.word, true); compare(e); exit_if(e, arm64::ne); },
            CheckReference => { load(e, op.left); node_address(e, op.index); },
            CheckObject => { load(e, op.left); guard_object(e); },
            CheckNumber => { load(e, op.left); guard_number(e); },
            FunctionMember, FunctionParent, CheckCall, CheckClosure, Cell, Capture, Field, Dictionary, Parent, PackedParent, DefaultParent, Absent, Length, Element, Indexed => { if !read(e, op) { return false; } },
            Identical => { load(e, op.left); load(e, op.right, true); compare(e); set_if(e, arm64::eq); save(e, op.out); },
            IsNumber => {
                load(e, op.left); immediate(e, (high_word::First as u64) << 32, true);
                compare(e); set_if(e, arm64::lo); save(e, op.out);
            },
            IsKind => {
                load(e, op.left); high(e); immediate(e, op.index as u64);
                compare(e); set_if(e, arm64::eq); save(e, op.out);
            },
            CheckKind => { load(e, op.left); high(e); check_u32(e, op.index); },
            Nullish => { load(e, op.left); nullish(e); save(e, op.out); },
            Invert => {
                load(e, op.left);
                if e.arm { arm64::emit(e.bytes, 0xd2400129); } else { e.bytes.append([0x48, 0x83, 0xf0, 1]); }
                save(e, op.out);
            },
            Arithmetic, Compare => { double_step(e, op); save(e, op.out); },
        }
    }
    finish(e, p.result); return e.bytes.len <= capacity;
}
