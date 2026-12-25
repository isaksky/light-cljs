// Differential oracle for Stage 7U: snapshot capture, binary service image, and fork parity/bench.
use bbp_host::IsolateArena;
use bbp_host::bbp_rt::ArenaVec;
use bbp_host::bbp_vm::{
    bigint, compiler_atom, compiler_chunks, compiler_comparison, compiler_dispatch,
    compiler_fields, compiler_folds, compiler_hash, compiler_intrinsics, compiler_reduce,
    compiler_registry, compiler_trie, compiler_values, compiler_vector, descriptor_export,
    descriptor_import, js_lexer, js_lower, js_syntax, program, reclaim, service_image, snapshot,
    source_vm, value, vm,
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
        let detail: String = job.detail.iter().map(|&u| char::from_u32(u as u32).unwrap_or('?')).collect();
        let res_s = if value::is_string(job.result) { str_utf8(job.heap, job.result) } else { String::new() };
        panic!("eval failed: outcome={:?} thrown={} fault={:?} detail={} res={} src={}", outcome as u8, job.thrown, job.fault as u8, detail, res_s, src);
    }
    let out = if value::is_string(job.result) {
        str_utf8(job.heap, job.result)
    } else {
        String::new()
    };
    source_vm::retire(&mut job, false);
    out
}

fn snap_ctrl() -> snapshot::Control {
    snapshot::Control {
        bytes: 67_108_864,
        work: 100_000_000,
        visited: 0,
        error: snapshot::Error::None,
        snapshot_bytes: 0,
        copied_bytes: 0,
        validation_peak: 0,
        capture_ns: 0,
        restore_ns: 0,
    }
}

fn install_img(img: &[u8]) -> (source_vm::Heap, ArenaVec<snapshot::Binding>) {
    let mut heap = make_heap(source_vm::Code::default());
    let mut roots = ArenaVec::new();
    assert!(service_image::install(img, &mut heap, &mut roots), "service_image::install failed");
    (heap, roots)
}

fn js_fixture_boot() -> &'static str {
    r#"
        globalThis.count = 10;
        const makeCounter = (n) => ({
            inc() { let cur = n; n = cur + 1; return cur; },
            get() { return n; }
        });
        globalThis.ctr = makeCounter(5);
        globalThis.dense = [1, 2, 3];
        const sp = [];
        sp[0] = 'a';
        sp[3] = 'd';
        globalThis.sparse = sp;
        const acc = { _x: 7 };
        Object.defineProperty(acc, 'x', {
            get() { return this._x; },
            set(v) { this._x = v * 2; },
            enumerable: true,
            configurable: true
        });
        globalThis.acc = acc;
        globalThis.frz = Object.freeze({ k: 42 });
        globalThis.sld = Object.seal({ m: 1 });
        globalThis.mp = new Map([['a', 1]]);
        globalThis.st = new Set([10]);
        globalThis.dt = new Date(1700000000000);
        globalThis.re = /a/g;
        globalThis.re.lastIndex = 1;
        function add(a, b) { return this.base + a + b; }
        globalThis.bfn = add.bind({ base: 100 }, 20);
        globalThis.big = 9007199254740993n;
        globalThis.sym = Symbol.for('bbp.snap.sym');
        globalThis.genFn = function*() { let i = 1; yield i; i += 10; yield i; return i + 1; };
        globalThis.dynAdd = new Function('a', 'b', 'return a + b');
        'ready';
    "#
}

fn js_fixture_check() -> &'static str {
    r#"
        const g = globalThis.genFn();
        [
            globalThis.count,
            globalThis.ctr.get(),
            globalThis.dense.length,
            globalThis.sparse.length,
            globalThis.sparse[3],
            globalThis.acc.x,
            Object.isFrozen(globalThis.frz),
            Object.isSealed(globalThis.sld),
            globalThis.sld.m,
            globalThis.mp.size,
            globalThis.st.size,
            globalThis.dt.getTime(),
            globalThis.re.lastIndex,
            globalThis.bfn(3),
            (globalThis.big + 1n).toString(),
            Symbol.keyFor(globalThis.sym),
            g.next().value,
            g.next().value,
            globalThis.dynAdd(6, 7)
        ].join('|');
    "#
}

fn js_fixture_mutate() -> &'static str {
    r#"
        globalThis.count = 999;
        globalThis.ctr.inc();
        globalThis.dense.push(4, 5);
        globalThis.acc.x = 25;
        globalThis.sld.m = 8;
        globalThis.mp.set('b', 2);
        globalThis.st.add(20);
        globalThis.dt = new Date(1700000005000);
        [
            globalThis.count,
            globalThis.ctr.get(),
            globalThis.dense.length,
            globalThis.acc.x,
            globalThis.sld.m,
            globalThis.mp.size,
            globalThis.st.size,
            globalThis.dt.getTime()
        ].join('|');
    "#
}

fn rt_check_js() -> &'static str {
    r#"
        const rt = globalThis.__lightRt;
        const c = rt.core;
        const hm = rt.mapFromArray([rt.keyword(null, 'a'), 42]);
        [
            c.prStr(rt.vector(1, 2, 3)),
            typeof c.hash(3.14),
            JSON.stringify(c.cljToJs(hm)),
            c.prStr(c.reSeq(/\d+/, 'a1b22c333'))
        ].join('|');
    "#
}

fn rt_mutate_js() -> &'static str {
    r#"
        const rt = globalThis.__lightRt;
        const c = rt.core;
        if (!globalThis.__snapAtom) { globalThis.__snapAtom = c.atom(10); }
        c.swap(globalThis.__snapAtom, x => x + 7);
        String(c.deref(globalThis.__snapAtom));
    "#
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "parity".to_string());
    let mut out = Vec::new();
    match mode.as_str() {
        "parity" => {
            let mut arena = IsolateArena::new(512 * 1024 * 1024).expect("arena");
            arena.with(|| {
                let code = compile_code(js_fixture_boot());
                let mut heap = make_heap(code);
                assert!(source_vm::initialize(&mut heap));
                assert_eq!(eval_step(&mut heap, true, "", 20_000_000), "ready");
                let mut ctrl = snap_ctrl();
                let snap = snapshot::capture(&heap, &[], &mut ctrl, 0, false);
                assert!(ctrl.error == snapshot::Error::None, "js capture failed: {:?}", ctrl.error as u8);
                let mut img = ArenaVec::<u8>::new();
                service_image::encode(&snap, &heap.code.heights[..], &mut img);

                let js_fresh = eval_step(&mut heap, false, js_fixture_check(), 10_000_000);
                let (mut fa, _) = install_img(&img[..]);
                let (mut fb, _) = install_img(&img[..]);
                let js_mut_a = eval_step(&mut fa, false, js_fixture_mutate(), 10_000_000);
                let js_chk_b = eval_step(&mut fb, false, js_fixture_check(), 10_000_000);
                let (mut fr, _) = install_img(&img[..]);
                let js_restored = eval_step(&mut fr, false, js_fixture_check(), 10_000_000);
                assert_eq!(js_fresh, js_chk_b);
                assert_eq!(js_fresh, js_restored);

                let _ = writeln!(out, "js-check\t{js_fresh}");
                let _ = writeln!(out, "js-mutate-a\t{js_mut_a}");
                let _ = writeln!(out, "js-isolated-b\t{js_chk_b}");
                let _ = writeln!(out, "js-restored-a\t{js_restored}");
            });

            let mut arena2 = IsolateArena::new(512 * 1024 * 1024).expect("arena2");
            arena2.with(|| {
                let rt_src = light_cljs::runtime_manifest::DEV_RUNTIME;
                let boot = format!("globalThis.__lightRt = {rt_src}; 'ok';");
                let code = compile_code(&boot);
                let mut heap = make_heap(code);
                assert!(source_vm::initialize(&mut heap));
                assert_eq!(eval_step(&mut heap, true, "", 200_000_000), "ok");
                let mut ctrl = snap_ctrl();
                let snap = snapshot::capture(&heap, &[], &mut ctrl, 0, false);
                assert!(ctrl.error == snapshot::Error::None, "rt capture failed");
                let mut img = ArenaVec::<u8>::new();
                service_image::encode(&snap, &heap.code.heights[..], &mut img);

                let rt_fresh = eval_step(&mut heap, false, rt_check_js(), 10_000_000);
                let (mut fa, _) = install_img(&img[..]);
                let (mut fb, _) = install_img(&img[..]);
                let rt_chk_a = eval_step(&mut fa, false, rt_check_js(), 10_000_000);
                let rt_chk_b = eval_step(&mut fb, false, rt_check_js(), 10_000_000);
                let rt_mut_a = eval_step(&mut fa, false, rt_mutate_js(), 10_000_000);
                let rt_mut_b = eval_step(&mut fb, false, rt_mutate_js(), 10_000_000);
                let (mut fr, _) = install_img(&img[..]);
                let rt_after_rst = eval_step(&mut fr, false, rt_mutate_js(), 10_000_000);
                assert_eq!(rt_fresh, rt_chk_a);
                assert_eq!(rt_fresh, rt_chk_b);
                let _ = writeln!(out, "rt-check\t{rt_fresh}");
                let _ = writeln!(out, "rt-fork-a\t{rt_chk_a}");
                let _ = writeln!(out, "rt-img-b\t{rt_chk_b}");
                let _ = writeln!(out, "rt-atom-a\t{rt_mut_a}");
                let _ = writeln!(out, "rt-atom-b\t{rt_mut_b}");
                let _ = writeln!(out, "rt-atom-restored\t{rt_after_rst}");
            });
        }
        "bench" => {
            let mut arena = IsolateArena::new(512 * 1024 * 1024).expect("arena");
            arena.with(|| {
                let js_src = js_fixture_boot();
                let mut js_heap = make_heap(compile_code(js_src));
                assert!(source_vm::initialize(&mut js_heap));
                assert_eq!(eval_step(&mut js_heap, true, "", 20_000_000), "ready");
                let mut jc = snap_ctrl();
                let js_snap = snapshot::capture(&js_heap, &[], &mut jc, 0, false);
                assert!(jc.error == snapshot::Error::None);
                let mut js_img = ArenaVec::<u8>::new();
                service_image::encode(&js_snap, &js_heap.code.heights[..], &mut js_img);

                let mut js_cold_sum: u64 = 0;
                let t0 = Instant::now();
                for _ in 0..10 {
                    let mut h = make_heap(compile_code(js_src));
                    assert!(source_vm::initialize(&mut h));
                    let _ = eval_step(&mut h, true, "", 20_000_000);
                    js_cold_sum += h.nodes.len() as u64;
                }
                let d_js_cold = t0.elapsed().as_nanos() as u64;

                let mut js_fork_sum: u64 = 0;
                let t1 = Instant::now();
                for _ in 0..100 {
                    let (h, _) = install_img(&js_img[..]);
                    js_fork_sum += h.nodes.len() as u64;
                }
                let d_js_fork = t1.elapsed().as_nanos() as u64;

                let rt_src = light_cljs::runtime_manifest::DEV_RUNTIME;
                let rt_boot = format!("globalThis.__lightRt = {rt_src}; 'ok';");
                let mut rt_heap = make_heap(compile_code(&rt_boot));
                assert!(source_vm::initialize(&mut rt_heap));
                assert_eq!(eval_step(&mut rt_heap, true, "", 200_000_000), "ok");
                let mut rtc = snap_ctrl();
                let rt_snap = snapshot::capture(&rt_heap, &[], &mut rtc, 0, false);
                assert!(rtc.error == snapshot::Error::None);
                let mut rt_img = ArenaVec::<u8>::new();
                service_image::encode(&rt_snap, &rt_heap.code.heights[..], &mut rt_img);

                let _ = writeln!(
                    out,
                    "INFO nodes={} props={} units={} consts={} fns={} ins={} snap_bytes={} image_bytes={}",
                    rt_snap.nodes.len(), rt_snap.properties.len(), rt_snap.units.len(),
                    rt_snap.constants.len(), rt_snap.functions.len(), rt_snap.ops.len(),
                    rtc.snapshot_bytes, rt_img.len()
                );

                let mut rt_cold_sum: u64 = 0;
                let t2 = Instant::now();
                for _ in 0..3 {
                    let mut h = make_heap(compile_code(&rt_boot));
                    assert!(source_vm::initialize(&mut h));
                    let _ = eval_step(&mut h, true, "", 200_000_000);
                    let r = eval_step(&mut h, false, "globalThis.__lightRt.core.prStr(globalThis.__lightRt.vector(1,2,3));", 10_000_000);
                    rt_cold_sum += r.len() as u64;
                }
                let d_rt_cold = t2.elapsed().as_nanos() as u64;

                let mut rt_cap_sum: u64 = 0;
                let t3 = Instant::now();
                for _ in 0..5 {
                    let mut cc = snap_ctrl();
                    let sn = snapshot::capture(&rt_heap, &[], &mut cc, 0, false);
                    assert!(cc.error == snapshot::Error::None);
                    rt_cap_sum += sn.nodes.len() as u64;
                }
                let d_rt_cap = t3.elapsed().as_nanos() as u64;

                let mut rt_img_sum: u64 = 0;
                let t4 = Instant::now();
                for _ in 0..5 {
                    let (mut h, _) = install_img(&rt_img[..]);
                    let r = eval_step(&mut h, false, "globalThis.__lightRt.core.prStr(globalThis.__lightRt.vector(1,2,3));", 10_000_000);
                    rt_img_sum += r.len() as u64;
                }
                let d_rt_img = t4.elapsed().as_nanos() as u64;

                let mut rt_pure_sum: u64 = 0;
                let t5 = Instant::now();
                for _ in 0..20 {
                    let (h, _) = install_img(&rt_img[..]);
                    rt_pure_sum += h.nodes.len() as u64;
                }
                let d_rt_pure = t5.elapsed().as_nanos() as u64;

                let _ = writeln!(out, "BENCH js-cold-boot {:.3} {js_cold_sum}", d_js_cold as f64 / 1_000_000.0);
                let _ = writeln!(out, "BENCH js-snap-fork {:.3} {js_fork_sum}", d_js_fork as f64 / 1_000_000.0);
                let _ = writeln!(out, "BENCH rt-cold-boot {:.3} {rt_cold_sum}", d_rt_cold as f64 / 1_000_000.0);
                let _ = writeln!(out, "BENCH rt-snap-capture {:.3} {rt_cap_sum}", d_rt_cap as f64 / 1_000_000.0);
                let _ = writeln!(out, "BENCH rt-snap-fork-pure {:.3} {rt_pure_sum}", d_rt_pure as f64 / 1_000_000.0);
                let _ = writeln!(out, "BENCH rt-img-install {:.3} {rt_img_sum}", d_rt_img as f64 / 1_000_000.0);
            });
        }
        other => {
            eprintln!("unknown mode: {other}");
            std::process::exit(2);
        }
    }
    io::stdout().write_all(&out).expect("write stdout");
}
