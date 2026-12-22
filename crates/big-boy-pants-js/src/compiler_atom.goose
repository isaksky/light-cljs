import std;
import .source_vm;
import .realm;
import .compiler_intrinsics;
import .compiler_chunks;
import .construct_cache;
import .export_schema;

namespace source;

struct AtomKeys {
    ctor:          Value    = Value.Empty,
    array_map:     Value    = Value.Empty, map_proto: Value = Value.Empty, empty_map: Value = Value.Empty,
    loadable:      Value    = Value.Empty, hooks: Value = Value.Empty, is_loadable: Value = Value.Empty,
    atom_proto:    Value    = Value.Empty, key: Value = Value.Empty, method: Value = Value.Empty,
    builtin_fn:    Value    = Value.Empty, meta: Value = Value.Empty, validator: Value = Value.Empty,
    instance_test: Value    = Value.Empty, builtin: Value = Value.Empty, slot: Value = Value.Empty,
    update:        Value[3] = [Value.Empty; 3],
}
fn atom_keys(h: Heap&, t: Value) -> AtomKeys {
    return AtomKeys { ctor: binding(h, t, "Atom"),
        array_map:     binding(h, t, "ArrayMapCell"), map_proto: binding(h, t, "arrayMapClass"),
        empty_map:     binding(h, t, "emptyArrayMap"), loadable: binding(h, t, "Loadable"),
        hooks:         binding(h, t, "kindHooks"), is_loadable: binding(h, t, "isLoadable"),
        atom_proto:    binding(h, t, "atomClass"), key: binding(h, t, "derefKey"),
        method:        binding(h, t, "atomDeref"), builtin_fn: binding(h, t, "builtin"),
        meta:          key_named(h, "meta"), validator: key_named(h, "validator"),
        instance_test: key_named(h, "isLoadable"), builtin: key_named(h, "builtin"),
        slot:          key_named(h, "cljs$core$IDeref$_deref$arity$1$LKEY"),
        update:        [binding(h, t, "swap0"), binding(h, t, "swap1"), binding(h, t, "swap2")],
    };
}

// With no options, seqToMap reads next and seq on the empty list, then
// creates an empty array map. Require both reads and both subsequent get
// calls to have no observable effects. The private empty map shares the
// constructor's live prototype, so extending ILookup invalidates this too.
fn default_atom(job: Job&) -> bool {
    let h .= job.heap; let k .= h.intrinsic_keys; let a .= k.atoms;
    if !can_stamp(h) || !chunk_prototype(h, a.array_map, a.map_proto, [k.count, k.array]) ||
       !a.empty_map.is_object() || prototype(h, a.empty_map.id()) != a.map_proto { return false; }
    let empty = k.sequences.empty;
    if !sequence_result(job, Intrinsic.Next, empty).is_null() || !sequence_result(job, Intrinsic.Seq, empty).is_null() { return false; }
    for name in [a.meta, a.validator] {
        let key = existing_keyword(h, Value.Null, name);
        if !key.is_object() || !direct_lookup(job, [a.empty_map, key]).is_null() { return false; }
    }
    return true;
}

fn new_atom(job: Job&, args: const Value[:]) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys; let callee = k.atoms.ctor;
    if args.len > 1 || h.initializers.len == 0 || !callee.is_object() || node(h, callee.id()).kind != node_kind::Closure { return Value.Empty; }
    let id = node(h, callee.id()).function;
    let code .= h.code; let f .= code.functions[id];
    if f.kind != constructor::BaseClass || !f.strict || f.count > 44 || (id < code.cold.len && code.cold[id] != 0) { return Value.Empty; }
    let p = find_own(h, callee.id(), k.prototype_name);
    if !p.found || p.value != k.atoms.atom_proto || !p.value.is_object() { return Value.Empty; }
    let site .= h.initializers[id & (initializer_sites - 1)];
    if !ready_initializer(h, site, id, p.value) || site.stamp < 0 || !default_atom(job) { return Value.Empty; }
    return construct_fields(job, site, callee, p.value, [arg(args, 0), Value.Null, Value.Null, Value.Null]);
}

// The first operation of derefProtocol is an instanceof test. It can run
// arbitrary code, including on an atom, if @@hasInstance has changed.
fn ordinary_atom(h: Heap&, value: Value) -> bool {
    let k .= h.intrinsic_keys; let a .= k.atoms;
    if !value.is_object() || node(h, value.id()).kind != node_kind::Object || prototype(h, value.id()) != a.atom_proto ||
        !a.atom_proto.is_object() || node(h, a.atom_proto.id()).kind != node_kind::Object ||
        prototype(h, a.atom_proto.id()) != object(object_prototype_row()) || !prototype(h, object_prototype_row()).is_null() ||
        !a.loadable.is_object() || prototype(h, a.loadable.id()) != object(function_prototype_row()) ||
        !a.is_loadable.is_object() || data_slot(h, a.hooks, a.instance_test) != a.is_loadable { return false; }
    let key = Value.Symbol { s: well_known::HasInstance };
    let method = find_own(h, function_prototype_row(), key);
    let proto = data_slot(h, a.loadable, k.prototype_name);
    return !find_own(h, a.loadable.id(), key).found && method.found && builtin_slot(h, method.value, Builtin.FunctionPrototypeHasInstance) &&
        proto.is_object() && proto != a.atom_proto && proto != object(object_prototype_row());
}
fn deref_atom(job: Job&, v: Value) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys; let a .= k.atoms;
    if !ordinary_atom(h, v) || !a.method.is_object() || data_slot(h, k.sequences.hooks, a.builtin) != a.builtin_fn ||
        known_method(job, Intrinsic.Builtin, [v, a.key, number(1)]) != a.method ||
        !builtin_slot(h, data_slot(h, a.method, k.call_key), Builtin.FunctionPrototypeCall) ||
        lexical_entry(job, k.descriptors.object_ctor).found ||
        !builtin_slot(h, data_slot(h, h.global, k.descriptors.object_ctor), Builtin.Object) ||
        !data_slot(h, object(object_prototype_row()), a.slot).is_undefined() { return Value.Empty; }
    let state = find_own(h, v.id(), k.cells.atom_state);
    return if state.found && !state.value.is_accessor() { state.value } else { Value.Empty };
}

// The fixed arities of swap allocate a rest array just to spread it.
// Keep a real JS continuation so effects, throws, recursion, suspension,
// and validation after the callback all follow the ordinary VM path.
fn forward_swap(job: Job&, first: i64, base: i64) -> bool {
    let argc = job.operands.len - first;
    if argc < 2 || argc > 4 { return false; }
    let h .= job.heap;
    let target = h.intrinsic_keys.atoms.update[argc - 2];
    let v = job.operands[first]; let f = job.operands[first + 1];
    if !target.is_object() || node(h, target.id()).kind != node_kind::Closure ||
        runtime_value(h, Intrinsic.IsAtomCell, v) != boolean(true) ||
        !builtin_slot(h, data_slot(h, f, h.intrinsic_keys.call_key), Builtin.FunctionPrototypeCall) ||
        !plain_spread(h, true) || h.fault != Fault.None { return false; }
    if argc == 3 && f.is_object() && f.id() < h.intrinsics.len && h.intrinsics[f.id()] == Intrinsic.AppendOne {
        let k .= h.intrinsic_keys;
        let state = find_own(h, v.id(), k.cells.atom_state);
        if state.found && !state.value.is_accessor() && (state.attrs & attr_writable()) != 0 && writable(job, v.id()) &&
            data_slot(h, v, k.atoms.validator).is_null() && data_slot(h, v, k.paths.watches).is_null() {
            let next = append_one(job, state.value, job.operands[first + 2]);
            if !next.is_hole() && h.fault == Fault.None {
                write_own(h, v.id(), state.index, next);
                job.operands.resize(base); job.operands.push(next); return true;
            }
        }
    }
    if enter_closure(job, target, Value.Undefined, job.operands[first..], false, base) { job.operands.resize(base); }
    return true;
}
