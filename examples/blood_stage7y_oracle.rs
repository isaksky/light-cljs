// Differential oracle for Stage 7Y: compiler intrinsics / Murmur3 hashing,
// form ops predicates, AOT-equivalent IC/object ops, and DirectSession.
use bbp_host::IsolateArena;
use bbp_host::bbp_rt::ArenaVec;
use bbp_host::bbp_vm::{
    bigint, compiler_atom, compiler_chunks, compiler_comparison, compiler_dispatch,
    compiler_fields, compiler_folds, compiler_hash, compiler_intrinsics, compiler_reduce,
    compiler_registry, compiler_trie, compiler_values, compiler_vector, descriptor_export,
    descriptor_import, direct_session, js_lexer, js_lower, js_syntax, program, reclaim,
    service_image, snapshot, source_vm, value, vm,
};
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

fn intern_u16(heap: &mut source_vm::Heap, s: &str) -> value::Value {
    let u16s: Vec<u16> = s.encode_utf16().collect();
    source_vm::string(heap, &u16s)
}

fn eval_step(heap: &mut source_vm::Heap, first: bool, src: &str, limit: i64) -> String {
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
    if outcome != vm::Outcome::Complete || job.thrown || job.fault != source_vm::Fault::None {
        panic!("eval failed: outcome={:?} thrown={} fault={:?} src={src}", outcome as u8, job.thrown, job.fault as u8);
    }
    let out = if value::is_string(job.result) {
        str_utf8(job.heap, job.result)
    } else if value::is_number(job.result) {
        format!("{}", value::num(job.result) as i64)
    } else {
        String::new()
    };
    source_vm::retire(&mut job, false);
    out
}

fn snap_ctrl() -> snapshot::Control {
    snapshot::Control {
        bytes: 67_108_864, work: 100_000_000, visited: 0,
        error: snapshot::Error::None, snapshot_bytes: 0, copied_bytes: 0,
        validation_peak: 0, capture_ns: 0, restore_ns: 0,
    }
}

fn build_direct_image(boot_src: &str, entry_name: &str) -> ArenaVec<u8> {
    let mut heap = make_heap(compile_code(boot_src));
    assert!(source_vm::initialize(&mut heap));
    let _ = eval_step(&mut heap, true, "", 200_000_000);
    let key = intern_u16(&mut heap, entry_name);
    let glob = heap.global;
    let entry = source_vm::own_property(&mut heap, glob, key).0;
    let bindings = [
        snapshot::Binding { id: 1, generation: 1, value: entry },
        snapshot::Binding { id: 2, generation: 1, value: value::js_undefined() },
    ];
    let mut ctrl = snap_ctrl();
    let snap = snapshot::capture(&heap, &bindings, &mut ctrl, 0, false);
    assert!(ctrl.error == snapshot::Error::None, "capture failed: {:?}", ctrl.error as u8);
    let mut img = ArenaVec::<u8>::new();
    service_image::encode(&snap, &heap.code.heights[..], &mut img);
    img
}

fn direct_boot_src() -> &'static str {
    r#"
        globalThis.counter = 0;
        function entry(req) {
            if (typeof req === 'number') {
                globalThis.counter += req;
                return [globalThis.counter, req * 2];
            }
            if (Array.isArray(req) && req[0] === 'add') {
                return req[1] + req[2];
            }
            if (Array.isArray(req) && req[0] === 'echo') {
                return [true, req[1], [1, true, null, 'hi']];
            }
            if (Array.isArray(req) && req[0] === 'host') {
                return req[1] * 3 + 1;
            }
            return null;
        }
        'ok';
    "#
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "parity".to_string());
    let mut out = Vec::new();
    match mode.as_str() {
        "parity" => {
            let mut arena = IsolateArena::new(512 * 1024 * 1024).expect("arena");
            arena.with(|| {
                let mut heap = make_heap(compile_code("0;"));
                assert!(source_vm::initialize(&mut heap));

                // 1. Murmur3 & Java-style hashing parity
                let h0 = source_vm::hash_int(0u32);
                let h42 = source_vm::hash_int(42u32);
                let hm1 = source_vm::hash_int(u32::MAX);
                let hmax = source_vm::hash_int(0x7fff_ffffu32);
                let _ = writeln!(out, "hash-int\t{h0}|{h42}|{hm1}|{hmax}");

                let mix = source_vm::mix_collection_hash(12345u32, 3i64);
                let _ = writeln!(out, "hash-mix-coll\t{mix}");

                let strs = ["", "a", "ab", "abc", "hello", "cljs$kind", "é", "😀"];
                let hs: Vec<String> = strs.iter().map(|s| {
                    let v = intern_u16(&mut heap, s);
                    source_vm::hash_chars(&heap, v).to_string()
                }).collect();
                let _ = writeln!(out, "hash-chars\t{}", hs.join("|"));

                let js_names = ["foo", "user", "core"];
                let jhs: Vec<String> = js_names.iter().map(|s| {
                    let v = intern_u16(&mut heap, s);
                    source_vm::string_hash(&heap, v).to_string()
                }).collect();
                let _ = writeln!(out, "string-java-hash\t{}", jhs.join("|"));

                let bar = intern_u16(&mut heap, "bar");
                let user = intern_u16(&mut heap, "user");
                let smile = intern_u16(&mut heap, "😀");
                let ns = intern_u16(&mut heap, "ns");
                let n0 = source_vm::hash_named(&heap, bar, value::js_null());
                let n1 = source_vm::hash_named(&heap, bar, user);
                let n2 = source_vm::hash_named(&heap, smile, ns);
                let kw0 = n0.wrapping_add(0x9e37_79b9u32);
                let kw1 = n1.wrapping_add(0x9e37_79b9u32);
                let _ = writeln!(out, "hash-named-sym\t{n0}|{n1}|{n2}");
                let _ = writeln!(out, "hash-named-kw\t{kw0}|{kw1}");

                // 2. AOT-equivalent JS object/IC semantics
                let aot_js = r#"
                    const o = { a: 10, b: 20 };
                    o.c = 30;
                    const arr = [1, 2];
                    arr.push(3);
                    const sub = Object.create(o);
                    sub.d = 40;
                    delete o.b;
                    const keys = Object.keys(sub).join(',');
                    const copy = Object.assign({}, o);
                    [
                        o.a, o.c, ('b' in o), ('a' in sub),
                        sub.a, sub.d, arr.length, arr[2],
                        keys, copy.a, copy.c,
                        Object.getOwnPropertyDescriptor(o, 'a').enumerable
                    ].join('|');
                "#;
                let aot_v = eval_step(&mut heap, false, aot_js, 10_000_000);
                let _ = writeln!(out, "aot-obj-ops\t{aot_v}");

                // 3. DirectSession JSON & Binary wire parity
                let img = build_direct_image(direct_boot_src(), "entry");
                let (mut dj, meta0) = direct_session::DirectSession::new(&img[..], 64 * 1024 * 1024, 16 * 1024 * 1024, 0, 0);
                assert_eq!(meta0.tag, direct_session::TAG_OK);
                let m1 = dj.step(b"5", 64);
                let r1 = String::from_utf8_lossy(dj.reply_bytes()).to_string();
                let m2 = dj.step(b"[\"add\",19,23]", 64);
                let r2 = String::from_utf8_lossy(dj.reply_bytes()).to_string();
                let m3 = dj.step(b"[\"echo\",\"hi\"]", 64);
                let r3 = String::from_utf8_lossy(dj.reply_bytes()).to_string();
                let _ = writeln!(out, "direct-json-num\t{}|{r1}", m1.tag);
                let _ = writeln!(out, "direct-json-add\t{}|{r2}", m2.tag);
                let _ = writeln!(out, "direct-json-echo\t{}|{r3}", m3.tag);
                let m_fork = dj.step(b"FORK 67108864", 64);
                assert_eq!(m_fork.tag, direct_session::TAG_FORK, "FORK failed: {} {}", m_fork.tag, String::from_utf8_lossy(dj.reply_bytes()));
                let fork_img = dj.reply_bytes().to_vec();
                let _ = dj.step(b"10", 64);
                let r_after = String::from_utf8_lossy(dj.reply_bytes()).to_string();
                let (mut dj2, _) = direct_session::DirectSession::new(&img[..], 64 * 1024 * 1024, 16 * 1024 * 1024, 0, 0);
                let mut restore_req = b"RESTORE".to_vec();
                restore_req.extend_from_slice(&fork_img);
                let m_rst = dj2.step(&restore_req, 64);
                assert_eq!(m_rst.tag, direct_session::TAG_OK, "RESTORE failed: {} {}", m_rst.tag, String::from_utf8_lossy(dj2.reply_bytes()));
                let _ = dj2.step(b"1", 64);
                let r_fork = String::from_utf8_lossy(dj2.reply_bytes()).to_string();
                let _ = writeln!(out, "direct-fork-after\t{r_after}");
                let _ = writeln!(out, "direct-fork-iso\t{r_fork}");
                dj.close();
                dj2.close();

                // Binary wire check
                let (mut db, mb0) = direct_session::DirectSession::new(&img[..], 64 * 1024 * 1024, 16 * 1024 * 1024, 0, 1);
                assert_eq!(mb0.tag, direct_session::TAG_OK);
                // bin-encode int 7: tag=3 (int32 LE) -> [3, 7, 0, 0, 0]
                let req_bin: [u8; 5] = [3, 7, 0, 0, 0];
                let mb1 = db.step(&req_bin, 64);
                let hex: String = db.reply_bytes().iter().map(|b| format!("{b:02x}")).collect();
                let _ = writeln!(out, "direct-bin-tag\t{}|{}|{hex}", mb1.tag, db.reply_bytes().len());
                db.close();
            });

            // 4. Full 929 KB DEV_RUNTIME CLJS hash + DirectSession parity
            let mut arena2 = IsolateArena::new(512 * 1024 * 1024).expect("arena2");
            arena2.with(|| {
                let rt_src = light_cljs::runtime_manifest::DEV_RUNTIME;
                let boot = format!(
                    "globalThis.__lightRt = {rt_src}; function rtEntry(req) {{ const rt = globalThis.__lightRt; const c = rt.core; if (req === 'vec') return c.prStr(rt.vector(1, 2, 3)); if (req === 'kw') return String(c.hash(rt.keyword('user', 'bar'))); if (req === 'sym') return String(c.hash(rt.symbol('ns', '😀'))); return c.prStr(rt.mapFromArray([rt.keyword(null, 'a'), 42])); }} 'ok';"
                );
                let mut h = make_heap(compile_code(&boot));
                assert!(source_vm::initialize(&mut h));
                assert_eq!(eval_step(&mut h, true, "", 200_000_000), "ok");
                let cljs_hashes = eval_step(
                    &mut h, false,
                    "const rt = globalThis.__lightRt; const c = rt.core; [c.hash(42), c.hash('hello'), c.hash(rt.symbol('user', 'bar')), c.hash(rt.keyword('user', 'bar'))].join('|');",
                    10_000_000,
                );
                let _ = writeln!(out, "cljs-rt-hashes\t{cljs_hashes}");

                let img = build_direct_image(&boot, "rtEntry");
                let (mut ds, _) = direct_session::DirectSession::new(&img[..], 128 * 1024 * 1024, 16 * 1024 * 1024, 0, 0);
                let _ = ds.step(b"\"vec\"", 64);
                let rv = String::from_utf8_lossy(ds.reply_bytes()).to_string();
                let _ = ds.step(b"\"map\"", 64);
                let rm = String::from_utf8_lossy(ds.reply_bytes()).to_string();
                let _ = writeln!(out, "direct-rt-vec\t{rv}");
                let _ = writeln!(out, "direct-rt-map\t{rm}");
                ds.close();
            });
        }
        "bench" => {
            let mut arena = IsolateArena::new(512 * 1024 * 1024).expect("arena");
            arena.with(|| {
                // 1. direct-1000-calls
                let boot = "function entry(x) { return (x * 3 + 1) | 0; } 'ok';";
                let img = build_direct_image(boot, "entry");
                let mut d_calls = u64::MAX;
                let mut chk_calls: i64 = 0;
                for _ in 0..5 {
                    let (mut ds, _) = direct_session::DirectSession::new(&img[..], 64 * 1024 * 1024, 16 * 1024 * 1024, 0, 1);
                    let t0 = Instant::now();
                    let mut acc: i64 = 0;
                    for i in 0..1000i32 {
                        let req = [3u8, i as u8, (i >> 8) as u8, 0, 0];
                        let m = ds.step(&req, 64);
                        assert_eq!(m.tag, direct_session::TAG_OK);
                        acc += value::num(ds.last_result()) as i64;
                    }
                    let dt = t0.elapsed().as_nanos() as u64;
                    if dt < d_calls { d_calls = dt; }
                    chk_calls = acc;
                    ds.close();
                }
                let _ = writeln!(out, "BENCH direct-1000-calls {:.3} {chk_calls}", d_calls as f64 / 1_000_000.0);

                // 2. direct-host-200-rt (200 JSON request/reply round-trips with array payload)
                let img_j = build_direct_image(direct_boot_src(), "entry");
                let mut d_host = u64::MAX;
                let mut chk_host: i64 = 0;
                for _ in 0..5 {
                    let (mut ds, _) = direct_session::DirectSession::new(&img_j[..], 64 * 1024 * 1024, 16 * 1024 * 1024, 0, 0);
                    let t0 = Instant::now();
                    let mut acc: i64 = 0;
                    for i in 0..200i64 {
                        let req = format!("[\"host\",{i}]");
                        let m = ds.step(req.as_bytes(), 64);
                        assert_eq!(m.tag, direct_session::TAG_OK);
                        acc += value::num(ds.last_result()) as i64;
                    }
                    let dt = t0.elapsed().as_nanos() as u64;
                    if dt < d_host { d_host = dt; }
                    chk_host = acc;
                    ds.close();
                }
                let _ = writeln!(out, "BENCH direct-host-200-rt {:.3} {chk_host}", d_host as f64 / 1_000_000.0);

                // 3. form-ops-10k (hash_int + hash_named + mix_collection_hash 10k times)
                let mut h = make_heap(compile_code("0;"));
                assert!(source_vm::initialize(&mut h));
                let kname = intern_u16(&mut h, "alpha");
                let kns = intern_u16(&mut h, "user");
                let mut d_form = u64::MAX;
                let mut chk_form: u32 = 0;
                for _ in 0..5 {
                    let t0 = Instant::now();
                    let mut acc: u32 = 0;
                    for i in 0..10_000u32 {
                        let a = source_vm::hash_int(i);
                        let b = source_vm::hash_named(&h, kname, kns);
                        acc = acc.wrapping_add(source_vm::mix_collection_hash(a ^ b, 2));
                    }
                    let dt = t0.elapsed().as_nanos() as u64;
                    if dt < d_form { d_form = dt; }
                    chk_form = acc;
                }
                let _ = writeln!(out, "BENCH form-ops-10k {:.3} {chk_form}", d_form as f64 / 1_000_000.0);

                // 4. aot-ic-50k (50k monomorphic property reads in JS loop)
                let ic_src = "const obj = { x: 7, y: 13 }; let s = 0; for (let i = 0; i < 50000; i++) s = (s + obj.x) | 0; s;";
                let mut d_ic = u64::MAX;
                let mut chk_ic = String::new();
                for _ in 0..5 {
                    let mut hi = make_heap(compile_code(ic_src));
                    assert!(source_vm::initialize(&mut hi));
                    let t0 = Instant::now();
                    let r = eval_step(&mut hi, true, "", 50_000_000);
                    let dt = t0.elapsed().as_nanos() as u64;
                    if dt < d_ic { d_ic = dt; }
                    chk_ic = r;
                }
                let _ = writeln!(out, "BENCH aot-ic-50k {:.3} {chk_ic}", d_ic as f64 / 1_000_000.0);
            });

            // 5. direct-rt-fork-eval (fork 929 KB DEV_RUNTIME DirectSession + eval vec call)
            let mut arena2 = IsolateArena::new(512 * 1024 * 1024).expect("arena2");
            arena2.with(|| {
                let rt_src = light_cljs::runtime_manifest::DEV_RUNTIME;
                let boot = format!(
                    "globalThis.__lightRt = {rt_src}; function rtEntry(req) {{ return globalThis.__lightRt.core.prStr(globalThis.__lightRt.vector(1, 2, 3)); }} 'ok';"
                );
                let img = build_direct_image(&boot, "rtEntry");
                let _ = writeln!(out, "INFO direct_rt_image_bytes={}", img.len());
                let mut d_rt = u64::MAX;
                let mut chk_rt: usize = 0;
                for _ in 0..5 {
                    let t0 = Instant::now();
                    let mut sum: usize = 0;
                    for _ in 0..10 {
                        let (mut ds, _) = direct_session::DirectSession::new(&img[..], 128 * 1024 * 1024, 16 * 1024 * 1024, 0, 0);
                        let m = ds.step(b"\"go\"", 64);
                        assert_eq!(m.tag, direct_session::TAG_OK);
                        sum += ds.reply_bytes().len();
                        ds.close();
                    }
                    let dt = t0.elapsed().as_nanos() as u64;
                    if dt < d_rt { d_rt = dt; }
                    chk_rt = sum;
                }
                let _ = writeln!(out, "BENCH direct-rt-fork-eval {:.3} {chk_rt}", d_rt as f64 / 1_000_000.0);
            });
        }
        other => {
            eprintln!("unknown mode: {other}");
            std::process::exit(2);
        }
    }
    io::stdout().write_all(&out).expect("write stdout");
}
