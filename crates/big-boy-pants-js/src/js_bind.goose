import std;
import .js_syntax;

namespace js;

// Build a scope tree before resolving uses. A declaration shadows throughout
// its scope, including in functions that precede it in the source. The
// second pass propagates captures through every intervening closure.
fn open_scope(p: Tree&, parent: i64, owner: i64) -> i64 {
    let id = p.scopes.len; p.scopes.push(Scope { parent: parent, owner: owner }); return id;
}
fn local(p: Tree&, owner: i64) -> i64 {
    let slot = p.functions[owner].locals; p.functions[owner].locals += 1; return slot;
}
fn same_identifier(p: const Tree&, a: Token, b: Token) -> bool {
    if !a.escaped && !b.escaped { return text(p, a) == text(p, b); }
    var x: u16[>..] = []; var y: u16[>..] = [];
    return decode(x, text(p, a)) && decode(y, text(p, b)) && x[..] == y[..];
}
fn strict_word(s: const u8[:]) -> bool {
    return s == "let" || s == "yield" || s == "implements" || s == "interface" || s == "package" ||
        s == "private" || s == "protected" || s == "public" || s == "static";
}
fn strict_directive(p: const Tree&, body: i64) -> bool {
    var n = p.nodes[body].a;
    while n != 0 && p.nodes[n].kind == Kind.Expression {
        let literal = p.nodes[p.nodes[n].a];
        if literal.kind != Kind.Literal || literal.tok.kind != Lexeme.String || literal.flags & flag::Parenthesized != 0 { break; }
        let s = text(p, literal.tok);
        if s == "\"use strict\"" || s == "'use strict'" { return true; }
        n = p.nodes[n].next;
    }
    return false;
}
fn name_in(p: const Tree&, scope: i64, name: Token, private_name: bool = false) -> i64 {
    var i = p.scopes[scope].head;
    while i != 0 {
        let b = p.bindings[i];
        if b.eval_target == 0 && b.kind != BindingKind.Receiver && b.kind != BindingKind.Target && b.kind != BindingKind.Internal && b.kind != BindingKind.Home && (b.kind == BindingKind.Private) == private_name && same_identifier(p, name, b.name) { return i; }
        i = b.next;
    }
    return 0;
}
fn install_binding(p: Tree&, b: Binding) -> i64 {
    let i = p.bindings.len; p.bindings.push(b);
    let tail = p.scopes[b.scope].tail;
    if tail == 0 { p.scopes[b.scope].head = i; } else { p.bindings[tail].next = i; }
    p.scopes[b.scope].tail = i; return i;
}
fn bind_name(p: Tree&, scope: i64, n: i64, what: BindingKind, definition: i64, slot: i64 = -1, ready: i64 = 0) -> i64 {
    let owner = p.scopes[scope].owner; let f = p.functions[owner];
    let tok = p.nodes[n].tok; let s = text(p, tok);
    if what != BindingKind.Private && (keyword(s) || s == "__rt" || (f.strict && (s == "arguments" || s == "eval" || strict_word(s)))) {
        fail_at(p, tok, "Invalid binding identifier"); return 0;
    }
    p.nodes[n].scope = scope;
    let existing = name_in(p, scope, tok, what == BindingKind.Private);
    if existing != 0 {
        let prior = p.bindings[existing];
        let old_var = prior.kind == BindingKind.Var || prior.kind == BindingKind.Parameter || prior.kind == BindingKind.Function;
        if old_var && (what == BindingKind.Var || what == BindingKind.Function) {
            if prior.kind == BindingKind.Parameter { p.bindings[existing].reassigned = true; }
            if what == BindingKind.Function { p.bindings[existing].node = definition; p.bindings[existing].kind = what; }
        } else if prior.kind == BindingKind.Parameter && what == BindingKind.Parameter && !f.strict && f.simple && !f.arrow {
            p.bindings[existing].slot = slot;
        } else { fail_at(p, tok, str("Duplicate binding '", s, "'")); return 0; }
        p.nodes[n].binding = existing; return existing;
    }
    let root = scope == f.scope && p.nodes[f.node].kind == Kind.Script;
    let global = root && (p.mode == Mode.Script || (!f.strict && (what == BindingKind.Var || what == BindingKind.Function) && p.mode == Mode.IndirectEval));
    let place = if global || what == BindingKind.Self { -1 } else if slot >= 0 { slot } else { local(p, owner) };
    let fixed = what == BindingKind.Const || what == BindingKind.Self;
    let id = install_binding(p, Binding { kind: what, name: tok, scope: scope, owner: owner, slot: place, node: definition, global: global, fixed: fixed, ready: ready });
    p.nodes[n].binding = id; return id;
}
recursive fn bind_pattern(p: Tree&, scope: i64, n: i64, what: BindingKind, definition: i64, slot: i64 = -1, ready: i64 = 0) {
    if n == 0 || p.message.len != 0 { return; }
    let x = p.nodes[n]; p.nodes[n].scope = scope;
    if x.kind == Kind.Name { bind_name(p, scope, n, what, definition, slot, ready); return; }
    if x.kind == Kind.Assignment && text(p, x.tok) == "=" {
        bind_pattern(p, scope, x.a, what, definition, -1, ready); walk(p, x.b, scope); return;
    }
    if x.kind == Kind.Property {
        if x.flags & flag::Computed != 0 { walk(p, x.a, scope); }
        bind_pattern(p, scope, x.b, what, definition, -1, ready); return;
    }
    if x.kind == Kind.Spread {
        if x.next != 0 || p.nodes[x.a].kind == Kind.Assignment { fail_at(p, x.tok, "Invalid rest binding"); return; }
        bind_pattern(p, scope, x.a, what, definition, -1, ready); return;
    }
    if x.kind == Kind.Array || x.kind == Kind.Object {
        var part = x.a;
        while part != 0 { bind_pattern(p, scope, part, what, definition, -1, ready); part = p.nodes[part].next; }
        return;
    }
    if x.kind != Kind.Hole { fail_at(p, x.tok, "Invalid binding pattern"); }
}
recursive fn walk_list(p: Tree&, n: i64, scope: i64) {
    var item = n;
    while item != 0 && p.message.len == 0 { walk(p, item, scope); item = p.nodes[item].next; }
}
recursive fn enter_function(p: Tree&, n: i64, outer: i64, name: Token = Token {}) {
    if p.functions.len >= 65536 { fail_at(p, p.nodes[n].tok, "Too many functions", true); return; }
    let x = p.nodes[n]; let id = p.functions.len; let script = x.kind == Kind.Script;
    let parent = if outer == 0 { -1 } else { p.scopes[outer].owner };
    let body = if script { n } else { x.c };
    let directive = x.flags & flag::ExpressionBody == 0 && strict_directive(p, body);
    let strict = directive || x.flags & flag::Strict != 0 || (if parent < 0 { p.inherited_strict } else { p.functions[parent].strict });
    let arrow = x.flags & flag::Arrow != 0;
    var title = name;
    if !script && x.a != 0 { title = p.nodes[x.a].tok; }
    let scope = open_scope(p, outer, id);
    p.functions.push(Function { node: n, parent: parent, scope: scope, body: body, strict: strict, arrow: arrow, name: title });
    p.nodes[n].ref_slot = id;
    if script {
        p.nodes[n].scope = scope; p.functions[id].result = local(p, id); walk_list(p, x.a, scope); return;
    }
    if x.a != 0 && x.flags & flag::Declaration == 0 && !(p.mode == Mode.DynamicFunction && parent < 0) {
        // Named function expressions have a private immutable name outside
        // the parameter scope. A parameter may shadow it.
        let self_scope = open_scope(p, outer, id); p.scopes[scope].parent = self_scope;
        let i = bind_name(p, self_scope, x.a, BindingKind.Self, n); p.functions[id].self_name = i;
    }
    var param = x.b; var simple = true; var length: i64 = 0; var short = false; var count: i64 = 0;
    while param != 0 {
        let kind = p.nodes[param].kind;
        if kind != Kind.Name { simple = false; }
        if kind == Kind.Assignment || kind == Kind.Spread { short = true; }
        if !short { length += 1; }
        if kind != Kind.Spread { count += 1; }
        param = p.nodes[param].next;
    }
    if !simple && directive { fail_at(p, x.tok, "Illegal use strict directive with non-simple parameters"); return; }
    p.functions[id].simple = simple; p.functions[id].length = length;
    p.functions[id].params = count; p.functions[id].locals = count;
    param = x.b; var pos: i64 = 0;
    while param != 0 {
        bind_pattern(p, scope, param, BindingKind.Parameter, param, if simple { pos } else { -1 }, if simple { 0 } else { p.nodes[param].end });
        pos += 1; param = p.nodes[param].next;
    }
    if x.flags & flag::ExpressionBody != 0 { walk(p, body, scope); }
    else { p.nodes[body].scope = scope; walk_list(p, p.nodes[body].a, scope); }
}
// Each node that denotes an identifier is marked here. Labels, non-computed
// property names and declarations never enter the reference pass.
recursive fn walk(p: Tree&, n: i64, enclosing: i64) {
    if n == 0 || !enter(p) { return; }
    let x = p.nodes[n]; let owner = p.scopes[enclosing].owner;
    var scope = enclosing;
    if x.kind == Kind.Block || x.kind == Kind.For || x.kind == Kind.ForEach || x.kind == Kind.Switch || x.kind == Kind.Catch || x.kind == Kind.Class {
        scope = open_scope(p, enclosing, owner);
    }
    p.nodes[n].scope = scope;
    match x.kind {
        Name, This, NewTarget => { p.nodes[n].flags |= flag::Reference; },
        With => {
            if p.functions[owner].strict { fail_at(p, x.tok, "with is not allowed in strict mode"); }
            walk(p, x.a, enclosing);
            let body = open_scope(p, enclosing, owner);
            let environment = internal_binding(p, body, false);
            p.scopes[body].environment = environment;
            p.nodes[n].scope = body; p.nodes[n].binding = environment;
            walk(p, x.b, body);
        },
        Declaration => {
            let s = text(p, x.tok); let k = if s == "const" { BindingKind.Const } else if s == "let" { BindingKind.Let } else { BindingKind.Var };
            let home = if k == BindingKind.Var { p.functions[owner].scope } else { scope };
            var part = x.a;
            while part != 0 {
                let item = p.nodes[part]; p.nodes[part].scope = scope;
                bind_pattern(p, home, item.a, k, part, -1, if k == BindingKind.Var { 0 } else { item.end });
                if k == BindingKind.Var && p.nodes[item.a].kind == Kind.Name && (scope != home || p.mode == Mode.DirectEval && owner == 0 && !p.functions[owner].strict) {
                    p.nodes[item.a].scope = scope; p.nodes[item.a].flags |= flag::Reference;
                }
                if item.b != 0 && (p.nodes[item.b].kind == Kind.Function || p.nodes[item.b].kind == Kind.Class) && p.nodes[item.a].kind == Kind.Name {
                    if p.nodes[item.b].kind == Kind.Class {
                        let inner = open_scope(p, scope, owner); p.nodes[item.b].scope = inner;
                        walk_class(p, item.b, inner, scope, p.nodes[item.a].tok);
                    } else { p.nodes[item.b].scope = scope; enter_function(p, item.b, scope, p.nodes[item.a].tok); }
                } else { walk(p, item.b, scope); }
                part = item.next;
            }
        },
        Function => {
            if x.flags & flag::Declaration != 0 { bind_name(p, scope, x.a, BindingKind.Function, n); }
            enter_function(p, n, scope);
        },
        Class => {
            walk_class(p, n, scope, enclosing);
        },
        Property, Field => {
            if x.flags & flag::Computed != 0 { walk(p, x.a, scope); }
            if x.flags & flag::Private != 0 { bind_name(p, scope, x.a, BindingKind.Private, n); }
            if x.b != 0 && p.nodes[x.b].kind == Kind.Function && x.flags & flag::Computed == 0 {
                p.nodes[x.b].scope = scope; enter_function(p, x.b, scope, p.nodes[x.a].tok);
            } else { walk(p, x.b, scope); }
        },
        Catch => { bind_pattern(p, scope, x.a, BindingKind.Catch, n); walk(p, x.b, scope); },
        Member => {
            walk(p, x.a, scope);
            if x.flags & (flag::Computed | flag::Private) != 0 { p.nodes[x.b].flags |= x.flags & flag::Private; walk(p, x.b, scope); }
        },
        Call, Construct, Switch, Case => {
            if x.kind == Kind.Call && p.nodes[x.a].kind == Kind.Super { p.nodes[x.a].flags |= flag::Constructor; }
            walk(p, x.a, if x.kind == Kind.Switch { enclosing } else { scope }); walk_list(p, x.b, scope);
        },
        Block, Array, Object, Template => { walk_list(p, x.a, scope); },
        Label => { walk(p, x.b, scope); },
        // Super needs the home object imported from a direct eval site.
        Super => {},
        Break, Continue, Literal, Empty, Debugger, Hole => {},
        ForEach => {
            if p.nodes[x.a].kind != Kind.Declaration { mark_written(p, x.a); }
            walk(p, x.a, scope); walk(p, x.b, scope); walk(p, x.c, scope);
        },
        Assignment, Update => { mark_written(p, x.a); walk(p, x.a, scope); walk(p, x.b, scope); },
        _ => { walk(p, x.a, scope); walk(p, x.b, scope); walk(p, x.c, scope); walk(p, x.d, scope); },
    }
    p.depth -= 1;
}

fn implicit(p: Tree&, id: i64, kind: BindingKind, tok: Token) -> i64 {
    let f = p.functions[id];
    let previous = if kind == BindingKind.Arguments { f.arguments } else if kind == BindingKind.Target { f.target } else { f.receiver };
    if previous != 0 { return previous; }
    let slot = if kind == BindingKind.Arguments { local(p, id) } else { -1 };
    let index = install_binding(p, Binding { kind: kind, name: tok, scope: f.scope, owner: id, slot: slot });
    if kind == BindingKind.Arguments { p.functions[id].arguments = index; }
    else if kind == BindingKind.Target { p.functions[id].target = index; }
    else { p.functions[id].receiver = index; }
    return index;
}
fn lookup(p: Tree&, n: i64) -> i64 {
    let x = p.nodes[n]; var scope = x.scope;
    let special = x.kind == Kind.This || x.kind == Kind.NewTarget;
    let args = x.kind == Kind.Name && spelling(p, n) == "arguments";
    while scope > 0 {
        let owner = p.scopes[scope].owner; let f = p.functions[owner];
        if !special {
            let index = name_in(p, scope, x.tok, x.flags & flag::Private != 0);
            if index != 0 { return index; }
            let env = p.scopes[scope].environment;
            if env != 0 && x.flags & flag::Private == 0 {
                p.nodes[n].flags |= flag::Dynamic;
                capture(p, p.scopes[x.scope].owner, env);
            }
        }
        if scope == f.scope && !f.arrow {
            if x.kind == Kind.This { return implicit(p, owner, BindingKind.Receiver, x.tok); }
            if p.nodes[f.node].kind != Kind.Script {
                if args { return implicit(p, owner, BindingKind.Arguments, x.tok); }
                if x.kind == Kind.NewTarget { return implicit(p, owner, BindingKind.Target, x.tok); }
            }
            if x.kind == Kind.NewTarget && f.target != 0 { return f.target; }
            if x.kind == Kind.NewTarget { fail_at(p, x.tok, "new.target outside a function"); return 0; }
        }
        scope = p.scopes[scope].parent;
    }
    if x.flags & flag::Private != 0 { fail_at(p, x.tok, "Unknown private name"); }
    return 0;
}
fn capture_slot(p: const Tree&, id: i64, binding: i64) -> i64 {
    var i = p.functions[id].first_capture;
    while i != 0 { let item = p.captures[i]; if item.binding == binding { return item.slot; } i = item.next; }
    return -1;
}
fn capture(p: Tree&, owner: i64, binding: i64) -> i64 {
    let b = p.bindings[binding];
    if b.global || owner == b.owner { return -1; }
    var id = owner; var result: i64 = -1;
    while id != b.owner && id >= 0 {
        let prev = capture_slot(p, id, binding);
        if prev >= 0 { if id == owner { return prev; } break; }
        let f = p.functions[id];
        if f.captures >= 65535 { fail_at(p, b.name, "Too many captures", true); return -1; }
        let index = p.captures.len;
        p.captures.push(Capture { binding: binding, slot: f.captures });
        if f.last_capture == 0 { p.functions[id].first_capture = index; } else { p.captures[f.last_capture].next = index; }
        p.functions[id].last_capture = index; p.functions[id].captures += 1;
        if id == owner { result = f.captures; }
        id = f.parent;
    }
    return result;
}
fn resolve_references(p: Tree&) {
    for i in 1..p.nodes.len {
        let x = p.nodes[i];
        if x.flags & flag::Reference == 0 { continue; }
        let owner = p.scopes[x.scope].owner;
        if x.kind == Kind.Name && x.flags & flag::Private == 0 {
            let name = text(p, x.tok);
            if keyword(name) || (p.functions[owner].strict && (strict_word(name) || (x.flags & flag::Written != 0 && (name == "eval" || name == "arguments")))) {
                fail_at(p, x.tok, "Invalid identifier"); return;
            }
        }
        let index = lookup(p, i); p.nodes[i].binding = index;
        if index == 0 { continue; }
        let b = p.bindings[index]; p.bindings[index].referenced = true;
        if x.flags & flag::Written != 0 { p.bindings[index].reassigned = true; }
        if b.global { continue; }
        // Mutated captured locals, hoisted references and bindings that
        // may be accessed in their TDZ need shared indirection. Ordinary
        // non-escaping parameters and initialized locals stay in slots.
        if b.owner != owner {
            if b.kind != BindingKind.External && b.kind != BindingKind.Receiver && b.kind != BindingKind.Target && b.kind != BindingKind.Self && b.kind != BindingKind.Private {
                // The first closure leaving the binding's frame captures
                // its value. A nested arrow can therefore require a cell
                // through an enclosing hoisted declaration.
                var child = owner;
                while p.functions[child].parent != b.owner && p.functions[child].parent >= 0 { child = p.functions[child].parent; }
                let boundary = p.nodes[p.functions[child].node];
                let parameter = b.kind == BindingKind.Parameter && p.functions[b.owner].simple;
                if !parameter && (!b.fixed || b.ready >= boundary.start || boundary.flags & flag::Declaration != 0) { p.bindings[index].cell = true; }
            }
            let slot = capture(p, owner, index); p.nodes[i].ref_slot = slot;
        }
        if b.ready > x.start || (x.flags & flag::Written != 0 && b.fixed && b.kind != BindingKind.Self) { p.bindings[index].cell = true; }
    }
    // Simple parameters already have their values when a closure can
    // first capture them. A later write anywhere in the tree, including
    // a var redeclaration, requires every capture to share a cell.
    // Mapped arguments and direct eval also force cells independently.
    for c in p.captures {
        if p.bindings[c.binding].reassigned && p.bindings[c.binding].kind == BindingKind.Parameter { p.bindings[c.binding].cell = true; }
    }
    for id in p.functions.len {
        let f = p.functions[id];
        if f.arguments == 0 || f.strict || !f.simple || f.arrow { continue; }
        p.functions[id].mapped = true;
        var i = p.scopes[f.scope].head;
        while i != 0 { let b = p.bindings[i]; if b.kind == BindingKind.Parameter { p.bindings[i].cell = true; } i = b.next; }
    }
}
fn build_scopes(p: Tree&) -> bool {
    p.scopes.push(Scope { parent: 0, owner: 0 });
    p.bindings.push(Binding { kind: BindingKind.Var, scope: 0, owner: 0 }); p.captures.push(Capture { binding: 0, slot: 0 });
    enter_function(p, p.root, 0);

    return p.message.len == 0;
}

// Class evaluation creates a new lexical environment every time. Its hidden
// slots never participate in name lookup or direct eval. Computed keys and
// private methods are evaluated once, then captured by the field initializer.
fn internal_binding(p: Tree&, scope: i64, cell: bool) -> i64 {
    let owner = p.scopes[scope].owner; let slot = local(p, owner);
    return install_binding(p, Binding { kind: BindingKind.Internal, scope: scope, owner: owner, slot: slot, cell: cell, fixed: true });
}
fn class_function(p: Tree&, x: Node, flags: i64) -> i64 {
    let body = add(p, Kind.Block, x.tok);
    return add(p, Kind.Function, x.tok, 0, 0, body, x.end, flag::Method | flag::Strict | flags);
}
fn bind_super(p: Tree&, n: i64, owner: i64) {
    let x = p.nodes[n]; var home = owner;
    while home >= 0 && p.functions[home].arrow { home = p.functions[home].parent; }
    if home < 0 { fail_at(p, x.tok, "super outside a method"); return; }
    let f = p.functions[home]; let flags = p.nodes[f.node].flags;
    if flags & flag::Method == 0 && f.home == 0 { fail_at(p, x.tok, "super outside a method"); return; }
    if f.home == 0 {
        let id = install_binding(p, Binding { kind: BindingKind.Home, scope: f.scope, owner: home });
        p.functions[home].home = id;
    }
    let current = p.functions[home].home; let receiver = implicit(p, home, BindingKind.Receiver, x.tok);
    p.nodes[n].binding = receiver; p.nodes[n].a = current;
    capture(p, owner, receiver); capture(p, owner, current);
    if x.flags & flag::Constructor != 0 {
        if flags & flag::Derived == 0 && !(p.nodes[f.node].kind == Kind.Script && f.fields != 0) { fail_at(p, x.tok, "super() outside a derived constructor"); return; }
        let target = implicit(p, home, BindingKind.Target, x.tok);
        p.nodes[n].b = target; capture(p, owner, target);
        let fields = f.fields;
        p.nodes[n].c = fields; capture(p, owner, fields);
    }
}
recursive fn walk_class(p: Tree&, n: i64, scope: i64, outer: i64, inferred: Token = Token {}) {
    let x = p.nodes[n]; var title = inferred;
    let fields = internal_binding(p, scope, true);
    if x.a != 0 {
        title = p.nodes[x.a].tok;
        if x.flags & flag::Declaration != 0 { bind_name(p, outer, x.a, BindingKind.Let, n, -1, x.end); }
        let name = add(p, Kind.Name, title);
        let inner = bind_name(p, scope, name, BindingKind.Const, n, -1, x.end);
        p.nodes[n].binding = inner; p.bindings[inner].cell = true;
    }
    walk(p, x.b, scope);
    var ctor: i64 = 0; var need_static = false; var item = x.c;
    while item != 0 && p.message.len == 0 {
        let e = p.nodes[item]; let key = p.nodes[e.a];
        if e.kind == Kind.StaticBlock { need_static = true; item = e.next; continue; }
        if e.flags & flag::Constructor != 0 {
            if ctor != 0 || e.flags & (flag::Generator | flag::Async | flag::Getter | flag::Setter) != 0 { fail_at(p, e.tok, "Invalid or duplicate class constructor"); return; }
            ctor = e.b;
        } else if e.flags & flag::Computed == 0 {
            let k = text(p, key.tok);
            if (e.flags & flag::Static != 0 && k == "prototype" && e.flags & flag::Private == 0) || (k == "constructor" && (e.flags & flag::Private != 0 || e.kind == Kind.Field)) {
                fail_at(p, key.tok, "Invalid class element name"); return;
            }
        }
        if e.flags & flag::Private != 0 {
            let previous = name_in(p, scope, key.tok, true);
            if previous != 0 {
                let old = p.nodes[p.bindings[previous].node];
                let both = flag::Getter | flag::Setter;
                if (e.flags ^ old.flags) & (both | flag::Static) != both || old.d != 0 {
                    fail_at(p, key.tok, "Duplicate private name"); return;
                }
                p.nodes[p.bindings[previous].node].d = item; p.nodes[e.a].binding = previous;
            } else { bind_name(p, scope, e.a, BindingKind.Private, item); }
        }
        if e.flags & flag::Static != 0 && (e.kind == Kind.Field || e.flags & flag::Private != 0) { need_static = true; }
        item = e.next;
    }
    if p.message.len != 0 { return; }
    if ctor == 0 {
        ctor = class_function(p, x, flag::Constructor | flag::DefaultConstructor | (if x.b != 0 { flag::Derived } else { 0 }));
    }
    p.nodes[n].d = ctor; p.nodes[ctor].scope = scope; p.nodes[ctor].binding = fields;
    enter_function(p, ctor, scope, title);
    if p.message.len != 0 { return; }
    let id = p.nodes[ctor].ref_slot;
    p.functions[id].fields = fields; p.functions[id].class_node = n; capture(p, id, fields);
    let initializer = class_function(p, x, flag::FieldInitializer);
    p.nodes[n].ref_slot = initializer; p.nodes[initializer].binding = fields;
    enter_function(p, initializer, scope);
    if p.message.len != 0 { return; }
    let instance = p.nodes[initializer].ref_slot; p.functions[instance].class_node = n;
    var statics: i64 = -1;
    if need_static {
        let static_fn = class_function(p, x, flag::FieldInitializer | flag::Static);
        p.nodes[initializer].next = static_fn; enter_function(p, static_fn, scope);
        if p.message.len != 0 { return; }
        statics = p.nodes[static_fn].ref_slot; p.functions[statics].class_node = n;
    }
    item = x.c;
    while item != 0 && p.message.len == 0 {
        let e = p.nodes[item]; let key = p.nodes[e.a];
        let holder = if e.flags & flag::Static != 0 || e.kind == Kind.StaticBlock { statics } else { instance };
        if e.kind == Kind.StaticBlock { walk(p, e.a, p.functions[holder].scope); item = e.next; continue; }
        if e.flags & flag::Computed != 0 { walk(p, e.a, scope); }
        if e.kind == Kind.Field || e.flags & flag::Private != 0 {
            if e.flags & flag::Private != 0 { capture(p, holder, key.binding); }
            if e.flags & flag::Computed != 0 || e.kind != Kind.Field {
                let slot = internal_binding(p, scope, false); p.nodes[item].ref_slot = slot; capture(p, holder, slot);
            }
        }
        if e.kind == Kind.Field { walk(p, e.b, p.functions[holder].scope); }
        else if e.b != ctor {
            p.nodes[e.b].scope = scope;
            enter_function(p, e.b, scope, if e.flags & flag::Computed == 0 { key.tok } else { Token {} });
        }
        item = e.next;
    }
}

recursive fn mark_written(p: Tree&, n: i64) {
    let x = p.nodes[n];
    if x.kind == Kind.Array || x.kind == Kind.Object {
        var i = x.a;
        while i != 0 { mark_written(p, i); i = p.nodes[i].next; }
    } else if x.kind == Kind.Property { mark_written(p, x.b); }
    else if x.kind == Kind.Spread || x.kind == Kind.Assignment { mark_written(p, x.a); }
    else { p.nodes[n].flags |= flag::Written; }
}
