// Emitted from crates/big-boy-pants-js/src/runtime_compile.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub fn start_indirect_eval(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value], base: i64) {
    
    let mut x: crate::value::Value = crate::realm::arg(args, 0i64);
    if !(crate::value::is_string(x)) {
        (job.operands).truncate_checked((base) as usize);
        (job.operands).push(x);
        return;
    }
    let mut units: bbp_rt::ArenaVec<u16> = crate::source_vm::utf16(&*(job.heap), x);
    let mut root: i64 = { let _a0 = crate::js_syntax::Mode::IndirectEval; compile_code(job, b"eval" as &[u8], &(units)[..], _a0, false, 0i64, &[]) };
    if (root < 0i64) {
        return;
    }
    let mut entry: crate::value::Value = { let _a1 = crate::value::js_undefined(); crate::source_vm::closure(job.heap, root, &[], _a1) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if { let _a2 = job.heap.global; let _a3 = crate::value::js_undefined(); crate::source_vm::push_frame(job, entry, _a2, &[], false, base, _a3) } {
        (job.operands).truncate_checked((base) as usize);
    }
}

pub fn compile_code(job: &mut crate::source_vm::Job<'_>, what: &[u8], units: &[u16], mut mode: crate::js_syntax::Mode, strict: bool, parameter_units: i64, site: &[u8]) -> i64 {
    if !job.can_write_code {
        return runtime_unsupported(job, what, b"the job's code is not writable here" as &[u8]);
    }
    if !({ let _a0 = (((units).len() as i64)).wrapping_add(1i64); crate::source_vm::charge(job.heap, _a0) }) {
        return -1i64;
    }
    let mut out: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    let (mut compiled, mut refused) = crate::js_lower::compile_runtime(&mut out, units, mode, strict, parameter_units, site);
    if refused {
        return runtime_unsupported(job, what, &(out)[..]);
    }
    if !(compiled) {
        (job.detail).clear();
        if !(crate::source_vm::append_utf8(&mut job.detail, &(out)[..])) {
            for &c in (b"invalid source" as &[u8])[..].iter() {
                (job.detail).push(((c) as u16));
            }
        }
        job.heap.fault = crate::source_vm::Fault::SyntaxError;
        return -1i64;
    }
    let mut part: crate::source_vm::Code = crate::source_vm::Code { source_bytes: bbp_rt::ArenaVec::new(), functions: bbp_rt::ArenaVec::new(), constants: bbp_rt::ArenaVec::new(), children: bbp_rt::ArenaVec::new(), units: bbp_rt::ArenaVec::new(), strings: bbp_rt::ArenaVec::new(), valid: false, error: crate::vm::LoadError::None, error_pc: -1i64, ins: bbp_rt::ArenaVec::new(), decoded: 0i64, depths: bbp_rt::ArenaVec::new(), deep_depths: bbp_rt::ArenaVec::new(), spans: bbp_rt::ArenaVec::new(), span_meta: bbp_rt::ArenaVec::new(), image: bbp_rt::ArenaVec::new(), cold: bbp_rt::ArenaVec::new(), aot_enabled: false, heights: bbp_rt::ArenaVec::new(), sites: bbp_rt::ArenaVec::new(), site_sources: bbp_rt::ArenaVec::new(), site_records: bbp_rt::ArenaVec::new(), patterns: bbp_rt::ArenaVec::new(), pattern_ops: bbp_rt::ArenaVec::new(), };
    if !(crate::source_vm::load_bytes(&mut part, &(out)[..])) {
        let mut why: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
        { let _out = &mut (why); bbp_rt::fmt_write(_out, &(b"the run-time compiler's image fails its flow check (" as &[u8])); bbp_rt::fmt_write(_out, &(part.error)); bbp_rt::fmt_write(_out, &(b")" as &[u8])); };
        return runtime_unsupported(job, what, &(why)[..]);
    }
    let mut rows: i64 = (((part.ins).len() as i64)).wrapping_add(((part.pattern_ops).len() as i64));
    if (rows > (job.heap.limits.code).wrapping_sub(job.compiled_ops)) {
        job.heap.fault = crate::source_vm::Fault::MemoryLimit;
        return -1i64;
    }
    if ((((part.functions).len() as i64) > (1048576i64).wrapping_sub(((job.heap.code.functions).len() as i64))) || (((part.source_bytes).len() as i64) > (67108864i64).wrapping_sub(((job.heap.code.source_bytes).len() as i64)))) {
        job.heap.fault = crate::source_vm::Fault::MemoryLimit;
        return -1i64;
    }
    if (((((part.sites).len() as i64) > (67108864i64).wrapping_sub(((job.heap.code.sites).len() as i64))) || (((part.site_sources).len() as i64) > (67108864i64).wrapping_sub(((job.heap.code.site_sources).len() as i64)))) || (((part.site_records).len() as i64) > (67108864i64).wrapping_sub(((job.heap.code.site_records).len() as i64)))) {
        job.heap.fault = crate::source_vm::Fault::MemoryLimit;
        return -1i64;
    }
    if (((((part.patterns).len() as i64) > (67108864i64).wrapping_sub(((job.heap.code.patterns).len() as i64))) || (((part.pattern_ops).len() as i64) > (67108864i64).wrapping_sub(((job.heap.code.pattern_ops).len() as i64)))) || (((part.units).len() as i64) > (67108864i64).wrapping_sub(((job.heap.code.units).len() as i64)))) {
        job.heap.fault = crate::source_vm::Fault::MemoryLimit;
        return -1i64;
    }
    if !(crate::source_vm::charge(job.heap, rows)) {
        return -1i64;
    }
    if (((job.heap.constants).len() as i64) != ((job.heap.code.constants).len() as i64)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return -1i64;
    }
    let mut first: i64 = ((job.heap.code.constants).len() as i64);
    let mut root: i64 = crate::source_vm::append_code(&mut job.heap.code, &part);
    let end_consts = (job.heap.code.constants).len();
    for ci in (first as usize)..end_consts {
        let c = job.heap.code.constants[ci];
        let mut value: crate::value::Value = crate::bigint::install_constant(job.heap, c);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return -1i64;
        }
        { let _a1: [crate::value::Value; 1] = [value]; crate::source_vm::add_constants(job.heap, &_a1[..]) };
    }
    { let _ix2 = (root) as usize; let _rhs3 = (mode != crate::js_syntax::Mode::DynamicFunction); job.heap.code.functions[_ix2].eval = _rhs3; }
    job.compiled_ops = (job.compiled_ops).wrapping_add(rows);
    return root;
}

pub fn runtime_unsupported(job: &mut crate::source_vm::Job<'_>, what: &[u8], why: &[u8]) -> i64 {
    (job.detail).clear();
    for &c in (what)[..].iter() {
        (job.detail).push(((c) as u16));
    }
    (job.detail).push(58u16);
    (job.detail).push(32u16);
    if !(crate::source_vm::append_utf8(&mut job.detail, why)) {
        for &c in (b"an undecodable reason" as &[u8])[..].iter() {
            (job.detail).push(((c) as u16));
        }
    }
    if (job.heap.fault == crate::source_vm::Fault::None) {
        job.heap.fault = crate::source_vm::Fault::UnsupportedOperand;
    }
    return -1i64;
}

pub fn start_dynamic_function(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value], base: i64, mut new_target: crate::value::Value) {
    
    let mut copied: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    (copied).append_slice(&(args)[..]);
    (job.operands).truncate_checked((base) as usize);
    if ((((job.frames).len() as i64) >= job.heap.limits.frames) || (((copied).len() as i64) > ((job.heap.limits.stack).wrapping_sub(((job.locals).len() as i64))).wrapping_sub(((job.operands).len() as i64)))) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::js_undefined(), receiver: new_target, argument_count: ((copied).len() as i64), input: crate::value::js_undefined(), output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::DynamicFunction, }; (job.frames).push(_pv0) };
    for &v in (copied)[..].iter() {
        (job.operands).push(v);
    }
    { let _a1 = bbp_rt::idx_nobc(&(job.frames)[..], ((((job.frames).len() as i64)).wrapping_sub(1i64)) as usize); dynamic_function_step(job, _a1) };
}

pub fn dynamic_function_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    let mut base: i64 = frame.operand_base;
    let mut n: i64 = frame.argument_count;
    if (frame.pc == 1i64) {
        let mut p: crate::value::Value = (job.operands).pop_checked();
        if !(crate::source_vm::valid(job.heap, p)) {
            return;
        }
        if ((((job.operands).len() as i64) != (base).wrapping_add(n)) || !(crate::value::is_object(frame.output))) {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return;
        }
        if crate::value::is_object(p) {
            { let _a0 = ((crate::value::id(frame.output)) as i64); let _a1 = crate::source_vm::compact_link(p); crate::source_vm::set_parent(job.heap, _a0, _a1) };
        }
        { let _a2 = frame.output; crate::source_vm::finish_native(job, frame, _a2) };
        return;
    }
    if ((((frame.pc != 0i64) || (((job.operands).len() as i64) != (base).wrapping_add(n))) || (frame.index < 0i64)) || (frame.index > n)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    for i in (frame.index)..(n) {
        let mut v: crate::value::Value = { let _a3 = job.operands[((base).wrapping_add(i)) as usize]; crate::source_vm::form_value(job.heap, _a3) };
        if crate::value::is_string(v) {
            { let _ix4 = ((base).wrapping_add(i)) as usize; let _rhs5 = v; job.operands[_ix4] = _rhs5; }
            continue;
        }
        if crate::value::is_object(v) {
            if !(crate::source_vm::convertible(&*(job.heap), v)) {
                { let _a6 = crate::realm::Builtin::Function; crate::realm::unsupported_step(job, _a6, b"ToString of a light-cljs runtime value" as &[u8]) };
                return;
            }
            job.frames[(at) as usize].index = i;
            { let _a7 = crate::source_vm::Hint::String; let _a8 = (n).wrapping_sub(i); crate::source_vm::start_convert(job, _a7, true, 1i64, _a8) };
            return;
        }
        let mut s: crate::value::Value = crate::source_vm::to_string(job.heap, v);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            if ((job.heap.fault == crate::source_vm::Fault::TypeError) && (((job.detail).len() as i64) == 0i64)) {
                for &c in (b"Cannot convert a Symbol value to a string" as &[u8])[..].iter() {
                    (job.detail).push(((c) as u16));
                }
            }
            return;
        }
        { let _ix9 = ((base).wrapping_add(i)) as usize; let _rhs10 = s; job.operands[_ix9] = _rhs10; }
    }
    let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    for &c in (b"function anonymous(" as &[u8])[..].iter() {
        (units).push(((c) as u16));
    }
    for i in (0i64)..((n).wrapping_sub(1i64)) {
        if (i > 0i64) {
            (units).push(44u16);
        }
        { let _a11 = job.operands[((base).wrapping_add(i)) as usize]; crate::source_vm::append_utf16(&*(job.heap), _a11, &mut units) };
    }
    for &c in (b"\n)" as &[u8])[..].iter() {
        (units).push(((c) as u16));
    }
    let mut parameter_units: i64 = ((units).len() as i64);
    for &c in (b" {\n" as &[u8])[..].iter() {
        (units).push(((c) as u16));
    }
    if (n > 0i64) {
        { let _a12 = job.operands[(((base).wrapping_add(n)).wrapping_sub(1i64)) as usize]; crate::source_vm::append_utf16(&*(job.heap), _a12, &mut units) };
    }
    for &c in (b"\n}" as &[u8])[..].iter() {
        (units).push(((c) as u16));
    }
    let mut root: i64 = { let _a13 = crate::js_syntax::Mode::DynamicFunction; compile_code(job, b"Function" as &[u8], &(units)[..], _a13, false, parameter_units, &[]) };
    if (root < 0i64) {
        return;
    }
    let mut f: crate::value::Value = { let _a14 = crate::value::js_undefined(); crate::source_vm::closure(job.heap, root, &[], _a14) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if crate::value::is_object(frame.receiver) {
        let (mut proto, mut getter) = { let _a15 = frame.receiver; crate::source_vm::closure_prototype(job, _a15) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if crate::value::is_object(getter) {
            job.frames[(at) as usize].output = f;
            job.frames[(at) as usize].pc = 1i64;
            { let _a16 = frame.receiver; crate::function_calls::call_accessor(job, getter, _a16, &[]) };
            return;
        }
        if crate::value::is_object(proto) {
            { let _a17 = ((crate::value::id(f)) as i64); let _a18 = crate::source_vm::compact_link(proto); crate::source_vm::set_parent(job.heap, _a17, _a18) };
        }
    }
    crate::source_vm::finish_native(job, frame, f);
}

pub fn compile_pattern(job: &mut crate::source_vm::Job<'_>, mut pattern: crate::value::Value, mut flags: crate::value::Value) -> i64 {
    if !job.can_write_code {
        return runtime_unsupported(job, b"RegExp" as &[u8], b"the job's code is not writable here" as &[u8]);
    }
    let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    crate::source_vm::append_utf16(&*(job.heap), flags, &mut units);
    let mut flag_units: i64 = ((units).len() as i64);
    crate::source_vm::append_utf16(&*(job.heap), pattern, &mut units);
    return compile_units(job, &mut units, flag_units);
}

pub fn compile_units(job: &mut crate::source_vm::Job<'_>, units: &mut bbp_rt::ArenaVec<u16>, flag_units: i64) -> i64 {
    if !job.can_write_code {
        return runtime_unsupported(job, b"RegExp" as &[u8], b"the job's code is not writable here" as &[u8]);
    }
    if !({ let _a0 = (((units).len() as i64)).wrapping_add(1i64); crate::source_vm::charge(job.heap, _a0) }) {
        return -1i64;
    }
    let mut cache: i64 = if job.inline_calls {
        pattern_slot(job.heap, &((*units))[..], flag_units)
    } else { -1i64 };
    if ((cache >= 0i64) && (job.heap.pattern_cache[(cache) as usize].row != 0u32)) {
        return (((job.heap.pattern_cache[(cache) as usize].row).wrapping_sub(1u32)) as i64);
    }
    let mut allowance: i64 = crate::gs_std_std::min__i64(crate::regexp_parse::max_compile_steps(), (job.heap.limits.work).wrapping_sub(job.heap.work));
    let mut out: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    let mut spent: i64 = crate::regexp_compile::compile_runtime_budgeted(&mut out, &(units)[(flag_units) as usize..], &(units)[..(flag_units) as usize], allowance);
    let mut pl: crate::program::PatternLayout = crate::program::pattern_layout(&(out)[..], 0i64);
    let mut failure: crate::program::Error = crate::program::validate_patterns(&(out)[..], pl, 0i64, false);
    if (failure != crate::program::Error::None) {
        let mut why: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
        { let _out = &mut (why); bbp_rt::fmt_write(_out, &(b"the run-time compiler's pattern fails validation (" as &[u8])); bbp_rt::fmt_write(_out, &(failure)); bbp_rt::fmt_write(_out, &(b")" as &[u8])); };
        return runtime_unsupported(job, b"RegExp" as &[u8], &(why)[..]);
    }
    let mut p: crate::program::Pattern = crate::program::pattern_at(&(out)[..], pl, 0i64);
    if (((p.failure == 2u8) && (spent > allowance)) && (allowance < crate::regexp_parse::max_compile_steps())) {
        job.heap.fault = crate::source_vm::Fault::WorkLimit;
        return -1i64;
    }
    if !({ let _a1 = crate::gs_std_std::min__i64(spent, allowance); crate::source_vm::charge(job.heap, _a1) }) {
        return -1i64;
    }
    let mut rows: i64 = ((((p.instructions).wrapping_add(p.members)).wrapping_add(p.names)) as i64);
    if (p.failure != 0u8) {
        (job.detail).clear();
        if (p.failure == 3u8) {
            for &c in (b"RegExp: " as &[u8])[..].iter() {
                (job.detail).push(((c) as u16));
            }
        }
        for i in 0u32..(p.unit_count) {
            { let _pv2 = (({ let _a3 = pl.units; crate::program::unit(&(out)[..], _a3, ((i) as i64)) }) as u16); (job.detail).push(_pv2) };
        }
        job.heap.fault = if (p.failure == 1u8) {
            crate::source_vm::Fault::SyntaxError
        } else if (p.failure == 2u8) {
            crate::source_vm::Fault::RangeError
        } else { crate::source_vm::Fault::UnsupportedOperand };
        return -1i64;
    }
    if ((((rows > (job.heap.limits.code).wrapping_sub(job.compiled_ops)) || (rows > (67108864i64).wrapping_sub(((job.heap.code.pattern_ops).len() as i64)))) || (((job.heap.code.patterns).len() as i64) >= 67108864i64)) || (((p.unit_count) as i64) > (67108864i64).wrapping_sub(((job.heap.code.units).len() as i64)))) {
        job.heap.fault = crate::source_vm::Fault::MemoryLimit;
        return -1i64;
    }
    if !(crate::source_vm::charge(job.heap, rows)) {
        return -1i64;
    }
    let mut start: i64 = ((job.heap.code.pattern_ops).len() as i64);
    let mut text: i64 = ((job.heap.code.units).len() as i64);
    for i in 0i64..(rows) {
        { let _pv4 = crate::program::pattern_op(&(out)[..], pl, i); (job.heap.code.pattern_ops).push(_pv4) };
    }
    for i in 0u32..(p.unit_count) {
        { let _pv5 = (({ let _a6 = pl.units; crate::program::unit(&(out)[..], _a6, ((i) as i64)) }) as u16); (job.heap.code.units).push(_pv5) };
    }
    p.op = ((((job.heap.code.ins).len() as i64)) as u32);
    p.literal = false;
    p.start = ((start) as u32);
    p.units = ((text) as u32);
    (job.heap.code.patterns).push(p);
    if (cache >= 0i64) {
        { let _ix7 = (cache) as usize; let _rhs8 = crate::source_vm::PatternSite { row: ((((job.heap.code.patterns).len() as i64)) as u32), flags: ((flag_units) as u32), offset: ((((job.heap.pattern_chars).len() as i64)) as u32), length: ((((units).len() as i64)) as u32), }; job.heap.pattern_cache[_ix7] = _rhs8; }
        (job.heap.pattern_chars).append_slice(&(&(units)[..])[..]);
    }
    job.compiled_ops = (job.compiled_ops).wrapping_add(rows);
    return (((job.heap.code.patterns).len() as i64)).wrapping_sub(1i64);
}

pub fn pattern_slot(heap: &mut crate::source_vm::Heap, units: &[u16], flags: i64) -> i64 {
    if (((units).len() as i64) > 16384i64) {
        return -1i64;
    }
    if (((heap.pattern_cache).len() as i64) == 0i64) {
        { let _rn0 = (2048i64) as usize; let _rv1 = crate::source_vm::PatternSite { row: 0u32, flags: 0u32, offset: 0u32, length: 0u32, }; (heap.pattern_cache).resize_with_val(_rn0, _rv1) };
    }
    let mut h: u32 = (2166136261u32 ^ ((flags) as u32));
    for &u in (units)[..].iter() {
        h = ((h ^ ((u) as u32))).wrapping_mul(16777619u32);
    }
    let mut at: i64 = (((h) as i64) & (((heap.pattern_cache).len() as i64)).wrapping_sub(1i64));
    for _ in 0i64..(16i64) {
        let mut key: crate::source_vm::PatternSite = heap.pattern_cache[(at) as usize];
        if (key.row == 0u32) {
            return if ((((heap.pattern_chars).len() as i64)).wrapping_add(((units).len() as i64)) <= 262144i64) {
                at
            } else { -1i64 };
        }
        if (((((key.flags) as i64) == flags) && (((key.length) as i64) == ((units).len() as i64))) && (&(&(heap.pattern_chars)[(key.offset) as usize..((key.offset).wrapping_add(key.length)) as usize])[..] == &(units)[..])) {
            return at;
        }
        at = ((at).wrapping_add(1i64) & (((heap.pattern_cache).len() as i64)).wrapping_sub(1i64));
    }
    return -1i64;
}

pub fn start_direct_eval(job: &mut crate::source_vm::Job<'_>, top: i64, at: i64, argc: i64, method: bool) {
    
    let mut base: i64 = ((((job.operands).len() as i64)).wrapping_sub(argc)).wrapping_sub(if method {
        2i64
    } else { 1i64 });
    let mut x: crate::value::Value = if (argc > 0i64) {
        job.operands[((((job.operands).len() as i64)).wrapping_sub(argc)) as usize]
    } else { crate::value::js_undefined() };
    if !(crate::value::is_string(x)) {
        (job.operands).truncate_checked((base) as usize);
        (job.operands).push(x);
        return;
    }
    let mut row: i64 = crate::source_vm::site_at(&job.heap.code, at);
    if (row < 0i64) {
        runtime_unsupported(job, b"eval" as &[u8], b"the direct-eval call has no site record" as &[u8]);
        return;
    }
    let mut site: crate::source_vm::Site = job.heap.code.sites[(row) as usize];
    let mut frame: crate::source_vm::Frame = job.frames[(top) as usize];
    let mut captures: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    let src_end = (site.sources).wrapping_add(site.count) as usize;
    for si in (site.sources as usize)..src_end {
        let source = job.heap.code.site_sources[si];
        let mut kind: i64 = ((source.kind) as i64);
        if (kind == 0i64) {
            if (source.index >= job.heap.code.functions[(frame.function) as usize].locals) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return;
            }
            { let _pv0 = job.locals[((frame.local_base).wrapping_add(((source.index) as i64))) as usize]; (captures).push(_pv0) };
        } else if (kind == 1i64) {
            let mut callee: crate::value::Value = frame.callee;
            if ((!(crate::value::is_object(callee)) || ({ let _a1 = ((crate::value::id(callee)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.kind != 2i8)) || (source.index >= { let _a2 = ((crate::value::id(callee)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.count)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return;
            }
            { let _pv3 = { let _a4 = ((({ let _a5 = ((crate::value::id(callee)) as i64); crate::source_vm::node(&*(job.heap), _a5) }.start).wrapping_add(source.index)) as i64); crate::source_vm::slot(&*(job.heap), _a4) }; (captures).push(_pv3) };
        } else if (kind == 2i64) {
            { let _pv6 = frame.callee; (captures).push(_pv6) };
        } else if (kind == 3i64) {
            let mut receiver: crate::value::Value = frame.receiver;
            if (!(job.heap.code.functions[(frame.function) as usize].strict) && !(crate::value::is_object(receiver))) {
                receiver = if (crate::value::is_null(receiver) || crate::value::is_undefined(receiver)) {
                    job.heap.global
                } else { crate::realm::to_object(job, receiver) };
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    return;
                }
                job.frames[(top) as usize].receiver = receiver;
            }
            (captures).push(receiver);
        } else if (kind == 4i64) {
            { let _pv7 = job.heap.global; (captures).push(_pv7) };
        } else if (kind == 5i64) {
            { let _pv8 = frame.input; (captures).push(_pv8) };
        } else {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return;
        }
    }
    let mut record: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    (record).append_slice(&(&(job.heap.code.site_records)[(site.record) as usize..((site.record).wrapping_add(site.length)) as usize])[..]);
    let mut units: bbp_rt::ArenaVec<u16> = crate::source_vm::utf16(&*(job.heap), x);
    let mut root: i64 = { let _a9 = crate::js_syntax::Mode::DirectEval; compile_code(job, b"eval" as &[u8], &(units)[..], _a9, false, 0i64, &(record)[..]) };
    if (root < 0i64) {
        return;
    }
    if (((job.heap.code.functions[(root) as usize].captures) as i64) != ((captures).len() as i64)) {
        runtime_unsupported(job, b"eval" as &[u8], b"the compiled eval code's captures differ from its site's sources" as &[u8]);
        return;
    }
    let mut entry: crate::value::Value = { let _a10 = crate::value::js_undefined(); crate::source_vm::closure(job.heap, root, &(captures)[..], _a10) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if { let _a11 = crate::value::js_undefined(); let _a12 = crate::value::js_undefined(); crate::source_vm::push_frame(job, entry, _a11, &[], false, base, _a12) } {
        (job.operands).truncate_checked((base) as usize);
    }
}

