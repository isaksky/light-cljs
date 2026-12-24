import std;
import binary;
import .source_vm;
import .jit_arm64;
import .jit_calls_emit;
import .export_schema;
import .compiler_intrinsics;

namespace method_jit;

// ---- Shared struct layouts between Goose, C (jit.h), and ARM64 codegen ----

// 32-byte mutable inline cache slot (power-of-2 stride: lsl #5).
// Kept in session-local data memory, never inside RX executable pages.
struct MethodIC {
    val:     u64 = 0, // off  0: ProtoValue cached Value
    shape:   u32 = 0, // off  8: expected shape_id
    aux:     u32 = 0, // off 12: overflow slot index or parent_row
    aux2:    u32 = 0, // off 16: proto_epoch
    reclaim: u32 = 0, // off 20: h.reclaims as u32
    mode:    u8  = 0, // off 24: ic_mode::*
    kind:    i8  = 0, // off 25: expected Node.kind
    parent:  u8  = 0, // off 26: expected parent_bits (for ProtoValue)
    pad0:    u8  = 0, // off 27
    pad1:    u32 = 0, // off 28
}

let ic_mode::Empty: u8 = 0;
let ic_mode::OwnInline0: u8 = 1;
let ic_mode::OwnInline1: u8 = 2;
let ic_mode::OwnInline2: u8 = 3;
let ic_mode::OwnInline3: u8 = 4;
let ic_mode::OwnOverflow: u8 = 5;
let ic_mode::ProtoValue: u8 = 6;
let ic_mode::ArrayLength: u8 = 7;
let ic_mode::WriteInline0: u8 = 8;
let ic_mode::WriteInline1: u8 = 9;
let ic_mode::WriteInline2: u8 = 10;
let ic_mode::WriteInline3: u8 = 11;
let ic_mode::WriteOverflow: u8 = 12;
let ic_mode::OwnDict: u8 = 13;
let ic_mode::NumberProtoValue: u8 = 14;
let ic_mode::BoolProtoValue: u8 = 15;
let ic_mode::StringProtoValue: u8 = 16;
let ic_mode::StringLength: u8 = 17;
let ic_mode::LexicalCell: u8 = 18;

// All-u64/i64 context struct (8-byte aligned throughout) shared with jit.h
// ARM64 trampolines and pinned in x19 throughout JIT execution.
struct MethodCtx {
    host_sp:              u64 = 0, //   0
    jit_sp:               u64 = 0, //   8
    jit_fp:               u64 = 0, //  16
    entry_code:           u64 = 0, //  24
    nodes_base:           u64 = 0, //  32 (-> x20)
    values_base:          u64 = 0, //  40 (-> x21)
    constants_base:       u64 = 0, //  48 (-> x22)
    ic_base:              u64 = 0, //  56 (-> x23)
    fn_table_base:        u64 = 0, //  64
    fn_table_len:         i64 = 0, //  72
    hot_base:             u64 = 0, //  80
    nodes_hdr:            u64 = 0, //  88
    nodes_stk:            u64 = 0, //  96
    nodes_bump_limit:     i64 = 0, // 104
    values_hdr:           u64 = 0, // 112
    values_stk:           u64 = 0, // 120
    values_bump_limit:    i64 = 0, // 128
    constants_len:        i64 = 0, // 136
    intrinsics_base:      u64 = 0, // 144
    intrinsics_len:       i64 = 0, // 152
    reclaims:             u64 = 0, // 160
    proto_epoch:          u64 = 0, // 168
    call_method:          u64 = 0, // 176
    global_id:            i64 = 0, // 184
    min_writable:         i64 = 0, // 192
    proto_watch_base:     u64 = 0, // 200
    proto_watch_bits:     i64 = 0, // 208
    stack_limit:          u64 = 0, // 216
    steps_left:           i64 = 0, // 224 (-> x28)
    steps_initial:        i64 = 0, // 232
    depth:                i64 = 0, // 240
    max_depth:            i64 = 0, // 248
    status:               i64 = 0, // 256 (0=Ok, 1=Throw, 2=Fault, 3=Deopt)
    exc_val:              u64 = 0, // 264
    yield_op:             i64 = 0, // 272
    arg0:                 u64 = 0, // 280
    arg1:                 u64 = 0, // 288
    arg2:                 u64 = 0, // 296
    arg3:                 u64 = 0, // 304
    arg4:                 u64 = 0, // 312
    arg5:                 u64 = 0, // 320
    arg6:                 u64 = 0, // 328
    arg7:                 u64 = 0, // 336
    ret_val:              u64 = 0, // 344
    ret_val2:             u64 = 0, // 352
    yield_fn:             u64 = 0, // 360
    stub_get_named:       u64 = 0, // 368
    stub_set_named:       u64 = 0, // 376
    stub_get_global:      u64 = 0, // 384
    stub_get_elem:        u64 = 0, // 392
    stub_set_elem:        u64 = 0, // 400
    stub_call:            u64 = 0, // 408
    stub_call_method:     u64 = 0, // 416
    stub_alloc_node:      u64 = 0, // 424
    stub_alloc_clos:      u64 = 0, // 432
    stub_strict_eq:       u64 = 0, // 440
    stub_truthy:          u64 = 0, // 448
    stub_typeof:          u64 = 0, // 456
    stub_binary_slow:     u64 = 0, // 464
    str_undefined:        u64 = 0, // 472
    str_object:           u64 = 0, // 480
    str_boolean:          u64 = 0, // 488
    str_number:           u64 = 0, // 496
    str_string:           u64 = 0, // 504
    str_symbol:           u64 = 0, // 512
    str_bigint:           u64 = 0, // 520
    str_function:         u64 = 0, // 528
    direct_calls:         i64 = 0, // 536
    ic_hits:              i64 = 0, // 544
    ic_misses:            i64 = 0, // 552
    inline_allocs:        i64 = 0, // 560
    yield_count:          i64 = 0, // 568
    properties_base:      u64 = 0, // 576
    strings_base:         u64 = 0, // 584
    strings_len:          i64 = 0, // 592
    narrow_base:          u64 = 0, // 600
    lexicals_sig:         u64 = 0, // 608 (low32=lex_count, hi32=lex_id)
    clean_indices:        u64 = 0, // 616
    stub_append:          u64 = 0, // 624
    stub_array_iter_step: u64 = 0, // 632
    bid_array_is_array:   u64 = 0, // 640
    bid_array_push:       u64 = 0, // 648
    bid_array_pop:        u64 = 0, // 656
    bid_str_char_code_at: u64 = 0, // 664
    bid_array_iter_next:  u64 = 0, // 672
}

// Byte offsets into MethodCtx (x19)
let ctx_off::FnTableBase: i64 = 64;
let ctx_off::FnTableLen: i64 = 72;
let ctx_off::HotBase: i64 = 80;
let ctx_off::NodesHdr: i64 = 88;
let ctx_off::NodesStk: i64 = 96;
let ctx_off::NodesBumpLimit: i64 = 104;
let ctx_off::ValuesHdr: i64 = 112;
let ctx_off::ValuesStk: i64 = 120;
let ctx_off::ValuesBumpLimit: i64 = 128;
let ctx_off::IntrinsicsBase: i64 = 144;
let ctx_off::IntrinsicsLen: i64 = 152;
let ctx_off::Reclaims: i64 = 160;
let ctx_off::ProtoEpoch: i64 = 168;
let ctx_off::CallMethod: i64 = 176;
let ctx_off::GlobalId: i64 = 184;
let ctx_off::MinWritable: i64 = 192;
let ctx_off::ProtoWatchBase: i64 = 200;
let ctx_off::ProtoWatchBits: i64 = 208;
let ctx_off::StackLimit: i64 = 216;
let ctx_off::StepsLeft: i64 = 224;
let ctx_off::Depth: i64 = 240;
let ctx_off::MaxDepth: i64 = 248;
let ctx_off::Status: i64 = 256;
let ctx_off::ExcVal: i64 = 264;
let ctx_off::Arg0: i64 = 280;
let ctx_off::Arg1: i64 = 288;
let ctx_off::Arg2: i64 = 296;
let ctx_off::Arg3: i64 = 304;
let ctx_off::Arg4: i64 = 312;
let ctx_off::Arg5: i64 = 320;
let ctx_off::Arg6: i64 = 328;
let ctx_off::Arg7: i64 = 336;
let ctx_off::RetVal: i64 = 344;
let ctx_off::RetVal2: i64 = 352;
let ctx_off::YieldFn: i64 = 360;
let ctx_off::StubGetNamed: i64 = 368;
let ctx_off::StubSetNamed: i64 = 376;
let ctx_off::StubGetGlobal: i64 = 384;
let ctx_off::StubGetElem: i64 = 392;
let ctx_off::StubSetElem: i64 = 400;
let ctx_off::StubCall: i64 = 408;
let ctx_off::StubCallMethod: i64 = 416;
let ctx_off::StubAllocNode: i64 = 424;
let ctx_off::StubAllocClos: i64 = 432;
let ctx_off::StubStrictEq: i64 = 440;
let ctx_off::StubTruthy: i64 = 448;
let ctx_off::StubTypeOf: i64 = 456;
let ctx_off::StubBinarySlow: i64 = 464;
let ctx_off::StrUndefined: i64 = 472;
let ctx_off::StrObject: i64 = 480;
let ctx_off::StrBoolean: i64 = 488;
let ctx_off::StrNumber: i64 = 496;
let ctx_off::StrString: i64 = 504;
let ctx_off::StrSymbol: i64 = 512;
let ctx_off::StrBigInt: i64 = 520;
let ctx_off::StrFunction: i64 = 528;
let ctx_off::DirectCalls: i64 = 536;
let ctx_off::IcHits: i64 = 544;
let ctx_off::IcMisses: i64 = 552;
let ctx_off::InlineAllocs: i64 = 560;
let ctx_off::PropertiesBase: i64 = 576;
let ctx_off::StringsBase: i64 = 584;
let ctx_off::StringsLen: i64 = 592;
let ctx_off::NarrowBase: i64 = 600;
let ctx_off::LexicalsSig: i64 = 608;
let ctx_off::CleanIndices: i64 = 616;
let ctx_off::StubAppend: i64 = 624;
let ctx_off::StubArrayIterStep: i64 = 632;
let ctx_off::BidArrayIsArray: i64 = 640;
let ctx_off::BidArrayPush: i64 = 648;
let ctx_off::BidArrayPop: i64 = 656;
let ctx_off::BidStrCharCodeAt: i64 = 664;
let ctx_off::BidArrayIterNext: i64 = 672;

// Byte offsets into each ARM64 JIT frame (x29 = FP)
let fp_off::PrevFp: i64 = 0;
let fp_off::PrevLr: i64 = 8;
let fp_off::PrevX24: i64 = 16;
let fp_off::PrevX25: i64 = 24;
let fp_off::PrevX26: i64 = 32;
let fp_off::Meta: i64 = 40; // (fid: u32) | ((argc: u32) << 32)
let fp_off::Callee: i64 = 48;
let fp_off::Receiver: i64 = 56;
let fp_off::ExtraArgs: i64 = 64;
let fp_off::Safepoint: i64 = 72; // (rel_pc: u32) | ((op_depth: u16) << 32)
let fp_off::RawA0: i64 = 80;
let fp_off::RawA1: i64 = 88;
let fp_off::RawA2: i64 = 96;
let fp_off::RawA3: i64 = 104;
let fp_off::HandlersPtr: i64 = 112;
let fp_off::HandlerCount: i64 = 120;
let fp_off::HeaderSize: i64 = 128;

// Handler slot layout in frame (32 bytes each, up to 16 handlers)
// [0] kind (0=Catch, 1=Finally, 2=Jump, 3=Return, 4=Throw)
// [8] rel_pc (target rel_pc in function)
// [16] op_depth (operand depth to restore on catch/finally)
// [24] value (saved completion value)
let max_frame_handlers: i64 = 16;
let hkind::Catch: i64 = 0;
let hkind::Finally: i64 = 1;
let hkind::Jump: i64 = 2;
let hkind::Return: i64 = 3;
let hkind::Throw: i64 = 4;
let hkind::Normal: i64 = 5;

// Yield opcodes (0 = function returned cleanly)
let yield_op::Done: i64 = 0;
let yield_op::GetNamedMiss: i64 = 1;
let yield_op::SetNamedMiss: i64 = 2;
let yield_op::GetGlobalMiss: i64 = 3;
let yield_op::GetElemMiss: i64 = 4;
let yield_op::SetElemMiss: i64 = 5;
let yield_op::AllocNode: i64 = 6;
let yield_op::AllocClos: i64 = 7;
let yield_op::CallSlow: i64 = 8;
let yield_op::CallMethodSlow: i64 = 9;
let yield_op::CompileAndCall: i64 = 10;
let yield_op::StrictEq: i64 = 11;
let yield_op::Truthy: i64 = 12;
let yield_op::TypeOf: i64 = 13;
let yield_op::Binary: i64 = 14;
let yield_op::Unary: i64 = 15;
let yield_op::Numeric2: i64 = 16;
let yield_op::ReadCell: i64 = 17;
let yield_op::InitCell: i64 = 18;
let yield_op::WriteCell: i64 = 19;
let yield_op::DefineNamed: i64 = 20;
let yield_op::DefineElem: i64 = 21;
let yield_op::Append: i64 = 22;
let yield_op::AppendHole: i64 = 23;
let yield_op::SetProto: i64 = 24;
let yield_op::Delete: i64 = 25;
let yield_op::In: i64 = 26;
let yield_op::Instanceof: i64 = 27;
let yield_op::ToString: i64 = 28;
let yield_op::ToPropertyKey: i64 = 29;
let yield_op::GlobalOp: i64 = 30;
let yield_op::Construct: i64 = 31;
let yield_op::CallSpread: i64 = 32;
let yield_op::MakeArguments: i64 = 33;
let yield_op::ThisSloppy: i64 = 34;
let yield_op::RegExp: i64 = 35;
let yield_op::GetIterator: i64 = 36;
let yield_op::RequireObject: i64 = 37;
let yield_op::RequireCoerc: i64 = 38;
let yield_op::CheckSpread: i64 = 39;
let yield_op::ForInStart: i64 = 40;
let yield_op::ForInNext: i64 = 41;
let yield_op::OwnKeys: i64 = 42;
let yield_op::IsEnumerable: i64 = 43;
let yield_op::CopyData: i64 = 44;
let yield_op::ThrowError: i64 = 45;
let yield_op::BackedgeCheck: i64 = 46;
let yield_op::GlobalObj: i64 = 47;
let yield_op::ArrayIterStep: i64 = 48;
let yield_op::IsCell: i64 = 49;
let yield_op::FormOp: i64 = 50;
let yield_op::LiteralOp: i64 = 51;
let yield_op::CompileAndCallMethod: i64 = 52;

let method_warmup:     i64 = 16;
let method_max_depth:  i64 = 96;
let method_stack_size: i64 = 262144;
let method_chunk_size: i64 = 65536;

fn layout_ok() -> bool {
    if !calls::layout_ok() { return false; }
    if bytes_of([MethodIC {}]).len != 32 { return false; }
    if bytes_of([MethodCtx {}]).len != 680 { return false; }
    if bytes_of([source::Intrinsic.None]).len != 1 { return false; }
    if bytes_of([source::Property {}]).len != 17 { return false; }
    if bytes_of([source::Str { start: 0, len: 0 }]).len != 10 { return false; }
    let s0 = source::Str { start: 0x11223344, len: 0x55667788, wide: true, key: false };
    let sprobe = [s0, s0];
    let sb = bytes_of(sprobe);
    if sb.len != 20 { return false; }
    let ss, ssok = binary::read_u32le(sb, 10);
    let sl, slok = binary::read_u32le(sb, 14);
    if !ssok || !slok || ss != 0x11223344 || sl != 0x55667788 || sb[18] != 1 || sb[19] != 0 { return false; }
    let p0 = source::Property { key: source::Value { word: 0x1111222233334444 }, value: source::Value { word: 0x5555666677778888 }, attrs: 7 };
    let pprobe = [p0, p0];
    let pb = bytes_of(pprobe);
    if pb.len != 34 { return false; }
    let pk, pkok = binary::read_u64le(pb, 17);
    let pv, pvok = binary::read_u64le(pb, 25);
    if !pkok || !pvok || pk != 0x1111222233334444 || pv != 0x5555666677778888 || pb[33] != 7 { return false; }
    let probe = MethodIC { val: 0x1122334455667788, shape: 0x12345678, aux: 0x22334455, aux2: 0x33445566, reclaim: 0x44556677, mode: 9, kind: 3, parent: 16 };
    let probes = [probe];
    let b = bytes_of(probes);
    let v, vok = binary::read_u64le(b, 0);
    let sh, shok = binary::read_u32le(b, 8);
    let ax, axok = binary::read_u32le(b, 12);
    let ax2, ax2ok = binary::read_u32le(b, 16);
    let rc, rcok = binary::read_u32le(b, 20);
    return vok && shok && axok && ax2ok && rcok &&
        v == 0x1122334455667788 && sh == 0x12345678 && ax == 0x22334455 &&
        ax2 == 0x33445566 && rc == 0x44556677 && b[24] == 9 && b[25] == 3 && b[26] == 16;
}

// ---- ARM64 instruction encoder helpers ----

let cond::EQ: i64 = 0;
let cond::NE: i64 = 1;
let cond::HS: i64 = 2;
let cond::LO: i64 = 3;
let cond::MI: i64 = 4;
let cond::VS: i64 = 6;
let cond::HI: i64 = 8;
let cond::LS: i64 = 9;
let cond::GE: i64 = 10;
let cond::LT: i64 = 11;
let cond::GT: i64 = 12;
let cond::LE: i64 = 13;

inline fn w32(out: u8[>..]&, ins: i64) { binary::write_u32le(out, ins as u32); }

fn patch_u32(out: u8[>..]&, at: i64, ins: i64) {
    out[at] = (ins & 255) as u8;
    out[at + 1] = ((ins >> 8) & 255) as u8;
    out[at + 2] = ((ins >> 16) & 255) as u8;
    out[at + 3] = ((ins >> 24) & 255) as u8;
}

// Basic ALU & moves
fn mov_x(out: u8[>..]&, rd: i64, rm: i64) { w32(out, 0xaa0003e0 | rd | (rm << 16)); }
fn mov_w(out: u8[>..]&, rd: i64, rm: i64) { w32(out, 0x2a0003e0 | rd | (rm << 16)); }
fn mov_from_sp(out: u8[>..]&, rd: i64) { w32(out, 0x910003e0 | rd); }
fn mov_to_sp(out: u8[>..]&, rn: i64) { w32(out, 0x9100001f | (rn << 5)); }

fn movz_x(out: u8[>..]&, rd: i64, imm16: i64, shift: i64 = 0) {
    w32(out, 0xd2800000 | (shift << 21) | ((imm16 & 65535) << 5) | rd);
}
fn movk_x(out: u8[>..]&, rd: i64, imm16: i64, shift: i64) {
    w32(out, 0xf2800000 | (shift << 21) | ((imm16 & 65535) << 5) | rd);
}
fn movz_w(out: u8[>..]&, rd: i64, imm16: i64, shift: i64 = 0) {
    w32(out, 0x52800000 | (shift << 21) | ((imm16 & 65535) << 5) | rd);
}
fn movk_w(out: u8[>..]&, rd: i64, imm16: i64, shift: i64) {
    w32(out, 0x72800000 | (shift << 21) | ((imm16 & 65535) << 5) | rd);
}

fn imm64(out: u8[>..]&, rd: i64, val: u64) {
    if val == 0 { movz_x(out, rd, 0, 0); return; }
    var first = true;
    for i in 4 {
        let part = ((val >> (16 * i)) & 65535) as i64;
        if part == 0 { continue; }
        if first { movz_x(out, rd, part, i); first = false; }
        else { movk_x(out, rd, part, i); }
    }
}
fn imm32(out: u8[>..]&, rd: i64, val: i64) {
    let u = (val as u64) & 0xffffffff;
    let lo = (u & 65535) as i64;
    let hi = ((u >> 16) & 65535) as i64;
    if hi == 0 { movz_w(out, rd, lo, 0); }
    else if lo == 0 { movz_w(out, rd, hi, 1); }
    else { movz_w(out, rd, lo, 0); movk_w(out, rd, hi, 1); }
}

fn add_imm(out: u8[>..]&, rd: i64, rn: i64, imm: i64) {
    assert(imm >= 0 && imm < 4096);
    w32(out, 0x91000000 | (imm << 10) | (rn << 5) | rd);
}
fn sub_imm(out: u8[>..]&, rd: i64, rn: i64, imm: i64) {
    assert(imm >= 0 && imm < 4096);
    w32(out, 0xd1000000 | (imm << 10) | (rn << 5) | rd);
}
fn subs_imm(out: u8[>..]&, rd: i64, rn: i64, imm: i64) {
    assert(imm >= 0 && imm < 4096);
    w32(out, 0xf1000000 | (imm << 10) | (rn << 5) | rd);
}
fn add_w_imm(out: u8[>..]&, rd: i64, rn: i64, imm: i64) {
    assert(imm >= 0 && imm < 4096);
    w32(out, 0x11000000 | (imm << 10) | (rn << 5) | rd);
}
fn cmp_imm(out: u8[>..]&, rn: i64, imm: i64) { subs_imm(out, 31, rn, imm); }
fn cmp_w_imm(out: u8[>..]&, rn: i64, imm: i64) {
    assert(imm >= 0 && imm < 4096);
    w32(out, 0x7100001f | (imm << 10) | (rn << 5));
}
fn add_x(out: u8[>..]&, rd: i64, rn: i64, rm: i64, lsl_amt: i64 = 0) {
    w32(out, 0x8b000000 | (rm << 16) | (lsl_amt << 10) | (rn << 5) | rd);
}
fn sub_x(out: u8[>..]&, rd: i64, rn: i64, rm: i64) {
    w32(out, 0xcb000000 | (rm << 16) | (rn << 5) | rd);
}
fn cmp_x(out: u8[>..]&, rn: i64, rm: i64) { w32(out, 0xeb00001f | (rm << 16) | (rn << 5)); }
fn cmp_w(out: u8[>..]&, rn: i64, rm: i64) { w32(out, 0x6b00001f | (rm << 16) | (rn << 5)); }
fn orr_x(out: u8[>..]&, rd: i64, rn: i64, rm: i64, lsl_amt: i64 = 0) {
    w32(out, 0xaa000000 | (rm << 16) | (lsl_amt << 10) | (rn << 5) | rd);
}
fn orr_w(out: u8[>..]&, rd: i64, rn: i64, rm: i64, lsl_amt: i64 = 0) {
    w32(out, 0x2a000000 | (rm << 16) | (lsl_amt << 10) | (rn << 5) | rd);
}
fn and_w(out: u8[>..]&, rd: i64, rn: i64, rm: i64) { w32(out, 0x0a000000 | (rm << 16) | (rn << 5) | rd); }
fn eor_w(out: u8[>..]&, rd: i64, rn: i64, rm: i64) { w32(out, 0x4a000000 | (rm << 16) | (rn << 5) | rd); }
fn tst_w(out: u8[>..]&, rn: i64, rm: i64) { w32(out, 0x6a00001f | (rm << 16) | (rn << 5)); }
fn tst_x(out: u8[>..]&, rn: i64, rm: i64) { w32(out, 0xea00001f | (rm << 16) | (rn << 5)); }
fn lsr_x_imm(out: u8[>..]&, rd: i64, rn: i64, shift: i64) {
    // UBFM Xd, Xn, #shift, #63
    w32(out, 0xd340fc00 | (shift << 16) | (rn << 5) | rd);
}
fn lsl_x_imm(out: u8[>..]&, rd: i64, rn: i64, shift: i64) {
    // UBFM Xd, Xn, #(64 - shift), #(63 - shift)
    w32(out, 0xd3400000 | (((64 - shift) & 63) << 16) | ((63 - shift) << 10) | (rn << 5) | rd);
}
fn lsl_x_reg(out: u8[>..]&, rd: i64, rn: i64, rm: i64) { w32(out, 0x9ac02000 | (rm << 16) | (rn << 5) | rd); }
fn and_x_low6(out: u8[>..]&, rd: i64, rn: i64) {
    // and xD, xN, #63 (N=1, immr=0, imms=5)
    w32(out, 0x92401400 | (rn << 5) | rd);
}
fn and_x_1(out: u8[>..]&, rd: i64, rn: i64) {
    // and xD, xN, #1 (N=1, immr=0, imms=0)
    w32(out, 0x92400000 | (rn << 5) | rd);
}
fn and_w_ff(out: u8[>..]&, rd: i64, rn: i64) {
    // and wD, wN, #0xff (N=0, immr=0, imms=7)
    w32(out, 0x12001c00 | (rn << 5) | rd);
}
fn csel_x(out: u8[>..]&, rd: i64, rn: i64, rm: i64, c: i64) {
    w32(out, 0x9a800000 | (rm << 16) | (c << 12) | (rn << 5) | rd);
}
fn cset_x(out: u8[>..]&, rd: i64, c: i64) {
    // CSINC Xd, XZR, XZR, invert(c)
    w32(out, 0x9a9f07e0 | ((c ^ 1) << 12) | rd);
}

// Loads & stores
fn ldr_x(out: u8[>..]&, rt: i64, rn: i64, off: i64) {
    assert(off >= 0 && (off & 7) == 0 && off < 32768);
    w32(out, 0xf9400000 | ((off >> 3) << 10) | (rn << 5) | rt);
}
fn str_x(out: u8[>..]&, rt: i64, rn: i64, off: i64) {
    assert(off >= 0 && (off & 7) == 0 && off < 32768);
    w32(out, 0xf9000000 | ((off >> 3) << 10) | (rn << 5) | rt);
}
fn ldr_w(out: u8[>..]&, rt: i64, rn: i64, off: i64) {
    assert(off >= 0 && (off & 3) == 0 && off < 16384);
    w32(out, 0xb9400000 | ((off >> 2) << 10) | (rn << 5) | rt);
}
fn str_w(out: u8[>..]&, rt: i64, rn: i64, off: i64) {
    assert(off >= 0 && (off & 3) == 0 && off < 16384);
    w32(out, 0xb9000000 | ((off >> 2) << 10) | (rn << 5) | rt);
}
fn ldrb(out: u8[>..]&, rt: i64, rn: i64, off: i64) {
    assert(off >= 0 && off < 4096);
    w32(out, 0x39400000 | (off << 10) | (rn << 5) | rt);
}
fn strb(out: u8[>..]&, rt: i64, rn: i64, off: i64) {
    assert(off >= 0 && off < 4096);
    w32(out, 0x39000000 | (off << 10) | (rn << 5) | rt);
}
fn ldrsb_w(out: u8[>..]&, rt: i64, rn: i64, off: i64) {
    assert(off >= 0 && off < 4096);
    w32(out, 0x39c00000 | (off << 10) | (rn << 5) | rt);
}
fn ldr_x_idx(out: u8[>..]&, rt: i64, rn: i64, rm: i64) {
    // ldr xT, [xN, xM, lsl #3]
    w32(out, 0xf8607800 | (rm << 16) | (rn << 5) | rt);
}
fn str_x_idx(out: u8[>..]&, rt: i64, rn: i64, rm: i64) {
    // str xT, [xN, xM, lsl #3]
    w32(out, 0xf8207800 | (rm << 16) | (rn << 5) | rt);
}
fn ldrb_idx(out: u8[>..]&, rt: i64, rn: i64, rm: i64) {
    // ldrb wT, [xN, xM]
    w32(out, 0x38606800 | (rm << 16) | (rn << 5) | rt);
}
fn ldrh_idx(out: u8[>..]&, rt: i64, rn: i64, rm: i64) {
    // ldrh wT, [xN, xM, lsl #1]
    w32(out, 0x78607800 | (rm << 16) | (rn << 5) | rt);
}
fn strh_idx(out: u8[>..]&, rt: i64, rn: i64, rm: i64) {
    // strh wT, [xN, xM, lsl #1]
    w32(out, 0x78207800 | (rm << 16) | (rn << 5) | rt);
}
fn stp_x(out: u8[>..]&, rt1: i64, rt2: i64, rn: i64, off: i64) {
    assert((off & 7) == 0 && off >= -512 && off <= 504);
    let imm7 = (off >> 3) & 127;
    w32(out, 0xa9000000 | (imm7 << 15) | (rt2 << 10) | (rn << 5) | rt1);
}
fn ldp_x(out: u8[>..]&, rt1: i64, rt2: i64, rn: i64, off: i64) {
    assert((off & 7) == 0 && off >= -512 && off <= 504);
    let imm7 = (off >> 3) & 127;
    w32(out, 0xa9400000 | (imm7 << 15) | (rt2 << 10) | (rn << 5) | rt1);
}
fn stp_pre(out: u8[>..]&, rt1: i64, rt2: i64, rn: i64, off: i64) {
    assert((off & 7) == 0 && off >= -512 && off <= 504);
    let imm7 = (off >> 3) & 127;
    w32(out, 0xa9800000 | (imm7 << 15) | (rt2 << 10) | (rn << 5) | rt1);
}
fn ldp_post(out: u8[>..]&, rt1: i64, rt2: i64, rn: i64, off: i64) {
    assert((off & 7) == 0 && off >= -512 && off <= 504);
    let imm7 = (off >> 3) & 127;
    w32(out, 0xa8c00000 | (imm7 << 15) | (rt2 << 10) | (rn << 5) | rt1);
}

// Floating-point helpers (d0..d7)
fn fmov_d_x(out: u8[>..]&, dd: i64, xn: i64) { w32(out, 0x9e670000 | (xn << 5) | dd); }
fn fmov_x_d(out: u8[>..]&, xd: i64, dn: i64) { w32(out, 0x9e660000 | (dn << 5) | xd); }
fn fadd_d(out: u8[>..]&, dd: i64, dn: i64, dm: i64) { w32(out, 0x1e602800 | (dm << 16) | (dn << 5) | dd); }
fn fsub_d(out: u8[>..]&, dd: i64, dn: i64, dm: i64) { w32(out, 0x1e603800 | (dm << 16) | (dn << 5) | dd); }
fn fmul_d(out: u8[>..]&, dd: i64, dn: i64, dm: i64) { w32(out, 0x1e600800 | (dm << 16) | (dn << 5) | dd); }
fn fdiv_d(out: u8[>..]&, dd: i64, dn: i64, dm: i64) { w32(out, 0x1e601800 | (dm << 16) | (dn << 5) | dd); }
fn fneg_d(out: u8[>..]&, dd: i64, dn: i64) { w32(out, 0x1e614000 | (dn << 5) | dd); }
fn fcmp_d(out: u8[>..]&, dn: i64, dm: i64) { w32(out, 0x1e602000 | (dm << 16) | (dn << 5)); }
fn fcmp_d_zero(out: u8[>..]&, dn: i64) { w32(out, 0x1e602008 | (dn << 5)); }
fn fcvtzs_w_d(out: u8[>..]&, wd: i64, dn: i64) { w32(out, 0x1e780000 | (dn << 5) | wd); }
fn fcvtzs_x_d(out: u8[>..]&, xd: i64, dn: i64) { w32(out, 0x9e780000 | (dn << 5) | xd); }
fn scvtf_d_w(out: u8[>..]&, dd: i64, wn: i64) { w32(out, 0x1e620000 | (wn << 5) | dd); }
fn ucvtf_d_w(out: u8[>..]&, dd: i64, wn: i64) { w32(out, 0x1e630000 | (wn << 5) | dd); }
fn scvtf_d_x(out: u8[>..]&, dd: i64, xn: i64) { w32(out, 0x9e620000 | (xn << 5) | dd); }

// Branches & calls
fn br_x(out: u8[>..]&, rn: i64) { w32(out, 0xd61f0000 | (rn << 5)); }
fn blr_x(out: u8[>..]&, rn: i64) { w32(out, 0xd63f0000 | (rn << 5)); }
fn ret_ins(out: u8[>..]&) { w32(out, 0xd65f03c0); }

fn b_uncond(delta: i64) -> i64 {
    assert((delta & 3) == 0 && delta >= -134217728 && delta < 134217728);
    return 0x14000000 | ((delta >> 2) & 0x3ffffff);
}
fn b_cond(delta: i64, c: i64) -> i64 {
    assert((delta & 3) == 0 && delta >= -1048576 && delta < 1048576);
    return 0x54000000 | (((delta >> 2) & 0x7ffff) << 5) | c;
}
fn cbz_x(delta: i64, rt: i64) -> i64 {
    assert((delta & 3) == 0 && delta >= -1048576 && delta < 1048576);
    return 0xb4000000 | (((delta >> 2) & 0x7ffff) << 5) | rt;
}
fn cbnz_x(delta: i64, rt: i64) -> i64 {
    assert((delta & 3) == 0 && delta >= -1048576 && delta < 1048576);
    return 0xb5000000 | (((delta >> 2) & 0x7ffff) << 5) | rt;
}
fn cbnz_w(delta: i64, rt: i64) -> i64 {
    assert((delta & 3) == 0 && delta >= -1048576 && delta < 1048576);
    return 0x35000000 | (((delta >> 2) & 0x7ffff) << 5) | rt;
}
fn cbz_w(delta: i64, rt: i64) -> i64 {
    assert((delta & 3) == 0 && delta >= -1048576 && delta < 1048576);
    return 0x34000000 | (((delta >> 2) & 0x7ffff) << 5) | rt;
}
fn tbnz_x(delta: i64, rt: i64, bit: i64) -> i64 {
    assert((delta & 3) == 0 && delta >= -32768 && delta < 32768);
    let b5 = (bit >> 5) & 1;
    let b40 = bit & 31;
    return 0x37000000 | (b5 << 31) | (b40 << 19) | (((delta >> 2) & 0x3fff) << 5) | rt;
}
fn tbz_x(delta: i64, rt: i64, bit: i64) -> i64 {
    assert((delta & 3) == 0 && delta >= -32768 && delta < 32768);
    let b5 = (bit >> 5) & 1;
    let b40 = bit & 31;
    return 0x36000000 | (b5 << 31) | (b40 << 19) | (((delta >> 2) & 0x3fff) << 5) | rt;
}

// Helper for small forward jumps inside stubs/sequences
fn emit_b_placeholder(out: u8[>..]&) -> i64 { let p = out.len; w32(out, 0); return p; }
fn patch_b(out: u8[>..]&, at: i64, target: i64) { patch_u32(out, at, b_uncond(target - at)); }
fn patch_b_cond(out: u8[>..]&, at: i64, c: i64, target: i64) { patch_u32(out, at, b_cond(target - at, c)); }
fn patch_cbz_x(out: u8[>..]&, at: i64, rt: i64, target: i64) { patch_u32(out, at, cbz_x(target - at, rt)); }
fn patch_cbnz_x(out: u8[>..]&, at: i64, rt: i64, target: i64) { patch_u32(out, at, cbnz_x(target - at, rt)); }
fn patch_cbnz_w(out: u8[>..]&, at: i64, rt: i64, target: i64) { patch_u32(out, at, cbnz_w(target - at, rt)); }
fn patch_cbz_w(out: u8[>..]&, at: i64, rt: i64, target: i64) { patch_u32(out, at, cbz_w(target - at, rt)); }
fn patch_tbnz_x(out: u8[>..]&, at: i64, rt: i64, bit: i64, target: i64) { patch_u32(out, at, tbnz_x(target - at, rt, bit)); }

// Compute node_ptr = x20 + id * 48 (where id is in low 32 bits of reg_id; clobbers reg_tmp).
fn emit_node_ptr(out: u8[>..]&, rd: i64, reg_id: i64, reg_tmp: i64) {
    mov_w(out, reg_tmp, reg_id);
    add_x(out, reg_tmp, reg_tmp, reg_tmp, 1); // id * 3
    add_x(out, rd, 20, reg_tmp, 4);           // x20 + id * 48
}

// Canonicalize IEEE-754 double bits in rd so NaNs never collide with NaN-box tags.
fn emit_canon_nan(out: u8[>..]&, rd: i64, tmp: i64) {
    cmp_x(out, rd, 27);
    let ok = emit_b_placeholder(out);
    imm64(out, tmp, 0x7ff8000000000000);
    mov_x(out, rd, tmp);
    patch_b_cond(out, ok, cond::LO, out.len);
}

// Call bbp_jit_method_yield_asm with yield opcode `op` without pushing to CPU RAS
// (pairs with `br x30` in resume_asm and `ret` in yield_asm for zero RAS mispredicts).
fn emit_yield_call(out: u8[>..]&, op: i64) {
    movz_x(out, 0, op);
    w32(out, 0x1000007e); // adr x30, .+12
    ldr_x(out, 16, 19, ctx_off::YieldFn);
    br_x(out, 16);
}

// ---- Shared ARM64 Fast-Path Stubs ----

struct StubOffsets {
    get_named:       i64 = 0,
    set_named:       i64 = 0,
    get_global:      i64 = 0,
    get_elem:        i64 = 0,
    set_elem:        i64 = 0,
    call:            i64 = 0,
    call_method:     i64 = 0,
    alloc_node:      i64 = 0,
    alloc_clos:      i64 = 0,
    strict_eq:       i64 = 0,
    truthy:          i64 = 0,
    typeof_op:       i64 = 0,
    binary_slow:     i64 = 0,
    append:          i64 = 0,
    array_iter_step: i64 = 0,
}

fn align16(out: u8[>..]&) {
    while (out.len & 15) != 0 { w32(out, 0xd503201f); } // nop
}

// Emit check: value in `reg` is not Accessor (and optionally not Empty).
// Uses x14/x15 as scratch; preserves x0 so a miss keeps receiver/ic_id intact.
fn emit_check_reg_not_accessor(out: u8[>..]&, reg: i64, misses: i64[>..]&, check_empty: bool = false) {
    lsr_x_imm(out, 15, reg, 32);
    imm32(out, 16, high_word::Accessor);
    cmp_w(out, 15, 16);
    misses.push(emit_b_placeholder(out)); // patched with cond::EQ
    if check_empty {
        imm32(out, 16, high_word::Empty);
        cmp_w(out, 15, 16);
        misses.push(emit_b_placeholder(out)); // patched with cond::EQ
    }
}

fn emit_stubs(out: u8[>..]&) -> StubOffsets {
    var s = StubOffsets {};

    // 1. stub_get_named: x0=receiver, w1=ic_id, w2=site_pc, x3=name_val -> x0=value
    // 2-way polymorphic IC (slot 0 = ic_id, slot 1 = ic_id+1 in same 64B cache line).
    align16(out);
    s.get_named = out.len;
    {
        var miss_ne:  i64[>..] = [];
        var miss_hs:  i64[>..] = [];
        var miss_eq:  i64[>..] = [];
        var retry_ne: i64[>..] = [];
        var retry_hs: i64[>..] = [];
        var retry_eq: i64[>..] = [];
        // x11 = ic_ptr = x23 + (ic_id << 5); w17 = way (0 or 1)
        add_x(out, 11, 23, 1, 5);
        movz_w(out, 17, 0);
        // Classify receiver tag ONCE before probing IC ways:
        // x8 = 1 if Object (with x9 = node_ptr), else 0 (with w9 = high_word)
        lsr_x_imm(out, 9, 0, 32);
        imm32(out, 10, high_word::Object);
        cmp_w(out, 9, 10);
        let recv_not_obj = emit_b_placeholder(out);
        mov_w(out, 9, 0);
        ldr_x(out, 10, 19, ctx_off::NodesHdr);
        ldr_x(out, 10, 10, 8);
        cmp_x(out, 9, 10); miss_hs.push(emit_b_placeholder(out));
        emit_node_ptr(out, 9, 0, 10);
        movz_w(out, 8, 1);
        let start_probe = emit_b_placeholder(out);
        patch_b_cond(out, recv_not_obj, cond::NE, out.len);
        movz_w(out, 8, 0);

        let probe_ic = out.len;
        patch_b(out, start_probe, probe_ic);
        // Check ic.reclaim == ctx.reclaims and ic.mode != 0 (stale/empty stops immediately)
        ldr_w(out, 12, 11, 20);
        ldr_w(out, 13, 19, ctx_off::Reclaims);
        cmp_w(out, 12, 13); miss_ne.push(emit_b_placeholder(out));
        ldrb(out, 12, 11, 24);
        cmp_w_imm(out, 12, 0); miss_eq.push(emit_b_placeholder(out));
        let not_object = emit_b_placeholder(out); // cbz w8

        // Object receiver (x9 = node_ptr)
        ldrsb_w(out, 13, 11, 25);
        // Fast check ArrayLength (mode == 7)
        cmp_w_imm(out, 12, ic_mode::ArrayLength);
        let not_arrlen = emit_b_placeholder(out);
        ldrsb_w(out, 14, 9, 0);
        cmp_w_imm(out, 14, node_kind::Array); retry_ne.push(emit_b_placeholder(out));
        ldr_w(out, 14, 9, 20); // rec.length
        ucvtf_d_w(out, 0, 14);
        fmov_x_d(out, 0, 0);
        ret_ins(out);
        patch_b_cond(out, not_arrlen, cond::NE, out.len);
        // Check rec.kind == ic.kind
        ldrsb_w(out, 14, 9, 0);
        cmp_w(out, 14, 13); retry_ne.push(emit_b_placeholder(out));
        // Check OwnDict (mode == 13)
        cmp_w_imm(out, 12, ic_mode::OwnDict);
        let not_dict = emit_b_placeholder(out);
        ldrb(out, 14, 9, 1);
        movz_w(out, 15, node_flag::Initialized | node_flag::Indexed);
        and_w(out, 14, 14, 15);
        cmp_w_imm(out, 14, node_flag::Initialized); retry_ne.push(emit_b_placeholder(out));
        ldr_w(out, 14, 11, 12); // ic.aux (dict index)
        ldr_w(out, 15, 9, 8);   // rec.key_count
        cmp_w(out, 14, 15); retry_hs.push(emit_b_placeholder(out));
        ldr_w(out, 15, 9, 12);  // rec.keys
        add_x(out, 14, 14, 15);
        add_x(out, 14, 14, 14, 4); // * 17
        ldr_x(out, 15, 19, ctx_off::PropertiesBase);
        add_x(out, 14, 15, 14);
        ldr_x(out, 15, 14, 0);  // entry.key
        ldr_x(out, 10, 11, 0);  // ic.val
        cmp_x(out, 15, 10); retry_ne.push(emit_b_placeholder(out));
        ldr_x(out, 14, 14, 8);  // entry.value
        emit_check_reg_not_accessor(out, 14, miss_eq);
        mov_x(out, 0, 14);
        ret_ins(out);
        patch_b_cond(out, not_dict, cond::NE, out.len);
        // Shaped modes (1..6): check !(rec.flags & (Initialized | Indexed)) && rec.shape == ic.shape
        ldrb(out, 14, 9, 1);
        movz_w(out, 15, node_flag::Initialized | node_flag::Indexed);
        tst_w(out, 14, 15); retry_ne.push(emit_b_placeholder(out));
        ldr_w(out, 14, 9, 8);
        ldr_w(out, 15, 11, 8);
        cmp_w(out, 14, 15); retry_ne.push(emit_b_placeholder(out));
        // Dispatch on mode (1..6)
        cmp_w_imm(out, 12, ic_mode::OwnInline0);
        let n_m1 = emit_b_placeholder(out);
        ldr_x(out, 14, 9, 32);
        emit_check_reg_not_accessor(out, 14, miss_eq);
        mov_x(out, 0, 14); ret_ins(out);
        patch_b_cond(out, n_m1, cond::NE, out.len);

        cmp_w_imm(out, 12, ic_mode::OwnInline1);
        let n_m2 = emit_b_placeholder(out);
        ldr_x(out, 14, 9, 40);
        emit_check_reg_not_accessor(out, 14, miss_eq);
        mov_x(out, 0, 14); ret_ins(out);
        patch_b_cond(out, n_m2, cond::NE, out.len);

        cmp_w_imm(out, 12, ic_mode::OwnInline2);
        let n_m3 = emit_b_placeholder(out);
        ldr_x(out, 14, 9, 16);
        emit_check_reg_not_accessor(out, 14, miss_eq);
        mov_x(out, 0, 14); ret_ins(out);
        patch_b_cond(out, n_m3, cond::NE, out.len);

        cmp_w_imm(out, 12, ic_mode::OwnInline3);
        let n_m4 = emit_b_placeholder(out);
        ldr_x(out, 14, 9, 24);
        emit_check_reg_not_accessor(out, 14, miss_eq);
        mov_x(out, 0, 14); ret_ins(out);
        patch_b_cond(out, n_m4, cond::NE, out.len);

        cmp_w_imm(out, 12, ic_mode::OwnOverflow);
        let n_m5 = emit_b_placeholder(out);
        ldr_w(out, 14, 9, 12);
        ldr_w(out, 15, 11, 12);
        add_x(out, 14, 14, 15);
        ldr_x_idx(out, 14, 21, 14);
        emit_check_reg_not_accessor(out, 14, miss_eq);
        mov_x(out, 0, 14); ret_ins(out);
        patch_b_cond(out, n_m5, cond::NE, out.len);

        cmp_w_imm(out, 12, ic_mode::ProtoValue);
        retry_ne.push(emit_b_placeholder(out));
        ldr_w(out, 14, 11, 16);
        ldr_w(out, 15, 19, ctx_off::ProtoEpoch);
        cmp_w(out, 14, 15); retry_ne.push(emit_b_placeholder(out));
        ldrb(out, 14, 9, 1);
        movz_w(out, 15, parent_bits::Mask);
        and_w(out, 14, 14, 15);
        ldrb(out, 15, 11, 26);
        cmp_w(out, 14, 15); retry_ne.push(emit_b_placeholder(out));
        cmp_w_imm(out, 15, parent_bits::Object);
        let p_ok = emit_b_placeholder(out);
        ldr_w(out, 14, 9, 4);
        ldr_w(out, 15, 11, 12);
        cmp_w(out, 14, 15); retry_ne.push(emit_b_placeholder(out));
        patch_b_cond(out, p_ok, cond::NE, out.len);
        ldr_x(out, 0, 11, 0);
        ret_ins(out);

        // Non-object receiver (Number, Bool, String): modes 14..17
        patch_cbz_w(out, not_object, 8, out.len);
        cmp_w_imm(out, 12, ic_mode::StringLength);
        let not_strlen = emit_b_placeholder(out);
        imm32(out, 10, high_word::String);
        cmp_w(out, 9, 10); retry_ne.push(emit_b_placeholder(out));
        mov_w(out, 14, 0);
        ldr_x(out, 15, 19, ctx_off::StringsLen);
        cmp_x(out, 14, 15); miss_hs.push(emit_b_placeholder(out));
        add_x(out, 14, 14, 14, 2);
        ldr_x(out, 15, 19, ctx_off::StringsBase);
        add_x(out, 14, 15, 14, 1);
        ldr_w(out, 14, 14, 4);
        ucvtf_d_w(out, 0, 14);
        fmov_x_d(out, 0, 0);
        ret_ins(out);
        patch_b_cond(out, not_strlen, cond::NE, out.len);

        ldr_w(out, 14, 11, 16);
        ldr_w(out, 15, 19, ctx_off::ProtoEpoch);
        cmp_w(out, 14, 15); retry_ne.push(emit_b_placeholder(out));

        cmp_w_imm(out, 12, ic_mode::NumberProtoValue);
        let not_nump = emit_b_placeholder(out);
        cmp_x(out, 0, 27); retry_hs.push(emit_b_placeholder(out));
        ldr_x(out, 0, 11, 0); ret_ins(out);
        patch_b_cond(out, not_nump, cond::NE, out.len);

        cmp_w_imm(out, 12, ic_mode::StringProtoValue);
        let not_strp = emit_b_placeholder(out);
        imm32(out, 10, high_word::String);
        cmp_w(out, 9, 10); retry_ne.push(emit_b_placeholder(out));
        ldr_x(out, 0, 11, 0); ret_ins(out);
        patch_b_cond(out, not_strp, cond::NE, out.len);

        cmp_w_imm(out, 12, ic_mode::BoolProtoValue);
        retry_ne.push(emit_b_placeholder(out));
        imm32(out, 10, high_word::Bool);
        cmp_w(out, 9, 10); retry_ne.push(emit_b_placeholder(out));
        ldr_x(out, 0, 11, 0); ret_ins(out);

        let retry = out.len;
        for p in retry_ne { patch_b_cond(out, p, cond::NE, retry); }
        for p in retry_hs { patch_b_cond(out, p, cond::HS, retry); }
        for p in retry_eq { patch_b_cond(out, p, cond::EQ, retry); }
        let give_up = emit_b_placeholder(out); // cbnz w17
        movz_w(out, 17, 1);
        add_imm(out, 11, 11, 32);
        w32(out, b_uncond(probe_ic - out.len));

        let miss = out.len;
        patch_cbnz_w(out, give_up, 17, miss);
        for p in miss_ne { patch_b_cond(out, p, cond::NE, miss); }
        for p in miss_hs { patch_b_cond(out, p, cond::HS, miss); }
        for p in miss_eq { patch_b_cond(out, p, cond::EQ, miss); }
        stp_pre(out, 29, 30, 31, -16);
        stp_x(out, 0, 1, 19, ctx_off::Arg0); // receiver, ic_id
        stp_x(out, 2, 3, 19, ctx_off::Arg2); // site_pc, name_val
        emit_yield_call(out, yield_op::GetNamedMiss);
        ldp_post(out, 29, 30, 31, 16);
        ret_ins(out);
    }

    // 2. stub_set_named: x0=obj, x1=val, w2=ic_id, w3=site_pc, x4=name_val, w5=strict -> x0=val
    align16(out);
    s.set_named = out.len;
    {
        var miss_ne: i64[>..] = [];
        var miss_hs: i64[>..] = [];
        var miss_lt: i64[>..] = [];
        var miss_eq: i64[>..] = [];
        // Check obj is Object
        lsr_x_imm(out, 9, 0, 32);
        imm32(out, 10, high_word::Object);
        cmp_w(out, 9, 10); miss_ne.push(emit_b_placeholder(out));
        // o = w0: check o >= min_writable && o < nodes_len
        mov_w(out, 9, 0);
        ldr_x(out, 10, 19, ctx_off::MinWritable);
        cmp_x(out, 9, 10); miss_lt.push(emit_b_placeholder(out));
        ldr_x(out, 10, 19, ctx_off::NodesHdr);
        ldr_x(out, 10, 10, 8);
        cmp_x(out, 9, 10); miss_hs.push(emit_b_placeholder(out));
        // Check proto_watch bitmap: if o < proto_watch_bits && bit set -> miss
        ldr_x(out, 10, 19, ctx_off::ProtoWatchBits);
        cmp_x(out, 9, 10);
        let skip_watch = emit_b_placeholder(out);
        ldr_x(out, 10, 19, ctx_off::ProtoWatchBase);
        lsr_x_imm(out, 11, 9, 6);
        ldr_x_idx(out, 12, 10, 11);
        and_x_low6(out, 11, 9);
        movz_x(out, 13, 1);
        lsl_x_reg(out, 13, 13, 11);
        tst_x(out, 12, 13); miss_ne.push(emit_b_placeholder(out));
        patch_b_cond(out, skip_watch, cond::HS, out.len);
        // x9 = node_ptr, x11 = ic_ptr
        emit_node_ptr(out, 9, 0, 10);
        add_x(out, 11, 23, 2, 5);
        // Check ic.reclaim == ctx.reclaims
        ldr_w(out, 12, 11, 20);
        ldr_w(out, 13, 19, ctx_off::Reclaims);
        cmp_w(out, 12, 13); miss_ne.push(emit_b_placeholder(out));
        // Check rec.kind == Object, !(flags & (Initialized | Indexed)), rec.shape == ic.shape
        ldrsb_w(out, 14, 9, 0);
        cmp_w_imm(out, 14, node_kind::Object); miss_ne.push(emit_b_placeholder(out));
        ldrb(out, 14, 9, 1);
        movz_w(out, 15, node_flag::Initialized | node_flag::Indexed);
        tst_w(out, 14, 15); miss_ne.push(emit_b_placeholder(out));
        ldr_w(out, 14, 9, 8);
        ldr_w(out, 15, 11, 8);
        cmp_w(out, 14, 15); miss_ne.push(emit_b_placeholder(out));
        ldrb(out, 12, 11, 24);
        // Check existing value is neither Accessor nor Empty, then store x1
        // Helper macro-like sequence per mode:
        cmp_w_imm(out, 12, ic_mode::WriteInline0);
        let n_w0 = emit_b_placeholder(out);
        ldr_x(out, 14, 9, 32);
        lsr_x_imm(out, 14, 14, 32);
        imm32(out, 15, high_word::Accessor); cmp_w(out, 14, 15); miss_eq.push(emit_b_placeholder(out));
        imm32(out, 15, high_word::Empty); cmp_w(out, 14, 15); miss_eq.push(emit_b_placeholder(out));
        str_x(out, 1, 9, 32);
        mov_x(out, 0, 1); ret_ins(out);
        patch_b_cond(out, n_w0, cond::NE, out.len);

        cmp_w_imm(out, 12, ic_mode::WriteInline1);
        let n_w1 = emit_b_placeholder(out);
        ldr_x(out, 14, 9, 40);
        lsr_x_imm(out, 14, 14, 32);
        imm32(out, 15, high_word::Accessor); cmp_w(out, 14, 15); miss_eq.push(emit_b_placeholder(out));
        imm32(out, 15, high_word::Empty); cmp_w(out, 14, 15); miss_eq.push(emit_b_placeholder(out));
        str_x(out, 1, 9, 40);
        mov_x(out, 0, 1); ret_ins(out);
        patch_b_cond(out, n_w1, cond::NE, out.len);

        cmp_w_imm(out, 12, ic_mode::WriteInline2);
        let n_w2 = emit_b_placeholder(out);
        ldr_x(out, 14, 9, 16);
        lsr_x_imm(out, 14, 14, 32);
        imm32(out, 15, high_word::Accessor); cmp_w(out, 14, 15); miss_eq.push(emit_b_placeholder(out));
        imm32(out, 15, high_word::Empty); cmp_w(out, 14, 15); miss_eq.push(emit_b_placeholder(out));
        str_x(out, 1, 9, 16);
        mov_x(out, 0, 1); ret_ins(out);
        patch_b_cond(out, n_w2, cond::NE, out.len);

        cmp_w_imm(out, 12, ic_mode::WriteInline3);
        let n_w3 = emit_b_placeholder(out);
        ldr_x(out, 14, 9, 24);
        lsr_x_imm(out, 14, 14, 32);
        imm32(out, 15, high_word::Accessor); cmp_w(out, 14, 15); miss_eq.push(emit_b_placeholder(out));
        imm32(out, 15, high_word::Empty); cmp_w(out, 14, 15); miss_eq.push(emit_b_placeholder(out));
        str_x(out, 1, 9, 24);
        mov_x(out, 0, 1); ret_ins(out);
        patch_b_cond(out, n_w3, cond::NE, out.len);

        cmp_w_imm(out, 12, ic_mode::WriteOverflow);
        miss_ne.push(emit_b_placeholder(out));
        ldr_w(out, 14, 9, 12);
        ldr_w(out, 15, 11, 12);
        add_x(out, 13, 14, 15);
        ldr_x_idx(out, 14, 21, 13);
        lsr_x_imm(out, 14, 14, 32);
        imm32(out, 15, high_word::Accessor); cmp_w(out, 14, 15); miss_eq.push(emit_b_placeholder(out));
        imm32(out, 15, high_word::Empty); cmp_w(out, 14, 15); miss_eq.push(emit_b_placeholder(out));
        str_x_idx(out, 1, 21, 13);
        mov_x(out, 0, 1); ret_ins(out);

        let miss = out.len;
        for p in miss_ne { patch_b_cond(out, p, cond::NE, miss); }
        for p in miss_hs { patch_b_cond(out, p, cond::HS, miss); }
        for p in miss_lt { patch_b_cond(out, p, cond::LT, miss); }
        for p in miss_eq { patch_b_cond(out, p, cond::EQ, miss); }
        stp_pre(out, 29, 30, 31, -16);
        stp_x(out, 0, 1, 19, ctx_off::Arg0); // obj, val
        stp_x(out, 2, 3, 19, ctx_off::Arg2); // ic_id, site_pc
        stp_x(out, 4, 5, 19, ctx_off::Arg4); // name_val, strict
        emit_yield_call(out, yield_op::SetNamedMiss);
        ldp_post(out, 29, 30, 31, 16);
        ret_ins(out);
    }

    // 3. stub_get_global: w0=ic_id, w1=site_pc, x2=name_val, w3=throws -> x0=value
    // Supports OwnShape, OwnDict (on globalThis), and LexicalCell (on job.lexicals)!
    align16(out);
    s.get_global = out.len;
    {
        var miss_ne:  i64[>..] = [];
        var miss_hs:  i64[>..] = [];
        var miss_eq:  i64[>..] = [];
        var miss_neg: i64[>..] = [];
        add_x(out, 11, 23, 0, 5); // ic_ptr
        ldr_w(out, 12, 11, 20);
        ldr_w(out, 13, 19, ctx_off::Reclaims);
        cmp_w(out, 12, 13); miss_ne.push(emit_b_placeholder(out));
        // Verify job.lexicals (lex_count in aux2/off 16, lex_id in pad1/off 28) matches ctx.lexicals_sig
        ldr_w(out, 14, 11, 16);
        ldr_w(out, 15, 19, ctx_off::LexicalsSig);
        cmp_w(out, 14, 15); miss_ne.push(emit_b_placeholder(out));
        ldr_w(out, 14, 11, 28);
        ldr_w(out, 15, 19, ctx_off::LexicalsSig + 4);
        cmp_w(out, 14, 15); miss_ne.push(emit_b_placeholder(out));
        ldrb(out, 12, 11, 24);
        cmp_w_imm(out, 12, 0); miss_eq.push(emit_b_placeholder(out));

        // Fast check LexicalCell (mode == 18): read initialized Binding cell directly!
        cmp_w_imm(out, 12, ic_mode::LexicalCell);
        let g_not_lex = emit_b_placeholder(out);
        ldr_x(out, 14, 11, 0); // cached cell Value (object(cid))
        emit_node_ptr(out, 9, 14, 10);
        ldrb(out, 14, 9, 1);
        movz_w(out, 15, node_flag::Initialized);
        tst_w(out, 14, 15); miss_eq.push(emit_b_placeholder(out));
        ldr_x(out, 0, 9, 32); // cell.value
        ret_ins(out);
        patch_b_cond(out, g_not_lex, cond::NE, out.len);

        // Global object modes: load global_id
        ldr_x(out, 9, 19, ctx_off::GlobalId);
        miss_neg.push(emit_b_placeholder(out)); // tbnz x9, #63
        emit_node_ptr(out, 9, 9, 10);

        // Check OwnDict (mode == 13) for dictionary globalThis!
        cmp_w_imm(out, 12, ic_mode::OwnDict);
        let g_not_dict = emit_b_placeholder(out);
        ldrb(out, 14, 9, 1);
        movz_w(out, 15, node_flag::Initialized | node_flag::Indexed);
        and_w(out, 14, 14, 15);
        cmp_w_imm(out, 14, node_flag::Initialized); miss_ne.push(emit_b_placeholder(out));
        ldr_w(out, 14, 11, 12); // ic.aux
        ldr_w(out, 15, 9, 8);   // g.key_count
        cmp_w(out, 14, 15); miss_hs.push(emit_b_placeholder(out));
        ldr_w(out, 15, 9, 12);  // g.keys
        add_x(out, 14, 14, 15);
        add_x(out, 14, 14, 14, 4); // * 17
        ldr_x(out, 15, 19, ctx_off::PropertiesBase);
        add_x(out, 14, 15, 14);
        ldr_x(out, 15, 14, 0);
        ldr_x(out, 10, 11, 0);
        cmp_x(out, 15, 10); miss_ne.push(emit_b_placeholder(out));
        ldr_x(out, 14, 14, 8);
        emit_check_reg_not_accessor(out, 14, miss_eq);
        mov_x(out, 0, 14);
        ret_ins(out);
        patch_b_cond(out, g_not_dict, cond::NE, out.len);

        // Shaped globalThis
        ldrb(out, 14, 9, 1);
        movz_w(out, 15, node_flag::Initialized | node_flag::Indexed);
        tst_w(out, 14, 15); miss_ne.push(emit_b_placeholder(out));
        ldr_w(out, 14, 9, 8);
        ldr_w(out, 15, 11, 8);
        cmp_w(out, 14, 15); miss_ne.push(emit_b_placeholder(out));

        cmp_w_imm(out, 12, ic_mode::OwnOverflow);
        let n_ov = emit_b_placeholder(out);
        ldr_w(out, 14, 9, 12);
        ldr_w(out, 15, 11, 12);
        add_x(out, 14, 14, 15);
        ldr_x_idx(out, 14, 21, 14);
        emit_check_reg_not_accessor(out, 14, miss_eq);
        mov_x(out, 0, 14); ret_ins(out);
        patch_b_cond(out, n_ov, cond::NE, out.len);

        cmp_w_imm(out, 12, ic_mode::OwnInline0);
        let n_i0 = emit_b_placeholder(out);
        ldr_x(out, 14, 9, 32); emit_check_reg_not_accessor(out, 14, miss_eq); mov_x(out, 0, 14); ret_ins(out);
        patch_b_cond(out, n_i0, cond::NE, out.len);

        cmp_w_imm(out, 12, ic_mode::OwnInline1);
        let n_i1 = emit_b_placeholder(out);
        ldr_x(out, 14, 9, 40); emit_check_reg_not_accessor(out, 14, miss_eq); mov_x(out, 0, 14); ret_ins(out);
        patch_b_cond(out, n_i1, cond::NE, out.len);

        cmp_w_imm(out, 12, ic_mode::OwnInline2);
        let n_i2 = emit_b_placeholder(out);
        ldr_x(out, 14, 9, 16); emit_check_reg_not_accessor(out, 14, miss_eq); mov_x(out, 0, 14); ret_ins(out);
        patch_b_cond(out, n_i2, cond::NE, out.len);

        cmp_w_imm(out, 12, ic_mode::OwnInline3);
        miss_ne.push(emit_b_placeholder(out));
        ldr_x(out, 14, 9, 24); emit_check_reg_not_accessor(out, 14, miss_eq); mov_x(out, 0, 14); ret_ins(out);

        let miss = out.len;
        for p in miss_ne { patch_b_cond(out, p, cond::NE, miss); }
        for p in miss_hs { patch_b_cond(out, p, cond::HS, miss); }
        for p in miss_neg { patch_tbnz_x(out, p, 9, 63, miss); }
        for p in miss_eq { patch_b_cond(out, p, cond::EQ, miss); }
        stp_pre(out, 29, 30, 31, -16);
        stp_x(out, 0, 1, 19, ctx_off::Arg0); // ic_id, site_pc
        stp_x(out, 2, 3, 19, ctx_off::Arg2); // name_val, throws
        emit_yield_call(out, yield_op::GetGlobalMiss);
        ldp_post(out, 29, 30, 31, 16);
        ret_ins(out);
    }

    // 4. stub_get_elem: x0=obj, x1=idx_val, w2=site_pc -> x0=value
    align16(out);
    s.get_elem = out.len;
    {
        var miss_ne: i64[>..] = [];
        var miss_hs: i64[>..] = [];
        var miss_eq: i64[>..] = [];
        // Check obj is Object and idx is Number
        lsr_x_imm(out, 9, 0, 32);
        imm32(out, 10, high_word::Object);
        cmp_w(out, 9, 10); miss_ne.push(emit_b_placeholder(out));
        cmp_x(out, 1, 27); miss_hs.push(emit_b_placeholder(out));
        // Convert idx to exact non-negative u32 in w10
        fmov_d_x(out, 0, 1);
        fcvtzs_w_d(out, 10, 0);
        ucvtf_d_w(out, 1, 10);
        fcmp_d(out, 0, 1); miss_ne.push(emit_b_placeholder(out));
        // Check o < nodes_len
        mov_w(out, 9, 0);
        ldr_x(out, 11, 19, ctx_off::NodesHdr);
        ldr_x(out, 11, 11, 8);
        cmp_x(out, 9, 11); miss_hs.push(emit_b_placeholder(out));
        emit_node_ptr(out, 9, 0, 11);
        // Check dense non-bitmap array: kind == Array && !(flags & Initialized) && !(function & Bitmap)
        ldrsb_w(out, 11, 9, 0);
        cmp_w_imm(out, 11, node_kind::Array); miss_ne.push(emit_b_placeholder(out));
        ldrb(out, 11, 9, 1);
        movz_w(out, 12, node_flag::Initialized);
        tst_w(out, 11, 12); miss_ne.push(emit_b_placeholder(out));
        ldr_w(out, 11, 9, 16);
        movz_w(out, 12, array_flag::Bitmap);
        tst_w(out, 11, 12); miss_ne.push(emit_b_placeholder(out));
        // Check w10 < length && w10 < count
        ldr_w(out, 11, 9, 20); cmp_w(out, 10, 11);
        let oob1 = emit_b_placeholder(out);
        ldr_w(out, 11, 9, 28); cmp_w(out, 10, 11);
        let oob2 = emit_b_placeholder(out);
        // Load values[start + w10]
        ldr_w(out, 11, 9, 24);
        add_x(out, 11, 11, 10);
        ldr_x_idx(out, 12, 21, 11);
        // Check not Accessor; if Empty -> check_clean_undef
        lsr_x_imm(out, 14, 12, 32);
        imm32(out, 15, high_word::Accessor); cmp_w(out, 14, 15); miss_eq.push(emit_b_placeholder(out));
        imm32(out, 15, high_word::Empty); cmp_w(out, 14, 15);
        let is_empty = emit_b_placeholder(out);
        mov_x(out, 0, 12);
        ret_ins(out);

        // Out-of-bounds or hole on dense array: if clean_indices && array_flags==0 && implicit parent -> undefined!
        let check_undef = out.len;
        patch_b_cond(out, oob1, cond::HS, check_undef);
        patch_b_cond(out, oob2, cond::HS, check_undef);
        patch_b_cond(out, is_empty, cond::EQ, check_undef);
        ldr_x(out, 11, 19, ctx_off::CleanIndices);
        cmp_imm(out, 11, 0); miss_eq.push(emit_b_placeholder(out));
        ldr_w(out, 11, 9, 16);
        cmp_w_imm(out, 11, 0); miss_ne.push(emit_b_placeholder(out));
        ldrb(out, 11, 9, 1);
        movz_w(out, 12, parent_bits::Mask);
        tst_w(out, 11, 12); miss_ne.push(emit_b_placeholder(out));
        imm64(out, 0, source::js_undefined().word);
        ret_ins(out);

        let miss = out.len;
        for p in miss_ne { patch_b_cond(out, p, cond::NE, miss); }
        for p in miss_hs { patch_b_cond(out, p, cond::HS, miss); }
        for p in miss_eq { patch_b_cond(out, p, cond::EQ, miss); }
        stp_pre(out, 29, 30, 31, -16);
        stp_x(out, 0, 1, 19, ctx_off::Arg0); // obj, idx_val
        str_x(out, 2, 19, ctx_off::Arg2);    // site_pc
        emit_yield_call(out, yield_op::GetElemMiss);
        ldp_post(out, 29, 30, 31, 16);
        ret_ins(out);
    }

    // 5. stub_set_elem: x0=obj, x1=idx_val, x2=val, w3=strict -> x0=val
    align16(out);
    s.set_elem = out.len;
    {
        var miss_ne: i64[>..] = [];
        var miss_hs: i64[>..] = [];
        var miss_lt: i64[>..] = [];
        var miss_eq: i64[>..] = [];
        lsr_x_imm(out, 9, 0, 32);
        imm32(out, 10, high_word::Object);
        cmp_w(out, 9, 10); miss_ne.push(emit_b_placeholder(out));
        cmp_x(out, 1, 27); miss_hs.push(emit_b_placeholder(out));
        fmov_d_x(out, 0, 1);
        fcvtzs_w_d(out, 10, 0);
        ucvtf_d_w(out, 1, 10);
        fcmp_d(out, 0, 1); miss_ne.push(emit_b_placeholder(out));
        mov_w(out, 9, 0);
        ldr_x(out, 11, 19, ctx_off::MinWritable);
        cmp_x(out, 9, 11); miss_lt.push(emit_b_placeholder(out));
        ldr_x(out, 11, 19, ctx_off::NodesHdr);
        ldr_x(out, 11, 11, 8);
        cmp_x(out, 9, 11); miss_hs.push(emit_b_placeholder(out));
        // proto_watch check
        ldr_x(out, 11, 19, ctx_off::ProtoWatchBits);
        cmp_x(out, 9, 11);
        let skip_w = emit_b_placeholder(out);
        ldr_x(out, 11, 19, ctx_off::ProtoWatchBase);
        lsr_x_imm(out, 12, 9, 6);
        ldr_x_idx(out, 13, 11, 12);
        and_x_low6(out, 12, 9);
        movz_x(out, 14, 1);
        lsl_x_reg(out, 14, 14, 12);
        tst_x(out, 13, 14); miss_ne.push(emit_b_placeholder(out));
        patch_b_cond(out, skip_w, cond::HS, out.len);
        emit_node_ptr(out, 9, 0, 11);
        ldrsb_w(out, 11, 9, 0);
        cmp_w_imm(out, 11, node_kind::Array); miss_ne.push(emit_b_placeholder(out));
        // Require clean_indices, array_flags==0 (rec.function==0), dense + implicit parent
        ldr_x(out, 11, 19, ctx_off::CleanIndices);
        cmp_imm(out, 11, 0); miss_eq.push(emit_b_placeholder(out));
        ldr_w(out, 11, 9, 16);
        cmp_w_imm(out, 11, 0); miss_ne.push(emit_b_placeholder(out));
        ldrb(out, 11, 9, 1);
        movz_w(out, 12, node_flag::Initialized | node_flag::NonExtensible | parent_bits::Mask);
        tst_w(out, 11, 12); miss_ne.push(emit_b_placeholder(out));
        // Require w10 < count and w10 <= length (allows overwriting Empty slots AND in-capacity append!)
        ldr_w(out, 11, 9, 28); cmp_w(out, 10, 11); miss_hs.push(emit_b_placeholder(out));
        ldr_w(out, 13, 9, 20); // rec.length
        cmp_w(out, 10, 13);
        let is_gt_len = emit_b_placeholder(out); // b.hi miss
        let is_eq_len = emit_b_placeholder(out); // b.eq append_in_cap
        ldr_w(out, 11, 9, 24);
        add_x(out, 11, 11, 10);
        ldr_x_idx(out, 12, 21, 11);
        lsr_x_imm(out, 14, 12, 32);
        imm32(out, 15, high_word::Accessor); cmp_w(out, 14, 15); miss_eq.push(emit_b_placeholder(out));
        str_x_idx(out, 2, 21, 11);
        mov_x(out, 0, 2);
        ret_ins(out);

        patch_b_cond(out, is_eq_len, cond::EQ, out.len);
        ldr_w(out, 11, 9, 24);
        add_x(out, 11, 11, 10);
        str_x_idx(out, 2, 21, 11);
        add_w_imm(out, 13, 10, 1);
        str_w(out, 13, 9, 20); // rec.length = idx + 1
        mov_x(out, 0, 2);
        ret_ins(out);

        let miss = out.len;
        patch_b_cond(out, is_gt_len, cond::HI, miss);
        for p in miss_ne { patch_b_cond(out, p, cond::NE, miss); }
        for p in miss_hs { patch_b_cond(out, p, cond::HS, miss); }
        for p in miss_lt { patch_b_cond(out, p, cond::LT, miss); }
        for p in miss_eq { patch_b_cond(out, p, cond::EQ, miss); }
        stp_pre(out, 29, 30, 31, -16);
        stp_x(out, 0, 1, 19, ctx_off::Arg0);
        stp_x(out, 2, 3, 19, ctx_off::Arg2);
        emit_yield_call(out, yield_op::SetElemMiss);
        ldp_post(out, 29, 30, 31, 16);
        ret_ins(out);
    }

    // 6. stub_alloc_node: w0=kind, w1=flags, w2=length -> x0=object(id)
    // Inline bump-pointer allocation directly into Heap.nodes!
    align16(out);
    s.alloc_node = out.len;
    {
        ldr_x(out, 9, 19, ctx_off::NodesHdr);
        ldr_x(out, 10, 9, 8); // nodes_len
        ldr_x(out, 11, 19, ctx_off::NodesBumpLimit);
        cmp_x(out, 10, 11);
        let slow = emit_b_placeholder(out);
        // ptr = x20 + nodes_len * 48
        add_x(out, 12, 10, 10, 1);
        add_x(out, 12, 20, 12, 4);
        // Header word0: (kind & 0xff) | ((flags & 0xff) << 8)
        and_w_ff(out, 13, 0);
        and_w_ff(out, 14, 1);
        orr_w(out, 13, 13, 14, 8);
        stp_x(out, 13, 31, 12, 0);  // kind, flags, small, tail, link=0, shape=0, keys=0
        lsl_x_imm(out, 14, 2, 32);  // function=0, length=w2
        stp_x(out, 14, 31, 12, 16); // function, length, start=0, count=0
        imm64(out, 14, source::js_undefined().word);
        imm64(out, 15, source::js_null().word);
        stp_x(out, 14, 15, 12, 32); // value=undefined, namespace_value=null
        // Commit bump: nodes_hdr->len = nodes_len + 1; nodes_stk->top = ptr + 48
        add_imm(out, 13, 10, 1);
        str_x(out, 13, 9, 8);
        ldr_x(out, 14, 19, ctx_off::NodesStk);
        add_imm(out, 15, 12, 48);
        str_x(out, 15, 14, 0);
        // Return object(old_nodes_len)
        imm64(out, 0, (high_word::Object as u64) << 32);
        orr_x(out, 0, 0, 10);
        ret_ins(out);

        patch_b_cond(out, slow, cond::HS, out.len);
        stp_pre(out, 29, 30, 31, -16);
        stp_x(out, 0, 1, 19, ctx_off::Arg0);
        str_x(out, 2, 19, ctx_off::Arg2);
        emit_yield_call(out, yield_op::AllocNode);
        ldp_post(out, 29, 30, 31, 16);
        ret_ins(out);
    }

    // 7. stub_alloc_clos: w0=child_fid, w1=ncaps, x2=caps_ptr, x3=home_val -> x0=object(id)
    // Inline bump-pointer allocation for non-class Closure directly into Heap.nodes + Heap.values!
    align16(out);
    s.alloc_clos = out.len;
    {
        var slow_hs: i64[>..] = [];
        ldr_x(out, 9, 19, ctx_off::NodesHdr);
        ldr_x(out, 10, 9, 8); // nodes_len
        ldr_x(out, 11, 19, ctx_off::NodesBumpLimit);
        cmp_x(out, 10, 11); slow_hs.push(emit_b_placeholder(out));
        ldr_x(out, 12, 19, ctx_off::ValuesHdr);
        ldr_x(out, 13, 12, 8); // values_len
        add_x(out, 14, 13, 1); // values_len + ncaps
        ldr_x(out, 15, 19, ctx_off::ValuesBumpLimit);
        cmp_x(out, 14, 15); slow_hs.push(emit_b_placeholder(out));
        // Copy ncaps values from x2 to x21 + values_len*8
        let skip_copy = emit_b_placeholder(out); // cbz x1
        movz_x(out, 15, 0);
        let copy_loop = out.len;
        ldr_x_idx(out, 11, 2, 15);
        add_x(out, 16, 13, 15);
        str_x_idx(out, 11, 21, 16);
        add_imm(out, 15, 15, 1);
        cmp_x(out, 15, 1);
        w32(out, b_cond(copy_loop - out.len, cond::LO));
        // Commit values bump: values_hdr->len = x14; values_stk->top = x21 + x14*8
        str_x(out, 14, 12, 8);
        ldr_x(out, 15, 19, ctx_off::ValuesStk);
        add_x(out, 16, 21, 14, 3);
        str_x(out, 16, 15, 0);
        patch_cbz_x(out, skip_copy, 1, out.len);
        // Write Closure Node at x20 + nodes_len * 48
        add_x(out, 12, 10, 10, 1);
        add_x(out, 12, 20, 12, 4);
        movz_x(out, 14, node_kind::Closure);
        stp_x(out, 14, 31, 12, 0);  // kind=Closure, flags..keys=0
        mov_w(out, 14, 0);          // function=child_fid, length=0
        orr_x(out, 15, 13, 1, 32);  // start=old_values_len, count=ncaps
        stp_x(out, 14, 15, 12, 16);
        imm64(out, 15, source::js_null().word);
        stp_x(out, 3, 15, 12, 32);  // value=home_val, namespace_value=null
        // Commit nodes bump
        add_imm(out, 14, 10, 1);
        str_x(out, 14, 9, 8);
        ldr_x(out, 15, 19, ctx_off::NodesStk);
        add_imm(out, 16, 12, 48);
        str_x(out, 16, 15, 0);
        imm64(out, 0, (high_word::Object as u64) << 32);
        orr_x(out, 0, 0, 10);
        ret_ins(out);

        let slow = out.len;
        for p in slow_hs { patch_b_cond(out, p, cond::HS, slow); }
        stp_pre(out, 29, 30, 31, -16);
        stp_x(out, 0, 1, 19, ctx_off::Arg0);
        stp_x(out, 2, 3, 19, ctx_off::Arg2);
        emit_yield_call(out, yield_op::AllocClos);
        ldp_post(out, 29, 30, 31, 16);
        ret_ins(out);
    }

    // 8. stub_call: x0=callee, x1=receiver, x2=argc, x3..x6=a0..a3, x7=extra_args_ptr -> x0=result
    // Tail-jumps directly to compiled JS function via `br x16` (zero overhead!).
    align16(out);
    s.call = out.len;
    let call_entry = out.len;
    {
        var slow_ne:   i64[>..] = [];
        var slow_hs:   i64[>..] = [];
        var slow_le:   i64[>..] = [];
        var slow_ls:   i64[>..] = [];
        var slow_eq:   i64[>..] = [];
        var slow_nz_w: i64[>..] = [];
        // Check callee is Object
        lsr_x_imm(out, 9, 0, 32);
        imm32(out, 10, high_word::Object);
        cmp_w(out, 9, 10); slow_ne.push(emit_b_placeholder(out));
        mov_w(out, 9, 0); // callee node id
        ldr_x(out, 10, 19, ctx_off::NodesHdr);
        ldr_x(out, 10, 10, 8);
        cmp_x(out, 9, 10); slow_hs.push(emit_b_placeholder(out));
        // Check NOT intrinsic (with inline IsReduced fast path)
        ldr_x(out, 10, 19, ctx_off::IntrinsicsLen);
        cmp_x(out, 9, 10);
        let no_intr = emit_b_placeholder(out);
        ldr_x(out, 11, 19, ctx_off::IntrinsicsBase);
        ldrb_idx(out, 12, 11, 9);
        let has_intr = emit_b_placeholder(out); // cbnz w12, check_intr
        let after_intr = out.len;
        patch_b_cond(out, no_intr, cond::HS, after_intr);
        // Check Closure (or inline Builtin fast path: Array.isArray)
        emit_node_ptr(out, 9, 0, 10);
        ldrsb_w(out, 10, 9, 0);
        cmp_w_imm(out, 10, node_kind::Closure);
        let not_clos = emit_b_placeholder(out);
        // Load tfid = rec.function
        ldr_w(out, 10, 9, 16);
        // Check depth < max_depth && steps_left > 0 && sp > stack_limit
        ldr_x(out, 11, 19, ctx_off::Depth);
        ldr_x(out, 12, 19, ctx_off::MaxDepth);
        cmp_x(out, 11, 12); slow_hs.push(emit_b_placeholder(out));
        cmp_imm(out, 28, 0); slow_le.push(emit_b_placeholder(out));
        mov_from_sp(out, 11);
        ldr_x(out, 12, 19, ctx_off::StackLimit);
        cmp_x(out, 11, 12); slow_ls.push(emit_b_placeholder(out));
        // Lookup fn_table[tfid]
        ldr_x(out, 11, 19, ctx_off::FnTableLen);
        cmp_x(out, 10, 11);
        let out_of_table = emit_b_placeholder(out);
        ldr_x(out, 11, 19, ctx_off::FnTableBase);
        ldr_x_idx(out, 16, 11, 10);
        cmp_imm(out, 16, 4095);
        let not_compiled = emit_b_placeholder(out);
        // HIT! Direct native tail-jump into compiled callee!
        br_x(out, 16);

        // Uncompiled (0) or blacklisted (1)
        patch_b_cond(out, not_compiled, cond::LS, out.len);
        cmp_imm(out, 16, 1); slow_eq.push(emit_b_placeholder(out));
        // Bump hot[tfid]; if >= method_warmup -> yield CompileAndCall
        ldr_x(out, 11, 19, ctx_off::HotBase);
        ldrh_idx(out, 12, 11, 10);
        add_w_imm(out, 12, 12, 1);
        strh_idx(out, 12, 11, 10);
        cmp_w_imm(out, 12, method_warmup);
        let below_warm = emit_b_placeholder(out);
        patch_b_cond(out, out_of_table, cond::HS, out.len);
        // Yield CompileAndCall: Goose compiles tfid and returns code_ptr in x0 (or 0 -> fall through to CallSlow)
        stp_pre(out, 29, 30, 31, -16);
        stp_x(out, 0, 1, 19, ctx_off::Arg0);
        stp_x(out, 2, 3, 19, ctx_off::Arg2);
        stp_x(out, 4, 5, 19, ctx_off::Arg4);
        stp_x(out, 6, 7, 19, ctx_off::Arg6);
        emit_yield_call(out, yield_op::CompileAndCall);
        // x0 = compiled code_ptr (if >= 4096 and status == 0) or 0 (meaning Goose already ran CallSlow and placed JS result in ret_val2!)
        mov_x(out, 16, 0);
        ldp_post(out, 29, 30, 31, 16);
        ldr_x(out, 15, 19, ctx_off::Status);
        let compile_err = emit_b_placeholder(out); // cbnz x15
        cmp_imm(out, 16, 4095);
        let already_ran = emit_b_placeholder(out);
        // Reload original x0..x7 from ctx and tail-jump directly to newly compiled code_ptr!
        ldp_x(out, 0, 1, 19, ctx_off::Arg0);
        ldp_x(out, 2, 3, 19, ctx_off::Arg2);
        ldp_x(out, 4, 5, 19, ctx_off::Arg4);
        ldp_x(out, 6, 7, 19, ctx_off::Arg6);
        br_x(out, 16);
        patch_cbnz_x(out, compile_err, 15, out.len);
        patch_b_cond(out, already_ran, cond::LS, out.len);
        ldr_x(out, 0, 19, ctx_off::RetVal2);
        ret_ins(out);

        // Inline Intrinsic fast path for Call: IsReduced
        // Non-object a0 (or argc==0) is never reduced -> false immediately;
        // Object a0 falls through to the compiled JS closure (zero yield via 2-way IC).
        patch_cbnz_w(out, has_intr, 12, out.len);
        let intr_is_reduced: i64 = bytes_of([source::Intrinsic.IsReduced])[0];
        cmp_w_imm(out, 12, intr_is_reduced); slow_ne.push(emit_b_placeholder(out));
        cmp_imm(out, 2, 1);
        let ir_noarg = emit_b_placeholder(out);
        lsr_x_imm(out, 11, 3, 32);
        imm32(out, 12, high_word::Object);
        cmp_w(out, 11, 12);
        let ir_notobj = emit_b_placeholder(out);
        w32(out, b_uncond(after_intr - out.len));

        // Inline Builtin fast path for Call: Array.isArray(x)
        patch_b_cond(out, not_clos, cond::NE, out.len);
        cmp_w_imm(out, 10, node_kind::Builtin); slow_ne.push(emit_b_placeholder(out));
        ldr_w(out, 10, 9, 16); // rec.function (builtin id)
        ldr_w(out, 11, 19, ctx_off::BidArrayIsArray);
        cmp_w(out, 10, 11); slow_ne.push(emit_b_placeholder(out));
        cmp_imm(out, 2, 1);
        let isa_noarg = emit_b_placeholder(out); // b.lo ret_false
        lsr_x_imm(out, 11, 3, 32);
        imm32(out, 12, high_word::Object);
        cmp_w(out, 11, 12);
        let isa_notobj = emit_b_placeholder(out);
        mov_w(out, 11, 3);
        ldr_x(out, 12, 19, ctx_off::NodesHdr);
        ldr_x(out, 12, 12, 8);
        cmp_x(out, 11, 12); slow_hs.push(emit_b_placeholder(out));
        emit_node_ptr(out, 11, 3, 12);
        ldrsb_w(out, 12, 11, 0);
        cmp_w_imm(out, 12, node_kind::Proxy); slow_eq.push(emit_b_placeholder(out));
        cmp_w_imm(out, 12, node_kind::Array);
        cset_x(out, 15, cond::EQ);
        emit_boolean(out, 0, 15);
        ret_ins(out);
        let c_ret_false = out.len;
        patch_b_cond(out, ir_noarg, cond::LO, c_ret_false);
        patch_b_cond(out, ir_notobj, cond::NE, c_ret_false);
        patch_b_cond(out, isa_noarg, cond::LO, c_ret_false);
        patch_b_cond(out, isa_notobj, cond::NE, c_ret_false);
        imm64(out, 0, source::boolean(false).word);
        ret_ins(out);

        let slow = out.len;
        patch_b_cond(out, below_warm, cond::LO, slow);
        for p in slow_ne { patch_b_cond(out, p, cond::NE, slow); }
        for p in slow_hs { patch_b_cond(out, p, cond::HS, slow); }
        for p in slow_le { patch_b_cond(out, p, cond::LE, slow); }
        for p in slow_ls { patch_b_cond(out, p, cond::LS, slow); }
        for p in slow_eq { patch_b_cond(out, p, cond::EQ, slow); }
        for p in slow_nz_w { patch_cbnz_w(out, p, 12, slow); }
        stp_pre(out, 29, 30, 31, -16);
        stp_x(out, 0, 1, 19, ctx_off::Arg0);
        stp_x(out, 2, 3, 19, ctx_off::Arg2);
        stp_x(out, 4, 5, 19, ctx_off::Arg4);
        stp_x(out, 6, 7, 19, ctx_off::Arg6);
        emit_yield_call(out, yield_op::CallSlow);
        ldp_post(out, 29, 30, 31, 16);
        ret_ins(out);
    }

    // 9. stub_call_method: x0=callee, x1=receiver, x2=argc, x3..x6=a0..a3, x7=extra_args_ptr -> x0=result
    // Fast 1-compare Function.prototype.call unwrap + direct native closure call!
    align16(out);
    s.call_method = out.len;
    {
        // Check callee == ctx.call_method (Function.prototype.call) AND receiver is a Closure.
        // Only unwrap for Closures so Builtin calls (e.g. Object.keys.call) keep their original
        // operand stack layout if demand_call suspends and re-executes CallMethod.
        ldr_x(out, 9, 19, ctx_off::CallMethod);
        cmp_x(out, 0, 9);
        let not_fp_call = emit_b_placeholder(out);
        lsr_x_imm(out, 9, 1, 32);
        imm32(out, 10, high_word::Object);
        cmp_w(out, 9, 10);
        let fp_not_obj = emit_b_placeholder(out);
        mov_w(out, 9, 1);
        ldr_x(out, 10, 19, ctx_off::NodesHdr);
        ldr_x(out, 10, 10, 8);
        cmp_x(out, 9, 10);
        let fp_oob = emit_b_placeholder(out);
        emit_node_ptr(out, 9, 1, 10);
        ldrsb_w(out, 10, 9, 0);
        cmp_w_imm(out, 10, node_kind::Closure);
        let fp_not_clos = emit_b_placeholder(out);
        // Unwrap f.call(thisArg, a1, ...): new callee = x1
        mov_x(out, 0, 1);
        let zero_args = emit_b_placeholder(out); // cbz x2
        mov_x(out, 1, 3);
        sub_imm(out, 2, 2, 1);
        mov_x(out, 3, 4);
        mov_x(out, 4, 5);
        mov_x(out, 5, 6);
        cmp_imm(out, 2, 4);
        let lt4 = emit_b_placeholder(out);
        ldr_x(out, 6, 7, 0);
        add_imm(out, 7, 7, 8);
        patch_b_cond(out, lt4, cond::LO, out.len);
        let after_unwrap1 = emit_b_placeholder(out);
        patch_cbz_x(out, zero_args, 2, out.len);
        imm64(out, 1, source::js_undefined().word);

        let method_dispatch = out.len;
        patch_b_cond(out, not_fp_call, cond::NE, method_dispatch);
        patch_b_cond(out, fp_not_obj, cond::NE, method_dispatch);
        patch_b_cond(out, fp_oob, cond::HS, method_dispatch);
        patch_b_cond(out, fp_not_clos, cond::NE, method_dispatch);
        patch_b(out, after_unwrap1, method_dispatch);
        // Dispatch method call (preserving x1=receiver on BOTH fast path and slow fallback!)
        var slow_ne:   i64[>..] = [];
        var slow_hs:   i64[>..] = [];
        var slow_le:   i64[>..] = [];
        var slow_ls:   i64[>..] = [];
        var slow_eq:   i64[>..] = [];
        var slow_nz_w: i64[>..] = [];
        lsr_x_imm(out, 9, 0, 32);
        imm32(out, 10, high_word::Object);
        cmp_w(out, 9, 10); slow_ne.push(emit_b_placeholder(out));
        mov_w(out, 9, 0);
        ldr_x(out, 10, 19, ctx_off::NodesHdr);
        ldr_x(out, 10, 10, 8);
        cmp_x(out, 9, 10); slow_hs.push(emit_b_placeholder(out));
        ldr_x(out, 10, 19, ctx_off::IntrinsicsLen);
        cmp_x(out, 9, 10);
        let no_intr = emit_b_placeholder(out);
        ldr_x(out, 11, 19, ctx_off::IntrinsicsBase);
        ldrb_idx(out, 12, 11, 9);
        let m_has_intr = emit_b_placeholder(out);
        let m_after_intr = out.len;
        patch_b_cond(out, no_intr, cond::HS, m_after_intr);
        emit_node_ptr(out, 9, 0, 10);
        ldrsb_w(out, 10, 9, 0);
        cmp_w_imm(out, 10, node_kind::Closure);
        let m_not_clos = emit_b_placeholder(out);
        ldr_w(out, 10, 9, 16);
        ldr_x(out, 11, 19, ctx_off::Depth);
        ldr_x(out, 12, 19, ctx_off::MaxDepth);
        cmp_x(out, 11, 12); slow_hs.push(emit_b_placeholder(out));
        cmp_imm(out, 28, 0); slow_le.push(emit_b_placeholder(out));
        mov_from_sp(out, 11);
        ldr_x(out, 12, 19, ctx_off::StackLimit);
        cmp_x(out, 11, 12); slow_ls.push(emit_b_placeholder(out));
        ldr_x(out, 11, 19, ctx_off::FnTableLen);
        cmp_x(out, 10, 11);
        let out_of_table = emit_b_placeholder(out);
        ldr_x(out, 11, 19, ctx_off::FnTableBase);
        ldr_x_idx(out, 16, 11, 10);
        cmp_imm(out, 16, 4095);
        let not_compiled = emit_b_placeholder(out);
        br_x(out, 16);

        patch_b_cond(out, not_compiled, cond::LS, out.len);
        cmp_imm(out, 16, 1); slow_eq.push(emit_b_placeholder(out));
        ldr_x(out, 11, 19, ctx_off::HotBase);
        ldrh_idx(out, 12, 11, 10);
        add_w_imm(out, 12, 12, 1);
        strh_idx(out, 12, 11, 10);
        cmp_w_imm(out, 12, method_warmup);
        let below_warm = emit_b_placeholder(out);
        patch_b_cond(out, out_of_table, cond::HS, out.len);
        stp_pre(out, 29, 30, 31, -16);
        stp_x(out, 0, 1, 19, ctx_off::Arg0);
        stp_x(out, 2, 3, 19, ctx_off::Arg2);
        stp_x(out, 4, 5, 19, ctx_off::Arg4);
        stp_x(out, 6, 7, 19, ctx_off::Arg6);
        emit_yield_call(out, yield_op::CompileAndCallMethod);
        mov_x(out, 16, 0);
        ldp_post(out, 29, 30, 31, 16);
        ldr_x(out, 15, 19, ctx_off::Status);
        let compile_err = emit_b_placeholder(out);
        cmp_imm(out, 16, 4095);
        let already_ran = emit_b_placeholder(out);
        ldp_x(out, 0, 1, 19, ctx_off::Arg0);
        ldp_x(out, 2, 3, 19, ctx_off::Arg2);
        ldp_x(out, 4, 5, 19, ctx_off::Arg4);
        ldp_x(out, 6, 7, 19, ctx_off::Arg6);
        br_x(out, 16);
        patch_cbnz_x(out, compile_err, 15, out.len);
        patch_b_cond(out, already_ran, cond::LS, out.len);
        ldr_x(out, 0, 19, ctx_off::RetVal2);
        ret_ins(out);

        // Inline Intrinsic fast path for CallMethod: IsReduced
        patch_cbnz_w(out, m_has_intr, 12, out.len);
        let m_intr_is_reduced: i64 = bytes_of([source::Intrinsic.IsReduced])[0];
        cmp_w_imm(out, 12, m_intr_is_reduced); slow_ne.push(emit_b_placeholder(out));
        cmp_imm(out, 2, 1);
        let m_ir_noarg = emit_b_placeholder(out);
        lsr_x_imm(out, 11, 3, 32);
        imm32(out, 12, high_word::Object);
        cmp_w(out, 11, 12);
        let m_ir_notobj = emit_b_placeholder(out);
        w32(out, b_uncond(m_after_intr - out.len));
        let m_ret_false = out.len;
        patch_b_cond(out, m_ir_noarg, cond::LO, m_ret_false);
        patch_b_cond(out, m_ir_notobj, cond::NE, m_ret_false);
        imm64(out, 0, source::boolean(false).word);
        ret_ins(out);

        // Inline Builtin fast paths for CallMethod: Array.prototype.push(1), pop(0), String.prototype.charCodeAt(1)
        patch_b_cond(out, m_not_clos, cond::NE, out.len);
        cmp_w_imm(out, 10, node_kind::Builtin); slow_ne.push(emit_b_placeholder(out));
        ldr_w(out, 10, 9, 16); // builtin id

        // Case A: Array.prototype.push (argc == 1)
        ldr_w(out, 11, 19, ctx_off::BidArrayPush);
        cmp_w(out, 10, 11);
        let not_push = emit_b_placeholder(out);
        cmp_imm(out, 2, 1); slow_ne.push(emit_b_placeholder(out));
        lsr_x_imm(out, 11, 1, 32);
        imm32(out, 12, high_word::Object);
        cmp_w(out, 11, 12); slow_ne.push(emit_b_placeholder(out));
        mov_w(out, 11, 1);
        ldr_x(out, 12, 19, ctx_off::MinWritable);
        cmp_x(out, 11, 12);
        let push_ro = emit_b_placeholder(out); // b.lt slow
        ldr_x(out, 12, 19, ctx_off::NodesHdr);
        ldr_x(out, 12, 12, 8);
        cmp_x(out, 11, 12); slow_hs.push(emit_b_placeholder(out));
        ldr_x(out, 12, 19, ctx_off::ProtoWatchBits);
        cmp_x(out, 11, 12);
        let p_skip_w = emit_b_placeholder(out);
        ldr_x(out, 12, 19, ctx_off::ProtoWatchBase);
        lsr_x_imm(out, 13, 11, 6);
        ldr_x_idx(out, 14, 12, 13);
        and_x_low6(out, 13, 11);
        movz_x(out, 15, 1);
        lsl_x_reg(out, 15, 15, 13);
        tst_x(out, 14, 15); slow_ne.push(emit_b_placeholder(out));
        patch_b_cond(out, p_skip_w, cond::HS, out.len);
        emit_node_ptr(out, 11, 1, 12);
        ldrsb_w(out, 12, 11, 0);
        cmp_w_imm(out, 12, node_kind::Array); slow_ne.push(emit_b_placeholder(out));
        ldr_x(out, 12, 19, ctx_off::CleanIndices);
        cmp_imm(out, 12, 0); slow_eq.push(emit_b_placeholder(out));
        ldr_w(out, 12, 11, 16);
        cmp_w_imm(out, 12, 0); slow_ne.push(emit_b_placeholder(out));
        ldrb(out, 12, 11, 1);
        movz_w(out, 13, node_flag::Initialized | node_flag::NonExtensible | parent_bits::Mask);
        tst_w(out, 12, 13); slow_ne.push(emit_b_placeholder(out));
        ldr_w(out, 12, 11, 20); // length
        ldr_w(out, 13, 11, 28); // count
        cmp_w(out, 12, 13);
        let p_need_alloc = emit_b_placeholder(out); // b.hs
        ldr_w(out, 14, 11, 24); // start
        add_x(out, 14, 14, 12);
        str_x_idx(out, 3, 21, 14);
        add_w_imm(out, 12, 12, 1);
        str_w(out, 12, 11, 20);
        ucvtf_d_w(out, 0, 12);
        fmov_x_d(out, 0, 0);
        ret_ins(out);
        patch_b_cond(out, p_need_alloc, cond::HS, out.len);
        orr_w(out, 14, 12, 13);
        let p_not_fresh = emit_b_placeholder(out); // cbnz w14, slow
        ldr_x(out, 12, 19, ctx_off::ValuesHdr);
        ldr_x(out, 13, 12, 8); // values_len
        add_imm(out, 14, 13, 4);
        ldr_x(out, 15, 19, ctx_off::ValuesBumpLimit);
        cmp_x(out, 14, 15);
        let p_vlim = emit_b_placeholder(out); // b.hi slow
        str_x_idx(out, 3, 21, 13);
        imm64(out, 15, source::js_hole().word);
        add_x(out, 16, 21, 13, 3);
        stp_x(out, 15, 15, 16, 8);
        str_x(out, 15, 16, 24);
        str_x(out, 14, 12, 8);
        ldr_x(out, 15, 19, ctx_off::ValuesStk);
        add_imm(out, 16, 16, 32);
        str_x(out, 16, 15, 0);
        str_w(out, 13, 11, 24);
        movz_w(out, 14, 4); str_w(out, 14, 11, 28);
        movz_w(out, 14, 1); str_w(out, 14, 11, 20);
        imm64(out, 0, 0x3ff0000000000000); // 1.0
        ret_ins(out);
        patch_b_cond(out, not_push, cond::NE, out.len);

        // Case B: Array.prototype.pop (argc == 0)
        ldr_w(out, 11, 19, ctx_off::BidArrayPop);
        cmp_w(out, 10, 11);
        let not_pop = emit_b_placeholder(out);
        cmp_imm(out, 2, 0); slow_ne.push(emit_b_placeholder(out));
        lsr_x_imm(out, 11, 1, 32);
        imm32(out, 12, high_word::Object);
        cmp_w(out, 11, 12); slow_ne.push(emit_b_placeholder(out));
        mov_w(out, 11, 1);
        ldr_x(out, 12, 19, ctx_off::MinWritable);
        cmp_x(out, 11, 12);
        let pop_ro = emit_b_placeholder(out); // b.lt slow
        ldr_x(out, 12, 19, ctx_off::NodesHdr);
        ldr_x(out, 12, 12, 8);
        cmp_x(out, 11, 12); slow_hs.push(emit_b_placeholder(out));
        ldr_x(out, 12, 19, ctx_off::ProtoWatchBits);
        cmp_x(out, 11, 12);
        let pop_skip_w = emit_b_placeholder(out);
        ldr_x(out, 12, 19, ctx_off::ProtoWatchBase);
        lsr_x_imm(out, 13, 11, 6);
        ldr_x_idx(out, 14, 12, 13);
        and_x_low6(out, 13, 11);
        movz_x(out, 15, 1);
        lsl_x_reg(out, 15, 15, 13);
        tst_x(out, 14, 15); slow_ne.push(emit_b_placeholder(out));
        patch_b_cond(out, pop_skip_w, cond::HS, out.len);
        emit_node_ptr(out, 11, 1, 12);
        ldrsb_w(out, 12, 11, 0);
        cmp_w_imm(out, 12, node_kind::Array); slow_ne.push(emit_b_placeholder(out));
        ldr_x(out, 12, 19, ctx_off::CleanIndices);
        cmp_imm(out, 12, 0); slow_eq.push(emit_b_placeholder(out));
        ldr_w(out, 12, 11, 16);
        cmp_w_imm(out, 12, 0); slow_ne.push(emit_b_placeholder(out));
        ldrb(out, 12, 11, 1);
        movz_w(out, 13, node_flag::Initialized | node_flag::NonExtensible | parent_bits::Mask);
        tst_w(out, 12, 13); slow_ne.push(emit_b_placeholder(out));
        ldr_w(out, 12, 11, 20); // length
        let pop_empty = emit_b_placeholder(out); // cbz w12
        sub_imm(out, 12, 12, 1);
        ldr_w(out, 13, 11, 28); // count
        cmp_w(out, 12, 13); slow_hs.push(emit_b_placeholder(out));
        ldr_w(out, 14, 11, 24); // start
        add_x(out, 14, 14, 12);
        ldr_x_idx(out, 15, 21, 14);
        lsr_x_imm(out, 16, 15, 32);
        imm32(out, 13, high_word::Accessor); cmp_w(out, 16, 13); slow_eq.push(emit_b_placeholder(out));
        imm32(out, 13, high_word::Empty); cmp_w(out, 16, 13); slow_eq.push(emit_b_placeholder(out));
        imm64(out, 13, source::js_hole().word);
        str_x_idx(out, 13, 21, 14);
        str_w(out, 12, 11, 20);
        mov_x(out, 0, 15);
        ret_ins(out);
        patch_cbz_w(out, pop_empty, 12, out.len);
        imm64(out, 0, source::js_undefined().word);
        ret_ins(out);
        patch_b_cond(out, not_pop, cond::NE, out.len);

        // Case C: String.prototype.charCodeAt (argc == 1, narrow string, in-bounds integer index)
        ldr_w(out, 11, 19, ctx_off::BidStrCharCodeAt);
        cmp_w(out, 10, 11); slow_ne.push(emit_b_placeholder(out));
        cmp_imm(out, 2, 1); slow_ne.push(emit_b_placeholder(out));
        lsr_x_imm(out, 11, 1, 32);
        imm32(out, 12, high_word::String);
        cmp_w(out, 11, 12); slow_ne.push(emit_b_placeholder(out));
        cmp_x(out, 3, 27); slow_hs.push(emit_b_placeholder(out));
        fmov_d_x(out, 0, 3);
        fcvtzs_w_d(out, 13, 0);
        ucvtf_d_w(out, 1, 13);
        fcmp_d(out, 0, 1); slow_ne.push(emit_b_placeholder(out));
        mov_w(out, 11, 1); // sid
        ldr_x(out, 12, 19, ctx_off::StringsLen);
        cmp_x(out, 11, 12); slow_hs.push(emit_b_placeholder(out));
        add_x(out, 11, 11, 11, 2); // sid * 5
        ldr_x(out, 12, 19, ctx_off::StringsBase);
        add_x(out, 11, 12, 11, 1); // &strings[sid]
        ldrb(out, 12, 11, 8);      // wide
        let cca_wide = emit_b_placeholder(out); // cbnz w12, slow
        ldr_w(out, 12, 11, 4);     // s.len
        cmp_w(out, 13, 12); slow_hs.push(emit_b_placeholder(out));
        ldr_w(out, 12, 11, 0);     // s.start
        add_x(out, 12, 12, 13);
        ldr_x(out, 11, 19, ctx_off::NarrowBase);
        ldrb_idx(out, 12, 11, 12);
        ucvtf_d_w(out, 0, 12);
        fmov_x_d(out, 0, 0);
        ret_ins(out);

        let slow = out.len;
        patch_b_cond(out, push_ro, cond::LT, slow);
        patch_cbnz_w(out, p_not_fresh, 14, slow);
        patch_b_cond(out, p_vlim, cond::HI, slow);
        patch_b_cond(out, pop_ro, cond::LT, slow);
        patch_cbnz_w(out, cca_wide, 12, slow);
        patch_b_cond(out, below_warm, cond::LO, slow);
        for p in slow_ne { patch_b_cond(out, p, cond::NE, slow); }
        for p in slow_hs { patch_b_cond(out, p, cond::HS, slow); }
        for p in slow_le { patch_b_cond(out, p, cond::LE, slow); }
        for p in slow_ls { patch_b_cond(out, p, cond::LS, slow); }
        for p in slow_eq { patch_b_cond(out, p, cond::EQ, slow); }
        for p in slow_nz_w { patch_cbnz_w(out, p, 12, slow); }
        stp_pre(out, 29, 30, 31, -16);
        stp_x(out, 0, 1, 19, ctx_off::Arg0);
        stp_x(out, 2, 3, 19, ctx_off::Arg2);
        stp_x(out, 4, 5, 19, ctx_off::Arg4);
        stp_x(out, 6, 7, 19, ctx_off::Arg6);
        emit_yield_call(out, yield_op::CallMethodSlow);
        ldp_post(out, 29, 30, 31, 16);
        ret_ins(out);
    }

    // 10. stub_strict_eq: x0=a, x1=b -> x0 = 0 or 1
    align16(out);
    s.strict_eq = out.len;
    {
        cmp_x(out, 0, 27);
        let a_not_num = emit_b_placeholder(out);
        cmp_x(out, 1, 27);
        let b_not_num = emit_b_placeholder(out);
        fmov_d_x(out, 0, 0);
        fmov_d_x(out, 1, 1);
        fcmp_d(out, 0, 1);
        cset_x(out, 0, cond::EQ);
        ret_ins(out);
        patch_b_cond(out, b_not_num, cond::HS, out.len);
        movz_x(out, 0, 0); ret_ins(out);

        patch_b_cond(out, a_not_num, cond::HS, out.len);
        cmp_x(out, 0, 1);
        let not_same = emit_b_placeholder(out);
        movz_x(out, 0, 1); ret_ins(out);
        patch_b_cond(out, not_same, cond::NE, out.len);
        // If b is number or tags differ -> false
        cmp_x(out, 1, 27);
        let ret_false1 = emit_b_placeholder(out);
        lsr_x_imm(out, 9, 0, 32);
        lsr_x_imm(out, 10, 1, 32);
        cmp_w(out, 9, 10);
        let ret_false2 = emit_b_placeholder(out);
        // Same non-number tag, different payload:
        // Undefined/Null/Bool/Symbol: different payload => false
        imm32(out, 11, high_word::String);
        cmp_w(out, 9, 11);
        let is_str = emit_b_placeholder(out);
        imm32(out, 11, high_word::BigInt);
        cmp_w(out, 9, 11);
        let slow2 = emit_b_placeholder(out);
        imm32(out, 11, high_word::Object);
        cmp_w(out, 9, 11);
        let ret_false3 = emit_b_placeholder(out);
        // Both Object with different IDs: only Keyword vs Keyword can be ===
        emit_node_ptr(out, 11, 0, 12);
        ldrsb_w(out, 13, 11, 0);
        cmp_w_imm(out, 13, node_kind::Keyword);
        let ret_false4 = emit_b_placeholder(out);
        emit_node_ptr(out, 11, 1, 12);
        ldrsb_w(out, 13, 11, 0);
        cmp_w_imm(out, 13, node_kind::Keyword);
        let slow3 = emit_b_placeholder(out);

        let ret_false = out.len;
        patch_b_cond(out, ret_false1, cond::LO, ret_false);
        patch_b_cond(out, ret_false2, cond::NE, ret_false);
        patch_b_cond(out, ret_false3, cond::NE, ret_false);
        patch_b_cond(out, ret_false4, cond::NE, ret_false);
        movz_x(out, 0, 0); ret_ins(out);

        // Inline narrow-string equality (zero yields for Latin-1 strings & length/width mismatches!)
        patch_b_cond(out, is_str, cond::EQ, out.len);
        mov_w(out, 9, 0);  // sid0
        mov_w(out, 10, 1); // sid1
        ldr_x(out, 11, 19, ctx_off::StringsLen);
        cmp_x(out, 9, 11); let slow_s1 = emit_b_placeholder(out);
        cmp_x(out, 10, 11); let slow_s2 = emit_b_placeholder(out);
        ldr_x(out, 11, 19, ctx_off::StringsBase);
        add_x(out, 9, 9, 9, 2);   // sid0 * 5
        add_x(out, 9, 11, 9, 1);  // &strings[sid0] (stride 10)
        add_x(out, 10, 10, 10, 2);
        add_x(out, 10, 11, 10, 1); // &strings[sid1] (stride 10)
        // Compare len (off 4)
        ldr_w(out, 12, 9, 4);
        ldr_w(out, 13, 10, 4);
        cmp_w(out, 12, 13);
        w32(out, b_cond(ret_false - out.len, cond::NE));
        // Compare wide (off 8)
        ldrb(out, 13, 9, 8);
        ldrb(out, 14, 10, 8);
        cmp_w(out, 13, 14);
        w32(out, b_cond(ret_false - out.len, cond::NE));
        // If wide != 0 -> slow
        let slow_wide = emit_b_placeholder(out); // cbnz w13
        // Both narrow, equal length w12: if 0 -> true
        let str_eq_true = emit_b_placeholder(out); // cbz w12
        ldr_w(out, 13, 9, 0);  // s0.start
        ldr_w(out, 14, 10, 0); // s1.start
        ldr_x(out, 11, 19, ctx_off::NarrowBase);
        add_x(out, 13, 11, 13); // p0
        add_x(out, 14, 11, 14); // p1
        movz_x(out, 15, 0);     // idx = 0
        let cmp_loop = out.len;
        ldrb_idx(out, 9, 13, 15);
        ldrb_idx(out, 10, 14, 15);
        cmp_w(out, 9, 10);
        w32(out, b_cond(ret_false - out.len, cond::NE));
        add_imm(out, 15, 15, 1);
        cmp_x(out, 15, 12);
        w32(out, b_cond(cmp_loop - out.len, cond::LO));
        patch_cbz_w(out, str_eq_true, 12, out.len);
        movz_x(out, 0, 1); ret_ins(out);

        let slow = out.len;
        patch_b_cond(out, slow_s1, cond::HS, slow);
        patch_b_cond(out, slow_s2, cond::HS, slow);
        patch_cbnz_w(out, slow_wide, 13, slow);
        patch_b_cond(out, slow2, cond::EQ, slow);
        patch_b_cond(out, slow3, cond::EQ, slow);
        stp_pre(out, 29, 30, 31, -16);
        stp_x(out, 0, 1, 19, ctx_off::Arg0);
        emit_yield_call(out, yield_op::StrictEq);
        ldp_post(out, 29, 30, 31, 16);
        ret_ins(out);
    }

    // 11. stub_truthy: x0=v -> x0 = 0 or 1
    align16(out);
    s.truthy = out.len;
    {
        cmp_x(out, 0, 27);
        let is_num = emit_b_placeholder(out);
        lsr_x_imm(out, 9, 0, 32);
        imm32(out, 10, high_word::Object);
        cmp_w(out, 9, 10);
        let not_obj = emit_b_placeholder(out);
        movz_x(out, 0, 1); ret_ins(out);
        patch_b_cond(out, not_obj, cond::NE, out.len);
        imm32(out, 10, high_word::Bool);
        cmp_w(out, 9, 10);
        let not_bool = emit_b_placeholder(out);
        and_x_1(out, 0, 0); ret_ins(out);
        patch_b_cond(out, not_bool, cond::NE, out.len);
        imm32(out, 10, high_word::Undefined);
        cmp_w(out, 9, 10);
        let is_f1 = emit_b_placeholder(out);
        imm32(out, 10, high_word::Null);
        cmp_w(out, 9, 10);
        let is_f2 = emit_b_placeholder(out);
        imm32(out, 10, high_word::String);
        cmp_w(out, 9, 10);
        let not_str = emit_b_placeholder(out);
        // Inline string truthy: s.len != 0
        mov_w(out, 10, 0); // sid
        ldr_x(out, 11, 19, ctx_off::StringsLen);
        cmp_x(out, 10, 11);
        let str_slow = emit_b_placeholder(out);
        add_x(out, 10, 10, 10, 2); // sid * 5
        ldr_x(out, 11, 19, ctx_off::StringsBase);
        add_x(out, 10, 11, 10, 1); // &strings[sid] (stride 10)
        ldr_w(out, 10, 10, 4);
        cmp_w_imm(out, 10, 0);
        cset_x(out, 0, cond::NE);
        ret_ins(out);
        patch_b_cond(out, not_str, cond::NE, out.len);
        imm32(out, 10, high_word::Symbol);
        cmp_w(out, 9, 10);
        let is_t1 = emit_b_placeholder(out);
        // BigInt -> yield
        patch_b_cond(out, str_slow, cond::HS, out.len);
        stp_pre(out, 29, 30, 31, -16);
        str_x(out, 0, 19, ctx_off::Arg0);
        emit_yield_call(out, yield_op::Truthy);
        ldp_post(out, 29, 30, 31, 16);
        ret_ins(out);

        patch_b_cond(out, is_num, cond::LO, out.len);
        fmov_d_x(out, 0, 0);
        fcmp_d_zero(out, 0);
        let n_zero = emit_b_placeholder(out);
        let n_nan = emit_b_placeholder(out);
        patch_b_cond(out, is_t1, cond::EQ, out.len);
        movz_x(out, 0, 1); ret_ins(out);

        let ret_f = out.len;
        patch_b_cond(out, is_f1, cond::EQ, ret_f);
        patch_b_cond(out, is_f2, cond::EQ, ret_f);
        patch_b_cond(out, n_zero, cond::EQ, ret_f);
        patch_b_cond(out, n_nan, cond::VS, ret_f);
        movz_x(out, 0, 0); ret_ins(out);
    }

    // 12. stub_typeof: x0=v -> x0=Value (string)
    align16(out);
    s.typeof_op = out.len;
    {
        cmp_x(out, 0, 27);
        let not_num = emit_b_placeholder(out);
        ldr_x(out, 0, 19, ctx_off::StrNumber); ret_ins(out);
        patch_b_cond(out, not_num, cond::HS, out.len);
        lsr_x_imm(out, 9, 0, 32);
        imm32(out, 10, high_word::Undefined);
        cmp_w(out, 9, 10); let n1 = emit_b_placeholder(out);
        ldr_x(out, 0, 19, ctx_off::StrUndefined); ret_ins(out);
        patch_b_cond(out, n1, cond::NE, out.len);
        imm32(out, 10, high_word::Null);
        cmp_w(out, 9, 10); let n2 = emit_b_placeholder(out);
        ldr_x(out, 0, 19, ctx_off::StrObject); ret_ins(out);
        patch_b_cond(out, n2, cond::NE, out.len);
        imm32(out, 10, high_word::Bool);
        cmp_w(out, 9, 10); let n3 = emit_b_placeholder(out);
        ldr_x(out, 0, 19, ctx_off::StrBoolean); ret_ins(out);
        patch_b_cond(out, n3, cond::NE, out.len);
        imm32(out, 10, high_word::String);
        cmp_w(out, 9, 10); let n4 = emit_b_placeholder(out);
        ldr_x(out, 0, 19, ctx_off::StrString); ret_ins(out);
        patch_b_cond(out, n4, cond::NE, out.len);
        imm32(out, 10, high_word::Symbol);
        cmp_w(out, 9, 10); let n5 = emit_b_placeholder(out);
        ldr_x(out, 0, 19, ctx_off::StrSymbol); ret_ins(out);
        patch_b_cond(out, n5, cond::NE, out.len);
        imm32(out, 10, high_word::BigInt);
        cmp_w(out, 9, 10); let n6 = emit_b_placeholder(out);
        ldr_x(out, 0, 19, ctx_off::StrBigInt); ret_ins(out);
        patch_b_cond(out, n6, cond::NE, out.len);
        imm32(out, 10, high_word::Object);
        cmp_w(out, 9, 10); let slow1 = emit_b_placeholder(out);
        emit_node_ptr(out, 9, 0, 10);
        ldrsb_w(out, 10, 9, 0);
        cmp_w_imm(out, 10, node_kind::Closure); let fn1 = emit_b_placeholder(out);
        cmp_w_imm(out, 10, node_kind::Builtin); let fn2 = emit_b_placeholder(out);
        cmp_w_imm(out, 10, node_kind::BoundFunction); let fn3 = emit_b_placeholder(out);
        cmp_w_imm(out, 10, node_kind::Proxy); let slow2 = emit_b_placeholder(out);
        ldr_x(out, 0, 19, ctx_off::StrObject); ret_ins(out);
        let is_fn = out.len;
        patch_b_cond(out, fn1, cond::EQ, is_fn);
        patch_b_cond(out, fn2, cond::EQ, is_fn);
        patch_b_cond(out, fn3, cond::EQ, is_fn);
        ldr_x(out, 0, 19, ctx_off::StrFunction); ret_ins(out);

        let slow = out.len;
        patch_b_cond(out, slow1, cond::NE, slow);
        patch_b_cond(out, slow2, cond::EQ, slow);
        stp_pre(out, 29, 30, 31, -16);
        str_x(out, 0, 19, ctx_off::Arg0);
        emit_yield_call(out, yield_op::TypeOf);
        ldp_post(out, 29, 30, 31, 16);
        ret_ins(out);
    }

    // 13. stub_binary_slow: x0=a, x1=b, w2=op -> x0=result
    align16(out);
    s.binary_slow = out.len;
    {
        stp_pre(out, 29, 30, 31, -16);
        stp_x(out, 0, 1, 19, ctx_off::Arg0);
        str_x(out, 2, 19, ctx_off::Arg2);
        emit_yield_call(out, yield_op::Binary);
        ldp_post(out, 29, 30, 31, 16);
        ret_ins(out);
    }

    // 14. stub_append: x0=arr, x1=val -> x0=arr
    // Inline in-capacity append + 4-slot bump-alloc for fresh NewArray!
    align16(out);
    s.append = out.len;
    {
        var slow_ne: i64[>..] = [];
        var slow_hs: i64[>..] = [];
        var slow_lt: i64[>..] = [];
        var slow_eq: i64[>..] = [];
        lsr_x_imm(out, 9, 0, 32);
        imm32(out, 10, high_word::Object);
        cmp_w(out, 9, 10); slow_ne.push(emit_b_placeholder(out));
        mov_w(out, 9, 0);
        ldr_x(out, 10, 19, ctx_off::MinWritable);
        cmp_x(out, 9, 10); slow_lt.push(emit_b_placeholder(out));
        ldr_x(out, 10, 19, ctx_off::NodesHdr);
        ldr_x(out, 10, 10, 8);
        cmp_x(out, 9, 10); slow_hs.push(emit_b_placeholder(out));
        ldr_x(out, 10, 19, ctx_off::ProtoWatchBits);
        cmp_x(out, 9, 10);
        let a_skip_w = emit_b_placeholder(out);
        ldr_x(out, 10, 19, ctx_off::ProtoWatchBase);
        lsr_x_imm(out, 11, 9, 6);
        ldr_x_idx(out, 12, 10, 11);
        and_x_low6(out, 11, 9);
        movz_x(out, 13, 1);
        lsl_x_reg(out, 13, 13, 11);
        tst_x(out, 12, 13); slow_ne.push(emit_b_placeholder(out));
        patch_b_cond(out, a_skip_w, cond::HS, out.len);
        emit_node_ptr(out, 9, 0, 10);
        ldrsb_w(out, 10, 9, 0);
        cmp_w_imm(out, 10, node_kind::Array); slow_ne.push(emit_b_placeholder(out));
        ldr_x(out, 10, 19, ctx_off::CleanIndices);
        cmp_imm(out, 10, 0); slow_eq.push(emit_b_placeholder(out));
        ldr_w(out, 10, 9, 16);
        cmp_w_imm(out, 10, 0); slow_ne.push(emit_b_placeholder(out));
        ldrb(out, 10, 9, 1);
        movz_w(out, 11, node_flag::Initialized | node_flag::NonExtensible | parent_bits::Mask);
        tst_w(out, 10, 11); slow_ne.push(emit_b_placeholder(out));
        ldr_w(out, 10, 9, 20); // length
        ldr_w(out, 11, 9, 28); // count
        cmp_w(out, 10, 11);
        let a_need_alloc = emit_b_placeholder(out);
        ldr_w(out, 12, 9, 24); // start
        add_x(out, 12, 12, 10);
        str_x_idx(out, 1, 21, 12);
        add_w_imm(out, 10, 10, 1);
        str_w(out, 10, 9, 20);
        ret_ins(out);

        patch_b_cond(out, a_need_alloc, cond::HS, out.len);
        orr_w(out, 12, 10, 11);
        let a_not_fresh = emit_b_placeholder(out); // cbnz w12, slow
        ldr_x(out, 10, 19, ctx_off::ValuesHdr);
        ldr_x(out, 11, 10, 8); // values_len
        add_imm(out, 12, 11, 4);
        ldr_x(out, 13, 19, ctx_off::ValuesBumpLimit);
        cmp_x(out, 12, 13);
        let a_vlim = emit_b_placeholder(out); // b.hi slow
        str_x_idx(out, 1, 21, 11);
        imm64(out, 13, source::js_hole().word);
        add_x(out, 14, 21, 11, 3);
        stp_x(out, 13, 13, 14, 8);
        str_x(out, 13, 14, 24);
        str_x(out, 12, 10, 8);
        ldr_x(out, 13, 19, ctx_off::ValuesStk);
        add_imm(out, 14, 14, 32);
        str_x(out, 14, 13, 0);
        str_w(out, 11, 9, 24);
        movz_w(out, 12, 4); str_w(out, 12, 9, 28);
        movz_w(out, 12, 1); str_w(out, 12, 9, 20);
        ret_ins(out);

        let slow = out.len;
        patch_cbnz_w(out, a_not_fresh, 12, slow);
        patch_b_cond(out, a_vlim, cond::HI, slow);
        for p in slow_ne { patch_b_cond(out, p, cond::NE, slow); }
        for p in slow_hs { patch_b_cond(out, p, cond::HS, slow); }
        for p in slow_lt { patch_b_cond(out, p, cond::LT, slow); }
        for p in slow_eq { patch_b_cond(out, p, cond::EQ, slow); }
        stp_pre(out, 29, 30, 31, -16);
        stp_x(out, 0, 1, 19, ctx_off::Arg0);
        emit_yield_call(out, yield_op::Append);
        ldp_post(out, 29, 30, 31, 16);
        ret_ins(out);
    }

    // 15. stub_array_iter_step: x0=cursor, x1=next -> x0=status (0=miss, 1=item, 2=done), x1=item
    // Zero-yield fast path for ordinary ArrayIterator values iteration!
    align16(out);
    s.array_iter_step = out.len;
    {
        var miss_ne: i64[>..] = [];
        var miss_hs: i64[>..] = [];
        var miss_lt: i64[>..] = [];
        var miss_eq: i64[>..] = [];
        // Verify next is Builtin.ArrayIteratorPrototypeNext
        lsr_x_imm(out, 9, 1, 32);
        imm32(out, 10, high_word::Object);
        cmp_w(out, 9, 10); miss_ne.push(emit_b_placeholder(out));
        mov_w(out, 9, 1);
        ldr_x(out, 11, 19, ctx_off::NodesHdr);
        ldr_x(out, 11, 11, 8); // nodes_len in x11
        cmp_x(out, 9, 11); miss_hs.push(emit_b_placeholder(out));
        emit_node_ptr(out, 9, 1, 12);
        ldrsb_w(out, 12, 9, 0);
        cmp_w_imm(out, 12, node_kind::Builtin); miss_ne.push(emit_b_placeholder(out));
        ldr_w(out, 12, 9, 16);
        ldr_w(out, 13, 19, ctx_off::BidArrayIterNext);
        cmp_w(out, 12, 13); miss_ne.push(emit_b_placeholder(out));
        // Verify cursor is writable Iterator(Values=0)
        lsr_x_imm(out, 9, 0, 32);
        cmp_w(out, 9, 10); miss_ne.push(emit_b_placeholder(out));
        mov_w(out, 9, 0);
        ldr_x(out, 12, 19, ctx_off::MinWritable);
        cmp_x(out, 9, 12); miss_lt.push(emit_b_placeholder(out));
        cmp_x(out, 9, 11); miss_hs.push(emit_b_placeholder(out));
        emit_node_ptr(out, 9, 0, 12);
        ldrsb_w(out, 12, 9, 0);
        cmp_w_imm(out, 12, node_kind::Iterator); miss_ne.push(emit_b_placeholder(out));
        ldr_w(out, 12, 9, 16); // cursor.function (must be 0 = iteration::Values)
        cmp_w_imm(out, 12, 0); miss_ne.push(emit_b_placeholder(out));
        // Load a = cursor.value (off 32), i = cursor.length (off 20)
        ldr_x(out, 12, 9, 32);
        ldr_w(out, 13, 9, 20);
        imm64(out, 14, source::js_undefined().word);
        cmp_x(out, 12, 14);
        let already_done = emit_b_placeholder(out);
        // Verify a is Object(Array)
        lsr_x_imm(out, 15, 12, 32);
        cmp_w(out, 15, 10); miss_ne.push(emit_b_placeholder(out));
        mov_w(out, 15, 12);
        cmp_x(out, 15, 11); miss_hs.push(emit_b_placeholder(out));
        emit_node_ptr(out, 10, 12, 15); // x10 = &nodes[a]
        ldrsb_w(out, 15, 10, 0);
        cmp_w_imm(out, 15, node_kind::Array); miss_ne.push(emit_b_placeholder(out));
        // If i >= a.length -> mark cursor.value = undefined, return Done (2)!
        ldr_w(out, 15, 10, 20);
        cmp_w(out, 13, 15);
        let now_done = emit_b_placeholder(out);
        // Check !a.initialized() && !(a.function & Bitmap) && i < a.count
        ldrb(out, 15, 10, 1);
        movz_w(out, 16, node_flag::Initialized);
        tst_w(out, 15, 16); miss_ne.push(emit_b_placeholder(out));
        ldr_w(out, 15, 10, 16);
        movz_w(out, 16, array_flag::Bitmap);
        tst_w(out, 15, 16); miss_ne.push(emit_b_placeholder(out));
        ldr_w(out, 15, 10, 28);
        cmp_w(out, 13, 15); miss_hs.push(emit_b_placeholder(out));
        // Load item = values[a.start + i], check not Empty and not Accessor
        ldr_w(out, 15, 10, 24);
        add_x(out, 15, 15, 13);
        ldr_x_idx(out, 1, 21, 15);
        lsr_x_imm(out, 15, 1, 32);
        imm32(out, 16, high_word::Empty); cmp_w(out, 15, 16); miss_eq.push(emit_b_placeholder(out));
        imm32(out, 16, high_word::Accessor); cmp_w(out, 15, 16); miss_eq.push(emit_b_placeholder(out));
        // Advance cursor.length = i + 1 and return (1, item)
        add_w_imm(out, 13, 13, 1);
        str_w(out, 13, 9, 20);
        movz_x(out, 0, 1);
        ret_ins(out);

        patch_b_cond(out, now_done, cond::HS, out.len);
        str_x(out, 14, 9, 32); // cursor.value = undefined
        patch_b_cond(out, already_done, cond::EQ, out.len);
        movz_x(out, 0, 2);
        ret_ins(out);

        let miss = out.len;
        for p in miss_ne { patch_b_cond(out, p, cond::NE, miss); }
        for p in miss_hs { patch_b_cond(out, p, cond::HS, miss); }
        for p in miss_lt { patch_b_cond(out, p, cond::LT, miss); }
        for p in miss_eq { patch_b_cond(out, p, cond::EQ, miss); }
        movz_x(out, 0, 0);
        ret_ins(out);
    }

    return s;
}

// ---- Whole-function ARM64 Baseline/Method Compiler ----

struct BranchFix { at: i64, target_rel: i64, kind: i64, cond_or_reg: i64 }
let bfix::Uncond: i64 = 0;
let bfix::Cond: i64 = 1;
let bfix::Cbz: i64 = 2;
let bfix::Cbnz: i64 = 3;

struct FnBuild {
    fid:          i64,
    start:        i64,
    count:        i64,
    const_base:   i64,
    locals:       i64,
    params:       i64,
    max_depth:    i64,
    frame_size:   i64,
    has_handlers: bool,
    strict:       bool,
    next_ic:      i64,
    ic_limit:     i64,
}

fn alloc_ic(b: FnBuild&) -> i64 {
    if b.next_ic >= b.ic_limit { return -1; }
    let id = b.next_ic;
    b.next_ic += 1;
    return id;
}

fn alloc_ic_pair(b: FnBuild&) -> i64 {
    if b.next_ic + 1 >= b.ic_limit { return -1; }
    let id = b.next_ic;
    b.next_ic += 2;
    return id;
}

// Store safepoint (rel_pc | (op_depth << 32)) into [x29, #fp_off::Safepoint]
fn emit_safepoint(out: u8[>..]&, rel_pc: i64, op_depth: i64) {
    let packed: u64 = ((rel_pc as u64) & 0xffffffff) | (((op_depth as u64) & 0xffff) << 32);
    imm64(out, 15, packed);
    str_x(out, 15, 29, fp_off::Safepoint);
}

// Check ctx.status != 0; if nonzero, jump to throw_fixups (which patches to function's throw/unwind epilogue).
fn emit_status_check(out: u8[>..]&, throw_fixups: i64[>..]&) {
    ldr_x(out, 15, 19, ctx_off::Status);
    throw_fixups.push(emit_b_placeholder(out)); // patched as cbnz x15, L_throw
}

// Load operand stack slot d into reg
inline fn load_op(out: u8[>..]&, reg: i64, d: i64) { ldr_x(out, reg, 25, d * 8); }
// Store reg into operand stack slot d
inline fn store_op(out: u8[>..]&, reg: i64, d: i64) { str_x(out, reg, 25, d * 8); }
// Load local slot s into reg
inline fn load_loc(out: u8[>..]&, reg: i64, s: i64) { ldr_x(out, reg, 24, s * 8); }
// Store reg into local slot s
inline fn store_loc(out: u8[>..]&, reg: i64, s: i64) { str_x(out, reg, 24, s * 8); }

// Emit constant value k of function b into reg (scalar inline, non-scalar from x22[const_base + k])
fn emit_const(out: u8[>..]&, code: const source::Code&, b: const FnBuild&, reg: i64, k: i64) {
    let c = code.constants[b.const_base + k];
    if c.is_number() || c.is_undefined() || c.is_null() || c.is_bool() {
        imm64(out, reg, c.word);
    } else {
        let idx = b.const_base + k;
        if idx < 4096 {
            ldr_x(out, reg, 22, idx * 8);
        } else {
            imm32(out, 14, idx);
            ldr_x_idx(out, reg, 22, 14);
        }
    }
}

fn emit_boolean(out: u8[>..]&, rd: i64, flag_reg: i64) {
    // rd = (high_word::Bool << 32) | (flag_reg & 1)
    imm64(out, 14, (high_word::Bool as u64) << 32);
    orr_x(out, rd, 14, flag_reg);
}

// Emit inline truthy check on reg -> sets x0 = 0 or 1 (fast path inline for obj/bool/null/undef, calls stub_truthy otherwise)
fn emit_truthy(out: u8[>..]&, src_reg: i64) {
    if src_reg != 0 { mov_x(out, 0, src_reg); }
    ldr_x(out, 16, 19, ctx_off::StubTruthy);
    blr_x(out, 16);
}

// Emit a simple Goose helper yield (caller must have already stored safepoint).
fn emit_helper_yield(out: u8[>..]&, op: i64, throw_fixups: i64[>..]&, check_status: bool = true) {
    emit_yield_call(out, op);
    if check_status { emit_status_check(out, throw_fixups); }
}

fn const_is_ascii(code: const source::Code&, idx: i64, text: const u8[:]) -> bool {
    if idx < 0 || idx >= code.constants.len { return false; }
    let v = code.constants[idx];
    if !v.is_string() { return false; }
    let s = code.strings[v.sid()];
    if s.len != text.len { return false; }
    for j in text.len {
        if code.units[s.start + j] != text[j] { return false; }
    }
    return true;
}

// Check if a function is eligible for whole-function ARM64 Method JIT compilation.
fn eligible(code: const source::Code&, fid: i64) -> bool {
    if fid < 0 || fid >= code.functions.len || fid >= code.heights.len { return false; }
    if fid < code.cold.len && code.cold[fid] != 0 { return false; }
    let f .= code.functions[fid];
    if f.generator || f.asynchronous || f.eval || f.kind >= constructor::BaseClass ||
        f.count == 0 || f.count > 4096 || f.locals > 128 || code.heights[fid] > 56 {
        return false;
    }
    // Verify all instructions in f are supported by compile_function
    let start: i64 = f.start;
    let end = start + f.count;
    for pc in start..end {
        let ok = match code.ins[pc] {
            Const, ConstTest, Undefined, Load, LoadGetNamed, LoadGetNamedStore, LoadJumpUnless,
            LoadLoad, LoadConst, Store, Pop, Dup, DupGetNamed, DupGetNamedLoad, DupStorePop,
            DupAnd, DupOr, DupPresent, DupNullish, Dup2, Dup3, Binary, StrictEq,
            StrictEqJumpUnless, StrictEqNot, StrictEqNotBranch, Not, NotBranch, Jump, JumpUnless,
            Return, NewObject, NewArray, Try, Throw, EndTry, Unary, Numeric2, Closure, Call,
            CallMethod, CallIterNext, Arguments, ArgumentsStore, Rest, Callee, Capture,
            CaptureRead, CaptureReadLoad, CaptureReadConst, CapturePair, NewCell, InitCell,
            ReadCell, WriteCell, GetNamed, GetIndexed, SetNamed, DefineNamed, SetIndexed,
            DefineIndexed, SetProto, Delete, In, Append, AppendHole, This, Global, GetGlobal,
            GlobalOp, ToString, Construct, NewTarget, PushFinally, PopFinally, EndFinally,
            CallFinally, DropCompletion, Pending, ForInStart, ForInNext, OwnKeys, IsEnumerable,
            CopyData, ToPropertyKey, RequireCoercible, TypeOf, Instanceof, GetIterator,
            RequireObject, CheckSpread, CallSpread, ConstructSpread, ThrowError, RegExpLiteral,
            IsCell, IsObject, Form, Literal => true,
            _ => false,
        };
        if !ok { return false; }
        // Exclude Closure of class constructors (rare; needs materialize_function)
        match code.ins[pc] {
            Closure cl => {
                let cfid: i64 = code.children[f.children + cl.child];
                if cfid < 0 || cfid >= code.functions.len || code.functions[cfid].kind >= constructor::BaseClass { return false; }
            },
            GetIterator gi => { if gi.asynchronous { return false; } },
            _ => {},
        }
    }
    return true;
}

// Helper: emit inline ARM64 numeric binary op (x0=a, x1=b) with fallback to stub_binary_slow.
// Result left in x0.
fn emit_binary_op(out: u8[>..]&, op: u8, rel_pc: i64, live_ops: i64, throw_fixups: i64[>..]&) {
    let is_arith = op == opcode::Add || op == opcode::Plus || op == opcode::Sub || op == opcode::Mul || op == opcode::Div;
    let is_cmp = op == opcode::Lt || op == opcode::CompareLt || op == opcode::Le || op == opcode::CompareLe ||
        op == opcode::Gt || op == opcode::CompareGt || op == opcode::Ge || op == opcode::CompareGe;
    let is_bit = op == opcode::BitAnd || op == opcode::BitOr || op == opcode::BitXor ||
        op == opcode::Shl || op == opcode::Sar || op == opcode::UShr;
    if is_arith || is_cmp || is_bit {
        cmp_x(out, 0, 27);
        let slow1 = emit_b_placeholder(out);
        cmp_x(out, 1, 27);
        let slow2 = emit_b_placeholder(out);
        if is_arith {
            fmov_d_x(out, 0, 0);
            fmov_d_x(out, 1, 1);
            if op == opcode::Add || op == opcode::Plus { fadd_d(out, 0, 0, 1); }
            else if op == opcode::Sub { fsub_d(out, 0, 0, 1); }
            else if op == opcode::Mul { fmul_d(out, 0, 0, 1); }
            else { fdiv_d(out, 0, 0, 1); }
            fmov_x_d(out, 0, 0);
            emit_canon_nan(out, 0, 14);
        } else if is_cmp {
            fmov_d_x(out, 0, 0);
            fmov_d_x(out, 1, 1);
            fcmp_d(out, 0, 1);
            let c = if op == opcode::Lt || op == opcode::CompareLt { cond::MI }
                else if op == opcode::Le || op == opcode::CompareLe { cond::LS }
                else if op == opcode::Gt || op == opcode::CompareGt { cond::GT }
                else { cond::GE };
            cset_x(out, 15, c);
            emit_boolean(out, 0, 15);
        } else {
            // Bitwise: check biased exponent < 1086 (exact 64-bit fcvtzs), then 32-bit bitwise op!
            // ubfx x9, x0, #52, #11; cmp x9, #1086; b.hs slow
            w32(out, 0xd374f809); // ubfx x9, x0, #52, #11
            cmp_imm(out, 9, 1086);
            let slow3 = emit_b_placeholder(out);
            w32(out, 0xd374f829); // ubfx x9, x1, #52, #11
            cmp_imm(out, 9, 1086);
            let slow4 = emit_b_placeholder(out);
            fmov_d_x(out, 0, 0); fmov_d_x(out, 1, 1);
            fcvtzs_x_d(out, 9, 0); fcvtzs_x_d(out, 10, 1);
            let word = match op {
                opcode::BitAnd => 0x0a000000, opcode::BitOr => 0x2a000000, opcode::BitXor => 0x4a000000,
                opcode::Shl => 0x1ac02000, opcode::Sar => 0x1ac02800, _ => 0x1ac02400,
            };
            w32(out, word | (10 << 16) | (9 << 5) | 9);
            if op == opcode::UShr { ucvtf_d_w(out, 0, 9); } else { scvtf_d_w(out, 0, 9); }
            fmov_x_d(out, 0, 0);
            let done_b = emit_b_placeholder(out);
            let slow_b = out.len;
            patch_b_cond(out, slow1, cond::HS, slow_b);
            patch_b_cond(out, slow2, cond::HS, slow_b);
            patch_b_cond(out, slow3, cond::HS, slow_b);
            patch_b_cond(out, slow4, cond::HS, slow_b);
            emit_safepoint(out, rel_pc, live_ops);
            movz_w(out, 2, op);
            ldr_x(out, 16, 19, ctx_off::StubBinarySlow);
            blr_x(out, 16);
            emit_status_check(out, throw_fixups);
            patch_b(out, done_b, out.len);
            return;
        }
        let done = emit_b_placeholder(out);
        let slow = out.len;
        patch_b_cond(out, slow1, cond::HS, slow);
        patch_b_cond(out, slow2, cond::HS, slow);
        emit_safepoint(out, rel_pc, live_ops);
        movz_w(out, 2, op);
        ldr_x(out, 16, 19, ctx_off::StubBinarySlow);
        blr_x(out, 16);
        emit_status_check(out, throw_fixups);
        patch_b(out, done, out.len);
        return;
    }
    if op == opcode::LooseEq {
        // Fast inline path for same-number, identical non-number word, and null/undefined LooseEq
        cmp_x(out, 0, 27);
        let a_not_num = emit_b_placeholder(out);
        cmp_x(out, 1, 27);
        let b_not_num = emit_b_placeholder(out);
        fmov_d_x(out, 0, 0);
        fmov_d_x(out, 1, 1);
        fcmp_d(out, 0, 1);
        cset_x(out, 15, cond::EQ);
        emit_boolean(out, 0, 15);
        let done_num = emit_b_placeholder(out);

        patch_b_cond(out, a_not_num, cond::HS, out.len);
        cmp_x(out, 0, 1);
        let not_same_w = emit_b_placeholder(out);
        imm64(out, 0, source::boolean(true).word);
        let done_same = emit_b_placeholder(out);

        patch_b_cond(out, b_not_num, cond::HS, out.len);
        patch_b_cond(out, not_same_w, cond::NE, out.len);
        lsr_x_imm(out, 9, 0, 32);
        lsr_x_imm(out, 10, 1, 32);
        imm32(out, 11, high_word::Undefined);
        imm32(out, 12, high_word::Null);
        cmp_w(out, 9, 11); cset_x(out, 13, cond::EQ);
        cmp_w(out, 9, 12); cset_x(out, 14, cond::EQ);
        orr_x(out, 13, 13, 14);
        cmp_w(out, 10, 11); cset_x(out, 14, cond::EQ);
        cmp_w(out, 10, 12); cset_x(out, 15, cond::EQ);
        orr_x(out, 14, 14, 15);
        orr_x(out, 15, 13, 14);
        let not_nullish = emit_b_placeholder(out); // cbz x15
        imm32(out, 11, high_word::BigInt);
        cmp_w(out, 9, 11); let is_bi1 = emit_b_placeholder(out);
        cmp_w(out, 10, 11); let is_bi2 = emit_b_placeholder(out);
        and_w(out, 15, 13, 14);
        emit_boolean(out, 0, 15);
        let done_l = emit_b_placeholder(out);
        let slow_l = out.len;
        patch_cbz_x(out, not_nullish, 15, slow_l);
        patch_b_cond(out, is_bi1, cond::EQ, slow_l);
        patch_b_cond(out, is_bi2, cond::EQ, slow_l);
        emit_safepoint(out, rel_pc, live_ops);
        movz_w(out, 2, op);
        ldr_x(out, 16, 19, ctx_off::StubBinarySlow);
        blr_x(out, 16);
        emit_status_check(out, throw_fixups);
        patch_b(out, done_num, out.len);
        patch_b(out, done_same, out.len);
        patch_b(out, done_l, out.len);
        return;
    }
    emit_safepoint(out, rel_pc, live_ops);
    movz_w(out, 2, op);
    ldr_x(out, 16, 19, ctx_off::StubBinarySlow);
    blr_x(out, 16);
    emit_status_check(out, throw_fixups);
}

// Emit inline CellGet (cell in x0 -> value in x0; slow path yields ReadCell)
fn emit_read_cell(out: u8[>..]&, rel_pc: i64, live_ops: i64, throw_fixups: i64[>..]&) {
    lsr_x_imm(out, 9, 0, 32);
    imm32(out, 10, high_word::Object);
    cmp_w(out, 9, 10); let s1 = emit_b_placeholder(out);
    mov_w(out, 9, 0);
    ldr_x(out, 10, 19, ctx_off::NodesHdr);
    ldr_x(out, 10, 10, 8);
    cmp_x(out, 9, 10); let s2 = emit_b_placeholder(out);
    emit_node_ptr(out, 9, 0, 10);
    ldrsb_w(out, 10, 9, 0);
    cmp_w_imm(out, 10, node_kind::Binding); let s3 = emit_b_placeholder(out);
    ldrb(out, 10, 9, 1);
    movz_w(out, 11, node_flag::Initialized);
    tst_w(out, 10, 11); let s4 = emit_b_placeholder(out);
    ldr_x(out, 0, 9, 32); // row.value
    let done = emit_b_placeholder(out);

    let slow = out.len;
    patch_b_cond(out, s1, cond::NE, slow);
    patch_b_cond(out, s2, cond::HS, slow);
    patch_b_cond(out, s3, cond::NE, slow);
    patch_b_cond(out, s4, cond::EQ, slow);
    emit_safepoint(out, rel_pc, live_ops);
    str_x(out, 0, 19, ctx_off::Arg0);
    emit_helper_yield(out, yield_op::ReadCell, throw_fixups);
    patch_b(out, done, out.len);
}

// Emit inline InitCell (cell in x0, val in x1; slow path yields InitCell)
fn emit_init_cell(out: u8[>..]&, rel_pc: i64, live_ops: i64, throw_fixups: i64[>..]&) {
    lsr_x_imm(out, 9, 0, 32);
    imm32(out, 10, high_word::Object);
    cmp_w(out, 9, 10); let s1 = emit_b_placeholder(out);
    mov_w(out, 9, 0);
    ldr_x(out, 10, 19, ctx_off::MinWritable);
    cmp_x(out, 9, 10); let s2 = emit_b_placeholder(out);
    ldr_x(out, 10, 19, ctx_off::NodesHdr);
    ldr_x(out, 10, 10, 8);
    cmp_x(out, 9, 10); let s3 = emit_b_placeholder(out);
    emit_node_ptr(out, 9, 0, 10);
    ldrsb_w(out, 10, 9, 0);
    cmp_w_imm(out, 10, node_kind::Binding); let s4 = emit_b_placeholder(out);
    ldrb(out, 10, 9, 1);
    movz_w(out, 11, node_flag::Initialized);
    tst_w(out, 10, 11); let s5 = emit_b_placeholder(out); // b.ne slow (already init -> check immutable/sealed)
    orr_w(out, 10, 10, 11);
    strb(out, 10, 9, 1);
    str_x(out, 1, 9, 32);
    let done = emit_b_placeholder(out);

    let slow = out.len;
    patch_b_cond(out, s1, cond::NE, slow);
    patch_b_cond(out, s2, cond::LT, slow);
    patch_b_cond(out, s3, cond::HS, slow);
    patch_b_cond(out, s4, cond::NE, slow);
    patch_b_cond(out, s5, cond::NE, slow);
    emit_safepoint(out, rel_pc, live_ops);
    stp_x(out, 0, 1, 19, ctx_off::Arg0);
    emit_helper_yield(out, yield_op::InitCell, throw_fixups);
    patch_b(out, done, out.len);
}

// Emit inline WriteCell (cell in x0, val in x1; slow path yields WriteCell)
fn emit_write_cell(out: u8[>..]&, rel_pc: i64, live_ops: i64, throw_fixups: i64[>..]&) {
    lsr_x_imm(out, 9, 0, 32);
    imm32(out, 10, high_word::Object);
    cmp_w(out, 9, 10); let s1 = emit_b_placeholder(out);
    mov_w(out, 9, 0);
    ldr_x(out, 10, 19, ctx_off::MinWritable);
    cmp_x(out, 9, 10); let s2 = emit_b_placeholder(out);
    ldr_x(out, 10, 19, ctx_off::NodesHdr);
    ldr_x(out, 10, 10, 8);
    cmp_x(out, 9, 10); let s3 = emit_b_placeholder(out);
    emit_node_ptr(out, 9, 0, 10);
    ldrsb_w(out, 10, 9, 0);
    cmp_w_imm(out, 10, node_kind::Binding); let s4 = emit_b_placeholder(out);
    ldrb(out, 10, 9, 1);
    movz_w(out, 11, node_flag::Initialized | node_flag::Immutable);
    and_w(out, 10, 10, 11);
    cmp_w_imm(out, 10, node_flag::Initialized); let s5 = emit_b_placeholder(out);
    str_x(out, 1, 9, 32);
    let done = emit_b_placeholder(out);

    let slow = out.len;
    patch_b_cond(out, s1, cond::NE, slow);
    patch_b_cond(out, s2, cond::LT, slow);
    patch_b_cond(out, s3, cond::HS, slow);
    patch_b_cond(out, s4, cond::NE, slow);
    patch_b_cond(out, s5, cond::NE, slow);
    emit_safepoint(out, rel_pc, live_ops);
    stp_x(out, 0, 1, 19, ctx_off::Arg0);
    emit_helper_yield(out, yield_op::WriteCell, throw_fixups);
    patch_b(out, done, out.len);
}

// Emit backedge step accounting & fuel/reclaim check.
fn emit_backedge_check(out: u8[>..]&, target_rel: i64, live_ops: i64, steps: i64, throw_fixups: i64[>..]&) {
    let s = max(1, min(steps, 4095));
    subs_imm(out, 28, 28, s);
    let ok = emit_b_placeholder(out);
    emit_safepoint(out, target_rel, live_ops);
    emit_helper_yield(out, yield_op::BackedgeCheck, throw_fixups);
    patch_b_cond(out, ok, cond::GT, out.len);
}

// Emit local materialization of deferred strict `arguments` slot if it is still js_hole().
fn emit_materialize_args_if_hole(out: u8[>..]&, b: const FnBuild&, slot: i64, rel_pc: i64, live_ops: i64, throw_fixups: i64[>..]&) {
    load_loc(out, 0, slot);
    imm64(out, 14, source::js_hole().word);
    cmp_x(out, 0, 14);
    let ok = emit_b_placeholder(out);
    emit_safepoint(out, rel_pc, live_ops);
    imm32(out, 9, b.fid);
    movz_x(out, 10, 0); // rest=false, skip=0
    stp_x(out, 9, 10, 19, ctx_off::Arg0);
    emit_helper_yield(out, yield_op::MakeArguments, throw_fixups);
    store_loc(out, 0, slot);
    patch_b_cond(out, ok, cond::NE, out.len);
}

// Compile one whole JS function to ARM64 machine code in `out`.
// Returns `(ok, new_next_ic, osr_offset)` where `osr_offset > 0` is the OSR entry offset.
fn compile_function(code: const source::Code&, fid: i64, out: u8[>..]&, next_ic: i64, ic_limit: i64) -> bool, i64, i64 {
    if !eligible(code, fid) { return false, next_ic, 0; }
    let f .= code.functions[fid];
    let start:     i64 = f.start;
    let count:     i64 = f.count;
    let locals:    i64 = f.locals;
    let params:    i64 = f.params;
    let max_depth: i64 = (code.heights[fid] as i64) + 4;

    // Pass 1: scan for handlers, deferred strict arguments slot, and jump targets
    var has_handlers = false;
    var is_target: bool[>..] = [];
    is_target.resize(count + 1, false);
    var osr_targets: bool[>..] = [];
    osr_targets.resize(count + 1, false);
    var has_osr = false;
    var deferred_slot:   i64 = -1;
    var arg_slot_writes: i64 = 0;

    if f.strict && count >= 2 {
        match code.ins[start] {
            ArgumentsStore st => { deferred_slot = st.slot; },
            Arguments => {
                match code.ins[start + 1] {
                    Store st => { deferred_slot = st.slot; },
                    _ => {},
                }
            },
            _ => {},
        }
        if deferred_slot < params { deferred_slot = -1; }
    }

    for i in count {
        let ins = code.ins[start + i];
        match ins {
            Try t => {
                has_handlers = true;
                let rel = t.to - start;
                if rel >= 0 && rel < count { is_target[rel] = true; }
            },
            PushFinally pf => {
                has_handlers = true;
                let rel = pf.to - start;
                if rel >= 0 && rel < count { is_target[rel] = true; }
            },
            EndTry, PopFinally, EndFinally, CallFinally, DropCompletion, Pending => { has_handlers = true; },
            Jump j => {
                let rel = j.to - start;
                if rel >= 0 && rel < count {
                    is_target[rel] = true;
                    if rel <= i && (rel == 0 || source::op_depth(code, j.to) == 0) {
                        osr_targets[rel] = true;
                        has_osr = true;
                    }
                }
            },
            JumpUnless j => { let rel = j.to - start; if rel >= 0 && rel < count { is_target[rel] = true; } },
            LoadJumpUnless l => { let rel = i + 1 + l.rel; if rel >= 0 && rel < count { is_target[rel] = true; } },
            DupAnd d => { let rel = d.to - start; if rel >= 0 && rel < count { is_target[rel] = true; } },
            DupOr d => { let rel = d.to - start; if rel >= 0 && rel < count { is_target[rel] = true; } },
            DupPresent d => { let rel = d.to - start; if rel >= 0 && rel < count { is_target[rel] = true; } },
            DupNullish d => { let rel = d.to - start; if rel >= 0 && rel < count { is_target[rel] = true; } },
            StrictEqJumpUnless j => { let rel = j.to - start; if rel >= 0 && rel < count { is_target[rel] = true; } },
            StrictEqNotBranch j => { let rel = j.to - start; if rel >= 0 && rel < count { is_target[rel] = true; } },
            NotBranch j => { let rel = j.to - start; if rel >= 0 && rel < count { is_target[rel] = true; } },
            CallIterNext ci => {
                let rel = ci.done_to - start;
                if rel >= 0 && rel < count { is_target[rel] = true; }
                if i + 8 < count { is_target[i + 8] = true; }
            },
            Store st => { if deferred_slot >= 0 && st.slot == deferred_slot && i != 1 { arg_slot_writes += 1; } },
            DupStorePop st => { if deferred_slot >= 0 && st.slot == deferred_slot { arg_slot_writes += 1; } },
            LoadGetNamedStore st => { if deferred_slot >= 0 && st.dst == deferred_slot { arg_slot_writes += 1; } },
            _ => {},
        }
    }
    if arg_slot_writes > 0 { deferred_slot = -1; }

    let handlers_bytes = if has_handlers { max_frame_handlers * 32 } else { 0 };
    let raw_frame = fp_off::HeaderSize + (locals + max_depth) * 8 + handlers_bytes;
    let frame_size = (raw_frame + 15) & ~15;
    if frame_size >= 4096 { return false, next_ic, 0; }

    var b = FnBuild {
        fid:          fid, start: start, count: count, const_base: f.constants,
        locals:       locals, params: params, max_depth: max_depth, frame_size: frame_size,
        has_handlers: has_handlers, strict: f.strict, next_ic: next_ic, ic_limit: ic_limit,
    };

    var pc_offsets: i64[>..] = [];
    pc_offsets.resize(count + 1, -1);
    var fixups:       BranchFix[>..] = [];
    var ret_fixups:   i64[>..]       = [];
    var throw_fixups: i64[>..]       = [];

    // ---- Function Prologue ----
    // x0=callee, x1=receiver, x2=argc, x3..x6=a0..a3, x7=extra_args_ptr
    sub_imm(out, 31, 31, frame_size);
    stp_x(out, 29, 30, 31, fp_off::PrevFp);
    mov_from_sp(out, 29);
    stp_x(out, 24, 25, 29, fp_off::PrevX24);
    str_x(out, 26, 29, fp_off::PrevX26);
    // meta = (fid: u32) | ((argc: u32) << 32)
    imm32(out, 9, fid);
    orr_x(out, 9, 9, 2, 32);
    str_x(out, 9, 29, fp_off::Meta);
    stp_x(out, 0, 1, 29, fp_off::Callee);     // callee, receiver
    stp_x(out, 7, 31, 29, fp_off::ExtraArgs); // extra_args_ptr, safepoint=0
    stp_x(out, 3, 4, 29, fp_off::RawA0);
    stp_x(out, 5, 6, 29, fp_off::RawA2);
    if has_handlers {
        let h_off = fp_off::HeaderSize + (locals + max_depth) * 8;
        add_imm(out, 9, 29, h_off);
        stp_x(out, 9, 31, 29, fp_off::HandlersPtr);
    } else {
        stp_x(out, 31, 31, 29, fp_off::HandlersPtr);
    }
    add_imm(out, 24, 29, fp_off::HeaderSize);
    add_imm(out, 25, 24, locals * 8);
    if f.captures > 0 {
        emit_node_ptr(out, 9, 0, 10);
        ldr_w(out, 26, 9, 24); // Node.start (capture base)
    } else {
        movz_x(out, 26, 0);
    }
    // Increment ctx.depth and decrement steps_left (x28)
    ldr_x(out, 9, 19, ctx_off::Depth);
    add_imm(out, 9, 9, 1);
    str_x(out, 9, 19, ctx_off::Depth);
    subs_imm(out, 28, 28, 1);
    // Initialize locals[0..locals-1]
    imm64(out, 15, source::js_undefined().word);
    for l in locals {
        if l < params {
            if l < 4 {
                cmp_imm(out, 2, l);
                csel_x(out, 9, 3 + l, 15, cond::HI);
                store_loc(out, 9, l);
            } else {
                cmp_imm(out, 2, l);
                let l_und = emit_b_placeholder(out);
                ldr_x(out, 9, 7, (l - 4) * 8);
                let l_st = emit_b_placeholder(out);
                patch_b_cond(out, l_und, cond::LS, out.len);
                mov_x(out, 9, 15);
                patch_b(out, l_st, out.len);
                store_loc(out, 9, l);
            }
        } else {
            store_loc(out, 15, l);
        }
    }

    // ---- Bytecode emission loop ----
    var i:       i64 = 0;
    var x0_slot: i64 = -1; // write-through TOS cache: operand slot currently mirrored in x0 (-1 = none)
    while i < count {
        pc_offsets[i] = out.len;
        if is_target[i] { x0_slot = -1; }
        let abs_pc = start + i;
        let d = if i == 0 { 0 } else { source::op_depth(code, abs_pc) };
        if d < 0 { x0_slot = -1; i += 1; continue; }
        let ins = code.ins[abs_pc];
        // Keep Method JIT field_cache site PCs disjoint from both the interpreter
        // (0 + abs_pc) and build-time AOT (0x40000000 + static GSP offset, which
        // differs from runtime code.ins indices once cold functions are thawed).
        let site_pc: i64 = 0x20000000 + abs_pc;

        // Peephole A: Strict deferred arguments init (`Arguments; Store slot` or `ArgumentsStore slot`)
        if i == 0 && deferred_slot >= 0 {
            imm64(out, 9, source::js_hole().word);
            store_loc(out, 9, deferred_slot);
            if !is_target[1] {
                x0_slot = -1;
                i += 2;
                continue;
            }
        }

        // Peephole B: Deferred arguments `.length` and `arguments[i]` (avoids materializing Arguments object!)
        if deferred_slot >= 0 {
            var arg_len_k:   i64 = -1;
            var arg_len_dst: i64 = -1;
            match ins {
                LoadGetNamed l => { if l.slot == deferred_slot && i + 1 < count && !is_target[i + 1] { arg_len_k = l.k; } },
                LoadGetNamedStore l => { if l.slot == deferred_slot && i + 2 < count && !is_target[i + 1] && !is_target[i + 2] { arg_len_k = l.k; arg_len_dst = l.dst; } },
                _ => {},
            }
            if arg_len_k >= 0 && const_is_ascii(code, f.constants + arg_len_k, "length") {
                let skip_n = if arg_len_dst >= 0 { 3 } else { 2 };
                load_loc(out, 0, deferred_slot);
                imm64(out, 14, source::js_hole().word);
                cmp_x(out, 0, 14);
                let not_hole = emit_b_placeholder(out);
                ldr_w(out, 9, 29, fp_off::Meta + 4); // argc
                ucvtf_d_w(out, 0, 9);
                fmov_x_d(out, 0, 0);
                let done_al = emit_b_placeholder(out);
                patch_b_cond(out, not_hole, cond::NE, out.len);
                let ic_id = alloc_ic_pair(b);
                emit_safepoint(out, i + 2, d);
                imm32(out, 2, site_pc + 1);
                emit_const(out, code, b, 3, arg_len_k);
                if ic_id >= 0 {
                    imm32(out, 1, ic_id);
                    ldr_x(out, 16, 19, ctx_off::StubGetNamed);
                    blr_x(out, 16);
                    emit_status_check(out, throw_fixups);
                } else {
                    imm32(out, 1, -1);
                    stp_x(out, 0, 1, 19, ctx_off::Arg0);
                    stp_x(out, 2, 3, 19, ctx_off::Arg2);
                    emit_helper_yield(out, yield_op::GetNamedMiss, throw_fixups);
                }
                patch_b(out, done_al, out.len);
                if arg_len_dst >= 0 {
                    store_loc(out, 0, arg_len_dst);
                    x0_slot = -1;
                } else {
                    store_op(out, 0, d);
                    x0_slot = d;
                }
                i += skip_n;
                continue;
            }
            // Deferred `arguments[const_idx]` (LoadConst + GetIndexed)
            let arg_ck = match ins {
                LoadConst lc => if lc.slot == deferred_slot && i + 2 < count && !is_target[i + 1] && !is_target[i + 2] &&
                    (match code.ins[abs_pc + 2] { GetIndexed => true, _ => false }) { lc.k as i64 } else { -1 },
                _ => -1,
            };
            if arg_ck >= 0 {
                let cv = code.constants[f.constants + arg_ck];
                let idx = if cv.is_number() && cv.num() >= 0 && cv.num() < 1024 && trunc(cv.num()) == cv.num() { cv.num() as i64 } else { -1 };
                if idx >= 0 {
                    load_loc(out, 0, deferred_slot);
                    imm64(out, 14, source::js_hole().word);
                    cmp_x(out, 0, 14);
                    let not_h = emit_b_placeholder(out);
                    ldr_w(out, 9, 29, fp_off::Meta + 4); // argc
                    cmp_w_imm(out, 9, idx);
                    let oob_a = emit_b_placeholder(out); // b.ls slow_mat
                    if idx < 4 {
                        ldr_x(out, 0, 29, fp_off::RawA0 + idx * 8);
                    } else {
                        ldr_x(out, 10, 29, fp_off::ExtraArgs);
                        ldr_x(out, 0, 10, (idx - 4) * 8);
                    }
                    let done_ai = emit_b_placeholder(out);
                    let slow_ai = out.len;
                    patch_b_cond(out, not_h, cond::NE, slow_ai);
                    patch_b_cond(out, oob_a, cond::LS, slow_ai);
                    emit_materialize_args_if_hole(out, b, deferred_slot, i, d, throw_fixups);
                    load_loc(out, 0, deferred_slot);
                    emit_const(out, code, b, 1, arg_ck);
                    emit_safepoint(out, i + 3, d);
                    imm32(out, 2, site_pc + 2);
                    ldr_x(out, 16, 19, ctx_off::StubGetElem);
                    blr_x(out, 16);
                    emit_status_check(out, throw_fixups);
                    patch_b(out, done_ai, out.len);
                    store_op(out, 0, d);
                    x0_slot = d;
                    i += 3;
                    continue;
                }
            }
            // Deferred `arguments[local_idx]` (LoadLoad + GetIndexed)
            let arg_lidx = match ins {
                LoadLoad ll => if ll.a == deferred_slot && ll.b != deferred_slot && i + 2 < count && !is_target[i + 1] && !is_target[i + 2] &&
                    (match code.ins[abs_pc + 2] { GetIndexed => true, _ => false }) { ll.b as i64 } else { -1 },
                _ => -1,
            };
            if arg_lidx >= 0 {
                load_loc(out, 0, deferred_slot);
                imm64(out, 14, source::js_hole().word);
                cmp_x(out, 0, 14);
                let not_hl = emit_b_placeholder(out);
                load_loc(out, 1, arg_lidx);
                cmp_x(out, 1, 27);
                let not_numl = emit_b_placeholder(out);
                fmov_d_x(out, 0, 1);
                fcvtzs_w_d(out, 10, 0);
                ucvtf_d_w(out, 1, 10);
                fcmp_d(out, 0, 1);
                let not_intl = emit_b_placeholder(out);
                ldr_w(out, 9, 29, fp_off::Meta + 4); // argc
                cmp_w(out, 10, 9);
                let oob_al = emit_b_placeholder(out); // b.hs slow
                cmp_w_imm(out, 10, 4);
                let is_extral = emit_b_placeholder(out);
                add_imm(out, 9, 29, fp_off::RawA0);
                ldr_x_idx(out, 0, 9, 10);
                let done_ail = emit_b_placeholder(out);
                patch_b_cond(out, is_extral, cond::HS, out.len);
                ldr_x(out, 9, 29, fp_off::ExtraArgs);
                sub_imm(out, 10, 10, 4);
                ldr_x_idx(out, 0, 9, 10);
                let done_ail2 = emit_b_placeholder(out);
                let slow_ail = out.len;
                patch_b_cond(out, not_hl, cond::NE, slow_ail);
                patch_b_cond(out, not_numl, cond::HS, slow_ail);
                patch_b_cond(out, not_intl, cond::NE, slow_ail);
                patch_b_cond(out, oob_al, cond::HS, slow_ail);
                emit_materialize_args_if_hole(out, b, deferred_slot, i, d, throw_fixups);
                load_loc(out, 0, deferred_slot);
                load_loc(out, 1, arg_lidx);
                emit_safepoint(out, i + 3, d);
                imm32(out, 2, site_pc + 2);
                ldr_x(out, 16, 19, ctx_off::StubGetElem);
                blr_x(out, 16);
                emit_status_check(out, throw_fixups);
                patch_b(out, done_ail, out.len);
                patch_b(out, done_ail2, out.len);
                store_op(out, 0, d);
                x0_slot = d;
                i += 3;
                continue;
            }
        }

        // Peephole C: ConstTest (`Const null/undef; LooseEq; [Not;] JumpUnless`)
        let handled_const_test = match ins {
            ConstTest ct => {
                let skip = if ct.nullish { 3 } else { 2 };
                if i + skip < count && !is_target[i + 1] && !is_target[i + 2] && (!ct.nullish || !is_target[i + 3]) {
                    let target_rel = match code.ins[abs_pc + skip] {
                        JumpUnless j => j.to - start,
                        _ => -1,
                    };
                    if target_rel >= 0 {
                        if x0_slot != d - 1 { load_op(out, 0, d - 1); }
                        // Reject BigInt (fall back to unfused? Actually BigInt is never null/undef!)
                        // Wait: BigInt == null is ALSO false! (In JS, 0n == null is false, 0n == undefined is false!)
                        // Only check null || undefined!
                        lsr_x_imm(out, 9, 0, 32);
                        imm32(out, 10, high_word::Undefined);
                        cmp_w(out, 9, 10); cset_x(out, 11, cond::EQ);
                        imm32(out, 10, high_word::Null);
                        cmp_w(out, 9, 10); cset_x(out, 12, cond::EQ);
                        orr_x(out, 11, 11, 12);
                        if target_rel <= i {
                            // Backedge: only check fuel if branch taken
                            if ct.nullish {
                                // branch to target_rel if nullish (x11 != 0)
                                let fall = emit_b_placeholder(out);
                                emit_backedge_check(out, target_rel, d - 1, skip + 1, throw_fixups);
                                fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: bfix::Uncond, cond_or_reg: 0 });
                                patch_cbz_x(out, fall, 11, out.len);
                            } else {
                                // branch to target_rel if NOT nullish (x11 == 0)
                                let fall = emit_b_placeholder(out);
                                emit_backedge_check(out, target_rel, d - 1, skip + 1, throw_fixups);
                                fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: bfix::Uncond, cond_or_reg: 0 });
                                patch_cbnz_x(out, fall, 11, out.len);
                            }
                        } else {
                            fixups.push(BranchFix {
                                at:   emit_b_placeholder(out), target_rel: target_rel,
                                kind: if ct.nullish { bfix::Cbnz } else { bfix::Cbz }, cond_or_reg: 11,
                            });
                        }
                        x0_slot = -1;
                        i += skip + 1;
                        true
                    } else { false }
                } else { false }
            },
            _ => false,
        };
        if handled_const_test { continue; }

        // Peephole D: CaptureRead / CaptureReadLoad / CaptureReadConst (fuses GetCapture + CellGet [+ Load/Const]!)
        let handled_cap_read = match ins {
            CaptureRead cr => {
                if i + 1 < count && !is_target[i + 1] {
                    imm32(out, 9, cr.slot);
                    add_x(out, 9, 26, 9);
                    ldr_x_idx(out, 0, 21, 9);
                    emit_read_cell(out, i + 2, d, throw_fixups);
                    store_op(out, 0, d);
                    x0_slot = d;
                    i += 2;
                    true
                } else { false }
            },
            CaptureReadLoad cr => {
                if i + 2 < count && !is_target[i + 1] && !is_target[i + 2] && deferred_slot != cr.local {
                    imm32(out, 9, cr.slot);
                    add_x(out, 9, 26, 9);
                    ldr_x_idx(out, 0, 21, 9);
                    emit_read_cell(out, i + 2, d, throw_fixups);
                    store_op(out, 0, d);
                    load_loc(out, 0, cr.local);
                    store_op(out, 0, d + 1);
                    x0_slot = d + 1;
                    i += 3;
                    true
                } else if i + 1 < count && !is_target[i + 1] {
                    imm32(out, 9, cr.slot);
                    add_x(out, 9, 26, 9);
                    ldr_x_idx(out, 0, 21, 9);
                    emit_read_cell(out, i + 2, d, throw_fixups);
                    store_op(out, 0, d);
                    x0_slot = d;
                    i += 2;
                    true
                } else { false }
            },
            CaptureReadConst cr => {
                if i + 2 < count && !is_target[i + 1] && !is_target[i + 2] {
                    imm32(out, 9, cr.slot);
                    add_x(out, 9, 26, 9);
                    ldr_x_idx(out, 0, 21, 9);
                    emit_read_cell(out, i + 2, d, throw_fixups);
                    store_op(out, 0, d);
                    emit_const(out, code, b, 0, cr.k);
                    store_op(out, 0, d + 1);
                    x0_slot = d + 1;
                    i += 3;
                    true
                } else if i + 1 < count && !is_target[i + 1] {
                    imm32(out, 9, cr.slot);
                    add_x(out, 9, 26, 9);
                    ldr_x_idx(out, 0, 21, 9);
                    emit_read_cell(out, i + 2, d, throw_fixups);
                    store_op(out, 0, d);
                    x0_slot = d;
                    i += 2;
                    true
                } else { false }
            },
            _ => false,
        };
        if handled_cap_read { continue; }

        // Peephole E: StrictEqJumpUnless / StrictEqNot / StrictEqNotBranch
        let handled_seq = match ins {
            StrictEqJumpUnless j => {
                if i + 1 < count && !is_target[i + 1] {
                    let target_rel = j.to - start;
                    load_op(out, 0, d - 2);
                    load_op(out, 1, d - 1);
                    emit_safepoint(out, i + 1, d - 2);
                    ldr_x(out, 16, 19, ctx_off::StubStrictEq);
                    blr_x(out, 16);
                    emit_status_check(out, throw_fixups);
                    if target_rel <= i {
                        let fall = emit_b_placeholder(out);
                        emit_backedge_check(out, target_rel, d - 2, 2, throw_fixups);
                        fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: bfix::Uncond, cond_or_reg: 0 });
                        patch_cbnz_x(out, fall, 0, out.len);
                    } else {
                        fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: bfix::Cbz, cond_or_reg: 0 });
                    }
                    x0_slot = -1;
                    i += 2;
                    true
                } else { false }
            },
            StrictEqNotBranch j => {
                if i + 2 < count && !is_target[i + 1] && !is_target[i + 2] {
                    let target_rel = j.to - start;
                    load_op(out, 0, d - 2);
                    load_op(out, 1, d - 1);
                    emit_safepoint(out, i + 1, d - 2);
                    ldr_x(out, 16, 19, ctx_off::StubStrictEq);
                    blr_x(out, 16);
                    emit_status_check(out, throw_fixups);
                    if target_rel <= i {
                        let fall = emit_b_placeholder(out);
                        emit_backedge_check(out, target_rel, d - 2, 3, throw_fixups);
                        fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: bfix::Uncond, cond_or_reg: 0 });
                        patch_cbz_x(out, fall, 0, out.len);
                    } else {
                        fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: bfix::Cbnz, cond_or_reg: 0 });
                    }
                    x0_slot = -1;
                    i += 3;
                    true
                } else { false }
            },
            StrictEqNot => {
                if i + 1 < count && !is_target[i + 1] {
                    load_op(out, 0, d - 2);
                    load_op(out, 1, d - 1);
                    emit_safepoint(out, i + 1, d - 2);
                    ldr_x(out, 16, 19, ctx_off::StubStrictEq);
                    blr_x(out, 16);
                    emit_status_check(out, throw_fixups);
                    // invert x0 (0 <-> 1)
                    cmp_imm(out, 0, 0);
                    cset_x(out, 15, cond::EQ);
                    emit_boolean(out, 0, 15);
                    store_op(out, 0, d - 2);
                    x0_slot = d - 2;
                    i += 2;
                    true
                } else { false }
            },
            _ => false,
        };
        if handled_seq { continue; }

        // Peephole F: NotBranch (Not; JumpUnless -> jump if truthy!)
        let handled_nb = match ins {
            NotBranch nb => {
                if i + 1 < count && !is_target[i + 1] {
                    let target_rel = nb.to - start;
                    if x0_slot != d - 1 { load_op(out, 0, d - 1); }
                    emit_truthy(out, 0);
                    if target_rel <= i {
                        let fall = emit_b_placeholder(out);
                        emit_backedge_check(out, target_rel, d - 1, 2, throw_fixups);
                        fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: bfix::Uncond, cond_or_reg: 0 });
                        patch_cbz_x(out, fall, 0, out.len);
                    } else {
                        fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: bfix::Cbnz, cond_or_reg: 0 });
                    }
                    x0_slot = -1;
                    i += 2;
                    true
                } else { false }
            },
            _ => false,
        };
        if handled_nb { continue; }

        // Peephole G: CallIterNext zero-yield inline ARM64 fast path on ArrayIterator!
        let handled_iter = match ins {
            CallIterNext ci => {
                let done_rel = ci.done_to - start;
                if i + 8 <= count && done_rel >= 0 && done_rel < count {
                    let base = d - 2;
                    load_op(out, 0, base);     // cursor
                    load_op(out, 1, base + 1); // next
                    ldr_x(out, 16, 19, ctx_off::StubArrayIterStep);
                    blr_x(out, 16);
                    // x0: 0=miss, 1=item (item in x1!), 2=done
                    cmp_imm(out, 0, 1);
                    let not_item = emit_b_placeholder(out);
                    mov_x(out, 0, 1);
                    store_op(out, 0, base);
                    fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: i + 8, kind: bfix::Uncond, cond_or_reg: 0 });
                    patch_b_cond(out, not_item, cond::NE, out.len);
                    cmp_imm(out, 0, 2);
                    let not_done = emit_b_placeholder(out);
                    fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: done_rel, kind: bfix::Uncond, cond_or_reg: 0 });
                    patch_b_cond(out, not_done, cond::NE, out.len);
                    // Miss: fall through to CallMethod 0!
                    load_op(out, 1, base);     // receiver = cursor
                    load_op(out, 0, base + 1); // callee = next
                    movz_x(out, 2, 0);         // argc = 0
                    movz_x(out, 7, 0);
                    emit_safepoint(out, i + 1, base);
                    ldr_x(out, 16, 19, ctx_off::StubCallMethod);
                    blr_x(out, 16);
                    emit_status_check(out, throw_fixups);
                    store_op(out, 0, base);
                    x0_slot = base;
                    i += 1;
                    true
                } else { false }
            },
            _ => false,
        };
        if handled_iter { continue; }

        // Peephole H: Superinstructions (eliminate operand-stack roundtrips!)
        let handled_super = match ins {
            LoadGetNamed l => {
                if deferred_slot != l.slot && i + 1 < count && !is_target[i + 1] {
                    let ic_id = alloc_ic_pair(b);
                    load_loc(out, 0, l.slot);
                    emit_safepoint(out, i + 2, d);
                    imm32(out, 2, site_pc + 1);
                    emit_const(out, code, b, 3, l.k);
                    if ic_id >= 0 {
                        imm32(out, 1, ic_id);
                        ldr_x(out, 16, 19, ctx_off::StubGetNamed);
                        blr_x(out, 16);
                        emit_status_check(out, throw_fixups);
                    } else {
                        imm32(out, 1, -1);
                        stp_x(out, 0, 1, 19, ctx_off::Arg0);
                        stp_x(out, 2, 3, 19, ctx_off::Arg2);
                        emit_helper_yield(out, yield_op::GetNamedMiss, throw_fixups);
                    }
                    store_op(out, 0, d);
                    x0_slot = d;
                    i += 2;
                    true
                } else { false }
            },
            LoadGetNamedStore l => {
                if deferred_slot != l.slot && i + 2 < count && !is_target[i + 1] && !is_target[i + 2] {
                    let ic_id = alloc_ic_pair(b);
                    load_loc(out, 0, l.slot);
                    emit_safepoint(out, i + 2, d);
                    imm32(out, 2, site_pc + 1);
                    emit_const(out, code, b, 3, l.k);
                    if ic_id >= 0 {
                        imm32(out, 1, ic_id);
                        ldr_x(out, 16, 19, ctx_off::StubGetNamed);
                        blr_x(out, 16);
                        emit_status_check(out, throw_fixups);
                    } else {
                        imm32(out, 1, -1);
                        stp_x(out, 0, 1, 19, ctx_off::Arg0);
                        stp_x(out, 2, 3, 19, ctx_off::Arg2);
                        emit_helper_yield(out, yield_op::GetNamedMiss, throw_fixups);
                    }
                    store_loc(out, 0, l.dst);
                    x0_slot = -1;
                    i += 3;
                    true
                } else { false }
            },
            LoadJumpUnless l => {
                if deferred_slot != l.slot && i + 1 < count && !is_target[i + 1] {
                    let target_rel = i + 1 + l.rel;
                    load_loc(out, 0, l.slot);
                    emit_truthy(out, 0);
                    if target_rel <= i {
                        let fall = emit_b_placeholder(out);
                        emit_backedge_check(out, target_rel, d, 2, throw_fixups);
                        fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: bfix::Uncond, cond_or_reg: 0 });
                        patch_cbnz_x(out, fall, 0, out.len);
                    } else {
                        fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: bfix::Cbz, cond_or_reg: 0 });
                    }
                    x0_slot = -1;
                    i += 2;
                    true
                } else { false }
            },
            LoadLoad l => {
                if deferred_slot != l.a && deferred_slot != l.b && i + 1 < count && !is_target[i + 1] {
                    load_loc(out, 1, l.a);
                    load_loc(out, 0, l.b);
                    store_op(out, 1, d);
                    store_op(out, 0, d + 1);
                    x0_slot = d + 1;
                    i += 2;
                    true
                } else { false }
            },
            LoadConst l => {
                if deferred_slot != l.slot && i + 1 < count && !is_target[i + 1] {
                    load_loc(out, 1, l.slot);
                    emit_const(out, code, b, 0, l.k);
                    store_op(out, 1, d);
                    store_op(out, 0, d + 1);
                    x0_slot = d + 1;
                    i += 2;
                    true
                } else { false }
            },
            DupStorePop st => {
                if i + 2 < count && !is_target[i + 1] && !is_target[i + 2] {
                    if x0_slot != d - 1 { load_op(out, 0, d - 1); }
                    store_loc(out, 0, st.slot);
                    x0_slot = -1;
                    i += 3;
                    true
                } else { false }
            },
            DupGetNamed gn => {
                if i + 1 < count && !is_target[i + 1] {
                    let ic_id = alloc_ic_pair(b);
                    if x0_slot != d - 1 { load_op(out, 0, d - 1); }
                    emit_safepoint(out, i + 2, d);
                    imm32(out, 2, site_pc + 1);
                    emit_const(out, code, b, 3, gn.k);
                    if ic_id >= 0 {
                        imm32(out, 1, ic_id);
                        ldr_x(out, 16, 19, ctx_off::StubGetNamed);
                        blr_x(out, 16);
                        emit_status_check(out, throw_fixups);
                    } else {
                        imm32(out, 1, -1);
                        stp_x(out, 0, 1, 19, ctx_off::Arg0);
                        stp_x(out, 2, 3, 19, ctx_off::Arg2);
                        emit_helper_yield(out, yield_op::GetNamedMiss, throw_fixups);
                    }
                    store_op(out, 0, d);
                    x0_slot = d;
                    i += 2;
                    true
                } else { false }
            },
            DupGetNamedLoad gn => {
                if i + 2 < count && !is_target[i + 1] && !is_target[i + 2] && deferred_slot != gn.slot {
                    let ic_id = alloc_ic_pair(b);
                    if x0_slot != d - 1 { load_op(out, 0, d - 1); }
                    emit_safepoint(out, i + 2, d);
                    imm32(out, 2, site_pc + 1);
                    emit_const(out, code, b, 3, gn.k);
                    if ic_id >= 0 {
                        imm32(out, 1, ic_id);
                        ldr_x(out, 16, 19, ctx_off::StubGetNamed);
                        blr_x(out, 16);
                        emit_status_check(out, throw_fixups);
                    } else {
                        imm32(out, 1, -1);
                        stp_x(out, 0, 1, 19, ctx_off::Arg0);
                        stp_x(out, 2, 3, 19, ctx_off::Arg2);
                        emit_helper_yield(out, yield_op::GetNamedMiss, throw_fixups);
                    }
                    store_op(out, 0, d);
                    load_loc(out, 0, gn.slot);
                    store_op(out, 0, d + 1);
                    x0_slot = d + 1;
                    i += 3;
                    true
                } else { false }
            },
            DupAnd da => {
                if i + 1 < count && !is_target[i + 1] {
                    let has_pop = i + 2 < count && !is_target[i + 2] && (match code.ins[abs_pc + 2] { Pop => true, _ => false });
                    let target_rel = da.to - start;
                    if x0_slot != d - 1 { load_op(out, 0, d - 1); }
                    emit_truthy(out, 0);
                    if target_rel <= i {
                        let fall = emit_b_placeholder(out);
                        emit_backedge_check(out, target_rel, d, 2, throw_fixups);
                        fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: bfix::Uncond, cond_or_reg: 0 });
                        patch_cbnz_x(out, fall, 0, out.len);
                    } else {
                        fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: bfix::Cbz, cond_or_reg: 0 });
                    }
                    x0_slot = -1;
                    i += if has_pop { 3 } else { 2 };
                    true
                } else { false }
            },
            DupOr dor => {
                if i + 2 < count && !is_target[i + 1] && !is_target[i + 2] {
                    let has_pop = i + 3 < count && !is_target[i + 3] && (match code.ins[abs_pc + 3] { Pop => true, _ => false });
                    let target_rel = dor.to - start;
                    if x0_slot != d - 1 { load_op(out, 0, d - 1); }
                    emit_truthy(out, 0);
                    if target_rel <= i {
                        let fall = emit_b_placeholder(out);
                        emit_backedge_check(out, target_rel, d, 3, throw_fixups);
                        fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: bfix::Uncond, cond_or_reg: 0 });
                        patch_cbz_x(out, fall, 0, out.len);
                    } else {
                        fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: bfix::Cbnz, cond_or_reg: 0 });
                    }
                    x0_slot = -1;
                    i += if has_pop { 4 } else { 3 };
                    true
                } else { false }
            },
            DupPresent dp => {
                if i + 3 < count && !is_target[i + 1] && !is_target[i + 2] && !is_target[i + 3] {
                    let has_pop = i + 4 < count && !is_target[i + 4] && (match code.ins[abs_pc + 4] { Pop => true, _ => false });
                    let target_rel = dp.to - start;
                    if x0_slot != d - 1 { load_op(out, 0, d - 1); }
                    lsr_x_imm(out, 9, 0, 32);
                    imm32(out, 10, high_word::Undefined);
                    cmp_w(out, 9, 10); cset_x(out, 11, cond::EQ);
                    imm32(out, 10, high_word::Null);
                    cmp_w(out, 9, 10); cset_x(out, 12, cond::EQ);
                    orr_x(out, 11, 11, 12);
                    if target_rel <= i {
                        let fall = emit_b_placeholder(out);
                        emit_backedge_check(out, target_rel, d, 4, throw_fixups);
                        fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: bfix::Uncond, cond_or_reg: 0 });
                        patch_cbnz_x(out, fall, 11, out.len);
                    } else {
                        fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: bfix::Cbz, cond_or_reg: 11 });
                    }
                    x0_slot = -1;
                    i += if has_pop { 5 } else { 4 };
                    true
                } else { false }
            },
            DupNullish dn => {
                if i + 4 < count && !is_target[i + 1] && !is_target[i + 2] && !is_target[i + 3] && !is_target[i + 4] {
                    let has_pop = i + 5 < count && !is_target[i + 5] && (match code.ins[abs_pc + 5] { Pop => true, _ => false });
                    let target_rel = dn.to - start;
                    if x0_slot != d - 1 { load_op(out, 0, d - 1); }
                    lsr_x_imm(out, 9, 0, 32);
                    imm32(out, 10, high_word::Undefined);
                    cmp_w(out, 9, 10); cset_x(out, 11, cond::EQ);
                    imm32(out, 10, high_word::Null);
                    cmp_w(out, 9, 10); cset_x(out, 12, cond::EQ);
                    orr_x(out, 11, 11, 12);
                    if target_rel <= i {
                        let fall = emit_b_placeholder(out);
                        emit_backedge_check(out, target_rel, d, 5, throw_fixups);
                        fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: bfix::Uncond, cond_or_reg: 0 });
                        patch_cbz_x(out, fall, 11, out.len);
                    } else {
                        fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: bfix::Cbnz, cond_or_reg: 11 });
                    }
                    x0_slot = -1;
                    i += if has_pop { 6 } else { 5 };
                    true
                } else { false }
            },
            CapturePair cp => {
                if i + 1 < count && !is_target[i + 1] {
                    imm32(out, 9, cp.a); add_x(out, 9, 26, 9); ldr_x_idx(out, 1, 21, 9);
                    imm32(out, 9, cp.b); add_x(out, 9, 26, 9); ldr_x_idx(out, 0, 21, 9);
                    store_op(out, 1, d);
                    store_op(out, 0, d + 1);
                    x0_slot = d + 1;
                    i += 2;
                    true
                } else { false }
            },
            Load l => {
                if deferred_slot != l.slot && i + 1 < count && !is_target[i + 1] {
                    match code.ins[abs_pc + 1] {
                        Store st => {
                            load_loc(out, 0, l.slot);
                            store_loc(out, 0, st.slot);
                            x0_slot = -1;
                            i += 2;
                            true
                        },
                        Return => if !has_handlers {
                            load_loc(out, 0, l.slot);
                            ret_fixups.push(emit_b_placeholder(out));
                            x0_slot = -1;
                            i += 2;
                            true
                        } else { false },
                        _ => false,
                    }
                } else { false }
            },
            Const c => {
                if !has_handlers && i + 1 < count && !is_target[i + 1] && (match code.ins[abs_pc + 1] { Return => true, _ => false }) {
                    emit_const(out, code, b, 0, c.k);
                    ret_fixups.push(emit_b_placeholder(out));
                    x0_slot = -1;
                    i += 2;
                    true
                } else { false }
            },
            Undefined => {
                if !has_handlers && i + 1 < count && !is_target[i + 1] && (match code.ins[abs_pc + 1] { Return => true, _ => false }) {
                    imm64(out, 0, source::js_undefined().word);
                    ret_fixups.push(emit_b_placeholder(out));
                    x0_slot = -1;
                    i += 2;
                    true
                } else { false }
            },
            _ => false,
        };
        if handled_super { continue; }

        // ---- Standard single-instruction emission (base semantics of every Ins) ----
        var next_x0: i64 = -1;
        match ins {
            Const c => { emit_const(out, code, b, 0, c.k); store_op(out, 0, d); next_x0 = d; },
            ConstTest c => { emit_const(out, code, b, 0, c.k); store_op(out, 0, d); next_x0 = d; },
            Undefined => { imm64(out, 0, source::js_undefined().word); store_op(out, 0, d); next_x0 = d; },
            Load l => {
                if deferred_slot == l.slot { emit_materialize_args_if_hole(out, b, l.slot, i, d, throw_fixups); }
                load_loc(out, 0, l.slot); store_op(out, 0, d); next_x0 = d;
            },
            LoadGetNamed l => {
                if deferred_slot == l.slot { emit_materialize_args_if_hole(out, b, l.slot, i, d, throw_fixups); }
                load_loc(out, 0, l.slot); store_op(out, 0, d); next_x0 = d;
            },
            LoadGetNamedStore l => {
                if deferred_slot == l.slot { emit_materialize_args_if_hole(out, b, l.slot, i, d, throw_fixups); }
                load_loc(out, 0, l.slot); store_op(out, 0, d); next_x0 = d;
            },
            LoadJumpUnless l => {
                if deferred_slot == l.slot { emit_materialize_args_if_hole(out, b, l.slot, i, d, throw_fixups); }
                load_loc(out, 0, l.slot); store_op(out, 0, d); next_x0 = d;
            },
            LoadLoad l => {
                if deferred_slot == l.a { emit_materialize_args_if_hole(out, b, l.a, i, d, throw_fixups); }
                load_loc(out, 0, l.a); store_op(out, 0, d); next_x0 = d;
            },
            LoadConst l => {
                if deferred_slot == l.slot { emit_materialize_args_if_hole(out, b, l.slot, i, d, throw_fixups); }
                load_loc(out, 0, l.slot); store_op(out, 0, d); next_x0 = d;
            },
            Store st => { if x0_slot != d - 1 { load_op(out, 0, d - 1); } store_loc(out, 0, st.slot); },
            Pop => {},
            Dup, DupGetNamed, DupGetNamedLoad, DupStorePop, DupAnd, DupOr, DupPresent, DupNullish => {
                if x0_slot != d - 1 { load_op(out, 0, d - 1); } store_op(out, 0, d); next_x0 = d;
            },
            Dup2 => {
                load_op(out, 0, d - 2); load_op(out, 1, d - 1);
                store_op(out, 0, d); store_op(out, 1, d + 1);
            },
            Dup3 => {
                load_op(out, 0, d - 3); load_op(out, 1, d - 2); load_op(out, 2, d - 1);
                store_op(out, 0, d); store_op(out, 1, d + 1); store_op(out, 2, d + 2);
            },
            StrictEq, StrictEqJumpUnless, StrictEqNot, StrictEqNotBranch => {
                load_op(out, 0, d - 2);
                load_op(out, 1, d - 1);
                emit_safepoint(out, i + 1, d - 2);
                ldr_x(out, 16, 19, ctx_off::StubStrictEq);
                blr_x(out, 16);
                emit_status_check(out, throw_fixups);
                emit_boolean(out, 0, 0);
                store_op(out, 0, d - 2); next_x0 = d - 2;
            },
            Not, NotBranch => {
                if x0_slot != d - 1 { load_op(out, 0, d - 1); }
                emit_truthy(out, 0);
                cmp_imm(out, 0, 0);
                cset_x(out, 15, cond::EQ);
                emit_boolean(out, 0, 15);
                store_op(out, 0, d - 1); next_x0 = d - 1;
            },
            Binary bin => {
                load_op(out, 0, d - 2);
                load_op(out, 1, d - 1);
                emit_binary_op(out, bin.op, i + 1, d - 2, throw_fixups);
                store_op(out, 0, d - 2); next_x0 = d - 2;
            },
            Unary un => {
                if x0_slot != d - 1 { load_op(out, 0, d - 1); }
                cmp_x(out, 0, 27);
                let u_slow = emit_b_placeholder(out);
                if un.op == opcode::Neg {
                    // Flip sign bit via fneg d0, d0
                    fmov_d_x(out, 0, 0);
                    fneg_d(out, 0, 0);
                    fmov_x_d(out, 0, 0);
                    emit_canon_nan(out, 0, 14);
                } else if un.op == opcode::Inc || un.op == opcode::Dec {
                    fmov_d_x(out, 0, 0);
                    imm64(out, 14, 0x3ff0000000000000); // 1.0
                    fmov_d_x(out, 1, 14);
                    if un.op == opcode::Inc { fadd_d(out, 0, 0, 1); } else { fsub_d(out, 0, 0, 1); }
                    fmov_x_d(out, 0, 0);
                    emit_canon_nan(out, 0, 14);
                } else if un.op == opcode::BitNot {
                    w32(out, 0xd374f809); // ubfx x9, x0, #52, #11
                    cmp_imm(out, 9, 1086);
                    let u_slow2 = emit_b_placeholder(out);
                    fmov_d_x(out, 0, 0);
                    fcvtzs_x_d(out, 9, 0);
                    w32(out, 0x2a2903e9); // mvn w9, w9
                    scvtf_d_w(out, 0, 9);
                    fmov_x_d(out, 0, 0);
                    let u_done2 = emit_b_placeholder(out);
                    let u_sl = out.len;
                    patch_b_cond(out, u_slow, cond::HS, u_sl);
                    patch_b_cond(out, u_slow2, cond::HS, u_sl);
                    emit_safepoint(out, i + 1, d - 1);
                    movz_w(out, 1, un.op);
                    stp_x(out, 0, 1, 19, ctx_off::Arg0);
                    emit_helper_yield(out, yield_op::Unary, throw_fixups);
                    patch_b(out, u_done2, out.len);
                    store_op(out, 0, d - 1);
                    x0_slot = d - 1;
                    i += 1;
                    continue;
                }
                // ToNumber / ToNumeric on a number is identity!
                let u_done = emit_b_placeholder(out);
                patch_b_cond(out, u_slow, cond::HS, out.len);
                emit_safepoint(out, i + 1, d - 1);
                movz_w(out, 1, un.op);
                stp_x(out, 0, 1, 19, ctx_off::Arg0);
                emit_helper_yield(out, yield_op::Unary, throw_fixups);
                patch_b(out, u_done, out.len);
                store_op(out, 0, d - 1); next_x0 = d - 1;
            },
            Numeric2 => {
                load_op(out, 0, d - 2);
                load_op(out, 1, d - 1);
                cmp_x(out, 0, 27); let n2_s1 = emit_b_placeholder(out);
                cmp_x(out, 1, 27); let n2_s2 = emit_b_placeholder(out);
                let n2_done = emit_b_placeholder(out);
                let n2_sl = out.len;
                patch_b_cond(out, n2_s1, cond::HS, n2_sl);
                patch_b_cond(out, n2_s2, cond::HS, n2_sl);
                emit_safepoint(out, i + 1, d - 2);
                stp_x(out, 0, 1, 19, ctx_off::Arg0);
                emit_helper_yield(out, yield_op::Numeric2, throw_fixups);
                store_op(out, 0, d - 2);
                ldr_x(out, 1, 19, ctx_off::RetVal2);
                store_op(out, 1, d - 1);
                patch_b(out, n2_done, out.len);
            },
            Jump j => {
                let target_rel = j.to - start;
                if target_rel <= i { emit_backedge_check(out, target_rel, d, max(1, i - target_rel + 1), throw_fixups); }
                fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: bfix::Uncond, cond_or_reg: 0 });
            },
            JumpUnless j => {
                let target_rel = j.to - start;
                if x0_slot != d - 1 { load_op(out, 0, d - 1); }
                emit_truthy(out, 0);
                if target_rel <= i {
                    let fall = emit_b_placeholder(out);
                    emit_backedge_check(out, target_rel, d - 1, max(1, i - target_rel + 1), throw_fixups);
                    fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: bfix::Uncond, cond_or_reg: 0 });
                    patch_cbnz_x(out, fall, 0, out.len);
                } else {
                    fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: bfix::Cbz, cond_or_reg: 0 });
                }
            },
            Return => {
                if x0_slot != d - 1 { load_op(out, 0, d - 1); }
                if has_handlers {
                    // Check if any Finally handler is active; if so, run it before returning!
                    // For simplicity: walk handler stack in shared L_return_check!
                    ldr_x(out, 9, 29, fp_off::HandlerCount);
                    let direct_ret = emit_b_placeholder(out); // cbz x9
                    // Check for Finally handler: pop non-Finally; if Finally found, push Return completion and jump!
                    let fin_loop = out.len;
                    let no_more = emit_b_placeholder(out); // cbz x9
                    sub_imm(out, 9, 9, 1);
                    str_x(out, 9, 29, fp_off::HandlerCount);
                    ldr_x(out, 10, 29, fp_off::HandlersPtr);
                    add_x(out, 11, 10, 9, 5); // &handlers[x9]
                    ldr_x(out, 12, 11, 0);    // kind
                    cmp_imm(out, 12, hkind::Finally);
                    w32(out, b_cond(fin_loop - out.len, cond::NE));
                    // Found Finally! Target rel_pc is in [x11, #8], push Return completion at [x11] and keep count = x9 + 1
                    ldr_x(out, 13, 11, 8); // target_rel_pc
                    movz_x(out, 14, hkind::Return);
                    str_x(out, 14, 11, 0);
                    str_x(out, 0, 11, 24); // save return value
                    add_imm(out, 9, 9, 1);
                    str_x(out, 9, 29, fp_off::HandlerCount);
                    // Jump via shared dynamic pc dispatch stub (stored in x13)!
                    // Wait: we only jump to Finally targets — emit linear match over Finally targets below!
                    // Even simpler: store target_rel in x13 and branch to L_dispatch_pc!
                    // We handle this cleanly by patching `fin_dispatch_fixups` below!
                    // Let's check: use a dedicated `return_fin_fixups`? No, we can emit a tiny inline jump table at end of fn!
                    // Actually, how many Finally targets exist in a function? Usually 1 or 2!
                    // Wait: store `x13` and jump to `L_pc_switch` (emitted only when `has_handlers`)!
                    fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: -2, kind: bfix::Uncond, cond_or_reg: 0 });
                    patch_cbz_x(out, no_more, 9, out.len);
                    patch_cbz_x(out, direct_ret, 9, out.len);
                }
                ret_fixups.push(emit_b_placeholder(out));
            },
            NewObject no => {
                emit_safepoint(out, i + 1, d);
                movz_w(out, 0, node_kind::Object);
                movz_w(out, 1, if no.bare { parent_bits::Null as i64 } else { 0 });
                movz_w(out, 2, 0);
                ldr_x(out, 16, 19, ctx_off::StubAllocNode);
                blr_x(out, 16);
                emit_status_check(out, throw_fixups);
                store_op(out, 0, d);
            },
            NewArray => {
                emit_safepoint(out, i + 1, d);
                movz_w(out, 0, node_kind::Array);
                movz_w(out, 1, 0);
                movz_w(out, 2, 0);
                ldr_x(out, 16, 19, ctx_off::StubAllocNode);
                blr_x(out, 16);
                emit_status_check(out, throw_fixups);
                store_op(out, 0, d);
            },
            NewCell nc => {
                emit_safepoint(out, i + 1, d);
                movz_w(out, 0, node_kind::Binding);
                movz_w(out, 1, if nc.immutable { node_flag::Immutable as i64 } else { 0 });
                movz_w(out, 2, if nc.sealable { binding_mode::Sealable as i64 } else { binding_mode::Ordinary as i64 });
                ldr_x(out, 16, 19, ctx_off::StubAllocNode);
                blr_x(out, 16);
                emit_status_check(out, throw_fixups);
                store_op(out, 0, d);
            },
            Closure cl => {
                let cfid:  i64 = code.children[f.children + cl.child];
                let ncaps: i64 = code.functions[cfid].captures;
                let base = d - ncaps;
                emit_safepoint(out, i + 1, base);
                imm32(out, 0, cfid);
                imm32(out, 1, ncaps);
                add_imm(out, 2, 25, base * 8); // caps_ptr right on operand stack!
                if cl.home { load_op(out, 3, base - 1); } else { imm64(out, 3, source::js_undefined().word); }
                ldr_x(out, 16, 19, ctx_off::StubAllocClos);
                blr_x(out, 16);
                emit_status_check(out, throw_fixups);
                store_op(out, 0, base);
            },
            Capture cp => {
                imm32(out, 9, cp.slot);
                add_x(out, 9, 26, 9);
                ldr_x_idx(out, 0, 21, 9);
                store_op(out, 0, d);
            },
            CaptureRead cp => {
                imm32(out, 9, cp.slot);
                add_x(out, 9, 26, 9);
                ldr_x_idx(out, 0, 21, 9);
                store_op(out, 0, d);
            },
            CaptureReadLoad cp => {
                imm32(out, 9, cp.slot);
                add_x(out, 9, 26, 9);
                ldr_x_idx(out, 0, 21, 9);
                store_op(out, 0, d);
            },
            CaptureReadConst cp => {
                imm32(out, 9, cp.slot);
                add_x(out, 9, 26, 9);
                ldr_x_idx(out, 0, 21, 9);
                store_op(out, 0, d);
            },
            CapturePair cp => {
                imm32(out, 9, cp.a);
                add_x(out, 9, 26, 9);
                ldr_x_idx(out, 0, 21, 9);
                store_op(out, 0, d);
            },
            ReadCell => {
                load_op(out, 0, d - 1);
                emit_read_cell(out, i + 1, d - 1, throw_fixups);
                store_op(out, 0, d - 1);
            },
            InitCell => {
                load_op(out, 0, d - 2);
                load_op(out, 1, d - 1);
                emit_init_cell(out, i + 1, d - 2, throw_fixups);
            },
            WriteCell => {
                load_op(out, 0, d - 2);
                load_op(out, 1, d - 1);
                emit_write_cell(out, i + 1, d - 2, throw_fixups);
            },
            GetNamed gn => {
                let ic_id = alloc_ic_pair(b);
                if x0_slot != d - 1 { load_op(out, 0, d - 1); }
                emit_safepoint(out, i + 1, d - 1);
                imm32(out, 2, site_pc);
                emit_const(out, code, b, 3, gn.k);
                if ic_id >= 0 {
                    imm32(out, 1, ic_id);
                    ldr_x(out, 16, 19, ctx_off::StubGetNamed);
                    blr_x(out, 16);
                    emit_status_check(out, throw_fixups);
                } else {
                    imm32(out, 1, -1);
                    stp_x(out, 0, 1, 19, ctx_off::Arg0);
                    stp_x(out, 2, 3, 19, ctx_off::Arg2);
                    emit_helper_yield(out, yield_op::GetNamedMiss, throw_fixups);
                }
                store_op(out, 0, d - 1); next_x0 = d - 1;
            },
            SetNamed sn => {
                let ic_id = alloc_ic(b);
                load_op(out, 0, d - 2);
                load_op(out, 1, d - 1);
                emit_safepoint(out, i + 1, d - 2);
                imm32(out, 3, site_pc);
                emit_const(out, code, b, 4, sn.k);
                movz_w(out, 5, if sn.strict { 1 } else { 0 });
                if ic_id >= 0 {
                    imm32(out, 2, ic_id);
                    ldr_x(out, 16, 19, ctx_off::StubSetNamed);
                    blr_x(out, 16);
                    emit_status_check(out, throw_fixups);
                } else {
                    imm32(out, 2, -1);
                    stp_x(out, 0, 1, 19, ctx_off::Arg0);
                    stp_x(out, 2, 3, 19, ctx_off::Arg2);
                    stp_x(out, 4, 5, 19, ctx_off::Arg4);
                    emit_helper_yield(out, yield_op::SetNamedMiss, throw_fixups);
                }
                store_op(out, 0, d - 2);
            },
            DefineNamed dn => {
                load_op(out, 0, d - 2);
                load_op(out, 1, d - 1);
                emit_safepoint(out, i + 1, d - 2);
                imm32(out, 2, site_pc);
                emit_const(out, code, b, 3, dn.k);
                movz_w(out, 4, dn.half);
                stp_x(out, 0, 1, 19, ctx_off::Arg0);
                stp_x(out, 2, 3, 19, ctx_off::Arg2);
                str_x(out, 4, 19, ctx_off::Arg4);
                emit_helper_yield(out, yield_op::DefineNamed, throw_fixups);
                store_op(out, 0, d - 2);
            },
            GetIndexed => {
                load_op(out, 0, d - 2);
                load_op(out, 1, d - 1);
                emit_safepoint(out, i + 1, d - 2);
                imm32(out, 2, site_pc);
                ldr_x(out, 16, 19, ctx_off::StubGetElem);
                blr_x(out, 16);
                emit_status_check(out, throw_fixups);
                store_op(out, 0, d - 2);
            },
            SetIndexed si => {
                load_op(out, 0, d - 3);
                load_op(out, 1, d - 2);
                load_op(out, 2, d - 1);
                emit_safepoint(out, i + 1, d - 3);
                movz_w(out, 3, if si.strict { 1 } else { 0 });
                ldr_x(out, 16, 19, ctx_off::StubSetElem);
                blr_x(out, 16);
                emit_status_check(out, throw_fixups);
                store_op(out, 0, d - 3);
            },
            DefineIndexed di => {
                load_op(out, 0, d - 3);
                load_op(out, 1, d - 2);
                load_op(out, 2, d - 1);
                emit_safepoint(out, i + 1, d - 3);
                movz_w(out, 3, di.half);
                stp_x(out, 0, 1, 19, ctx_off::Arg0);
                stp_x(out, 2, 3, 19, ctx_off::Arg2);
                emit_helper_yield(out, yield_op::DefineElem, throw_fixups);
                store_op(out, 0, d - 3);
            },
            GetGlobal gg => {
                let ic_id = alloc_ic(b);
                emit_safepoint(out, i + 1, d);
                imm32(out, 1, site_pc);
                emit_const(out, code, b, 2, gg.k);
                movz_w(out, 3, if gg.throws { 1 } else { 0 });
                if ic_id >= 0 {
                    imm32(out, 0, ic_id);
                    ldr_x(out, 16, 19, ctx_off::StubGetGlobal);
                    blr_x(out, 16);
                    emit_status_check(out, throw_fixups);
                } else {
                    imm32(out, 0, -1);
                    stp_x(out, 0, 1, 19, ctx_off::Arg0);
                    stp_x(out, 2, 3, 19, ctx_off::Arg2);
                    emit_helper_yield(out, yield_op::GetGlobalMiss, throw_fixups);
                }
                store_op(out, 0, d); next_x0 = d;
            },
            GlobalOp go => {
                let has_val = go.op == opcode::PutGlobal || go.op == opcode::PutGlobalStrict ||
                    go.op == opcode::InitGlobalLexical || go.op == opcode::DeclareGlobalFunction ||
                    go.op == opcode::DeclareGlobalConstValue;
                let base = if has_val { d - 1 } else { d };
                emit_safepoint(out, i + 1, base);
                movz_w(out, 0, go.op);
                emit_const(out, code, b, 1, go.k);
                if has_val { load_op(out, 2, d - 1); } else { imm64(out, 2, source::js_undefined().word); }
                movz_w(out, 3, (if has_val { 1 } else { 0 }) | (if b.strict { 2 } else { 0 }));
                stp_x(out, 0, 1, 19, ctx_off::Arg0);
                stp_x(out, 2, 3, 19, ctx_off::Arg2);
                emit_helper_yield(out, yield_op::GlobalOp, throw_fixups);
                if go.op == opcode::PutGlobal || go.op == opcode::PutGlobalStrict || go.op == opcode::DeleteGlobal {
                    store_op(out, 0, base);
                }
            },
            Global => {
                emit_safepoint(out, i + 1, d);
                emit_helper_yield(out, yield_op::GlobalObj, throw_fixups);
                store_op(out, 0, d);
            },
            Call cl => {
                let argc: i64 = cl.argc;
                let base = d - argc - 1;
                load_op(out, 0, base);
                imm64(out, 1, source::js_undefined().word);
                imm32(out, 2, argc);
                if argc > 0 { load_op(out, 3, base + 1); }
                if argc > 1 { load_op(out, 4, base + 2); }
                if argc > 2 { load_op(out, 5, base + 3); }
                if argc > 3 { load_op(out, 6, base + 4); }
                if argc > 4 { add_imm(out, 7, 25, (base + 5) * 8); } else { movz_x(out, 7, 0); }
                emit_safepoint(out, i + 1, base);
                ldr_x(out, 16, 19, ctx_off::StubCall);
                blr_x(out, 16);
                emit_status_check(out, throw_fixups);
                store_op(out, 0, base); next_x0 = base;
            },
            CallMethod cm => {
                let argc: i64 = cm.argc;
                let base = d - argc - 2;
                load_op(out, 1, base);     // receiver
                load_op(out, 0, base + 1); // callee
                imm32(out, 2, argc);
                if argc > 0 { load_op(out, 3, base + 2); }
                if argc > 1 { load_op(out, 4, base + 3); }
                if argc > 2 { load_op(out, 5, base + 4); }
                if argc > 3 { load_op(out, 6, base + 5); }
                if argc > 4 { add_imm(out, 7, 25, (base + 6) * 8); } else { movz_x(out, 7, 0); }
                emit_safepoint(out, i + 1, base);
                ldr_x(out, 16, 19, ctx_off::StubCallMethod);
                blr_x(out, 16);
                emit_status_check(out, throw_fixups);
                store_op(out, 0, base); next_x0 = base;
            },
            CallIterNext => {
                let base = d - 2;
                load_op(out, 1, base);
                load_op(out, 0, base + 1);
                movz_x(out, 2, 0);
                movz_x(out, 7, 0);
                emit_safepoint(out, i + 1, base);
                ldr_x(out, 16, 19, ctx_off::StubCallMethod);
                blr_x(out, 16);
                emit_status_check(out, throw_fixups);
                store_op(out, 0, base);
            },
            Construct cs => {
                let argc: i64 = cs.argc;
                let base = d - argc - 1;
                load_op(out, 0, base);
                imm64(out, 1, source::js_undefined().word);
                imm32(out, 2, argc);
                if argc > 0 { load_op(out, 3, base + 1); }
                if argc > 1 { load_op(out, 4, base + 2); }
                if argc > 2 { load_op(out, 5, base + 3); }
                if argc > 3 { load_op(out, 6, base + 4); }
                if argc > 4 { add_imm(out, 7, 25, (base + 5) * 8); } else { movz_x(out, 7, 0); }
                emit_safepoint(out, i + 1, base);
                stp_x(out, 0, 1, 19, ctx_off::Arg0);
                stp_x(out, 2, 3, 19, ctx_off::Arg2);
                stp_x(out, 4, 5, 19, ctx_off::Arg4);
                stp_x(out, 6, 7, 19, ctx_off::Arg6);
                emit_helper_yield(out, yield_op::Construct, throw_fixups);
                store_op(out, 0, base);
            },
            CallSpread cs => {
                let base = if cs.method { d - 3 } else { d - 2 };
                if cs.method {
                    load_op(out, 1, base);
                    load_op(out, 0, base + 1);
                    load_op(out, 2, base + 2);
                } else {
                    load_op(out, 0, base);
                    imm64(out, 1, source::js_undefined().word);
                    load_op(out, 2, base + 1);
                }
                movz_w(out, 3, if cs.method { 1 } else { 0 });
                emit_safepoint(out, i + 1, base);
                stp_x(out, 0, 1, 19, ctx_off::Arg0);
                stp_x(out, 2, 3, 19, ctx_off::Arg2);
                emit_helper_yield(out, yield_op::CallSpread, throw_fixups);
                store_op(out, 0, base);
            },
            ConstructSpread => {
                let base = d - 2;
                load_op(out, 0, base);
                imm64(out, 1, source::js_undefined().word);
                load_op(out, 2, base + 1);
                movz_w(out, 3, 2); // is_construct=true
                emit_safepoint(out, i + 1, base);
                stp_x(out, 0, 1, 19, ctx_off::Arg0);
                stp_x(out, 2, 3, 19, ctx_off::Arg2);
                emit_helper_yield(out, yield_op::CallSpread, throw_fixups);
                store_op(out, 0, base);
            },
            Append => {
                load_op(out, 0, d - 2); load_op(out, 1, d - 1);
                emit_safepoint(out, i + 1, d - 2);
                ldr_x(out, 16, 19, ctx_off::StubAppend);
                blr_x(out, 16);
                emit_status_check(out, throw_fixups);
                store_op(out, 0, d - 2); next_x0 = d - 2;
            },
            AppendHole => {
                load_op(out, 0, d - 1);
                emit_safepoint(out, i + 1, d - 1);
                str_x(out, 0, 19, ctx_off::Arg0);
                emit_helper_yield(out, yield_op::AppendHole, throw_fixups);
                store_op(out, 0, d - 1);
            },
            SetProto => {
                load_op(out, 0, d - 2); load_op(out, 1, d - 1);
                emit_safepoint(out, i + 1, d - 2);
                stp_x(out, 0, 1, 19, ctx_off::Arg0);
                emit_helper_yield(out, yield_op::SetProto, throw_fixups);
                store_op(out, 0, d - 2);
            },
            Delete dl => {
                load_op(out, 0, d - 2); load_op(out, 1, d - 1);
                movz_w(out, 2, if dl.strict { 1 } else { 0 });
                emit_safepoint(out, i + 1, d - 2);
                stp_x(out, 0, 1, 19, ctx_off::Arg0);
                str_x(out, 2, 19, ctx_off::Arg2);
                emit_helper_yield(out, yield_op::Delete, throw_fixups);
                store_op(out, 0, d - 2);
            },
            In => {
                load_op(out, 0, d - 2); load_op(out, 1, d - 1);
                emit_safepoint(out, i + 1, d - 2);
                stp_x(out, 0, 1, 19, ctx_off::Arg0);
                emit_helper_yield(out, yield_op::In, throw_fixups);
                store_op(out, 0, d - 2);
            },
            Instanceof => {
                load_op(out, 0, d - 2); load_op(out, 1, d - 1);
                emit_safepoint(out, i + 1, d - 2);
                stp_x(out, 0, 1, 19, ctx_off::Arg0);
                emit_helper_yield(out, yield_op::Instanceof, throw_fixups);
                store_op(out, 0, d - 2);
            },
            TypeOf => {
                load_op(out, 0, d - 1);
                emit_safepoint(out, i + 1, d - 1);
                ldr_x(out, 16, 19, ctx_off::StubTypeOf);
                blr_x(out, 16);
                emit_status_check(out, throw_fixups);
                store_op(out, 0, d - 1);
            },
            ToString => {
                load_op(out, 0, d - 1);
                // Fast check if already string
                lsr_x_imm(out, 9, 0, 32);
                imm32(out, 10, high_word::String);
                cmp_w(out, 9, 10);
                let ts_ok = emit_b_placeholder(out);
                emit_safepoint(out, i + 1, d - 1);
                str_x(out, 0, 19, ctx_off::Arg0);
                emit_helper_yield(out, yield_op::ToString, throw_fixups);
                store_op(out, 0, d - 1);
                patch_b_cond(out, ts_ok, cond::EQ, out.len);
            },
            This th => {
                ldr_x(out, 0, 29, fp_off::Receiver);
                if th.sloppy && !b.strict {
                    lsr_x_imm(out, 9, 0, 32);
                    imm32(out, 10, high_word::Object);
                    cmp_w(out, 9, 10);
                    let t_ok = emit_b_placeholder(out);
                    emit_safepoint(out, i + 1, d);
                    str_x(out, 0, 19, ctx_off::Arg0);
                    emit_helper_yield(out, yield_op::ThisSloppy, throw_fixups);
                    patch_b_cond(out, t_ok, cond::EQ, out.len);
                }
                store_op(out, 0, d);
            },
            Callee => { ldr_x(out, 0, 29, fp_off::Callee); store_op(out, 0, d); },
            NewTarget => { imm64(out, 0, source::js_undefined().word); store_op(out, 0, d); },
            Arguments, ArgumentsStore => {
                emit_safepoint(out, i + 1, d);
                imm32(out, 9, fid);
                movz_x(out, 10, 0); // rest=false, skip=0
                stp_x(out, 9, 10, 19, ctx_off::Arg0);
                emit_helper_yield(out, yield_op::MakeArguments, throw_fixups);
                store_op(out, 0, d);
            },
            Rest rs => {
                emit_safepoint(out, i + 1, d);
                imm32(out, 9, fid);
                imm64(out, 10, 1 | ((rs.skip as u64) << 1));
                stp_x(out, 9, 10, 19, ctx_off::Arg0);
                emit_helper_yield(out, yield_op::MakeArguments, throw_fixups);
                store_op(out, 0, d);
            },
            RegExpLiteral rx => {
                emit_safepoint(out, i + 1, d);
                imm32(out, 9, fid);
                imm32(out, 10, i);
                emit_const(out, code, b, 11, rx.k);
                stp_x(out, 9, 10, 19, ctx_off::Arg0);
                str_x(out, 11, 19, ctx_off::Arg2);
                emit_helper_yield(out, yield_op::RegExp, throw_fixups);
                store_op(out, 0, d);
            },
            GetIterator => {
                load_op(out, 0, d - 1);
                emit_safepoint(out, i + 1, d - 1);
                str_x(out, 0, 19, ctx_off::Arg0);
                emit_helper_yield(out, yield_op::GetIterator, throw_fixups);
                store_op(out, 0, d - 1);
            },
            RequireObject => {
                load_op(out, 0, d - 1);
                lsr_x_imm(out, 9, 0, 32);
                imm32(out, 10, high_word::Object);
                cmp_w(out, 9, 10);
                let ro_ok = emit_b_placeholder(out);
                emit_safepoint(out, i + 1, d - 1);
                str_x(out, 0, 19, ctx_off::Arg0);
                emit_helper_yield(out, yield_op::RequireObject, throw_fixups);
                patch_b_cond(out, ro_ok, cond::EQ, out.len);
            },
            RequireCoercible => {
                load_op(out, 0, d - 1);
                lsr_x_imm(out, 9, 0, 32);
                imm32(out, 10, high_word::Undefined);
                cmp_w(out, 9, 10); let rc_bad1 = emit_b_placeholder(out);
                imm32(out, 10, high_word::Null);
                cmp_w(out, 9, 10); let rc_ok = emit_b_placeholder(out);
                patch_b_cond(out, rc_bad1, cond::EQ, out.len);
                emit_safepoint(out, i + 1, d - 1);
                str_x(out, 0, 19, ctx_off::Arg0);
                emit_helper_yield(out, yield_op::RequireCoerc, throw_fixups);
                patch_b_cond(out, rc_ok, cond::NE, out.len);
            },
            CheckSpread => {
                load_op(out, 0, d - 1);
                emit_safepoint(out, i + 1, d - 1);
                str_x(out, 0, 19, ctx_off::Arg0);
                emit_helper_yield(out, yield_op::CheckSpread, throw_fixups);
            },
            ForInStart => {
                load_op(out, 0, d - 1);
                emit_safepoint(out, i + 1, d - 1);
                str_x(out, 0, 19, ctx_off::Arg0);
                emit_helper_yield(out, yield_op::ForInStart, throw_fixups);
                store_op(out, 0, d - 1);
            },
            ForInNext => {
                load_op(out, 0, d - 1);
                emit_safepoint(out, i + 1, d - 1);
                str_x(out, 0, 19, ctx_off::Arg0);
                emit_helper_yield(out, yield_op::ForInNext, throw_fixups);
                store_op(out, 0, d - 1);
                ldr_x(out, 1, 19, ctx_off::RetVal2);
                store_op(out, 1, d);
            },
            OwnKeys => {
                load_op(out, 0, d - 1);
                emit_safepoint(out, i + 1, d - 1);
                str_x(out, 0, 19, ctx_off::Arg0);
                emit_helper_yield(out, yield_op::OwnKeys, throw_fixups);
                store_op(out, 0, d - 1);
            },
            IsEnumerable => {
                load_op(out, 0, d - 2); load_op(out, 1, d - 1);
                emit_safepoint(out, i + 1, d - 2);
                stp_x(out, 0, 1, 19, ctx_off::Arg0);
                emit_helper_yield(out, yield_op::IsEnumerable, throw_fixups);
                store_op(out, 0, d - 2);
            },
            CopyData => {
                load_op(out, 0, d - 2); load_op(out, 1, d - 1);
                emit_safepoint(out, i + 1, d - 2);
                stp_x(out, 0, 1, 19, ctx_off::Arg0);
                emit_helper_yield(out, yield_op::CopyData, throw_fixups);
                store_op(out, 0, d - 2);
            },
            ToPropertyKey => {
                load_op(out, 0, d - 2); load_op(out, 1, d - 1);
                emit_safepoint(out, i + 1, d - 2);
                stp_x(out, 0, 1, 19, ctx_off::Arg0);
                emit_helper_yield(out, yield_op::ToPropertyKey, throw_fixups);
                store_op(out, 0, d - 1);
            },
            IsCell => {
                load_op(out, 0, d - 1);
                emit_safepoint(out, i + 1, d - 1);
                str_x(out, 0, 19, ctx_off::Arg0);
                emit_helper_yield(out, yield_op::IsCell, throw_fixups);
                store_op(out, 0, d - 1);
            },
            IsObject => {
                load_op(out, 0, d - 1);
                lsr_x_imm(out, 9, 0, 32);
                imm32(out, 10, high_word::Object);
                cmp_w(out, 9, 10);
                cset_x(out, 15, cond::EQ);
                emit_boolean(out, 0, 15);
                store_op(out, 0, d - 1);
            },
            Form fm => {
                // Delegate Form ops to Goose helper
                let pop = export_form_arity(fm.op);
                let base = d - pop;
                emit_safepoint(out, i + 1, base);
                imm32(out, 9, fm.op);
                imm32(out, 10, pop);
                add_imm(out, 11, 25, base * 8);
                stp_x(out, 9, 10, 19, ctx_off::Arg0);
                str_x(out, 11, 19, ctx_off::Arg2);
                emit_helper_yield(out, yield_op::FormOp, throw_fixups);
                store_op(out, 0, base);
            },
            Literal lit => {
                let n: i64 = if lit.kind == node_kind::Map { (lit.count as i64) * 2 } else { lit.count };
                let base = d - n;
                emit_safepoint(out, i + 1, base);
                movz_w(out, 9, lit.kind);
                imm32(out, 10, lit.count);
                add_imm(out, 11, 25, base * 8);
                stp_x(out, 9, 10, 19, ctx_off::Arg0);
                str_x(out, 11, 19, ctx_off::Arg2);
                emit_helper_yield(out, yield_op::LiteralOp, throw_fixups);
                store_op(out, 0, base);
            },
            Throw => {
                load_op(out, 0, d - 1);
                movz_x(out, 9, 1); // status = Throw
                stp_x(out, 9, 0, 19, ctx_off::Status);
                throw_fixups.push(emit_b_placeholder(out)); // patched as uncond? wait: cbnz x15!
                // Wait: set x15 = 1 so throw_fixups (which patches cbnz x15) always branches!
                // Patch the line above: set x15 = 1 BEFORE pushing!
                // Oops: fix order cleanly below by putting movz x15, #1 before push!
                out.resize(out.len - 4);
                movz_x(out, 15, 1);
                throw_fixups.push(emit_b_placeholder(out));
            },
            ThrowError te => {
                emit_safepoint(out, i + 1, d);
                movz_w(out, 9, te.kind);
                imm32(out, 10, fid);
                stp_x(out, 9, 10, 19, ctx_off::Arg0);
                emit_helper_yield(out, yield_op::ThrowError, throw_fixups);
            },
            Try t => {
                let target_rel = t.to - start;
                ldr_x(out, 9, 29, fp_off::HandlerCount);
                ldr_x(out, 10, 29, fp_off::HandlersPtr);
                add_x(out, 11, 10, 9, 5);
                movz_x(out, 12, hkind::Catch);
                imm32(out, 13, target_rel);
                stp_x(out, 12, 13, 11, 0);
                imm32(out, 12, d);
                imm64(out, 13, source::js_undefined().word);
                stp_x(out, 12, 13, 11, 16);
                add_imm(out, 9, 9, 1);
                str_x(out, 9, 29, fp_off::HandlerCount);
            },
            EndTry => {
                ldr_x(out, 9, 29, fp_off::HandlerCount);
                let skip_et = emit_b_placeholder(out);
                sub_imm(out, 9, 9, 1);
                str_x(out, 9, 29, fp_off::HandlerCount);
                patch_cbz_x(out, skip_et, 9, out.len);
            },
            PushFinally pf => {
                let target_rel = pf.to - start;
                ldr_x(out, 9, 29, fp_off::HandlerCount);
                ldr_x(out, 10, 29, fp_off::HandlersPtr);
                add_x(out, 11, 10, 9, 5);
                movz_x(out, 12, hkind::Finally);
                imm32(out, 13, target_rel);
                stp_x(out, 12, 13, 11, 0);
                imm32(out, 12, d);
                imm64(out, 13, source::js_undefined().word);
                stp_x(out, 12, 13, 11, 16);
                add_imm(out, 9, 9, 1);
                str_x(out, 9, 29, fp_off::HandlerCount);
            },
            PopFinally => {
                // Convert top Finally handler in place to Normal completion (matches source::pop_finally)
                ldr_x(out, 9, 29, fp_off::HandlerCount);
                let skip_pf = emit_b_placeholder(out);
                sub_imm(out, 9, 9, 1);
                ldr_x(out, 10, 29, fp_off::HandlersPtr);
                add_x(out, 11, 10, 9, 5);
                movz_x(out, 12, hkind::Normal);
                str_x(out, 12, 11, 0);
                patch_cbz_x(out, skip_pf, 9, out.len);
            },
            CallFinally => {
                // Pop top Finally handler, push Jump completion to i+1, jump to handler's target_rel!
                ldr_x(out, 9, 29, fp_off::HandlerCount);
                sub_imm(out, 9, 9, 1);
                ldr_x(out, 10, 29, fp_off::HandlersPtr);
                add_x(out, 11, 10, 9, 5);
                ldr_x(out, 13, 11, 8); // finally target_rel
                movz_x(out, 12, hkind::Jump);
                imm32(out, 14, i + 1);
                stp_x(out, 12, 14, 11, 0);
                fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: -2, kind: bfix::Uncond, cond_or_reg: 0 });
            },
            DropCompletion => {
                ldr_x(out, 9, 29, fp_off::HandlerCount);
                let skip_dc = emit_b_placeholder(out);
                sub_imm(out, 9, 9, 1);
                str_x(out, 9, 29, fp_off::HandlerCount);
                patch_cbz_x(out, skip_dc, 9, out.len);
            },
            Pending pn => {
                if pn.what == opcode::PendingThrow {
                    // Check if top handler is Throw completion -> boolean
                    ldr_x(out, 9, 29, fp_off::HandlerCount);
                    let not_th = emit_b_placeholder(out);
                    sub_imm(out, 9, 9, 1);
                    ldr_x(out, 10, 29, fp_off::HandlersPtr);
                    add_x(out, 11, 10, 9, 5);
                    ldr_x(out, 12, 11, 0);
                    cmp_imm(out, 12, hkind::Throw);
                    cset_x(out, 15, cond::EQ);
                    let done_pt = emit_b_placeholder(out);
                    patch_cbz_x(out, not_th, 9, out.len);
                    movz_x(out, 15, 0);
                    patch_b(out, done_pt, out.len);
                    emit_boolean(out, 0, 15);
                    store_op(out, 0, d);
                } else if pn.what == opcode::PendingCancel {
                    imm64(out, 0, source::boolean(false).word);
                    store_op(out, 0, d);
                } else {
                    // PendingException -> top handler value iff kind == Throw (else undefined)
                    ldr_x(out, 9, 29, fp_off::HandlerCount);
                    let no_pe = emit_b_placeholder(out);
                    sub_imm(out, 9, 9, 1);
                    ldr_x(out, 10, 29, fp_off::HandlersPtr);
                    add_x(out, 11, 10, 9, 5);
                    ldr_x(out, 12, 11, 0);
                    cmp_imm(out, 12, hkind::Throw);
                    let not_pe_throw = emit_b_placeholder(out);
                    ldr_x(out, 0, 11, 24);
                    let done_pe = emit_b_placeholder(out);
                    patch_cbz_x(out, no_pe, 9, out.len);
                    patch_b_cond(out, not_pe_throw, cond::NE, out.len);
                    imm64(out, 0, source::js_undefined().word);
                    patch_b(out, done_pe, out.len);
                    store_op(out, 0, d);
                }
            },
            EndFinally => {
                // Pop completion handler: Normal -> fall through; Jump -> jump to target_rel;
                // Throw -> rethrow; Return -> return saved value (running any outer finally!).
                ldr_x(out, 9, 29, fp_off::HandlerCount);
                let ef_none = emit_b_placeholder(out);
                sub_imm(out, 9, 9, 1);
                str_x(out, 9, 29, fp_off::HandlerCount);
                ldr_x(out, 10, 29, fp_off::HandlersPtr);
                add_x(out, 11, 10, 9, 5);
                ldr_x(out, 12, 11, 0);  // kind
                ldr_x(out, 13, 11, 8);  // target_rel (for Jump)
                ldr_x(out, 0, 11, 24);  // saved value (for Return / Throw)
                cmp_imm(out, 12, hkind::Jump);
                let ef_not_jmp = emit_b_placeholder(out);
                fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: -2, kind: bfix::Uncond, cond_or_reg: 0 });
                patch_b_cond(out, ef_not_jmp, cond::NE, out.len);
                cmp_imm(out, 12, hkind::Throw);
                let ef_not_thr = emit_b_placeholder(out);
                movz_x(out, 15, 1);
                stp_x(out, 15, 0, 19, ctx_off::Status);
                throw_fixups.push(emit_b_placeholder(out));
                patch_b_cond(out, ef_not_thr, cond::NE, out.len);
                cmp_imm(out, 12, hkind::Return);
                let ef_not_ret = emit_b_placeholder(out);
                // Return completion: unwind any outer finally or return x0
                let ef_ret_loop = out.len;
                let ef_ret_done = emit_b_placeholder(out);
                sub_imm(out, 9, 9, 1);
                str_x(out, 9, 29, fp_off::HandlerCount);
                add_x(out, 11, 10, 9, 5);
                ldr_x(out, 12, 11, 0);
                cmp_imm(out, 12, hkind::Finally);
                w32(out, b_cond(ef_ret_loop - out.len, cond::NE));
                ldr_x(out, 13, 11, 8);
                movz_x(out, 14, hkind::Return);
                str_x(out, 14, 11, 0);
                str_x(out, 0, 11, 24);
                add_imm(out, 9, 9, 1);
                str_x(out, 9, 29, fp_off::HandlerCount);
                fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: -2, kind: bfix::Uncond, cond_or_reg: 0 });
                patch_cbz_x(out, ef_ret_done, 9, out.len);
                ret_fixups.push(emit_b_placeholder(out));
                patch_b_cond(out, ef_not_ret, cond::NE, out.len);
                patch_cbz_x(out, ef_none, 9, out.len);
            },
            _ => { return false, next_ic, 0; },
        }
        x0_slot = next_x0;
        i += 1;
    }
    pc_offsets[count] = out.len;

    // ---- Shared Throw / Unwind Handler (L_throw) ----
    let l_throw = out.len;
    for p in throw_fixups { patch_cbnz_x(out, p, 15, l_throw); }
    if has_handlers {
        // Only catch if status == 1 (Throw), NOT Fault (2) or Deopt (3)!
        ldr_x(out, 15, 19, ctx_off::Status);
        cmp_imm(out, 15, 1);
        let not_throw = emit_b_placeholder(out);
        ldr_x(out, 9, 29, fp_off::HandlerCount);
        let th_loop = out.len;
        let no_handler = emit_b_placeholder(out); // cbz x9
        sub_imm(out, 9, 9, 1);
        str_x(out, 9, 29, fp_off::HandlerCount);
        ldr_x(out, 10, 29, fp_off::HandlersPtr);
        add_x(out, 11, 10, 9, 5);
        ldr_x(out, 12, 11, 0); // kind
        cmp_imm(out, 12, hkind::Catch);
        let not_catch = emit_b_placeholder(out);
        // Catch! Clear status, store exc_val at operands[op_depth], jump to target_rel!
        ldr_x(out, 0, 19, ctx_off::ExcVal);
        str_x(out, 31, 19, ctx_off::Status);
        ldr_x(out, 14, 11, 16); // op_depth
        str_x_idx(out, 0, 25, 14);
        ldr_x(out, 13, 11, 8);  // target_rel
        fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: -2, kind: bfix::Uncond, cond_or_reg: 0 });
        patch_b_cond(out, not_catch, cond::NE, out.len);
        cmp_imm(out, 12, hkind::Finally);
        w32(out, b_cond(th_loop - out.len, cond::NE));
        // Finally! Clear status, push Throw completion with exc_val, jump to target_rel!
        ldr_x(out, 0, 19, ctx_off::ExcVal);
        str_x(out, 31, 19, ctx_off::Status);
        ldr_x(out, 13, 11, 8); // target_rel
        movz_x(out, 14, hkind::Throw);
        str_x(out, 14, 11, 0);
        str_x(out, 0, 11, 24);
        add_imm(out, 9, 9, 1);
        str_x(out, 9, 29, fp_off::HandlerCount);
        fixups.push(BranchFix { at: emit_b_placeholder(out), target_rel: -2, kind: bfix::Uncond, cond_or_reg: 0 });
        patch_cbz_x(out, no_handler, 9, out.len);
        patch_b_cond(out, not_throw, cond::NE, out.len);
    }
    imm64(out, 0, source::js_undefined().word);
    // Fall through to shared return epilogue!

    // ---- Shared Return Epilogue (L_return) ----
    let l_return = out.len;
    for p in ret_fixups { patch_b(out, p, l_return); }
    ldr_x(out, 9, 19, ctx_off::Depth);
    sub_imm(out, 9, 9, 1);
    str_x(out, 9, 19, ctx_off::Depth);
    ldr_x(out, 26, 29, fp_off::PrevX26);
    ldp_x(out, 24, 25, 29, fp_off::PrevX24);
    ldp_x(out, 29, 30, 29, fp_off::PrevFp);
    add_imm(out, 31, 31, frame_size);
    ret_ins(out);

    // ---- Dynamic PC switch for Try/Catch/Finally targets (L_pc_switch: x13 = target_rel) ----
    let l_pc_switch = out.len;
    if has_handlers {
        for pc_i in count {
            if is_target[pc_i] && pc_offsets[pc_i] >= 0 {
                imm32(out, 14, pc_i);
                cmp_w(out, 13, 14);
                w32(out, b_cond(pc_offsets[pc_i] - out.len, cond::EQ));
            }
        }
        // Fallback: also allow landing right after any CallFinally!
        for pc_i in count {
            match code.ins[start + pc_i] {
                CallFinally => {
                    if pc_i + 1 < count && !is_target[pc_i + 1] && pc_offsets[pc_i + 1] >= 0 {
                        imm32(out, 14, pc_i + 1);
                        cmp_w(out, 13, 14);
                        w32(out, b_cond(pc_offsets[pc_i + 1] - out.len, cond::EQ));
                    }
                },
                _ => {},
            }
        }
        // Should never reach here; return cleanly
        w32(out, b_uncond(l_return - out.len));
    }

    // ---- OSR Entry Trampoline (for hot loops in once-called functions) ----
    // ABI: x0=callee, x1=receiver, x2=argc, x3=locals_src_ptr, x4=target_rel_pc, x7=extra_args_ptr
    var osr_offset: i64 = 0;
    if has_osr {
        align16(out);
        osr_offset = out.len;
        sub_imm(out, 31, 31, frame_size);
        stp_x(out, 29, 30, 31, fp_off::PrevFp);
        mov_from_sp(out, 29);
        stp_x(out, 24, 25, 29, fp_off::PrevX24);
        str_x(out, 26, 29, fp_off::PrevX26);
        imm32(out, 9, fid);
        orr_x(out, 9, 9, 2, 32);
        str_x(out, 9, 29, fp_off::Meta);
        stp_x(out, 0, 1, 29, fp_off::Callee);
        stp_x(out, 7, 31, 29, fp_off::ExtraArgs);
        if has_handlers {
            let h_off = fp_off::HeaderSize + (locals + max_depth) * 8;
            add_imm(out, 9, 29, h_off);
            stp_x(out, 9, 31, 29, fp_off::HandlersPtr);
        } else {
            stp_x(out, 31, 31, 29, fp_off::HandlersPtr);
        }
        add_imm(out, 24, 29, fp_off::HeaderSize);
        add_imm(out, 25, 24, locals * 8);
        if f.captures > 0 {
            emit_node_ptr(out, 9, 0, 10);
            ldr_w(out, 26, 9, 24);
        } else {
            movz_x(out, 26, 0);
        }
        // Populate RawA0..RawA3 from x3 + locals*8 (or undefined if j >= argc)
        imm64(out, 15, source::js_undefined().word);
        for j in 4 {
            cmp_imm(out, 2, j);
            let a_und = emit_b_placeholder(out);
            ldr_x(out, 9, 3, (locals + j) * 8);
            let a_st = emit_b_placeholder(out);
            patch_b_cond(out, a_und, cond::LS, out.len);
            mov_x(out, 9, 15);
            patch_b(out, a_st, out.len);
            str_x(out, 9, 29, fp_off::RawA0 + j * 8);
        }
        // Copy live locals[0..locals-1] from x3 into [x24]
        for l in locals {
            ldr_x(out, 9, 3, l * 8);
            store_loc(out, 9, l);
        }
        // Increment ctx.depth and decrement steps_left (x28)
        ldr_x(out, 9, 19, ctx_off::Depth);
        add_imm(out, 9, 9, 1);
        str_x(out, 9, 19, ctx_off::Depth);
        subs_imm(out, 28, 28, 1);
        // Dispatch to target_rel_pc (in w4)
        for pc_i in count {
            if osr_targets[pc_i] && pc_offsets[pc_i] >= 0 {
                imm32(out, 14, pc_i);
                cmp_w(out, 4, 14);
                let delta = pc_offsets[pc_i] - out.len;
                if delta >= -1048576 && delta < 1048576 {
                    w32(out, b_cond(delta, cond::EQ));
                } else {
                    let skip_far = emit_b_placeholder(out);
                    w32(out, b_uncond(pc_offsets[pc_i] - out.len));
                    patch_b_cond(out, skip_far, cond::NE, out.len);
                }
            }
        }
        // Fallback: unmatched OSR target -> signal abort (-1) so interpreter continues untouched
        imm64(out, 9, 0xffffffffffffffff);
        str_x(out, 9, 19, ctx_off::Status);
        imm64(out, 0, source::js_undefined().word);
        w32(out, b_uncond(l_return - out.len));
    }

    // ---- Patch all branch fixups ----
    for fx in fixups {
        let target_off = if fx.target_rel == -2 { l_pc_switch }
            else if fx.target_rel >= 0 && fx.target_rel <= count { pc_offsets[fx.target_rel] }
            else { -1 };
        if target_off < 0 { return false, next_ic, 0; }
        let delta = target_off - fx.at;
        if fx.kind == bfix::Uncond {
            patch_b(out, fx.at, target_off);
        } else if fx.kind == bfix::Cond {
            if delta < -1048576 || delta >= 1048576 { return false, next_ic, 0; }
            patch_b_cond(out, fx.at, fx.cond_or_reg, target_off);
        } else if fx.kind == bfix::Cbz {
            if delta < -1048576 || delta >= 1048576 { return false, next_ic, 0; }
            patch_cbz_x(out, fx.at, fx.cond_or_reg, target_off);
        } else {
            if delta < -1048576 || delta >= 1048576 { return false, next_ic, 0; }
            patch_cbnz_x(out, fx.at, fx.cond_or_reg, target_off);
        }
    }

    return true, b.next_ic, osr_offset;
}
