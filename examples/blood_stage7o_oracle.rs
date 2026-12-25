// Differential oracle for Stage 7O: ArrayBuffer/DataView/RegExp getters/Array.at/flatMap/
// Map-Set iterators/Reflect.construct + full DEV_RUNTIME boot + 20-form REPL benchmark.
use bbp_host::IsolateArena;
use bbp_host::bbp_rt::ArenaVec;
use bbp_host::bbp_vm::{
    bigint, compiler_atom, compiler_chunks, compiler_comparison, compiler_dispatch,
    compiler_fields, compiler_folds, compiler_hash, compiler_intrinsics, compiler_reduce,
    compiler_registry, compiler_trie, compiler_values, compiler_vector, descriptor_export,
    descriptor_import, js_lexer, js_lower, js_syntax, program, reclaim, source_vm, value, vm,
};
use light_cljs::eval_session::{EvalOptions, EvalSession};
use std::io::{self, Write};
use std::time::Instant;

fn make_heap(code: source_vm::Code) -> source_vm::Heap {
    let h = value::js_hole();
    let fp = || compiler_fields::FieldPosition { name: h, shape: 0, offset: -1 };
    let pf = || compiler_fields::PrototypeField { owner: h, method: h, shape: 0, offset: 0, receiver_shape: 0 };
    source_vm::Heap {
        omitted: 0,
        fills: ArenaVec::new(), filled: ArenaVec::new(), clean_object_shape: 0,
        field_cache: ArenaVec::new(), resolution: source_vm::ResolutionState::default(),
        demand_sites: ArenaVec::new(), name_sites: ArenaVec::new(),
        shape_sites_cache: ArenaVec::new(), dictionary_sites: ArenaVec::new(),
        dict_dir: ArenaVec::new(), dict_buckets: ArenaVec::new(),
        proto_watch: ArenaVec::new(), proto_sites: ArenaVec::new(),
        runtime_kind_cache: ArenaVec::new(), direct_export_enabled: false,
        direct_export_valid: false, direct_export_plan: descriptor_export::ExportPlan::default(),
        method_sites: ArenaVec::new(), lexical_misses: ArenaVec::new(),
        root_sites: ArenaVec::new(), transition_cache: ArenaVec::new(),
        initializers: ArenaVec::new(), dictionary_revision: 0,
        pattern_cache: ArenaVec::new(), pattern_chars: ArenaVec::new(),
        tokens: ArenaVec::new(), released: ArenaVec::new(), intrinsics: ArenaVec::new(),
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

fn compile_code(src: &str) -> source_vm::Code {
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
    let mut gsp = ArenaVec::new();
    assert!(js_lower::compile(&mut p, src.as_bytes(), &mut gsp));
    let mut image = program::Image { bytes: ArenaVec::new(), valid: false };
    assert!(program::install(&mut image, &gsp[..]) == program::Error::None);
    let mut code = source_vm::Code::default();
    assert!(source_vm::load(&mut code, &image));
    code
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

fn str_utf8(heap: &source_vm::Heap, v: value::Value) -> String {
    let len = source_vm::str_len(heap, v);
    let mut u16s = Vec::with_capacity(len as usize);
    for i in 0..len {
        u16s.push(source_vm::unit(heap, v, i) as u16);
    }
    String::from_utf16_lossy(&u16s)
}

fn eval_step(heap: &mut source_vm::Heap, first: bool, src: &str, limit: i64) -> (String, String) {
    let root = if first {
        0i64
    } else {
        let part = compile_code(src);
        let c_start = heap.code.constants.len();
        let fid = source_vm::append_code(&mut heap.code, &part);
        for ci in c_start..heap.code.constants.len() {
            let c = heap.code.constants[ci];
            let val = bigint::install_constant(heap, c);
            assert!(heap.fault == source_vm::Fault::None);
            source_vm::add_constants(heap, &[val]);
        }
        fid
    };
    heap.fault = source_vm::Fault::None;
    let entry = source_vm::closure(heap, root, &[], value::js_undefined());
    let mut job = make_job(heap);
    assert!(source_vm::start(&mut job, entry, &[], value::js_undefined()));
    let outcome = source_vm::run__ref_Job_i64(&mut job, limit);
    let status = if outcome == vm::Outcome::Complete && !job.thrown {
        "returned"
    } else if job.thrown {
        "thrown"
    } else {
        "fault"
    };
    let val = if value::is_string(job.result) {
        str_utf8(job.heap, job.result)
    } else if job.thrown {
        "thrown".to_owned()
    } else {
        format!("{status}:{}", if job.fault == source_vm::Fault::None { "none" } else { "fault" })
    };
    source_vm::retire(&mut job, false);
    (status.to_owned(), val)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let mut out = Vec::new();
    match mode {
        "boot" => {
            let mut arena = IsolateArena::new(512 * 1024 * 1024).expect("arena");
            arena.with(|| {
                let bsrc = r#"
                    const buf = new ArrayBuffer(8);
                    const dv = new DataView(buf);
                    dv.setFloat64(0, 3.14, true);
                    const h = dv.getInt32(0) ^ dv.getInt32(4);
                    const dvBe = new DataView(buf);
                    dvBe.setUint32(0, 0x01020304, false);
                    const re = /foo/gi;
                    const srcDesc = Object.getOwnPropertyDescriptor(RegExp.prototype, 'source').get;
                    const m = new Map([['a', 1], ['b', 2]]);
                    const s = new Set([10, 20]);
                    function Base(x) { this.x = x; }
                    function Sub() {}
                    const inst = Reflect.construct(Base, [42], Sub);
                    [
                        buf.byteLength,
                        dv.byteLength,
                        dvBe.getUint8(0),
                        dvBe.getUint8(3),
                        h,
                        srcDesc.call(re),
                        re.flags,
                        re.global,
                        re.ignoreCase,
                        re.multiline,
                        [10, 20, 30].at(-1),
                        [1, 2].flatMap(x => [x, x * 10]).join(','),
                        [...m.keys()].join(','),
                        [...m.values()].join(','),
                        [...s.values()].join(','),
                        Object.getPrototypeOf(inst) === Sub.prototype,
                        inst.x
                    ].join('|');
                "#;
                let code = compile_code(bsrc);
                let mut heap = make_heap(code);
                assert!(source_vm::initialize(&mut heap));
                let (st, val) = eval_step(&mut heap, true, "", 10_000_000);
                if st == "returned" {
                    let _ = writeln!(out, "builtins {val}");
                } else {
                    let _ = writeln!(out, "builtins FAIL {st} {val}");
                }
            });
            let mut arena2 = IsolateArena::new(512 * 1024 * 1024).expect("arena2");
            arena2.with(|| {
                let rt_src = light_cljs::runtime_manifest::DEV_RUNTIME;
                let boot = format!("globalThis.__lightRt = {rt_src}; null;");
                let code = compile_code(&boot);
                let mut heap = make_heap(code);
                assert!(source_vm::initialize(&mut heap));
                let (st0, v0) = eval_step(&mut heap, true, "", 200_000_000);
                if st0 != "returned" {
                    let _ = writeln!(out, "rt-boot FAIL {st0} {v0}");
                    return;
                }
                let check_js = r#"
                    const rt = globalThis.__lightRt;
                    const c = rt.core;
                    const hm = rt.mapFromArray([rt.keyword(null, 'a'), 42]);
                    [
                        c.prStr(rt.vector(1, 2, 3)),
                        typeof c.hash(3.14),
                        JSON.stringify(c.cljToJs(hm)),
                        c.prStr(c.reSeq(/\d+/, 'a1b22c333'))
                    ].join('|');
                "#;
                let (st1, v1) = eval_step(&mut heap, false, check_js, 10_000_000);
                if st1 == "returned" {
                    let _ = writeln!(out, "rt {v1}");
                } else {
                    let _ = writeln!(out, "rt-check FAIL {st1} {v1}");
                }
            });
        }
        "bench" => {
            let mut session = EvalSession::new(EvalOptions::default()).expect("session");
            let t0 = Instant::now();
            let v0 = session.eval_string("(def acc (atom 0))").expect("def").value;
            session.release(v0).expect("rel");
            let v1 = session.eval_string("(defn step [k] (swap! acc + (* k 2) 1))").expect("defn").value;
            session.release(v1).expect("rel");
            let mut last = String::new();
            for k in 1..19u64 {
                let code = format!("(step {k})");
                let vk = session.eval_string(&code).expect("step").value;
                last = session.print(vk).expect("print");
                session.release(vk).expect("rel");
            }
            let dt = t0.elapsed().as_nanos() as u64;
            let _ = writeln!(out, "bench repl-20forms ms={:.3} checksum={last}", dt as f64 / 1_000_000.0);
        }
        other => {
            eprintln!("unknown mode: {other}");
            std::process::exit(2);
        }
    }
    io::stdout().write_all(&out).expect("write stdout");
}
