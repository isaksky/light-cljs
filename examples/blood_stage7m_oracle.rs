// Differential oracle for Stage 7M: Proxy, TemplateObject, RegExp/fn replace,
// and Object.preventExtensions/isExtensible against pure-Blood `bbp.vm.eval_core`.
use bbp_host::IsolateArena;
use bbp_host::bbp_rt::ArenaVec;
use bbp_host::bbp_vm::{
    bigint, compiler_atom, compiler_chunks, compiler_comparison, compiler_dispatch,
    compiler_fields, compiler_folds, compiler_hash, compiler_intrinsics, compiler_reduce,
    compiler_registry, compiler_trie, compiler_values, compiler_vector, descriptor_export,
    descriptor_import, js_lexer, js_lower, js_syntax, number_text, program, reclaim, source_vm,
    value, vm,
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
        buffer_end: 0, buffer_data: ArenaVec::new(), code, identity: 0,
        limits: source_vm::Limits {
            nodes: 500000, values: 4194304, units: 4194304, properties: 4194304,
            work: 4611686018427387904, steps: 4611686018427387904, frames: 10000,
            stack: 4194304, shapes: 4194304, conts: 4194304, code: 16777216, buffer_bytes: 67108864,
        },
        extras: ArenaVec::new(), nodes: ArenaVec::new(), values: ArenaVec::new(),
        properties: ArenaVec::new(), shapes: ArenaVec::new(), accessors: ArenaVec::new(),
        keys: ArenaVec::new(), interned: 0, image_written: false, units: ArenaVec::new(),
        latin1: ArenaVec::new(), strings: ArenaVec::new(), constants: ArenaVec::new(), work: 0,
        source_bytes: ArenaVec::new(), source_ranges: ArenaVec::new(), locations: ArenaVec::new(),
        property_rows: 0,
        image: source_vm::Tops {
            omitted: 0, nodes: 0, values: 0, properties: 0, units: 0, strings: 0,
            latin1: 0, shapes: 0, accessors: 0, conts: 0,
        },
        conts: ArenaVec::new(), pending: value::js_undefined(), proxy_method: -1,
        proxy_at: value::js_undefined(), proxy_key: value::js_undefined(),
        fault: source_vm::Fault::None, global: value::js_undefined(),
        call_method: value::js_undefined(), boot_count: 0, initializer_count: 0, producer_count: 0,
        live_jobs: 0,
        slack: reclaim::Slack {
            nodes: 0, values: 0, properties: 0, units: 0, strings: 0, shapes: 0, conts: 0,
        },
        reclaim: false, reclaims: 0, rehashes: 0, latin1_spare: 0, registry: value::js_null(),
        random: 0,
    }
}

fn compile_gsp(src: &str) -> Vec<u8> {
    let mut p = js_syntax::Tree {
        external: ArenaVec::new(), site: ArenaVec::new(), parameter_end: 0, source: ArenaVec::new(),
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
    assert!(js_lower::compile(&mut p, src.as_bytes(), &mut out));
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
    if value::is_bigint(v) {
        let mut buf = ArenaVec::new();
        bigint::big_format(heap, v, 10, &mut buf);
        return format!("bigint:{}", String::from_utf8_lossy(&buf[..]));
    }
    if value::is_object(v) { return "object".to_owned(); }
    "other".to_owned()
}

fn make_job(heap: &mut source_vm::Heap) -> source_vm::Job<'_> {
    source_vm::Job {
        heap,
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
    }
}

fn eval_one(src: &str, limit: i64) -> (String, String) {
    let gsp = compile_gsp(src);
    let mut image = program::Image { bytes: ArenaVec::new(), valid: false };
    assert!(program::install(&mut image, &gsp) == program::Error::None);
    let mut code = source_vm::Code::default();
    assert!(source_vm::load(&mut code, &image));
    let mut heap = make_heap(code);
    assert!(source_vm::initialize(&mut heap));
    let entry = source_vm::closure(&mut heap, 0, &[], value::js_undefined());
    let mut job = make_job(&mut heap);
    assert!(source_vm::start(&mut job, entry, &[], value::js_undefined()));
    let outcome = source_vm::run__ref_Job_i64(&mut job, limit);
    let status = if outcome == vm::Outcome::Complete && !job.thrown {
        "returned"
    } else if job.thrown {
        "thrown"
    } else {
        "fault"
    };
    let val = fmt_val(job.heap, job.result);
    source_vm::retire(&mut job, false);
    (status.to_owned(), val)
}

struct Case {
    name: &'static str,
    src: &'static str,
}

fn js_cases() -> &'static [Case] {
    &[
        Case { name: "proxy-get", src: "let p = new Proxy({ a: 1, b: 2 }, { get(t, k) { return k === 'a' ? 42 : t[k]; } }); p.a + ':' + p.b + ':' + p.c;" },
        Case { name: "proxy-get-fallback", src: "let p = new Proxy({ x: 9 }, {}); p.x;" },
        Case { name: "proxy-set", src: "let t = { x: 1 }; let p = new Proxy(t, { set(o, k, v) { o[k] = v * 3; return true; } }); p.x = 7; t.x;" },
        Case { name: "proxy-has", src: "let p = new Proxy({ a: 1 }, { has(o, k) { return k === 'magic' || k in o; } }); ('a' in p) + ',' + ('magic' in p) + ',' + ('nope' in p);" },
        Case { name: "proxy-delete", src: "let t = { a: 1, b: 2 }; let p = new Proxy(t, { deleteProperty(o, k) { if (k === 'a') return false; return delete o[k]; } }); Reflect.deleteProperty(p, 'a') + ',' + Reflect.deleteProperty(p, 'b') + ',' + ('a' in t) + ',' + ('b' in t);" },
        Case { name: "proxy-apply", src: "let p = new Proxy((a, b) => a + b, { apply(t, th, args) { return t(args[0], args[1]) * 10; } }); p(3, 4);" },
        Case { name: "proxy-construct", src: "function C(x) { this.x = x; } let P = new Proxy(C, { construct(t, args) { return { y: args[0] + 5 }; } }); new P(10).y;" },
        Case { name: "proxy-array-is-array", src: "Array.isArray(new Proxy([], {})) + ',' + Array.isArray(new Proxy({}, {})) + ',' + Array.isArray(new Proxy(new Proxy([], {}), {}));" },
        Case { name: "proxy-array-slice", src: "let a = [10, 20, 30]; let p = new Proxy([], { get(_, k) { return k === 'length' ? 3 : k === 'constructor' ? Array : a[k]; }, has(_, k) { return k in a; } }); Array.prototype.slice.call(p).join(',');" },
        Case { name: "proxy-proto-traps", src: "let pr = { z: 5 }; let p = new Proxy({}, { getPrototypeOf() { return pr; }, ownKeys() { return ['a', 'b']; } }); (Object.getPrototypeOf(p) === pr) + '|' + Object.getOwnPropertyNames(p).join(',');" },
        Case { name: "proxy-revocable", src: "let r = Proxy.revocable({ v: 11 }, {}); let a = r.proxy.v; r.revoke(); let e = ''; try { r.proxy.v; } catch (x) { e = x.name; } a + ':' + e;" },
        Case { name: "proxy-ctor-err", src: "let e = ''; try { Proxy({}, {}); } catch (x) { e = x.name; } e;" },
        Case { name: "proxy-nonobj-err", src: "let e = ''; try { new Proxy(1, {}); } catch (x) { e = x.name; } e;" },
        Case { name: "template-basic", src: "function tag(s, a, b) { return s.join('|') + ':' + a + ':' + b; } tag`x${1}y${2}z`;" },
        Case { name: "template-raw-frozen", src: "function tag(s) { return s; } function f() { return tag`a\\nb`; } let t1 = f(); let t2 = f(); (t1 === t2) + ',' + t1[0].length + ',' + t1.raw[0].length + ',' + Object.isFrozen(t1) + ',' + Object.isFrozen(t1.raw);" },
        Case { name: "replace-re-global", src: "'a1-b2-c3'.replace(/[0-9]+/g, 'X');" },
        Case { name: "replace-re-caps", src: "'a1-b2'.replace(/([a-z])([0-9])/g, '$$-$2$1-$&-$`');" },
        Case { name: "replace-re-fn", src: "'x=1,y=2'.replace(/([a-z])=([0-9])/g, (m, k, v, i) => k + ':' + (Number(v) * 2) + '@' + i);" },
        Case { name: "replace-re-once", src: "'foo1 foo2'.replace(/[0-9]/, '9');" },
        Case { name: "replace-all-re", src: "'ab1ab2ab'.replaceAll(/ab/g, 'Z');" },
        Case { name: "replace-str-fn", src: "'a-b-a'.replaceAll('a', (m, i) => m.toUpperCase() + i);" },
        Case { name: "obj-prevent-ext", src: "let o = { a: 1 }; let b = Object.isExtensible(o); Object.preventExtensions(o); o.z = 2; b + ',' + Object.isExtensible(o) + ',' + ('z' in o);" },
    ]
}

fn bench_gsp(src: &str, name: &str, out: &mut Vec<u8>) {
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
        let mut job = make_job(&mut heap);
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

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let mut arena = IsolateArena::new(512 * 1024 * 1024).expect("arena");
    let mut out = Vec::new();
    arena.with(|| match mode {
        "js" => {
            for (idx, c) in js_cases().iter().enumerate() {
                let (status, val) = eval_one(c.src, 10_000_000);
                let _ = writeln!(out, "js {idx} {} status={status} val={val}", c.name);
            }
        }
        "bench" => {
            bench_gsp(
                "let t = { a: 1, b: 2 }; let p = new Proxy(t, { get(o, k) { return o[k]; } }); let s = 0; for (let i = 0; i < 2000; i++) s += p.a + p.b; s;",
                "vm-proxy-get",
                &mut out,
            );
            bench_gsp(
                "let s = 0; let str = 'a1-b2-c3-d4-e5'; for (let i = 0; i < 200; i++) s += str.replace(/([a-z])([0-9])/g, '$2$1').length; s;",
                "vm-str-replace-re",
                &mut out,
            );
        }
        other => {
            eprintln!("unknown mode: {other}");
            std::process::exit(2);
        }
    });
    io::stdout().write_all(&out).expect("write stdout");
}
