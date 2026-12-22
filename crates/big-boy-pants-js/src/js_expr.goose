import .regexp_compile;
import .js_eval;
import std;
import .js_ops;

namespace js;

struct Iterator { object: i64, next: i64, result: i64, asynchronous: bool, sync: i64 = -1 }
fn iterator(o: Output&, asynchronous: bool = false) -> Iterator {
    let object = temp(o); let next = temp(o); let result = temp(o);
    emit(o, if asynchronous { opcode::GetAsyncIterator } else { opcode::GetIterator });
    var sync: i64 = -1;
    if asynchronous { sync = temp(o); emit(o, opcode::Dup); named(o, opcode::GetField, "sync"); emit(o, opcode::SetLocal, sync); }
    emit(o, opcode::Dup); named(o, opcode::GetField, "next"); emit(o, opcode::SetLocal, next);
    named(o, opcode::GetField, "iterator"); emit(o, opcode::SetLocal, object);
    return Iterator { object: object, next: next, result: result, asynchronous: asynchronous, sync: sync };
}
// Async-from-sync reads done before value, resolves the value and
// supplies a fresh iterator result. A real async method instead returns
// its own awaitable and may intentionally yield a promise as its value.
fn await_result(o: Output&, it: Iterator) {
    if !it.asynchronous { return; }
    emit(o, opcode::GetLocal, it.sync);
    let native_async = emit(o, opcode::JumpIfFalse);
    let done = temp(o); let value = temp(o);
    emit(o, opcode::RequireObject); emit(o, opcode::Dup); named(o, opcode::GetField, "done");
    emit(o, opcode::Not); emit(o, opcode::Not); emit(o, opcode::SetLocal, done);
    named(o, opcode::GetField, "value"); emit(o, opcode::Await); emit(o, opcode::SetLocal, value);
    emit(o, opcode::NewObjectLiteral);
    emit(o, opcode::GetLocal, value); named(o, opcode::DefineField, "value");
    emit(o, opcode::GetLocal, done); named(o, opcode::DefineField, "done");
    patch(o, native_async); emit(o, opcode::Await);
}
fn step(o: Output&, it: Iterator, read_value: bool = true) -> i64 {
    emit(o, opcode::GetLocal, it.object); emit(o, opcode::GetLocal, it.next); emit(o, opcode::CallMethod);
    await_result(o, it);
    // Consume the result where it is returned. Neither branch keeps an
    // iterator result alive in a temporary while the loop body runs.
    emit(o, opcode::RequireObject); emit(o, opcode::Dup); named(o, opcode::GetField, "done");
    let more = emit(o, opcode::JumpIfFalse);
    emit(o, opcode::Pop);
    let finish = emit(o, opcode::Jump);
    patch(o, more);
    if read_value { named(o, opcode::GetField, "value"); }
    else { emit(o, opcode::Pop); emit(o, opcode::Undefined); }
    return finish;
}
// GetMethod is observable at the point of exit. A nullish return method
// needs no call. Other results of the lookup are called with the iterator
// as receiver and must return an object (after Await for AsyncIteratorClose).
fn iterator_close(o: Output&, it: Iterator) {
    emit(o, opcode::GetLocal, it.object); named(o, opcode::GetField, "return");
    emit(o, opcode::SetLocal, it.result);
    emit(o, opcode::GetLocal, it.result); push_null(o); emit(o, opcode::LooseEq); emit(o, opcode::Not);
    let empty = emit(o, opcode::JumpIfFalse);
    emit(o, opcode::GetLocal, it.object); emit(o, opcode::GetLocal, it.result);
    emit(o, opcode::CallMethod);
    await_result(o, it);
    emit(o, opcode::RequireObject); emit(o, opcode::Pop);
    patch(o, empty);
}
// Close while unwinding a throw still observes getters, calls and effects,
// but preserves the original exception even if the close itself throws.
fn close_pending(o: Output&, it: Iterator) {
    let suppress = temp(o);
    emit(o, opcode::PendingThrow); emit(o, opcode::Dup); emit(o, opcode::SetLocal, suppress);
    let ordinary = emit(o, opcode::JumpIfFalse);
    let caught = emit(o, opcode::PushCatch);
    patch(o, ordinary); iterator_close(o, it);
    emit(o, opcode::GetLocal, suppress);
    let no_catch = emit(o, opcode::JumpIfFalse);
    emit(o, opcode::PopCatch); let end = emit(o, opcode::Jump);
    patch(o, caught); emit(o, opcode::Pop);
    patch(o, no_catch); patch(o, end);
}
fn has_spread(p: const Tree&, n: i64) -> bool {
    var i = n; while i != 0 { if p.nodes[i].kind == Kind.Spread { return true; } i = p.nodes[i].next; }
    return false;
}
recursive fn array_values(p: Tree&, o: Output&, first: i64, arguments: bool) {
    emit(o, opcode::NewArray);
    var i = first;
    while i != 0 {
        let x = p.nodes[i];
        if x.kind == Kind.Hole { emit(o, opcode::AppendHole); }
        else if x.kind == Kind.Spread {
            value(p, o, x.a); let it = iterator(o); let start = o.pc;
            let end = step(o, it); emit(o, opcode::AppendElement);
            if arguments { emit(o, opcode::CheckSpreadArguments); }
            emit(o, opcode::Jump, start); patch(o, end);
        } else {
            value(p, o, i); emit(o, opcode::AppendElement);
            if arguments { emit(o, opcode::CheckSpreadArguments); }
        }
        i = x.next;
    }
}
recursive fn object_literal(p: Tree&, o: Output&, first: i64) {
    emit(o, opcode::NewObjectLiteral); var i = first; var proto = false;
    while i != 0 {
        let x = p.nodes[i]; i = x.next;
        if x.kind == Kind.Spread { value(p, o, x.a); emit(o, opcode::CopyDataProperties); continue; }
        let computed = x.flags & flag::Computed != 0; let method = x.flags & flag::Method != 0;
        if computed { value(p, o, x.a); emit(o, opcode::ToPropertyKey); }
        if method && computed {
            // Method captures its home object just below the closure's
            // captures. Park the computed key until that object is recorded.
            let key = temp(o); let fn_slot = temp(o);
            emit(o, opcode::SetLocal, key); closure(p, o, x.b, true); emit(o, opcode::SetLocal, fn_slot);
            emit(o, opcode::GetLocal, key); emit(o, opcode::GetLocal, fn_slot);
        } else if method { closure(p, o, x.b, true); } else { value(p, o, x.b); }
        if computed {
            if method || p.nodes[x.b].kind == Kind.Function && p.nodes[x.b].a == 0 { set_method_name(o, x.flags); }
            emit(o, if x.flags & flag::Getter != 0 { opcode::DefineGetterElem } else if x.flags & flag::Setter != 0 { opcode::DefineSetterElem } else { opcode::DefineElem });
        } else {
            let s = spelling(p, x.a);
            if !method && x.flags & flag::Shorthand == 0 && (s == "__proto__" || s == "'__proto__'" || s == "\"__proto__\"") {
                if proto { fail_at(p, x.tok, "Duplicate __proto__ property"); return; }
                proto = true; emit(o, opcode::SetProto);
            } else {
                let op = if x.flags & flag::Getter != 0 { opcode::DefineGetter } else if x.flags & flag::Setter != 0 { opcode::DefineSetter } else { opcode::DefineField };
                name_op(p, o, op, p.nodes[x.a].tok);
            }
        }
    }
}
// A chain shares its nullish exits up to a parenthesis boundary. An
// optional method call must also discard its saved receiver on that exit.
fn optional_guard(o: Output&, method: bool) {
    emit(o, opcode::Dup); push_null(o); emit(o, opcode::LooseEq);
    let proceed = emit(o, opcode::JumpIfFalse); emit(o, opcode::Pop);
    if method { emit(o, opcode::Pop); }
    emit(o, opcode::Undefined); let jump = emit(o, opcode::Jump); o.early.push(jump); patch(o, proceed);
}
recursive fn chain_base(p: Tree&, o: Output&, n: i64) {
    if p.nodes[n].flags & (flag::Chain | flag::Parenthesized) == flag::Chain { value_inner(p, o, n); }
    else { value(p, o, n); }
}
recursive fn member(p: Tree&, o: Output&, x: Node, receiver: bool) {
    if p.nodes[x.a].kind == Kind.Super {
        super_reference(p, o, x, receiver); emit(o, opcode::GetSuperElem); return;
    }
    chain_base(p, o, x.a);
    if x.flags & flag::Optional != 0 { optional_guard(o, false); }
    if receiver { emit(o, opcode::Dup); }
    if x.flags & flag::Private != 0 { value(p, o, x.b); emit(o, opcode::GetPrivate); }
    else if x.flags & flag::Computed != 0 { value(p, o, x.b); emit(o, opcode::GetElem); }
    else { name_op(p, o, opcode::GetField, p.nodes[x.b].tok); }
}
fn quasi(p: Tree&, o: Output&, t: Token, tagged: bool) {
    let end = if p.source[t.end - 1] == 96 { t.end - 1 } else { t.end - 2 };
    let raw = p.source[(t.start + 1)..end]; let first = o.units.len;
    if decode(o.units, raw) { let k = finish_string(o, first); emit(o, opcode::Const, k); }
    else if tagged { o.units.resize(first); emit(o, opcode::Undefined); }
    else { fail_at(p, t, "Invalid template escape"); return; }
    if tagged { named(o, opcode::Const, raw); }
}
recursive fn template_value(p: Tree&, o: Output&, first: i64, tagged: bool) -> i64 {
    var i = first; var count: i64 = 0;
    while i != 0 {
        let x = p.nodes[i]; quasi(p, o, x.tok, tagged); count += 1;
        if !tagged && count > 1 { emit(o, opcode::Plus); }
        i = x.next;
        if i != 0 {
            if !tagged { value(p, o, i); emit(o, opcode::ToString); emit(o, opcode::Plus); }
            i = p.nodes[i].next;
        }
    }
    if tagged {
        emit(o, opcode::TemplateObject, count);
        i = p.nodes[first].next;
        while i != 0 { value(p, o, i); i = p.nodes[p.nodes[i].next].next; }
    }
    return count;
}
recursive fn call_value(p: Tree&, o: Output&, x: Node) {
    let target = p.nodes[x.a]; let construct = x.kind == Kind.Construct;
    let dynamic = target.kind == Kind.Name && target.flags & flag::Dynamic != 0 && !construct;
    let method = (target.kind == Kind.Member && !construct) || dynamic;
    if target.kind == Kind.Super && x.kind == Kind.Call { super_call(p, o, target, x.b); return; }
    if !dynamic && method && p.nodes[target.a].kind == Kind.Name && spelling(p, target.a) == "__rt" {
        if target.flags & (flag::Computed | flag::Optional) != 0 || x.flags & flag::Optional != 0 || x.kind != Kind.Call || has_spread(p, x.b) { fail_at(p, target.tok, "Invalid intrinsic call"); return; }
        let key = p.nodes[target.b].tok;
        let op, arg = intrinsic(p, o, key, x.b, list_length(p, x.b));
        if p.message.len != 0 { return; }
        var i = if op == opcode::HostEffect { p.nodes[x.b].next } else { x.b };
        while i != 0 { value(p, o, i); i = p.nodes[i].next; }
        o.token = key; emit(o, op, arg);
        if op == opcode::AtomCas { emit(o, opcode::Pop); }
        return;
    }
    if dynamic { select_environment(p, o, target); read_selected(p, o, target, false, true); }
    else if method { member(p, o, target, true); }
    else { chain_base(p, o, x.a); }
    if x.flags & flag::Optional != 0 { optional_guard(o, method); }
    let direct = x.kind == Kind.Call && x.flags & flag::Optional == 0 && target.kind == Kind.Name && text(p, target.tok) == "eval";
    var argc: i64 = 0; let spread = x.kind != Kind.Tagged && has_spread(p, x.b);
    if x.kind == Kind.Tagged { argc = template_value(p, o, p.nodes[x.b].a, true); }
    else if spread { array_values(p, o, x.b, true); }
    else {
        var i = x.b;
        while i != 0 { value(p, o, i); argc += 1; i = p.nodes[i].next; }
    }
    o.token = target.tok;
    if spread { emit(o, if construct { opcode::ConstructSpread } else if method { opcode::CallMethodSpread } else { opcode::CallSpread }); }
    else { emit(o, if construct { opcode::Construct } else if method { opcode::CallMethod } else { opcode::Call }, argc); }
    if direct { record_site(p, o, x.scope, o.ops.len - 1); }
}
recursive fn unary_value(p: Tree&, o: Output&, x: Node) {
    let op = text(p, x.tok); let operand = p.nodes[x.a];
    if op == "typeof" && operand.kind == Kind.Name { read_name(p, o, operand, true); emit(o, opcode::Typeof); return; }
    if op == "delete" {
        if operand.kind == Kind.Name {
            if o.strict { fail_at(p, operand.tok, "Cannot delete an identifier in strict mode"); return; }
            var deleted: i64 = -1;
            if operand.flags & flag::Dynamic != 0 {
                select_environment(p, o, operand); emit(o, opcode::Dup); let outer = emit(o, opcode::JumpIfFalse);
                selected_object(o, false); name_op(p, o, opcode::Const, operand.tok); emit(o, opcode::Delete);
                deleted = emit(o, opcode::Jump); patch(o, outer); emit(o, opcode::Pop);
            }
            if operand.binding != 0 && !p.bindings[operand.binding].global { push_boolean(o, false); }
            else { name_op(p, o, opcode::DeleteGlobal, operand.tok); }
            patch(o, deleted);
        } else if operand.kind == Kind.Member {
            value(p, o, operand.a);
            if operand.flags & flag::Computed != 0 { value(p, o, operand.b); }
            else { name_op(p, o, opcode::Const, p.nodes[operand.b].tok); }
            emit(o, if o.strict { opcode::DeleteStrict } else { opcode::Delete });
        } else { value(p, o, x.a); emit(o, opcode::Pop); push_boolean(o, true); }
        return;
    }
    value(p, o, x.a);
    if op == "!" { emit(o, opcode::Not); }
    else if op == "void" { emit(o, opcode::Pop); emit(o, opcode::Undefined); }
    else if op == "typeof" { emit(o, opcode::Typeof); }
    else if op == "+" { emit(o, opcode::ToNumber); }
    else { emit(o, opcode::ToNumeric); emit(o, if op == "~" { opcode::BitNot } else { opcode::Neg }); }
}
recursive fn binary_value(p: Tree&, o: Output&, x: Node) {
    let op = text(p, x.tok); value(p, o, x.a);
    if op == "," { emit(o, opcode::Pop); value(p, o, x.b); }
    else if op == "&&" || op == "||" || op == "??" {
        let jump = logical_jump(o, op); value(p, o, x.b); patch(o, jump);
    } else {
        value(p, o, x.b);
        if op == "in" && p.nodes[x.a].flags & flag::Private != 0 { emit(o, opcode::PrivateIn); }
        else { binary_op(p, o, op); }
    }
}
recursive fn assignment(p: Tree&, o: Output&, x: Node) {
    let target = p.nodes[x.a]; let op = text(p, x.tok);
    let update = x.kind == Kind.Update; let postfix = x.flags & flag::Postfix != 0;
    let property = target.kind == Kind.Member; let indexed = target.flags & flag::Computed != 0;
    let private_key = target.flags & flag::Private != 0;
    let super_key = property && p.nodes[target.a].kind == Kind.Super;
    let logical = op == "||=" || op == "&&=" || op == "??=";
    if op == "=" && (target.kind == Kind.Array || target.kind == Kind.Object) {
        value(p, o, x.b); emit(o, opcode::Dup); pattern_store(p, o, x.a, false); return;
    }
    if target.kind != Kind.Name && !property { fail_at(p, target.tok, "Invalid assignment target"); return; }
    let dynamic = target.kind == Kind.Name && target.flags & flag::Dynamic != 0;
    if dynamic { select_environment(p, o, target); }
    if super_key { super_reference(p, o, target, false); }
    else if property {
        value(p, o, target.a);
        if indexed || private_key { value(p, o, target.b); if indexed && op != "=" { emit(o, opcode::ToPropertyKey); } }
    }
    var end: i64 = -1;
    if op != "=" {
        if dynamic { emit(o, opcode::Dup); read_selected(p, o, target, false, false); }
        else if !property { read_name(p, o, target); }
        else if super_key {
            let key = temp(o); let base = temp(o); let receiver = temp(o);
            emit(o, opcode::SetLocal, key); emit(o, opcode::SetLocal, base); emit(o, opcode::SetLocal, receiver);
            for _ in 2 { emit(o, opcode::GetLocal, receiver); emit(o, opcode::GetLocal, base); emit(o, opcode::GetLocal, key); }
            emit(o, opcode::GetSuperElem);
        }
        else if indexed || private_key { emit(o, opcode::Dup2); emit(o, if indexed { opcode::GetElem } else { opcode::GetPrivate }); }
        else { emit(o, opcode::Dup); name_op(p, o, opcode::GetField, p.nodes[target.b].tok); }
        if logical { end = logical_jump(o, op); }
    }
    var saved: i64 = -1;
    if update {
        emit(o, opcode::ToNumeric);
        if postfix { saved = temp(o); emit(o, opcode::Dup); emit(o, opcode::SetLocal, saved); }
        emit(o, if op == "++" { opcode::Inc } else { opcode::Dec });
    } else {
        value(p, o, x.b);
        if op != "=" && !logical { binary_op(p, o, op[..(op.len - 1)]); }
    }
    if dynamic { store_selected(p, o, target, true); }
    else if !property { store_name(p, o, target.tok, target.binding, false, true); }
    else if super_key { emit(o, if o.strict { opcode::PutSuperElemStrict } else { opcode::PutSuperElem }); }
    else if private_key { emit(o, opcode::PutPrivate); }
    else if indexed { emit(o, if o.strict { opcode::PutElemStrict } else { opcode::PutElem }); }
    else { name_op(p, o, if o.strict { opcode::PutFieldStrict } else { opcode::PutField }, p.nodes[target.b].tok); }
    if postfix { emit(o, opcode::Pop); emit(o, opcode::GetLocal, saved); }
    if logical && (property || dynamic) {
        let skip = emit(o, opcode::Jump); patch(o, end);
        let old = temp(o); emit(o, opcode::SetLocal, old); emit(o, opcode::Pop);
        if super_key { emit(o, opcode::Pop); emit(o, opcode::Pop); } else if indexed || private_key { emit(o, opcode::Pop); }
        emit(o, opcode::GetLocal, old); patch(o, skip);
    } else { patch(o, end); }
}

fn literal(p: Tree&, o: Output&, t: Token) {
    if t.kind == Lexeme.String { name_op(p, o, opcode::Const, t); }
    else if t.kind == Lexeme.Number { let n = numeric_value(p, t, o.strict); push_number(o, n); }
    else if t.kind == Lexeme.BigInt { bigint_literal(p, o, t); }
    else if t.kind == Lexeme.RegExp { regexp::literal(p, o, t); }
    else if text(p, t) == "null" { push_null(o); }
    else { push_boolean(o, text(p, t) == "true"); }
}
fn resume_is(o: Output&, kind: i64, wanted: i64) -> i64 {
    emit(o, opcode::GetLocal, kind); push_number(o, wanted);
    emit(o, opcode::StrictEq); return emit(o, opcode::JumpIfFalse);
}
fn delegate_method(o: Output&, it: Iterator, method: i64, name: const u8[:]) -> i64 {
    emit(o, opcode::GetLocal, it.object); named(o, opcode::GetField, name); emit(o, opcode::SetLocal, method);
    emit(o, opcode::GetLocal, method); push_null(o); emit(o, opcode::LooseEq); emit(o, opcode::Not);
    return emit(o, opcode::JumpIfFalse);
}
// Keep the iterator's next method from acquisition. return and throw are
// looked up afresh on every abrupt resumption. For a synchronous iterator,
// a nonterminal result is forwarded as-is, without reading its value.
fn yield_star(o: Output&, asynchronous: bool) {
    let it = iterator(o, asynchronous);
    let kind = temp(o); let received = temp(o); let method = temp(o);
    emit(o, opcode::Undefined); emit(o, opcode::SetLocal, received);
    push_number(o, resume_kind::Next); emit(o, opcode::SetLocal, kind);
    let start = o.pc;
    let abrupt = resume_is(o, kind, resume_kind::Next);
    emit(o, opcode::GetLocal, it.next); emit(o, opcode::SetLocal, method);
    let next_call = emit(o, opcode::Jump);
    patch(o, abrupt);
    let throwing = resume_is(o, kind, resume_kind::Return);
    if asynchronous {
        let failed = emit(o, opcode::PushCatch);
        emit(o, opcode::GetLocal, received); emit(o, opcode::Await); emit(o, opcode::PopCatch);
        emit(o, opcode::SetLocal, received); let resolved = emit(o, opcode::Jump);
        patch(o, failed); emit(o, opcode::SetLocal, received);
        push_number(o, resume_kind::Throw); emit(o, opcode::SetLocal, kind);
        emit(o, opcode::Jump, start); patch(o, resolved);
    }
    let missing_return = delegate_method(o, it, method, "return");
    let return_call = emit(o, opcode::Jump);
    patch(o, missing_return); emit(o, opcode::GetLocal, received); emit(o, opcode::Return);
    patch(o, throwing);
    let missing_throw = delegate_method(o, it, method, "throw");
    let throw_call = emit(o, opcode::Jump);
    patch(o, missing_throw); iterator_close(o, it);
    // Static throws have an unreachable one-value continuation in GSP.
    emit(o, opcode::ThrowError, throw_kind::YieldStarMissingThrow); emit(o, opcode::Pop);
    patch(o, next_call); patch(o, return_call); patch(o, throw_call);
    emit(o, opcode::GetLocal, it.object); emit(o, opcode::GetLocal, method); emit(o, opcode::GetLocal, received);
    emit(o, opcode::CallMethod, 1);
    await_result(o, it);
    emit(o, opcode::RequireObject); emit(o, opcode::Dup); emit(o, opcode::SetLocal, it.result);
    named(o, opcode::GetField, "done"); emit(o, opcode::Not);
    let finished = emit(o, opcode::JumpIfFalse);
    emit(o, opcode::GetLocal, it.result);
    if asynchronous { named(o, opcode::GetField, "value"); emit(o, opcode::GeneratorYield); }
    else { emit(o, opcode::GeneratorYieldStar); }
    emit(o, opcode::SetLocal, kind); emit(o, opcode::SetLocal, received); emit(o, opcode::Jump, start);
    patch(o, finished); emit(o, opcode::GetLocal, it.result); named(o, opcode::GetField, "value");
    let normal = resume_is(o, kind, resume_kind::Return); emit(o, opcode::Return);
    patch(o, normal);
    for slot in [it.object, it.next, it.result, kind, received, method] {
        emit(o, opcode::Undefined); emit(o, opcode::SetLocal, slot);
    }
}
fn yield_resume(o: Output&, asynchronous: bool) {
    if asynchronous { emit(o, opcode::Await); }
    emit(o, opcode::GeneratorYield);
    emit(o, opcode::Dup); push_number(o, resume_kind::Next); emit(o, opcode::StrictEq);
    let abrupt = emit(o, opcode::JumpIfFalse); emit(o, opcode::Pop); let end = emit(o, opcode::Jump);
    patch(o, abrupt); push_number(o, resume_kind::Return); emit(o, opcode::StrictEq);
    let throwing = emit(o, opcode::JumpIfFalse); if asynchronous { emit(o, opcode::Await); }
    emit(o, opcode::Return); patch(o, throwing); emit(o, opcode::Throw); patch(o, end);
}
recursive fn value_inner(p: Tree&, o: Output&, n: i64) {
    let x = p.nodes[n]; o.token = x.tok;
    match x.kind {
        Name, This, NewTarget => { read_name(p, o, x); },
        Literal => { literal(p, o, x.tok); },
        Function => { closure(p, o, n); },
        Class => { class_value(p, o, x); },
        Array => { array_values(p, o, x.a, false); },
        Object => { object_literal(p, o, x.a); },
        Member => { member(p, o, x, false); },
        Call, Construct, Tagged => { call_value(p, o, x); },
        Binary => { binary_value(p, o, x); },
        Unary => { unary_value(p, o, x); },
        Assignment, Update => { assignment(p, o, x); },
        Template => { template_value(p, o, x.a, false); },
        Conditional => {
            value(p, o, x.a); let alt = emit(o, opcode::JumpIfFalse);
            value(p, o, x.b); let end = emit(o, opcode::Jump); patch(o, alt);
            value(p, o, x.c); patch(o, end);
        },
        Await => { value(p, o, x.a); emit(o, opcode::Await); },
        Yield => {
            value(p, o, x.a);
            if x.flags & flag::Delegated != 0 { yield_star(o, p.nodes[p.functions[o.id].node].flags & flag::Async != 0); }
            else { yield_resume(o, p.nodes[p.functions[o.id].node].flags & flag::Async != 0); }
        },
        _ => { fail_at(p, x.tok, str("Unsupported JavaScript expression ", x.kind), true); },
    }
}
recursive fn value(p: Tree&, o: Output&, n: i64) {
    if p.message.len != 0 { return; }
    if n == 0 { emit(o, opcode::Undefined); return; }
    let token = o.token; let mark = o.early.len;
    value_inner(p, o, n);
    while o.early.len > mark { let j = o.early.pop(); patch(o, j); }
    o.token = token;
}

// Super references keep the actual receiver separate from the prototype on
// which lookup starts. The lexical home and receiver can cross arrow frames.
recursive fn super_reference(p: Tree&, o: Output&, x: Node, call: bool) {
    let home = p.nodes[x.a];
    place(p, o, home.binding); emit(o, opcode::ResolveThis);
    if call { emit(o, opcode::Dup); }
    place(p, o, home.a); emit(o, opcode::GetSuperBase);
    if x.flags & flag::Computed != 0 { value(p, o, x.b); emit(o, opcode::ToSuperKey); }
    else { name_op(p, o, opcode::Const, p.nodes[x.b].tok); }
}
fn initialize_instance(p: Tree&, o: Output&, fields: i64) {
    place(p, o, fields); emit(o, opcode::CellGet); emit(o, opcode::CallMethod); emit(o, opcode::Pop);
}
recursive fn super_call(p: Tree&, o: Output&, target: Node, args: i64) {
    place(p, o, target.binding); place(p, o, target.a); emit(o, opcode::GetSuperConstructor); place(p, o, target.b);
    if has_spread(p, args) { array_values(p, o, args, true); emit(o, opcode::ConstructSuperSpread); }
    else {
        var i = args; var count: i64 = 0;
        while i != 0 { value(p, o, i); i = p.nodes[i].next; count += 1; }
        emit(o, opcode::ConstructSuper, count);
    }
    emit(o, opcode::BindThis); emit(o, opcode::Dup); initialize_instance(p, o, target.c);
}
fn set_method_name(o: Output&, flags: i64) {
    named(o, opcode::SetComputedName, if flags & flag::Getter != 0 { "get " } else if flags & flag::Setter != 0 { "set " } else { "" });
}
recursive fn class_value(p: Tree&, o: Output&, x: Node) {
    init_scope(p, o, x.scope);
    let ctor = temp(o); let proto = temp(o); var parent: i64 = -1;
    if x.b != 0 { parent = temp(o); value(p, o, x.b); emit(o, opcode::CheckHeritage); emit(o, opcode::SetLocal, parent); }
    var i = x.c;
    while i != 0 {
        let e = p.nodes[i]; let key = p.nodes[e.a];
        if e.flags & flag::Private != 0 && p.bindings[key.binding].node == i {
            name_op(p, o, opcode::NewPrivateName, key.tok); store_name(p, o, key.tok, key.binding, true, false);
        }
        i = e.next;
    }
    closure(p, o, x.d);
    if parent >= 0 {
        emit(o, opcode::GetLocal, parent); emit(o, opcode::Dup); push_null(o); emit(o, opcode::StrictEq);
        let object = emit(o, opcode::JumpIfFalse); emit(o, opcode::Undefined); let done = emit(o, opcode::Jump);
        patch(o, object); emit(o, opcode::Dup); named(o, opcode::GetField, "prototype"); patch(o, done);
        emit(o, opcode::InitHeritage);
    }
    emit(o, opcode::Dup); emit(o, opcode::SetLocal, ctor);
    named(o, opcode::GetField, "prototype"); emit(o, opcode::SetLocal, proto);
    i = x.c;
    while i != 0 && p.message.len == 0 {
        let e = p.nodes[i]; i = e.next;
        if e.kind == Kind.StaticBlock || e.flags & flag::Constructor != 0 { continue; }
        let key = p.nodes[e.a]; let computed = e.flags & flag::Computed != 0;
        var key_slot: i64 = -1;
        if computed {
            value(p, o, e.a); emit(o, opcode::ToSuperKey);
            if e.kind == Kind.Field { store_name(p, o, key.tok, e.ref_slot, true, false); }
            else { key_slot = temp(o); emit(o, opcode::SetLocal, key_slot); }
        }
        if e.kind == Kind.Field { continue; }
        emit(o, opcode::GetLocal, if e.flags & flag::Static != 0 { ctor } else { proto });
        closure(p, o, e.b, true);
        if e.flags & flag::Private != 0 { store_name(p, o, key.tok, e.ref_slot, true, false); }
        else {
            let method = temp(o); emit(o, opcode::SetLocal, method);
            if computed { emit(o, opcode::GetLocal, key_slot); } else { name_op(p, o, opcode::Const, key.tok); }
            emit(o, opcode::GetLocal, method); set_method_name(o, e.flags);
            emit(o, if e.flags & flag::Getter != 0 { opcode::DefineClassGetter } else if e.flags & flag::Setter != 0 { opcode::DefineClassSetter } else { opcode::DefineClassMethod });
        }
        emit(o, opcode::Pop);
    }
    emit(o, opcode::GetLocal, ctor);
    if x.binding != 0 { store_name(p, o, p.nodes[x.a].tok, x.binding, true, true); }
    let initializer = p.nodes[x.ref_slot];
    emit(o, opcode::GetLocal, proto); closure(p, o, x.ref_slot, true);
    store_name(p, o, x.tok, initializer.binding, true, false); emit(o, opcode::Pop);
    if initializer.next != 0 {
        emit(o, opcode::Dup); closure(p, o, initializer.next, true); emit(o, opcode::CallMethod); emit(o, opcode::Pop);
    }
}

// Resolve a member target before obtaining its value. Keep the reference on
// the traced operand stack across getters, iterator calls and defaults. A
// computed assignment converts the raw key only when performing the write.
recursive fn pattern_reference(p: Tree&, o: Output&, target: i64, init: bool) -> bool {
    if init { return false; }
    var x = p.nodes[target];
    while x.kind == Kind.Assignment || x.kind == Kind.Spread { x = p.nodes[x.a]; }
    if x.kind == Kind.Name && x.flags & flag::Dynamic != 0 { select_environment(p, o, x); return true; }
    if x.kind != Kind.Member { return false; }
    if p.nodes[x.a].kind == Kind.Super { super_reference(p, o, x, false); }
    else {
        value(p, o, x.a);
        if x.flags & (flag::Computed | flag::Private) != 0 { value(p, o, x.b); }
    }
    return true;
}

// CopyDataProperties with an exclusion list. Snapshot the keys once, then
// check current enumerability and read only included properties.
fn copy_rest(o: Output&, src: i64, first: i64) {
    let dest = temp(o); let keys = temp(o); let index = temp(o); let key = temp(o);
    emit(o, opcode::NewObjectLiteral); emit(o, opcode::SetLocal, dest);
    emit(o, opcode::GetLocal, src); emit(o, opcode::OwnKeys); emit(o, opcode::SetLocal, keys);
    push_number(o, 0.0); emit(o, opcode::SetLocal, index);
    let start = o.pc;
    emit(o, opcode::GetLocal, index); emit(o, opcode::GetLocal, keys); named(o, opcode::GetField, "length"); emit(o, opcode::Lt);
    let end = emit(o, opcode::JumpIfFalse);
    emit(o, opcode::GetLocal, keys); emit(o, opcode::GetLocal, index); emit(o, opcode::GetElem); emit(o, opcode::SetLocal, key);
    var skip: i64[>..] = [];
    for i in first..o.excluded.len {
        let slot = o.excluded[i];
        emit(o, opcode::GetLocal, key); emit(o, opcode::GetLocal, slot); emit(o, opcode::StrictEq); emit(o, opcode::Not);
        let jump = emit(o, opcode::JumpIfFalse); skip.push(jump);
    }
    emit(o, opcode::GetLocal, src); emit(o, opcode::GetLocal, key); emit(o, opcode::IsEnumerable);
    let hidden = emit(o, opcode::JumpIfFalse);
    emit(o, opcode::GetLocal, dest); emit(o, opcode::GetLocal, key);
    emit(o, opcode::GetLocal, src); emit(o, opcode::GetLocal, key); emit(o, opcode::GetElem);
    emit(o, opcode::DefineElem); emit(o, opcode::Pop);
    for jump in skip { patch(o, jump); }
    patch(o, hidden);
    emit(o, opcode::GetLocal, index); emit(o, opcode::Inc); emit(o, opcode::SetLocal, index);
    emit(o, opcode::Jump, start); patch(o, end); emit(o, opcode::GetLocal, dest);
}

// Store the value at the top of the stack. Destructuring visits keys and
// initializers in source order. The right hand side is evaluated once.
recursive fn pattern_store(p: Tree&, o: Output&, n: i64, init: bool, prepared: bool = false) {
    let x = p.nodes[n];
    if x.kind == Kind.Name {
        if x.flags & flag::Dynamic != 0 {
            if !prepared { let saved = temp(o); emit(o, opcode::SetLocal, saved); select_environment(p, o, x); emit(o, opcode::GetLocal, saved); }
            store_selected(p, o, x, false);
        } else { store_name(p, o, x.tok, x.binding, init, false); }
        return;
    }
    if x.kind == Kind.Member && !init {
        if !prepared {
            let saved = temp(o); emit(o, opcode::SetLocal, saved);
            pattern_reference(p, o, n, false); emit(o, opcode::GetLocal, saved);
        }
        if p.nodes[x.a].kind == Kind.Super { emit(o, if o.strict { opcode::PutSuperElemStrict } else { opcode::PutSuperElem }); }
        else if x.flags & flag::Private != 0 { emit(o, opcode::PutPrivate); }
        else if x.flags & flag::Computed != 0 { emit(o, if o.strict { opcode::PutElemStrict } else { opcode::PutElem }); }
        else { name_op(p, o, if o.strict { opcode::PutFieldStrict } else { opcode::PutField }, p.nodes[x.b].tok); }
        emit(o, opcode::Pop); return;
    }
    if x.kind == Kind.Spread { pattern_store(p, o, x.a, init, prepared); return; }
    if x.kind == Kind.Hole || n == 0 { emit(o, opcode::Pop); return; }
    if x.kind == Kind.Assignment {
        emit(o, opcode::Dup); emit(o, opcode::Undefined); emit(o, opcode::StrictEq);
        let defined = emit(o, opcode::JumpIfFalse); emit(o, opcode::Pop); value(p, o, x.b);
        patch(o, defined); pattern_store(p, o, x.a, init, prepared); return;
    }
    if x.kind == Kind.Object {
        let src = temp(o); emit(o, opcode::RequireCoercible); emit(o, opcode::SetLocal, src);
        var part = x.a; var rest = false;
        while part != 0 { if p.nodes[part].kind == Kind.Spread { rest = true; break; } part = p.nodes[part].next; }
        let first = o.excluded.len;
        part = x.a;
        while part != 0 {
            let entry = p.nodes[part];
            if entry.kind == Kind.Spread {
                let ref_ready = pattern_reference(p, o, entry.a, init);
                copy_rest(o, src, first); pattern_store(p, o, entry.a, init, ref_ready);
            } else {
                let computed = entry.flags & flag::Computed != 0;
                var slot: i64 = -1;
                if rest || computed {
                    slot = temp(o);
                    emit(o, opcode::GetLocal, src);
                    if computed { value(p, o, entry.a); }
                    else { name_op(p, o, opcode::Const, p.nodes[entry.a].tok); }
                    emit(o, opcode::ToPropertyKey); emit(o, opcode::SetLocal, slot); emit(o, opcode::Pop);
                    if rest { o.excluded.push(slot); }
                }
                let ref_ready = pattern_reference(p, o, entry.b, init);
                emit(o, opcode::GetLocal, src);
                if slot >= 0 { emit(o, opcode::GetLocal, slot); emit(o, opcode::GetElem); }
                else { name_op(p, o, opcode::GetField, p.nodes[entry.a].tok); }
                pattern_store(p, o, entry.b, init, ref_ready);
            }
            part = entry.next;
        }
        while o.excluded.len > first { o.excluded.pop(); }
        return;
    }
    if x.kind == Kind.Array {
        let it = iterator(o);
        let active = temp(o);
        push_boolean(o, true); emit(o, opcode::SetLocal, active);
        let cleanup = emit(o, opcode::PushFinally);
        var part = x.a;
        while part != 0 {
            let element = p.nodes[part];
            let ref_ready = pattern_reference(p, o, part, init);
            let rest = element.kind == Kind.Spread;
            if rest { emit(o, opcode::NewArray); }
            emit(o, opcode::GetLocal, active);
            let empty = emit(o, opcode::JumpIfFalse);
            // A failure of IteratorStepValue marks the iterator done.
            // An elision reads done but never touches the value property.
            push_boolean(o, false); emit(o, opcode::SetLocal, active);
            let start = o.pc;
            let finish = step(o, it, element.kind != Kind.Hole);
            if rest {
                emit(o, opcode::AppendElement); emit(o, opcode::Jump, start);
                patch(o, finish); patch(o, empty);
            } else {
                push_boolean(o, true); emit(o, opcode::SetLocal, active);
                let got = emit(o, opcode::Jump);
                patch(o, finish); patch(o, empty); emit(o, opcode::Undefined); patch(o, got);
            }
            pattern_store(p, o, part, init, ref_ready); part = element.next;
        }
        emit(o, opcode::PopFinally); patch(o, cleanup);
        emit(o, opcode::GetLocal, active); let done = emit(o, opcode::JumpIfFalse);
        close_pending(o, it); patch(o, done); emit(o, opcode::EndFinally);
        return;
    }
    fail_at(p, x.tok, "Invalid pattern");
}
