// Differential oracle for Stage 7K: pure runtime codecs
// (`date_strings`, `date::iso_string`, `uri`, `bigint`) against Rust `bbp-vm`.
use bbp_host::IsolateArena;
use bbp_host::bbp_rt::ArenaVec;
use bbp_host::bbp_vm::{
    bigint, compiler_atom, compiler_chunks, compiler_comparison, compiler_dispatch,
    compiler_fields, compiler_folds, compiler_hash, compiler_intrinsics, compiler_reduce,
    compiler_registry, compiler_trie, compiler_values, compiler_vector, date, date_strings,
    descriptor_export, descriptor_import, integer, realm, reclaim, source_vm, uri, value, vm,
};
use std::io::{self, Write};
use std::time::Instant;

fn make_heap() -> source_vm::Heap {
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
        code: source_vm::Code::default(),
        identity: 0,
        limits: source_vm::Limits {
            nodes: 100000, values: 1048576, units: 4194304, properties: 1048576,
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

fn make_job<'a>(heap: &'a mut source_vm::Heap) -> source_vm::Job<'a> {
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

fn val_utf8(heap: &source_vm::Heap, v: value::Value) -> String {
    let n = source_vm::str_len(heap, v);
    let mut u = Vec::with_capacity(n as usize);
    for i in 0..n {
        u.push(source_vm::unit(heap, v, i));
    }
    String::from_utf16_lossy(&u)
}

fn fmt_u16_hex(u: &[u16]) -> String {
    let mut parts = Vec::with_capacity(u.len());
    for &c in u {
        parts.push(format!("{c:04x}"));
    }
    parts.join(",")
}

fn bits_hex(x: f64) -> String {
    // Canonicalize NaN bit patterns to 0x7ff8000000000000 for cross-engine comparison
    let b = if x.is_nan() { 0x7ff8_0000_0000_0000u64 } else { x.to_bits() };
    format!("{b:016x}")
}

fn date_parse_inputs() -> Vec<Vec<u16>> {
    let strs: &[&str] = &[
        "1970-01-01",
        "1970-01-01T00:00:00Z",
        "1970-01-01T00:00:00.000Z",
        "2026-12-25T13:25:56.789Z",
        "  2026-12-25T13:25:56+02:30  ",
        "2026-12-25T13:25:56-07:00",
        "2026-12-25 13:25:56-0700",
        "2026-12-25T24:00:00.000Z",
        "2026-12-25T24:00:00.001Z",
        "2026-12-25T24:01:00Z",
        "2026-02-28T23:59:59.9Z",
        "2024-02-29T12:34:56.12Z",
        "2026-06",
        "2026",
        "+000000-01-01T00:00:00Z",
        "-000000-01-01T00:00:00Z",
        "-000001-01-01T00:00:00Z",
        "+275760-09-13T00:00:00.000Z",
        "+275760-09-13T00:00:00.001Z",
        "-271821-04-20T00:00:00.000Z",
        "-271821-04-19T23:59:59.999Z",
        "Thu, 01 Jan 1970 00:00:00 GMT",
        "Fri, 25 Dec 2026 13:25:56 GMT",
        "thu, 01 jan 1970 00:00:00 gmt",
        "Thu Jan 01 1970 00:00:00 GMT+0000 (Coordinated Universal Time)",
        "Fri Dec 25 2026 13:25:56 GMT+05:30 (Coordinated Universal Time)",
        "Wed Dec 31 -0001 23:59:59 GMT",
        "Mon, 15 Jun 2026 08:09:10 GMT-04:00",
        "2026-13-01",
        "2026-00-01",
        "2026-01-32",
        "2026-01-00",
        "2026-01-01T25:00:00Z",
        "2026-01-01T12:60:00Z",
        "2026-01-01T12:00:60Z",
        "2026-01-01T12:00:00.Z",
        "2026-01-01T12:00:00+24:00",
        "2026-01-01T12:00:00+00:60",
        "2026-01-01 extra",
        "not-a-date",
        "",
        "\u{00a0}2020-01-02\u{feff}",
        "2026-01-01T00:00:00.123456Z",
        "2026-01-01t12:30z",
    ];
    strs.iter().map(|s| s.encode_utf16().collect()).collect()
}

fn date_format_inputs() -> Vec<f64> {
    vec![
        0.0, -0.0, 1000.0, -1000.0, 86_400_000.0, -86_400_000.0,
        1_798_205_156_789.0, -62_167_219_200_000.0, -62_167_219_200_001.0,
        253_402_300_799_999.0, 253_402_300_800_000.0,
        8.64e15, -8.64e15, 8.64e15 + 1.0, -8.64e15 - 1.0,
        f64::NAN, f64::INFINITY, f64::NEG_INFINITY,
    ]
}

fn uri_inputs() -> Vec<Vec<u16>> {
    let mut v: Vec<Vec<u16>> = Vec::new();
    let strs: &[&str] = &[
        "", "abcXYZ0123-_.!~*'()", ";/?:@&=+$,#", "hello world", "a+b=c&d=e/f?g#h",
        "café", "日本語", "😀🚀", "a\u{0080}b\u{07ff}c\u{0800}d\u{ffff}e",
        "%20", "%2f", "%2F", "%3B%2F%3F%3A%40%26%3D%2B%24%2C%23",
        "%C3%A9", "%E6%97%A5%E6%9C%AC%E8%AA%9E", "%F0%9F%98%80",
        "%u0041%u3042%uD83D%uDE00", "%2", "%ZZ", "%", "%u123", "%uGGGG",
        "%C0%AF", "%E0%80%AF", "%F0%80%80%AF", "%ED%A0%80", "%F4%90%80%80",
        "%C2%41", "%E2%82", "%F0%9F%98", "100%25 ok", "A@B+C/D*E-F_G.H",
        "\u{0000}\u{001f}\u{007f}", "%00%1F%7F", "\u{2028}\u{2029}\u{feff}",
        "http://example.com/path?q=a b&r=café#frag",
        "%61%62%63", "%C2%A0", "%EF%BB%BF", "%2520",
        "plain_text_1234", "a/b/c?x=1&y=2", "%e2%82%ac",
        "%80", "%FF", "%BF",
    ];
    for s in strs {
        v.push(s.encode_utf16().collect());
    }
    // Lone surrogates
    v.push(vec![0xD800]);
    v.push(vec![0xDBFF]);
    v.push(vec![0xDC00]);
    v.push(vec![0xDFFF]);
    v.push(vec![b'a' as u16, 0xD83D, b'b' as u16]);
    v.push(vec![0xDE00, 0xD83D]);
    v.push(vec![0xD83D, 0xDE00, 0xD83D]);
    v
}

fn bigint_parse_inputs() -> Vec<Vec<u16>> {
    let strs: &[&str] = &[
        "", "   ", "\t\n\r\u{00a0}\u{feff}", "0", "-0", "+0", "1", "-1", "+1",
        "42", "-42", "9007199254740993", "-9007199254740993",
        "1234567890123456789012345678901234567890",
        "-9876543210987654321098765432109876543210",
        "0x0", "0x10", "0Xff", "0xdeadBEEF", "0x123456789abcdef0123456789abcdef0",
        "0o0", "0o77", "0O755", "0o1234567012345670",
        "0b0", "0b1", "0B101010", "0b111111111111111111111111111111111",
        "  12345  ", "  -0  ", "  +999  ",
        "-0x10", "+0x10", "-0b10", "-0o10", "0x", "0b", "0o", "+", "-",
        "12a", "0b2", "0o8", "1.0", "1e5", "1_000", "abc", "0x1g",
        "00000000000000000000001234",
        "999999999999999999999999999999999999999999999999999999999999",
    ];
    strs.iter().map(|s| s.encode_utf16().collect()).collect()
}

fn fnv_bytes(mut h: u64, bs: &[u8]) -> u64 {
    for &b in bs {
        h ^= b as u64;
        h = h.wrapping_mul(1099511628211u64);
    }
    h
}

fn fnv_u16(mut h: u64, us: &[u16]) -> u64 {
    for &u in us {
        h ^= u as u64;
        h = h.wrapping_mul(1099511628211u64);
    }
    h
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let mut arena = IsolateArena::new(256 * 1024 * 1024).expect("arena");
    let mut out = Vec::new();
    arena.with(|| {
        let mut heap = make_heap();
        match mode {
            "date" => {
                for (i, u) in date_parse_inputs().iter().enumerate() {
                    let sv = source_vm::string(&mut heap, u);
                    let t = date_strings::parse_date(&mut heap, sv);
                    let _ = writeln!(out, "dp {i} {}", bits_hex(t));
                }
                let mut job = make_job(&mut heap);
                for (i, &t) in date_format_inputs().iter().enumerate() {
                    job.heap.fault = source_vm::Fault::None;
                    let iso = date::iso_string(&mut job, t);
                    let iso_s = if job.heap.fault == source_vm::Fault::None {
                        format!("ok:{}", val_utf8(job.heap, iso))
                    } else {
                        "err".to_owned()
                    };
                    let fmts = [
                        ("full", realm::Builtin::DatePrototypeToString),
                        ("date", realm::Builtin::DatePrototypeToDateString),
                        ("time", realm::Builtin::DatePrototypeToTimeString),
                        ("utc", realm::Builtin::DatePrototypeToUTCString),
                    ];
                    let mut parts = Vec::new();
                    for (name, b) in fmts {
                        job.heap.fault = source_vm::Fault::None;
                        let s = date_strings::date_text(&mut job, b, t);
                        parts.push(format!("{name}={}", val_utf8(job.heap, s)));
                    }
                    let _ = writeln!(out, "df {i} iso={iso_s} {}", parts.join(" | "));
                }
            }
            "uri" => {
                for (i, u) in uri_inputs().iter().enumerate() {
                    let sv = source_vm::string(&mut heap, u);
                    let modes: &[(&str, bool, bool, bool)] = &[
                        ("enc", true, false, false),
                        ("encc", true, false, true),
                        ("esc", true, true, false),
                        ("dec", false, false, false),
                        ("decc", false, false, true),
                        ("unesc", false, true, false),
                    ];
                    let mut parts = Vec::new();
                    for &(name, enc, leg, comp) in modes {
                        heap.fault = source_vm::Fault::None;
                        let mut buf = ArenaVec::new();
                        let ok = if enc {
                            uri::encode_uri(&mut heap, sv, leg, comp, &mut buf)
                        } else {
                            uri::decode_uri(&mut heap, sv, leg, comp, &mut buf)
                        };
                        if ok && heap.fault == source_vm::Fault::None {
                            parts.push(format!("{name}=ok:{}", fmt_u16_hex(&buf[..])));
                        } else {
                            parts.push(format!("{name}=err"));
                        }
                    }
                    let _ = writeln!(out, "u {i} {}", parts.join(" "));
                }
            }
            "bigint" => {
                let inputs = bigint_parse_inputs();
                for (i, u) in inputs.iter().enumerate() {
                    let sv = source_vm::string(&mut heap, u);
                    let mut n = integer::Int { negative: false, d: ArenaVec::new() };
                    heap.fault = source_vm::Fault::None;
                    let ok = bigint::big_parse(&mut heap, sv, &mut n);
                    if ok && heap.fault == source_vm::Fault::None {
                        let bv = bigint::big_write(&mut heap, &n);
                        let mut s10 = ArenaVec::new();
                        bigint::big_format(&heap, bv, 10, &mut s10);
                        let mut s16 = ArenaVec::new();
                        bigint::big_format(&heap, bv, 16, &mut s16);
                        let mut s2 = ArenaVec::new();
                        bigint::big_format(&heap, bv, 2, &mut s2);
                        let mut s36 = ArenaVec::new();
                        bigint::big_format(&heap, bv, 36, &mut s36);
                        let f = bigint::big_number(&heap, bv);
                        let _ = writeln!(
                            out,
                            "bp {i} ok b10={} b16={} b2={} b36={} f64={}",
                            String::from_utf8_lossy(&s10[..]),
                            String::from_utf8_lossy(&s16[..]),
                            String::from_utf8_lossy(&s2[..]),
                            String::from_utf8_lossy(&s36[..]),
                            bits_hex(f)
                        );
                    } else {
                        let _ = writeln!(out, "bp {i} err");
                    }
                }
                // asIntN / asUintN
                let vals = ["0", "1", "-1", "127", "128", "-128", "-129", "255", "256",
                    "9223372036854775807", "-9223372036854775808",
                    "123456789012345678901234567890", "-123456789012345678901234567890"];
                let widths = [0i64, 1, 8, 64, 128];
                for (vi, vs) in vals.iter().enumerate() {
                    let u: Vec<u16> = vs.encode_utf16().collect();
                    let sv = source_vm::string(&mut heap, &u);
                    let mut n = integer::Int { negative: false, d: ArenaVec::new() };
                    assert!(bigint::big_parse(&mut heap, sv, &mut n));
                    for &w in &widths {
                        let mut si = integer::Int { negative: false, d: ArenaVec::new() };
                        integer::narrow(&mut si, &n, w, false);
                        let mut su = integer::Int { negative: false, d: ArenaVec::new() };
                        integer::narrow(&mut su, &n, w, true);
                        let mut b1 = ArenaVec::new();
                        integer::format_digits(&mut si, 10, &mut b1);
                        let mut b2 = ArenaVec::new();
                        integer::format_digits(&mut su, 10, &mut b2);
                        let _ = writeln!(
                            out,
                            "bn {vi} w={w} i={} u={}",
                            String::from_utf8_lossy(&b1[..]),
                            String::from_utf8_lossy(&b2[..])
                        );
                    }
                }
                // Binary & unary ops
                let pairs: &[(&str, &str)] = &[
                    ("12345678901234567890", "98765432109876543210"),
                    ("-12345678901234567890", "98765432109876543210"),
                    ("12345678901234567890", "-98765432109876543210"),
                    ("-99999999999999999999", "-1234567890"),
                    ("0", "42"),
                    ("42", "5"),
                ];
                let ops = [7i64, 8, 9, 33, 34, 63, 64, 65];
                for (pi, &(as_, bs_)) in pairs.iter().enumerate() {
                    let ua: Vec<u16> = as_.encode_utf16().collect();
                    let ub: Vec<u16> = bs_.encode_utf16().collect();
                    let sa = source_vm::string(&mut heap, &ua);
                    let sb = source_vm::string(&mut heap, &ub);
                    let mut na = integer::Int { negative: false, d: ArenaVec::new() };
                    let mut nb = integer::Int { negative: false, d: ArenaVec::new() };
                    assert!(bigint::big_parse(&mut heap, sa, &mut na));
                    assert!(bigint::big_parse(&mut heap, sb, &mut nb));
                    let ba = bigint::big_write(&mut heap, &na);
                    let bb = bigint::big_write(&mut heap, &nb);
                    for &op in &ops {
                        heap.fault = source_vm::Fault::None;
                        let r = bigint::big_binary(&mut heap, op, ba, bb);
                        if heap.fault == source_vm::Fault::None && value::is_bigint(r) {
                            let mut buf = ArenaVec::new();
                            bigint::big_format(&heap, r, 10, &mut buf);
                            let _ = writeln!(out, "bo {pi} op={op} {}", String::from_utf8_lossy(&buf[..]));
                        } else {
                            let _ = writeln!(out, "bo {pi} op={op} err");
                        }
                    }
                    // shifts and pow with small RHS
                    let mut p5 = integer::Int { negative: false, d: ArenaVec::new() };
                    p5.d.push(5);
                    let bp5 = bigint::big_write(&mut heap, &p5);
                    for &op in &[66i64, 67, 70] {
                        heap.fault = source_vm::Fault::None;
                        let r = bigint::big_binary(&mut heap, op, ba, bp5);
                        let mut buf = ArenaVec::new();
                        bigint::big_format(&heap, r, 10, &mut buf);
                        let _ = writeln!(out, "bs {pi} op={op} {}", String::from_utf8_lossy(&buf[..]));
                    }
                    // unary: neg(35), bitnot(69), inc(113), dec(114)
                    for &op in &[35i64, 69, 113, 114] {
                        heap.fault = source_vm::Fault::None;
                        let r = bigint::big_unary(&mut heap, op, ba);
                        let mut buf = ArenaVec::new();
                        bigint::big_format(&heap, r, 10, &mut buf);
                        let _ = writeln!(out, "bu {pi} op={op} {}", String::from_utf8_lossy(&buf[..]));
                    }
                }
            }
            "bench" => {
                let d_inputs = date_parse_inputs();
                let d_vals: Vec<value::Value> = d_inputs.iter().map(|u| source_vm::string(&mut heap, u)).collect();
                let mut best_d = u64::MAX;
                let mut chk_d = 0u64;
                for _ in 0..5 {
                    let t0 = Instant::now();
                    let mut h = 14695981039346656037u64;
                    for _ in 0..2000 {
                        for &sv in &d_vals {
                            let t = date_strings::parse_date(&mut heap, sv);
                            let b = if t.is_nan() { 0x7ff8_0000_0000_0000u64 } else { t.to_bits() };
                            h ^= b;
                            h = h.wrapping_mul(1099511628211u64);
                        }
                    }
                    chk_d = h;
                    let dt = t0.elapsed().as_nanos() as u64;
                    if dt < best_d { best_d = dt; }
                }
                let _ = writeln!(out, "bench date-parse-fmt ms={:.3} checksum={chk_d}", best_d as f64 / 1_000_000.0);

                let u_inputs = uri_inputs();
                let u_vals: Vec<value::Value> = u_inputs.iter().map(|u| source_vm::string(&mut heap, u)).collect();
                let mut best_u = u64::MAX;
                let mut chk_u = 0u64;
                for _ in 0..5 {
                    let t0 = Instant::now();
                    let mut h = 14695981039346656037u64;
                    for _ in 0..500 {
                        for &sv in &u_vals {
                            heap.fault = source_vm::Fault::None;
                            let mut buf = ArenaVec::new();
                            if uri::encode_uri(&mut heap, sv, false, true, &mut buf) {
                                h = fnv_u16(h, &buf[..]);
                            }
                        }
                    }
                    chk_u = h;
                    let dt = t0.elapsed().as_nanos() as u64;
                    if dt < best_u { best_u = dt; }
                }
                let _ = writeln!(out, "bench uri-codec ms={:.3} checksum={chk_u}", best_u as f64 / 1_000_000.0);

                let b_inputs = bigint_parse_inputs();
                let b_vals: Vec<value::Value> = b_inputs.iter().map(|u| source_vm::string(&mut heap, u)).collect();
                let mut best_b = u64::MAX;
                let mut chk_b = 0u64;
                for _ in 0..5 {
                    let t0 = Instant::now();
                    let mut h = 14695981039346656037u64;
                    for _ in 0..500 {
                        for &sv in &b_vals {
                            let mut n = integer::Int { negative: false, d: ArenaVec::new() };
                            if bigint::big_parse(&mut heap, sv, &mut n) {
                                let mut buf = ArenaVec::new();
                                integer::format_digits(&mut n, 10, &mut buf);
                                h = fnv_bytes(h, &buf[..]);
                            }
                        }
                    }
                    chk_b = h;
                    let dt = t0.elapsed().as_nanos() as u64;
                    if dt < best_b { best_b = dt; }
                }
                let _ = writeln!(out, "bench bigint-ops ms={:.3} checksum={chk_b}", best_b as f64 / 1_000_000.0);
            }
            other => {
                eprintln!("unknown mode: {other}");
                std::process::exit(2);
            }
        }
    });
    io::stdout().write_all(&out).expect("write stdout");
}
