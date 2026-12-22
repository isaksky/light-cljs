import std;
import .js_parser;
import .js_expr;

namespace js;

fn emit_declaration(p: Tree&, o: Output&, x: Node) {
    var i = x.a;
    while i != 0 {
        let item = p.nodes[i];
        if item.b != 0 || text(p, x.tok) != "var" {
            let target = p.nodes[item.a];
            if target.flags & flag::Dynamic != 0 {
                select_environment(p, o, target); value(p, o, item.b); store_selected(p, o, target, false);
            } else { value(p, o, item.b); pattern_store(p, o, item.a, true); }
        }
        i = item.next;
    }
}
fn reset_result(p: const Tree&, o: Output&) {
    let slot = p.functions[o.id].result;
    if slot >= 0 { emit(o, opcode::Undefined); emit(o, opcode::SetLocal, slot); }
}
fn control(o: Output&, looping: bool, selection: bool, label: Token) {
    o.controls.push(Control { loop_body: looping, switch_body: selection, label: label, handlers: o.handlers.len });
}
fn end_control(o: Output&, next: i64 = -1) {
    let level = o.controls.len - 1; o.controls.pop();
    var kept: i64 = 0;
    for j in 0..o.jumps.len {
        let item = o.jumps[j];
        if item.level == level { patch(o, item.instruction, if item.continuing { next } else { o.pc }); }
        else { o.jumps[kept] = item; kept += 1; }
    }
    o.jumps.resize(kept);
}
fn exit_control(p: Tree&, o: Output&, x: Node) {
    let cont = x.kind == Kind.Continue;
    var level = o.controls.len;
    while level > 0 {
        level -= 1; let c = o.controls[level];
        if x.a != 0 {
            if !same_identifier(p, c.label, p.nodes[x.a].tok) { continue; }
            if cont && !c.loop_body { break; }
        } else if !c.loop_body && (cont || !c.switch_body) { continue; }
        var h = o.handlers.len;
        let keep = c.handlers + (if cont && c.iterator { 1 } else { 0 });
        while h > keep {
            h -= 1; let op = match o.handlers[h] { Catch => opcode::PopCatch, Finally => opcode::CallFinally, Pending => opcode::DropCompletion };
            emit(o, op);
        }
        let j = emit(o, opcode::Jump);
        o.jumps.push(Jump { instruction: j, level: level, continuing: cont }); return;
    }
    fail_at(p, x.tok, "Invalid break or continue target");
}
fn iteration_bindings(p: const Tree&, o: Output&, scope: i64) {
    var i = p.scopes[scope].head;
    while i != 0 {
        let b = p.bindings[i];
        if b.cell && b.kind == BindingKind.Let {
            emit(o, opcode::NewCell); emit(o, opcode::Dup); emit(o, opcode::GetLocal, b.slot);
            emit(o, opcode::CellGet); emit(o, opcode::CellInit); emit(o, opcode::SetLocal, b.slot);
        }
        i = b.next;
    }
}
recursive fn statements(p: Tree&, o: Output&, first: i64) {
    var i = first;
    while i != 0 && p.message.len == 0 { emit_statement(p, o, i); i = p.nodes[i].next; }
}
recursive fn loop_statement(p: Tree&, o: Output&, x: Node, label: Token) {
    reset_result(p, o); control(o, true, false, label);
    if x.kind == Kind.For {
        init_scope(p, o, x.scope);
        if x.a != 0 {
            if p.nodes[x.a].kind == Kind.Declaration { emit_declaration(p, o, p.nodes[x.a]); }
            else { value(p, o, x.a); emit(o, opcode::Pop); }
        }
        iteration_bindings(p, o, x.scope);
    }
    let start = o.pc; var finish: i64 = -1;
    if x.kind == Kind.While || (x.kind == Kind.For && x.b != 0) {
        value(p, o, if x.kind == Kind.For { x.b } else { x.a }); finish = emit(o, opcode::JumpIfFalse);
    }
    emit_statement(p, o, if x.kind == Kind.For { x.d } else { x.b });
    let next = o.pc;
    if x.kind == Kind.DoWhile { value(p, o, x.a); finish = emit(o, opcode::JumpIfFalse); }
    if x.kind == Kind.For {
        iteration_bindings(p, o, x.scope);
        if x.c != 0 { value(p, o, x.c); emit(o, opcode::Pop); }
    }
    emit(o, opcode::Jump, start); patch(o, finish); end_control(o, next);
}
recursive fn each_statement(p: Tree&, o: Output&, x: Node, label: Token) {
    let of_loop = x.flags & flag::Of != 0;
    reset_result(p, o); control(o, true, false, label);
    init_scope(p, o, x.scope);
    value(p, o, x.b);
    var it = Iterator { object: 0, next: 0, result: 0, asynchronous: false };
    var close: i64 = -1;
    var start: i64 = 0; var finish: i64 = -1;
    if of_loop {
        it = iterator(o, x.flags & flag::Async != 0); start = o.pc; finish = step(o, it);
        // Acquisition, next(), done and value can all throw without closing.
        // Only the binding and body are inside the protected region.
        emit(o, opcode::SetLocal, it.result);
        close = emit(o, opcode::PushFinally); o.handlers.push(Handler.Finally);
        o.controls[o.controls.len - 1].iterator = true;
        emit(o, opcode::GetLocal, it.result);
    } else {
        let keys = temp(o); emit(o, opcode::ForInStart); emit(o, opcode::SetLocal, keys);
        start = o.pc; emit(o, opcode::GetLocal, keys); emit(o, opcode::ForInNext); finish = emit(o, opcode::JumpIfFalse);
    }
    init_scope(p, o, x.scope); let init = p.nodes[x.a];
    if init.kind == Kind.Declaration {
        let decl = p.nodes[init.a];
        if decl.next != 0 || decl.b != 0 { fail_at(p, init.tok, "Invalid loop declaration"); return; }
        pattern_store(p, o, decl.a, true);
    } else { pattern_store(p, o, x.a, false); }
    emit_statement(p, o, x.c);
    let next = o.pc;
    if of_loop {
        o.handlers.pop();
        // Falling through and continuing this loop both leave the handler
        // normally. A break or outer continue runs its cleanup first.
        emit(o, opcode::PopFinally); emit(o, opcode::EndFinally);
    }
    emit(o, opcode::Jump, start);
    if of_loop {
        patch(o, close); close_pending(o, it); emit(o, opcode::EndFinally);
    }
    patch(o, finish);
    if !of_loop { emit(o, opcode::Pop); }
    end_control(o, next);
}
recursive fn select_statement(p: Tree&, o: Output&, x: Node, label: Token) {
    reset_result(p, o); control(o, false, true, label); value(p, o, x.a);
    let slot = temp(o); emit(o, opcode::SetLocal, slot); init_scope(p, o, x.scope);
    // Emit tests in source order. Only once no case matched do we jump
    // to default, which may itself fall through to later clauses.
    var i = x.b;
    while i != 0 {
        let clause = p.nodes[i]; var target: i64 = -1;
        if clause.a != 0 {
            emit(o, opcode::GetLocal, slot); value(p, o, clause.a);
            emit(o, opcode::StrictEq); emit(o, opcode::Not); target = emit(o, opcode::JumpIfFalse);
        }
        p.nodes[i].ref_slot = target; i = clause.next;
    }
    let other = emit(o, opcode::Jump); var fallback = false; i = x.b;
    while i != 0 { let branch = p.nodes[i].ref_slot;
        let clause = p.nodes[i];
        if branch < 0 { patch(o, other); fallback = true; } else { patch(o, branch); }
        statements(p, o, clause.b); i = clause.next;
    }
    if !fallback { patch(o, other); } end_control(o);
}
recursive fn protect(p: Tree&, o: Output&, x: Node) {
    reset_result(p, o); var cleanup: i64 = -1; var handler: i64 = -1;
    if x.c != 0 { cleanup = emit(o, opcode::PushFinally); o.handlers.push(Handler.Finally); }
    if x.b != 0 { handler = emit(o, opcode::PushCatch); o.handlers.push(Handler.Catch); }
    emit_statement(p, o, x.a);
    if x.b != 0 {
        o.handlers.pop(); emit(o, opcode::PopCatch); let end = emit(o, opcode::Jump); patch(o, handler);
        reset_result(p, o); let clause = p.nodes[x.b]; init_scope(p, o, clause.scope);
        pattern_store(p, o, clause.a, true); emit_statement(p, o, clause.b); patch(o, end);
    }
    if x.c != 0 {
        emit(o, opcode::PopFinally); patch(o, cleanup);
        o.handlers[o.handlers.len - 1] = Handler.Pending;
        let result = p.functions[o.id].result; var saved: i64 = -1;
        if result >= 0 { saved = temp(o); emit(o, opcode::GetLocal, result); emit(o, opcode::SetLocal, saved); reset_result(p, o); }
        emit_statement(p, o, x.c);
        if saved >= 0 { emit(o, opcode::GetLocal, saved); emit(o, opcode::SetLocal, result); }
        o.handlers.pop(); emit(o, opcode::EndFinally);
    }
}
recursive fn emit_statement(p: Tree&, o: Output&, n: i64, label: Token = Token {}) {
    if n == 0 || p.message.len != 0 { return; }
    let x = p.nodes[n]; let token = o.token; o.token = x.tok;
    let labelled = label.end > label.start && x.kind != Kind.While && x.kind != Kind.DoWhile && x.kind != Kind.For && x.kind != Kind.ForEach && x.kind != Kind.Switch;
    if labelled { control(o, false, false, label); }
    match x.kind {
        Empty, Function, Debugger => {},
        Expression => {
            value(p, o, x.a); let result = p.functions[o.id].result;
            if result >= 0 { emit(o, opcode::SetLocal, result); } else { emit(o, opcode::Pop); }
        },
        Block => { init_scope(p, o, x.scope); statements(p, o, x.a); },
        With => {
            reset_result(p, o); value(p, o, x.a); emit(o, opcode::ToObject);
            let slot = p.bindings[x.binding].slot;
            emit(o, opcode::SetLocal, slot);
            emit_statement(p, o, x.b);
            emit(o, opcode::Undefined); emit(o, opcode::SetLocal, slot);
        },
        Return, Throw => {
            value(p, o, x.a);
            if x.kind == Kind.Return && x.a != 0 &&
                p.nodes[p.functions[o.id].node].flags & (flag::Async | flag::Generator) == (flag::Async | flag::Generator) { emit(o, opcode::Await); }
            emit(o, if x.kind == Kind.Return { opcode::Return } else { opcode::Throw });
        },
        Declaration => { emit_declaration(p, o, x); },
        Class => {
            class_value(p, o, x); let name = p.nodes[x.a]; store_name(p, o, name.tok, name.binding, true, false);
        },
        If => {
            reset_result(p, o); value(p, o, x.a); let alt = emit(o, opcode::JumpIfFalse);
            emit_statement(p, o, x.b);
            if x.c == 0 { patch(o, alt); }
            else { let end = emit(o, opcode::Jump); patch(o, alt); emit_statement(p, o, x.c); patch(o, end); }
        },
        While, DoWhile, For => { loop_statement(p, o, x, label); },
        ForEach => { each_statement(p, o, x, label); },
        Label => { emit_statement(p, o, x.b, p.nodes[x.a].tok); },
        Break, Continue => { exit_control(p, o, x); },
        Switch => { select_statement(p, o, x, label); },
        Try => { protect(p, o, x); },
        _ => { fail_at(p, x.tok, str("Unsupported JavaScript statement ", x.kind), true); },
    }
    if labelled { end_control(o); }
    o.token = token;
}
fn lower_function(p: Tree&, o: Output&, id: i64) {
    begin_function(p, o, id);
    let f = p.functions[id]; let x = p.nodes[f.node];
    let gen = x.flags & flag::Generator != 0; let asynchronous = x.flags & flag::Async != 0;
    if asynchronous { emit(o, if gen { opcode::AsyncGeneratorStart } else { opcode::AsyncStart }); }
    else if gen { emit(o, opcode::GeneratorStart); }
    if x.flags & flag::Constructor != 0 {
        if x.flags & flag::Derived == 0 {
            emit(o, opcode::GetRawThis); initialize_instance(p, o, f.fields);
        } else if x.flags & flag::DefaultConstructor != 0 {
            emit(o, opcode::GetRawThis); emit(o, opcode::CurrentFunction); emit(o, opcode::GetSuperConstructor);
            emit(o, opcode::GetNewTarget); emit(o, opcode::ForwardArguments); emit(o, opcode::ConstructSuperSpread);
            emit(o, opcode::BindThis); initialize_instance(p, o, f.fields);
        }
    }
    init_scope(p, o, f.scope);
    if x.flags & flag::FieldInitializer != 0 { init_class_elements(p, o, f, x.flags); }
    if !f.simple {
        var i = x.b; var slot: i64 = 0;
        while i != 0 {
            emit(o, if p.nodes[i].kind == Kind.Spread { opcode::Rest } else { opcode::GetLocal }, slot);
            pattern_store(p, o, i, true); i = p.nodes[i].next; slot += 1;
        }
    }
    if gen { emit(o, opcode::GeneratorInitialYield); }
    if x.flags & flag::ExpressionBody != 0 { value(p, o, f.body); }
    else {
        statements(p, o, p.nodes[f.body].a);
        if f.result >= 0 { emit(o, opcode::GetLocal, f.result); } else { emit(o, opcode::Undefined); }
    }
    emit(o, opcode::Return); finish_function(p, o);
}
fn lower(p: Tree&, out: u8[>..]&) -> bool {
    var o = Output {};
    for id in p.functions.len {
        lower_function(p, o, id);
        if p.message.len != 0 { return false; }
    }
    write_image(out, p, o); return true;
}
fn compile(p: Tree&, source: const u8[:], out: u8[>..]&) -> bool {
    if p.mode == Mode.DirectEval {
        if p.site.len < 8 || p.site[..4] != "GSE1" { fail_at(p, Token {}, "Unknown direct eval site", true); return false; }
        p.inherited_strict = program::word(p.site, 4) != 0;
    }
    if !parse(p, source) { return false; }
    if p.mode == Mode.DynamicFunction {
        let first = p.nodes[p.root].a; let f = p.nodes[first];
        // The constructor inserted the closing ')' and opening brace.
        // Their recorded boundary prevents a parameter string from
        // supplying a body, even if the concatenation is valid script.
        if f.kind != Kind.Function || f.next != 0 || p.nodes[f.c].tok.start != p.parameter_end + 1 {
            fail_at(p, f.tok, "Invalid function parameters"); return false;
        }
        p.nodes[first].flags &= ~flag::Declaration; p.root = first;
    }
    return bind(p) && lower(p, out);
}
fn compile_runtime(out: u8[>..]&, units: const u16[:], mode: Mode, strict: bool, parameter_units: i64, site: const u8[:]) -> bool, bool {
    var p = Tree { mode: mode, inherited_strict: strict }; p.site.append(site);
    var bytes: u8[>..] = [];
    if mode == Mode.DynamicFunction {
        if parameter_units > units.len || parameter_units < 1 { out.append("Invalid parameter boundary"); return false, false; }
        encode_source(bytes, units[..parameter_units]); p.parameter_end = bytes.len;
        encode_source(bytes, units[parameter_units..]);
    } else { encode_source(bytes, units); }
    if !compile(p, bytes, out) { out.clear(); out.append(p.message); return false, p.refused; }
    return true, false;
}

// Both static and instance initializers are ordinary methods with their
// own receiver. Install private methods before any field can observe them.
recursive fn init_class_elements(p: Tree&, o: Output&, f: Function, flags: i64) {
    for pass in 2 {
        var i = p.nodes[f.class_node].c;
        while i != 0 && p.message.len == 0 {
            let e = p.nodes[i]; i = e.next;
            if e.kind == Kind.StaticBlock {
                if pass != 0 && flags & flag::Static != 0 { emit_statement(p, o, e.a); }
                continue;
            }
            if e.flags & flag::Static != flags & flag::Static { continue; }
            let field = e.kind == Kind.Field;
            if (pass == 0 && (field || e.flags & flag::Private == 0)) || (pass != 0 && !field) { continue; }
            let key = p.nodes[e.a];
            emit(o, opcode::GetRawThis);
            if e.flags & flag::Private != 0 {
                place(p, o, key.binding);
                if field { value(p, o, e.b); emit(o, opcode::DefinePrivateField); }
                else {
                    place(p, o, e.ref_slot);
                    emit(o, if e.flags & flag::Getter != 0 { opcode::DefinePrivateGetter } else if e.flags & flag::Setter != 0 { opcode::DefinePrivateSetter } else { opcode::DefinePrivateMethod });
                }
            } else {
                if e.flags & flag::Computed != 0 { place(p, o, e.ref_slot); }
                else { name_op(p, o, opcode::Const, key.tok); }
                value(p, o, e.b);
                emit(o, opcode::DefineElem);
            }
            emit(o, opcode::Pop);
        }
    }
}
