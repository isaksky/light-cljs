// Emitted from crates/big-boy-pants-js/src/construct_cache.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum FieldInput {
    Argument {
        i: u32,
    },
    Constant {
        i: u32,
    },
}
unsafe impl bbp_rt::Pod for FieldInput {}
impl bbp_rt::GooseDisplay for FieldInput {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            FieldInput::Argument { .. } => b"FieldInput.Argument",
            FieldInput::Constant { .. } => b"FieldInput.Constant",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct ParentLayout {
    pub row: u32,
    pub shape: u32,
    pub dictionary: bool,
    pub count: u32,
}
unsafe impl bbp_rt::Pod for ParentLayout {}
impl Default for ParentLayout {
    fn default() -> Self {
        Self {
            row: 0u32,
            shape: 0u32,
            dictionary: false,
            count: 0u32,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Initializer {
    pub initializer: i64,
    pub function: i64,
    pub shape: u32,
    pub stamp: i64,
    pub revision: i64,
    pub ancestors: bbp_rt::InlineVec<ParentLayout, 4>,
    pub fields: bbp_rt::InlineVec<FieldInput, 8>,
}
impl Default for Initializer {
    fn default() -> Self {
        Self {
            initializer: (((-(1i64))) as i64),
            function: (((-(1i64))) as i64),
            shape: 0u32,
            stamp: (((-(1i64))) as i64),
            revision: 0i64,
            ancestors: bbp_rt::InlineVec::new(),
            fields: bbp_rt::InlineVec::new(),
        }
    }
}

pub const initializer_sites: i64 = 64i64;

pub fn initialize_fields(owner: &mut crate::source_vm::Job<'_>, mut callee: crate::value::Value, mut proto: crate::value::Value, base: i64, id: i64) -> bool {
    
    
    if (((owner.heap.initializers).len() as i64) == 0i64) {
        return false;
    }
    if ((callee == owner.heap.intrinsic_keys.map_cell.ctor) && crate::compiler_trie::can_make_hash_cell(owner, proto)) {
        let mut result: crate::value::Value = crate::compiler_trie::new_hash_cell(owner.heap, &(owner.operands)[((base).wrapping_add(1i64)) as usize..]);
        { let _rn0 = ((base).wrapping_add(1i64)) as usize; (owner.operands).truncate_checked(_rn0) };
        owner.operands[(base) as usize] = result;
        return true;
    }
    let site_idx = ((id & 63i64)) as usize;
    let mut site: Initializer = owner.heap.initializers[site_idx];
    let ready = ready_initializer(owner.heap, &mut site, id, proto);
    owner.heap.initializers[site_idx] = site;
    if !(ready) {
        return false;
    }
    let _cargs = bbp_rt::SmallSlice::<_, 8>::from_slice(&(owner.operands)[((base).wrapping_add(1i64)) as usize..]);
    let mut result: crate::value::Value = construct_fields(owner, &site, callee, proto, &_cargs[..]);
    if (crate::value::is_hole(result) || (owner.heap.fault != crate::source_vm::Fault::None)) {
        return false;
    }
    { let _rn1 = ((base).wrapping_add(1i64)) as usize; (owner.operands).truncate_checked(_rn1) };
    owner.operands[(base) as usize] = result;
    return true;
}

pub fn ready_initializer(h: &mut crate::source_vm::Heap, site: &mut Initializer, id: i64, mut proto: crate::value::Value) -> bool {
    if ((site.function != id) || ((site.shape != 0u32) && !(same_layout(&*(h), &*(site), proto)))) {
        if !(plan_initializer(h, site, id, proto)) {
            return false;
        }
    } else if (site.shape == 0u32) {
        return false;
    }
    return true;
}

pub fn same_layout(h: &crate::source_vm::Heap, site: &Initializer, mut proto: crate::value::Value) -> bool {
    if (site.revision != h.dictionary_revision) {
        return false;
    }
    let mut current: crate::value::Value = proto;
    for &parent in (site.ancestors)[..].iter() {
        if (!(crate::value::is_object(current)) || (crate::value::id(current) != parent.row)) {
            return false;
        }
        let n: crate::source_vm::Node = *({ let _a0 = ((parent.row) as i64); crate::source_vm::node(h, _a0) });
        if ((((n.kind != 0i8) || (crate::source_vm::shape_id(&n) != parent.shape)) || (crate::source_vm::key_count(&n) != parent.count)) || (crate::source_vm::initialized(&n) != parent.dictionary)) {
            return false;
        }
        current = { let _a1 = ((parent.row) as i64); crate::realm::prototype(h, _a1) };
    }
    return crate::value::is_null(current);
}

pub fn plan_initializer(h: &mut crate::source_vm::Heap, site: &mut Initializer, id: i64, mut proto: crate::value::Value) -> bool {
    
    let f: crate::source_vm::Function = *(&h.code.functions[(id) as usize]);
    *site = Initializer { initializer: -1i64, function: id, shape: 0u32, stamp: -1i64, revision: h.dictionary_revision, ancestors: bbp_rt::InlineVec::new(), fields: bbp_rt::InlineVec::new(), };
    let mut current: crate::value::Value = proto;
    while crate::value::is_object(current) {
        if (((site.ancestors).len() as i64) >= 4i64) {
            return false;
        }
        let mut row: u32 = crate::value::id(current);
        let n: crate::source_vm::Node = *(crate::source_vm::node(&*(h), ((row) as i64)));
        if (n.kind != 0i8) {
            return false;
        }
        { let _pv0 = ParentLayout { row: row, shape: crate::source_vm::shape_id(&n), dictionary: crate::source_vm::initialized(&n), count: crate::source_vm::key_count(&n), }; (site.ancestors).push(_pv0) };
        current = crate::realm::prototype(&*(h), ((row) as i64));
    }
    if !(crate::value::is_null(current)) {
        return false;
    }
    let mut end: u32 = (f.start).wrapping_add(f.count);
    let mut pc: i64 = ((f.start) as i64);
    let mut shape: i64 = 0i64;
    if ((((((f.kind == 2i64) && ((pc).wrapping_add(5i64) <= ((end) as i64))) && match h.code.ins[(pc) as usize] {
        crate::source_vm::Ins::This { sloppy: t__sloppy, } => {
            struct _Payload { sloppy: bool, }
            let t = _Payload { sloppy: t__sloppy, };
            !(t.sloppy)
        },
        _ => false,
    }) && match h.code.ins[((pc).wrapping_add(2i64)) as usize] {
        crate::source_vm::Ins::ReadCell => true,
        _ => false,
    }) && match h.code.ins[((pc).wrapping_add(3i64)) as usize] {
        crate::source_vm::Ins::CallMethod { argc: m__argc, } => {
            struct _Payload { argc: u16, }
            let m = _Payload { argc: m__argc, };
            (m.argc == 0u16)
        },
        crate::source_vm::Ins::CallIterNext { .. } => true,
        _ => false,
    }) && match h.code.ins[((pc).wrapping_add(4i64)) as usize] {
        crate::source_vm::Ins::Pop => true,
        _ => false,
    }) {
        let (mut oc, _, mut cap_slot) = crate::source_vm::op_parts(h.code.ins[((pc).wrapping_add(1i64)) as usize]);
        if (oc == 46u8) {
            site.initializer = ((cap_slot) as i64);
            pc = (pc).wrapping_add(5i64);
        }
    }
    while (((pc).wrapping_add(4i64) <= ((end) as i64)) && match h.code.ins[(pc) as usize] {
        crate::source_vm::Ins::This { sloppy: t__sloppy, } => {
            struct _Payload { sloppy: bool, }
            let t = _Payload { sloppy: t__sloppy, };
            !(t.sloppy)
        },
        _ => false,
    }) {
        if ((((site.fields).len() as i64) >= 8i64) || !(match h.code.ins[((pc).wrapping_add(3i64)) as usize] {
            crate::source_vm::Ins::Pop => true,
            _ => false,
        })) {
            return false;
        }
        let mut put_k: i64 = match h.code.ins[((pc).wrapping_add(2i64)) as usize] {
            crate::source_vm::Ins::SetNamed { k: s__k, strict: s__strict, } => {
                struct _Payload { k: u16, strict: bool, }
                let s = _Payload { k: s__k, strict: s__strict, };
                if s.strict {
                    ((s.k) as i64)
                } else { -1i64 }
            },
            _ => -1i64,
        };
        if (put_k < 0i64) {
            return false;
        }
        let (mut src_oc, _, mut src_arg) = crate::source_vm::op_parts(h.code.ins[((pc).wrapping_add(1i64)) as usize]);
        let mut ok_src: bool = if (src_oc == 3u8) {
            if (src_arg < f.params) {
                { let _pv1 = FieldInput::Argument { i: ((((src_arg) as u16)) as u32), }; (site.fields).push(_pv1) };
                true
            } else { false }
        } else if (src_oc == 1u8) {
            { let _pv2 = FieldInput::Constant { i: ((((src_arg) as u16)) as u32), }; (site.fields).push(_pv2) };
            true
        } else { false };
        if !(ok_src) {
            return false;
        }
        let mut name: crate::value::Value = h.constants[((((f.constants) as i64)).wrapping_add(put_k)) as usize];
        if (!(crate::value::is_string(name)) || (crate::source_vm::index(h, name) >= 0i64)) {
            return false;
        }
        let mut key: crate::value::Value = crate::numeric_calls::trace_key(&*(h), name);
        if (!(crate::value::is_string(key)) || (h.fault != crate::source_vm::Fault::None)) {
            return false;
        }
        let (mut previous, _) = crate::source_vm::shape_find(h, shape, key);
        if (previous >= 0i64) {
            return false;
        }
        {
            let mut _fi3: usize = 0;
            while _fi3 < (site.ancestors).len() {
                let _cur4 = _fi3; _fi3 += 1;
                let parent: ParentLayout = (site.ancestors)[_cur4];
                if { let _a5 = ((parent.row) as i64); crate::source_vm::find_own(h, _a5, key) }.found {
                    return false;
                }
            }
        }
        let mut child: i64 = if (shape < ((h.shapes).len() as i64)) {
            ((crate::source_vm::shape_row(&*(h), shape).child) as i64)
        } else { ((crate::value::no_row()) as i64) };
        while (child != ((crate::value::no_row()) as i64)) {
            let row: crate::source_vm::Shape = *(crate::source_vm::shape_row(&*(h), child));
            if ((row.key == key) && (row.attrs == crate::source_vm::attrs_data())) {
                break;
            }
            child = ((row.sibling) as i64);
        }
        if (child == ((crate::value::no_row()) as i64)) {
            site.function = -1i64;
            return false;
        }
        shape = child;
        pc = (pc).wrapping_add(4i64);
    }
    if ((((((pc).wrapping_add(7i64) == ((end) as i64)) && match h.code.ins[((pc).wrapping_add(1i64)) as usize] {
        crate::source_vm::Ins::ReadCell => true,
        _ => false,
    }) && match h.code.ins[((pc).wrapping_add(2i64)) as usize] {
        crate::source_vm::Ins::This { sloppy: t__sloppy, } => {
            struct _Payload { sloppy: bool, }
            let t = _Payload { sloppy: t__sloppy, };
            !(t.sloppy)
        },
        _ => false,
    }) && match h.code.ins[((pc).wrapping_add(3i64)) as usize] {
        crate::source_vm::Ins::Call { argc: call__argc, } => {
            struct _Payload { argc: u16, }
            let call = _Payload { argc: call__argc, };
            (call.argc == 1u16)
        },
        _ => false,
    }) && match h.code.ins[((pc).wrapping_add(4i64)) as usize] {
        crate::source_vm::Ins::Pop => true,
        _ => false,
    }) {
        let (mut oc, _, mut cap_slot) = crate::source_vm::op_parts(h.code.ins[(pc) as usize]);
        if (oc == 46u8) {
            site.stamp = ((cap_slot) as i64);
            pc = (pc).wrapping_add(5i64);
        }
    }
    if ((((shape == 0i64) || ((pc).wrapping_add(2i64) != ((end) as i64))) || !(match h.code.ins[(pc) as usize] {
        crate::source_vm::Ins::Undefined => true,
        _ => false,
    })) || !(match h.code.ins[((pc).wrapping_add(1i64)) as usize] {
        crate::source_vm::Ins::Return => true,
        _ => false,
    })) {
        return false;
    }
    site.shape = ((shape) as u32);
    return true;
}

pub fn construct_fields(job: &mut crate::source_vm::Job<'_>, site: &Initializer, mut callee: crate::value::Value, mut proto: crate::value::Value, args: &[crate::value::Value]) -> crate::value::Value {
    
    if (site.initializer >= 0i64) {
        let mut fn_value: crate::value::Value = { let _a0 = { let _a1 = ((({ let _a2 = ((crate::value::id(callee)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.start) as i64)).wrapping_add(site.initializer); crate::source_vm::slot(&*(job.heap), _a1) }; crate::numeric_calls::trace_cell(&*(job.heap), _a0) };
        if (!(crate::value::is_object(fn_value)) || ({ let _a3 = ((crate::value::id(fn_value)) as i64); crate::source_vm::node(&*(job.heap), _a3) }.kind != 2i8)) {
            return crate::value::js_hole();
        }
        let mut id: u32 = { let _a4 = ((crate::value::id(fn_value)) as i64); crate::source_vm::node(&*(job.heap), _a4) }.function;
        
        let f: crate::source_vm::Function = *(&job.heap.code.functions[(id) as usize]);
        if ((((((((((((id) as i64) < ((job.heap.code.cold).len() as i64)) && (bbp_rt::idx_nobc(&(job.heap.code.cold)[..], (id) as usize) != 0u32)) || f.generator) || f.asynchronous) || (f.kind >= 2i64)) || (f.count != 2u32)) || !(match job.heap.code.ins[(f.start) as usize] {
            crate::source_vm::Ins::Undefined => true,
            _ => false,
        })) || !(match job.heap.code.ins[((f.start).wrapping_add(1u32)) as usize] {
            crate::source_vm::Ins::Return => true,
            _ => false,
        })) || ((((job.frames).len() as i64)).wrapping_add(2i64) >= job.heap.limits.frames)) || (((((((job.locals).len() as i64)).wrapping_add(((job.operands).len() as i64))).wrapping_add(((f.locals) as i64))).wrapping_add(((job.heap.code.functions[(site.function) as usize].locals) as i64))).wrapping_add(8i64) >= job.heap.limits.stack)) {
            return crate::value::js_hole();
        }
    }
    let mut brand: crate::value::Value = crate::value::js_undefined();
    if (site.stamp >= 0i64) {
        let mut fn_value: crate::value::Value = { let _a5 = { let _a6 = ((({ let _a7 = ((crate::value::id(callee)) as i64); crate::source_vm::node(&*(job.heap), _a7) }.start) as i64)).wrapping_add(site.stamp); crate::source_vm::slot(&*(job.heap), _a6) }; crate::numeric_calls::trace_cell(&*(job.heap), _a5) };
        if (((((!(crate::value::is_object(fn_value)) || (((crate::value::id(fn_value)) as i64) >= ((job.heap.intrinsics).len() as i64))) || (job.heap.intrinsics[(crate::value::id(fn_value)) as usize] != crate::compiler_intrinsics::Intrinsic::Stamp)) || !(crate::compiler_intrinsics::can_stamp(job.heap))) || ((((job.frames).len() as i64)).wrapping_add(8i64) >= job.heap.limits.frames)) || (((((job.locals).len() as i64)).wrapping_add(((job.operands).len() as i64))).wrapping_add(256i64) >= job.heap.limits.stack)) {
            return crate::value::js_hole();
        }
        brand = job.heap.intrinsic_keys.brand_id;
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_hole();
    }
    return initialized_object(job.heap, site, proto, args, brand);
}

pub fn initialized_object(h: &mut crate::source_vm::Heap, site: &Initializer, mut proto: crate::value::Value, args: &[crate::value::Value], mut brand: crate::value::Value) -> crate::value::Value {
    let mut id: i64 = site.function;
    let mut count: i64 = ((site.fields).len() as i64);
    let mut items: [crate::value::Value; 8] = [crate::value::js_undefined(); 8i64 as usize];
    for (_i0, &input) in (site.fields)[..].iter().enumerate() {
        let i: i64 = _i0 as i64;
        { let _ix1 = (i) as usize; let _rhs2 = match input {
            FieldInput::Argument { i: a__i, } => {
                struct _Payload { i: u32, }
                let a = _Payload { i: a__i, };
                { let _a3 = ((a.i) as i64); crate::realm::arg(args, _a3) }
            },
            FieldInput::Constant { i: k__i, } => {
                struct _Payload { i: u32, }
                let k = _Payload { i: k__i, };
                h.constants[((h.code.functions[(id) as usize].constants).wrapping_add(k.i)) as usize]
            },
        }; items[_ix1] = _rhs2; }
    }
    let mut tail: i64 = crate::gs_std_std::max__i64(0i64, (count).wrapping_sub(crate::source_vm::inline_slots__i64(0i64)));
    if (!(crate::source_vm::nodes_fit(&*(h), 1i64)) || !(crate::source_vm::values_fit(&*(h), tail))) {
        return crate::value::js_hole();
    }
    return { let _a4 = site.shape; let _a5 = crate::source_vm::compact_link(proto); let _a6 = crate::source_vm::compact_link(brand); crate::source_vm::shaped_object(h, _a4, &(items)[..(count) as usize], _a5, _a6) };
}

pub fn stamped_cell(h: &mut crate::source_vm::Heap, mut callee: crate::value::Value, args: &[crate::value::Value]) -> crate::value::Value {
    if (((((h.initializers).len() as i64) == 0i64) || !(crate::value::is_object(callee))) || ({ let _a0 = ((crate::value::id(callee)) as i64); crate::source_vm::node(&*(h), _a0) }.kind != 2i8)) {
        return crate::value::js_hole();
    }
    let mut id: u32 = { let _a1 = ((crate::value::id(callee)) as i64); crate::source_vm::node(&*(h), _a1) }.function;
    
    let f: crate::source_vm::Function = *(&h.code.functions[(id) as usize]);
    if ((((((!(f.strict) || (f.kind != 1i64)) || f.generator) || f.asynchronous) || (f.count < 6u32)) || (f.count > 44u32)) || ((((id) as i64) < ((h.code.cold).len() as i64)) && (bbp_rt::idx_nobc(&(h.code.cold)[..], (id) as usize) != 0u32))) {
        return crate::value::js_hole();
    }
    let mut p: crate::source_vm::Own = { let _a2 = ((crate::value::id(callee)) as i64); let _a3 = h.intrinsic_keys.prototype_name; crate::source_vm::find_own(h, _a2, _a3) };
    if (!(p.found) || !(crate::value::is_object(p.value))) {
        return crate::value::js_hole();
    }
    let site_idx = ((id & 63u32)) as usize;
    let mut site: Initializer = h.initializers[site_idx];
    let ready = { let _a4 = p.value; ready_initializer(h, &mut site, ((id) as i64), _a4) };
    h.initializers[site_idx] = site;
    if ((!(ready) || (site.stamp < 0i64)) || (site.initializer >= 0i64)) {
        return crate::value::js_hole();
    }
    let mut stamp: crate::value::Value = { let _a5 = { let _a6 = ((({ let _a7 = ((crate::value::id(callee)) as i64); crate::source_vm::node(&*(h), _a7) }.start) as i64)).wrapping_add(site.stamp); crate::source_vm::slot(&*(h), _a6) }; crate::numeric_calls::trace_cell(&*(h), _a5) };
    if ((((!(crate::value::is_object(stamp)) || (((crate::value::id(stamp)) as i64) >= ((h.intrinsics).len() as i64))) || (h.intrinsics[(crate::value::id(stamp)) as usize] != crate::compiler_intrinsics::Intrinsic::Stamp)) || !(crate::compiler_intrinsics::can_stamp(h))) || (h.fault != crate::source_vm::Fault::None)) {
        return crate::value::js_hole();
    }
    return { let _a8 = p.value; let _a9 = h.intrinsic_keys.brand_id; initialized_object(h, &site, _a8, args, _a9) };
}

