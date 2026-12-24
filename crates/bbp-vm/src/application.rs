// Emitted from crates/big-boy-pants-js/src/application.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Export {
    pub requested: bool,
    pub id: crate::value::Value,
    pub frame: crate::value::Value,
    pub nodes: crate::value::Value,
    pub depth: crate::value::Value,
}
unsafe impl bbp_rt::Pod for Export {}
impl Default for Export {
    fn default() -> Self {
        Self {
            requested: false,
            id: crate::value::js_undefined(),
            frame: crate::value::js_undefined(),
            nodes: crate::value::js_undefined(),
            depth: crate::value::js_undefined(),
        }
    }
}

pub fn freeze(input_path: &[u8], output_path: &[u8]) {
    let mut code: crate::source_vm::Code = crate::source_vm::Code { source_bytes: bbp_rt::ArenaVec::new(), functions: bbp_rt::ArenaVec::new(), constants: bbp_rt::ArenaVec::new(), children: bbp_rt::ArenaVec::new(), units: bbp_rt::ArenaVec::new(), strings: bbp_rt::ArenaVec::new(), valid: false, error: crate::vm::LoadError::None, error_pc: -1i64, ins: bbp_rt::ArenaVec::new(), decoded: 0i64, depths: bbp_rt::ArenaVec::new(), deep_depths: bbp_rt::ArenaVec::new(), spans: bbp_rt::ArenaVec::new(), span_meta: bbp_rt::ArenaVec::new(), image: bbp_rt::ArenaVec::new(), cold: bbp_rt::ArenaVec::new(), aot_enabled: false, heights: bbp_rt::ArenaVec::new(), sites: bbp_rt::ArenaVec::new(), site_sources: bbp_rt::ArenaVec::new(), site_records: bbp_rt::ArenaVec::new(), patterns: bbp_rt::ArenaVec::new(), pattern_ops: bbp_rt::ArenaVec::new(), };
    let mut heap: crate::source_vm::Heap = crate::source_vm::Heap { omitted: 0i64, fills: bbp_rt::ArenaVec::new(), filled: bbp_rt::ArenaVec::new(), clean_object_shape: 0u32, field_cache: bbp_rt::ArenaVec::new(), resolution: crate::source_vm::ResolutionState { watch_words: 0i64, completed_epoch: 0u32, completed_end: 0i64, proto_epoch: 1u32, cache_epoch: 1u32, root_epoch: 1u32, spread_epoch_both: 0u32, spread_epoch_iter: 0u32, demand_watch: -1i64, external_watch: -1i64, names_watch: -1i64, root_view: crate::source_vm::RootView { shape: 0u32, overlay: -1i32, cursor: -1i32, frontier: -1i32, reads: -1i32, epoch: -1i32, }, }, demand_sites: bbp_rt::ArenaVec::new(), name_sites: bbp_rt::ArenaVec::new(), shape_sites_cache: bbp_rt::ArenaVec::new(), dictionary_sites: bbp_rt::ArenaVec::new(), dict_dir: bbp_rt::ArenaVec::new(), dict_buckets: bbp_rt::ArenaVec::new(), proto_watch: bbp_rt::ArenaVec::new(), proto_sites: bbp_rt::ArenaVec::new(), method_sites: bbp_rt::ArenaVec::new(), lexical_misses: bbp_rt::ArenaVec::new(), root_sites: bbp_rt::ArenaVec::new(), transition_cache: bbp_rt::ArenaVec::new(), initializers: bbp_rt::ArenaVec::new(), dictionary_revision: 0i64, pattern_cache: bbp_rt::ArenaVec::new(), pattern_chars: bbp_rt::ArenaVec::new(), tokens: bbp_rt::ArenaVec::new(), released: bbp_rt::ArenaVec::new(), intrinsics: bbp_rt::ArenaVec::new(), intrinsic_keys: crate::compiler_intrinsics::IntrinsicKeys { fields: crate::compiler_fields::CompilerFields { on: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, builtin: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, program: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, extended: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, names: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, info: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, demand: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, slots: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, mask: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, key: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, bit: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, brand_add: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, brand_has: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, brand_proto: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, global_array: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, global_object: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, global_math: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, array_is_array: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, array_from: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, math_imul: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, hooks_impl: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, hooks_ext: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, hooks_pred: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, pred_slot: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, hooks_satisfies: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, root_proxy: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, reg: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, demand_host: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, proto_slice: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, proto_ctor: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, proto_push: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, call: crate::compiler_fields::PrototypeField { owner: crate::value::js_hole(), method: crate::value::js_hole(), shape: 0u32, offset: 0i64, receiver_shape: 0u32, }, get: crate::compiler_fields::PrototypeField { owner: crate::value::js_hole(), method: crate::value::js_hole(), shape: 0u32, offset: 0i64, receiver_shape: 0u32, }, has: crate::compiler_fields::PrototypeField { owner: crate::value::js_hole(), method: crate::value::js_hole(), shape: 0u32, offset: 0i64, receiver_shape: 0u32, }, }, map_cell: crate::compiler_trie::MapCellKeys { ctor: crate::value::js_hole(), proto: crate::value::js_hole(), brand: crate::value::js_hole(), parent: crate::value::js_hole(), instance: crate::value::js_hole(), identity: crate::value::js_hole(), shape: 0u32, nil_key: crate::value::js_hole(), }, walk: crate::compiler_reduce::WalkKeys { entry: [crate::value::js_hole(); 2i64 as usize], vector: [crate::value::js_hole(); 2i64 as usize], fixed: [crate::value::js_hole(); 2i64 as usize], fn_call: crate::value::js_hole(), sequence: crate::value::js_hole(), walk: crate::value::js_hole(), integer: crate::value::js_hole(), reduced: crate::value::js_hole(), slots: crate::value::js_hole(), }, folds: crate::compiler_folds::FoldKeys { mapper: crate::value::js_hole(), filter: crate::value::js_hole(), inc: crate::value::js_hole(), dec: crate::value::js_hole(), identity: crate::value::js_hole(), odd: crate::value::js_hole(), even: crate::value::js_hole(), zero: crate::value::js_hole(), positive: crate::value::js_hole(), negative: crate::value::js_hole(), integer: crate::value::js_hole(), numeric: crate::value::js_hole(), fn_name: crate::value::js_hole(), nan: crate::value::js_hole(), parse_int: crate::value::js_hole(), parse_float: crate::value::js_hole(), }, comparison: crate::compiler_comparison::ComparisonKeys { pair_name: crate::value::js_hole(), path: crate::value::js_hole(), date: crate::value::js_hole(), count_key: crate::value::js_hole(), count_path: crate::value::js_hole(), counted: crate::value::js_hole(), equiv: crate::value::js_hole(), sequences: crate::value::js_hole(), sequential_test: crate::value::js_hole(), counted_test: crate::value::js_hole(), satisfies_fn: crate::value::js_hole(), v_count: crate::value::js_hole(), a_count: crate::value::js_hole(), m_count: crate::value::js_hole(), seq_key: crate::value::js_hole(), satisfies: crate::value::js_hole(), sets_has: crate::value::js_hole(), uuids: crate::value::js_hole(), uuids_has: crate::value::js_hole(), vars: crate::value::js_hole(), vars_has: crate::value::js_hole(), queues: crate::value::js_hole(), queues_has: crate::value::js_hole(), compared: crate::value::js_hole(), compared_key: crate::value::js_hole(), named: crate::value::js_hole(), named_key: crate::value::js_hole(), }, trie: crate::compiler_trie::TrieKeys { put: crate::value::js_hole(), writer: crate::value::js_hole(), example: crate::value::js_hole(), capacity: crate::value::js_hole(), count: crate::value::js_hole(), bitmap: crate::value::js_hole(), array: crate::value::js_hole(), edit: crate::value::js_hole(), dead: crate::value::js_hole(), persistent: crate::value::js_hole(), old: crate::value::js_hole(), entry: crate::value::js_hole(), literal: crate::value::js_hole(), example_entry: crate::value::js_hole(), value: crate::value::js_hole(), }, routing_shape: 0u32, paths: crate::compiler_values::ValuePathKeys { meta_slot: crate::value::js_hole(), extension: crate::value::js_hole(), meta_key: crate::value::js_hole(), watches: crate::value::js_hole(), method_name: crate::value::js_hole(), }, dispatch: crate::compiler_dispatch::DispatchKeys { get_key: crate::value::js_hole(), get_val: crate::value::js_hole(), maps: crate::value::js_hole(), sets: crate::value::js_hole(), maps_has: crate::value::js_hole(), sets_get: crate::value::js_hole(), array_lookup: crate::value::js_hole(), hash_lookup: crate::value::js_hole(), array_key: crate::value::js_hole(), hash_key: crate::value::js_hole(), arities: -1i64, resolved: -1i64, nth: crate::value::js_hole(), count: crate::value::js_hole(), conj: crate::value::js_hole(), from: crate::value::js_hole(), native: crate::value::js_hole(), external: crate::value::js_hole(), external_key: crate::value::js_hole(), cell: crate::value::js_hole(), dispatcher: crate::value::js_hole(), size: crate::value::js_hole(), default_name: crate::value::js_hole(), null_name: crate::value::js_hole(), bool_name: crate::value::js_hole(), array_name: crate::value::js_hole(), }, vectors: crate::compiler_vector::VectorKeys { conj_method: crate::value::js_hole(), hash_seq: crate::value::js_hole(), hash_seq_key: crate::value::js_hole(), indexed: crate::value::js_hole(), flat_set: crate::value::js_hole(), array_map: crate::value::js_hole(), hash_map: crate::value::js_hole(), view_rest: crate::value::js_hole(), sub: crate::value::js_hole(), shift: crate::value::js_hole(), root: crate::value::js_hole(), vector_seq: crate::value::js_hole(), view_next: crate::value::js_hole(), hash_method: crate::value::js_hole(), hash_test: crate::value::js_hole(), hash_path: crate::value::js_hole(), map_hash: crate::value::js_hole(), named_hash: crate::value::js_hole(), vector_hash: crate::value::js_hole(), set_hash: crate::value::js_hole(), impl_: crate::value::js_hole(), builtin_fn: crate::value::js_hole(), native_hash: crate::value::js_hole(), caller: crate::value::js_hole(), hash: crate::value::js_hole(), stored: crate::value::js_hole(), implements_key: crate::value::js_hole(), builtin: crate::value::js_hole(), number_ctor: crate::value::js_hole(), floor: crate::value::js_hole(), finite: crate::value::js_hole(), safe_integer: crate::value::js_hole(), includes: crate::value::js_hole(), hash_name: crate::value::js_hole(), mask_name: crate::value::js_hole(), marker_name: crate::value::js_hole(), arity_two: crate::value::js_hole(), minimum: crate::value::js_hole(), editor: crate::value::js_hole(), }, atoms: crate::compiler_atom::AtomKeys { ctor: crate::value::js_hole(), array_map: crate::value::js_hole(), map_proto: crate::value::js_hole(), empty_map: crate::value::js_hole(), loadable: crate::value::js_hole(), hooks: crate::value::js_hole(), is_loadable: crate::value::js_hole(), atom_proto: crate::value::js_hole(), key: crate::value::js_hole(), method: crate::value::js_hole(), builtin_fn: crate::value::js_hole(), meta: crate::value::js_hole(), validator: crate::value::js_hole(), instance_test: crate::value::js_hole(), builtin: crate::value::js_hole(), slot: crate::value::js_hole(), update: [crate::value::js_hole(); 3i64 as usize], }, hashing: crate::compiler_hash::HashKeys { pred: crate::value::js_hole(), slot: crate::value::js_hole(), drop: crate::value::js_hole(), map_test: crate::value::js_hole(), set_test: crate::value::js_hole(), vector_test: crate::value::js_hole(), list_test: crate::value::js_hole(), coll_test: crate::value::js_hole(), entry_test: crate::value::js_hole(), chunked_test: crate::value::js_hole(), entry: crate::value::js_hole(), named: crate::value::js_hole(), multi_fns: crate::value::js_hole(), multi_has: crate::value::js_hole(), sentinel: crate::value::js_hole(), math: crate::value::js_hole(), imul: crate::value::js_hole(), char_code_at: crate::value::js_hole(), entry_kind: crate::value::js_hole(), protocol_name: crate::value::js_hole(), native: crate::value::js_hole(), kinds: crate::value::js_hole(), marker: crate::value::js_hole(), }, cells: crate::compiler_intrinsics::CellKeys { indexed_seq: crate::value::js_hole(), indexed_class: crate::value::js_hole(), lazy_fn: crate::value::js_hole(), sequence: crate::value::js_hole(), chunk: crate::value::js_hole(), state: crate::value::js_hole(), atom_state: crate::value::js_hole(), record: crate::value::js_hole(), view: crate::value::js_hole(), indexed: crate::value::js_hole(), cell: crate::value::js_hole(), i: crate::value::js_hole(), vec: crate::value::js_hole(), base: crate::value::js_hole(), chunked: crate::value::js_hole(), }, registry: crate::compiler_registry::RegistryKeys { names: crate::value::js_hole(), reg: crate::value::js_hole(), demand: crate::value::js_hole(), ctor: crate::value::js_hole(), array: crate::value::js_hole(), is_array: crate::value::js_hole(), object_type: crate::value::js_hole(), at: crate::value::js_hole(), unit: crate::value::js_hole(), bundle: crate::value::js_hole(), once: crate::value::js_hole(), state: crate::value::js_hole(), ready: crate::value::js_hole(), root_proxy: crate::value::js_hole(), overlay: crate::value::js_hole(), products: crate::value::js_hole(), group: crate::value::js_hole(), order: crate::value::js_hole(), frontier: crate::value::js_hole(), cursor: crate::value::js_hole(), reads: crate::value::js_hole(), epoch: crate::value::js_hole(), result: crate::value::js_hole(), }, chunks: crate::compiler_chunks::ChunkKeys { chunk_type: crate::value::js_hole(), cons_type: crate::value::js_hole(), chunk_class: crate::value::js_hole(), cons_class: crate::value::js_hole(), comparisons: crate::value::js_hole(), count: crate::value::js_hole(), nth: crate::value::js_hole(), drop: crate::value::js_hole(), first: crate::value::js_hole(), rest: crate::value::js_hole(), next: crate::value::js_hole(), sum: crate::value::js_hole(), difference: crate::value::js_hole(), product: crate::value::js_hole(), quotient: crate::value::js_hole(), off: crate::value::js_hole(), end: crate::value::js_hole(), step: crate::value::js_hole(), hash: crate::value::js_hole(), chunk: crate::value::js_hole(), more: crate::value::js_hole(), seq_key: crate::value::js_hole(), next_key: crate::value::js_hole(), first_key: crate::value::js_hole(), rest_key: crate::value::js_hole(), nth_key: crate::value::js_hole(), count_key: crate::value::js_hole(), drop_key: crate::value::js_hole(), }, imports: crate::descriptor_import::ImportKeys { pop: crate::value::js_hole(), set_method: crate::value::js_hole(), environment: crate::value::js_hole(), character: crate::value::js_hole(), set_tag: crate::value::js_hole(), regex: crate::value::js_hole(), instant: crate::value::js_hole(), uuid: crate::value::js_hole(), queue: crate::value::js_hole(), js_array: crate::value::js_hole(), js_object: crate::value::js_hole(), slash: crate::value::js_hole(), slice: crate::value::js_hole(), generated: crate::value::js_hole(), symbol: crate::value::js_hole(), vector: crate::value::js_hole(), list: crate::value::js_hole(), empty: crate::value::js_hole(), }, descriptors: crate::descriptor_export::DescriptorKeys { nil: crate::value::js_hole(), boolean_tag: crate::value::js_hole(), number_tag: crate::value::js_hole(), string_tag: crate::value::js_hole(), vector: crate::value::js_hole(), list: crate::value::js_hole(), cons: crate::value::js_hole(), map: crate::value::js_hole(), tail: crate::value::js_hole(), first: crate::value::js_hole(), rest: crate::value::js_hole(), length: crate::value::js_hole(), push: crate::value::js_hole(), remove: crate::value::js_hole(), next: crate::value::js_hole(), object_ctor: crate::value::js_hole(), same: crate::value::js_hole(), active: crate::value::js_hole(), peak: crate::value::js_hole(), maximum: crate::value::js_hole(), filter: crate::value::js_hole(), weak_set: crate::value::js_hole(), entry: crate::value::js_hole(), item: crate::value::js_hole(), hash: crate::value::js_hole(), }, sequences: crate::compiler_intrinsics::SequenceKeys { lazy_cell: crate::value::js_hole(), cons_cell: crate::value::js_hole(), seq_protocol: crate::value::js_hole(), seq_key: crate::value::js_hole(), first_key: crate::value::js_hole(), rest_key: crate::value::js_hole(), next_key: crate::value::js_hole(), hooks: crate::value::js_hole(), program_method: crate::value::js_hole(), extended: crate::value::js_hole(), index: crate::value::js_hole(), empty: crate::value::js_hole(), self_seq: crate::value::js_hole(), cell_seq: crate::value::js_hole(), empty_seq: crate::value::js_hole(), view_seq: crate::value::js_hole(), cell_first: crate::value::js_hole(), empty_first: crate::value::js_hole(), view_first: crate::value::js_hole(), list_rest: crate::value::js_hole(), cell_rest: crate::value::js_hole(), empty_rest: crate::value::js_hole(), list_next: crate::value::js_hole(), empty_next: crate::value::js_hole(), }, equiv_key: crate::value::js_hole(), callable_values: crate::value::js_hole(), identifier: crate::value::js_hole(), name: crate::value::js_hole(), keyword: crate::value::js_hole(), symbol: crate::value::js_hole(), meta: crate::value::js_hole(), brand: crate::value::js_hole(), brand_has: crate::value::js_hole(), brand_add: crate::value::js_hole(), brand_id: crate::value::js_hole(), parent: crate::value::js_hole(), instance_proto: crate::value::js_hole(), add: crate::value::js_hole(), prototype_name: crate::value::js_hole(), lookup_key: crate::value::js_hole(), example2: crate::value::js_hole(), example3: crate::value::js_hole(), type_slot: -1i64, name_slot: -1i64, array2: crate::value::js_hole(), array3: crate::value::js_hole(), slot_first: crate::value::js_hole(), op_paths: crate::value::js_hole(), get_path: crate::value::js_hole(), no_branch: crate::value::js_hole(), method_names: crate::value::js_hole(), field_index: crate::value::js_hole(), members: crate::value::js_hole(), call_key: crate::value::js_hole(), on: crate::value::js_hole(), key: crate::value::js_hole(), bit: crate::value::js_hole(), table: crate::value::js_hole(), keywords: crate::value::js_hole(), owned: crate::value::js_hole(), kind: crate::value::js_hole(), fqn: crate::value::js_hole(), spelling: crate::value::js_hole(), count: crate::value::js_hole(), array: crate::value::js_hole(), cell: crate::value::js_hole(), get: crate::value::js_hole(), has: crate::value::js_hole(), extended: crate::value::js_hole(), info: crate::value::js_hole(), mask: crate::value::js_hole(), demand: crate::value::js_hole(), slots: crate::value::js_hole(), iequiv: crate::value::js_hole(), equiv: crate::value::js_hole(), keyword_equiv: crate::value::js_hole(), symbol_equiv: crate::value::js_hole(), }, buffer_end: 0i64, buffer_data: bbp_rt::ArenaVec::new(), code: code, identity: 0i64, limits: crate::source_vm::Limits { nodes: 100000i64, values: 1048576i64, units: 1048576i64, properties: 1048576i64, work: 10000000i64, steps: 1000000i64, frames: 10000i64, stack: 1048576i64, shapes: 1048576i64, conts: 1048576i64, code: 1048576i64, buffer_bytes: 67108864i64, }, extras: bbp_rt::ArenaVec::new(), nodes: bbp_rt::ArenaVec::new(), values: bbp_rt::ArenaVec::new(), properties: bbp_rt::ArenaVec::new(), shapes: bbp_rt::ArenaVec::new(), accessors: bbp_rt::ArenaVec::new(), keys: bbp_rt::ArenaVec::new(), interned: 0i64, image_written: false, units: bbp_rt::ArenaVec::new(), latin1: bbp_rt::ArenaVec::new(), strings: bbp_rt::ArenaVec::new(), constants: bbp_rt::ArenaVec::new(), work: 0i64, source_bytes: bbp_rt::ArenaVec::new(), source_ranges: bbp_rt::ArenaVec::new(), locations: bbp_rt::ArenaVec::new(), property_rows: 0i64, image: crate::source_vm::Tops { omitted: 0i64, nodes: 0i64, values: 0i64, properties: 0i64, units: 0i64, strings: 0i64, latin1: 0i64, shapes: 0i64, accessors: 0i64, conts: 0i64, }, conts: bbp_rt::ArenaVec::new(), pending: crate::value::js_undefined(), proxy_method: -1i64, proxy_at: crate::value::js_undefined(), proxy_key: crate::value::js_undefined(), fault: crate::source_vm::Fault::None, global: crate::value::js_undefined(), call_method: crate::value::js_undefined(), boot_count: 0i64, initializer_count: 0i64, producer_count: 0i64, live_jobs: 0i64, slack: crate::reclaim::Slack { nodes: 0i64, values: 0i64, properties: 0i64, units: 0i64, strings: 0i64, shapes: 0i64, conts: 0i64, }, reclaim: false, reclaims: 0i64, rehashes: 0i64, latin1_spare: 0i64, registry: crate::value::js_null(), random: 0u64, };
    let mut roots: bbp_rt::ArenaVec<crate::snapshot::Binding> = bbp_rt::ArenaVec::new();
    let mut image: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    bbp_rt::goose_assert(crate::gs_std_os::read_file__cslice_u8_ref_vec_u8(input_path, &mut image), 303);
    bbp_rt::goose_assert(bootstrap(&mut heap, &(image)[..], &mut roots), 304);
    let mut control: crate::snapshot::Control = crate::snapshot::Control { bytes: 67108864i64, work: 10000000i64, visited: 0i64, error: crate::snapshot::Error::None, snapshot_bytes: 0i64, copied_bytes: 0i64, validation_peak: 0i64, capture_ns: 0i64, restore_ns: 0i64, };
    let mut frozen: crate::snapshot::Snapshot = crate::snapshot::capture(&heap, &(roots)[..], &mut control, 0i64, false);
    if (control.error != crate::snapshot::Error::None) {
        { let mut _out = bbp_rt::ArenaVec::<u8>::new(); bbp_rt::fmt_write(&mut _out, &(b"Service snapshot: " as &[u8])); bbp_rt::fmt_write(&mut _out, &(control.error)); _out.push(b'\n'); bbp_rt::os::write_stdout(&_out[..]); };
        bbp_rt::goose_abort(&(b"Cannot freeze the service heap" as &[u8])[..]);
    }
    let mut result: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    crate::service_image::encode(&frozen, &(heap.code.heights)[..], &mut result);
    bbp_rt::goose_assert(crate::gs_std_os::write_file(output_path, &(result)[..]), 310);
}

pub fn freeze_gsp_bytes(image: &[u8], result: &mut bbp_rt::ArenaVec<u8>) -> bool {
    let mut code: crate::source_vm::Code = Default::default();
    let mut heap: crate::source_vm::Heap = crate::source_vm::Heap {
        omitted: 0i64, fills: bbp_rt::ArenaVec::new(), filled: bbp_rt::ArenaVec::new(),
        clean_object_shape: 0u32, field_cache: bbp_rt::ArenaVec::new(),
        resolution: Default::default(), demand_sites: bbp_rt::ArenaVec::new(),
        name_sites: bbp_rt::ArenaVec::new(), shape_sites_cache: bbp_rt::ArenaVec::new(),
        dictionary_sites: bbp_rt::ArenaVec::new(), dict_dir: bbp_rt::ArenaVec::new(),
        dict_buckets: bbp_rt::ArenaVec::new(), proto_watch: bbp_rt::ArenaVec::new(),
        proto_sites: bbp_rt::ArenaVec::new(), method_sites: bbp_rt::ArenaVec::new(),
        lexical_misses: bbp_rt::ArenaVec::new(), root_sites: bbp_rt::ArenaVec::new(),
        transition_cache: bbp_rt::ArenaVec::new(), initializers: bbp_rt::ArenaVec::new(),
        dictionary_revision: 0i64, pattern_cache: bbp_rt::ArenaVec::new(),
        pattern_chars: bbp_rt::ArenaVec::new(), tokens: bbp_rt::ArenaVec::new(),
        released: bbp_rt::ArenaVec::new(), intrinsics: bbp_rt::ArenaVec::new(),
        intrinsic_keys: Default::default(), buffer_end: 0i64,
        buffer_data: bbp_rt::ArenaVec::new(), code, identity: 0i64,
        limits: Default::default(), extras: bbp_rt::ArenaVec::new(),
        nodes: bbp_rt::ArenaVec::new(), values: bbp_rt::ArenaVec::new(),
        properties: bbp_rt::ArenaVec::new(), shapes: bbp_rt::ArenaVec::new(),
        accessors: bbp_rt::ArenaVec::new(), keys: bbp_rt::ArenaVec::new(),
        interned: 0i64, image_written: false, units: bbp_rt::ArenaVec::new(),
        latin1: bbp_rt::ArenaVec::new(), strings: bbp_rt::ArenaVec::new(),
        constants: bbp_rt::ArenaVec::new(), work: 0i64,
        source_bytes: bbp_rt::ArenaVec::new(), source_ranges: bbp_rt::ArenaVec::new(),
        locations: bbp_rt::ArenaVec::new(), property_rows: 0i64,
        image: Default::default(), conts: bbp_rt::ArenaVec::new(),
        pending: crate::value::js_undefined(), proxy_method: -1i64,
        proxy_at: crate::value::js_undefined(), proxy_key: crate::value::js_undefined(),
        fault: crate::source_vm::Fault::None, global: crate::value::js_undefined(),
        call_method: crate::value::js_undefined(), boot_count: 0i64,
        initializer_count: 0i64, producer_count: 0i64, live_jobs: 0i64,
        slack: Default::default(), reclaim: false, reclaims: 0i64, rehashes: 0i64,
        latin1_spare: 0i64, registry: crate::value::js_null(), random: 0u64,
    };
    let mut roots: bbp_rt::ArenaVec<crate::snapshot::Binding> = bbp_rt::ArenaVec::new();
    if !bootstrap(&mut heap, image, &mut roots) {
        return false;
    }
    let mut control: crate::snapshot::Control = crate::snapshot::Control {
        bytes: 67108864i64, work: 10000000i64, visited: 0i64,
        error: crate::snapshot::Error::None, snapshot_bytes: 0i64,
        copied_bytes: 0i64, validation_peak: 0i64, capture_ns: 0i64, restore_ns: 0i64,
    };
    let frozen: crate::snapshot::Snapshot = crate::snapshot::capture(&heap, &(roots)[..], &mut control, 0i64, false);
    if control.error != crate::snapshot::Error::None {
        return false;
    }
    crate::service_image::encode(&frozen, &(heap.code.heights)[..], result);
    true
}

pub fn bootstrap(heap: &mut crate::source_vm::Heap, bytes: &[u8], roots: &mut bbp_rt::ArenaVec<crate::snapshot::Binding>) -> bool {
    if (!(crate::source_vm::load_bytes(&mut heap.code, bytes)) || !(crate::source_vm::initialize(heap))) {
        return false;
    }
    let mut host: crate::value::Value = { let _a0 = ((crate::realm::code(crate::realm::Builtin::External)) as i64); crate::source_vm::builtin(heap, _a0) };
    if !({ let _a1 = heap.global; crate::source_vm::install_field(heap, _a1, b"__lightSessionHost" as &[u8], host) }) {
        return false;
    }
    let mut job: crate::source_vm::Job<'_> = crate::source_vm::Job { heap: heap, frames: bbp_rt::ArenaVec::new(), locals: bbp_rt::ArenaVec::new(), operands: bbp_rt::ArenaVec::new(), writes: bbp_rt::ArenaVec::new(), status: crate::vm::Status::Ready, result: crate::value::js_undefined(), handlers: bbp_rt::ArenaVec::new(), fault: crate::source_vm::Fault::None, fault_pc: -1i64, fault_function: -1i64, fault_opcode: -1i64, thrown: false, lexicals: crate::value::js_undefined(), steps: 0i64, claimed: false, registered: false, effects_enabled: true, effect_pending: false, effect_kind: -1i64, helpers_enabled: false, protected_nodes: 0i64, owned_nodes: 0i64, foreign: bbp_rt::ArenaVec::new(), root_receiver: crate::value::js_undefined(), gensym_prefix: bbp_rt::ArenaVec::new(), gensym_next: 0i64, gensym_log: bbp_rt::ArenaVec::new(), cancelling: false, detail: bbp_rt::ArenaVec::new(), effect_args: [crate::value::js_undefined(); 8i64 as usize], effect_count: 0i64, effect_frame: crate::source_vm::Frame { function: -1i64, pc: -1i64, local_base: 0i64, operand_base: 0i64, callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), argument_count: 0i64, input: crate::value::js_undefined(), output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::None, }, cell_rows: bbp_rt::ArenaVec::new(), cell_holder: 0i64, claims: 0i64, can_write_code: true, compiled_ops: 0i64, queue: bbp_rt::ArenaVec::new(), queue_head: 0i64, draining: false, entry: crate::value::js_undefined(), rejections: bbp_rt::ArenaVec::new(), rejection_head: 0i64, rejection_observer: crate::value::js_undefined(), inline_calls: false, floor: crate::source_vm::Tops { omitted: 0i64, nodes: 0i64, values: 0i64, properties: 0i64, units: 0i64, strings: 0i64, latin1: 0i64, shapes: 0i64, accessors: 0i64, conts: 0i64, }, reclaimable: false, pack_arrays: false, logged_values: false, templates: bbp_rt::ArenaVec::new(), aot_floor: 0i64, aot_exc: crate::value::js_hole(), };
    let mut entry: crate::value::Value = { let _a2 = crate::value::js_undefined(); crate::source_vm::closure(job.heap, 0i64, &[], _a2) };
    if !({ let _a3 = crate::value::js_undefined(); crate::source_vm::start(&mut job, entry, &[], _a3) }) {
        return false;
    }
    if ((crate::source_vm::run__ref_Job_i64(&mut job, -1i64) != crate::vm::Outcome::Complete) || (job.fault != crate::source_vm::Fault::None)) {
        {
            let _ret4 = false;
            {
                crate::source_vm::retire(&mut job, false);
            }
            return _ret4;
        };
    }
    { let _pv5 = crate::snapshot::Binding { id: 0i64, generation: 1i64, value: job.result, }; (roots).push(_pv5) };
    { let _pv6 = crate::snapshot::Binding { id: 1i64, generation: 1i64, value: job.lexicals, }; (roots).push(_pv6) };
    {
        let _ret7 = true;
        {
            crate::source_vm::retire(&mut job, false);
        }
        return _ret7;
    };
}

pub fn embedded_inprocess(chan: u64) {
    let mut limit: i64 = chan_param(chan, 0i64);
    let mut stack_limit: i64 = chan_param(chan, 1i64);
    let mut share_grant: i64 = chan_param(chan, 2i64);
    let mut wire_mode: i64 = chan_param(chan, 3i64);
    if ((limit < 1i64) || (stack_limit < 1i64)) {
        fail(b"Invalid BBP session limits" as &[u8], chan, false);
        return;
    }
    let mut code: crate::source_vm::Code = crate::source_vm::Code { source_bytes: bbp_rt::ArenaVec::new(), functions: bbp_rt::ArenaVec::new(), constants: bbp_rt::ArenaVec::new(), children: bbp_rt::ArenaVec::new(), units: bbp_rt::ArenaVec::new(), strings: bbp_rt::ArenaVec::new(), valid: false, error: crate::vm::LoadError::None, error_pc: -1i64, ins: bbp_rt::ArenaVec::new(), decoded: 0i64, depths: bbp_rt::ArenaVec::new(), deep_depths: bbp_rt::ArenaVec::new(), spans: bbp_rt::ArenaVec::new(), span_meta: bbp_rt::ArenaVec::new(), image: bbp_rt::ArenaVec::new(), cold: bbp_rt::ArenaVec::new(), aot_enabled: false, heights: bbp_rt::ArenaVec::new(), sites: bbp_rt::ArenaVec::new(), site_sources: bbp_rt::ArenaVec::new(), site_records: bbp_rt::ArenaVec::new(), patterns: bbp_rt::ArenaVec::new(), pattern_ops: bbp_rt::ArenaVec::new(), };
    let mut heap: crate::source_vm::Heap = crate::source_vm::Heap { omitted: 0i64, fills: bbp_rt::ArenaVec::new(), filled: bbp_rt::ArenaVec::new(), clean_object_shape: 0u32, field_cache: bbp_rt::ArenaVec::new(), resolution: crate::source_vm::ResolutionState { watch_words: 0i64, completed_epoch: 0u32, completed_end: 0i64, proto_epoch: 1u32, cache_epoch: 1u32, root_epoch: 1u32, spread_epoch_both: 0u32, spread_epoch_iter: 0u32, demand_watch: -1i64, external_watch: -1i64, names_watch: -1i64, root_view: crate::source_vm::RootView { shape: 0u32, overlay: -1i32, cursor: -1i32, frontier: -1i32, reads: -1i32, epoch: -1i32, }, }, demand_sites: bbp_rt::ArenaVec::new(), name_sites: bbp_rt::ArenaVec::new(), shape_sites_cache: bbp_rt::ArenaVec::new(), dictionary_sites: bbp_rt::ArenaVec::new(), dict_dir: bbp_rt::ArenaVec::new(), dict_buckets: bbp_rt::ArenaVec::new(), proto_watch: bbp_rt::ArenaVec::new(), proto_sites: bbp_rt::ArenaVec::new(), method_sites: bbp_rt::ArenaVec::new(), lexical_misses: bbp_rt::ArenaVec::new(), root_sites: bbp_rt::ArenaVec::new(), transition_cache: bbp_rt::ArenaVec::new(), initializers: bbp_rt::ArenaVec::new(), dictionary_revision: 0i64, pattern_cache: bbp_rt::ArenaVec::new(), pattern_chars: bbp_rt::ArenaVec::new(), tokens: bbp_rt::ArenaVec::new(), released: bbp_rt::ArenaVec::new(), intrinsics: bbp_rt::ArenaVec::new(), intrinsic_keys: crate::compiler_intrinsics::IntrinsicKeys { fields: crate::compiler_fields::CompilerFields { on: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, builtin: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, program: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, extended: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, names: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, info: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, demand: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, slots: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, mask: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, key: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, bit: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, brand_add: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, brand_has: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, brand_proto: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, global_array: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, global_object: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, global_math: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, array_is_array: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, array_from: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, math_imul: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, hooks_impl: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, hooks_ext: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, hooks_pred: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, pred_slot: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, hooks_satisfies: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, root_proxy: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, reg: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, demand_host: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, proto_slice: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, proto_ctor: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, proto_push: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, call: crate::compiler_fields::PrototypeField { owner: crate::value::js_hole(), method: crate::value::js_hole(), shape: 0u32, offset: 0i64, receiver_shape: 0u32, }, get: crate::compiler_fields::PrototypeField { owner: crate::value::js_hole(), method: crate::value::js_hole(), shape: 0u32, offset: 0i64, receiver_shape: 0u32, }, has: crate::compiler_fields::PrototypeField { owner: crate::value::js_hole(), method: crate::value::js_hole(), shape: 0u32, offset: 0i64, receiver_shape: 0u32, }, }, map_cell: crate::compiler_trie::MapCellKeys { ctor: crate::value::js_hole(), proto: crate::value::js_hole(), brand: crate::value::js_hole(), parent: crate::value::js_hole(), instance: crate::value::js_hole(), identity: crate::value::js_hole(), shape: 0u32, nil_key: crate::value::js_hole(), }, walk: crate::compiler_reduce::WalkKeys { entry: [crate::value::js_hole(); 2i64 as usize], vector: [crate::value::js_hole(); 2i64 as usize], fixed: [crate::value::js_hole(); 2i64 as usize], fn_call: crate::value::js_hole(), sequence: crate::value::js_hole(), walk: crate::value::js_hole(), integer: crate::value::js_hole(), reduced: crate::value::js_hole(), slots: crate::value::js_hole(), }, folds: crate::compiler_folds::FoldKeys { mapper: crate::value::js_hole(), filter: crate::value::js_hole(), inc: crate::value::js_hole(), dec: crate::value::js_hole(), identity: crate::value::js_hole(), odd: crate::value::js_hole(), even: crate::value::js_hole(), zero: crate::value::js_hole(), positive: crate::value::js_hole(), negative: crate::value::js_hole(), integer: crate::value::js_hole(), numeric: crate::value::js_hole(), fn_name: crate::value::js_hole(), nan: crate::value::js_hole(), parse_int: crate::value::js_hole(), parse_float: crate::value::js_hole(), }, comparison: crate::compiler_comparison::ComparisonKeys { pair_name: crate::value::js_hole(), path: crate::value::js_hole(), date: crate::value::js_hole(), count_key: crate::value::js_hole(), count_path: crate::value::js_hole(), counted: crate::value::js_hole(), equiv: crate::value::js_hole(), sequences: crate::value::js_hole(), sequential_test: crate::value::js_hole(), counted_test: crate::value::js_hole(), satisfies_fn: crate::value::js_hole(), v_count: crate::value::js_hole(), a_count: crate::value::js_hole(), m_count: crate::value::js_hole(), seq_key: crate::value::js_hole(), satisfies: crate::value::js_hole(), sets_has: crate::value::js_hole(), uuids: crate::value::js_hole(), uuids_has: crate::value::js_hole(), vars: crate::value::js_hole(), vars_has: crate::value::js_hole(), queues: crate::value::js_hole(), queues_has: crate::value::js_hole(), compared: crate::value::js_hole(), compared_key: crate::value::js_hole(), named: crate::value::js_hole(), named_key: crate::value::js_hole(), }, trie: crate::compiler_trie::TrieKeys { put: crate::value::js_hole(), writer: crate::value::js_hole(), example: crate::value::js_hole(), capacity: crate::value::js_hole(), count: crate::value::js_hole(), bitmap: crate::value::js_hole(), array: crate::value::js_hole(), edit: crate::value::js_hole(), dead: crate::value::js_hole(), persistent: crate::value::js_hole(), old: crate::value::js_hole(), entry: crate::value::js_hole(), literal: crate::value::js_hole(), example_entry: crate::value::js_hole(), value: crate::value::js_hole(), }, routing_shape: 0u32, paths: crate::compiler_values::ValuePathKeys { meta_slot: crate::value::js_hole(), extension: crate::value::js_hole(), meta_key: crate::value::js_hole(), watches: crate::value::js_hole(), method_name: crate::value::js_hole(), }, dispatch: crate::compiler_dispatch::DispatchKeys { get_key: crate::value::js_hole(), get_val: crate::value::js_hole(), maps: crate::value::js_hole(), sets: crate::value::js_hole(), maps_has: crate::value::js_hole(), sets_get: crate::value::js_hole(), array_lookup: crate::value::js_hole(), hash_lookup: crate::value::js_hole(), array_key: crate::value::js_hole(), hash_key: crate::value::js_hole(), arities: -1i64, resolved: -1i64, nth: crate::value::js_hole(), count: crate::value::js_hole(), conj: crate::value::js_hole(), from: crate::value::js_hole(), native: crate::value::js_hole(), external: crate::value::js_hole(), external_key: crate::value::js_hole(), cell: crate::value::js_hole(), dispatcher: crate::value::js_hole(), size: crate::value::js_hole(), default_name: crate::value::js_hole(), null_name: crate::value::js_hole(), bool_name: crate::value::js_hole(), array_name: crate::value::js_hole(), }, vectors: crate::compiler_vector::VectorKeys { conj_method: crate::value::js_hole(), hash_seq: crate::value::js_hole(), hash_seq_key: crate::value::js_hole(), indexed: crate::value::js_hole(), flat_set: crate::value::js_hole(), array_map: crate::value::js_hole(), hash_map: crate::value::js_hole(), view_rest: crate::value::js_hole(), sub: crate::value::js_hole(), shift: crate::value::js_hole(), root: crate::value::js_hole(), vector_seq: crate::value::js_hole(), view_next: crate::value::js_hole(), hash_method: crate::value::js_hole(), hash_test: crate::value::js_hole(), hash_path: crate::value::js_hole(), map_hash: crate::value::js_hole(), named_hash: crate::value::js_hole(), vector_hash: crate::value::js_hole(), set_hash: crate::value::js_hole(), impl_: crate::value::js_hole(), builtin_fn: crate::value::js_hole(), native_hash: crate::value::js_hole(), caller: crate::value::js_hole(), hash: crate::value::js_hole(), stored: crate::value::js_hole(), implements_key: crate::value::js_hole(), builtin: crate::value::js_hole(), number_ctor: crate::value::js_hole(), floor: crate::value::js_hole(), finite: crate::value::js_hole(), safe_integer: crate::value::js_hole(), includes: crate::value::js_hole(), hash_name: crate::value::js_hole(), mask_name: crate::value::js_hole(), marker_name: crate::value::js_hole(), arity_two: crate::value::js_hole(), minimum: crate::value::js_hole(), editor: crate::value::js_hole(), }, atoms: crate::compiler_atom::AtomKeys { ctor: crate::value::js_hole(), array_map: crate::value::js_hole(), map_proto: crate::value::js_hole(), empty_map: crate::value::js_hole(), loadable: crate::value::js_hole(), hooks: crate::value::js_hole(), is_loadable: crate::value::js_hole(), atom_proto: crate::value::js_hole(), key: crate::value::js_hole(), method: crate::value::js_hole(), builtin_fn: crate::value::js_hole(), meta: crate::value::js_hole(), validator: crate::value::js_hole(), instance_test: crate::value::js_hole(), builtin: crate::value::js_hole(), slot: crate::value::js_hole(), update: [crate::value::js_hole(); 3i64 as usize], }, hashing: crate::compiler_hash::HashKeys { pred: crate::value::js_hole(), slot: crate::value::js_hole(), drop: crate::value::js_hole(), map_test: crate::value::js_hole(), set_test: crate::value::js_hole(), vector_test: crate::value::js_hole(), list_test: crate::value::js_hole(), coll_test: crate::value::js_hole(), entry_test: crate::value::js_hole(), chunked_test: crate::value::js_hole(), entry: crate::value::js_hole(), named: crate::value::js_hole(), multi_fns: crate::value::js_hole(), multi_has: crate::value::js_hole(), sentinel: crate::value::js_hole(), math: crate::value::js_hole(), imul: crate::value::js_hole(), char_code_at: crate::value::js_hole(), entry_kind: crate::value::js_hole(), protocol_name: crate::value::js_hole(), native: crate::value::js_hole(), kinds: crate::value::js_hole(), marker: crate::value::js_hole(), }, cells: crate::compiler_intrinsics::CellKeys { indexed_seq: crate::value::js_hole(), indexed_class: crate::value::js_hole(), lazy_fn: crate::value::js_hole(), sequence: crate::value::js_hole(), chunk: crate::value::js_hole(), state: crate::value::js_hole(), atom_state: crate::value::js_hole(), record: crate::value::js_hole(), view: crate::value::js_hole(), indexed: crate::value::js_hole(), cell: crate::value::js_hole(), i: crate::value::js_hole(), vec: crate::value::js_hole(), base: crate::value::js_hole(), chunked: crate::value::js_hole(), }, registry: crate::compiler_registry::RegistryKeys { names: crate::value::js_hole(), reg: crate::value::js_hole(), demand: crate::value::js_hole(), ctor: crate::value::js_hole(), array: crate::value::js_hole(), is_array: crate::value::js_hole(), object_type: crate::value::js_hole(), at: crate::value::js_hole(), unit: crate::value::js_hole(), bundle: crate::value::js_hole(), once: crate::value::js_hole(), state: crate::value::js_hole(), ready: crate::value::js_hole(), root_proxy: crate::value::js_hole(), overlay: crate::value::js_hole(), products: crate::value::js_hole(), group: crate::value::js_hole(), order: crate::value::js_hole(), frontier: crate::value::js_hole(), cursor: crate::value::js_hole(), reads: crate::value::js_hole(), epoch: crate::value::js_hole(), result: crate::value::js_hole(), }, chunks: crate::compiler_chunks::ChunkKeys { chunk_type: crate::value::js_hole(), cons_type: crate::value::js_hole(), chunk_class: crate::value::js_hole(), cons_class: crate::value::js_hole(), comparisons: crate::value::js_hole(), count: crate::value::js_hole(), nth: crate::value::js_hole(), drop: crate::value::js_hole(), first: crate::value::js_hole(), rest: crate::value::js_hole(), next: crate::value::js_hole(), sum: crate::value::js_hole(), difference: crate::value::js_hole(), product: crate::value::js_hole(), quotient: crate::value::js_hole(), off: crate::value::js_hole(), end: crate::value::js_hole(), step: crate::value::js_hole(), hash: crate::value::js_hole(), chunk: crate::value::js_hole(), more: crate::value::js_hole(), seq_key: crate::value::js_hole(), next_key: crate::value::js_hole(), first_key: crate::value::js_hole(), rest_key: crate::value::js_hole(), nth_key: crate::value::js_hole(), count_key: crate::value::js_hole(), drop_key: crate::value::js_hole(), }, imports: crate::descriptor_import::ImportKeys { pop: crate::value::js_hole(), set_method: crate::value::js_hole(), environment: crate::value::js_hole(), character: crate::value::js_hole(), set_tag: crate::value::js_hole(), regex: crate::value::js_hole(), instant: crate::value::js_hole(), uuid: crate::value::js_hole(), queue: crate::value::js_hole(), js_array: crate::value::js_hole(), js_object: crate::value::js_hole(), slash: crate::value::js_hole(), slice: crate::value::js_hole(), generated: crate::value::js_hole(), symbol: crate::value::js_hole(), vector: crate::value::js_hole(), list: crate::value::js_hole(), empty: crate::value::js_hole(), }, descriptors: crate::descriptor_export::DescriptorKeys { nil: crate::value::js_hole(), boolean_tag: crate::value::js_hole(), number_tag: crate::value::js_hole(), string_tag: crate::value::js_hole(), vector: crate::value::js_hole(), list: crate::value::js_hole(), cons: crate::value::js_hole(), map: crate::value::js_hole(), tail: crate::value::js_hole(), first: crate::value::js_hole(), rest: crate::value::js_hole(), length: crate::value::js_hole(), push: crate::value::js_hole(), remove: crate::value::js_hole(), next: crate::value::js_hole(), object_ctor: crate::value::js_hole(), same: crate::value::js_hole(), active: crate::value::js_hole(), peak: crate::value::js_hole(), maximum: crate::value::js_hole(), filter: crate::value::js_hole(), weak_set: crate::value::js_hole(), entry: crate::value::js_hole(), item: crate::value::js_hole(), hash: crate::value::js_hole(), }, sequences: crate::compiler_intrinsics::SequenceKeys { lazy_cell: crate::value::js_hole(), cons_cell: crate::value::js_hole(), seq_protocol: crate::value::js_hole(), seq_key: crate::value::js_hole(), first_key: crate::value::js_hole(), rest_key: crate::value::js_hole(), next_key: crate::value::js_hole(), hooks: crate::value::js_hole(), program_method: crate::value::js_hole(), extended: crate::value::js_hole(), index: crate::value::js_hole(), empty: crate::value::js_hole(), self_seq: crate::value::js_hole(), cell_seq: crate::value::js_hole(), empty_seq: crate::value::js_hole(), view_seq: crate::value::js_hole(), cell_first: crate::value::js_hole(), empty_first: crate::value::js_hole(), view_first: crate::value::js_hole(), list_rest: crate::value::js_hole(), cell_rest: crate::value::js_hole(), empty_rest: crate::value::js_hole(), list_next: crate::value::js_hole(), empty_next: crate::value::js_hole(), }, equiv_key: crate::value::js_hole(), callable_values: crate::value::js_hole(), identifier: crate::value::js_hole(), name: crate::value::js_hole(), keyword: crate::value::js_hole(), symbol: crate::value::js_hole(), meta: crate::value::js_hole(), brand: crate::value::js_hole(), brand_has: crate::value::js_hole(), brand_add: crate::value::js_hole(), brand_id: crate::value::js_hole(), parent: crate::value::js_hole(), instance_proto: crate::value::js_hole(), add: crate::value::js_hole(), prototype_name: crate::value::js_hole(), lookup_key: crate::value::js_hole(), example2: crate::value::js_hole(), example3: crate::value::js_hole(), type_slot: -1i64, name_slot: -1i64, array2: crate::value::js_hole(), array3: crate::value::js_hole(), slot_first: crate::value::js_hole(), op_paths: crate::value::js_hole(), get_path: crate::value::js_hole(), no_branch: crate::value::js_hole(), method_names: crate::value::js_hole(), field_index: crate::value::js_hole(), members: crate::value::js_hole(), call_key: crate::value::js_hole(), on: crate::value::js_hole(), key: crate::value::js_hole(), bit: crate::value::js_hole(), table: crate::value::js_hole(), keywords: crate::value::js_hole(), owned: crate::value::js_hole(), kind: crate::value::js_hole(), fqn: crate::value::js_hole(), spelling: crate::value::js_hole(), count: crate::value::js_hole(), array: crate::value::js_hole(), cell: crate::value::js_hole(), get: crate::value::js_hole(), has: crate::value::js_hole(), extended: crate::value::js_hole(), info: crate::value::js_hole(), mask: crate::value::js_hole(), demand: crate::value::js_hole(), slots: crate::value::js_hole(), iequiv: crate::value::js_hole(), equiv: crate::value::js_hole(), keyword_equiv: crate::value::js_hole(), symbol_equiv: crate::value::js_hole(), }, buffer_end: 0i64, buffer_data: bbp_rt::ArenaVec::new(), code: code, identity: 0i64, limits: crate::source_vm::Limits { nodes: 100000i64, values: 1048576i64, units: 1048576i64, properties: 1048576i64, work: 10000000i64, steps: 1000000i64, frames: 10000i64, stack: 1048576i64, shapes: 1048576i64, conts: 1048576i64, code: 1048576i64, buffer_bytes: 67108864i64, }, extras: bbp_rt::ArenaVec::new(), nodes: bbp_rt::ArenaVec::new(), values: bbp_rt::ArenaVec::new(), properties: bbp_rt::ArenaVec::new(), shapes: bbp_rt::ArenaVec::new(), accessors: bbp_rt::ArenaVec::new(), keys: bbp_rt::ArenaVec::new(), interned: 0i64, image_written: false, units: bbp_rt::ArenaVec::new(), latin1: bbp_rt::ArenaVec::new(), strings: bbp_rt::ArenaVec::new(), constants: bbp_rt::ArenaVec::new(), work: 0i64, source_bytes: bbp_rt::ArenaVec::new(), source_ranges: bbp_rt::ArenaVec::new(), locations: bbp_rt::ArenaVec::new(), property_rows: 0i64, image: crate::source_vm::Tops { omitted: 0i64, nodes: 0i64, values: 0i64, properties: 0i64, units: 0i64, strings: 0i64, latin1: 0i64, shapes: 0i64, accessors: 0i64, conts: 0i64, }, conts: bbp_rt::ArenaVec::new(), pending: crate::value::js_undefined(), proxy_method: -1i64, proxy_at: crate::value::js_undefined(), proxy_key: crate::value::js_undefined(), fault: crate::source_vm::Fault::None, global: crate::value::js_undefined(), call_method: crate::value::js_undefined(), boot_count: 0i64, initializer_count: 0i64, producer_count: 0i64, live_jobs: 0i64, slack: crate::reclaim::Slack { nodes: 0i64, values: 0i64, properties: 0i64, units: 0i64, strings: 0i64, shapes: 0i64, conts: 0i64, }, reclaim: false, reclaims: 0i64, rehashes: 0i64, latin1_spare: 0i64, registry: crate::value::js_null(), random: 0u64, };
    let mut roots: bbp_rt::ArenaVec<crate::snapshot::Binding> = bbp_rt::ArenaVec::new();
    if !(install_inprocess(chan, &mut heap, &mut roots)) {
        fail(b"Invalid embedded BBP services" as &[u8], chan, false);
        return;
    }
    heap.code.aot_enabled = (crate::aot_services::aot_image_hash() != 0u64);
    crate::gs_std_os::trim_memory();
    heap.limits = limits(limit, stack_limit);
    dispatch(&mut heap, &(roots)[..], limit, chan, share_grant, wire_mode);
}

pub fn fail(msg: &[u8], chan: u64, bin_frame: bool) {
    send(b"FAULT" as &[u8], msg, 0i64, chan, bin_frame);
}

pub fn send(tag: &[u8], data: &[u8], used: i64, chan: u64, bin_frame: bool) {
    if (chan != 0u64) {
        { let _a0 = tag_code(tag); chan_send_rep(chan, _a0, data, used) };
        return;
    }
    if bin_frame {
        let mut hdr: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
        { let _pv1 = ((tag_code(tag)) as u8); (hdr).push(_pv1) };
        (hdr).push(0u8);
        (hdr).push(0u8);
        (hdr).push(0u8);
        { let _a2 = ((((data).len() as i64)) as u32); crate::gs_std_binary::write_u32le(&mut hdr, _a2) };
        crate::gs_std_binary::write_i64le(&mut hdr, used);
        if ((((data).len() as i64) <= 4096i64) && (&(tag)[..] != &(b"FORK" as &[u8])[..])) {
            (hdr).append_slice(&(data)[..]);
            crate::gs_std_os::write_stdout(&(hdr)[..]);
        } else {
            crate::gs_std_os::write_stdout(&(hdr)[..]);
            if (((data).len() as i64) > 0i64) {
                crate::gs_std_os::write_stdout(data);
            }
        }
        crate::gs_std_os::flush_stdout();
        return;
    }
    if ((((data).len() as i64) <= 4096i64) && (&(tag)[..] != &(b"FORK" as &[u8])[..])) {
        let mut frame: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
        { let _out = &mut (frame); bbp_rt::fmt_write(_out, &(tag)); bbp_rt::fmt_write(_out, &(b" " as &[u8])); bbp_rt::fmt_write(_out, &(((data).len() as i64))); bbp_rt::fmt_write(_out, &(b" " as &[u8])); bbp_rt::fmt_write(_out, &(used)); bbp_rt::fmt_write(_out, &(b"\n" as &[u8])); };
        (frame).append_slice(&(data)[..]);
        crate::gs_std_os::write_stdout(&(frame)[..]);
    } else {
        { let mut _out = bbp_rt::ArenaVec::<u8>::new(); bbp_rt::fmt_write(&mut _out, &(tag)); bbp_rt::fmt_write(&mut _out, &(b" " as &[u8])); bbp_rt::fmt_write(&mut _out, &(((data).len() as i64))); bbp_rt::fmt_write(&mut _out, &(b" " as &[u8])); bbp_rt::fmt_write(&mut _out, &(used)); _out.push(b'\n'); bbp_rt::os::write_stdout(&_out[..]); };
        crate::gs_std_os::write_stdout(data);
    }
    crate::gs_std_os::flush_stdout();
}

pub fn tag_code(tag: &[u8]) -> i64 {
    if (&(tag)[..] == &(b"OK" as &[u8])[..]) {
        return 1i64;
    }
    if (&(tag)[..] == &(b"EXPORT" as &[u8])[..]) {
        return 2i64;
    }
    if (&(tag)[..] == &(b"ERROR" as &[u8])[..]) {
        return 3i64;
    }
    if (&(tag)[..] == &(b"HOST" as &[u8])[..]) {
        return 4i64;
    }
    if (&(tag)[..] == &(b"GROW" as &[u8])[..]) {
        return 5i64;
    }
    if (&(tag)[..] == &(b"MEMORY" as &[u8])[..]) {
        return 6i64;
    }
    if (&(tag)[..] == &(b"FAULT" as &[u8])[..]) {
        return 7i64;
    }
    if (&(tag)[..] == &(b"FORK" as &[u8])[..]) {
        return 8i64;
    }
    if (&(tag)[..] == &(b"REFUSE" as &[u8])[..]) {
        return 9i64;
    }
    if (&(tag)[..] == &(b"DROP" as &[u8])[..]) {
        return 11i64;
    }
    return 7i64;
}

pub fn install_inprocess(chan: u64, heap: &mut crate::source_vm::Heap, roots: &mut bbp_rt::ArenaVec<crate::snapshot::Binding>) -> bool {
    let mut image_len: i64 = chan_image_len(chan);
    if ((image_len <= 0i64) || (image_len > 4294967295i64)) {
        return false;
    }
    let mut at: i64 = 0i64;
    let mut scratch: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    let mut headers: bbp_rt::ArenaVec<crate::snapshot::Header> = bbp_rt::ArenaVec::new();
    if !(read_chan__Header(chan, image_len, &mut at, 1i64, &mut headers, &mut scratch, 0i64)) {
        return false;
    }
    let mut header: crate::snapshot::Header = headers[(0i64) as usize];
    if ((header.version != 20i64) || (header.allocator != 1i64)) {
        return false;
    }
    let mut n: [i64; 28] = header.ends;
    if !({ let _a0 = bbp_rt::idx_nobc(&(n)[..], (0i64) as usize); read_chan__u8(chan, image_len, &mut at, _a0, &mut heap.code.source_bytes, &mut scratch, 0i64) }) {
        return false;
    }
    if (!({ let _a1 = bbp_rt::idx_nobc(&(n)[..], (1i64) as usize); read_chan__Function(chan, image_len, &mut at, _a1, &mut heap.code.functions, &mut scratch, 0i64) }) || !({ let _a2 = bbp_rt::idx_nobc(&(n)[..], (1i64) as usize); read_chan__u32(chan, image_len, &mut at, _a2, &mut heap.code.heights, &mut scratch, 0i64) })) {
        return false;
    }
    if !({ let _a3 = bbp_rt::idx_nobc(&(n)[..], (2i64) as usize); read_chan__Value(chan, image_len, &mut at, _a3, &mut heap.code.constants, &mut scratch, 0i64) }) {
        return false;
    }
    if !({ let _a4 = bbp_rt::idx_nobc(&(n)[..], (3i64) as usize); read_chan__u32(chan, image_len, &mut at, _a4, &mut heap.code.children, &mut scratch, 0i64) }) {
        return false;
    }
    if !({ let _a5 = bbp_rt::idx_nobc(&(n)[..], (1i64) as usize); read_chan__u32(chan, image_len, &mut at, _a5, &mut heap.code.cold, &mut scratch, 0i64) }) {
        return false;
    }
    { let _rn6 = (((heap.code.functions).len() as i64)) as usize; let _rv7 = crate::source_vm::SpanMeta { offset: 0u32, base: 0u32, }; (heap.code.span_meta).resize_with_val(_rn6, _rv7) };
    if (4i64 > (image_len).wrapping_sub(at)) {
        return false;
    }
    (scratch).clear();
    if !(chan_image_read(chan, at, 4i64, &mut scratch)) {
        return false;
    }
    let (mut size, mut ok) = crate::gs_std_binary::read_u32le(&(scratch)[..], 0i64);
    if (!(ok) || (((size) as i64) > ((image_len).wrapping_sub(at)).wrapping_sub(4i64))) {
        return false;
    }
    at = (at).wrapping_add(4i64);
    for i in 0i64..(((heap.code.cold).len() as i64)) {
        if (bbp_rt::idx_nobc(&(heap.code.cold)[..], (i) as usize) >= size) {
            return false;
        }
        heap.code.cold[(i) as usize] = (heap.code.cold[(i) as usize]).wrapping_add(1u32);
    }
    if !(bbp_rt::externs::bbp_chan_share_code_image(chan, at, ((size) as i64), &mut heap.code.image)) {
        return false;
    }
    at = (at).wrapping_add(((size) as i64));
    if !({ let _a8 = bbp_rt::idx_nobc(&(n)[..], (5i64) as usize); read_chan__u16(chan, image_len, &mut at, _a8, &mut heap.code.units, &mut scratch, 0i64) }) {
        return false;
    }
    if ((((header.extras < 0i64) || (header.extras > bbp_rt::idx_nobc(&(n)[..], (6i64) as usize))) || !({ let _a9 = bbp_rt::idx_nobc(&(n)[..], (6i64) as usize); read_chan__Node(chan, image_len, &mut at, _a9, &mut heap.nodes, &mut scratch, 0i64) })) || !({ let _a10 = header.extras; read_chan__NodeExtra(chan, image_len, &mut at, _a10, &mut heap.extras, &mut scratch, 0i64) })) {
        return false;
    }
    let mut extended: i64 = 0i64;
    for (_i11, &row) in (heap.nodes)[..].iter().enumerate() {
        let i: i64 = _i11 as i64;
        if !({ let _a12: crate::source_vm::Node = *(&row); crate::snapshot::storage_fits(&_a12, &(heap.extras)[..], i, &(n)[..]) }) {
            return false;
        }
        if crate::source_vm::extended(&row) {
            extended = (extended).wrapping_add(1i64);
        }
    }
    if (extended != ((heap.extras).len() as i64)) {
        return false;
    }
    if !({ let _a13 = bbp_rt::idx_nobc(&(n)[..], (7i64) as usize); read_chan__Value(chan, image_len, &mut at, _a13, &mut heap.values, &mut scratch, 0i64) }) {
        return false;
    }
    if !({ let _a14 = bbp_rt::idx_nobc(&(n)[..], (8i64) as usize); read_chan__Property(chan, image_len, &mut at, _a14, &mut heap.properties, &mut scratch, 0i64) }) {
        return false;
    }
    if !({ let _a15 = bbp_rt::idx_nobc(&(n)[..], (9i64) as usize); read_chan__u16(chan, image_len, &mut at, _a15, &mut heap.units, &mut scratch, 0i64) }) {
        return false;
    }
    if !({ let _a16 = bbp_rt::idx_nobc(&(n)[..], (10i64) as usize); read_chan__Value(chan, image_len, &mut at, _a16, &mut heap.constants, &mut scratch, 0i64) }) {
        return false;
    }
    if !({ let _a17 = bbp_rt::idx_nobc(&(n)[..], (11i64) as usize); read_chan__u8(chan, image_len, &mut at, _a17, &mut heap.source_bytes, &mut scratch, 0i64) }) {
        return false;
    }
    if !({ let _a18 = bbp_rt::idx_nobc(&(n)[..], (12i64) as usize); read_chan__SourceRange(chan, image_len, &mut at, _a18, &mut heap.source_ranges, &mut scratch, 0i64) }) {
        return false;
    }
    if !({ let _a19 = bbp_rt::idx_nobc(&(n)[..], (13i64) as usize); read_chan__Binding(chan, image_len, &mut at, _a19, roots, &mut scratch, 0i64) }) {
        return false;
    }
    if !({ let _a20 = bbp_rt::idx_nobc(&(n)[..], (14i64) as usize); read_chan__Str(chan, image_len, &mut at, _a20, &mut heap.code.strings, &mut scratch, 0i64) }) {
        return false;
    }
    if !({ let _a21 = bbp_rt::idx_nobc(&(n)[..], (15i64) as usize); read_chan__Str(chan, image_len, &mut at, _a21, &mut heap.strings, &mut scratch, 0i64) }) {
        return false;
    }
    if !({ let _a22 = bbp_rt::idx_nobc(&(n)[..], (16i64) as usize); read_chan__u8(chan, image_len, &mut at, _a22, &mut heap.latin1, &mut scratch, 0i64) }) {
        return false;
    }
    if !({ let _a23 = bbp_rt::idx_nobc(&(n)[..], (17i64) as usize); read_chan__Shape(chan, image_len, &mut at, _a23, &mut heap.shapes, &mut scratch, 0i64) }) {
        return false;
    }
    if !({ let _a24 = bbp_rt::idx_nobc(&(n)[..], (18i64) as usize); read_chan__Pair(chan, image_len, &mut at, _a24, &mut heap.accessors, &mut scratch, 0i64) }) {
        return false;
    }
    if !({ let _a25 = bbp_rt::idx_nobc(&(n)[..], (19i64) as usize); read_chan__KeySlot(chan, image_len, &mut at, _a25, &mut heap.keys, &mut scratch, 0i64) }) {
        return false;
    }
    if !({ let _a26 = bbp_rt::idx_nobc(&(n)[..], (20i64) as usize); read_chan__Cont(chan, image_len, &mut at, _a26, &mut heap.conts, &mut scratch, 0i64) }) {
        return false;
    }
    if !({ let _a27 = bbp_rt::idx_nobc(&(n)[..], (21i64) as usize); read_chan__Site(chan, image_len, &mut at, _a27, &mut heap.code.sites, &mut scratch, 0i64) }) {
        return false;
    }
    if !({ let _a28 = bbp_rt::idx_nobc(&(n)[..], (22i64) as usize); read_chan__SiteSource(chan, image_len, &mut at, _a28, &mut heap.code.site_sources, &mut scratch, 0i64) }) {
        return false;
    }
    if !({ let _a29 = bbp_rt::idx_nobc(&(n)[..], (23i64) as usize); read_chan__u8(chan, image_len, &mut at, _a29, &mut heap.code.site_records, &mut scratch, 0i64) }) {
        return false;
    }
    if !({ let _a30 = bbp_rt::idx_nobc(&(n)[..], (24i64) as usize); read_chan__Pattern(chan, image_len, &mut at, _a30, &mut heap.code.patterns, &mut scratch, 0i64) }) {
        return false;
    }
    if !({ let _a31 = bbp_rt::idx_nobc(&(n)[..], (25i64) as usize); read_chan__PatternOp(chan, image_len, &mut at, _a31, &mut heap.code.pattern_ops, &mut scratch, 0i64) }) {
        return false;
    }
    if (!({ let _a32 = bbp_rt::idx_nobc(&(n)[..], (26i64) as usize); read_chan__u8(chan, image_len, &mut at, _a32, &mut heap.buffer_data, &mut scratch, 0i64) }) || (header.buffer_end < ((heap.buffer_data).len() as i64))) {
        return false;
    }
    if !({ let _a33 = bbp_rt::idx_nobc(&(n)[..], (27i64) as usize); read_chan__Location(chan, image_len, &mut at, _a33, &mut heap.locations, &mut scratch, 0i64) }) {
        return false;
    }
    if ((at != image_len) || !({ let _a34 = bbp_rt::idx_nobc(&(n)[..], (4i64) as usize); crate::service_image::indexed_bodies(&mut heap.code, _a34) })) {
        return false;
    }
    heap.code.decoded = ((heap.code.functions).len() as i64);
    heap.code.valid = true;
    let mut id: i64 = crate::source_vm::reserve_identity();
    while ((id == header.base) || (id == header.checkpoint)) {
        id = crate::source_vm::reserve_identity();
    }
    { let _a35: crate::snapshot::Header = *(&header); crate::snapshot::state(&_a35, id, heap, false) };
    heap.interned = crate::snapshot::interned(&*(heap));
    return true;
}

pub fn read_chan__Header(chan: u64, image_len: i64, at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::snapshot::Header>, scratch: &mut bbp_rt::ArenaVec<u8>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        if (4i64 > (image_len).wrapping_sub((*at))) {
            return false;
        }
        (scratch).clear();
        if !(chan_image_read(chan, (*at), 4i64, scratch)) {
            return false;
        }
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(&((*scratch))[..], 0i64);
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((image_len).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        (scratch).clear();
        if !(chan_image_read(chan, (*at), ((size) as i64), scratch)) {
            return false;
        }
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::snapshot::Header>(&((*scratch))[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read_chan__u8(chan: u64, image_len: i64, at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<u8>, scratch: &mut bbp_rt::ArenaVec<u8>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        if (4i64 > (image_len).wrapping_sub((*at))) {
            return false;
        }
        (scratch).clear();
        if !(chan_image_read(chan, (*at), 4i64, scratch)) {
            return false;
        }
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(&((*scratch))[..], 0i64);
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((image_len).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        (scratch).clear();
        if !(chan_image_read(chan, (*at), ((size) as i64), scratch)) {
            return false;
        }
        let (mut part, mut valid) = bbp_rt::from_bytes::<u8>(&((*scratch))[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read_chan__Function(chan: u64, image_len: i64, at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::Function>, scratch: &mut bbp_rt::ArenaVec<u8>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        if (4i64 > (image_len).wrapping_sub((*at))) {
            return false;
        }
        (scratch).clear();
        if !(chan_image_read(chan, (*at), 4i64, scratch)) {
            return false;
        }
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(&((*scratch))[..], 0i64);
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((image_len).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        (scratch).clear();
        if !(chan_image_read(chan, (*at), ((size) as i64), scratch)) {
            return false;
        }
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::Function>(&((*scratch))[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read_chan__u32(chan: u64, image_len: i64, at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<u32>, scratch: &mut bbp_rt::ArenaVec<u8>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        if (4i64 > (image_len).wrapping_sub((*at))) {
            return false;
        }
        (scratch).clear();
        if !(chan_image_read(chan, (*at), 4i64, scratch)) {
            return false;
        }
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(&((*scratch))[..], 0i64);
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((image_len).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        (scratch).clear();
        if !(chan_image_read(chan, (*at), ((size) as i64), scratch)) {
            return false;
        }
        let (mut part, mut valid) = bbp_rt::from_bytes::<u32>(&((*scratch))[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read_chan__Value(chan: u64, image_len: i64, at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::value::Value>, scratch: &mut bbp_rt::ArenaVec<u8>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        if (4i64 > (image_len).wrapping_sub((*at))) {
            return false;
        }
        (scratch).clear();
        if !(chan_image_read(chan, (*at), 4i64, scratch)) {
            return false;
        }
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(&((*scratch))[..], 0i64);
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((image_len).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        (scratch).clear();
        if !(chan_image_read(chan, (*at), ((size) as i64), scratch)) {
            return false;
        }
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::value::Value>(&((*scratch))[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read_chan__u16(chan: u64, image_len: i64, at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<u16>, scratch: &mut bbp_rt::ArenaVec<u8>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        if (4i64 > (image_len).wrapping_sub((*at))) {
            return false;
        }
        (scratch).clear();
        if !(chan_image_read(chan, (*at), 4i64, scratch)) {
            return false;
        }
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(&((*scratch))[..], 0i64);
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((image_len).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        (scratch).clear();
        if !(chan_image_read(chan, (*at), ((size) as i64), scratch)) {
            return false;
        }
        let (mut part, mut valid) = bbp_rt::from_bytes::<u16>(&((*scratch))[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read_chan__Node(chan: u64, image_len: i64, at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::Node>, scratch: &mut bbp_rt::ArenaVec<u8>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        if (4i64 > (image_len).wrapping_sub((*at))) {
            return false;
        }
        (scratch).clear();
        if !(chan_image_read(chan, (*at), 4i64, scratch)) {
            return false;
        }
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(&((*scratch))[..], 0i64);
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((image_len).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        (scratch).clear();
        if !(chan_image_read(chan, (*at), ((size) as i64), scratch)) {
            return false;
        }
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::Node>(&((*scratch))[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read_chan__NodeExtra(chan: u64, image_len: i64, at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::NodeExtra>, scratch: &mut bbp_rt::ArenaVec<u8>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        if (4i64 > (image_len).wrapping_sub((*at))) {
            return false;
        }
        (scratch).clear();
        if !(chan_image_read(chan, (*at), 4i64, scratch)) {
            return false;
        }
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(&((*scratch))[..], 0i64);
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((image_len).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        (scratch).clear();
        if !(chan_image_read(chan, (*at), ((size) as i64), scratch)) {
            return false;
        }
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::NodeExtra>(&((*scratch))[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read_chan__Property(chan: u64, image_len: i64, at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::Property>, scratch: &mut bbp_rt::ArenaVec<u8>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        if (4i64 > (image_len).wrapping_sub((*at))) {
            return false;
        }
        (scratch).clear();
        if !(chan_image_read(chan, (*at), 4i64, scratch)) {
            return false;
        }
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(&((*scratch))[..], 0i64);
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((image_len).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        (scratch).clear();
        if !(chan_image_read(chan, (*at), ((size) as i64), scratch)) {
            return false;
        }
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::Property>(&((*scratch))[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read_chan__SourceRange(chan: u64, image_len: i64, at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::SourceRange>, scratch: &mut bbp_rt::ArenaVec<u8>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        if (4i64 > (image_len).wrapping_sub((*at))) {
            return false;
        }
        (scratch).clear();
        if !(chan_image_read(chan, (*at), 4i64, scratch)) {
            return false;
        }
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(&((*scratch))[..], 0i64);
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((image_len).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        (scratch).clear();
        if !(chan_image_read(chan, (*at), ((size) as i64), scratch)) {
            return false;
        }
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::SourceRange>(&((*scratch))[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read_chan__Binding(chan: u64, image_len: i64, at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::snapshot::Binding>, scratch: &mut bbp_rt::ArenaVec<u8>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        if (4i64 > (image_len).wrapping_sub((*at))) {
            return false;
        }
        (scratch).clear();
        if !(chan_image_read(chan, (*at), 4i64, scratch)) {
            return false;
        }
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(&((*scratch))[..], 0i64);
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((image_len).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        (scratch).clear();
        if !(chan_image_read(chan, (*at), ((size) as i64), scratch)) {
            return false;
        }
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::snapshot::Binding>(&((*scratch))[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read_chan__Str(chan: u64, image_len: i64, at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::Str>, scratch: &mut bbp_rt::ArenaVec<u8>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        if (4i64 > (image_len).wrapping_sub((*at))) {
            return false;
        }
        (scratch).clear();
        if !(chan_image_read(chan, (*at), 4i64, scratch)) {
            return false;
        }
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(&((*scratch))[..], 0i64);
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((image_len).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        (scratch).clear();
        if !(chan_image_read(chan, (*at), ((size) as i64), scratch)) {
            return false;
        }
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::Str>(&((*scratch))[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read_chan__Shape(chan: u64, image_len: i64, at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::Shape>, scratch: &mut bbp_rt::ArenaVec<u8>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        if (4i64 > (image_len).wrapping_sub((*at))) {
            return false;
        }
        (scratch).clear();
        if !(chan_image_read(chan, (*at), 4i64, scratch)) {
            return false;
        }
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(&((*scratch))[..], 0i64);
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((image_len).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        (scratch).clear();
        if !(chan_image_read(chan, (*at), ((size) as i64), scratch)) {
            return false;
        }
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::Shape>(&((*scratch))[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read_chan__Pair(chan: u64, image_len: i64, at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::Pair>, scratch: &mut bbp_rt::ArenaVec<u8>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        if (4i64 > (image_len).wrapping_sub((*at))) {
            return false;
        }
        (scratch).clear();
        if !(chan_image_read(chan, (*at), 4i64, scratch)) {
            return false;
        }
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(&((*scratch))[..], 0i64);
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((image_len).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        (scratch).clear();
        if !(chan_image_read(chan, (*at), ((size) as i64), scratch)) {
            return false;
        }
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::Pair>(&((*scratch))[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read_chan__KeySlot(chan: u64, image_len: i64, at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::KeySlot>, scratch: &mut bbp_rt::ArenaVec<u8>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        if (4i64 > (image_len).wrapping_sub((*at))) {
            return false;
        }
        (scratch).clear();
        if !(chan_image_read(chan, (*at), 4i64, scratch)) {
            return false;
        }
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(&((*scratch))[..], 0i64);
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((image_len).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        (scratch).clear();
        if !(chan_image_read(chan, (*at), ((size) as i64), scratch)) {
            return false;
        }
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::KeySlot>(&((*scratch))[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read_chan__Cont(chan: u64, image_len: i64, at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::continuations::Cont>, scratch: &mut bbp_rt::ArenaVec<u8>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        if (4i64 > (image_len).wrapping_sub((*at))) {
            return false;
        }
        (scratch).clear();
        if !(chan_image_read(chan, (*at), 4i64, scratch)) {
            return false;
        }
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(&((*scratch))[..], 0i64);
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((image_len).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        (scratch).clear();
        if !(chan_image_read(chan, (*at), ((size) as i64), scratch)) {
            return false;
        }
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::continuations::Cont>(&((*scratch))[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read_chan__Site(chan: u64, image_len: i64, at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::Site>, scratch: &mut bbp_rt::ArenaVec<u8>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        if (4i64 > (image_len).wrapping_sub((*at))) {
            return false;
        }
        (scratch).clear();
        if !(chan_image_read(chan, (*at), 4i64, scratch)) {
            return false;
        }
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(&((*scratch))[..], 0i64);
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((image_len).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        (scratch).clear();
        if !(chan_image_read(chan, (*at), ((size) as i64), scratch)) {
            return false;
        }
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::Site>(&((*scratch))[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read_chan__SiteSource(chan: u64, image_len: i64, at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::SiteSource>, scratch: &mut bbp_rt::ArenaVec<u8>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        if (4i64 > (image_len).wrapping_sub((*at))) {
            return false;
        }
        (scratch).clear();
        if !(chan_image_read(chan, (*at), 4i64, scratch)) {
            return false;
        }
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(&((*scratch))[..], 0i64);
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((image_len).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        (scratch).clear();
        if !(chan_image_read(chan, (*at), ((size) as i64), scratch)) {
            return false;
        }
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::SiteSource>(&((*scratch))[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read_chan__Pattern(chan: u64, image_len: i64, at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::program::Pattern>, scratch: &mut bbp_rt::ArenaVec<u8>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        if (4i64 > (image_len).wrapping_sub((*at))) {
            return false;
        }
        (scratch).clear();
        if !(chan_image_read(chan, (*at), 4i64, scratch)) {
            return false;
        }
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(&((*scratch))[..], 0i64);
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((image_len).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        (scratch).clear();
        if !(chan_image_read(chan, (*at), ((size) as i64), scratch)) {
            return false;
        }
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::program::Pattern>(&((*scratch))[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read_chan__PatternOp(chan: u64, image_len: i64, at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::program::PatternOp>, scratch: &mut bbp_rt::ArenaVec<u8>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        if (4i64 > (image_len).wrapping_sub((*at))) {
            return false;
        }
        (scratch).clear();
        if !(chan_image_read(chan, (*at), 4i64, scratch)) {
            return false;
        }
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(&((*scratch))[..], 0i64);
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((image_len).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        (scratch).clear();
        if !(chan_image_read(chan, (*at), ((size) as i64), scratch)) {
            return false;
        }
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::program::PatternOp>(&((*scratch))[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn read_chan__Location(chan: u64, image_len: i64, at: &mut i64, n: i64, rows: &mut bbp_rt::ArenaVec<crate::source_vm::Location>, scratch: &mut bbp_rt::ArenaVec<u8>, prefix: i64) -> bool {
    if (((n < prefix) || (n > 8388608i64)) || (((rows).len() as i64) != prefix)) {
        return false;
    }
    while (((rows).len() as i64) < n) {
        if (4i64 > (image_len).wrapping_sub((*at))) {
            return false;
        }
        (scratch).clear();
        if !(chan_image_read(chan, (*at), 4i64, scratch)) {
            return false;
        }
        let (mut size, mut ok) = crate::gs_std_binary::read_u32le(&((*scratch))[..], 0i64);
        if ((!(ok) || (size > 65546u32)) || (((size) as i64) > ((image_len).wrapping_sub((*at))).wrapping_sub(4i64))) {
            return false;
        }
        *at = (*at).wrapping_add(4i64);
        (scratch).clear();
        if !(chan_image_read(chan, (*at), ((size) as i64), scratch)) {
            return false;
        }
        let (mut part, mut valid) = bbp_rt::from_bytes::<crate::source_vm::Location>(&((*scratch))[..]);
        if ((!(valid) || (((part).len() as i64) == 0i64)) || (((part).len() as i64) > (n).wrapping_sub(((rows).len() as i64)))) {
            return false;
        }
        (rows).append_slice(&(&(part)[..])[..]);
        *at = (*at).wrapping_add(((size) as i64));
    }
    return true;
}

pub fn limits(limit: i64, stack_limit: i64) -> crate::source_vm::Limits {
    return crate::source_vm::Limits { nodes: crate::gs_std_std::min__i64(8388608i64, (limit / 64i64)), values: crate::gs_std_std::min__i64(16777216i64, (limit / 8i64)), units: crate::gs_std_std::min__i64(16777216i64, (limit / 2i64)), properties: crate::gs_std_std::min__i64(8388608i64, (limit / 16i64)), work: 9223372036854775807i64, steps: 9223372036854775807i64, frames: crate::gs_std_std::min__i64(10000i64, crate::gs_std_std::max__i64(16i64, (stack_limit / 128i64))), stack: crate::gs_std_std::min__i64(1048576i64, stack_limit), shapes: 1048576i64, conts: 1048576i64, code: 1048576i64, buffer_bytes: limit, };
}

pub fn dispatch(heap: &mut crate::source_vm::Heap, roots: &[crate::snapshot::Binding], limit: i64, chan: u64, share_override: i64, wire_mode: i64) {
    let mut bin_wire: bool = if (chan != 0u64) {
        (wire_mode == 1i64)
    } else { bin_wire_env() };
    let ok_null: &[u8] = if bin_wire {
        b"\0" as &[u8]
    } else { b"null" as &[u8] };
    if ((((roots).len() as i64) != 2i64) || (crate::session_common::heap_table_bytes(&*(heap)) > limit)) {
        send(b"MEMORY" as &[u8], b"JavaScript memory limit exceeded" as &[u8], 0i64, chan, bin_wire);
        return;
    }
    let mut grant: i64 = limit;
    let mut share: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    if (chan != 0u64) {
        if (share_override > 0i64) {
            if (share_override > limit) {
                fail(b"Invalid BBP build share" as &[u8], chan, bin_wire);
                return;
            }
            if (crate::session_common::heap_table_bytes(&*(heap)) > share_override) {
                send(b"MEMORY" as &[u8], b"Insufficient BBP build share" as &[u8], 0i64, chan, bin_wire);
                return;
            }
            grant = share_override;
        }
    } else if crate::gs_std_os::env(b"BBP_SESSION_SHARE" as &[u8], &mut share) {
        let (mut base, mut valid) = crate::gs_std_std::parse_int(&mut (share)[..], 10i64);
        if ((!(valid) || (base < 1i64)) || (base > limit)) {
            fail(b"Invalid BBP build share" as &[u8], 0u64, bin_wire);
            return;
        }
        if (crate::session_common::heap_table_bytes(&*(heap)) > base) {
            send(b"MEMORY" as &[u8], b"Insufficient BBP build share" as &[u8], 0i64, 0u64, bin_wire);
            return;
        }
        grant = base;
    }
    let mut wire: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    let mut compact: bool = if ((chan != 0u64) || bin_wire) {
        true
    } else { (crate::gs_std_os::env(b"BBP_SNAPSHOT_WIRE" as &[u8], &mut wire) && (&(&(wire)[..])[..] == &(b"1" as &[u8])[..])) };
    let mut entry: crate::value::Value = roots[(0i64) as usize].value;
    let mut lexicals: crate::value::Value = roots[(1i64) as usize].value;
    if (crate::value::is_object(entry) && ({ let _a0 = ((crate::value::id(entry)) as i64); crate::source_vm::node(&*(heap), _a0) }.kind == 1i8)) {
        let mut api: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(heap), entry, 0i64);
        let mut table: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(heap), entry, 1i64);
        if (!(crate::value::is_object(api)) || !(crate::value::is_object(table))) {
            fail(b"Invalid BBP service bindings" as &[u8], chan, bin_wire);
            return;
        }
        crate::compiler_intrinsics::install_intrinsics(heap, table);
        if ((heap.fault != crate::source_vm::Fault::None) || (crate::session_common::heap_table_bytes(&*(heap)) > grant)) {
            send(b"MEMORY" as &[u8], b"JavaScript memory limit exceeded" as &[u8], 0i64, chan, bin_wire);
            return;
        }
        entry = api;
    }
    { let _a1 = (grant).wrapping_sub(crate::session_common::heap_table_bytes(&*(heap))); enable_caches(heap, _a1) };
    let mut floor: crate::source_vm::Tops = crate::source_vm::tops(&*(heap));
    let mut bytes: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    let mut reply: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    let mut initial: i64 = crate::session_common::heap_table_bytes(&*(heap));
    let mut next_collection: i64 = (initial).wrapping_add(6291456i64);
    let mut trimmed_setup: bool = false;
    send(b"OK" as &[u8], ok_null, initial, chan, bin_wire);
    let mut native: crate::jit::Cache = crate::jit::Cache { realm: -1i64, string_floor: 0i64, unlimited: false, cached: false, fragments_enabled: false, sites: bbp_rt::ArenaVec::new(), fragments: bbp_rt::ArenaVec::new(), images: bbp_rt::ArenaVec::new(), tail: bbp_rt::ArenaVec::new(), tail_first: 0i64, fragment_compiled: 0i64, fragment_steps: 0i64, fragment_hits: 0i64, fragment_misses: 0i64, fragment_rejected: 0i64, fragment_nested: 0i64, calls_enabled: false, call_spare: 0i64, route: bbp_rt::ArenaVec::new(), functions: bbp_rt::ArenaVec::new(), call_pages: bbp_rt::InlineVec::new(), call_keys: bbp_rt::ArenaVec::new(), call_reused: 0i64, arguments: [0u64; 128i64 as usize], call_compiled: 0i64, call_steps: 0i64, call_hits: 0i64, call_misses: 0i64, call_inlined: 0i64, call_reads: 0i64, call_rejected: 0i64, word_inputs: bbp_rt::InlineVec::new(), integer_plans: 0i64, page_size: 0i64, arm: false, enabled: false, bank: bbp_rt::ArenaVec::new(), pages: bbp_rt::InlineVec::new(), keys: bbp_rt::ArenaVec::new(), buffer: bbp_rt::ArenaVec::new(), verify: false, report: false, compiled: 0i64, reused: 0i64, iterations: 0i64, exits: 0i64, skipped: 0i64, reported: 0i64, retries: 0i64, aot_enabled: false, aot_report: false, aot_depth: 0i64, aot_steps_left: 0i64, aot_steps_used: 0i64, aot_status: 0i64, aot_exc: crate::value::js_undefined(), aot_entries: 0i64, aot_direct_calls: 0i64, aot_slow_calls: 0i64, aot_deopts: 0i64, aot_throws: 0i64, aot_ic_realm: -1i64, aot_prop_ic: bbp_rt::ArenaVec::new(), aot_memo: crate::recursive_calls::CallMemo { active: false, target: crate::value::js_undefined(), floor: 0i64, blocked: -1i64, rows: bbp_rt::ArenaVec::new(), }, aot_args: bbp_rt::ArenaVec::new(), aot_deopt_frames: bbp_rt::ArenaVec::new(), aot_deopt_vals: bbp_rt::ArenaVec::new(), aot_deopt_handlers: bbp_rt::ArenaVec::new(), aot_tail_frames: bbp_rt::ArenaVec::new(), aot_tail_locals: bbp_rt::ArenaVec::new(), aot_tail_operands: bbp_rt::ArenaVec::new(), aot_tail_handlers: bbp_rt::ArenaVec::new(), aot_tail_lb: 0i64, aot_tail_ob: 0i64, aot_tail_frame: 0i64, aot_deopt_reexec: false, method_enabled: false, method_report: false, method_ready: false, method_realm: -1i64, method_code_len: 0i64, method_shared_limit: 0i64, method_str_reclaims: -1i64, method_chunks: bbp_rt::ArenaVec::new(), method_fallback_pages: bbp_rt::ArenaVec::new(), method_stack: 0u64, method_fn_ptrs: bbp_rt::ArenaVec::new(), method_osr_ptrs: bbp_rt::ArenaVec::new(), method_hot: bbp_rt::ArenaVec::new(), method_ics: bbp_rt::ArenaVec::new(), method_ic_used: 0i64, method_sync_valid: false, method_sync_epoch: 0u32, method_sync_comp: 0i64, method_sync_nf: 0i64, method_sync_intr: 0i64, method_sync_consts: 0i64, method_sync_reclaims: 0i64, method_sync_pwatch: 0i64, method_sync_omit: 0i64, method_sync_minw: 0i64, method_sync_lex_sig: 0u64, method_sync_nodes_ok: false, method_sync_vals_ok: false, method_sync_zero_base: true, method_ctx: crate::jit_method::MethodCtx { host_sp: 0u64, jit_sp: 0u64, jit_fp: 0u64, entry_code: 0u64, nodes_base: 0u64, values_base: 0u64, constants_base: 0u64, ic_base: 0u64, fn_table_base: 0u64, fn_table_len: 0i64, hot_base: 0u64, nodes_hdr: 0u64, nodes_stk: 0u64, nodes_bump_limit: 0i64, values_hdr: 0u64, values_stk: 0u64, values_bump_limit: 0i64, constants_len: 0i64, intrinsics_base: 0u64, intrinsics_len: 0i64, reclaims: 0u64, proto_epoch: 0u64, call_method: 0u64, global_id: 0i64, min_writable: 0i64, proto_watch_base: 0u64, proto_watch_bits: 0i64, stack_limit: 0u64, steps_left: 0i64, steps_initial: 0i64, depth: 0i64, max_depth: 0i64, status: 0i64, exc_val: 0u64, yield_op: 0i64, arg0: 0u64, arg1: 0u64, arg2: 0u64, arg3: 0u64, arg4: 0u64, arg5: 0u64, arg6: 0u64, arg7: 0u64, ret_val: 0u64, ret_val2: 0u64, yield_fn: 0u64, stub_get_named: 0u64, stub_set_named: 0u64, stub_get_global: 0u64, stub_get_elem: 0u64, stub_set_elem: 0u64, stub_call: 0u64, stub_call_method: 0u64, stub_alloc_node: 0u64, stub_alloc_clos: 0u64, stub_strict_eq: 0u64, stub_truthy: 0u64, stub_typeof: 0u64, stub_binary_slow: 0u64, str_undefined: 0u64, str_object: 0u64, str_boolean: 0u64, str_number: 0u64, str_string: 0u64, str_symbol: 0u64, str_bigint: 0u64, str_function: 0u64, direct_calls: 0i64, ic_hits: 0i64, ic_misses: 0i64, inline_allocs: 0i64, yield_count: 0i64, properties_base: 0u64, strings_base: 0u64, strings_len: 0i64, narrow_base: 0u64, lexicals_sig: 0u64, clean_indices: 0u64, stub_append: 0u64, stub_array_iter_step: 0u64, bid_array_is_array: 0u64, bid_array_push: 0u64, bid_array_pop: 0u64, bid_str_char_code_at: 0u64, bid_array_iter_next: 0u64, }, method_stubs: crate::jit_method::StubOffsets { get_named: 0i64, set_named: 0i64, get_global: 0i64, get_elem: 0i64, set_elem: 0i64, call: 0i64, call_method: 0i64, alloc_node: 0i64, alloc_clos: 0i64, strict_eq: 0i64, truthy: 0i64, typeof_op: 0i64, binary_slow: 0i64, append: 0i64, array_iter_step: 0i64, }, method_stubs_addr: 0u64, method_compiled: 0i64, method_rejected: 0i64, method_entries: 0i64, method_yields: 0i64, method_deopts: 0i64, method_throws: 0i64, method_bytes: 0i64, method_yield_hist: [0i64; 56i64 as usize], method_call_slow_hist: [0i64; 10i64 as usize], };
    crate::jit::open(&mut native);
    let mut base: [i64; 28] = crate::snapshot::heap_ends(&*(heap), roots);
    if (chan != 0u64) && (base[1usize] > 0i64) {
        native.method_shared_limit = base[1usize];
    }
    let mut loops: crate::numeric_loop::LoopCache = crate::numeric_loop::LoopCache { header: -1i64, base: -1i64, visited: false, inline_ready: false, active: false, scratch: bbp_rt::ArenaVec::new(), realm: -1i64, reclaims: 0i64, native_enabled: native.enabled, native_attempted: false, native_page: -1i64, entries: [-1i64; 64i64 as usize], };
    let mut templates: bbp_rt::ArenaVec<crate::templates::TemplateSite> = bbp_rt::ArenaVec::new();
    let mut pending: Export = Export { requested: false, id: crate::value::js_undefined(), frame: crate::value::js_undefined(), nodes: crate::value::js_undefined(), depth: crate::value::js_undefined(), };
    let mut available: i64 = (grant).wrapping_sub(initial);
    let mut clean: bool = true;
    let mut restored: bool = false;
    loop {
        if ((chan != 0u64) && chan_cancelled(chan)) {
            {
                {
                    crate::jit::close(&mut native);
                }
                return;
            };
        }
        (reply).clear();
        crate::source_vm::invalidate_loops(&mut loops);
        if !(pending.requested) {
            if !(outer_input(&mut bytes, available, heap, &mut native, chan, bin_wire)) {
                {
                    {
                        crate::jit::close(&mut native);
                    }
                    return;
                };
            }
            let mut save: bool = ((((bytes).len() as i64) >= 5i64) && (&(&(bytes)[..(5i64) as usize])[..] == &(b"FORK " as &[u8])[..]));
            let mut restore: bool = ((((bytes).len() as i64) >= 7i64) && (&(&(bytes)[..(7i64) as usize])[..] == &(b"RESTORE" as &[u8])[..]));
            if (save || restore) {
                let mut idle: bool = ((((clean && (heap.live_jobs == 0i64)) && (heap.fault == crate::source_vm::Fault::None)) && (((heap.released).len() as i64) == 0i64)) && heap.code.valid);
                if save {
                    let (mut cap, mut valid) = crate::gs_std_std::parse_int(&mut (bytes)[(5i64) as usize..], 10i64);
                    if ((!(idle) || !(valid)) || (cap <= 0i64)) {
                        { let _a2 = ((crate::session_common::heap_table_bytes(&*(heap))).wrapping_add(((bbp_rt::bytes_of(&(templates)[..])).len() as i64))).wrapping_add(crate::jit::memory(&native)); send(b"REFUSE" as &[u8], b"Invalid fork boundary or capacity" as &[u8], _a2, chan, bin_wire) };
                        continue;
                    }
                    let mut before: i64 = ((crate::session_common::heap_table_bytes(&*(heap))).wrapping_add(((bbp_rt::bytes_of(&(templates)[..])).len() as i64))).wrapping_add(crate::jit::memory(&native));
                    if ((crate::application_fork::collection_bytes(&*(heap), floor)).wrapping_add(((bbp_rt::bytes_of(&(templates)[..])).len() as i64)) > (grant).wrapping_sub(before)) {
                        send(b"REFUSE" as &[u8], b"Insufficient BBP fork collection share" as &[u8], before, chan, bin_wire);
                        continue;
                    }
                    crate::application_fork::collect(heap, floor, entry, &mut lexicals, &mut templates);
                    release_handles(heap, &mut bytes, chan, bin_wire);
                    let mut used: i64 = ((crate::session_common::heap_table_bytes(&*(heap))).wrapping_add(((bbp_rt::bytes_of(&(templates)[..])).len() as i64))).wrapping_add(crate::jit::memory(&native));
                    available = (grant).wrapping_sub(used);
                    if (((heap.tokens).len() as i64) != 0i64) {
                        send(b"REFUSE" as &[u8], b"Live compiler tokens" as &[u8], used, chan, bin_wire);
                        continue;
                    }
                    let mut room: i64 = (((grant).wrapping_sub(used)).wrapping_sub(262144i64)).wrapping_sub((8i64).wrapping_mul(((heap.code.cold).len() as i64)));
                    let mut image: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
                    if !({ let _a3 = (grant).wrapping_sub(crate::jit::memory(&native)); let _a4 = crate::gs_std_std::min__i64(room, crate::gs_std_std::min__i64(cap, 67108857i64)); crate::application_fork::encode(&*(heap), entry, lexicals, &(templates)[..], base, _a3, _a4, &mut image) }) {
                        send(b"REFUSE" as &[u8], b"Unsupported state or image too large" as &[u8], used, chan, bin_wire);
                        continue;
                    }
                    send(b"FORK" as &[u8], &(image)[..], used, chan, bin_wire);
                    continue;
                }
                if ((!(idle) || restored) || (((heap.tokens).len() as i64) != 0i64)) {
                    fail(b"Unsafe BBP restore boundary" as &[u8], chan, bin_wire);
                    {
                        {
                            crate::jit::close(&mut native);
                        }
                        return;
                    };
                }
                crate::source_vm::reset_loops(&mut loops);
                crate::jit::trim_cache(&mut native);
                native.realm = -1i64;
                crate::source_vm::clear_indexes(heap, true);
                if !(crate::application_fork::install(&(bytes)[(7i64) as usize..], heap, entry, &mut lexicals, &mut templates, base, grant)) {
                    if (heap.fault == crate::source_vm::Fault::MemoryLimit) {
                        send(b"MEMORY" as &[u8], b"Insufficient BBP restore share" as &[u8], 0i64, chan, bin_wire);
                        {
                            {
                                crate::jit::close(&mut native);
                            }
                            return;
                        };
                    }
                    fail(b"Invalid BBP project snapshot" as &[u8], chan, bin_wire);
                    {
                        {
                            crate::jit::close(&mut native);
                        }
                        return;
                    };
                }
                let mut required: i64 = (crate::session_common::heap_table_bytes(&*(heap))).wrapping_add(((bbp_rt::bytes_of(&(templates)[..])).len() as i64));
                (bytes).clear();
                { let _a5 = (grant).wrapping_sub(required); enable_caches(heap, _a5) };
                let mut live: i64 = (crate::session_common::heap_table_bytes(&*(heap))).wrapping_add(((bbp_rt::bytes_of(&(templates)[..])).len() as i64));
                available = (grant).wrapping_sub(live);
                restored = true;
                next_collection = (live).wrapping_add(6291456i64);
                send(b"OK" as &[u8], ok_null, live, chan, bin_wire);
                continue;
            }
        }
        heap.work = 0i64;
        heap.fault = crate::source_vm::Fault::None;
        let mut job: crate::source_vm::Job<'_> = crate::source_vm::Job { heap: heap, frames: bbp_rt::ArenaVec::new(), locals: bbp_rt::ArenaVec::new(), operands: bbp_rt::ArenaVec::new(), writes: bbp_rt::ArenaVec::new(), status: crate::vm::Status::Ready, result: crate::value::js_undefined(), handlers: bbp_rt::ArenaVec::new(), fault: crate::source_vm::Fault::None, fault_pc: -1i64, fault_function: -1i64, fault_opcode: -1i64, thrown: false, lexicals: lexicals, steps: 0i64, claimed: false, registered: false, effects_enabled: true, effect_pending: false, effect_kind: -1i64, helpers_enabled: false, protected_nodes: 0i64, owned_nodes: 0i64, foreign: bbp_rt::ArenaVec::new(), root_receiver: crate::value::js_undefined(), gensym_prefix: bbp_rt::ArenaVec::new(), gensym_next: 0i64, gensym_log: bbp_rt::ArenaVec::new(), cancelling: false, detail: bbp_rt::ArenaVec::new(), effect_args: [crate::value::js_undefined(); 8i64 as usize], effect_count: 0i64, effect_frame: crate::source_vm::Frame { function: -1i64, pc: -1i64, local_base: 0i64, operand_base: 0i64, callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), argument_count: 0i64, input: crate::value::js_undefined(), output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::None, }, cell_rows: bbp_rt::ArenaVec::new(), cell_holder: 0i64, claims: 0i64, can_write_code: true, compiled_ops: 0i64, queue: bbp_rt::ArenaVec::new(), queue_head: 0i64, draining: false, entry: crate::value::js_undefined(), rejections: bbp_rt::ArenaVec::new(), rejection_head: 0i64, rejection_observer: crate::value::js_undefined(), inline_calls: false, floor: crate::source_vm::Tops { omitted: 0i64, nodes: 0i64, values: 0i64, properties: 0i64, units: 0i64, strings: 0i64, latin1: 0i64, shapes: 0i64, accessors: 0i64, conts: 0i64, }, reclaimable: false, pack_arrays: false, logged_values: false, templates: bbp_rt::ArenaVec::new(), aot_floor: 0i64, aot_exc: crate::value::js_hole(), };
        job.rejection_observer = entry;
        job.inline_calls = true;
        (job.templates).append_slice(&(&(templates)[..])[..]);
        let (mut v, mut ok) = next_request(job.heap, &mut bytes, &mut pending, bin_wire);
        if !(ok) {
            if (job.heap.fault == crate::source_vm::Fault::MemoryLimit) {
                send(b"MEMORY" as &[u8], b"JavaScript memory limit exceeded" as &[u8], 0i64, chan, bin_wire);
            }
            {
                {
                    crate::source_vm::retire(&mut job, false);
                }
                {
                    crate::jit::close(&mut native);
                }
                return;
            };
        }
        let mut reply_kind: crate::session_wire::Reply = { let _a6 = crate::compiler_intrinsics::dense_slot(&*(job.heap), v, 1i64); crate::session_wire::reply_kind(job.heap, _a6, compact) };
        if !({ let _a7: [crate::value::Value; 1] = [v]; let _a8 = crate::value::js_undefined(); crate::source_vm::start(&mut job, entry, &_a7[..], _a8) }) {
            message(&mut job, &mut reply);
            fail(&(reply)[..], chan, bin_wire);
            {
                {
                    crate::source_vm::retire(&mut job, false);
                }
                {
                    crate::jit::close(&mut native);
                }
                return;
            };
        }
        job.floor = floor;
        if (job.heap.buffer_end > (grant / 4i64)) {
            job.heap.reclaim = true;
        }
        native.call_spare = ((grant).wrapping_sub(crate::session_common::heap_table_bytes(&*(job.heap)))).wrapping_sub(((bbp_rt::bytes_of(&(job.templates)[..])).len() as i64));
        loop {
            if ((chan != 0u64) && chan_cancelled(chan)) {
                {
                    {
                        crate::source_vm::retire(&mut job, false);
                    }
                    {
                        crate::jit::close(&mut native);
                    }
                    return;
                };
            }
            job.pack_arrays = ((((job.heap.nodes).len() as i64) >= 131072i64) && (next_collection >= grant));
            let mut allowance: i64 = if ((job.heap.code.aot_enabled && native.aot_enabled) || native.method_enabled) {
                65536i64
            } else { 8192i64 };
            let mut compiled: bool = ((loops.inline_ready && loops.native_enabled) && { let _a9 = ((grant).wrapping_sub(crate::session_common::heap_table_bytes(&*(job.heap)))).wrapping_sub(((bbp_rt::bytes_of(&(job.templates)[..])).len() as i64)); crate::jit::advance(&mut native, &mut loops, &mut job, _a9) });
            let mut outcome: crate::vm::Outcome = if compiled {
                crate::vm::Outcome::Yielded
            } else { crate::source_vm::run_unlimited_application(&mut job, allowance, &mut loops, &mut native) };
            if (((crate::session_common::heap_table_bytes(&*(job.heap))).wrapping_add(((bbp_rt::bytes_of(&(job.templates)[..])).len() as i64))).wrapping_add(crate::jit::memory(&native)) > crate::gs_std_std::min__i64(grant, next_collection)) {
                crate::source_vm::invalidate_loops(&mut loops);
                trim_setup_once(&mut trimmed_setup, initial, 6291456i64, next_collection);
                crate::reclaim::reclaim(&mut job);
                let mut live: i64 = (crate::session_common::heap_table_bytes(&*(job.heap))).wrapping_add(((bbp_rt::bytes_of(&(job.templates)[..])).len() as i64));
                if ((live).wrapping_add(crate::jit::memory(&native)) > grant) {
                    crate::jit::trim_cache(&mut native);
                }
                let mut needed: i64 = (live).wrapping_add(crate::jit::memory(&native));
                let mut interval: i64 = crate::gs_std_std::max__i64(6291456i64, (((needed).wrapping_sub(initial)).wrapping_mul(3i64) / 4i64));
                next_collection = (needed).wrapping_add(crate::gs_std_std::min__i64(26214400i64, interval));
                if ((needed > grant) && (needed <= limit)) {
                    send(b"GROW" as &[u8], b"" as &[u8], needed, chan, bin_wire);
                    if !(input(&mut share, chan, bin_wire)) {
                        {
                            {
                                crate::source_vm::retire(&mut job, false);
                            }
                            {
                                crate::jit::close(&mut native);
                            }
                            return;
                        };
                    }
                    let (mut offered, mut valid) = crate::gs_std_std::parse_int(&mut (share)[..], 10i64);
                    if ((!(valid) || (offered < grant)) || (offered > limit)) {
                        fail(b"Invalid BBP heap grant" as &[u8], chan, bin_wire);
                        {
                            {
                                crate::source_vm::retire(&mut job, false);
                            }
                            {
                                crate::jit::close(&mut native);
                            }
                            return;
                        };
                    }
                    grant = offered;
                }
                if (needed > grant) {
                    send(b"MEMORY" as &[u8], b"JavaScript memory limit exceeded" as &[u8], 0i64, chan, bin_wire);
                    {
                        {
                            crate::source_vm::retire(&mut job, false);
                        }
                        {
                            crate::jit::close(&mut native);
                        }
                        return;
                    };
                }
            }
            if job.effect_pending {
                if !(exchange(&mut job, &mut bytes, chan, bin_wire)) {
                    if ((chan != 0u64) && chan_cancelled(chan)) {
                        {
                            {
                                crate::source_vm::retire(&mut job, false);
                            }
                            {
                                crate::jit::close(&mut native);
                            }
                            return;
                        };
                    }
                    fail(b"Invalid BBP callback frame" as &[u8], chan, bin_wire);
                    {
                        {
                            crate::source_vm::retire(&mut job, false);
                        }
                        {
                            crate::jit::close(&mut native);
                        }
                        return;
                    };
                }
            }
            if (outcome != crate::vm::Outcome::Yielded) {
                break;
            }
        }
        clean = (((((((job.status == crate::vm::Status::Complete) && (job.fault == crate::source_vm::Fault::None)) && !(job.effect_pending)) && (((job.frames).len() as i64) == 0i64)) && (job.queue_head == ((job.queue).len() as i64))) && (job.rejection_head == ((job.rejections).len() as i64))) && (job.claims == 0i64));
        if native.report {
            crate::jit::report(&mut native, false);
        }
        lexicals = job.lexicals;
        (templates).clear();
        (templates).append_slice(&(&(job.templates)[..])[..]);
        release_handles(job.heap, &mut bytes, chan, bin_wire);
        if (job.fault == crate::source_vm::Fault::MemoryLimit) {
            send(b"MEMORY" as &[u8], b"JavaScript memory limit exceeded" as &[u8], 0i64, chan, bin_wire);
            {
                {
                    crate::source_vm::retire(&mut job, false);
                }
                {
                    crate::jit::close(&mut native);
                }
                return;
            };
        }
        if (job.fault != crate::source_vm::Fault::None) {
            pending = Export { requested: false, id: crate::value::js_undefined(), frame: crate::value::js_undefined(), nodes: crate::value::js_undefined(), depth: crate::value::js_undefined(), };
            message(&mut job, &mut reply);
            if ((!(job.thrown) && !(crate::source_vm::catchable(job.fault))) || (job.fault == crate::source_vm::Fault::StackLimit)) {
                fail(&(reply)[..], chan, bin_wire);
                {
                    {
                        crate::source_vm::retire(&mut job, false);
                    }
                    {
                        crate::jit::close(&mut native);
                    }
                    return;
                };
            }
            let mut used: i64 = ((crate::session_common::heap_table_bytes(&*(job.heap))).wrapping_add(((bbp_rt::bytes_of(&(templates)[..])).len() as i64))).wrapping_add(crate::jit::memory(&native));
            available = (grant).wrapping_sub(used);
            send(b"ERROR" as &[u8], &(reply)[..], used, chan, bin_wire);
            {
                {
                    crate::source_vm::retire(&mut job, false);
                }
                continue;
            };
        }
        let mut encoded: bool = if bin_wire {
            { let _a10 = job.result; crate::session_wire::encode_bin(job.heap, _a10, &mut reply, reply_kind) }
        } else { { let _a11 = job.result; crate::session_wire::encode(job.heap, _a11, &mut reply, reply_kind) } };
        if !(encoded) {
            fail(b"Unsupported BBP service result" as &[u8], chan, bin_wire);
            {
                {
                    crate::source_vm::retire(&mut job, false);
                }
                {
                    crate::jit::close(&mut native);
                }
                return;
            };
        }
        let mut used: i64 = ((crate::session_common::heap_table_bytes(&*(job.heap))).wrapping_add(((bbp_rt::bytes_of(&(templates)[..])).len() as i64))).wrapping_add(crate::jit::memory(&native));
        available = (grant).wrapping_sub(used);
        if (pending.requested && crate::value::is_number(job.result)) {
            pending.id = job.result;
            send(b"EXPORT" as &[u8], &(reply)[..], used, chan, bin_wire);
        } else {
            pending = Export { requested: false, id: crate::value::js_undefined(), frame: crate::value::js_undefined(), nodes: crate::value::js_undefined(), depth: crate::value::js_undefined(), };
            send(b"OK" as &[u8], &(reply)[..], used, chan, bin_wire);
        }
        {
            crate::source_vm::retire(&mut job, false);
        }
    }
    {
        crate::jit::close(&mut native);
    }
}

pub fn bin_wire_env() -> bool {
    let mut bwire_env: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    return (crate::gs_std_os::env(b"BBP_BINARY_WIRE" as &[u8], &mut bwire_env) && (&(&(bwire_env)[..])[..] == &(b"1" as &[u8])[..]));
}

pub fn enable_caches(heap: &mut crate::source_vm::Heap, spare: i64) {
    if (((spare < 1048576i64) || !(crate::source_vm::unlimited_application(&*(heap)))) || (((heap.proto_sites).len() as i64) != 0i64)) {
        return;
    }
    if ((heap.limits.nodes < 0i64) || (heap.limits.nodes > 8388608i64)) {
        return;
    }
    let mut words: i64 = ((crate::gs_std_std::max__i64(((heap.nodes).len() as i64), (heap.image.nodes).wrapping_add(heap.limits.nodes))).wrapping_add(63i64) / 64i64);
    let mut before: i64 = crate::session_common::retained(&*(heap));
    { let _rn0 = (128i64) as usize; let _rv1 = crate::source_vm::NameBlock { names: [crate::source_vm::NameSite { text: 4294967295u32, row: 4294967295u32, }; 8i64 as usize], done: crate::source_vm::CompletedDemandSite { epoch: 0u32, protocol: 0u32, gate: 0u32, shape: 0u32, parent: 4294967295u32, primitive: 4294967295u32, }, method: crate::source_vm::CompletedMethod { epoch: 0u32, key: 0u32, shape: 0u32, parent: 0u32, result: 0u32, op: 0u16, arity: 0u16, }, watch: [0u64; 2i64 as usize], }; (heap.name_sites).resize_with_val(_rn0, _rv1) };
    { let _rn2 = (512i64) as usize; let _rv3 = crate::source_vm::DemandSite { set: 4294967295u32, protocol: 4294967295u32, position: 0.0f64, }; (heap.demand_sites).resize_with_val(_rn2, _rv3) };
    { let _rn4 = (4096i64) as usize; let _rv5 = crate::source_vm::ShapeSite { key: -1i64, shape: 0u32, count: 0u32, attrs: 0u8, }; (heap.shape_sites_cache).resize_with_val(_rn4, _rv5) };
    { let _rn6 = (8192i64) as usize; let _rv7 = crate::source_vm::ProtoSite { value: crate::value::js_hole(), epoch: 0u32, shape_meta: 0u32, key: 4294967295u32, aux: 4294967295u32, }; (heap.proto_sites).resize_with_val(_rn6, _rv7) };
    { let _rn8 = (2048i64) as usize; let _rv9 = crate::source_vm::MethodSite { result: crate::value::js_hole(), epoch: 0u32, key: 4294967295u32, shape: 0u32, parent: 4294967295u32, arity: 0u8, op: 0u8, kind: 0i8, flags: 0u8, }; (heap.method_sites).resize_with_val(_rn8, _rv9) };
    { let _rn10 = (64i64) as usize; let _rv11 = crate::source_vm::LexicalMiss { obj: 4294967295u32, count: 0u32, key: 4294967295u32, epoch: 0u32, }; (heap.lexical_misses).resize_with_val(_rn10, _rv11) };
    { let _rn12 = (512i64) as usize; let _rv13 = crate::source_vm::RootSite { value: crate::value::js_hole(), synced: -1.0f64, frontier_min: -1e+30f64, epoch: 0u32, proxy: 4294967295u32, key: 4294967295u32, tables4: 4294967295u32, view: 4294967295u32, unit: -1i32, }; (heap.root_sites).resize_with_val(_rn12, _rv13) };
    (heap.transition_cache).resize_with_val((4096i64) as usize, 0u32);
    (heap.dictionary_sites).resize_with_val((4096i64) as usize, 0u32);
    { let _rn14 = (64i64) as usize; let _rv15 = crate::construct_cache::Initializer { initializer: -1i64, function: -1i64, shape: 0u32, stamp: -1i64, revision: 0i64, ancestors: bbp_rt::InlineVec::new(), fields: bbp_rt::InlineVec::new(), }; (heap.initializers).resize_with_val(_rn14, _rv15) };
    { let _rn16 = (8192i64) as usize; let _rv17 = crate::property_cache::FieldSite { value: crate::value::js_hole(), site: 4294967295u32, shape: 0u32, requested: 0u32, aux: 4294967295u32, aux2: 0u32, mode: 0u8, kind: 0i8, absent: false, }; (heap.field_cache).resize_with_val(_rn16, _rv17) };
    let mut fixed: i64 = (crate::session_common::retained(&*(heap))).wrapping_sub(before);
    if ((fixed).wrapping_add((words).wrapping_mul(8i64)) > spare) {
        crate::source_vm::clear_lookup_indexes(heap);
        return;
    }
    heap.resolution.watch_words = words;
}

pub fn outer_input(bytes: &mut bbp_rt::ArenaVec<u8>, available: i64, heap: &mut crate::source_vm::Heap, native: &mut crate::jit::Cache, chan: u64, bin_frame: bool) -> bool {
    if (chan != 0u64) {
        let mut n: i64 = chan_wait_req_len(chan);
        if ((n <= 0i64) || (n > 67108864i64)) {
            return false;
        }
        if ((n > available) && chan_req_is_restore(chan)) {
            let mut before: i64 = (crate::session_common::retained(&*(heap))).wrapping_add(crate::jit::memory(&*(native)));
            crate::source_vm::clear_indexes(heap, true);
            crate::jit::trim_cache(native);
            if (n > ((available).wrapping_add(before)).wrapping_sub(crate::session_common::retained(&*(heap)))) {
                chan_skip_req(chan);
                send(b"MEMORY" as &[u8], b"Insufficient BBP restore share" as &[u8], 0i64, chan, bin_frame);
                return false;
            }
        }
        (bytes).clear();
        chan_take_req(chan, bytes);
        return true;
    }
    let mut n: i64 = frame_size(bin_frame);
    if (n == 0i64) {
        return false;
    }
    (bytes).clear();
    if ((n > available) && (n >= 7i64)) {
        if !(crate::session_common::read_exact(bytes, 7i64)) {
            return false;
        }
        if (&(&(bytes)[..])[..] == &(b"RESTORE" as &[u8])[..]) {
            let mut before: i64 = (crate::session_common::retained(&*(heap))).wrapping_add(crate::jit::memory(&*(native)));
            crate::source_vm::clear_indexes(heap, true);
            crate::jit::trim_cache(native);
            if (n <= ((available).wrapping_add(before)).wrapping_sub(crate::session_common::retained(&*(heap)))) {
                return { let _a0 = (n).wrapping_sub(7i64); crate::session_common::read_exact(bytes, _a0) };
            }
            let mut left: i64 = (n).wrapping_sub(7i64);
            while (left > 0i64) {
                let mut size: i64 = crate::gs_std_std::min__i64(left, 4096i64);
                (bytes).clear();
                if !(crate::session_common::read_exact(bytes, size)) {
                    return false;
                }
                left = (left).wrapping_sub(size);
            }
            send(b"MEMORY" as &[u8], b"Insufficient BBP restore share" as &[u8], 0i64, 0u64, bin_frame);
            return false;
        }
        return { let _a1 = (n).wrapping_sub(7i64); crate::session_common::read_exact(bytes, _a1) };
    }
    return crate::session_common::read_exact(bytes, n);
}

pub fn frame_size(bin_frame: bool) -> i64 {
    if bin_frame {
        let mut hdr: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
        if !(crate::session_common::read_exact(&mut hdr, 4i64)) {
            return 0i64;
        }
        let (mut n_u, mut ok) = crate::gs_std_binary::read_u32le(&(hdr)[..], 0i64);
        let mut n: i64 = ((n_u) as i64);
        return if ((ok && (n > 0i64)) && (n <= 67108864i64)) {
            n
        } else { 0i64 };
    }
    let mut header: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    if !(crate::gs_std_os::read_line(&mut header)) {
        return 0i64;
    }
    let (mut n, mut ok) = crate::gs_std_std::parse_int(&mut (header)[..], 10i64);
    return if ((ok && (n > 0i64)) && (n <= 67108864i64)) {
        n
    } else { 0i64 };
}

pub fn release_handles(heap: &mut crate::source_vm::Heap, bytes: &mut bbp_rt::ArenaVec<u8>, chan: u64, bin_frame: bool) {
    if (((heap.released).len() as i64) == 0i64) {
        return;
    }
    if (chan != 0u64) {
        chan_push_drops(chan, bbp_rt::bytes_of(&(heap.released)[..]));
        (heap.released).clear();
        return;
    }
    if bin_frame {
        (bytes).clear();
        let mut i: i64 = 0i64;
        while (i < ((heap.released).len() as i64)) {
            let mut first: u32 = bbp_rt::idx_nobc(&(heap.released)[..], (i) as usize);
            let mut last: u32 = first;
            i = (i).wrapping_add(1i64);
            while ((i < ((heap.released).len() as i64)) && (bbp_rt::idx_nobc(&(heap.released)[..], (i) as usize) == (last).wrapping_add(1u32))) {
                last = (last).wrapping_add(1u32);
                i = (i).wrapping_add(1i64);
            }
            crate::gs_std_binary::write_u32le(bytes, first);
            crate::gs_std_binary::write_u32le(bytes, last);
            if (((bytes).len() as i64) >= 65536i64) {
                send(b"DROP" as &[u8], &((*bytes))[..], 0i64, 0u64, true);
                (bytes).clear();
            }
        }
        if (((bytes).len() as i64) > 0i64) {
            send(b"DROP" as &[u8], &((*bytes))[..], 0i64, 0u64, true);
        }
        (heap.released).clear();
        return;
    }
    (bytes).clear();
    let mut i: i64 = 0i64;
    while (i < ((heap.released).len() as i64)) {
        let mut first: i64 = ((bbp_rt::idx_nobc(&(heap.released)[..], (i) as usize)) as i64);
        let mut last: i64 = first;
        i = (i).wrapping_add(1i64);
        while ((i < ((heap.released).len() as i64)) && (((bbp_rt::idx_nobc(&(heap.released)[..], (i) as usize)) as i64) == (last).wrapping_add(1i64))) {
            last = (last).wrapping_add(1i64);
            i = (i).wrapping_add(1i64);
        }
        { let _out = &mut *(bytes); bbp_rt::fmt_write(_out, &(first)); bbp_rt::fmt_write(_out, &(b" " as &[u8])); bbp_rt::fmt_write(_out, &(last)); bbp_rt::fmt_write(_out, &(b" " as &[u8])); };
        if (((bytes).len() as i64) >= 65536i64) {
            send(b"DROP" as &[u8], &((*bytes))[..], 0i64, 0u64, false);
            (bytes).clear();
        }
    }
    if (((bytes).len() as i64) > 0i64) {
        send(b"DROP" as &[u8], &((*bytes))[..], 0i64, 0u64, false);
    }
    (heap.released).clear();
}

pub fn next_request(h: &mut crate::source_vm::Heap, bytes: &mut bbp_rt::ArenaVec<u8>, pending: &mut Export, bin_wire: bool) -> (crate::value::Value, bool) {
    if pending.requested {
        let mut args: crate::value::Value = { let _a0: [crate::value::Value; 3] = [pending.id, pending.nodes, pending.depth]; crate::regexp_object::new_array(h, &_a0[..]) };
        let mut frame: crate::value::Value = pending.frame;
        *pending = Export { requested: false, id: crate::value::js_undefined(), frame: crate::value::js_undefined(), nodes: crate::value::js_undefined(), depth: crate::value::js_undefined(), };
        let mut call: crate::value::Value = crate::source_vm::key_named(h, b"call" as &[u8]);
        let mut name: crate::value::Value = crate::source_vm::key_named(h, b"exportForm" as &[u8]);
        let mut message: crate::value::Value = if crate::value::is_undefined(frame) {
            { let _a1: [crate::value::Value; 3] = [call, name, args]; crate::regexp_object::new_array(h, &_a1[..]) }
        } else { { let _a2: [crate::value::Value; 4] = [call, name, args, frame]; crate::regexp_object::new_array(h, &_a2[..]) } };
        return (message, (h.fault == crate::source_vm::Fault::None));
    }
    let (mut v, mut ok) = parse_request(h, &((*bytes))[..], bin_wire);
    if ok {
        *pending = export_after(h, v);
    }
    return (v, ok);
}

pub fn parse_request(heap: &mut crate::source_vm::Heap, bytes: &[u8], bin_wire: bool) -> (crate::value::Value, bool) {
    if bin_wire {
        return crate::session_wire::read_bin(heap, bytes);
    }
    let mut elements: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    let mut at: i64 = 0i64;
    let (mut v, mut ok) = crate::session_wire::read_value(heap, bytes, &mut at, &mut elements, 0i64);
    return (v, (ok && (at == ((bytes).len() as i64))));
}

pub fn export_after(h: &mut crate::source_vm::Heap, mut request: crate::value::Value) -> Export {
    let mut args: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(h), request, 2i64);
    let mut depth: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(h), args, 4i64);
    if !(crate::value::is_number(depth)) {
        return Export { requested: false, id: crate::value::js_undefined(), frame: crate::value::js_undefined(), nodes: crate::value::js_undefined(), depth: crate::value::js_undefined(), };
    }
    let mut name: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(h), request, 1i64);
    let mut nodes: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(h), args, 3i64);
    let mut frame: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(h), request, 3i64);
    if (((!(crate::value::is_string(name)) || !(crate::source_vm::key_is(h, name, b"call" as &[u8]))) || !(crate::value::is_number(nodes))) || (!(crate::value::is_hole(frame)) && !(crate::value::is_number(frame)))) {
        return Export { requested: false, id: crate::value::js_undefined(), frame: crate::value::js_undefined(), nodes: crate::value::js_undefined(), depth: crate::value::js_undefined(), };
    }
    return Export { requested: true, id: crate::value::js_undefined(), frame: if crate::value::is_hole(frame) {
        crate::value::js_undefined()
    } else { frame }, nodes: nodes, depth: depth, };
}

pub fn message(job: &mut crate::source_vm::Job<'_>, out: &mut bbp_rt::ArenaVec<u8>) {
    if !(crate::source_vm::describe_uncaught(out, job)) {
        crate::source_vm::describe_fault(out, &job.heap.code, &*(job));
        if ((job.fault_pc >= 0i64) && (job.fault_pc < ((job.heap.code.ins).len() as i64))) {
            let (mut start, mut end) = { let _a0 = job.fault_pc; let _a1 = job.fault_function; crate::source_vm::op_span(&job.heap.code, _a0, _a1) };
            { let _out = &mut *(out); bbp_rt::fmt_write(_out, &(b" at source bytes " as &[u8])); bbp_rt::fmt_write(_out, &(start)); bbp_rt::fmt_write(_out, &(b".." as &[u8])); bbp_rt::fmt_write(_out, &(end)); };
        }
    }
}

#[inline(always)]
pub fn trim_setup_once(trimmed: &mut bool, initial: i64, growth_interval: i64, next_collection: i64) {
    if (!((*trimmed)) && (next_collection >= (initial).wrapping_add((2i64).wrapping_mul(growth_interval)))) {
        *trimmed = true;
        crate::gs_std_os::trim_memory();
    }
}

pub fn input(bytes: &mut bbp_rt::ArenaVec<u8>, chan: u64, bin_frame: bool) -> bool {
    if (chan != 0u64) {
        let mut n: i64 = chan_wait_req_len(chan);
        if ((n <= 0i64) || (n > 67108864i64)) {
            return false;
        }
        (bytes).clear();
        chan_take_req(chan, bytes);
        return true;
    }
    let mut n: i64 = frame_size(bin_frame);
    (bytes).clear();
    return ((n > 0i64) && crate::session_common::read_exact(bytes, n));
}

pub fn exchange(job: &mut crate::source_vm::Job<'_>, bytes: &mut bbp_rt::ArenaVec<u8>, chan: u64, bin_wire: bool) -> bool {
    if ((job.effect_kind != ((crate::realm::code(crate::realm::Builtin::External)) as i64)) || (job.effect_count != 1i64)) {
        return false;
    }
    let mut req: crate::value::Value = bbp_rt::idx_nobc(&(job.effect_args)[..], (0i64) as usize);
    if crate::value::is_object(req) {
        let r: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(req)) as i64); crate::source_vm::node(&*(job.heap), _a0) });
        if (((r.kind == 1i8) && (r.length == 1u32)) && !(crate::source_vm::initialized(&r))) {
            let mut tag: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(job.heap), req, 0i64);
            if crate::value::is_string(tag) {
                if crate::source_vm::key_is(job.heap, tag, b"objectBytes" as &[u8]) {
                    let mut size: i64 = (crate::session_common::retained(&*(job.heap))).wrapping_add(((bbp_rt::bytes_of(&(job.heap.strings)[..])).len() as i64));
                    return { let _a1 = crate::value::number(((size) as f64)); let _a2 = crate::source_vm::Fault::None; crate::source_vm::deliver_effect(job, _a1, _a2) };
                }
                if crate::source_vm::key_is(job.heap, tag, b"collect" as &[u8]) {
                    crate::reclaim::reclaim(job);
                    return { let _a3 = crate::value::js_null(); let _a4 = crate::source_vm::Fault::None; crate::source_vm::deliver_effect(job, _a3, _a4) };
                }
            }
        }
    }
    (bytes).clear();
    let mut encoded: bool = if bin_wire {
        { let _a5 = crate::session_wire::Reply::Plain; crate::session_wire::encode_bin(job.heap, req, bytes, _a5) }
    } else { { let _a6 = crate::session_wire::Reply::Plain; crate::session_wire::encode(job.heap, req, bytes, _a6) } };
    if !(encoded) {
        return false;
    }
    send(b"HOST" as &[u8], &((*bytes))[..], 0i64, chan, bin_wire);
    let (mut response, mut ok) = receive(job.heap, bytes, chan, bin_wire);
    return (ok && { let _a7 = crate::source_vm::Fault::None; crate::source_vm::deliver_effect(job, response, _a7) });
}

pub fn receive(heap: &mut crate::source_vm::Heap, bytes: &mut bbp_rt::ArenaVec<u8>, chan: u64, bin_wire: bool) -> (crate::value::Value, bool) {
    if !(input(bytes, chan, bin_wire)) {
        return (crate::value::js_undefined(), false);
    }
    return parse_request(heap, &((*bytes))[..], bin_wire);
}

pub fn embedded(image: &[u8], limit: i64, stack_limit: i64) {
    let mut bin_wire: bool = bin_wire_env();
    if ((limit < 1i64) || (stack_limit < 1i64)) {
        fail(b"Invalid BBP session limits" as &[u8], 0u64, bin_wire);
        return;
    }
    let mut code: crate::source_vm::Code = crate::source_vm::Code { source_bytes: bbp_rt::ArenaVec::new(), functions: bbp_rt::ArenaVec::new(), constants: bbp_rt::ArenaVec::new(), children: bbp_rt::ArenaVec::new(), units: bbp_rt::ArenaVec::new(), strings: bbp_rt::ArenaVec::new(), valid: false, error: crate::vm::LoadError::None, error_pc: -1i64, ins: bbp_rt::ArenaVec::new(), decoded: 0i64, depths: bbp_rt::ArenaVec::new(), deep_depths: bbp_rt::ArenaVec::new(), spans: bbp_rt::ArenaVec::new(), span_meta: bbp_rt::ArenaVec::new(), image: bbp_rt::ArenaVec::new(), cold: bbp_rt::ArenaVec::new(), aot_enabled: false, heights: bbp_rt::ArenaVec::new(), sites: bbp_rt::ArenaVec::new(), site_sources: bbp_rt::ArenaVec::new(), site_records: bbp_rt::ArenaVec::new(), patterns: bbp_rt::ArenaVec::new(), pattern_ops: bbp_rt::ArenaVec::new(), };
    let mut heap: crate::source_vm::Heap = crate::source_vm::Heap { omitted: 0i64, fills: bbp_rt::ArenaVec::new(), filled: bbp_rt::ArenaVec::new(), clean_object_shape: 0u32, field_cache: bbp_rt::ArenaVec::new(), resolution: crate::source_vm::ResolutionState { watch_words: 0i64, completed_epoch: 0u32, completed_end: 0i64, proto_epoch: 1u32, cache_epoch: 1u32, root_epoch: 1u32, spread_epoch_both: 0u32, spread_epoch_iter: 0u32, demand_watch: -1i64, external_watch: -1i64, names_watch: -1i64, root_view: crate::source_vm::RootView { shape: 0u32, overlay: -1i32, cursor: -1i32, frontier: -1i32, reads: -1i32, epoch: -1i32, }, }, demand_sites: bbp_rt::ArenaVec::new(), name_sites: bbp_rt::ArenaVec::new(), shape_sites_cache: bbp_rt::ArenaVec::new(), dictionary_sites: bbp_rt::ArenaVec::new(), dict_dir: bbp_rt::ArenaVec::new(), dict_buckets: bbp_rt::ArenaVec::new(), proto_watch: bbp_rt::ArenaVec::new(), proto_sites: bbp_rt::ArenaVec::new(), method_sites: bbp_rt::ArenaVec::new(), lexical_misses: bbp_rt::ArenaVec::new(), root_sites: bbp_rt::ArenaVec::new(), transition_cache: bbp_rt::ArenaVec::new(), initializers: bbp_rt::ArenaVec::new(), dictionary_revision: 0i64, pattern_cache: bbp_rt::ArenaVec::new(), pattern_chars: bbp_rt::ArenaVec::new(), tokens: bbp_rt::ArenaVec::new(), released: bbp_rt::ArenaVec::new(), intrinsics: bbp_rt::ArenaVec::new(), intrinsic_keys: crate::compiler_intrinsics::IntrinsicKeys { fields: crate::compiler_fields::CompilerFields { on: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, builtin: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, program: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, extended: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, names: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, info: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, demand: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, slots: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, mask: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, key: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, bit: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, brand_add: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, brand_has: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, brand_proto: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, global_array: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, global_object: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, global_math: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, array_is_array: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, array_from: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, math_imul: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, hooks_impl: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, hooks_ext: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, hooks_pred: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, pred_slot: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, hooks_satisfies: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, root_proxy: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, reg: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, demand_host: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, proto_slice: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, proto_ctor: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, proto_push: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, call: crate::compiler_fields::PrototypeField { owner: crate::value::js_hole(), method: crate::value::js_hole(), shape: 0u32, offset: 0i64, receiver_shape: 0u32, }, get: crate::compiler_fields::PrototypeField { owner: crate::value::js_hole(), method: crate::value::js_hole(), shape: 0u32, offset: 0i64, receiver_shape: 0u32, }, has: crate::compiler_fields::PrototypeField { owner: crate::value::js_hole(), method: crate::value::js_hole(), shape: 0u32, offset: 0i64, receiver_shape: 0u32, }, }, map_cell: crate::compiler_trie::MapCellKeys { ctor: crate::value::js_hole(), proto: crate::value::js_hole(), brand: crate::value::js_hole(), parent: crate::value::js_hole(), instance: crate::value::js_hole(), identity: crate::value::js_hole(), shape: 0u32, nil_key: crate::value::js_hole(), }, walk: crate::compiler_reduce::WalkKeys { entry: [crate::value::js_hole(); 2i64 as usize], vector: [crate::value::js_hole(); 2i64 as usize], fixed: [crate::value::js_hole(); 2i64 as usize], fn_call: crate::value::js_hole(), sequence: crate::value::js_hole(), walk: crate::value::js_hole(), integer: crate::value::js_hole(), reduced: crate::value::js_hole(), slots: crate::value::js_hole(), }, folds: crate::compiler_folds::FoldKeys { mapper: crate::value::js_hole(), filter: crate::value::js_hole(), inc: crate::value::js_hole(), dec: crate::value::js_hole(), identity: crate::value::js_hole(), odd: crate::value::js_hole(), even: crate::value::js_hole(), zero: crate::value::js_hole(), positive: crate::value::js_hole(), negative: crate::value::js_hole(), integer: crate::value::js_hole(), numeric: crate::value::js_hole(), fn_name: crate::value::js_hole(), nan: crate::value::js_hole(), parse_int: crate::value::js_hole(), parse_float: crate::value::js_hole(), }, comparison: crate::compiler_comparison::ComparisonKeys { pair_name: crate::value::js_hole(), path: crate::value::js_hole(), date: crate::value::js_hole(), count_key: crate::value::js_hole(), count_path: crate::value::js_hole(), counted: crate::value::js_hole(), equiv: crate::value::js_hole(), sequences: crate::value::js_hole(), sequential_test: crate::value::js_hole(), counted_test: crate::value::js_hole(), satisfies_fn: crate::value::js_hole(), v_count: crate::value::js_hole(), a_count: crate::value::js_hole(), m_count: crate::value::js_hole(), seq_key: crate::value::js_hole(), satisfies: crate::value::js_hole(), sets_has: crate::value::js_hole(), uuids: crate::value::js_hole(), uuids_has: crate::value::js_hole(), vars: crate::value::js_hole(), vars_has: crate::value::js_hole(), queues: crate::value::js_hole(), queues_has: crate::value::js_hole(), compared: crate::value::js_hole(), compared_key: crate::value::js_hole(), named: crate::value::js_hole(), named_key: crate::value::js_hole(), }, trie: crate::compiler_trie::TrieKeys { put: crate::value::js_hole(), writer: crate::value::js_hole(), example: crate::value::js_hole(), capacity: crate::value::js_hole(), count: crate::value::js_hole(), bitmap: crate::value::js_hole(), array: crate::value::js_hole(), edit: crate::value::js_hole(), dead: crate::value::js_hole(), persistent: crate::value::js_hole(), old: crate::value::js_hole(), entry: crate::value::js_hole(), literal: crate::value::js_hole(), example_entry: crate::value::js_hole(), value: crate::value::js_hole(), }, routing_shape: 0u32, paths: crate::compiler_values::ValuePathKeys { meta_slot: crate::value::js_hole(), extension: crate::value::js_hole(), meta_key: crate::value::js_hole(), watches: crate::value::js_hole(), method_name: crate::value::js_hole(), }, dispatch: crate::compiler_dispatch::DispatchKeys { get_key: crate::value::js_hole(), get_val: crate::value::js_hole(), maps: crate::value::js_hole(), sets: crate::value::js_hole(), maps_has: crate::value::js_hole(), sets_get: crate::value::js_hole(), array_lookup: crate::value::js_hole(), hash_lookup: crate::value::js_hole(), array_key: crate::value::js_hole(), hash_key: crate::value::js_hole(), arities: -1i64, resolved: -1i64, nth: crate::value::js_hole(), count: crate::value::js_hole(), conj: crate::value::js_hole(), from: crate::value::js_hole(), native: crate::value::js_hole(), external: crate::value::js_hole(), external_key: crate::value::js_hole(), cell: crate::value::js_hole(), dispatcher: crate::value::js_hole(), size: crate::value::js_hole(), default_name: crate::value::js_hole(), null_name: crate::value::js_hole(), bool_name: crate::value::js_hole(), array_name: crate::value::js_hole(), }, vectors: crate::compiler_vector::VectorKeys { conj_method: crate::value::js_hole(), hash_seq: crate::value::js_hole(), hash_seq_key: crate::value::js_hole(), indexed: crate::value::js_hole(), flat_set: crate::value::js_hole(), array_map: crate::value::js_hole(), hash_map: crate::value::js_hole(), view_rest: crate::value::js_hole(), sub: crate::value::js_hole(), shift: crate::value::js_hole(), root: crate::value::js_hole(), vector_seq: crate::value::js_hole(), view_next: crate::value::js_hole(), hash_method: crate::value::js_hole(), hash_test: crate::value::js_hole(), hash_path: crate::value::js_hole(), map_hash: crate::value::js_hole(), named_hash: crate::value::js_hole(), vector_hash: crate::value::js_hole(), set_hash: crate::value::js_hole(), impl_: crate::value::js_hole(), builtin_fn: crate::value::js_hole(), native_hash: crate::value::js_hole(), caller: crate::value::js_hole(), hash: crate::value::js_hole(), stored: crate::value::js_hole(), implements_key: crate::value::js_hole(), builtin: crate::value::js_hole(), number_ctor: crate::value::js_hole(), floor: crate::value::js_hole(), finite: crate::value::js_hole(), safe_integer: crate::value::js_hole(), includes: crate::value::js_hole(), hash_name: crate::value::js_hole(), mask_name: crate::value::js_hole(), marker_name: crate::value::js_hole(), arity_two: crate::value::js_hole(), minimum: crate::value::js_hole(), editor: crate::value::js_hole(), }, atoms: crate::compiler_atom::AtomKeys { ctor: crate::value::js_hole(), array_map: crate::value::js_hole(), map_proto: crate::value::js_hole(), empty_map: crate::value::js_hole(), loadable: crate::value::js_hole(), hooks: crate::value::js_hole(), is_loadable: crate::value::js_hole(), atom_proto: crate::value::js_hole(), key: crate::value::js_hole(), method: crate::value::js_hole(), builtin_fn: crate::value::js_hole(), meta: crate::value::js_hole(), validator: crate::value::js_hole(), instance_test: crate::value::js_hole(), builtin: crate::value::js_hole(), slot: crate::value::js_hole(), update: [crate::value::js_hole(); 3i64 as usize], }, hashing: crate::compiler_hash::HashKeys { pred: crate::value::js_hole(), slot: crate::value::js_hole(), drop: crate::value::js_hole(), map_test: crate::value::js_hole(), set_test: crate::value::js_hole(), vector_test: crate::value::js_hole(), list_test: crate::value::js_hole(), coll_test: crate::value::js_hole(), entry_test: crate::value::js_hole(), chunked_test: crate::value::js_hole(), entry: crate::value::js_hole(), named: crate::value::js_hole(), multi_fns: crate::value::js_hole(), multi_has: crate::value::js_hole(), sentinel: crate::value::js_hole(), math: crate::value::js_hole(), imul: crate::value::js_hole(), char_code_at: crate::value::js_hole(), entry_kind: crate::value::js_hole(), protocol_name: crate::value::js_hole(), native: crate::value::js_hole(), kinds: crate::value::js_hole(), marker: crate::value::js_hole(), }, cells: crate::compiler_intrinsics::CellKeys { indexed_seq: crate::value::js_hole(), indexed_class: crate::value::js_hole(), lazy_fn: crate::value::js_hole(), sequence: crate::value::js_hole(), chunk: crate::value::js_hole(), state: crate::value::js_hole(), atom_state: crate::value::js_hole(), record: crate::value::js_hole(), view: crate::value::js_hole(), indexed: crate::value::js_hole(), cell: crate::value::js_hole(), i: crate::value::js_hole(), vec: crate::value::js_hole(), base: crate::value::js_hole(), chunked: crate::value::js_hole(), }, registry: crate::compiler_registry::RegistryKeys { names: crate::value::js_hole(), reg: crate::value::js_hole(), demand: crate::value::js_hole(), ctor: crate::value::js_hole(), array: crate::value::js_hole(), is_array: crate::value::js_hole(), object_type: crate::value::js_hole(), at: crate::value::js_hole(), unit: crate::value::js_hole(), bundle: crate::value::js_hole(), once: crate::value::js_hole(), state: crate::value::js_hole(), ready: crate::value::js_hole(), root_proxy: crate::value::js_hole(), overlay: crate::value::js_hole(), products: crate::value::js_hole(), group: crate::value::js_hole(), order: crate::value::js_hole(), frontier: crate::value::js_hole(), cursor: crate::value::js_hole(), reads: crate::value::js_hole(), epoch: crate::value::js_hole(), result: crate::value::js_hole(), }, chunks: crate::compiler_chunks::ChunkKeys { chunk_type: crate::value::js_hole(), cons_type: crate::value::js_hole(), chunk_class: crate::value::js_hole(), cons_class: crate::value::js_hole(), comparisons: crate::value::js_hole(), count: crate::value::js_hole(), nth: crate::value::js_hole(), drop: crate::value::js_hole(), first: crate::value::js_hole(), rest: crate::value::js_hole(), next: crate::value::js_hole(), sum: crate::value::js_hole(), difference: crate::value::js_hole(), product: crate::value::js_hole(), quotient: crate::value::js_hole(), off: crate::value::js_hole(), end: crate::value::js_hole(), step: crate::value::js_hole(), hash: crate::value::js_hole(), chunk: crate::value::js_hole(), more: crate::value::js_hole(), seq_key: crate::value::js_hole(), next_key: crate::value::js_hole(), first_key: crate::value::js_hole(), rest_key: crate::value::js_hole(), nth_key: crate::value::js_hole(), count_key: crate::value::js_hole(), drop_key: crate::value::js_hole(), }, imports: crate::descriptor_import::ImportKeys { pop: crate::value::js_hole(), set_method: crate::value::js_hole(), environment: crate::value::js_hole(), character: crate::value::js_hole(), set_tag: crate::value::js_hole(), regex: crate::value::js_hole(), instant: crate::value::js_hole(), uuid: crate::value::js_hole(), queue: crate::value::js_hole(), js_array: crate::value::js_hole(), js_object: crate::value::js_hole(), slash: crate::value::js_hole(), slice: crate::value::js_hole(), generated: crate::value::js_hole(), symbol: crate::value::js_hole(), vector: crate::value::js_hole(), list: crate::value::js_hole(), empty: crate::value::js_hole(), }, descriptors: crate::descriptor_export::DescriptorKeys { nil: crate::value::js_hole(), boolean_tag: crate::value::js_hole(), number_tag: crate::value::js_hole(), string_tag: crate::value::js_hole(), vector: crate::value::js_hole(), list: crate::value::js_hole(), cons: crate::value::js_hole(), map: crate::value::js_hole(), tail: crate::value::js_hole(), first: crate::value::js_hole(), rest: crate::value::js_hole(), length: crate::value::js_hole(), push: crate::value::js_hole(), remove: crate::value::js_hole(), next: crate::value::js_hole(), object_ctor: crate::value::js_hole(), same: crate::value::js_hole(), active: crate::value::js_hole(), peak: crate::value::js_hole(), maximum: crate::value::js_hole(), filter: crate::value::js_hole(), weak_set: crate::value::js_hole(), entry: crate::value::js_hole(), item: crate::value::js_hole(), hash: crate::value::js_hole(), }, sequences: crate::compiler_intrinsics::SequenceKeys { lazy_cell: crate::value::js_hole(), cons_cell: crate::value::js_hole(), seq_protocol: crate::value::js_hole(), seq_key: crate::value::js_hole(), first_key: crate::value::js_hole(), rest_key: crate::value::js_hole(), next_key: crate::value::js_hole(), hooks: crate::value::js_hole(), program_method: crate::value::js_hole(), extended: crate::value::js_hole(), index: crate::value::js_hole(), empty: crate::value::js_hole(), self_seq: crate::value::js_hole(), cell_seq: crate::value::js_hole(), empty_seq: crate::value::js_hole(), view_seq: crate::value::js_hole(), cell_first: crate::value::js_hole(), empty_first: crate::value::js_hole(), view_first: crate::value::js_hole(), list_rest: crate::value::js_hole(), cell_rest: crate::value::js_hole(), empty_rest: crate::value::js_hole(), list_next: crate::value::js_hole(), empty_next: crate::value::js_hole(), }, equiv_key: crate::value::js_hole(), callable_values: crate::value::js_hole(), identifier: crate::value::js_hole(), name: crate::value::js_hole(), keyword: crate::value::js_hole(), symbol: crate::value::js_hole(), meta: crate::value::js_hole(), brand: crate::value::js_hole(), brand_has: crate::value::js_hole(), brand_add: crate::value::js_hole(), brand_id: crate::value::js_hole(), parent: crate::value::js_hole(), instance_proto: crate::value::js_hole(), add: crate::value::js_hole(), prototype_name: crate::value::js_hole(), lookup_key: crate::value::js_hole(), example2: crate::value::js_hole(), example3: crate::value::js_hole(), type_slot: -1i64, name_slot: -1i64, array2: crate::value::js_hole(), array3: crate::value::js_hole(), slot_first: crate::value::js_hole(), op_paths: crate::value::js_hole(), get_path: crate::value::js_hole(), no_branch: crate::value::js_hole(), method_names: crate::value::js_hole(), field_index: crate::value::js_hole(), members: crate::value::js_hole(), call_key: crate::value::js_hole(), on: crate::value::js_hole(), key: crate::value::js_hole(), bit: crate::value::js_hole(), table: crate::value::js_hole(), keywords: crate::value::js_hole(), owned: crate::value::js_hole(), kind: crate::value::js_hole(), fqn: crate::value::js_hole(), spelling: crate::value::js_hole(), count: crate::value::js_hole(), array: crate::value::js_hole(), cell: crate::value::js_hole(), get: crate::value::js_hole(), has: crate::value::js_hole(), extended: crate::value::js_hole(), info: crate::value::js_hole(), mask: crate::value::js_hole(), demand: crate::value::js_hole(), slots: crate::value::js_hole(), iequiv: crate::value::js_hole(), equiv: crate::value::js_hole(), keyword_equiv: crate::value::js_hole(), symbol_equiv: crate::value::js_hole(), }, buffer_end: 0i64, buffer_data: bbp_rt::ArenaVec::new(), code: code, identity: 0i64, limits: crate::source_vm::Limits { nodes: 100000i64, values: 1048576i64, units: 1048576i64, properties: 1048576i64, work: 10000000i64, steps: 1000000i64, frames: 10000i64, stack: 1048576i64, shapes: 1048576i64, conts: 1048576i64, code: 1048576i64, buffer_bytes: 67108864i64, }, extras: bbp_rt::ArenaVec::new(), nodes: bbp_rt::ArenaVec::new(), values: bbp_rt::ArenaVec::new(), properties: bbp_rt::ArenaVec::new(), shapes: bbp_rt::ArenaVec::new(), accessors: bbp_rt::ArenaVec::new(), keys: bbp_rt::ArenaVec::new(), interned: 0i64, image_written: false, units: bbp_rt::ArenaVec::new(), latin1: bbp_rt::ArenaVec::new(), strings: bbp_rt::ArenaVec::new(), constants: bbp_rt::ArenaVec::new(), work: 0i64, source_bytes: bbp_rt::ArenaVec::new(), source_ranges: bbp_rt::ArenaVec::new(), locations: bbp_rt::ArenaVec::new(), property_rows: 0i64, image: crate::source_vm::Tops { omitted: 0i64, nodes: 0i64, values: 0i64, properties: 0i64, units: 0i64, strings: 0i64, latin1: 0i64, shapes: 0i64, accessors: 0i64, conts: 0i64, }, conts: bbp_rt::ArenaVec::new(), pending: crate::value::js_undefined(), proxy_method: -1i64, proxy_at: crate::value::js_undefined(), proxy_key: crate::value::js_undefined(), fault: crate::source_vm::Fault::None, global: crate::value::js_undefined(), call_method: crate::value::js_undefined(), boot_count: 0i64, initializer_count: 0i64, producer_count: 0i64, live_jobs: 0i64, slack: crate::reclaim::Slack { nodes: 0i64, values: 0i64, properties: 0i64, units: 0i64, strings: 0i64, shapes: 0i64, conts: 0i64, }, reclaim: false, reclaims: 0i64, rehashes: 0i64, latin1_spare: 0i64, registry: crate::value::js_null(), random: 0u64, };
    let mut roots: bbp_rt::ArenaVec<crate::snapshot::Binding> = bbp_rt::ArenaVec::new();
    if !(crate::service_image::install(image, &mut heap, &mut roots)) {
        fail(b"Invalid embedded BBP services" as &[u8], 0u64, bin_wire);
        return;
    }
    heap.code.aot_enabled = (crate::aot_services::aot_image_hash() != 0u64);
    heap.limits = limits(limit, stack_limit);
    dispatch(&mut heap, &(roots)[..], limit, 0u64, 0i64, 0i64);
}

pub fn serve(memory: &[u8], stack: &[u8]) {
    let mut bin_wire: bool = bin_wire_env();
    let (mut limit, mut mem_ok) = crate::gs_std_std::parse_int(memory, 10i64);
    let (mut stack_limit, mut stack_ok) = crate::gs_std_std::parse_int(stack, 10i64);
    if (((!(mem_ok) || !(stack_ok)) || (limit < 1i64)) || (stack_limit < 1i64)) {
        fail(b"Invalid BBP session limits" as &[u8], 0u64, bin_wire);
        return;
    }
    let mut code: crate::source_vm::Code = crate::source_vm::Code { source_bytes: bbp_rt::ArenaVec::new(), functions: bbp_rt::ArenaVec::new(), constants: bbp_rt::ArenaVec::new(), children: bbp_rt::ArenaVec::new(), units: bbp_rt::ArenaVec::new(), strings: bbp_rt::ArenaVec::new(), valid: false, error: crate::vm::LoadError::None, error_pc: -1i64, ins: bbp_rt::ArenaVec::new(), decoded: 0i64, depths: bbp_rt::ArenaVec::new(), deep_depths: bbp_rt::ArenaVec::new(), spans: bbp_rt::ArenaVec::new(), span_meta: bbp_rt::ArenaVec::new(), image: bbp_rt::ArenaVec::new(), cold: bbp_rt::ArenaVec::new(), aot_enabled: false, heights: bbp_rt::ArenaVec::new(), sites: bbp_rt::ArenaVec::new(), site_sources: bbp_rt::ArenaVec::new(), site_records: bbp_rt::ArenaVec::new(), patterns: bbp_rt::ArenaVec::new(), pattern_ops: bbp_rt::ArenaVec::new(), };
    let mut heap: crate::source_vm::Heap = crate::source_vm::Heap { omitted: 0i64, fills: bbp_rt::ArenaVec::new(), filled: bbp_rt::ArenaVec::new(), clean_object_shape: 0u32, field_cache: bbp_rt::ArenaVec::new(), resolution: crate::source_vm::ResolutionState { watch_words: 0i64, completed_epoch: 0u32, completed_end: 0i64, proto_epoch: 1u32, cache_epoch: 1u32, root_epoch: 1u32, spread_epoch_both: 0u32, spread_epoch_iter: 0u32, demand_watch: -1i64, external_watch: -1i64, names_watch: -1i64, root_view: crate::source_vm::RootView { shape: 0u32, overlay: -1i32, cursor: -1i32, frontier: -1i32, reads: -1i32, epoch: -1i32, }, }, demand_sites: bbp_rt::ArenaVec::new(), name_sites: bbp_rt::ArenaVec::new(), shape_sites_cache: bbp_rt::ArenaVec::new(), dictionary_sites: bbp_rt::ArenaVec::new(), dict_dir: bbp_rt::ArenaVec::new(), dict_buckets: bbp_rt::ArenaVec::new(), proto_watch: bbp_rt::ArenaVec::new(), proto_sites: bbp_rt::ArenaVec::new(), method_sites: bbp_rt::ArenaVec::new(), lexical_misses: bbp_rt::ArenaVec::new(), root_sites: bbp_rt::ArenaVec::new(), transition_cache: bbp_rt::ArenaVec::new(), initializers: bbp_rt::ArenaVec::new(), dictionary_revision: 0i64, pattern_cache: bbp_rt::ArenaVec::new(), pattern_chars: bbp_rt::ArenaVec::new(), tokens: bbp_rt::ArenaVec::new(), released: bbp_rt::ArenaVec::new(), intrinsics: bbp_rt::ArenaVec::new(), intrinsic_keys: crate::compiler_intrinsics::IntrinsicKeys { fields: crate::compiler_fields::CompilerFields { on: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, builtin: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, program: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, extended: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, names: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, info: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, demand: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, slots: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, mask: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, key: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, bit: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, brand_add: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, brand_has: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, brand_proto: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, global_array: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, global_object: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, global_math: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, array_is_array: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, array_from: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, math_imul: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, hooks_impl: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, hooks_ext: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, hooks_pred: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, pred_slot: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, hooks_satisfies: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, root_proxy: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, reg: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, demand_host: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, proto_slice: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, proto_ctor: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, proto_push: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, call: crate::compiler_fields::PrototypeField { owner: crate::value::js_hole(), method: crate::value::js_hole(), shape: 0u32, offset: 0i64, receiver_shape: 0u32, }, get: crate::compiler_fields::PrototypeField { owner: crate::value::js_hole(), method: crate::value::js_hole(), shape: 0u32, offset: 0i64, receiver_shape: 0u32, }, has: crate::compiler_fields::PrototypeField { owner: crate::value::js_hole(), method: crate::value::js_hole(), shape: 0u32, offset: 0i64, receiver_shape: 0u32, }, }, map_cell: crate::compiler_trie::MapCellKeys { ctor: crate::value::js_hole(), proto: crate::value::js_hole(), brand: crate::value::js_hole(), parent: crate::value::js_hole(), instance: crate::value::js_hole(), identity: crate::value::js_hole(), shape: 0u32, nil_key: crate::value::js_hole(), }, walk: crate::compiler_reduce::WalkKeys { entry: [crate::value::js_hole(); 2i64 as usize], vector: [crate::value::js_hole(); 2i64 as usize], fixed: [crate::value::js_hole(); 2i64 as usize], fn_call: crate::value::js_hole(), sequence: crate::value::js_hole(), walk: crate::value::js_hole(), integer: crate::value::js_hole(), reduced: crate::value::js_hole(), slots: crate::value::js_hole(), }, folds: crate::compiler_folds::FoldKeys { mapper: crate::value::js_hole(), filter: crate::value::js_hole(), inc: crate::value::js_hole(), dec: crate::value::js_hole(), identity: crate::value::js_hole(), odd: crate::value::js_hole(), even: crate::value::js_hole(), zero: crate::value::js_hole(), positive: crate::value::js_hole(), negative: crate::value::js_hole(), integer: crate::value::js_hole(), numeric: crate::value::js_hole(), fn_name: crate::value::js_hole(), nan: crate::value::js_hole(), parse_int: crate::value::js_hole(), parse_float: crate::value::js_hole(), }, comparison: crate::compiler_comparison::ComparisonKeys { pair_name: crate::value::js_hole(), path: crate::value::js_hole(), date: crate::value::js_hole(), count_key: crate::value::js_hole(), count_path: crate::value::js_hole(), counted: crate::value::js_hole(), equiv: crate::value::js_hole(), sequences: crate::value::js_hole(), sequential_test: crate::value::js_hole(), counted_test: crate::value::js_hole(), satisfies_fn: crate::value::js_hole(), v_count: crate::value::js_hole(), a_count: crate::value::js_hole(), m_count: crate::value::js_hole(), seq_key: crate::value::js_hole(), satisfies: crate::value::js_hole(), sets_has: crate::value::js_hole(), uuids: crate::value::js_hole(), uuids_has: crate::value::js_hole(), vars: crate::value::js_hole(), vars_has: crate::value::js_hole(), queues: crate::value::js_hole(), queues_has: crate::value::js_hole(), compared: crate::value::js_hole(), compared_key: crate::value::js_hole(), named: crate::value::js_hole(), named_key: crate::value::js_hole(), }, trie: crate::compiler_trie::TrieKeys { put: crate::value::js_hole(), writer: crate::value::js_hole(), example: crate::value::js_hole(), capacity: crate::value::js_hole(), count: crate::value::js_hole(), bitmap: crate::value::js_hole(), array: crate::value::js_hole(), edit: crate::value::js_hole(), dead: crate::value::js_hole(), persistent: crate::value::js_hole(), old: crate::value::js_hole(), entry: crate::value::js_hole(), literal: crate::value::js_hole(), example_entry: crate::value::js_hole(), value: crate::value::js_hole(), }, routing_shape: 0u32, paths: crate::compiler_values::ValuePathKeys { meta_slot: crate::value::js_hole(), extension: crate::value::js_hole(), meta_key: crate::value::js_hole(), watches: crate::value::js_hole(), method_name: crate::value::js_hole(), }, dispatch: crate::compiler_dispatch::DispatchKeys { get_key: crate::value::js_hole(), get_val: crate::value::js_hole(), maps: crate::value::js_hole(), sets: crate::value::js_hole(), maps_has: crate::value::js_hole(), sets_get: crate::value::js_hole(), array_lookup: crate::value::js_hole(), hash_lookup: crate::value::js_hole(), array_key: crate::value::js_hole(), hash_key: crate::value::js_hole(), arities: -1i64, resolved: -1i64, nth: crate::value::js_hole(), count: crate::value::js_hole(), conj: crate::value::js_hole(), from: crate::value::js_hole(), native: crate::value::js_hole(), external: crate::value::js_hole(), external_key: crate::value::js_hole(), cell: crate::value::js_hole(), dispatcher: crate::value::js_hole(), size: crate::value::js_hole(), default_name: crate::value::js_hole(), null_name: crate::value::js_hole(), bool_name: crate::value::js_hole(), array_name: crate::value::js_hole(), }, vectors: crate::compiler_vector::VectorKeys { conj_method: crate::value::js_hole(), hash_seq: crate::value::js_hole(), hash_seq_key: crate::value::js_hole(), indexed: crate::value::js_hole(), flat_set: crate::value::js_hole(), array_map: crate::value::js_hole(), hash_map: crate::value::js_hole(), view_rest: crate::value::js_hole(), sub: crate::value::js_hole(), shift: crate::value::js_hole(), root: crate::value::js_hole(), vector_seq: crate::value::js_hole(), view_next: crate::value::js_hole(), hash_method: crate::value::js_hole(), hash_test: crate::value::js_hole(), hash_path: crate::value::js_hole(), map_hash: crate::value::js_hole(), named_hash: crate::value::js_hole(), vector_hash: crate::value::js_hole(), set_hash: crate::value::js_hole(), impl_: crate::value::js_hole(), builtin_fn: crate::value::js_hole(), native_hash: crate::value::js_hole(), caller: crate::value::js_hole(), hash: crate::value::js_hole(), stored: crate::value::js_hole(), implements_key: crate::value::js_hole(), builtin: crate::value::js_hole(), number_ctor: crate::value::js_hole(), floor: crate::value::js_hole(), finite: crate::value::js_hole(), safe_integer: crate::value::js_hole(), includes: crate::value::js_hole(), hash_name: crate::value::js_hole(), mask_name: crate::value::js_hole(), marker_name: crate::value::js_hole(), arity_two: crate::value::js_hole(), minimum: crate::value::js_hole(), editor: crate::value::js_hole(), }, atoms: crate::compiler_atom::AtomKeys { ctor: crate::value::js_hole(), array_map: crate::value::js_hole(), map_proto: crate::value::js_hole(), empty_map: crate::value::js_hole(), loadable: crate::value::js_hole(), hooks: crate::value::js_hole(), is_loadable: crate::value::js_hole(), atom_proto: crate::value::js_hole(), key: crate::value::js_hole(), method: crate::value::js_hole(), builtin_fn: crate::value::js_hole(), meta: crate::value::js_hole(), validator: crate::value::js_hole(), instance_test: crate::value::js_hole(), builtin: crate::value::js_hole(), slot: crate::value::js_hole(), update: [crate::value::js_hole(); 3i64 as usize], }, hashing: crate::compiler_hash::HashKeys { pred: crate::value::js_hole(), slot: crate::value::js_hole(), drop: crate::value::js_hole(), map_test: crate::value::js_hole(), set_test: crate::value::js_hole(), vector_test: crate::value::js_hole(), list_test: crate::value::js_hole(), coll_test: crate::value::js_hole(), entry_test: crate::value::js_hole(), chunked_test: crate::value::js_hole(), entry: crate::value::js_hole(), named: crate::value::js_hole(), multi_fns: crate::value::js_hole(), multi_has: crate::value::js_hole(), sentinel: crate::value::js_hole(), math: crate::value::js_hole(), imul: crate::value::js_hole(), char_code_at: crate::value::js_hole(), entry_kind: crate::value::js_hole(), protocol_name: crate::value::js_hole(), native: crate::value::js_hole(), kinds: crate::value::js_hole(), marker: crate::value::js_hole(), }, cells: crate::compiler_intrinsics::CellKeys { indexed_seq: crate::value::js_hole(), indexed_class: crate::value::js_hole(), lazy_fn: crate::value::js_hole(), sequence: crate::value::js_hole(), chunk: crate::value::js_hole(), state: crate::value::js_hole(), atom_state: crate::value::js_hole(), record: crate::value::js_hole(), view: crate::value::js_hole(), indexed: crate::value::js_hole(), cell: crate::value::js_hole(), i: crate::value::js_hole(), vec: crate::value::js_hole(), base: crate::value::js_hole(), chunked: crate::value::js_hole(), }, registry: crate::compiler_registry::RegistryKeys { names: crate::value::js_hole(), reg: crate::value::js_hole(), demand: crate::value::js_hole(), ctor: crate::value::js_hole(), array: crate::value::js_hole(), is_array: crate::value::js_hole(), object_type: crate::value::js_hole(), at: crate::value::js_hole(), unit: crate::value::js_hole(), bundle: crate::value::js_hole(), once: crate::value::js_hole(), state: crate::value::js_hole(), ready: crate::value::js_hole(), root_proxy: crate::value::js_hole(), overlay: crate::value::js_hole(), products: crate::value::js_hole(), group: crate::value::js_hole(), order: crate::value::js_hole(), frontier: crate::value::js_hole(), cursor: crate::value::js_hole(), reads: crate::value::js_hole(), epoch: crate::value::js_hole(), result: crate::value::js_hole(), }, chunks: crate::compiler_chunks::ChunkKeys { chunk_type: crate::value::js_hole(), cons_type: crate::value::js_hole(), chunk_class: crate::value::js_hole(), cons_class: crate::value::js_hole(), comparisons: crate::value::js_hole(), count: crate::value::js_hole(), nth: crate::value::js_hole(), drop: crate::value::js_hole(), first: crate::value::js_hole(), rest: crate::value::js_hole(), next: crate::value::js_hole(), sum: crate::value::js_hole(), difference: crate::value::js_hole(), product: crate::value::js_hole(), quotient: crate::value::js_hole(), off: crate::value::js_hole(), end: crate::value::js_hole(), step: crate::value::js_hole(), hash: crate::value::js_hole(), chunk: crate::value::js_hole(), more: crate::value::js_hole(), seq_key: crate::value::js_hole(), next_key: crate::value::js_hole(), first_key: crate::value::js_hole(), rest_key: crate::value::js_hole(), nth_key: crate::value::js_hole(), count_key: crate::value::js_hole(), drop_key: crate::value::js_hole(), }, imports: crate::descriptor_import::ImportKeys { pop: crate::value::js_hole(), set_method: crate::value::js_hole(), environment: crate::value::js_hole(), character: crate::value::js_hole(), set_tag: crate::value::js_hole(), regex: crate::value::js_hole(), instant: crate::value::js_hole(), uuid: crate::value::js_hole(), queue: crate::value::js_hole(), js_array: crate::value::js_hole(), js_object: crate::value::js_hole(), slash: crate::value::js_hole(), slice: crate::value::js_hole(), generated: crate::value::js_hole(), symbol: crate::value::js_hole(), vector: crate::value::js_hole(), list: crate::value::js_hole(), empty: crate::value::js_hole(), }, descriptors: crate::descriptor_export::DescriptorKeys { nil: crate::value::js_hole(), boolean_tag: crate::value::js_hole(), number_tag: crate::value::js_hole(), string_tag: crate::value::js_hole(), vector: crate::value::js_hole(), list: crate::value::js_hole(), cons: crate::value::js_hole(), map: crate::value::js_hole(), tail: crate::value::js_hole(), first: crate::value::js_hole(), rest: crate::value::js_hole(), length: crate::value::js_hole(), push: crate::value::js_hole(), remove: crate::value::js_hole(), next: crate::value::js_hole(), object_ctor: crate::value::js_hole(), same: crate::value::js_hole(), active: crate::value::js_hole(), peak: crate::value::js_hole(), maximum: crate::value::js_hole(), filter: crate::value::js_hole(), weak_set: crate::value::js_hole(), entry: crate::value::js_hole(), item: crate::value::js_hole(), hash: crate::value::js_hole(), }, sequences: crate::compiler_intrinsics::SequenceKeys { lazy_cell: crate::value::js_hole(), cons_cell: crate::value::js_hole(), seq_protocol: crate::value::js_hole(), seq_key: crate::value::js_hole(), first_key: crate::value::js_hole(), rest_key: crate::value::js_hole(), next_key: crate::value::js_hole(), hooks: crate::value::js_hole(), program_method: crate::value::js_hole(), extended: crate::value::js_hole(), index: crate::value::js_hole(), empty: crate::value::js_hole(), self_seq: crate::value::js_hole(), cell_seq: crate::value::js_hole(), empty_seq: crate::value::js_hole(), view_seq: crate::value::js_hole(), cell_first: crate::value::js_hole(), empty_first: crate::value::js_hole(), view_first: crate::value::js_hole(), list_rest: crate::value::js_hole(), cell_rest: crate::value::js_hole(), empty_rest: crate::value::js_hole(), list_next: crate::value::js_hole(), empty_next: crate::value::js_hole(), }, equiv_key: crate::value::js_hole(), callable_values: crate::value::js_hole(), identifier: crate::value::js_hole(), name: crate::value::js_hole(), keyword: crate::value::js_hole(), symbol: crate::value::js_hole(), meta: crate::value::js_hole(), brand: crate::value::js_hole(), brand_has: crate::value::js_hole(), brand_add: crate::value::js_hole(), brand_id: crate::value::js_hole(), parent: crate::value::js_hole(), instance_proto: crate::value::js_hole(), add: crate::value::js_hole(), prototype_name: crate::value::js_hole(), lookup_key: crate::value::js_hole(), example2: crate::value::js_hole(), example3: crate::value::js_hole(), type_slot: -1i64, name_slot: -1i64, array2: crate::value::js_hole(), array3: crate::value::js_hole(), slot_first: crate::value::js_hole(), op_paths: crate::value::js_hole(), get_path: crate::value::js_hole(), no_branch: crate::value::js_hole(), method_names: crate::value::js_hole(), field_index: crate::value::js_hole(), members: crate::value::js_hole(), call_key: crate::value::js_hole(), on: crate::value::js_hole(), key: crate::value::js_hole(), bit: crate::value::js_hole(), table: crate::value::js_hole(), keywords: crate::value::js_hole(), owned: crate::value::js_hole(), kind: crate::value::js_hole(), fqn: crate::value::js_hole(), spelling: crate::value::js_hole(), count: crate::value::js_hole(), array: crate::value::js_hole(), cell: crate::value::js_hole(), get: crate::value::js_hole(), has: crate::value::js_hole(), extended: crate::value::js_hole(), info: crate::value::js_hole(), mask: crate::value::js_hole(), demand: crate::value::js_hole(), slots: crate::value::js_hole(), iequiv: crate::value::js_hole(), equiv: crate::value::js_hole(), keyword_equiv: crate::value::js_hole(), symbol_equiv: crate::value::js_hole(), }, buffer_end: 0i64, buffer_data: bbp_rt::ArenaVec::new(), code: code, identity: 0i64, limits: limits(limit, stack_limit), extras: bbp_rt::ArenaVec::new(), nodes: bbp_rt::ArenaVec::new(), values: bbp_rt::ArenaVec::new(), properties: bbp_rt::ArenaVec::new(), shapes: bbp_rt::ArenaVec::new(), accessors: bbp_rt::ArenaVec::new(), keys: bbp_rt::ArenaVec::new(), interned: 0i64, image_written: false, units: bbp_rt::ArenaVec::new(), latin1: bbp_rt::ArenaVec::new(), strings: bbp_rt::ArenaVec::new(), constants: bbp_rt::ArenaVec::new(), work: 0i64, source_bytes: bbp_rt::ArenaVec::new(), source_ranges: bbp_rt::ArenaVec::new(), locations: bbp_rt::ArenaVec::new(), property_rows: 0i64, image: crate::source_vm::Tops { omitted: 0i64, nodes: 0i64, values: 0i64, properties: 0i64, units: 0i64, strings: 0i64, latin1: 0i64, shapes: 0i64, accessors: 0i64, conts: 0i64, }, conts: bbp_rt::ArenaVec::new(), pending: crate::value::js_undefined(), proxy_method: -1i64, proxy_at: crate::value::js_undefined(), proxy_key: crate::value::js_undefined(), fault: crate::source_vm::Fault::None, global: crate::value::js_undefined(), call_method: crate::value::js_undefined(), boot_count: 0i64, initializer_count: 0i64, producer_count: 0i64, live_jobs: 0i64, slack: crate::reclaim::Slack { nodes: 0i64, values: 0i64, properties: 0i64, units: 0i64, strings: 0i64, shapes: 0i64, conts: 0i64, }, reclaim: false, reclaims: 0i64, rehashes: 0i64, latin1_spare: 0i64, registry: crate::value::js_null(), random: 0u64, };
    let mut roots: bbp_rt::ArenaVec<crate::snapshot::Binding> = bbp_rt::ArenaVec::new();
    {
        let mut image: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
        if !(input(&mut image, 0u64, bin_wire)) {
            return;
        }
        let mut aot_match: bool = ((crate::aot_services::aot_image_hash() != 0u64) && (aot_hash_gsp(&(image)[..]) == crate::aot_services::aot_image_hash()));
        if !(bootstrap(&mut heap, &(image)[..], &mut roots)) {
            fail(b"Invalid BBP service image" as &[u8], 0u64, bin_wire);
            return;
        }
        heap.code.aot_enabled = aot_match;
    }
    dispatch(&mut heap, &(roots)[..], limit, 0u64, 0i64, 0i64);
}

pub fn aot_hash_gsp(bytes: &[u8]) -> u64 {
    let mut h: u64 = 14695981039346656037u64;
    for &b in (bytes)[..].iter() {
        h ^= ((b) as u64);
        h = (h).wrapping_mul(1099511628211u64);
    }
    return if (h == 0u64) {
        1u64
    } else { h };
}

#[inline(always)]
pub fn chan_param(handle: u64, which: i64) -> i64 { bbp_rt::externs::bbp_chan_param(handle, which) }

#[inline(always)]
pub fn chan_send_rep(handle: u64, tag: i64, data: &[u8], used: i64) { bbp_rt::externs::bbp_chan_send_rep(handle, tag, data, used) }

#[inline(always)]
pub fn chan_image_len(handle: u64) -> i64 { bbp_rt::externs::bbp_chan_image_len(handle) }

#[inline(always)]
pub fn chan_image_read(handle: u64, offset: i64, count: i64, out: &mut bbp_rt::ArenaVec<u8>) -> bool { bbp_rt::externs::bbp_chan_image_read(handle, offset, count, out) }

#[inline(always)]
pub fn chan_cancelled(handle: u64) -> bool { bbp_rt::externs::bbp_chan_is_cancelled(handle) }

#[inline(always)]
pub fn chan_wait_req_len(handle: u64) -> i64 { bbp_rt::externs::bbp_chan_wait_req_len(handle) }

#[inline(always)]
pub fn chan_req_is_restore(handle: u64) -> bool { bbp_rt::externs::bbp_chan_req_is_restore(handle) }

#[inline(always)]
pub fn chan_skip_req(handle: u64) { bbp_rt::externs::bbp_chan_skip_req(handle) }

#[inline(always)]
pub fn chan_take_req(handle: u64, out: &mut bbp_rt::ArenaVec<u8>) { bbp_rt::externs::bbp_chan_take_req(handle, out) }

#[inline(always)]
pub fn chan_push_drops(handle: u64, raw: &[u8]) { bbp_rt::externs::bbp_chan_push_drops(handle, raw) }

#[inline(always)]
pub fn chan_worker_exited(handle: u64, ok: bool, reason: &[u8]) { bbp_rt::externs::bbp_chan_worker_exited(handle, ok, reason) }

