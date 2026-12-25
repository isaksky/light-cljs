// Differential oracle for Stage 7J: end-to-end JS compile -> load -> execute
// comparing pure-Blood `bbp.vm.eval_core` directly against Rust `bbp-vm`.
use bbp_host::IsolateArena;
use bbp_host::bbp_rt::ArenaVec;
use bbp_host::bbp_vm::{
    compiler_atom, compiler_chunks, compiler_comparison, compiler_dispatch, compiler_fields,
    compiler_folds, compiler_hash, compiler_intrinsics, compiler_reduce, compiler_registry,
    compiler_trie, compiler_values, compiler_vector, descriptor_export, descriptor_import,
    js_lexer, js_lower, js_syntax, number_text, program, reclaim, source_vm, value, vm,
};
use std::io::{self, Write};
use std::time::Instant;

fn make_heap(code: source_vm::Code) -> source_vm::Heap {
    let h = value::js_hole();
    let fp = || compiler_fields::FieldPosition { name: h, shape: 0, offset: -1 };
    let pf = || compiler_fields::PrototypeField { owner: h, method: h, shape: 0, offset: 0, receiver_shape: 0 };
    source_vm::Heap {
        omitted: 0,
        fills: ArenaVec::new(),
        filled: ArenaVec::new(),
        clean_object_shape: 0,
        field_cache: ArenaVec::new(),
        resolution: source_vm::ResolutionState::default(),
        demand_sites: ArenaVec::new(),
        name_sites: ArenaVec::new(),
        shape_sites_cache: ArenaVec::new(),
        dictionary_sites: ArenaVec::new(),
        dict_dir: ArenaVec::new(),
        dict_buckets: ArenaVec::new(),
        proto_watch: ArenaVec::new(),
        proto_sites: ArenaVec::new(),
        runtime_kind_cache: ArenaVec::new(),
        direct_export_enabled: false,
        direct_export_valid: false,
        direct_export_plan: descriptor_export::ExportPlan::default(),
        method_sites: ArenaVec::new(),
        lexical_misses: ArenaVec::new(),
        root_sites: ArenaVec::new(),
        transition_cache: ArenaVec::new(),
        initializers: ArenaVec::new(),
        dictionary_revision: 0,
        pattern_cache: ArenaVec::new(),
        pattern_chars: ArenaVec::new(),
        tokens: ArenaVec::new(),
        released: ArenaVec::new(),
        intrinsics: ArenaVec::new(),
        intrinsic_keys: compiler_intrinsics::IntrinsicKeys {
            fields: compiler_fields::CompilerFields {
                on: fp(), builtin: fp(), program: fp(), extended: fp(), names: fp(), info: fp(),
                demand: fp(), slots: fp(), mask: fp(), key: fp(), bit: fp(), brand_add: fp(),
                brand_has: fp(), brand_proto: fp(), global_array: fp(), global_object: fp(),
                global_math: fp(), array_is_array: fp(), array_from: fp(), math_imul: fp(),
                hooks_impl: fp(), hooks_ext: fp(), hooks_pred: fp(), pred_slot: fp(),
                hooks_satisfies: fp(), root_proxy: fp(), reg: fp(), demand_host: fp(),
                proto_slice: fp(), proto_ctor: fp(), proto_push: fp(),
                call: pf(), get: pf(), has: pf(),
            },
            map_cell: compiler_trie::MapCellKeys {
                ctor: h, proto: h, brand: h, parent: h, instance: h, identity: h, shape: 0, nil_key: h,
            },
            walk: compiler_reduce::WalkKeys {
                entry: [h; 2], vector: [h; 2], fixed: [h; 2], fn_call: h, sequence: h, walk: h,
                integer: h, reduced: h, slots: h,
            },
            folds: compiler_folds::FoldKeys {
                mapper: h, filter: h, inc: h, dec: h, identity: h, odd: h, even: h, zero: h,
                positive: h, negative: h, integer: h, numeric: h, fn_name: h, nan: h,
                parse_int: h, parse_float: h,
            },
            comparison: compiler_comparison::ComparisonKeys {
                pair_name: h, path: h, date: h, count_key: h, count_path: h, counted: h, equiv: h,
                sequences: h, sequential_test: h, counted_test: h, satisfies_fn: h, v_count: h,
                a_count: h, m_count: h, seq_key: h, satisfies: h, sets_has: h, uuids: h,
                uuids_has: h, vars: h, vars_has: h, queues: h, queues_has: h, compared: h,
                compared_key: h, named: h, named_key: h,
            },
            trie: compiler_trie::TrieKeys {
                put: h, writer: h, example: h, capacity: h, count: h, bitmap: h, array: h,
                edit: h, dead: h, persistent: h, old: h, entry: h, literal: h, example_entry: h,
                value: h,
            },
            routing_shape: 0,
            paths: compiler_values::ValuePathKeys {
                meta_slot: h, extension: h, meta_key: h, watches: h, method_name: h,
            },
            dispatch: compiler_dispatch::DispatchKeys {
                get_key: h, get_val: h, maps: h, sets: h, maps_has: h, sets_get: h,
                array_lookup: h, hash_lookup: h, array_key: h, hash_key: h, arities: -1,
                resolved: -1, nth: h, count: h, conj: h, from: h, native: h, external: h,
                external_key: h, cell: h, dispatcher: h, size: h, default_name: h, null_name: h,
                bool_name: h, array_name: h,
            },
            vectors: compiler_vector::VectorKeys {
                conj_method: h, hash_seq: h, hash_seq_key: h, indexed: h, flat_set: h,
                array_map: h, hash_map: h, view_rest: h, sub: h, shift: h, root: h,
                vector_seq: h, view_next: h, hash_method: h, hash_test: h, hash_path: h,
                map_hash: h, named_hash: h, vector_hash: h, set_hash: h, impl_: h, builtin_fn: h,
                native_hash: h, caller: h, hash: h, stored: h, implements_key: h, builtin: h,
                number_ctor: h, floor: h, finite: h, safe_integer: h, includes: h, hash_name: h,
                mask_name: h, marker_name: h, arity_two: h, minimum: h, editor: h,
            },
            atoms: compiler_atom::AtomKeys {
                ctor: h, array_map: h, map_proto: h, empty_map: h, loadable: h, hooks: h,
                is_loadable: h, atom_proto: h, key: h, method: h, builtin_fn: h, meta: h,
                validator: h, instance_test: h, builtin: h, slot: h, update: [h; 3],
            },
            hashing: compiler_hash::HashKeys {
                pred: h, slot: h, drop: h, map_test: h, set_test: h, vector_test: h, list_test: h,
                coll_test: h, entry_test: h, chunked_test: h, entry: h, named: h, multi_fns: h,
                multi_has: h, sentinel: h, math: h, imul: h, char_code_at: h, entry_kind: h,
                protocol_name: h, native: h, kinds: h, marker: h,
            },
            cells: compiler_intrinsics::CellKeys {
                indexed_seq: h, indexed_class: h, lazy_fn: h, sequence: h, chunk: h, state: h,
                atom_state: h, record: h, view: h, indexed: h, cell: h, i: h, vec: h, base: h,
                chunked: h,
            },
            registry: compiler_registry::RegistryKeys {
                names: h, reg: h, demand: h, ctor: h, array: h, is_array: h, object_type: h, at: h,
                unit: h, bundle: h, once: h, state: h, ready: h, root_proxy: h, overlay: h,
                products: h, group: h, order: h, frontier: h, cursor: h, reads: h, epoch: h,
                result: h,
            },
            chunks: compiler_chunks::ChunkKeys {
                chunk_type: h, cons_type: h, chunk_class: h, cons_class: h, comparisons: h,
                count: h, nth: h, drop: h, first: h, rest: h, next: h, sum: h, difference: h,
                product: h, quotient: h, off: h, end: h, step: h, hash: h, chunk: h, more: h,
                seq_key: h, next_key: h, first_key: h, rest_key: h, nth_key: h, count_key: h,
                drop_key: h,
            },
            imports: descriptor_import::ImportKeys {
                pop: h, set_method: h, environment: h, character: h, set_tag: h, regex: h,
                instant: h, uuid: h, queue: h, js_array: h, js_object: h, slash: h, slice: h,
                generated: h, symbol: h, vector: h, list: h, empty: h,
            },
            descriptors: descriptor_export::DescriptorKeys {
                nil: h, boolean_tag: h, number_tag: h, string_tag: h, vector: h, list: h, cons: h,
                map: h, tail: h, first: h, rest: h, length: h, push: h, remove: h, next: h,
                object_ctor: h, same: h, active: h, peak: h, maximum: h, filter: h, weak_set: h,
                entry: h, item: h, hash: h,
            },
            sequences: compiler_intrinsics::SequenceKeys {
                lazy_cell: h, cons_cell: h, seq_protocol: h, seq_key: h, first_key: h, rest_key: h,
                next_key: h, hooks: h, program_method: h, extended: h, index: h, empty: h,
                self_seq: h, cell_seq: h, empty_seq: h, view_seq: h, cell_first: h, empty_first: h,
                view_first: h, list_rest: h, cell_rest: h, empty_rest: h, list_next: h, empty_next: h,
            },
            equiv_key: h, callable_values: h, identifier: h, name: h, keyword: h, symbol: h,
            meta: h, brand: h, brand_has: h, brand_add: h, brand_id: h, parent: h, instance_proto: h,
            add: h, prototype_name: h, lookup_key: h, example2: h, example3: h, type_slot: -1,
            name_slot: -1, array2: h, array3: h, slot_first: h, op_paths: h, get_path: h,
            no_branch: h, method_names: h, field_index: h, members: h, call_key: h, on: h, key: h,
            bit: h, table: h, keywords: h, owned: h, kind: h, fqn: h, spelling: h, count: h,
            array: h, cell: h, get: h, has: h, extended: h, info: h, mask: h, demand: h, slots: h,
            iequiv: h, equiv: h, keyword_equiv: h, symbol_equiv: h,
        },
        buffer_end: 0,
        buffer_data: ArenaVec::new(),
        code,
        identity: 0,
        limits: source_vm::Limits {
            nodes: 100000, values: 1048576, units: 1048576, properties: 1048576,
            work: 4611686018427387904, steps: 4611686018427387904, frames: 10000,
            stack: 1048576, shapes: 1048576, conts: 1048576, code: 1048576, buffer_bytes: 67108864,
        },
        extras: ArenaVec::new(),
        nodes: ArenaVec::new(),
        values: ArenaVec::new(),
        properties: ArenaVec::new(),
        shapes: ArenaVec::new(),
        accessors: ArenaVec::new(),
        keys: ArenaVec::new(),
        interned: 0,
        image_written: false,
        units: ArenaVec::new(),
        latin1: ArenaVec::new(),
        strings: ArenaVec::new(),
        constants: ArenaVec::new(),
        work: 0,
        source_bytes: ArenaVec::new(),
        source_ranges: ArenaVec::new(),
        locations: ArenaVec::new(),
        property_rows: 0,
        image: source_vm::Tops {
            omitted: 0, nodes: 0, values: 0, properties: 0, units: 0, strings: 0,
            latin1: 0, shapes: 0, accessors: 0, conts: 0,
        },
        conts: ArenaVec::new(),
        pending: value::js_undefined(),
        proxy_method: -1,
        proxy_at: value::js_undefined(),
        proxy_key: value::js_undefined(),
        fault: source_vm::Fault::None,
        global: value::js_undefined(),
        call_method: value::js_undefined(),
        boot_count: 0,
        initializer_count: 0,
        producer_count: 0,
        live_jobs: 0,
        slack: reclaim::Slack {
            nodes: 0, values: 0, properties: 0, units: 0, strings: 0, shapes: 0, conts: 0,
        },
        reclaim: false,
        reclaims: 0,
        rehashes: 0,
        latin1_spare: 0,
        registry: value::js_null(),
        random: 0,
    }
}

fn compile_gsp(src: &str) -> Vec<u8> {
    let mut p = js_syntax::Tree {
        external: ArenaVec::new(),
        site: ArenaVec::new(),
        parameter_end: 0,
        source: ArenaVec::new(),
        cur: js_lexer::Token {
            kind: js_lexer::Lexeme::End, start: 0, end: 0,
            newline: false, escaped: false, external: false,
        },
        previous: 0, root: 0, message: ArenaVec::new(), error_at: 0, refused: false,
        nodes: ArenaVec::new(), scopes: ArenaVec::new(), bindings: ArenaVec::new(),
        functions: ArenaVec::new(), captures: ArenaVec::new(),
        depth: 0, in_function: false, context: 0, no_in: false,
        mode: js_syntax::Mode::Script, inherited_strict: false,
    };
    let mut out = ArenaVec::new();
    let ok = js_lower::compile(&mut p, src.as_bytes(), &mut out);
    assert!(ok, "compile failed for: {src}");
    out[..].to_vec()
}

fn fmt_val(heap: &source_vm::Heap, v: value::Value) -> String {
    if value::is_undefined(v) { return "undefined".to_owned(); }
    if value::is_null(v) { return "null".to_owned(); }
    if value::is_bool(v) {
        return if value::flag(v) { "boolean:true" } else { "boolean:false" }.to_owned();
    }
    if value::is_number(v) {
        let n = value::num(v);
        if n.is_nan() { return "number:NaN".to_owned(); }
        if n == 0.0 && (n.to_bits() >> 63) == 1 { return "number:-0".to_owned(); }
        let mut buf = ArenaVec::new();
        number_text::append_decimal(&mut buf, n);
        return format!("number:{}", String::from_utf8_lossy(&buf[..]));
    }
    if value::is_string(v) {
        let len = source_vm::str_len(heap, v);
        let mut parts = Vec::with_capacity(len as usize);
        for i in 0..len {
            parts.push(source_vm::unit(heap, v, i).to_string());
        }
        return format!("utf16:[{}]", parts.join(","));
    }
    if value::is_object(v) { return "object".to_owned(); }
    "other".to_owned()
}

fn eval_one(src: &str) -> (String, String, f64) {
    let gsp = compile_gsp(src);
    let mut image = program::Image { bytes: ArenaVec::new(), valid: false };
    assert!(program::install(&mut image, &gsp) == program::Error::None);
    let mut code = source_vm::Code::default();
    assert!(source_vm::load(&mut code, &image));
    let mut heap = make_heap(code);
    assert!(source_vm::initialize(&mut heap));
    let entry = source_vm::closure(&mut heap, 0, &[], value::js_undefined());
    let mut job = source_vm::Job {
        heap: &mut heap,
        frames: ArenaVec::new(), locals: ArenaVec::new(), operands: ArenaVec::new(),
        writes: ArenaVec::new(), status: vm::Status::Ready, result: value::js_undefined(),
        handlers: ArenaVec::new(), fault: source_vm::Fault::None, fault_pc: -1,
        fault_function: -1, fault_opcode: -1, thrown: false, lexicals: value::js_undefined(),
        steps: 0, claimed: false, registered: false, effects_enabled: false,
        effect_pending: false, effect_kind: -1, helpers_enabled: false, protected_nodes: 0,
        owned_nodes: 0, foreign: ArenaVec::new(), root_receiver: value::js_undefined(),
        gensym_prefix: ArenaVec::new(), gensym_next: 0, gensym_log: ArenaVec::new(),
        cancelling: false, detail: ArenaVec::new(), effect_args: [value::js_undefined(); 8],
        effect_count: 0,
        effect_frame: source_vm::Frame {
            function: -1, pc: -1, local_base: 0, operand_base: 0,
            callee: value::js_undefined(), receiver: value::js_undefined(), argument_count: 0,
            input: value::js_undefined(), output: value::js_undefined(), index: 0,
            native: source_vm::Native::None,
        },
        cell_rows: ArenaVec::new(), cell_holder: 0, claims: 0, can_write_code: true,
        compiled_ops: 0, queue: ArenaVec::new(), queue_head: 0, draining: false,
        defer_jobs: false, entry: value::js_undefined(), rejections: ArenaVec::new(),
        rejection_head: 0, rejection_observer: value::js_undefined(), inline_calls: false,
        floor: source_vm::Tops {
            omitted: 0, nodes: 0, values: 0, properties: 0, units: 0, strings: 0,
            latin1: 0, shapes: 0, accessors: 0, conts: 0,
        },
        reclaimable: false, pack_arrays: false, logged_values: false,
        templates: ArenaVec::new(), aot_floor: 0, aot_exc: value::js_hole(),
    };
    assert!(source_vm::start(&mut job, entry, &[], value::js_undefined()));
    let outcome = source_vm::run__ref_Job_i64(&mut job, 10_000_000);
    let num = if value::is_number(job.result) { value::num(job.result) } else { 0.0 };
    let status = if outcome == vm::Outcome::Complete && !job.thrown {
        "returned"
    } else if job.thrown {
        "thrown"
    } else {
        "fault"
    };
    let val = fmt_val(job.heap, job.result);
    source_vm::retire(&mut job, false);
    (status.to_owned(), val, num)
}

struct Case {
    name: &'static str,
    src: &'static str,
}

fn cases() -> &'static [Case] {
    &[
        Case { name: "arith-basic", src: "1 + 2 * 3 - 4 / 2;" },
        Case { name: "arith-pow-rem", src: "(2 ** 10) % 100 + 3 ** 2;" },
        Case { name: "neg-zero", src: "-0;" },
        Case { name: "nan-div", src: "0 / 0;" },
        Case { name: "inf-div", src: "1 / 0;" },
        Case { name: "neg-inf", src: "-1 / 0;" },
        Case { name: "bitwise", src: "((0xff & 0x0f) | 0x30) ^ 0x0a;" },
        Case { name: "shifts", src: "(1 << 31) >> 4;" },
        Case { name: "ushr", src: "(-1) >>> 1;" },
        Case { name: "bitnot", src: "~42;" },
        Case { name: "unary-ops", src: "-(+'5') + (!0 ? 10 : 0) + (void 99 === undefined ? 1 : 0);" },
        Case { name: "typeof-all", src: "typeof undefined + ',' + typeof null + ',' + typeof true + ',' + typeof 1 + ',' + typeof 'a' + ',' + typeof {} + ',' + typeof (()=>{});" },
        Case { name: "strict-eq", src: "(1 === 1) && !(1 === '1') && (NaN !== NaN) && (0 === -0) && (null == undefined) && !(null === undefined);" },
        Case { name: "abstract-eq", src: "('1' == 1) && (true == 1) && (false == 0) && ('' == 0) && !(null == 0) && !(undefined == false);" },
        Case { name: "compare-str", src: "('abc' < 'abd') && ('b' > 'a') && ('10' < '2');" },
        Case { name: "str-concat", src: "'hi' + ' ' + 42 + ' ' + true + ' ' + null + ' ' + undefined;" },
        Case { name: "short-circuit", src: "let x = 0; (false && (x = 1)); (true || (x = 2)); const a = null ?? 'ok'; const b = 0 ?? 'bad'; const c = '' || 'fallback'; a + ':' + b + ':' + c + ':' + x;" },
        Case { name: "while-for-sum", src: "let s = 0; for (let i = 1; i <= 100; i++) { if (i % 7 === 0) continue; s += i; } s;" },
        Case { name: "break-nested", src: "let s = 0; outer: for (let i = 0; i < 5; i++) { for (let j = 0; j < 5; j++) { if (i === 3 && j === 2) break outer; s += i * 10 + j; } } s;" },
        Case { name: "switch-fall", src: "let r = 0; for (let i = 0; i < 4; i++) { switch (i) { case 0: r += 1; break; case 1: r += 2; case 2: r += 4; break; default: r += 8; } } r;" },
        Case { name: "closure-counter", src: "function make(n) { let c = n; return function(d) { c += d; return c; }; } let f = make(10); f(1) + f(2) + f(3);" },
        Case { name: "let-loop-cells", src: "let fns = []; for (let i = 0; i < 5; i++) { fns[i] = () => i * i; } fns[0]() + fns[1]() + fns[2]() + fns[3]() + fns[4]();" },
        Case { name: "fib-rec", src: "function fib(n) { return n < 2 ? n : fib(n - 1) + fib(n - 2); } fib(15);" },
        Case { name: "ack-rec", src: "function ack(m, n) { if (m === 0) return n + 1; if (n === 0) return ack(m - 1, 1); return ack(m - 1, ack(m, n - 1)); } ack(3, 3);" },
        Case { name: "mutual-rec", src: "function even(n) { return n === 0 ? true : odd(n - 1); } function odd(n) { return n === 0 ? false : even(n - 1); } even(12) && !even(13);" },
        Case { name: "obj-methods", src: "let o = { x: 10, y: 20, add(z) { return this.x + this.y + z; } }; o.x = 5; o.add(7);" },
        Case { name: "obj-delete-in", src: "let o = { a: 1, b: 2 }; let h1 = 'a' in o; delete o.a; let h2 = 'a' in o; (h1 ? 10 : 0) + (h2 ? 100 : 1) + (o.a === undefined ? 2 : 0) + o.b;" },
        Case { name: "ctor-proto", src: "function Pt(x, y) { this.x = x; this.y = y; } Pt.prototype.norm2 = function() { return this.x * this.x + this.y * this.y; }; let p = new Pt(3, 4); (p instanceof Pt ? 100 : 0) + p.norm2();" },
        Case { name: "array-len-holes", src: "let a = [1, , 3]; a[4] = 5; a.length * 100 + (a[1] === undefined ? 10 : 0) + a[0] + a[2] + a[4];" },
        Case { name: "higher-order", src: "function map(xs, f) { let out = []; for (let i = 0; i < xs.length; i++) out[i] = f(xs[i], i); return out; } function reduce(xs, f, init) { let acc = init; for (let i = 0; i < xs.length; i++) acc = f(acc, xs[i]); return acc; } reduce(map([1, 2, 3, 4, 5], (x, i) => x * 2 + i), (a, b) => a + b, 0);" },
        Case { name: "rest-args", src: "function f(a, ...rest) { let s = a; for (let i = 0; i < rest.length; i++) s += rest[i]; return s; } f(1, 2, 3, 4, 5);" },
        Case { name: "arguments-len", src: "function f() { let s = 0; for (let i = 0; i < arguments.length; i++) s += arguments[i]; return s; } f(10, 20, 30);" },
        Case { name: "spread-call", src: "function add(a, b, c) { return a * 100 + b * 10 + c; } let xs = [1, 2, 3]; add(...xs);" },
        Case { name: "for-in", src: "let o = { a: 1, b: 2, c: 3 }; let s = 0; for (let k in o) { s += o[k]; } s;" },
        Case { name: "try-catch", src: "let r = 0; try { r = 1; throw 41; r = 999; } catch (e) { r += e; } r;" },
        Case { name: "try-finally", src: "function f() { let x = 1; try { x += 2; return x; } finally { x = 99; } } let g = 0; try { f(); g = 5; } finally { g += 10; } f() * 100 + g;" },
        Case { name: "try-nested-throw", src: "let log = ''; try { try { throw 'boom'; } catch (e) { log += e + ':'; throw 'rethrow'; } finally { log += 'inner:'; } } catch (e2) { log += e2; } log;" },
        Case { name: "throw-uncaught", src: "throw 'fail-msg';" },
        Case { name: "compound-assign", src: "let o = { v: 10 }; o.v += 5; o.v *= 2; o.v -= 4; o.v /= 2; o.v %= 7; o.v **= 3; o.v;" },
        Case { name: "fusion-idioms", src: "function f(a, b, o) { let r = 0; if (a === b) r += 1; if (a !== b) r += 2; let x = o.p; let y = o.p ?? 9; return r + x + y; } f(1, 2, { p: 10 }) + f(3, 3, { p: 0 });" },
    ]
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let mut arena = IsolateArena::new(256 * 1024 * 1024).expect("arena");
    let mut out = Vec::new();
    arena.with(|| match mode {
        "corpus" => {
            for (idx, c) in cases().iter().enumerate() {
                let (status, val, _) = eval_one(c.src);
                let _ = writeln!(out, "js {idx} {} status={status} val={val}", c.name);
            }
        }
        "bench" => {
            let benches: &[(&str, &str)] = &[
                ("vm-loop-sum", "let s = 0; for (let i = 0; i < 50000; i++) { s = (s + i) | 0; } s;"),
                ("vm-fib-rec", "function fib(n) { return n < 2 ? n : fib(n - 1) + fib(n - 2); } fib(21);"),
                ("vm-closure-obj", "function make(x) { let o = { v: x }; return function(d) { o.v += d; return o.v; }; } let f = make(0); let s = 0; for (let i = 0; i < 5000; i++) s += f(1); s;"),
            ];
            for (name, src) in benches {
                let gsp = compile_gsp(src);
                let mut image = program::Image { bytes: ArenaVec::new(), valid: false };
                assert!(program::install(&mut image, &gsp) == program::Error::None);
                let mut best = u64::MAX;
                let mut chk = 0i64;
                for _ in 0..5 {
                    let t0 = Instant::now();
                    let mut code = source_vm::Code::default();
                    assert!(source_vm::load(&mut code, &image));
                    let mut heap = make_heap(code);
                    assert!(source_vm::initialize(&mut heap));
                    let entry = source_vm::closure(&mut heap, 0, &[], value::js_undefined());
                    let mut job = source_vm::Job {
                        heap: &mut heap,
                        frames: ArenaVec::new(), locals: ArenaVec::new(), operands: ArenaVec::new(),
                        writes: ArenaVec::new(), status: vm::Status::Ready, result: value::js_undefined(),
                        handlers: ArenaVec::new(), fault: source_vm::Fault::None, fault_pc: -1,
                        fault_function: -1, fault_opcode: -1, thrown: false, lexicals: value::js_undefined(),
                        steps: 0, claimed: false, registered: false, effects_enabled: false,
                        effect_pending: false, effect_kind: -1, helpers_enabled: false, protected_nodes: 0,
                        owned_nodes: 0, foreign: ArenaVec::new(), root_receiver: value::js_undefined(),
                        gensym_prefix: ArenaVec::new(), gensym_next: 0, gensym_log: ArenaVec::new(),
                        cancelling: false, detail: ArenaVec::new(), effect_args: [value::js_undefined(); 8],
                        effect_count: 0,
                        effect_frame: source_vm::Frame {
                            function: -1, pc: -1, local_base: 0, operand_base: 0,
                            callee: value::js_undefined(), receiver: value::js_undefined(), argument_count: 0,
                            input: value::js_undefined(), output: value::js_undefined(), index: 0,
                            native: source_vm::Native::None,
                        },
                        cell_rows: ArenaVec::new(), cell_holder: 0, claims: 0, can_write_code: true,
                        compiled_ops: 0, queue: ArenaVec::new(), queue_head: 0, draining: false,
                        defer_jobs: false, entry: value::js_undefined(), rejections: ArenaVec::new(),
                        rejection_head: 0, rejection_observer: value::js_undefined(), inline_calls: false,
                        floor: source_vm::Tops {
                            omitted: 0, nodes: 0, values: 0, properties: 0, units: 0, strings: 0,
                            latin1: 0, shapes: 0, accessors: 0, conts: 0,
                        },
                        reclaimable: false, pack_arrays: false, logged_values: false,
                        templates: ArenaVec::new(), aot_floor: 0, aot_exc: value::js_hole(),
                    };
                    assert!(source_vm::start(&mut job, entry, &[], value::js_undefined()));
                    let out_s = source_vm::run__ref_Job_i64(&mut job, 100_000_000);
                    assert!(out_s == vm::Outcome::Complete && !job.thrown);
                    chk = value::num(job.result) as i64;
                    source_vm::retire(&mut job, false);
                    let dt = t0.elapsed().as_nanos() as u64;
                    if dt < best { best = dt; }
                }
                let _ = writeln!(out, "bench {name} ms={:.3} checksum={chk}", best as f64 / 1_000_000.0);
            }
        }
        other => {
            eprintln!("unknown mode: {other}");
            std::process::exit(2);
        }
    });
    io::stdout().write_all(&out).expect("write stdout");
}
