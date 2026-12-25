// Differential oracle for Stage 7H: bbp-vm bytecode loader, verifier,
// stack-depth analyzer, span codec & instruction fuser (`source_vm::load_bytes`).
use bbp_host::IsolateArena;
use bbp_host::bbp_rt::ArenaVec;
use bbp_host::bbp_vm::{js_lexer, js_lower, js_syntax, program, source_vm, vm};
use std::fs;
use std::io::{self, Write};
use std::time::Instant;

const FNV_OFFSET: u64 = 0xcbf29ce484222325;
const FNV_PRIME: u64 = 0x100000001b3;

#[inline]
fn fnv_u8(h: &mut u64, b: u8) {
    *h = (*h ^ (b as u64)).wrapping_mul(FNV_PRIME);
}

#[inline]
fn fnv_bool(h: &mut u64, b: bool) {
    fnv_u8(h, if b { 1 } else { 0 });
}

#[inline]
fn fnv_u16(h: &mut u64, v: u16) {
    for b in v.to_le_bytes() {
        fnv_u8(h, b);
    }
}

#[inline]
fn fnv_i16(h: &mut u64, v: i16) {
    fnv_u16(h, v as u16);
}

#[inline]
fn fnv_u32(h: &mut u64, v: u32) {
    for b in v.to_le_bytes() {
        fnv_u8(h, b);
    }
}

#[inline]
fn fnv_i32(h: &mut u64, v: i32) {
    fnv_u32(h, v as u32);
}

#[inline]
fn fnv_u64(h: &mut u64, v: u64) {
    for b in v.to_le_bytes() {
        fnv_u8(h, b);
    }
}

#[inline]
fn fnv_i64(h: &mut u64, v: i64) {
    fnv_u64(h, v as u64);
}

fn fnv_bytes(h: &mut u64, bs: &[u8]) {
    for &b in bs {
        fnv_u8(h, b);
    }
}

fn load_err_name(e: vm::LoadError) -> &'static str {
    match e {
        vm::LoadError::None => "None",
        vm::LoadError::Limits => "Limits",
        vm::LoadError::Empty => "Empty",
        vm::LoadError::Unknown => "Unknown",
        vm::LoadError::Truncated => "Truncated",
        vm::LoadError::Constant => "Constant",
        vm::LoadError::Local => "Local",
        vm::LoadError::Branch => "Branch",
        vm::LoadError::Underflow => "Underflow",
        vm::LoadError::Join => "Join",
        vm::LoadError::Fallthrough => "Fallthrough",
        vm::LoadError::ConstantType => "ConstantType",
        vm::LoadError::Version => "Version",
    }
}

fn hash_ins(h: &mut u64, ins: source_vm::Ins) {
    use source_vm::Ins;
    match ins {
        Ins::Const { k } => { fnv_u8(h, 0); fnv_u16(h, k); }
        Ins::ConstTest { k, nullish } => { fnv_u8(h, 1); fnv_u16(h, k); fnv_bool(h, nullish); }
        Ins::Undefined => fnv_u8(h, 2),
        Ins::Load { slot } => { fnv_u8(h, 3); fnv_u16(h, slot); }
        Ins::LoadGetNamed { slot, k } => { fnv_u8(h, 4); fnv_u16(h, slot); fnv_u16(h, k); }
        Ins::LoadGetNamedStore { slot, dst, k } => { fnv_u8(h, 5); fnv_u8(h, slot); fnv_u8(h, dst); fnv_u16(h, k); }
        Ins::LoadJumpUnless { slot, rel } => { fnv_u8(h, 6); fnv_u16(h, slot); fnv_i16(h, rel); }
        Ins::LoadLoad { a, b } => { fnv_u8(h, 7); fnv_u16(h, a); fnv_u16(h, b); }
        Ins::LoadConst { slot, k } => { fnv_u8(h, 8); fnv_u16(h, slot); fnv_u16(h, k); }
        Ins::Store { slot } => { fnv_u8(h, 9); fnv_u16(h, slot); }
        Ins::Pop => fnv_u8(h, 10),
        Ins::Dup => fnv_u8(h, 11),
        Ins::DupGetNamed { k } => { fnv_u8(h, 12); fnv_u16(h, k); }
        Ins::DupGetNamedLoad { k, slot } => { fnv_u8(h, 13); fnv_u16(h, k); fnv_u16(h, slot); }
        Ins::DupStorePop { slot } => { fnv_u8(h, 14); fnv_u16(h, slot); }
        Ins::DupAnd { to } => { fnv_u8(h, 15); fnv_u32(h, to); }
        Ins::DupOr { to } => { fnv_u8(h, 16); fnv_u32(h, to); }
        Ins::DupPresent { to } => { fnv_u8(h, 17); fnv_u32(h, to); }
        Ins::DupNullish { to } => { fnv_u8(h, 18); fnv_u32(h, to); }
        Ins::Dup2 => fnv_u8(h, 19),
        Ins::Dup3 => fnv_u8(h, 20),
        Ins::Binary { op } => { fnv_u8(h, 21); fnv_u8(h, op); }
        Ins::StrictEq => fnv_u8(h, 22),
        Ins::StrictEqJumpUnless { to } => { fnv_u8(h, 23); fnv_u32(h, to); }
        Ins::StrictEqNot => fnv_u8(h, 24),
        Ins::StrictEqNotBranch { to } => { fnv_u8(h, 25); fnv_u32(h, to); }
        Ins::Not => fnv_u8(h, 26),
        Ins::NotBranch { to } => { fnv_u8(h, 27); fnv_u32(h, to); }
        Ins::Jump { to } => { fnv_u8(h, 28); fnv_u32(h, to); }
        Ins::JumpUnless { to } => { fnv_u8(h, 29); fnv_u32(h, to); }
        Ins::Return => fnv_u8(h, 30),
        Ins::NewObject { bare } => { fnv_u8(h, 31); fnv_bool(h, bare); }
        Ins::NewArray => fnv_u8(h, 32),
        Ins::Try { to } => { fnv_u8(h, 33); fnv_u32(h, to); }
        Ins::Throw => fnv_u8(h, 34),
        Ins::EndTry => fnv_u8(h, 35),
        Ins::Unary { op } => { fnv_u8(h, 36); fnv_u8(h, op); }
        Ins::Numeric2 => fnv_u8(h, 37),
        Ins::Closure { child, home } => { fnv_u8(h, 38); fnv_u16(h, child); fnv_bool(h, home); }
        Ins::Call { argc } => { fnv_u8(h, 39); fnv_u16(h, argc); }
        Ins::CallMethod { argc } => { fnv_u8(h, 40); fnv_u16(h, argc); }
        Ins::CallIterNext { done_to } => { fnv_u8(h, 41); fnv_u32(h, done_to); }
        Ins::Arguments => fnv_u8(h, 42),
        Ins::ArgumentsStore { slot } => { fnv_u8(h, 43); fnv_u16(h, slot); }
        Ins::MappedArguments => fnv_u8(h, 44),
        Ins::Rest { skip, forward } => { fnv_u8(h, 45); fnv_u16(h, skip); fnv_bool(h, forward); }
        Ins::Callee => fnv_u8(h, 46),
        Ins::Capture { slot } => { fnv_u8(h, 47); fnv_u16(h, slot); }
        Ins::CaptureRead { slot } => { fnv_u8(h, 48); fnv_u16(h, slot); }
        Ins::CaptureReadLoad { slot, local } => { fnv_u8(h, 49); fnv_u16(h, slot); fnv_u16(h, local); }
        Ins::CaptureReadConst { slot, k } => { fnv_u8(h, 50); fnv_u16(h, slot); fnv_u16(h, k); }
        Ins::CapturePair { a, b } => { fnv_u8(h, 51); fnv_u16(h, a); fnv_u16(h, b); }
        Ins::NewCell { immutable, sealable } => { fnv_u8(h, 52); fnv_bool(h, immutable); fnv_bool(h, sealable); }
        Ins::InitCell => fnv_u8(h, 53),
        Ins::ReadCell => fnv_u8(h, 54),
        Ins::WriteCell => fnv_u8(h, 55),
        Ins::GetNamed { k } => { fnv_u8(h, 56); fnv_u16(h, k); }
        Ins::GetIndexed => fnv_u8(h, 57),
        Ins::SetNamed { k, strict } => { fnv_u8(h, 58); fnv_u16(h, k); fnv_bool(h, strict); }
        Ins::DefineNamed { k, half } => { fnv_u8(h, 59); fnv_u16(h, k); fnv_u8(h, half); }
        Ins::SetIndexed { strict } => { fnv_u8(h, 60); fnv_bool(h, strict); }
        Ins::DefineIndexed { half } => { fnv_u8(h, 61); fnv_u8(h, half); }
        Ins::SetProto => fnv_u8(h, 62),
        Ins::Delete { strict } => { fnv_u8(h, 63); fnv_bool(h, strict); }
        Ins::In => fnv_u8(h, 64),
        Ins::Append => fnv_u8(h, 65),
        Ins::ResolveThis => fnv_u8(h, 66),
        Ins::This { sloppy } => { fnv_u8(h, 67); fnv_bool(h, sloppy); }
        Ins::Global => fnv_u8(h, 68),
        Ins::GetGlobal { k, throws } => { fnv_u8(h, 69); fnv_u16(h, k); fnv_bool(h, throws); }
        Ins::Literal { kind, count } => { fnv_u8(h, 70); fnv_u8(h, kind); fnv_u16(h, count); }
        Ins::Form { op } => { fnv_u8(h, 71); fnv_u16(h, op); }
        Ins::ToString => fnv_u8(h, 72),
        Ins::Unsupported { opcode, arg } => { fnv_u8(h, 73); fnv_u8(h, opcode); fnv_u16(h, arg); }
        Ins::Construct { argc } => { fnv_u8(h, 74); fnv_u16(h, argc); }
        Ins::NewTarget => fnv_u8(h, 75),
        Ins::PushFinally { to } => { fnv_u8(h, 76); fnv_u32(h, to); }
        Ins::PopFinally => fnv_u8(h, 77),
        Ins::EndFinally => fnv_u8(h, 78),
        Ins::CallFinally => fnv_u8(h, 79),
        Ins::DropCompletion => fnv_u8(h, 80),
        Ins::Pending { what } => { fnv_u8(h, 81); fnv_u8(h, what); }
        Ins::ForInStart => fnv_u8(h, 82),
        Ins::ForInNext => fnv_u8(h, 83),
        Ins::OwnKeys => fnv_u8(h, 84),
        Ins::IsEnumerable => fnv_u8(h, 85),
        Ins::CopyData => fnv_u8(h, 86),
        Ins::ToPropertyKey => fnv_u8(h, 87),
        Ins::RequireCoercible => fnv_u8(h, 88),
        Ins::TypeOf => fnv_u8(h, 89),
        Ins::ToObject => fnv_u8(h, 90),
        Ins::Instanceof => fnv_u8(h, 91),
        Ins::GetIterator { asynchronous } => { fnv_u8(h, 92); fnv_bool(h, asynchronous); }
        Ins::RequireObject => fnv_u8(h, 93),
        Ins::AppendHole => fnv_u8(h, 94),
        Ins::IsCell => fnv_u8(h, 95),
        Ins::IsObject => fnv_u8(h, 96),
        Ins::ComputedName { k } => { fnv_u8(h, 97); fnv_u16(h, k); }
        Ins::GeneratorStart { asynchronous } => { fnv_u8(h, 98); fnv_bool(h, asynchronous); }
        Ins::GeneratorInitialYield => fnv_u8(h, 99),
        Ins::GeneratorYield { star } => { fnv_u8(h, 100); fnv_bool(h, star); }
        Ins::AsyncStart => fnv_u8(h, 101),
        Ins::Await => fnv_u8(h, 102),
        Ins::DirectEval { argc, method, spread } => { fnv_u8(h, 103); fnv_u16(h, argc); fnv_bool(h, method); fnv_bool(h, spread); }
        Ins::SloppyThis => fnv_u8(h, 104),
        Ins::CheckSpread => fnv_u8(h, 105),
        Ins::CallSpread { method } => { fnv_u8(h, 106); fnv_bool(h, method); }
        Ins::ConstructSpread => fnv_u8(h, 107),
        Ins::GlobalOp { op, k } => { fnv_u8(h, 108); fnv_u8(h, op); fnv_u16(h, k); }
        Ins::ThrowError { kind } => { fnv_u8(h, 109); fnv_u8(h, kind); }
        Ins::TemplateObject { count } => { fnv_u8(h, 110); fnv_u16(h, count); }
        Ins::DefineClass { half } => { fnv_u8(h, 111); fnv_u8(h, half); }
        Ins::CheckHeritage => fnv_u8(h, 112),
        Ins::InitHeritage => fnv_u8(h, 113),
        Ins::SuperConstructor => fnv_u8(h, 114),
        Ins::ConstructSuper { argc, spread } => { fnv_u8(h, 115); fnv_u16(h, argc); fnv_bool(h, spread); }
        Ins::BindThis => fnv_u8(h, 116),
        Ins::SuperBase => fnv_u8(h, 117),
        Ins::GetSuper => fnv_u8(h, 118),
        Ins::SetSuper { strict } => { fnv_u8(h, 119); fnv_bool(h, strict); }
        Ins::SuperKey => fnv_u8(h, 120),
        Ins::NewPrivate { k } => { fnv_u8(h, 121); fnv_u16(h, k); }
        Ins::GetPrivate => fnv_u8(h, 122),
        Ins::PutPrivate => fnv_u8(h, 123),
        Ins::PrivateIn => fnv_u8(h, 124),
        Ins::DefinePrivate { op } => { fnv_u8(h, 125); fnv_u8(h, op); }
        Ins::RegExpLiteral { k } => { fnv_u8(h, 126); fnv_u16(h, k); }
    }
}

fn hash_code(c: &source_vm::Code) -> u64 {
    let mut h = FNV_OFFSET;
    fnv_bytes(&mut h, &c.source_bytes[..]);
    fnv_u64(&mut h, c.functions.len() as u64);
    for f in &c.functions[..] {
        fnv_u32(&mut h, f.start);
        fnv_u32(&mut h, f.count);
        fnv_u32(&mut h, f.constants);
        fnv_u32(&mut h, f.children);
        fnv_u32(&mut h, f.params);
        fnv_u32(&mut h, f.locals);
        fnv_u32(&mut h, f.captures);
        fnv_bool(&mut h, f.strict);
        fnv_i64(&mut h, f.kind);
        fnv_bool(&mut h, f.generator);
        fnv_bool(&mut h, f.asynchronous);
        fnv_u32(&mut h, f.name_start);
        fnv_u32(&mut h, f.name_len);
        fnv_u32(&mut h, f.length);
        fnv_bool(&mut h, f.has_text);
        fnv_u32(&mut h, f.text_start);
        fnv_u32(&mut h, f.text_end);
        fnv_bool(&mut h, f.simple);
        fnv_bool(&mut h, f.eval);
    }
    fnv_u64(&mut h, c.constants.len() as u64);
    for v in &c.constants[..] {
        fnv_u64(&mut h, v.word);
    }
    fnv_u64(&mut h, c.strings.len() as u64);
    for s in &c.strings[..] {
        fnv_u32(&mut h, s.start);
        fnv_u32(&mut h, s.len);
        fnv_bool(&mut h, s.wide);
        fnv_bool(&mut h, s.key);
    }
    fnv_u64(&mut h, c.children.len() as u64);
    for &ch in &c.children[..] {
        fnv_u32(&mut h, ch);
    }
    fnv_u64(&mut h, c.units.len() as u64);
    for &u in &c.units[..] {
        fnv_u16(&mut h, u);
    }
    fnv_u64(&mut h, c.sites.len() as u64);
    for s in &c.sites[..] {
        fnv_u32(&mut h, s.op);
        fnv_u32(&mut h, s.sources);
        fnv_u32(&mut h, s.count);
        fnv_u32(&mut h, s.record);
        fnv_u32(&mut h, s.length);
    }
    fnv_u64(&mut h, c.site_sources.len() as u64);
    for s in &c.site_sources[..] {
        fnv_u8(&mut h, s.kind);
        fnv_u8(&mut h, s.role);
        fnv_bool(&mut h, s.cell);
        fnv_u32(&mut h, s.index);
    }
    fnv_u64(&mut h, c.site_records.len() as u64);
    fnv_bytes(&mut h, &c.site_records[..]);
    fnv_u64(&mut h, c.patterns.len() as u64);
    for p in &c.patterns[..] {
        fnv_u32(&mut h, p.op);
        fnv_bool(&mut h, p.literal);
        fnv_u8(&mut h, p.flags);
        fnv_u8(&mut h, p.failure);
        fnv_u32(&mut h, p.captures);
        fnv_u32(&mut h, p.repeats);
        fnv_u32(&mut h, p.start);
        fnv_u32(&mut h, p.instructions);
        fnv_u32(&mut h, p.members);
        fnv_u32(&mut h, p.names);
        fnv_u32(&mut h, p.units);
        fnv_u32(&mut h, p.unit_count);
    }
    fnv_u64(&mut h, c.pattern_ops.len() as u64);
    for o in &c.pattern_ops[..] {
        fnv_u8(&mut h, o.kind);
        fnv_u8(&mut h, o.flags);
        fnv_u32(&mut h, o.a);
        fnv_u32(&mut h, o.b);
        fnv_u32(&mut h, o.c);
        fnv_u32(&mut h, o.d);
    }
    fnv_u64(&mut h, c.ins.len() as u64);
    for &ins in &c.ins[..] {
        hash_ins(&mut h, ins);
    }
    fnv_u64(&mut h, c.depths.len() as u64);
    fnv_bytes(&mut h, &c.depths[..]);
    fnv_u64(&mut h, c.deep_depths.len() as u64);
    for d in &c.deep_depths[..] {
        fnv_u32(&mut h, d.pc);
        fnv_i32(&mut h, d.depth);
    }
    fnv_u64(&mut h, c.spans.len() as u64);
    fnv_bytes(&mut h, &c.spans[..]);
    fnv_u64(&mut h, c.span_meta.len() as u64);
    for m in &c.span_meta[..] {
        fnv_u32(&mut h, m.offset);
        fnv_u32(&mut h, m.base);
    }
    fnv_u64(&mut h, c.heights.len() as u64);
    for &ht in &c.heights[..] {
        fnv_u32(&mut h, ht);
    }
    h
}

fn repo_files() -> &'static [&'static str] {
    &[
        "src/bbp_reader.js",
        "src/build_services.js",
        "src/compiler_chunks.js",
        "src/compiler_folds.js",
        "src/compiler_maps.js",
        "src/compiler_roots.js",
        "src/dev_client.js",
        "src/goose/intrinsics.js",
        "src/goose/project_cursor.js",
        "src/goose/project_evaluate.js",
        "src/goose/services.js",
        "src/js_runtime.js",
        "src/v8_services.js",
    ]
}

fn compile_bytes(source: &[u8], mode: js_syntax::Mode, strict: bool, site: &[u8]) -> (bool, Vec<u8>) {
    let mut p = js_syntax::Tree {
        external: ArenaVec::new(),
        site: ArenaVec::new(),
        parameter_end: 0,
        source: ArenaVec::new(),
        cur: js_lexer::Token {
            kind: js_lexer::Lexeme::End,
            start: 0,
            end: 0,
            newline: false,
            escaped: false,
            external: false,
        },
        previous: 0,
        root: 0,
        message: ArenaVec::new(),
        error_at: 0,
        refused: false,
        nodes: ArenaVec::new(),
        scopes: ArenaVec::new(),
        bindings: ArenaVec::new(),
        functions: ArenaVec::new(),
        captures: ArenaVec::new(),
        depth: 0,
        in_function: false,
        context: 0,
        no_in: false,
        mode,
        inherited_strict: strict,
    };
    p.site.append_slice(site);
    let mut out = ArenaVec::new();
    let ok = js_lower::compile(&mut p, source, &mut out);
    (ok, out[..].to_vec())
}

fn compile_runtime_bytes(
    units: &[u16],
    mode: js_syntax::Mode,
    strict: bool,
    param_units: i64,
    site: &[u8],
) -> (bool, Vec<u8>) {
    let mut out = ArenaVec::new();
    let (ok, _) = js_lower::compile_runtime(&mut out, units, mode, strict, param_units, site);
    (ok, out[..].to_vec())
}

fn extract_site(outer_src: &str, strict: bool, site_idx: i64) -> Vec<u8> {
    let (ok, gsp) = compile_bytes(outer_src.as_bytes(), js_syntax::Mode::Script, strict, &[]);
    assert!(ok);
    let l = program::layout(&gsp);
    let row = l.sites + (site_idx * 20);
    let off = program::word(&gsp, row + 12) as usize;
    let len = program::word(&gsp, row + 16) as usize;
    let start = l.records as usize + off;
    gsp[start..start + len].to_vec()
}

fn utf8_to_u16(s: &str) -> Vec<u16> {
    let mut out = ArenaVec::new();
    let _ = js_lexer::decode(&mut out, s.as_bytes(), false, false);
    out[..].to_vec()
}

fn push_load_line(out: &mut Vec<u8>, label: &str, gsp: &[u8]) {
    let mut code = source_vm::Code::default();
    let ok = source_vm::load_bytes(&mut code, gsp);
    let h = if ok { hash_code(&code) } else { 0 };
    let _ = writeln!(
        out,
        "{label} ok={} valid={} err={} epc={} funcs={} ins={} consts={} strs={} deep={} spans={} h={:016x}",
        if ok { 1 } else { 0 },
        if code.valid { 1 } else { 0 },
        load_err_name(code.error),
        code.error_pc,
        code.functions.len(),
        code.ins.len(),
        code.constants.len(),
        code.strings.len(),
        code.deep_depths.len(),
        code.spans.len(),
        h
    );
}

struct CorpusCase {
    name: &'static str,
    src: &'static str,
    strict: bool,
    mode: u8,
}

fn corpus_cases() -> &'static [CorpusCase] {
    &[
        CorpusCase { name: "empty", src: "", strict: false, mode: 0 },
        CorpusCase { name: "arith", src: "1 + 2 * 3 - 4 / 2 % 3 ** 2;", strict: false, mode: 0 },
        CorpusCase { name: "precedence", src: "(1 + 2) * (3 - 4) << 2 >> 1 >>> 1 & 7 | 8 ^ 3;", strict: false, mode: 0 },
        CorpusCase { name: "compare", src: "a == b; a != b; a === b; a !== b; a < b; a <= b; a > b; a >= b; 'k' in o; x instanceof C;", strict: false, mode: 0 },
        CorpusCase { name: "logical", src: "a && b || c; (a && b) ?? c; a ?? (b || c); a ? b ? c : d : e;", strict: false, mode: 0 },
        CorpusCase { name: "assign-compound", src: "a = 1; a += 2; a -= 3; a *= 4; a /= 5; a %= 6; a **= 2; a <<= 1; a >>= 1; a >>>= 1; a &= 7; a |= 8; a ^= 9;", strict: false, mode: 0 },
        CorpusCase { name: "assign-logical", src: "a &&= b; a ||= c; a ??= d; o.p &&= x; o[k] ||= y; o.p ??= z;", strict: false, mode: 0 },
        CorpusCase { name: "update", src: "let x = 0; ++x; x++; --x; x--; ++o.p; o[k]--;", strict: false, mode: 0 },
        CorpusCase { name: "unary", src: "!a; ~a; +a; -a; typeof a; typeof undef; void 0; delete o.p; delete o[k]; delete 1;", strict: false, mode: 0 },
        CorpusCase { name: "delete-ident-sloppy", src: "var a = 1; delete a; delete globalX;", strict: false, mode: 0 },
        CorpusCase { name: "numbers", src: "0; 42; 3.14159265; 1e-10; 1_000_000; 0xff_aa; 0b1010_0101; 0o77; 123456789012345678901234567890n; 0x10_20n;", strict: false, mode: 0 },
        CorpusCase { name: "octal-sloppy", src: "077; 089;", strict: false, mode: 0 },
        CorpusCase { name: "strings", src: "'a\\nb\\tc\\r\\v\\f\\b\\0\\x41\\u0042\\u{1F600}'; \"line\\\ncont\";", strict: false, mode: 0 },
        CorpusCase { name: "regexp", src: "/abc/gimsu; /a\\/b[c\\/d]+e$/v; let x = 10 / 2; x /= 5; const r = /=foo/g;", strict: false, mode: 0 },
        CorpusCase { name: "templates", src: "`plain`; `hi ${a} and ${b + 1}!`; tag`raw\\n\\u{ZZ}${x}end`;", strict: false, mode: 0 },
        CorpusCase { name: "arrays", src: "[1, , 2, ...xs, 3,];", strict: false, mode: 0 },
        CorpusCase { name: "objects", src: "({ a, b = 1, c: 2, [k]: 3, get p() { return 1; }, set p(v) {}, get [g]() { return 2; }, set [g](v) {}, *m(x) { yield x; }, async am() {}, __proto__: proto, ...rest });", strict: false, mode: 0 },
        CorpusCase { name: "dup-proto", src: "({ __proto__: a, '__proto__': b });", strict: false, mode: 0 },
        CorpusCase { name: "fn-decl-expr", src: "function f(a, b) { return a + b; } const g = function named(x) { return x ? named(x - 1) : 0; };", strict: false, mode: 0 },
        CorpusCase { name: "fn-params-complex", src: "function f(a = 1, { b, c: [d = 2, ...e] } = {}, ...rest) { return arguments.length; }", strict: false, mode: 0 },
        CorpusCase { name: "fn-mapped-args", src: "function f(a, b) { arguments[0] = 9; return function() { return a + b; }; }", strict: false, mode: 0 },
        CorpusCase { name: "arrows", src: "const a = x => x + 1; const b = (x, y) => ({ x, y }); const c = async x => await x; const d = async () => 1; const e = async(1, 2);", strict: false, mode: 0 },
        CorpusCase { name: "closures-captures", src: "function outer(a) { let b = 1; const c = 2; function mid() { return () => a + b++ + c; } return mid(); }", strict: false, mode: 0 },
        CorpusCase { name: "let-loop-cells", src: "const fns = []; for (let i = 0; i < 3; i++) { fns.push(() => i); }", strict: false, mode: 0 },
        CorpusCase { name: "var-hoist-block", src: "{ var x = 1; function h() { return x; } } x += 2;", strict: false, mode: 0 },
        CorpusCase { name: "class-basic", src: "class A { x = 1; #p = 2; get #q() { return this.#p; } set #q(v) { this.#p = v; } [k] = 3; [m]() { return this.#q; } static s = 4; static #sp = 5; static { this.#sp += 1; } static sm() { return this.#sp; } }", strict: false, mode: 0 },
        CorpusCase { name: "class-derived", src: "class B extends A { constructor(...args) { super(...args); this.z = super.foo(1); super.bar += 2; super[k] = 3; } method() { return #p in this; } }", strict: false, mode: 0 },
        CorpusCase { name: "class-expr-default-ctor", src: "const C = class Named extends Base { f = () => new.target; };", strict: false, mode: 0 },
        CorpusCase { name: "generators", src: "function* g(xs) { yield; yield 1; yield* xs; return 2; } async function* ag(xs) { yield await 1; yield* xs; return await 2; }", strict: false, mode: 0 },
        CorpusCase { name: "for-loops", src: "for (;;) { break; } for (var k in o) { continue; } for (const [a, b] of xs) { f(a, b); } async function g(xs) { for await (let x of xs) { if (x) break; } }", strict: false, mode: 0 },
        CorpusCase { name: "for-destructure-super", src: "class B extends A { m() { for (super.x of [1]) {} for ([a, super[k]] of [[1, 2]]) {} } }", strict: false, mode: 0 },
        CorpusCase { name: "labels-switch", src: "outer: while (true) { do { switch (x) { case 1: break; case 2: continue outer; default: break outer; } } while (y); }", strict: false, mode: 0 },
        CorpusCase { name: "try-catch-finally", src: "try { a(); } catch ({ message = 'e' }) { b(message); } finally { c(); } try { d(); } catch { e(); } try { f(); } finally { g(); }", strict: false, mode: 0 },
        CorpusCase { name: "with-sloppy", src: "function f(o, a) { with (o) { let b = 1; a = x + b; delete y; return () => z; } }", strict: false, mode: 0 },
        CorpusCase { name: "optional-chain", src: "a?.b; a?.b.c; a?.(); a?.b(1, 2); a?.[k]; (a?.b).c; a?.b?.(1, ...args);", strict: false, mode: 0 },
        CorpusCase { name: "destructure-rest-assign", src: "({ a = 1, [k]: b = 2, ...rest } = src); [x = 1, , y, ...tail] = arr;", strict: false, mode: 0 },
        CorpusCase { name: "unicode-ident", src: "const caf\\u00e9 = 1; const \\u{61}b = caf\\u00e9 + ab;", strict: false, mode: 0 },
        CorpusCase { name: "intrinsics-core", src: "const v = __rt.vector(1, 2); const m = __rt.map('a', 1, 'b', 2); __rt.call(f, o, 1, 2); __rt.effect(12, v); __rt.atomCas(a, 1, 2); __rt.count(v); __rt.nth(v, 0); __rt.get(m, 'a'); __rt.getOr(m, 'a', 0); __rt.assoc(m, 'c', 3); __rt.dissoc(m, 'c'); __rt.conj(v, 3); __rt.popLast(v); const vb = __rt.vectorBuilder(); const mb = __rt.mapBuilder(); __rt.builderConj(vb, 1); __rt.builderAssoc(mb, 'k', 2); __rt.freeze(vb); __rt.atomNew(0); __rt.atomLoad(a); __rt.reduce(f, 0, v); __rt.need(x); __rt.needAll(x, y); __rt.formList(1, 2); __rt.formVector(1); __rt.formMap('k', 1); __rt.formSet(1, 2); __rt.structNew(1, 2);", strict: false, mode: 0 },
        CorpusCase { name: "direct-eval-outer-fn", src: "function f(a, b) { let c = 3; return eval('a + b + c'); }", strict: false, mode: 0 },
        CorpusCase { name: "direct-eval-outer-class", src: "class D extends B { #p = 1; m() { return eval('super.x + this.#p'); } }", strict: false, mode: 0 },
        CorpusCase { name: "indirect-eval-sloppy", src: "var g = 1; let l = 2; function h() { return g + l; }", strict: false, mode: 1 },
        CorpusCase { name: "indirect-eval-strict", src: "var g = 1; let l = 2; function h() { return g + l; }", strict: true, mode: 1 },
        CorpusCase { name: "dup-param-sloppy", src: "function f(a, a) { return a; }", strict: false, mode: 0 },
        CorpusCase { name: "shebang-comment", src: "#!/usr/bin/env node\n/* block */ // line\nconst x = 1;", strict: false, mode: 0 },
        CorpusCase { name: "fusion-strict-eq", src: "function f(a, b, o) { if (a === b) return o.x; if (a !== b) return o.y; const z = a === 1; return !z; }", strict: true, mode: 0 },
        CorpusCase { name: "fusion-args-store", src: "function f(a) { 'use strict'; let g = arguments; return () => g.length + a; }", strict: false, mode: 0 },
        CorpusCase { name: "fusion-capture-load", src: "function outer(f) { return function(x) { return f(x) + f(1); }; }", strict: true, mode: 0 },
        CorpusCase { name: "fusion-dup-store-pop", src: "function f(o) { let x = 0; x = o.a; o.m(x); return x; }", strict: true, mode: 0 },
        CorpusCase { name: "fusion-nullish", src: "function f(a, b) { const x = a ?? b; const y = a != null ? a : b; return x === null ? 0 : y; }", strict: true, mode: 0 },
    ]
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let repo_root = args.get(2).map(|s| s.as_str()).unwrap_or(".");
    let mut arena = IsolateArena::new(256 * 1024 * 1024).expect("arena");
    let mut out = Vec::new();
    arena.with(|| match mode {
        "repo" => {
            for rel in repo_files() {
                let full = format!("{repo_root}/{rel}");
                let bytes = fs::read(&full).unwrap_or_else(|e| panic!("read {full}: {e}"));
                let (ok0, g0) = compile_bytes(&bytes, js_syntax::Mode::Script, false, &[]);
                assert!(ok0);
                push_load_line(&mut out, &format!("repo {rel} strict=0"), &g0);
                let (ok1, g1) = compile_bytes(&bytes, js_syntax::Mode::Script, true, &[]);
                assert!(ok1);
                push_load_line(&mut out, &format!("repo {rel} strict=1"), &g1);
            }
        }
        "corpus" => {
            for (idx, c) in corpus_cases().iter().enumerate() {
                let m = if c.mode == 1 {
                    js_syntax::Mode::IndirectEval
                } else {
                    js_syntax::Mode::Script
                };
                let (ok, gsp) = compile_bytes(c.src.as_bytes(), m, c.strict, &[]);
                if !ok {
                    let _ = writeln!(out, "corpus {idx} {} compile-failed", c.name);
                    continue;
                }
                push_load_line(&mut out, &format!("corpus {idx} {}", c.name), &gsp);
            }
            let s_sloppy = extract_site("function f(a, b) { let c = 3; return eval('x'); }", false, 0);
            let (_, d1) = compile_runtime_bytes(&utf8_to_u16("var d = a + b + c; d;"), js_syntax::Mode::DirectEval, false, 0, &s_sloppy);
            push_load_line(&mut out, "corpus extra direct-eval-sloppy", &d1);
            let s_strict = extract_site("function f(a) { 'use strict'; const b = 2; return eval('x'); }", false, 0);
            let (_, d2) = compile_runtime_bytes(&utf8_to_u16("var c = a + b; c;"), js_syntax::Mode::DirectEval, false, 0, &s_strict);
            push_load_line(&mut out, "corpus extra direct-eval-strict", &d2);
            let s_class = extract_site("class D extends B { #p = 1; constructor() { super(); eval('x'); } m() { return eval('y'); } }", false, 0);
            let (_, d3) = compile_runtime_bytes(&utf8_to_u16("this.#p + new.target.name + super.x;"), js_syntax::Mode::DirectEval, false, 0, &s_class);
            push_load_line(&mut out, "corpus extra direct-eval-ctor", &d3);
            let s_with = extract_site("function f(o) { with (o) { return eval('x'); } }", false, 0);
            let (_, d4) = compile_runtime_bytes(&utf8_to_u16("x = y + 1; delete z;"), js_syntax::Mode::DirectEval, false, 0, &s_with);
            push_load_line(&mut out, "corpus extra direct-eval-with", &d4);
            let (_, dd1) = compile_runtime_bytes(&utf8_to_u16("function anonymous(a, b = 1\n) {\nreturn a + b;\n}"), js_syntax::Mode::DynamicFunction, false, 29, &[]);
            push_load_line(&mut out, "corpus extra dynamic-fn-ok", &dd1);
        }
        "edges" => {
            push_load_line(&mut out, "edge empty", &[]);
            push_load_line(&mut out, "edge bad-magic", b"BAD!\x00\x00\x00\x00");
            // Construct a deep-stack expression (> 256 depth) to exercise deep_depths sorting.
            let mut deep_src = String::from("0");
            for _ in 0..270 {
                deep_src.push_str(" + (1");
            }
            deep_src.push_str(" + 2");
            for _ in 0..270 {
                deep_src.push(')');
            }
            let (ok_d, g_d) = compile_bytes(deep_src.as_bytes(), js_syntax::Mode::Script, false, &[]);
            if ok_d {
                push_load_line(&mut out, "edge deep-stack", &g_d);
            } else {
                let _ = writeln!(out, "edge deep-stack compile-failed");
            }
        }
        "bench" => {
            let rt_bytes = fs::read(format!("{repo_root}/src/js_runtime.js")).expect("js_runtime.js");
            let (ok_rt, rt_gsp) = compile_bytes(&rt_bytes, js_syntax::Mode::Script, false, &[]);
            assert!(ok_rt);
            let mut corpus_gsps = Vec::new();
            for c in corpus_cases() {
                let m = if c.mode == 1 { js_syntax::Mode::IndirectEval } else { js_syntax::Mode::Script };
                let (ok, gsp) = compile_bytes(c.src.as_bytes(), m, c.strict, &[]);
                if ok {
                    corpus_gsps.push(gsp);
                }
            }

            let mut w = source_vm::Code::default();
            assert!(source_vm::load_bytes(&mut w, &rt_gsp));

            let mut rt_times = Vec::new();
            let mut rt_sum = 0u64;
            for _ in 0..5 {
                let t0 = Instant::now();
                let mut h = 0u64;
                for _ in 0..5 {
                    let mut code = source_vm::Code::default();
                    assert!(source_vm::load_bytes(&mut code, &rt_gsp));
                    h = (h ^ hash_code(&code)).wrapping_mul(FNV_PRIME);
                }
                rt_times.push(t0.elapsed().as_nanos() as u64);
                rt_sum = h;
            }
            rt_times.sort();
            let _ = writeln!(out, "bench bbp-code-load-runtime ms={:.3} checksum={rt_sum}", rt_times[2] as f64 / 1_000_000.0);

            let mut corp_times = Vec::new();
            let mut corp_sum = 0u64;
            for _ in 0..5 {
                let t0 = Instant::now();
                let mut h = 0u64;
                for _ in 0..20 {
                    for g in &corpus_gsps {
                        let mut code = source_vm::Code::default();
                        assert!(source_vm::load_bytes(&mut code, g));
                        h = (h ^ (code.ins.len() as u64) ^ (code.spans.len() as u64)).wrapping_mul(FNV_PRIME);
                    }
                }
                corp_times.push(t0.elapsed().as_nanos() as u64);
                corp_sum = h;
            }
            corp_times.sort();
            let _ = writeln!(out, "bench bbp-code-load-corpus ms={:.3} checksum={corp_sum}", corp_times[2] as f64 / 1_000_000.0);
        }
        other => {
            eprintln!("unknown mode: {other}");
            std::process::exit(2);
        }
    });
    io::stdout().write_all(&out).expect("write stdout");
}
