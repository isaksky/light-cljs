// Emitted from crates/big-boy-pants-js/src/compiler_trie.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum Branch {
    Empty,
    Leaf {
        item: u8,
    },
    Child {
        row: u16,
    },
}
unsafe impl bbp_rt::Pod for Branch {}
impl bbp_rt::GooseDisplay for Branch {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            Branch::Empty => b"Branch.Empty",
            Branch::Leaf { .. } => b"Branch.Leaf",
            Branch::Child { .. } => b"Branch.Child",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct MapCellKeys {
    pub ctor: crate::value::Value,
    pub proto: crate::value::Value,
    pub brand: crate::value::Value,
    pub parent: crate::value::Value,
    pub instance: crate::value::Value,
    pub identity: crate::value::Value,
    pub shape: u32,
    pub nil_key: crate::value::Value,
}
unsafe impl bbp_rt::Pod for MapCellKeys {}
impl Default for MapCellKeys {
    fn default() -> Self {
        Self {
            ctor: crate::value::js_hole(),
            proto: crate::value::js_hole(),
            brand: crate::value::js_hole(),
            parent: crate::value::js_hole(),
            instance: crate::value::js_hole(),
            identity: crate::value::js_hole(),
            shape: 0u32,
            nil_key: crate::value::js_hole(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct TrieKeys {
    pub put: crate::value::Value,
    pub writer: crate::value::Value,
    pub example: crate::value::Value,
    pub capacity: crate::value::Value,
    pub count: crate::value::Value,
    pub bitmap: crate::value::Value,
    pub array: crate::value::Value,
    pub edit: crate::value::Value,
    pub dead: crate::value::Value,
    pub persistent: crate::value::Value,
    pub old: crate::value::Value,
    pub entry: crate::value::Value,
    pub literal: crate::value::Value,
    pub example_entry: crate::value::Value,
    pub value: crate::value::Value,
}
unsafe impl bbp_rt::Pod for TrieKeys {}
impl Default for TrieKeys {
    fn default() -> Self {
        Self {
            put: crate::value::js_hole(),
            writer: crate::value::js_hole(),
            example: crate::value::js_hole(),
            capacity: crate::value::js_hole(),
            count: crate::value::js_hole(),
            bitmap: crate::value::js_hole(),
            array: crate::value::js_hole(),
            edit: crate::value::js_hole(),
            dead: crate::value::js_hole(),
            persistent: crate::value::js_hole(),
            old: crate::value::js_hole(),
            entry: crate::value::js_hole(),
            literal: crate::value::js_hole(),
            example_entry: crate::value::js_hole(),
            value: crate::value::js_hole(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct TrieLevel {
    pub kind: crate::value::Value,
    pub slots: crate::value::Value,
    pub index: i64,
    pub count: crate::value::Value,
    pub capacity: crate::value::Value,
}
unsafe impl bbp_rt::Pod for TrieLevel {}
impl Default for TrieLevel {
    fn default() -> Self {
        Self {
            kind: crate::value::Value::default(),
            slots: crate::value::Value::default(),
            index: 0i64,
            count: crate::value::Value::default(),
            capacity: crate::value::Value::default(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct ReplaceLeaf {
    pub slot: crate::value::Value,
    pub key: crate::value::Value,
    pub hash: crate::value::Value,
    pub old: i64,
    pub result: i64,
    pub new_key: i64,
    pub new_hash: i64,
}
unsafe impl bbp_rt::Pod for ReplaceLeaf {}
impl Default for ReplaceLeaf {
    fn default() -> Self {
        Self {
            slot: crate::value::js_hole(),
            key: crate::value::js_hole(),
            hash: crate::value::js_hole(),
            old: (((-(1i64))) as i64),
            result: (((-(1i64))) as i64),
            new_key: (((-(1i64))) as i64),
            new_hash: (((-(1i64))) as i64),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct TrieWalk {
    pub slots: crate::value::Value,
    pub at: i64,
    pub length: i64,
}
unsafe impl bbp_rt::Pod for TrieWalk {}
impl Default for TrieWalk {
    fn default() -> Self {
        Self {
            slots: crate::value::Value::default(),
            at: 0i64,
            length: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Bitmap {
    pub depth: i64,
    pub slots: [Branch; 32],
    pub count: i64,
    pub length: i64,
    pub value: crate::value::Value,
}
unsafe impl bbp_rt::Pod for Bitmap {}
impl Default for Bitmap {
    fn default() -> Self {
        Self {
            depth: 0i64,
            slots: [Branch::Empty; 32i64 as usize],
            count: 0i64,
            length: 0i64,
            value: crate::value::js_hole(),
        }
    }
}

pub fn can_make_hash_cell(job: &mut crate::source_vm::Job<'_>, mut proto: crate::value::Value) -> bool {
    
    
    
    return (((((((((((((job.heap.intrinsic_keys.map_cell.shape != 0u32) && (job.heap.intrinsic_keys.map_cell.proto == proto)) && crate::value::is_symbol(job.heap.intrinsic_keys.map_cell.identity)) && crate::value::is_object(job.heap.intrinsic_keys.map_cell.brand)) && ((((job.frames).len() as i64)).wrapping_add(10i64) < job.heap.limits.frames)) && (((((job.locals).len() as i64)).wrapping_add(((job.operands).len() as i64))).wrapping_add(256i64) < job.heap.limits.stack)) && ({ let _a0 = ((crate::value::id(job.heap.intrinsic_keys.map_cell.brand)) as i64); crate::realm::prototype(&*(job.heap), _a0) } == job.heap.intrinsic_keys.map_cell.parent)) && ({ let _a1 = job.heap.intrinsic_keys.map_cell.brand; let _a2 = job.heap.intrinsic_keys.prototype_name; crate::compiler_intrinsics::data_slot(job.heap, _a1, _a2) } == job.heap.intrinsic_keys.map_cell.instance)) && { let _a3 = job.heap.intrinsic_keys.map_cell.ctor; let _a4: [crate::value::Value; 4] = [job.heap.intrinsic_keys.count, job.heap.intrinsic_keys.vectors.root, job.heap.intrinsic_keys.map_cell.nil_key, job.heap.intrinsic_keys.trie.literal]; crate::compiler_chunks::chunk_prototype(job.heap, _a3, proto, &_a4[..]) }) && crate::compiler_intrinsics::can_stamp(job.heap)) && crate::source_vm::nodes_fit(&*(job.heap), 2i64)) && (((((job.heap.properties).len() as i64)).wrapping_sub(job.heap.image.properties)).wrapping_add(4i64) <= job.heap.limits.properties)) && (job.heap.fault == crate::source_vm::Fault::None));
}

pub fn new_hash_cell(h: &mut crate::source_vm::Heap, args: &[crate::value::Value]) -> crate::value::Value {
    
    
    let mut v: crate::value::Value = { let _a0 = h.intrinsic_keys.map_cell.shape; let _a1: [crate::value::Value; 4] = [crate::realm::arg(args, 0i64), crate::realm::arg(args, 1i64), crate::realm::arg(args, 2i64), crate::realm::arg(args, 3i64)]; let _a2 = crate::source_vm::compact_link(h.intrinsic_keys.map_cell.proto); let _a3 = crate::source_vm::compact_link(h.intrinsic_keys.map_cell.identity); crate::source_vm::shaped_object(h, _a0, &_a1[..], _a2, _a3) };
    if !(crate::value::is_object(v)) {
        return crate::value::js_undefined();
    }
    let mut storage: i64 = crate::private::private_storage(h, v);
    if ((storage < 0i64) || !({ let _a4 = crate::source_vm::Property { key: h.intrinsic_keys.brand_id, value: crate::value::js_undefined(), attrs: crate::source_vm::attr_writable(), }; crate::source_vm::dict_append(h, storage, _a4) })) {
        return crate::value::js_undefined();
    }
    return v;
}

pub fn trie_field(job: &mut crate::source_vm::Job<'_>, mut obj: crate::value::Value, mut key: crate::value::Value) -> i64 {
    
    if ((!(crate::value::is_object(obj)) || ({ let _a0 = ((crate::value::id(obj)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 0i8)) || !({ let _a1 = ((crate::value::id(obj)) as i64); crate::source_vm::writable(&*(job), _a1) })) {
        return -1i64;
    }
    let mut p: crate::source_vm::Own = { let _a2 = ((crate::value::id(obj)) as i64); crate::source_vm::find_own(job.heap, _a2, key) };
    return if ((p.found && !(crate::value::is_accessor(p.value))) && ((p.attrs & crate::source_vm::attr_writable()) != 0u8)) {
        p.index
    } else { -1i64 };
}

pub fn edit_integer_map(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value]) -> crate::value::Value {
    if (((((args).len() as i64) != 3i64) || !(crate::value::is_number(bbp_rt::idx_nobc(&(args)[..], (1i64) as usize)))) || !(crate::value::is_number(bbp_rt::idx_nobc(&(args)[..], (2i64) as usize)))) {
        return crate::value::js_hole();
    }
    let mut map: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize);
    let mut key: f64 = crate::value::num(bbp_rt::idx_nobc(&(args)[..], (1i64) as usize));
    if (!(((key > -2147483647.0f64) && (key < 2147483647.0f64))) || (key != crate::gs_std_math::trunc__f64(key))) {
        return crate::value::js_hole();
    }
    
    
    
    let mut n: i64 = crate::source_vm::number_index({ let _a0 = job.heap.intrinsic_keys.count; crate::compiler_intrinsics::data_slot(job.heap, map, _a0) });
    if ((((n < 9i64) || !(crate::value::is_null({ let _a1 = job.heap.intrinsic_keys.trie.literal; crate::compiler_intrinsics::data_slot(job.heap, map, _a1) }))) || !(crate::value::is_object(job.heap.intrinsic_keys.trie.example_entry))) || !(crate::source_vm::clean_indices(job.heap))) {
        return crate::value::js_hole();
    }
    let mut bits: i64 = crate::source_vm::to_uint32(key);
    let mut current: crate::value::Value = { let _a2 = job.heap.intrinsic_keys.vectors.root; crate::compiler_intrinsics::data_slot(job.heap, map, _a2) };
    for depth in 0i64..(7i64) {
        if (!(crate::value::is_null({ let _a3 = job.heap.intrinsic_keys.trie.edit; crate::compiler_intrinsics::data_slot(job.heap, current, _a3) })) || ({ let _a4 = job.heap.intrinsic_keys.trie.edit; trie_field(job, current, _a4) } < 0i64)) {
            return crate::value::js_hole();
        }
        let mut slots: crate::value::Value = { let _a5 = job.heap.intrinsic_keys.slots; crate::compiler_intrinsics::data_slot(job.heap, current, _a5) };
        if !(crate::value::is_object(slots)) {
            return crate::value::js_hole();
        }
        let a: crate::source_vm::Node = *({ let _a6 = ((crate::value::id(slots)) as i64); crate::source_vm::node(&*(job.heap), _a6) });
        if ((((a.kind != 1i8) || crate::source_vm::initialized(&a)) || !(crate::source_vm::implicit_parent(&a))) || (a.length > 32u32)) {
            return crate::value::js_hole();
        }
        let mut index: i64 = ((bits).wrapping_shr(((depth).wrapping_mul(5i64)) as u32) & 31i64);
        let mut old: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(job.heap), slots, index);
        if !(crate::value::is_hole(old)) {
            current = old;
            continue;
        }
        let mut kind: crate::value::Value = { let _a7 = job.heap.intrinsic_keys.hashing.entry_kind; crate::compiler_intrinsics::data_slot(job.heap, current, _a7) };
        let mut count: i64 = crate::source_vm::number_index({ let _a8 = job.heap.intrinsic_keys.trie.count; crate::compiler_intrinsics::data_slot(job.heap, current, _a8) });
        if (((((((count < 1i64) || (count >= 16i64)) || !(crate::value::is_string(kind))) || !({ let _a9 = job.heap.intrinsic_keys.trie.bitmap; crate::source_vm::same_text(&*(job.heap), kind, _a9) })) || crate::source_vm::non_extensible(&a)) || (crate::source_vm::array_flags(&a) != 0u32)) || !({ let _a10 = ((crate::value::id(slots)) as i64); crate::source_vm::writable(&*(job), _a10) })) {
            return crate::value::js_hole();
        }
        let mut size: i64 = { let _a11 = job.heap.intrinsic_keys.count; trie_field(job, map, _a11) };
        let mut cap: i64 = { let _a12 = job.heap.intrinsic_keys.trie.capacity; trie_field(job, current, _a12) };
        let mut used: i64 = { let _a13 = job.heap.intrinsic_keys.trie.count; trie_field(job, current, _a13) };
        if (((size < 0i64) || (cap < 0i64)) || (used < 0i64)) {
            return crate::value::js_hole();
        }
        let mut shape: u32 = leaf_layout(job.heap);
        if (shape == 0u32) {
            return crate::value::js_hole();
        }
        let mut entry: crate::value::Value = { let _a14: [crate::value::Value; 3] = [bbp_rt::idx_nobc(&(args)[..], (1i64) as usize), bbp_rt::idx_nobc(&(args)[..], (2i64) as usize), crate::value::number(((crate::source_vm::signed32(bits)) as f64))]; let _a15 = crate::source_vm::NodeLink::Empty; let _a16 = crate::source_vm::NodeLink::Undefined; crate::source_vm::shaped_object(job.heap, shape, &_a14[..], _a15, _a16) };
        if ((job.heap.fault != crate::source_vm::Fault::None) || !(crate::source_vm::set_element(job.heap, slots, index, entry))) {
            return crate::value::js_undefined();
        }
        { let _a17 = ((crate::value::id(current)) as i64); let _a18 = crate::value::number((((count).wrapping_add(1i64)) as f64)); crate::source_vm::write_own(job.heap, _a17, cap, _a18) };
        { let _a19 = ((crate::value::id(current)) as i64); let _a20 = crate::value::number((((count).wrapping_add(1i64)) as f64)); crate::source_vm::write_own(job.heap, _a19, used, _a20) };
        { let _a21 = ((crate::value::id(map)) as i64); let _a22 = crate::value::number((((n).wrapping_add(1i64)) as f64)); crate::source_vm::write_own(job.heap, _a21, size, _a22) };
        return map;
    }
    return crate::value::js_hole();
}

pub fn leaf_layout(h: &mut crate::source_vm::Heap) -> u32 {
    
    let mut entry: crate::value::Value = h.intrinsic_keys.trie.example_entry;
    if !(crate::value::is_object(entry)) {
        return 0u32;
    }
    let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(entry)) as i64); crate::source_vm::node(&*(h), _a0) });
    if ((((n.kind != 0i8) || crate::source_vm::initialized(&n)) || (crate::source_vm::key_count(&n) != 3u32)) || (crate::source_vm::shape_id(&n) == 0u32)) {
        return 0u32;
    }
    for (_i1, &key) in ([h.intrinsic_keys.key, h.intrinsic_keys.trie.value, h.intrinsic_keys.vectors.hash])[..].iter().enumerate() {
        let i: i64 = _i1 as i64;
        let mut p: crate::source_vm::Own = { let _a2 = ((crate::value::id(entry)) as i64); crate::source_vm::find_own(h, _a2, key) };
        if (((!(p.found) || (p.index != i)) || (p.attrs != crate::source_vm::attrs_data())) || crate::value::is_accessor(p.value)) {
            return 0u32;
        }
    }
    return crate::source_vm::shape_id(&n);
}

pub fn ordinary_routing_slots(h: &mut crate::source_vm::Heap, mut a: crate::value::Value) -> bool {
    if !(crate::value::is_object(a)) {
        return false;
    }
    let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(h), _a0) });
    
    return ((((((n.kind == 1i8) && !(crate::source_vm::initialized(&n))) && crate::source_vm::implicit_parent(&n)) && (n.length <= 32u32)) && ({ let _a1 = h.intrinsic_keys.registry.ctor; crate::compiler_intrinsics::data_slot(h, a, _a1) } == crate::value::object(crate::realm::array_constructor_row()))) && { let _a2 = { let _a3 = h.intrinsic_keys.imports.slice; crate::compiler_intrinsics::data_slot(h, a, _a3) }; let _a4 = crate::realm::Builtin::ArrayPrototypeSlice; crate::compiler_intrinsics::builtin_slot(&*(h), _a2, _a4) });
}

pub fn trie_assoc(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value]) -> crate::value::Value {
    if (((((((args).len() as i64) < 6i64) || (((args).len() as i64) > 7i64)) || (((((args).len() as i64) == 7i64) && !(crate::value::is_undefined(bbp_rt::idx_nobc(&(args)[..], (6i64) as usize)))) && (bbp_rt::idx_nobc(&(args)[..], (6i64) as usize) != crate::value::boolean(true)))) || !(crate::value::is_number(bbp_rt::idx_nobc(&(args)[..], (2i64) as usize)))) || !(crate::value::is_object(bbp_rt::idx_nobc(&(args)[..], (3i64) as usize)))) {
        return crate::value::js_hole();
    }
    
    
    
    if ((job.heap.intrinsic_keys.routing_shape == 0u32) || !(crate::source_vm::clean_indices(job.heap))) {
        return crate::value::js_hole();
    }
    let mut shift: i64 = crate::source_vm::number_index(bbp_rt::idx_nobc(&(args)[..], (1i64) as usize));
    let mut hash: i64 = crate::source_vm::to_uint32(crate::value::num(bbp_rt::idx_nobc(&(args)[..], (2i64) as usize)));
    let mut edit: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (4i64) as usize);
    let mut entry: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (3i64) as usize);
    let mut result: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (5i64) as usize);
    let mut mutable: bool = crate::value::is_object(edit);
    if mutable {
        if !(crate::value::is_undefined({ let _a0 = job.heap.intrinsic_keys.trie.persistent; crate::compiler_intrinsics::data_slot(job.heap, edit, _a0) })) {
            return crate::value::js_hole();
        }
    } else if (!(crate::value::is_null(edit)) && !(crate::value::is_undefined(edit))) {
        return crate::value::js_hole();
    }
    let mut current: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize);
    let mut leaf: ReplaceLeaf = ReplaceLeaf { slot: crate::value::js_hole(), key: crate::value::js_hole(), hash: crate::value::js_hole(), old: -1i64, result: -1i64, new_key: -1i64, new_hash: -1i64, };
    let mut levels: bbp_rt::InlineVec<TrieLevel, 7> = bbp_rt::InlineVec::new();
    if (crate::value::is_object(current) && !(crate::array_callbacks::intrinsic_species(job.heap))) {
        return crate::value::js_hole();
    }
    loop {
        if (((shift < 0i64) || (shift > 30i64)) || (((levels).len() as i64) >= 7i64)) {
            return crate::value::js_hole();
        }
        let mut index: i64 = ((hash).wrapping_shr((shift) as u32) & 31i64);
        if (crate::value::is_null(current) || crate::value::is_undefined(current)) {
            if ({ let _a1 = job.heap.intrinsic_keys.registry.array; crate::source_vm::lexical_entry(job, _a1) }.found || ({ let _a2 = job.heap.global; let _a3: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.global_array); crate::compiler_fields::field_value(job.heap, _a2, &_a3) } != crate::value::object(crate::realm::array_constructor_row()))) {
                return crate::value::js_hole();
            }
            { let _pv4 = TrieLevel { kind: job.heap.intrinsic_keys.trie.bitmap, slots: crate::value::js_null(), index: index, count: crate::value::number(1.0f64), capacity: crate::value::number(if mutable {
                4.0f64
            } else { 1.0f64 }), }; (levels).push(_pv4) };
            break;
        }
        let mut kind: crate::value::Value = { let _a5 = job.heap.intrinsic_keys.hashing.entry_kind; crate::compiler_intrinsics::data_slot(job.heap, current, _a5) };
        let mut array: bool = (crate::value::is_string(kind) && { let _a6 = job.heap.intrinsic_keys.trie.array; crate::source_vm::same_text(&*(job.heap), kind, _a6) });
        if (!(array) && !((crate::value::is_string(kind) && { let _a7 = job.heap.intrinsic_keys.trie.bitmap; crate::source_vm::same_text(&*(job.heap), kind, _a7) }))) {
            return crate::value::js_hole();
        }
        let mut slots: crate::value::Value = { let _a8 = job.heap.intrinsic_keys.slots; crate::compiler_intrinsics::data_slot(job.heap, current, _a8) };
        if !(ordinary_routing_slots(job.heap, slots)) {
            return crate::value::js_hole();
        }
        if mutable {
            let mut owner: crate::value::Value = { let _a9 = job.heap.intrinsic_keys.trie.edit; crate::compiler_intrinsics::data_slot(job.heap, current, _a9) };
            if crate::value::is_hole(owner) {
                return crate::value::js_hole();
            }
            if (owner == edit) {
                if ((((levels).len() as i64) != 0i64) || array) {
                    return crate::value::js_hole();
                }
                return owned_insert(job, current, slots, index, entry);
            }
        }
        let mut n: i64 = crate::source_vm::number_index({ let _a10 = job.heap.intrinsic_keys.trie.count; crate::compiler_intrinsics::data_slot(job.heap, current, _a10) });
        if ((n < 0i64) || (n > 32i64)) {
            return crate::value::js_hole();
        }
        let mut slot: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(job.heap), slots, index);
        let mut empty: bool = ((crate::value::is_hole(slot) || crate::value::is_null(slot)) || crate::value::is_undefined(slot));
        if array {
            { let _pv11 = TrieLevel { kind: kind, slots: slots, index: index, count: crate::value::number(if empty {
                (((n).wrapping_add(1i64)) as f64)
            } else { ((n) as f64) }), capacity: crate::value::number(0.0f64), }; (levels).push(_pv11) };
        } else {
            let mut capacity: i64 = crate::source_vm::number_index({ let _a12 = job.heap.intrinsic_keys.trie.capacity; crate::compiler_intrinsics::data_slot(job.heap, current, _a12) });
            if ((capacity < 0i64) || (capacity > 64i64)) {
                return crate::value::js_hole();
            }
            if empty {
                if ((n >= 16i64) && (!(mutable) || (n >= capacity))) {
                    return crate::value::js_hole();
                }
                let mut next: i64 = if (mutable && (n >= capacity)) {
                    (n).wrapping_add(4i64)
                } else { (n).wrapping_add(1i64) };
                { let _pv13 = TrieLevel { kind: kind, slots: slots, index: index, count: crate::value::number((((n).wrapping_add(1i64)) as f64)), capacity: crate::value::number(((next) as f64)), }; (levels).push(_pv13) };
                break;
            }
            { let _pv14 = TrieLevel { kind: kind, slots: slots, index: index, count: crate::value::number(((n) as f64)), capacity: crate::value::number(if mutable {
                (((n).wrapping_add(1i64)) as f64)
            } else { ((capacity) as f64) }), }; (levels).push(_pv14) };
            let mut child: crate::value::Value = { let _a15 = job.heap.intrinsic_keys.hashing.entry_kind; crate::compiler_intrinsics::data_slot(job.heap, slot, _a15) };
            if crate::value::is_undefined(child) {
                if mutable {
                    let mut dead: crate::value::Value = { let _a16 = job.heap.intrinsic_keys.trie.dead; crate::compiler_intrinsics::data_slot(job.heap, edit, _a16) };
                    if (crate::value::is_hole(dead) || crate::source_vm::truthy(&*(job.heap), dead)) {
                        return crate::value::js_hole();
                    }
                }
                if !(matching_leaf(job, &mut leaf, slot, entry, result)) {
                    return crate::value::js_hole();
                }
                break;
            }
            if !(crate::value::is_string(child)) {
                return crate::value::js_hole();
            }
        }
        current = if empty {
            crate::value::js_null()
        } else { slot };
        shift = (shift).wrapping_add(5i64);
    }
    if (((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a17 = (2i64).wrapping_mul(((levels).len() as i64)); crate::source_vm::nodes_fit(&*(job.heap), _a17) })) || !({ let _a18 = ((32i64).wrapping_add((5i64).wrapping_sub(crate::source_vm::inline_slots__i64(0i64)))).wrapping_mul(((levels).len() as i64)); crate::source_vm::values_fit(&*(job.heap), _a18) })) {
        return crate::value::js_hole();
    }
    let mut i: i64 = ((levels).len() as i64);
    let mut value: crate::value::Value = entry;
    while (i > 0i64) {
        i = (i).wrapping_sub(1i64);
        value = { let _a19: TrieLevel = *(&levels[(i) as usize]); let _a20 = job.heap.intrinsic_keys.routing_shape; copied_level(job.heap, &_a19, _a20, edit, value) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
    }
    if crate::value::is_object(leaf.slot) {
        { let _a21 = ((crate::value::id(result)) as i64); let _a22 = leaf.old; let _a23 = leaf.slot; crate::source_vm::write_own(job.heap, _a21, _a22, _a23) };
        { let _a24 = ((crate::value::id(entry)) as i64); let _a25 = leaf.new_key; let _a26 = leaf.key; crate::source_vm::write_own(job.heap, _a24, _a25, _a26) };
        { let _a27 = ((crate::value::id(entry)) as i64); let _a28 = leaf.new_hash; let _a29 = leaf.hash; crate::source_vm::write_own(job.heap, _a27, _a28, _a29) };
        { let _a30 = ((crate::value::id(result)) as i64); let _a31 = leaf.result; crate::source_vm::write_own(job.heap, _a30, _a31, entry) };
    }
    return value;
}

pub fn owned_insert(job: &mut crate::source_vm::Job<'_>, mut current: crate::value::Value, mut slots: crate::value::Value, index: i64, mut entry: crate::value::Value) -> crate::value::Value {
    
    
    let row: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(current)) as i64); crate::source_vm::node(&*(job.heap), _a0) });
    if ((((((row.kind != 0i8) || crate::source_vm::initialized(&row)) || (crate::source_vm::shape_id(&row) != job.heap.intrinsic_keys.routing_shape)) || !({ let _a1 = ((crate::value::id(current)) as i64); crate::source_vm::writable(&*(job), _a1) })) || !(crate::source_vm::dense(job, slots))) || !({ let _a2 = ((crate::value::id(slots)) as i64); crate::source_vm::writable(&*(job), _a2) })) {
        return crate::value::js_hole();
    }
    let mut slot: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(job.heap), slots, index);
    if ((!(crate::value::is_hole(slot)) && !(crate::value::is_null(slot))) && !(crate::value::is_undefined(slot))) {
        return crate::value::js_hole();
    }
    let mut capacity: i64 = crate::source_vm::number_index({ let _a3 = ((crate::value::id(current)) as i64); crate::source_vm::slot_value(&*(job.heap), _a3, 3i64) });
    let mut count: i64 = crate::source_vm::number_index({ let _a4 = ((crate::value::id(current)) as i64); crate::source_vm::slot_value(&*(job.heap), _a4, 4i64) });
    if (((((((capacity < 0i64) || (capacity > 64i64)) || (count < 0i64)) || (count >= 32i64)) || ((count >= 16i64) && (count >= capacity))) || (job.heap.fault != crate::source_vm::Fault::None)) || !(crate::source_vm::values_fit(&*(job.heap), 32i64))) {
        return crate::value::js_hole();
    }
    if !(crate::source_vm::set_element(job.heap, slots, index, entry)) {
        return crate::value::js_undefined();
    }
    if (count >= capacity) {
        { let _a5 = ((crate::value::id(current)) as i64); let _a6 = crate::value::number((((count).wrapping_add(4i64)) as f64)); crate::source_vm::write_own(job.heap, _a5, 3i64, _a6) };
    }
    { let _a7 = ((crate::value::id(current)) as i64); let _a8 = crate::value::number((((count).wrapping_add(1i64)) as f64)); crate::source_vm::write_own(job.heap, _a7, 4i64, _a8) };
    return current;
}

pub fn matching_leaf(job: &mut crate::source_vm::Job<'_>, leaf: &mut ReplaceLeaf, mut slot: crate::value::Value, mut entry: crate::value::Value, mut result: crate::value::Value) -> bool {
    
    
    
    if (((slot == entry) || (slot == result)) || (entry == result)) {
        return false;
    }
    let mut incoming: crate::value::Value = { let _a0 = job.heap.intrinsic_keys.key; crate::compiler_intrinsics::data_slot(job.heap, entry, _a0) };
    let mut stored: crate::value::Value = { let _a1 = job.heap.intrinsic_keys.key; crate::compiler_intrinsics::data_slot(job.heap, slot, _a1) };
    if ((crate::value::is_hole(stored) || crate::value::is_hole(incoming)) || !(crate::source_vm::equal(job.heap, incoming, stored))) {
        return false;
    }
    let mut hash: crate::value::Value = { let _a2 = job.heap.intrinsic_keys.vectors.hash; crate::compiler_intrinsics::data_slot(job.heap, slot, _a2) };
    if crate::value::is_hole(hash) {
        return false;
    }
    leaf.slot = slot;
    leaf.key = stored;
    leaf.hash = hash;
    leaf.old = { let _a3 = job.heap.intrinsic_keys.trie.old; trie_field(job, result, _a3) };
    leaf.result = { let _a4 = job.heap.intrinsic_keys.trie.entry; trie_field(job, result, _a4) };
    leaf.new_key = { let _a5 = job.heap.intrinsic_keys.key; trie_field(job, entry, _a5) };
    leaf.new_hash = { let _a6 = job.heap.intrinsic_keys.vectors.hash; trie_field(job, entry, _a6) };
    return ((((leaf.old >= 0i64) && (leaf.result >= 0i64)) && (leaf.new_key >= 0i64)) && (leaf.new_hash >= 0i64));
}

pub fn copied_level(h: &mut crate::source_vm::Heap, p: &TrieLevel, shape: u32, mut edit: crate::value::Value, mut item: crate::value::Value) -> crate::value::Value {
    let mut items: [crate::value::Value; 32] = [crate::value::js_hole(); 32i64 as usize];
    let mut n: i64 = (p.index).wrapping_add(1i64);
    if crate::value::is_object(p.slots) {
        let a: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(p.slots)) as i64); crate::source_vm::node(&*(h), _a0) });
        n = crate::gs_std_std::max__i64(n, ((a.length) as i64));
        let mut live: u32 = crate::gs_std_std::min__u32(a.length, a.count);
        for i in 0u32..(live) {
            { let _ix1 = (i) as usize; let _rhs2 = crate::source_vm::array_slot(&*(h), &a, ((i) as i64)); items[_ix1] = _rhs2; }
        }
    }
    { let _ix3 = (p.index) as usize; let _rhs4 = item; items[_ix3] = _rhs4; }
    let mut slots: crate::value::Value = crate::regexp_object::new_array(h, &(items)[(0i64) as usize..(n) as usize]);
    if (h.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    return { let _a5: [crate::value::Value; 5] = [p.kind, slots, edit, p.capacity, p.count]; let _a6 = crate::source_vm::NodeLink::Empty; let _a7 = crate::source_vm::NodeLink::Undefined; crate::source_vm::shaped_object(h, shape, &_a5[..], _a6, _a7) };
}

pub fn visit_trie(job: &mut crate::source_vm::Job<'_>, mut root: crate::value::Value, mut ordered: crate::value::Value) -> bool {
    
    
    if (((((job.heap.intrinsic_keys.routing_shape == 0u32) || !(crate::source_vm::dense_access(job, ordered))) || !({ let _a0 = ((crate::value::id(ordered)) as i64); crate::source_vm::writable(&*(job), _a0) })) || !(crate::compiler_dispatch::plain_spread(job.heap, true))) || !({ let _a1 = { let _a2 = job.heap.intrinsic_keys.descriptors.push; crate::compiler_intrinsics::data_slot(job.heap, ordered, _a2) }; let _a3 = crate::realm::Builtin::ArrayPrototypePush; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a1, _a3) })) {
        return false;
    }
    let mut n: i64 = (({ let _a4 = ((crate::value::id(ordered)) as i64); crate::source_vm::node(&*(job.heap), _a4) }.length) as i64);
    if (n > 1i64) {
        return false;
    }
    let mut walk: bbp_rt::InlineVec<TrieWalk, 7> = bbp_rt::InlineVec::new();
    let mut leaves: bbp_rt::InlineVec<crate::value::Value, 128> = bbp_rt::InlineVec::new();
    if !(descend(job.heap, &mut walk, root)) {
        return false;
    }
    let mut visited: i64 = 0i64;
    while (((walk).len() as i64) > 0i64) {
        let top_idx = ((walk).len() as i64).wrapping_sub(1i64) as usize;
        let top_val = walk[top_idx];
        if (top_val.at == top_val.length) {
            (walk).pop_nobc();
            continue;
        }
        visited = (visited).wrapping_add(1i64);
        if (visited > 2048i64) {
            return false;
        }
        let mut slot: crate::value::Value = { let _a5 = top_val.slots; let _a6 = top_val.at; crate::compiler_intrinsics::dense_slot(&*(job.heap), _a5, _a6) };
        walk[top_idx].at = (top_val.at).wrapping_add(1i64);
        if ((crate::value::is_hole(slot) || crate::value::is_undefined(slot)) || crate::value::is_null(slot)) {
            continue;
        }
        if !(crate::value::is_object(slot)) {
            return false;
        }
        let mut kind: crate::value::Value = { let _a7 = job.heap.intrinsic_keys.hashing.entry_kind; crate::compiler_intrinsics::data_slot(job.heap, slot, _a7) };
        if crate::value::is_undefined(kind) {
            if (((leaves).len() as i64) >= 128i64) {
                return false;
            }
            (leaves).push(slot);
        } else if (!(crate::value::is_string(kind)) || !(descend(job.heap, &mut walk, slot))) {
            return false;
        }
    }
    if ((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a8 = (n).wrapping_add(((leaves).len() as i64)); crate::source_vm::values_fit(&*(job.heap), _a8) })) {
        return false;
    }
    if (((leaves).len() as i64) == 0i64) {
        return true;
    }
    if !({ let _a9 = ((crate::value::id(ordered)) as i64); let _a10 = ((n).wrapping_add(((leaves).len() as i64))).wrapping_sub(1i64); crate::source_vm::element_room(job.heap, _a9, _a10) }) {
        return false;
    }
    for (_i11, &leaf) in (leaves)[..].iter().enumerate() {
        let i: i64 = _i11 as i64;
        { let _a12 = ((crate::value::id(ordered)) as i64); let _a13 = (n).wrapping_add(i); crate::source_vm::write_array_slot(job.heap, _a12, _a13, leaf) };
    }
    { let _a14 = ((crate::value::id(ordered)) as i64); crate::source_vm::node_mut(job.heap, _a14) }.length = (((n).wrapping_add(((leaves).len() as i64))) as u32);
    { let _a15 = ((crate::value::id(ordered)) as i64); crate::source_vm::note_proto_write(job.heap, _a15) };
    return true;
}

pub fn descend(h: &mut crate::source_vm::Heap, walk: &mut bbp_rt::InlineVec<TrieWalk, 7>, mut current: crate::value::Value) -> bool {
    
    if (!(crate::value::is_object(current)) || (((walk).len() as i64) >= 7i64)) {
        return false;
    }
    let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(current)) as i64); crate::source_vm::node(&*(h), _a0) });
    if (((n.kind != 0i8) || crate::source_vm::initialized(&n)) || (crate::source_vm::shape_id(&n) != h.intrinsic_keys.routing_shape)) {
        return false;
    }
    let mut kind: crate::value::Value = { let _a1 = ((crate::value::id(current)) as i64); crate::source_vm::slot_value(&*(h), _a1, 0i64) };
    let mut slots: crate::value::Value = { let _a2 = ((crate::value::id(current)) as i64); crate::source_vm::slot_value(&*(h), _a2, 1i64) };
    if ((!(crate::value::is_string(kind)) || !(({ let _a3 = h.intrinsic_keys.trie.bitmap; crate::source_vm::same_text(&*(h), kind, _a3) } || { let _a4 = h.intrinsic_keys.trie.array; crate::source_vm::same_text(&*(h), kind, _a4) }))) || !(crate::value::is_object(slots))) {
        return false;
    }
    let a: crate::source_vm::Node = *({ let _a5 = ((crate::value::id(slots)) as i64); crate::source_vm::node(&*(h), _a5) });
    if ((((((a.kind != 1i8) || crate::source_vm::initialized(&a)) || (a.length > 32u32)) || !(crate::source_vm::implicit_parent(&a))) || ((a.function & 2u32) != 0u32)) || { let _a6 = ((crate::value::id(slots)) as i64); let _a7 = crate::value::symbol_value(0i64); crate::source_vm::find_own(h, _a6, _a7) }.found) {
        return false;
    }
    { let _pv8 = TrieWalk { slots: slots, at: 0i64, length: ((a.length) as i64), }; (walk).push(_pv8) };
    return true;
}

pub fn build_trie(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value]) -> crate::value::Value {
    
    
    
    if (((((args).len() as i64) != 4i64) || (job.heap.intrinsic_keys.routing_shape == 0u32)) || !({ let _a0 = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize); crate::source_vm::dense_access(job, _a0) })) {
        return crate::value::js_hole();
    }
    let mut pairs: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize);
    let mut entries: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (1i64) as usize);
    let mut edit: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (2i64) as usize);
    let mut roots: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (3i64) as usize);
    let mut length: i64 = (({ let _a1 = ((crate::value::id(pairs)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.length) as i64);
    if (((((((((((((((((((((length < 2i64) || (length > 512i64)) || (bbp_rt::euclid_mod(length, 2i64) != 0i64)) || (length > (({ let _a2 = ((crate::value::id(pairs)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.count) as i64))) || !(crate::source_vm::dense_access(job, entries))) || !({ let _a3 = ((crate::value::id(entries)) as i64); crate::source_vm::writable(&*(job), _a3) })) || ({ let _a4 = ((crate::value::id(entries)) as i64); crate::source_vm::node(&*(job.heap), _a4) }.length != 0u32)) || !(crate::value::is_object(edit))) || ({ let _a5 = ((crate::value::id(edit)) as i64); crate::source_vm::node(&*(job.heap), _a5) }.kind != 0i8)) || !(crate::value::is_object(job.heap.intrinsic_keys.trie.writer))) || ({ let _a6 = job.heap.intrinsic_keys.atoms.hooks; let _a7 = job.heap.intrinsic_keys.trie.put; crate::compiler_intrinsics::data_slot(job.heap, _a6, _a7) } != job.heap.intrinsic_keys.trie.writer)) || !(crate::compiler_dispatch::plain_spread(job.heap, true))) || !({ let _a8 = { let _a9 = job.heap.intrinsic_keys.descriptors.push; crate::compiler_intrinsics::data_slot(job.heap, entries, _a9) }; let _a10 = crate::realm::Builtin::ArrayPrototypePush; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a8, _a10) })) || { let _a11 = job.heap.intrinsic_keys.registry.array; crate::source_vm::lexical_entry(job, _a11) }.found) || ({ let _a12 = job.heap.global; let _a13: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.global_array); crate::compiler_fields::field_value(job.heap, _a12, &_a13) } != crate::value::object(crate::realm::array_constructor_row()))) || !({ let _a14 = { let _a15 = crate::value::object(crate::realm::array_constructor_row()); let _a16: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.array_is_array); crate::compiler_fields::field_value(job.heap, _a15, &_a16) }; let _a17 = crate::realm::Builtin::ArrayIsArray; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a14, _a17) })) || !(crate::collections::is_collection(&*(job.heap), roots, 2i64))) || !({ let _a18 = ((crate::value::id(roots)) as i64); crate::source_vm::writable(&*(job), _a18) })) || !({ let _a19 = { let _a20 = job.heap.intrinsic_keys.has; crate::compiler_intrinsics::data_slot(job.heap, roots, _a20) }; let _a21 = crate::realm::Builtin::WeakMapPrototypeHas; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a19, _a21) })) || !({ let _a22 = { let _a23 = job.heap.intrinsic_keys.get; crate::compiler_intrinsics::data_slot(job.heap, roots, _a23) }; let _a24 = crate::realm::Builtin::WeakMapPrototypeGet; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a22, _a24) })) || !({ let _a25 = { let _a26 = job.heap.intrinsic_keys.imports.set_method; crate::compiler_intrinsics::data_slot(job.heap, roots, _a26) }; let _a27 = crate::realm::Builtin::WeakMapPrototypeSet; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a25, _a27) })) {
        return crate::value::js_hole();
    }
    for &key in ([job.heap.intrinsic_keys.trie.persistent, job.heap.intrinsic_keys.trie.dead, job.heap.intrinsic_keys.trie.old, job.heap.intrinsic_keys.hashing.entry_kind])[..].iter() {
        if !(crate::value::is_undefined(crate::compiler_intrinsics::data_slot(job.heap, edit, key))) {
            return crate::value::js_hole();
        }
    }
    let mut shape: u32 = leaf_layout(job.heap);
    if (shape == 0u32) {
        return crate::value::js_hole();
    }
    let mut hashes: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let mut stores: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let mut routes: bbp_rt::ArenaVec<Bitmap> = bbp_rt::ArenaVec::new();
    { let _pv28 = Bitmap { depth: 0i64, slots: [Branch::Empty; 32i64 as usize], count: 0i64, length: 0i64, value: crate::value::js_hole(), }; (routes).push(_pv28) };
    let mut items: i64 = (length / 2i64);
    for i in 0i64..(items) {
        let mut key: crate::value::Value = { let _a29 = (2i64).wrapping_mul(i); crate::compiler_intrinsics::dense_slot(&*(job.heap), pairs, _a29) };
        if (!(crate::value::is_object(key)) || crate::value::is_hole({ let _a30 = ((2i64).wrapping_mul(i)).wrapping_add(1i64); crate::compiler_intrinsics::dense_slot(&*(job.heap), pairs, _a30) })) {
            return crate::value::js_hole();
        }
        let mut kind: i64 = crate::compiler_intrinsics::class_index({ let _a31 = job.heap.intrinsic_keys.kind; crate::compiler_intrinsics::data_slot(job.heap, key, _a31) });
        if ((kind != 20i64) && (kind != 21i64)) {
            return crate::value::js_hole();
        }
        let mut store: i64 = -1i64;
        let mut hash: crate::value::Value = crate::compiler_vector::plan_hash(job, key, false, &mut store);
        (stores).push(store);
        if !(crate::value::is_number(hash)) {
            return crate::value::js_hole();
        }
        let mut word: i64 = crate::source_vm::to_uint32(crate::value::num(hash));
        (hashes).push(word);
        if !(insert_branch(job, pairs, &mut routes, &(hashes)[..], i)) {
            return crate::value::js_hole();
        }
    }
    if ((items > 16i64) && !(promote_routes(job.heap, &mut routes, &(hashes)[..]))) {
        return crate::value::js_hole();
    }
    let mut needed: i64 = items;
    for &route in (routes)[..].iter() {
        needed = (needed).wrapping_add(((5i64).wrapping_sub(crate::source_vm::inline_slots__i64(0i64))).wrapping_add(route.length));
    }
    if (((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a32 = (items).wrapping_add((((routes).len() as i64)).wrapping_mul(2i64)); crate::source_vm::nodes_fit(&*(job.heap), _a32) })) || !(crate::source_vm::values_fit(&*(job.heap), needed))) {
        return crate::value::js_hole();
    }
    let mut leaves: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    for i in 0i64..(items) {
        let mut hash: crate::value::Value = crate::value::number(((crate::source_vm::signed32(hashes[(i) as usize])) as f64));
        if (stores[(i) as usize] >= 0i64) {
            { let _a33 = ((crate::value::id({ let _a34 = (i).wrapping_mul(2i64); crate::compiler_intrinsics::dense_slot(&*(job.heap), pairs, _a34) })) as i64); let _a35 = bbp_rt::idx_nobc(&(stores)[..], (i) as usize); crate::source_vm::write_own(job.heap, _a33, _a35, hash) };
        }
        let mut key: crate::value::Value = { let _a36 = (i).wrapping_mul(2i64); crate::compiler_intrinsics::dense_slot(&*(job.heap), pairs, _a36) };
        let mut value: crate::value::Value = { let _a37 = ((i).wrapping_mul(2i64)).wrapping_add(1i64); crate::compiler_intrinsics::dense_slot(&*(job.heap), pairs, _a37) };
        { let _pv38 = { let _a39: [crate::value::Value; 3] = [key, value, hash]; let _a40 = crate::source_vm::NodeLink::Empty; let _a41 = crate::source_vm::NodeLink::Undefined; crate::source_vm::shaped_object(job.heap, shape, &_a39[..], _a40, _a41) }; (leaves).push(_pv38) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
    }
    for j in 0i64..(((routes).len() as i64)) {
        let row_idx = ((((routes).len() as i64)).wrapping_sub(1i64)).wrapping_sub(j) as usize;
        let row: Bitmap = routes[row_idx];
        let mut fields: [crate::value::Value; 32] = [crate::value::js_hole(); 32i64 as usize];
        for i in 0i64..(row.length) {
            { let _ix42 = (i) as usize; let _rhs43 = match bbp_rt::idx_nobc(&(row.slots)[..], (i) as usize) {
                Branch::Empty => crate::value::js_hole(),
                Branch::Leaf { item: l__item, } => {
                    struct _Payload { item: u8, }
                    let l = _Payload { item: l__item, };
                    leaves[(l.item) as usize]
                },
                Branch::Child { row: c__row, } => {
                    struct _Payload { row: u16, }
                    let c = _Payload { row: c__row, };
                    routes[(c.row) as usize].value
                },
            }; fields[_ix42] = _rhs43; }
        }
        let mut slots: crate::value::Value = crate::regexp_object::new_array(job.heap, &(fields)[..(row.length) as usize]);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        let mut capacity: i64 = if (row.count > 16i64) {
            0i64
        } else { (((row.count).wrapping_add(3i64) / 4i64)).wrapping_mul(4i64) };
        routes[row_idx].value = { let _a44 = job.heap.intrinsic_keys.routing_shape; let _a45: [crate::value::Value; 5] = [if (row.count > 16i64) {
            job.heap.intrinsic_keys.trie.array
        } else { job.heap.intrinsic_keys.trie.bitmap }, slots, edit, crate::value::number(((capacity) as f64)), crate::value::number(((row.count) as f64))]; let _a46 = crate::source_vm::NodeLink::Empty; let _a47 = crate::source_vm::NodeLink::Undefined; crate::source_vm::shaped_object(job.heap, _a44, &_a45[..], _a46, _a47) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
    }
    let mut start: i64 = { let _a48 = crate::value::js_undefined(); crate::source_vm::add_values(job.heap, &(leaves)[..], 0i64, _a48) };
    if (start < 0i64) {
        return crate::value::js_undefined();
    }
    let out_id = (crate::value::id(entries)) as i64;
    if crate::source_vm::bitmap_array(crate::source_vm::node(&*(job.heap), out_id)) {
        crate::source_vm::drop_elements(job.heap, out_id);
    }
    let output: &mut crate::source_vm::Node = crate::source_vm::node_mut(job.heap, out_id);
    output.start = ((start) as u32);
    output.count = ((items) as u32);
    output.length = ((items) as u32);
    return routes[(0i64) as usize].value;
}

pub fn insert_branch(job: &mut crate::source_vm::Job<'_>, mut pairs: crate::value::Value, routes: &mut bbp_rt::ArenaVec<Bitmap>, hashes: &[i64], item: i64) -> bool {
    let mut row: i64 = 0i64;
    for depth in 0i64..(7i64) {
        let mut i: i64 = ((hashes[(item) as usize]).wrapping_shr(((depth).wrapping_mul(5i64)) as u32) & 31i64);
        match bbp_rt::idx_nobc(&(routes[(row) as usize].slots)[..], (i) as usize) {
            Branch::Empty => {
                { let _ix0 = (i) as usize; let _rhs1 = Branch::Leaf { item: ((item) as u8), }; routes[(row) as usize].slots[_ix0] = _rhs1; }
                { let _ix2 = (row) as usize; let _rhs3 = crate::gs_std_std::max__i64(routes[(row) as usize].length, (i).wrapping_add(1i64)); routes[_ix2].length = _rhs3; }
                routes[(row) as usize].count = (routes[(row) as usize].count).wrapping_add(1i64);
                return true;
            },
            Branch::Child { row: c__row, } => {
                struct _Payload { row: u16, }
                let c = _Payload { row: c__row, };
                {
                    row = ((c.row) as i64);
                }
            },
            Branch::Leaf { item: l__item, } => {
                struct _Payload { item: u8, }
                let l = _Payload { item: l__item, };
                {
                    if ((depth == 6i64) || (hashes[(l.item) as usize] == bbp_rt::idx_nobc(&(hashes)[..], (item) as usize))) {
                        return false;
                    }
                    let mut earlier: crate::value::Value = { let _a4 = (((2u8).wrapping_mul(l.item)) as i64); crate::compiler_intrinsics::dense_slot(&*(job.heap), pairs, _a4) };
                    let mut incoming: crate::value::Value = { let _a5 = (2i64).wrapping_mul(item); crate::compiler_intrinsics::dense_slot(&*(job.heap), pairs, _a5) };
                    if ({ let _a6: [crate::value::Value; 2] = [earlier, crate::value::js_undefined()]; crate::compiler_intrinsics::named_position(job, &_a6[..], incoming, 0i64) } != crate::value::number(-1.0f64)) {
                        return false;
                    }
                    let mut child: i64 = ((routes).len() as i64);
                    { let _ix7 = (i) as usize; let _rhs8 = Branch::Child { row: ((child) as u16), }; routes[(row) as usize].slots[_ix7] = _rhs8; }
                    row = child;
                    let mut old: i64 = ((hashes[(l.item) as usize]).wrapping_shr((((depth).wrapping_add(1i64)).wrapping_mul(5i64)) as u32) & 31i64);
                    { let _pv9 = Bitmap { depth: (depth).wrapping_add(1i64), slots: [Branch::Empty; 32i64 as usize], count: 1i64, length: (old).wrapping_add(1i64), value: crate::value::js_hole(), }; (routes).push(_pv9) };
                    { let _ix10 = (old) as usize; let _rhs11 = Branch::Leaf { item: l.item, }; routes[(row) as usize].slots[_ix10] = _rhs11; }
                }
            },
        }
    }
    return false;
}

pub fn promote_routes(h: &mut crate::source_vm::Heap, routes: &mut bbp_rt::ArenaVec<Bitmap>, hashes: &[i64]) -> bool {
    
    for row in 0i64..(((routes).len() as i64)) {
        if (routes[(row) as usize].count <= 16i64) {
            continue;
        }
        let mut proto: crate::value::Value = crate::value::object(crate::realm::array_prototype_row());
        if ((({ let _a0 = h.intrinsic_keys.registry.ctor; crate::compiler_intrinsics::data_slot(h, proto, _a0) } != crate::value::object(crate::realm::array_constructor_row())) || !({ let _a1 = { let _a2 = h.intrinsic_keys.imports.slice; crate::compiler_intrinsics::data_slot(h, proto, _a2) }; let _a3 = crate::realm::Builtin::ArrayPrototypeSlice; crate::compiler_intrinsics::builtin_slot(&*(h), _a1, _a3) })) || !(crate::array_callbacks::intrinsic_species(h))) {
            return false;
        }
        let mut depth: i64 = (routes[(row) as usize].depth).wrapping_add(1i64);
        for j in 0i64..(routes[(row) as usize].length) {
            match routes[(row) as usize].slots[(j) as usize] {
                Branch::Leaf { item: l__item, } => {
                    struct _Payload { item: u8, }
                    let l = _Payload { item: l__item, };
                    {
                        let mut child: i64 = ((routes).len() as i64);
                        let mut index: i64 = ((hashes[(l.item) as usize]).wrapping_shr(((depth).wrapping_mul(5i64)) as u32) & 31i64);
                        { let _ix4 = (j) as usize; let _rhs5 = Branch::Child { row: ((child) as u16), }; routes[(row) as usize].slots[_ix4] = _rhs5; }
                        { let _pv6 = Bitmap { depth: depth, slots: [Branch::Empty; 32i64 as usize], count: 1i64, length: (index).wrapping_add(1i64), value: crate::value::js_hole(), }; (routes).push(_pv6) };
                        { let _ix7 = (index) as usize; let _rhs8 = Branch::Leaf { item: l.item, }; routes[(child) as usize].slots[_ix7] = _rhs8; }
                    }
                },
                _ => {
                },
            }
        }
    }
    return true;
}



pub fn map_cell_keys(h: &mut crate::source_vm::Heap, mut t: crate::value::Value) -> MapCellKeys {
    
    let mut witness: crate::value::Value = crate::compiler_intrinsics::binding(h, t, b"hashBrandExample" as &[u8]);
    let mut example: crate::value::Value = crate::compiler_intrinsics::binding(h, t, b"hashMapExample" as &[u8]);
    if (!(crate::value::is_object(witness)) || !(crate::value::is_object(example))) {
        return MapCellKeys { ctor: crate::value::js_hole(), proto: crate::value::js_hole(), brand: crate::value::js_hole(), parent: crate::value::js_hole(), instance: crate::value::js_hole(), identity: crate::value::js_hole(), shape: 0u32, nil_key: crate::value::js_hole(), };
    }
    let row: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(example)) as i64); crate::source_vm::node(&*(h), _a0) });
    if ((((row.kind != 0i8) || (crate::source_vm::key_count(&row) != 4u32)) || crate::source_vm::initialized(&row)) || (crate::source_vm::shape_id(&row) == 0u32)) {
        return MapCellKeys { ctor: crate::value::js_hole(), proto: crate::value::js_hole(), brand: crate::value::js_hole(), parent: crate::value::js_hole(), instance: crate::value::js_hole(), identity: crate::value::js_hole(), shape: 0u32, nil_key: crate::value::js_hole(), };
    }
    let mut shape: u32 = crate::source_vm::shape_id(&row);
    let mut nil_key: crate::value::Value = crate::source_vm::key_named(h, b"nil$LKEY" as &[u8]);
    for (_i1, &key) in ([h.intrinsic_keys.count, h.intrinsic_keys.vectors.root, nil_key, h.intrinsic_keys.trie.literal])[..].iter().enumerate() {
        let i: i64 = _i1 as i64;
        let mut p: crate::source_vm::Own = { let _a2 = ((crate::value::id(example)) as i64); crate::source_vm::find_own(h, _a2, key) };
        if (((!(p.found) || (p.index != i)) || (p.attrs != crate::source_vm::attrs_data())) || crate::value::is_accessor(p.value)) {
            return MapCellKeys { ctor: crate::value::js_hole(), proto: crate::value::js_hole(), brand: crate::value::js_hole(), parent: crate::value::js_hole(), instance: crate::value::js_hole(), identity: crate::value::js_hole(), shape: 0u32, nil_key: crate::value::js_hole(), };
        }
    }
    let mut storage: i64 = crate::private::private_row(&*(h), witness);
    let mut identity: crate::value::Value = if ((storage >= 0i64) && (crate::source_vm::key_count(crate::source_vm::node(&*(h), storage)) == 1u32)) {
        crate::source_vm::dict_at(&*(h), storage, 0i64).key
    } else { { let _a3: crate::source_vm::Node = *({ let _a4 = ((crate::value::id(witness)) as i64); crate::source_vm::node(&*(h), _a4) }); crate::source_vm::metadata(&_a3, &(h.extras)[..]) } };
    return MapCellKeys { ctor: crate::compiler_intrinsics::binding(h, t, b"HashMapCell" as &[u8]), proto: { let _a5 = ((crate::value::id(example)) as i64); crate::realm::prototype(&*(h), _a5) }, brand: crate::compiler_intrinsics::binding(h, t, b"hashMapBrand" as &[u8]), parent: crate::compiler_intrinsics::binding(h, t, b"hashBrandParent" as &[u8]), instance: crate::compiler_intrinsics::binding(h, t, b"hashBrandProto" as &[u8]), identity: identity, shape: shape, nil_key: nil_key, };
}

pub fn trie_keys(h: &mut crate::source_vm::Heap, mut t: crate::value::Value) -> TrieKeys {
    return TrieKeys { put: crate::source_vm::key_named(h, b"putHashEntry" as &[u8]), writer: crate::compiler_intrinsics::binding(h, t, b"putHashEntry" as &[u8]), example: crate::compiler_intrinsics::binding(h, t, b"bitmapExample" as &[u8]), capacity: crate::source_vm::key_named(h, b"capacity" as &[u8]), count: crate::source_vm::key_named(h, b"count" as &[u8]), bitmap: crate::source_vm::key_named(h, b"bitmap" as &[u8]), array: crate::source_vm::key_named(h, b"array" as &[u8]), edit: crate::source_vm::key_named(h, b"edit" as &[u8]), dead: crate::source_vm::key_named(h, b"dead" as &[u8]), persistent: crate::source_vm::key_named(h, b"persistent" as &[u8]), old: crate::source_vm::key_named(h, b"old" as &[u8]), entry: crate::source_vm::key_named(h, b"entry" as &[u8]), literal: crate::source_vm::key_named(h, b"lit$LKEY" as &[u8]), example_entry: crate::compiler_intrinsics::binding(h, t, b"trieEntry" as &[u8]), value: crate::source_vm::key_named(h, b"value" as &[u8]), };
}

pub fn trie_layout(h: &mut crate::source_vm::Heap) -> u32 {
    
    
    if !(crate::value::is_object(h.intrinsic_keys.trie.example)) {
        return 0u32;
    }
    let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(h.intrinsic_keys.trie.example)) as i64); crate::source_vm::node(&*(h), _a0) });
    if ((((n.kind != 0i8) || (crate::source_vm::key_count(&n) != 5u32)) || crate::source_vm::initialized(&n)) || (crate::source_vm::shape_id(&n) == 0u32)) {
        return 0u32;
    }
    for (_i1, &key) in ([h.intrinsic_keys.hashing.entry_kind, h.intrinsic_keys.slots, h.intrinsic_keys.trie.edit, h.intrinsic_keys.trie.capacity, h.intrinsic_keys.trie.count])[..].iter().enumerate() {
        let i: i64 = _i1 as i64;
        let mut p: crate::source_vm::Own = { let _a2 = ((crate::value::id(h.intrinsic_keys.trie.example)) as i64); crate::source_vm::find_own(h, _a2, key) };
        if (((!(p.found) || (p.index != i)) || (p.attrs != crate::source_vm::attrs_data())) || crate::value::is_accessor(p.value)) {
            return 0u32;
        }
    }
    return crate::source_vm::shape_id(&n);
}
