// Differential oracle for Stage 7L: ECMAScript builtins + end-to-end
// ClojureScript (`light-cljs` `:advanced` -> `bbp-vm`) against pure-Blood.
use bbp_host::IsolateArena;
use bbp_host::bbp_rt::ArenaVec;
use bbp_host::bbp_vm::{
    bigint, compiler_atom, compiler_chunks, compiler_comparison, compiler_dispatch,
    compiler_fields, compiler_folds, compiler_hash, compiler_intrinsics, compiler_reduce,
    compiler_registry, compiler_trie, compiler_values, compiler_vector, descriptor_export,
    descriptor_import, js_lexer, js_lower, js_syntax, number_text, program, reclaim, source_vm,
    value, vm,
};
use light_cljs::analyzer::{AnalysisOptions, analyze_named_with_macro_warnings};
use light_cljs::{ApplicationOptions, MacroHost, OptimizationLevel, parse, prepare_owned_application};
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
            nodes: 500000, values: 4194304, units: 4194304, properties: 4194304,
            work: 4611686018427387904, steps: 4611686018427387904, frames: 10000,
            stack: 4194304, shapes: 4194304, conts: 4194304, code: 16777216, buffer_bytes: 67108864,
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
    assert!(ok, "compile failed for JS len={}", src.len());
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

fn eval_one(src: &str, limit: i64) -> (String, String, i64) {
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
    let outcome = source_vm::run__ref_Job_i64(&mut job, limit);
    let num = if value::is_number(job.result) { value::num(job.result) as i64 } else { 0 };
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

fn compile_cljs_adv(src: &str) -> String {
    let tree = parse(src).expect("parse cljs");
    let mut host = MacroHost::new();
    let mut warnings = Vec::new();
    let prog = analyze_named_with_macro_warnings(
        "<e2e>.cljc",
        src,
        &tree,
        &mut host,
        AnalysisOptions::default(),
        &mut warnings,
    )
    .expect("analyze cljs");
    let prepared = prepare_owned_application(prog, ApplicationOptions::new(OptimizationLevel::Advanced));
    prepared.emit_js()
}

struct Case {
    name: &'static str,
    src: &'static str,
}

fn builtin_cases() -> &'static [Case] {
    &[
        Case { name: "global-isnan-inf", src: "isNaN(NaN) + ',' + isNaN('x') + ',' + isFinite(42) + ',' + isFinite(Infinity);" },
        Case { name: "global-parse-int", src: "parseInt(' 0xff') + ',' + parseInt('1010', 2) + ',' + parseInt('42px', 10);" },
        Case { name: "global-parse-float", src: "parseFloat(' 3.14xyz') + ',' + parseFloat('-1e2');" },
        Case { name: "global-uri", src: "decodeURIComponent(encodeURIComponent('a b/c?d=é')) + '|' + decodeURI(encodeURI('http://x.com/a b?c=1'));" },
        Case { name: "global-escape", src: "unescape(escape('hi café!')) + '|' + escape('A B');" },
        Case { name: "global-coercions", src: "Boolean('') + ',' + Boolean('0') + ',' + Number(' 42 ') + ',' + String(123);" },
        Case { name: "obj-keys-vals", src: "Object.keys({a:1,b:2,c:3}).join(',') + '|' + Object.values({a:1,b:2,c:3}).join(',');" },
        Case { name: "obj-entries-from", src: "let o = Object.fromEntries(Object.entries({x:10,y:20})); o.x + o.y;" },
        Case { name: "obj-assign", src: "let o = Object.assign({a:1}, {b:2,a:3}, {c:4}); o.a * 100 + o.b * 10 + o.c;" },
        Case { name: "obj-create-proto", src: "let p = { v: 7 }; let o = Object.create(p); (Object.getPrototypeOf(o) === p ? 10 : 0) + o.v;" },
        Case { name: "obj-freeze-seal", src: "let o = { a: 1 }; Object.freeze(o); o.a = 9; (Object.isFrozen(o) ? 100 : 0) + (Object.isSealed(o) ? 10 : 0) + o.a;" },
        Case { name: "obj-define-get-set", src: "let o = { _v: 5 }; Object.defineProperty(o, 'v', { get() { return this._v * 2; }, set(x) { this._v = x + 1; } }); o.v = 10; o.v;" },
        Case { name: "obj-has-own", src: "let p = { a: 1 }; let o = Object.create(p); o.b = 2; Object.hasOwn(o, 'b') + ',' + Object.hasOwn(o, 'a') + ',' + o.hasOwnProperty('b');" },
        Case { name: "obj-is", src: "Object.is(NaN, NaN) + ',' + Object.is(0, -0) + ',' + Object.is(-0, -0);" },
        Case { name: "obj-to-str-tag", src: "Object.prototype.toString.call([]) + '|' + Object.prototype.toString.call({}) + '|' + Object.prototype.toString.call(null);" },
        Case { name: "obj-get-own-descs", src: "let d = Object.getOwnPropertyDescriptor({ a: 42 }, 'a'); d.value + ',' + d.writable + ',' + d.enumerable + ',' + d.configurable;" },
        Case { name: "obj-own-names-syms", src: "let s = Symbol('k'); let o = { a: 1 }; o[s] = 2; Object.getOwnPropertyNames(o).join(',') + '|' + Object.getOwnPropertySymbols(o).length;" },
        Case { name: "arr-is-of-from", src: "Array.isArray([]) + ',' + Array.isArray({}) + ',' + Array.of(1,2,3).join('-') + ',' + Array.from('abc').join(':');" },
        Case { name: "arr-from-map", src: "Array.from([1,2,3], (x, i) => x * 10 + i).join(',');" },
        Case { name: "arr-push-pop-shift", src: "let a = [1, 2]; a.push(3, 4); let p = a.pop(); let s = a.shift(); a.unshift(9); a.join(',') + '|' + p + '|' + s;" },
        Case { name: "arr-slice-splice", src: "let a = [1, 2, 3, 4, 5]; let sl = a.slice(1, -1); let sp = a.splice(1, 2, 9, 8); sl.join(',') + '|' + sp.join(',') + '|' + a.join(',');" },
        Case { name: "arr-concat-flat", src: "[1, [2, 3]].concat([4, [5]]).flat().join(',');" },
        Case { name: "arr-find-index-inc", src: "let a = [10, 20, NaN, 20]; a.indexOf(20) + ',' + a.lastIndexOf(20) + ',' + a.includes(NaN) + ',' + a.find(x => x > 15) + ',' + a.findIndex(x => x > 15);" },
        Case { name: "arr-rev-fill", src: "[1,2,3].reverse().join(',') + '|' + [0,0,0,0].fill(7, 1, 3).join(',');" },
        Case { name: "arr-map-filt-red", src: "[1,2,3,4,5,6].map(x => x * x).filter(x => x % 2 === 0).reduce((a, b) => a + b, 0);" },
        Case { name: "arr-red-right-some", src: "['a','b','c'].reduceRight((a, b) => a + b, '') + '|' + [1,2,3].some(x => x > 2) + '|' + [1,2,3].every(x => x > 0);" },
        Case { name: "arr-sort", src: "[10, 2, 30, 1, 5].sort((a, b) => a - b).join(',') + '|' + ['c','a','b'].sort().join(',');" },
        Case { name: "str-from-codes", src: "String.fromCharCode(65, 66, 67) + '|' + String.fromCodePoint(0x1f600).length;" },
        Case { name: "str-slice-sub", src: "'abcdef'.slice(1, -1) + '|' + 'abcdef'.substring(4, 2) + '|' + 'abc'.charAt(1) + '|' + 'A'.charCodeAt(0);" },
        Case { name: "str-search", src: "'hello world hello'.indexOf('hello', 1) + ',' + 'hello world hello'.lastIndexOf('hello') + ',' + 'abc'.startsWith('ab') + ',' + 'abc'.endsWith('bc') + ',' + 'abc'.includes('b');" },
        Case { name: "str-split-trim", src: "'  a,b,c  '.trim().split(',').join('-') + '|' + '  hi  '.trimStart() + '|' + '  hi  '.trimEnd();" },
        Case { name: "str-case-rep-pad", src: "'AbC'.toLowerCase() + '|' + 'AbC'.toUpperCase() + '|' + 'x'.repeat(3) + '|' + '7'.padStart(3, '0') + '|' + '7'.padEnd(3, '.');" },
        Case { name: "str-replace-concat", src: "'a-b-b'.replace('b', 'X') + '|' + 'a-b-b'.replaceAll('b', 'X') + '|' + 'hi'.concat(' ', 'there');" },
        Case { name: "str-code-point", src: "'😀'.codePointAt(0) + ',' + '😀'.slice(0, 1).length;" },
        Case { name: "num-predicates", src: "Number.isFinite(1) + ',' + Number.isFinite(Infinity) + ',' + Number.isInteger(3.0) + ',' + Number.isInteger(3.1) + ',' + Number.isNaN(NaN) + ',' + Number.isNaN('NaN') + ',' + Number.isSafeInteger(9007199254740991);" },
        Case { name: "num-format", src: "(255).toString(16) + '|' + (3.14159).toFixed(2) + '|' + Number.MAX_SAFE_INTEGER;" },
        Case { name: "math-basic", src: "Math.abs(-5) + ',' + Math.ceil(1.2) + ',' + Math.floor(1.8) + ',' + Math.round(2.5) + ',' + Math.trunc(-2.9) + ',' + Math.sign(-9);" },
        Case { name: "math-advanced", src: "Math.min(3,1,2) + ',' + Math.max(3,1,2) + ',' + Math.imul(0xffffffff, 5) + ',' + Math.clz32(1) + ',' + Math.pow(2, 10) + ',' + Math.sqrt(81) + ',' + Math.log2(1024);" },
        Case { name: "math-fround", src: "Math.fround(1.337) + ',' + Math.f16round(1.337);" },
        Case { name: "date-iso-utc", src: "let d = new Date('2026-12-25T13:25:56.789Z'); d.toISOString() + '|' + d.toUTCString() + '|' + d.getUTCFullYear() + '-' + d.getUTCMonth() + '-' + d.getUTCDate() + '-' + d.getUTCDay();" },
        Case { name: "date-parse-utc-fn", src: "Date.parse('1970-01-01T00:00:00Z') + ',' + Date.UTC(2026, 0, 1, 0, 0, 0, 0);" },
        Case { name: "regexp-test-exec", src: "let r = /([a-z]+)-([0-9]+)/; let m = r.exec('123 abc-42 xyz'); r.test('foo-9') + '|' + m[0] + '|' + m[1] + '|' + m[2] + '|' + m.index;" },
        Case { name: "regexp-global-escape", src: "let r = new RegExp('ab', 'g'); let c = 0; while (r.test('abxabyab')) c++; c + '|' + RegExp.escape('a.b+c?');" },
        Case { name: "regexp-str-match", src: "'foo123bar'.match(/[0-9]+/)[0];" },
        Case { name: "bigint-arith", src: "((12345678901234567890n + 98765432109876543210n) * 2n).toString();" },
        Case { name: "bigint-narrow-cmp", src: "BigInt.asIntN(8, 200n) + ',' + BigInt.asUintN(8, -1n) + ',' + (10n === 10n) + ',' + (10n == 10) + ',' + (10n < 11);" },
        Case { name: "fn-call-apply-bind", src: "function f(a, b) { return this.x + a + b; } let o = { x: 100 }; f.call(o, 20, 3) + f.apply(o, [1, 2]) + f.bind(o, 10)(5);" },
        Case { name: "reflect-ops", src: "let o = { a: 1 }; Reflect.set(o, 'b', 2); Reflect.get(o, 'a') + Reflect.get(o, 'b') + (Reflect.has(o, 'b') ? 10 : 0) + Reflect.ownKeys(o).length;" },
        Case { name: "map-set-ops", src: "let m = new Map([['a', 1]]); m.set('b', 2); m.set(NaN, 3); let s = new Set([1, 2, 2, 3]); s.add(4); s.delete(1); m.get('b') + m.get(NaN) + m.size + s.size + (s.has(4) ? 10 : 0);" },
        Case { name: "sym-for-key", src: "let a = Symbol.for('k'); let b = Symbol.for('k'); let c = Symbol('k'); (a === b) + ',' + (a === c) + ',' + Symbol.keyFor(a) + ',' + Symbol.keyFor(c) + ',' + c.toString();" },
        Case { name: "json-roundtrip", src: "let v = JSON.parse('{\"a\":1,\"b\":[true,false,null,\"hi\\\\n!\"]}'); JSON.stringify(v);" },
        Case { name: "json-error-catch", src: "let msg = ''; try { JSON.parse('{bad'); } catch (e) { msg = e.name; } msg;" },
        Case { name: "spread-obj-rest", src: "let a = { x: 1, y: 2 }; let b = { ...a, y: 3, z: 4 }; b.x * 100 + b.y * 10 + b.z;" },
        Case { name: "error-ctor", src: "let e = new TypeError('oops'); e.toString();" },
    ]
}

fn cljs_cases() -> &'static [Case] {
    &[
        Case { name: "add", src: "(+ 1 2)" },
        Case { name: "let-arith", src: "(let [x 10 y 32] (+ x y))" },
        Case { name: "fn-recur", src: "(loop [i 0 s 0] (if (= i 100) s (recur (inc i) (+ s i))))" },
        Case { name: "higher-order", src: "((fn [f x] (f (f x))) (fn [n] (+ (* n 2) 1)) 3)" },
        Case { name: "if-cond", src: "(cond (= 1 2) 10 (< 3 5) 42 :else 99)" },
        Case { name: "str-concat", src: "(str \"hi\" \"-\" 42 \"-\" true)" },
        Case { name: "vec-count-nth", src: "(let [v [10 20 30 40]] (+ (count v) (nth v 2)))" },
        Case { name: "vec-conj", src: "(count (conj (conj [1 2] 3) 4))" },
        Case { name: "map-get-assoc", src: "(let [m (assoc {:a 1 :b 2} :c 40)] (+ (get m :b) (get m :c)))" },
        Case { name: "reduce-vec", src: "(reduce + 0 [1 2 3 4 5])" },
        Case { name: "map-reduce", src: "(reduce + 0 (map inc [1 2 3 4 5]))" },
        Case { name: "filter-reduce", src: "(reduce + 0 (filter even? [1 2 3 4 5 6]))" },
        Case { name: "keyword-lookup", src: "(:b {:a 1 :b 42 :c 3})" },
        Case { name: "apply-plus", src: "(apply + [10 20 30 40])" },
        Case { name: "js-array-ops", src: "(let [a (array 1 2 3)] (.push a 4) (aget a 3))" },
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

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let mut arena = IsolateArena::new(512 * 1024 * 1024).expect("arena");
    let mut out = Vec::new();
    arena.with(|| match mode {
        "builtins" => {
            for (idx, c) in builtin_cases().iter().enumerate() {
                let (status, val, _) = eval_one(c.src, 10_000_000);
                let _ = writeln!(out, "js {idx} {} status={status} val={val}", c.name);
            }
        }
        "cljs-e2e" => {
            for (idx, c) in cljs_cases().iter().enumerate() {
                let js = compile_cljs_adv(c.src);
                let (status, val, _) = eval_one(&js, 20_000_000);
                let _ = writeln!(out, "cljs {idx} {} status={status} val={val}", c.name);
            }
        }
        "bench" => {
            bench_gsp(
                "let a = []; for (let i = 0; i < 200; i++) a.push(i); let s = 0; for (let r = 0; r < 10; r++) s += a.map(x => x + 1).filter(x => x % 2 === 0).reduce((p, q) => p + q, 0); s;",
                "vm-builtins-arr",
                &mut out,
            );
            let cljs_js = compile_cljs_adv("(reduce + 0 (map inc [1 2 3 4 5 6 7 8 9 10]))");
            bench_gsp(&cljs_js, "vm-cljs-reduce", &mut out);
        }
        other => {
            eprintln!("unknown mode: {other}");
            std::process::exit(2);
        }
    });
    io::stdout().write_all(&out).expect("write stdout");
}
