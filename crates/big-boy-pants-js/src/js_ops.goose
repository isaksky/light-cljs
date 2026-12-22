import std;
import .js_bind;
import .js_image;

namespace js;

// A capture is the owner's value or binding cell. Reading through the
// cell happens at use time, never while capturing a nested function.
fn place(p: Tree&, o: Output&, index: i64) {
    let b = p.bindings[index];
    if b.owner != o.id {
        let slot = capture_slot(p, o.id, index);
        if slot < 0 { fail_at(p, b.name, "Missing closure capture", true); return; }
        emit(o, opcode::GetCapture, slot);
    } else if b.kind == BindingKind.Self || b.kind == BindingKind.Home { emit(o, opcode::CurrentFunction); }
    else if b.kind == BindingKind.Target { emit(o, opcode::GetNewTarget); }
    else if b.kind == BindingKind.Receiver {
        if p.nodes[p.functions[o.id].node].kind == Kind.Script { emit(o, opcode::GetGlobalObject); }
        else { emit(o, if o.strict { opcode::GetRawThis } else { opcode::GetThis }); }
    } else { emit(o, opcode::GetLocal, b.slot); }
}
fn read_name(p: Tree&, o: Output&, x: Node, allow_missing: bool = false) {
    if x.flags & flag::Dynamic != 0 {
        select_environment(p, o, x); read_selected(p, o, x, allow_missing, false); return;
    }
    read_static(p, o, x, allow_missing);
}
fn read_static(p: Tree&, o: Output&, x: Node, allow_missing: bool) {
    if x.binding == 0 || p.bindings[x.binding].global {
        if text(p, x.tok) == "__rt" { fail_at(p, x.tok, "An intrinsic must be called directly"); return; }
        name_op(p, o, if allow_missing { opcode::GetGlobalOrUndefined } else { opcode::GetGlobal }, x.tok); return;
    }
    place(p, o, x.binding);
    if p.bindings[x.binding].cell { emit(o, opcode::CellGet); }
    if x.kind == Kind.This && (p.bindings[x.binding].owner < 0 || p.nodes[p.functions[p.bindings[x.binding].owner].node].flags & flag::Derived != 0) { emit(o, opcode::ResolveThis); }
}
fn store_name(p: Tree&, o: Output&, name: Token, index: i64, init: bool, keep: bool) {
    let b = p.bindings[index];
    if b.eval_target != 0 {
        let target = p.bindings[b.eval_target]; let saved = temp(o);
        emit(o, opcode::SetLocal, saved); place(p, o, b.eval_target);
        if target.kind == BindingKind.Internal {
            emit(o, opcode::CellGet); emit(o, opcode::GetLocal, saved);
            name_op(p, o, opcode::PutField, name); if !keep { emit(o, opcode::Pop); }
        } else {
            emit(o, opcode::GetLocal, saved); emit(o, opcode::CellSet);
            if keep { emit(o, opcode::GetLocal, saved); }
        }
        return;
    }
    if index == 0 || b.global {
        if init && b.global && (b.kind == BindingKind.Let || b.kind == BindingKind.Const) {
            if keep { emit(o, opcode::Dup); }
            name_op(p, o, opcode::InitGlobalLexical, name);
        } else {
            name_op(p, o, if o.strict { opcode::PutGlobalStrict } else { opcode::PutGlobal }, name);
            if !keep { emit(o, opcode::Pop); }
        }
    } else if b.kind == BindingKind.Self {
        if o.strict { emit(o, opcode::Pop); emit(o, opcode::ThrowError, throw_kind::ConstAssignment); }
        if !keep { emit(o, opcode::Pop); }
    } else if b.cell {
        let saved = temp(o); if keep { emit(o, opcode::Dup); }
        emit(o, opcode::SetLocal, saved); place(p, o, index); emit(o, opcode::GetLocal, saved);
        emit(o, if init { opcode::CellInit } else { opcode::CellSet });
    } else {
        if b.owner != o.id { fail_at(p, name, "Unwritable closure capture", true); return; }
        if keep { emit(o, opcode::Dup); } emit(o, opcode::SetLocal, b.slot);
    }
}
fn closure(p: Tree&, o: Output&, n: i64, method: bool = false) {
    let id = p.nodes[n].ref_slot;
    if id < 0 { fail_at(p, p.nodes[n].tok, "Missing function body", true); return; }
    var i = p.functions[id].first_capture;
    while i != 0 { let c = p.captures[i]; place(p, o, c.binding); i = c.next; }
    let child = o.children.len - o.children_start;
    o.children.push(id as u32);
    emit(o, if method { opcode::Method } else { opcode::Function }, child);
}
fn init_scope(p: Tree&, o: Output&, scope: i64) {
    let f = p.functions[o.id];
    if p.scopes[scope].variables {
        let env = p.scopes[scope].environment;
        emit(o, opcode::NewCell); emit(o, opcode::Dup); emit(o, opcode::NewObject); emit(o, opcode::CellInit);
        emit(o, opcode::SetLocal, p.bindings[env].slot);
    }
    if scope == f.scope && f.arguments != 0 {
        emit(o, if f.mapped { opcode::NewMappedArguments } else { opcode::NewArguments });
        emit(o, opcode::SetLocal, p.bindings[f.arguments].slot);
    }
    let first = p.scopes[scope].head; var i = first;
    while i != 0 {
        let b = p.bindings[i]; i = b.next;
        if b.global && (b.kind == BindingKind.Function || b.kind == BindingKind.Var) {
            name_op(p, o, opcode::CheckGlobalLexicalConflict, b.name);
            name_op(p, o, if b.kind == BindingKind.Function { opcode::CheckGlobalFunction } else { opcode::CheckGlobalVar }, b.name);
        }
    }
    i = first;
    while i != 0 {
        let b = p.bindings[i]; i = b.next;
        if b.global {
            if b.kind == BindingKind.Let || b.kind == BindingKind.Const {
                emit(o, opcode::NewCell);
                name_op(p, o, if b.fixed { opcode::DeclareGlobalConst } else { opcode::DeclareGlobalLet }, b.name);
                emit(o, opcode::Pop);
            } else { name_op(p, o, if b.kind == BindingKind.Function { opcode::DeclareGlobalFunction } else { opcode::DeclareGlobalVar }, b.name); }
            continue;
        }
        if b.eval_target != 0 {
            if p.bindings[b.eval_target].kind == BindingKind.Internal {
                name_op(p, o, opcode::Const, b.name); place(p, o, b.eval_target); emit(o, opcode::CellGet); emit(o, opcode::In); emit(o, opcode::Not);
                let exists = emit(o, opcode::JumpIfFalse);
                place(p, o, b.eval_target); emit(o, opcode::CellGet); emit(o, opcode::Undefined); name_op(p, o, opcode::PutField, b.name); emit(o, opcode::Pop);
                patch(o, exists);
            }
            continue;
        }
        if !b.cell || (f.mapped && b.kind == BindingKind.Parameter) { continue; }
        emit(o, if b.fixed { opcode::NewFixedCell } else { opcode::NewCell });
        if (b.kind == BindingKind.Parameter && f.simple) || b.kind == BindingKind.Var || b.kind == BindingKind.Arguments {
            emit(o, opcode::Dup); emit(o, opcode::GetLocal, b.slot); emit(o, opcode::CellInit);
        }
        emit(o, opcode::SetLocal, b.slot);
    }
    i = first;
    while i != 0 {
        let b = p.bindings[i];
        if b.kind == BindingKind.Function { closure(p, o, b.node); store_name(p, o, b.name, i, true, false); }
        i = b.next;
    }
}
fn binary_op(p: Tree&, o: Output&, op: const u8[:]) {
    if op == "+" { emit(o, opcode::Plus); return; }
    if op == "<" { emit(o, opcode::CompareLt); return; }
    if op == ">" { emit(o, opcode::CompareGt); return; }
    if op == "<=" { emit(o, opcode::CompareLe); return; }
    if op == ">=" { emit(o, opcode::CompareGe); return; }
    if op == "instanceof" { emit(o, opcode::Instanceof); return; }
    if op == "in" { emit(o, opcode::In); return; }
    if op == "==" || op == "!=" || op == "===" || op == "!==" {
        emit(o, if op.len == 3 { opcode::StrictEq } else { opcode::LooseEq });
        if op[0] == '!' { emit(o, opcode::Not); }
        return;
    }
    emit(o, opcode::ToNumberPair);
    if op == "-" { emit(o, opcode::Sub); }
    else if op == "*" { emit(o, opcode::Mul); }
    else if op == "/" { emit(o, opcode::Div); }
    else if op == "%" { emit(o, opcode::Rem); }
    else if op == "**" { emit(o, opcode::Pow); }
    else if op == "|" { emit(o, opcode::BitOr); }
    else if op == "^" { emit(o, opcode::BitXor); }
    else if op == "&" { emit(o, opcode::BitAnd); }
    else if op == "<<" { emit(o, opcode::Shl); }
    else if op == ">>" { emit(o, opcode::Sar); }
    else if op == ">>>" { emit(o, opcode::UShr); }
    else { fail_at(p, o.token, "Unsupported binary operator", true); }
}
fn logical_jump(o: Output&, op: const u8[:]) -> i64 {
    emit(o, opcode::Dup);
    if op == "||" || op == "||=" { emit(o, opcode::Not); }
    else if op == "??" || op == "??=" { push_null(o); emit(o, opcode::LooseEq); }
    let jump = emit(o, opcode::JumpIfFalse); emit(o, opcode::Pop); return jump;
}
fn intrinsic_opcode(name: const u8[:]) -> i64 {
    if name == "call" { return opcode::CallMethod; }
    if name == "effect" { return opcode::HostEffect; }
    if name == "vector" { return opcode::NewVector; }
    if name == "map" { return opcode::NewMap; }
    if name == "count" { return opcode::Count; }
    if name == "nth" { return opcode::Nth; }
    if name == "get" { return opcode::Get; }
    if name == "getOr" { return opcode::GetOr; }
    if name == "assoc" { return opcode::Assoc; }
    if name == "dissoc" { return opcode::Dissoc; }
    if name == "conj" { return opcode::Conj; }
    if name == "popLast" { return opcode::PopLast; }
    if name == "vectorBuilder" { return opcode::NewVectorBuilder; }
    if name == "mapBuilder" { return opcode::NewMapBuilder; }
    if name == "builderConj" { return opcode::BuilderConj; }
    if name == "builderAssoc" { return opcode::BuilderAssoc; }
    if name == "freeze" { return opcode::Freeze; }
    if name == "atomNew" { return opcode::AtomNew; }
    if name == "atomLoad" { return opcode::AtomLoad; }
    if name == "atomCas" { return opcode::AtomCas; }
    if name == "reduce" { return opcode::Reduce; }
    if name == "need" { return opcode::Need; }
    if name == "needAll" { return opcode::NeedAll; }
    if name == "formList" { return opcode::NewFormList; }
    if name == "formVector" { return opcode::NewFormVector; }
    if name == "formMap" { return opcode::NewFormMap; }
    if name == "formSet" { return opcode::NewFormSet; }
    if name == "structNew" { return opcode::NewStruct; }
    return opcode::FormOp;
}
fn intrinsic(p: Tree&, o: Output&, key: Token, first: i64, argc: i64) -> i64, i64 {
    let name = text(p, key); let op = intrinsic_opcode(name);
    var operand: i64 = 0; var valid = true;
    if op == opcode::FormOp {
        while export_form_arity(operand) >= 0 && export_form_op_name(operand) != name { operand += 1; }
        if export_form_arity(operand) < 0 { fail_at(p, key, str("Unknown intrinsic '__rt.", name, "'")); return op, 0; }
        valid = argc == export_form_arity(operand);
    } else if op == opcode::HostEffect {
        valid = argc == 2 && p.nodes[first].tok.kind == Lexeme.Number;
        if valid {
            let n = numeric_value(p, p.nodes[first].tok, o.strict);
            valid = n >= 0.0 && n <= 65535.0 && (n as i64) == n;
            if valid { operand = n as i64; }
        }
    } else if op == opcode::CallMethod { valid = argc >= 2; operand = argc - 2; }
    else if op == opcode::NewMap || op == opcode::NewFormMap { valid = argc % 2 == 0; operand = argc / 2; }
    else if op == opcode::NewVector || op == opcode::NewFormVector || op == opcode::NewFormList || op == opcode::NewFormSet || op == opcode::NewStruct { operand = argc; }
    else { valid = argc == (export_stack_effect(op) & 255); }
    if !valid { fail_at(p, key, str("Invalid arguments to '__rt.", name, "'")); }
    return op, operand;
}

// Select the object environment once per reference. HasProperty and
// @@unscopables are observable. Assignment evaluates them before its RHS,
// even when the RHS deletes the property or changes the lexical fallback.
fn select_environment(p: Tree&, o: Output&, x: Node) {
    let stop = if x.binding != 0 { p.bindings[x.binding].scope } else { 0 };
    var scope = x.scope;
    var selected: i64[>..] = [];
    let name = name_index(p, o, x.tok);
    let symbol = constant_index(o, constant::Symbol, well_known::Unscopables);
    while scope != 0 && scope != stop {
        let env = p.scopes[scope].environment; let variables = p.scopes[scope].variables;
        scope = p.scopes[scope].parent;
        if env == 0 { continue; }
        emit(o, opcode::Const, name); place(p, o, env);
        if variables { emit(o, opcode::CellGet); }
        emit(o, opcode::In);
        let absent = emit(o, opcode::JumpIfFalse);
        if variables {
            place(p, o, env); let chosen = emit(o, opcode::Jump); selected.push(chosen);
            patch(o, absent); continue;
        }
        place(p, o, env); emit(o, opcode::Const, symbol); emit(o, opcode::GetElem);
        emit(o, opcode::Dup); emit(o, opcode::IsObject);
        let primitive = emit(o, opcode::JumpIfFalse);
        emit(o, opcode::GetField, name); emit(o, opcode::Not);
        let blocked = emit(o, opcode::JumpIfFalse);
        let found = emit(o, opcode::Jump);
        patch(o, primitive); emit(o, opcode::Pop); patch(o, found);
        place(p, o, env); let end = emit(o, opcode::Jump); selected.push(end);
        patch(o, absent); patch(o, blocked);
    }
    emit(o, opcode::Undefined);
    for jump in selected { patch(o, jump); }
}

// A variable environment is a cell around a private null-prototype object.
// Only a with environment supplies a call receiver.
fn selected_object(o: Output&, receiver: bool) {
    emit(o, opcode::Dup); emit(o, opcode::IsCell); let object = emit(o, opcode::JumpIfFalse);
    if receiver {
        let env = temp(o); emit(o, opcode::SetLocal, env); emit(o, opcode::Undefined); emit(o, opcode::GetLocal, env);
    }
    emit(o, opcode::CellGet);
    let done = emit(o, opcode::Jump); patch(o, object);
    if receiver { emit(o, opcode::Dup); }
    patch(o, done);
}
// Closures created under with may themselves be strict. In that case a
// deleted binding is a reference error, without trying the outer scope.
fn check_selected(p: Tree&, o: Output&, x: Node) {
    if !o.strict { return; }
    let slot = temp(o);
    emit(o, opcode::Dup); emit(o, opcode::SetLocal, slot);
    name_op(p, o, opcode::Const, x.tok); emit(o, opcode::GetLocal, slot); emit(o, opcode::In); emit(o, opcode::Not);
    let valid = emit(o, opcode::JumpIfFalse);
    emit(o, opcode::ThrowError, throw_kind::Unresolvable); emit(o, opcode::Pop); patch(o, valid);
}
fn read_selected(p: Tree&, o: Output&, x: Node, allow_missing: bool, receiver: bool) {
    emit(o, opcode::Dup); let fallback = emit(o, opcode::JumpIfFalse);
    selected_object(o, receiver); check_selected(p, o, x);
    name_op(p, o, opcode::GetField, x.tok);
    let end = emit(o, opcode::Jump);
    patch(o, fallback); if !receiver { emit(o, opcode::Pop); }
    read_static(p, o, x, allow_missing); patch(o, end);
}
fn store_selected(p: Tree&, o: Output&, x: Node, keep: bool) {
    let value = temp(o); emit(o, opcode::SetLocal, value);
    emit(o, opcode::Dup); let fallback = emit(o, opcode::JumpIfFalse);
    selected_object(o, false); check_selected(p, o, x); emit(o, opcode::GetLocal, value);
    name_op(p, o, if o.strict { opcode::PutFieldStrict } else { opcode::PutField }, x.tok);
    if !keep { emit(o, opcode::Pop); }
    let end = emit(o, opcode::Jump);
    patch(o, fallback); emit(o, opcode::Pop); emit(o, opcode::GetLocal, value);
    store_name(p, o, x.tok, x.binding, false, keep);
    patch(o, end);
}
