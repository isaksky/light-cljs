import std;
import .js_image;
import .js_bind;
import .program;

namespace js;

// Direct eval has two parts. The image's checked source rows tell the VM
// exactly which values to capture. This private record gives their names
// and lexical roles to the next compiler invocation. It contains no values.
let site_flag::Fixed = 512;
let site_flag::Escaped = 1024;
let site_flag::Direct = 1 << 24;
// Number of object environments preceding a lexical binding. The source
// table remains in canonical role order, independent of lexical nesting.
let site_flag::LevelShift = 11;
let site_flag::LevelMask = 1023 << site_flag::LevelShift;
let site_flag::Variables = 1 << 21;
let site_flag::Lexical = 1 << 22;
let site_flag::Private = 1 << 23;
fn external_token(p: Tree&, name: const u8[:], escaped: bool = false) -> Token {
    let start = p.external.len; p.external.append(name);
    return Token { kind: Lexeme.Identifier, start: start, end: p.external.len, escaped: escaped, external: true };
}
fn import_site(p: Tree&) -> bool {
    let scope = open_scope(p, 0, 0); p.scopes[p.functions[0].scope].parent = scope;
    var scopes: i64[>..] = []; scopes.push(scope);
    var at:     i64      = 8; var receiver = false;
    while at < p.site.len {
        if at > p.site.len - 8 { return false; }
        let flags = program::word(p.site, at); let size = program::word(p.site, at + 4); at += 8;
        if size > p.site.len - at || flags & ~(255 | eval_role::Cell | site_flag::Fixed | site_flag::Escaped | site_flag::LevelMask | site_flag::Variables | site_flag::Lexical | site_flag::Private) != 0 { return false; }
        let role = flags & 255; var kind = BindingKind.External;
        let level = (flags & site_flag::LevelMask) >> site_flag::LevelShift;
        while scopes.len <= level {
            let outer = open_scope(p, 0, 0); p.scopes[scopes[scopes.len - 1]].parent = outer;
            scopes.push(outer);
        }
        let home = scopes[level];
        if role == eval_role::Receiver { kind = BindingKind.Receiver; receiver = true; }
        else if role == eval_role::NewTarget { kind = BindingKind.Target; }
        else if role == eval_role::SuperHome { kind = BindingKind.Home; }
        else if role == eval_role::SuperFields { kind = BindingKind.Internal; }
        else if role == eval_role::Environment {
            if p.scopes[home].environment != 0 || flags & eval_role::Cell != 0 { return false; }
            kind = BindingKind.Internal;
        }
        else if role != eval_role::Binding || size == 0 { return false; }
        if flags & site_flag::Private != 0 {
            if role != eval_role::Binding { return false; }
            kind = BindingKind.Private;
        }
        let start = p.external.len; p.external.append(p.site[at..(at + size)]); at += size;
        let name = Token { kind: Lexeme.Identifier, start: start, end: p.external.len, escaped: flags & site_flag::Escaped != 0, external: true };
        let index = install_binding(p, Binding { kind: kind, name: name, scope: home, owner: -1, fixed: flags & site_flag::Fixed != 0, cell: flags & eval_role::Cell != 0 });
        if role == eval_role::Environment {
            p.scopes[home].environment = index;
            p.scopes[home].variables = flags & site_flag::Variables != 0;
        }
        p.bindings[index].lexical = flags & site_flag::Lexical != 0;
        if role == eval_role::Receiver { p.functions[0].receiver = index; }
        if role == eval_role::NewTarget { p.functions[0].target = index; }
        if role == eval_role::SuperHome { p.functions[0].home = index; }
        if role == eval_role::SuperFields { p.functions[0].fields = index; }
        capture(p, 0, index);
    }
    return receiver;
}
fn prepare_site(p: Tree&, n: i64) {
    let x = p.nodes[n]; let owner = p.scopes[x.scope].owner;
    var home = owner;
    while p.functions[home].arrow && p.functions[home].parent >= 0 { home = p.functions[home].parent; }
    let target_node = p.nodes[p.functions[home].node];
    let script = target_node.kind == Kind.Script;
    if target_node.flags & flag::Method != 0 && p.functions[home].home == 0 {
        let id = install_binding(p, Binding { kind: BindingKind.Home, scope: p.functions[home].scope, owner: home });
        p.functions[home].home = id;
    }
    let current = p.functions[home];
    if current.home != 0 { capture(p, owner, current.home); }
    if (script || target_node.flags & flag::Derived != 0) && current.fields != 0 { capture(p, owner, current.fields); }
    let variable_scope = p.functions[owner].scope;
    if !p.functions[owner].strict && p.nodes[p.functions[owner].node].kind != Kind.Script &&
        p.scopes[variable_scope].environment == 0 {
        let env = internal_binding(p, variable_scope, false);
        p.scopes[variable_scope].environment = env;
        p.scopes[variable_scope].variables = true;
    }
    let receiver = implicit(p, home, BindingKind.Receiver, Token {}); capture(p, owner, receiver);
    if !script || p.functions[home].target != 0 {
        let target = implicit(p, home, BindingKind.Target, Token {}); capture(p, owner, target);
    }
    if !script && p.functions[home].arguments == 0 {
        let args = external_token(p, "arguments");
        if name_in(p, p.functions[home].scope, args) == 0 { implicit(p, home, BindingKind.Arguments, args); }
    }
    var scope = x.scope;
    while scope > 0 {
        if p.scopes[scope].environment != 0 { capture(p, owner, p.scopes[scope].environment); }
        var i = p.scopes[scope].head;
        while i != 0 {
            let b = p.bindings[i];
            if b.eval_target == 0 && !b.global && b.kind != BindingKind.Receiver && b.kind != BindingKind.Target && b.kind != BindingKind.Internal && b.kind != BindingKind.Home {
                if b.slot >= 0 && b.kind != BindingKind.Private { p.bindings[i].cell = true; }
                capture(p, owner, i);
            }
            i = b.next;
        }
        scope = p.scopes[scope].parent;
    }
}
fn site_source(p: Tree&, o: Output&, index: i64, role: i64, level: i64 = 0) {
    let b = p.bindings[index]; var kind: i64 = eval_source::Local; var slot: i64 = 0;
    if b.owner != o.id { kind = eval_source::Capture; slot = capture_slot(p, o.id, index); }
    else if b.kind == BindingKind.Self || b.kind == BindingKind.Home { kind = eval_source::CurrentFunction; }
    else if b.kind == BindingKind.Target { kind = eval_source::NewTarget; }
    else if b.kind == BindingKind.Receiver {
        kind = if p.nodes[p.functions[o.id].node].kind == Kind.Script { eval_source::GlobalObject } else { eval_source::This };
    } else { slot = b.slot; }
    if slot < 0 { fail_at(p, o.token, "Invalid direct eval capture", true); return; }
    var flags = role; if b.cell { flags |= eval_role::Cell; }
    o.sources.push(kind as u32); o.sources.push(slot as u32); o.sources.push(flags as u32);
    if level > 1023 { fail_at(p, o.token, "Too many nested object environments", true); return; }
    flags |= level << site_flag::LevelShift;
    if role == eval_role::Environment && p.scopes[b.scope].variables { flags |= site_flag::Variables; }
    if b.lexical || b.kind == BindingKind.Let || b.kind == BindingKind.Const { flags |= site_flag::Lexical; }
    if b.kind == BindingKind.Private { flags |= site_flag::Private; }
    if b.fixed { flags |= site_flag::Fixed; } if b.name.escaped { flags |= site_flag::Escaped; }
    let name = text(p, b.name); write_word(o.records, flags); write_word(o.records, name.len); o.records.append(name);
}
fn record_site(p: Tree&, o: Output&, scope: i64, instruction: i64) {
    if instruction < 0 { return; }
    let first = o.sources.len / 3; let record = o.records.len;
    o.records.append("GSE1"); write_word(o.records, if o.strict { 1 } else { 0 });
    var s = scope; var names: i64[>..] = [];
    var environments: i64[>..] = [];
    while s > 0 {
        var i = p.scopes[s].head;
        while i != 0 {
            let b = p.bindings[i];
            if b.eval_target == 0 && b.kind != BindingKind.Receiver && b.kind != BindingKind.Target && b.kind != BindingKind.Internal && b.kind != BindingKind.Home {
                var hidden = false;
                for prev in names { if (b.kind == BindingKind.Private) == (p.bindings[prev].kind == BindingKind.Private) && same_identifier(p, b.name, p.bindings[prev].name) { hidden = true; break; } }
                if !hidden { names.push(i); if !b.global { site_source(p, o, i, eval_role::Binding, environments.len); } }
            }
            i = b.next;
        }
        if p.scopes[s].environment != 0 { environments.push(p.scopes[s].environment); }
        s = p.scopes[s].parent;
    }
    var owner = o.id;
    while p.functions[owner].arrow && p.functions[owner].parent >= 0 { owner = p.functions[owner].parent; }
    let f = p.functions[owner]; site_source(p, o, f.receiver, eval_role::Receiver);
    if f.target != 0 { site_source(p, o, f.target, eval_role::NewTarget); }
    for env, i in environments { site_source(p, o, env, eval_role::Environment, i); }
    if f.home != 0 { site_source(p, o, f.home, eval_role::SuperHome); }
    if f.fields != 0 && (p.nodes[f.node].kind == Kind.Script || p.nodes[f.node].flags & flag::Derived != 0) { site_source(p, o, f.fields, eval_role::SuperFields); }
    for v in [instruction, first, o.sources.len / 3 - first, record, o.records.len - record] { o.sites.push(v as u32); }
    o.ops[instruction].descriptor |= site_flag::Direct;
}
// Non-strict eval shares the caller's variable environment. Its lexical
// declarations stay local. Resolve declarations separately from ordinary
// references so a with object can affect an initializer but cannot acquire
// the declaration. The hidden environment is captured by nested closures.
fn eval_declarations(p: Tree&) {
    let script = p.functions[0];
    if script.strict { return; }
    var i = p.scopes[script.scope].head;
    while i != 0 {
        let b = p.bindings[i];
        if b.kind == BindingKind.Var || b.kind == BindingKind.Function {
            var scope = p.scopes[script.scope].parent;
            var target: i64 = 0;
            while scope != 0 {
                let prior = name_in(p, scope, b.name);
                if prior != 0 && p.bindings[prior].lexical {
                    fail_at(p, b.name, "Eval declaration conflicts with lexical binding"); return;
                }
                if p.scopes[scope].variables {
                    target = if prior != 0 { prior } else { p.scopes[scope].environment };
                    break;
                }
                scope = p.scopes[scope].parent;
            }
            if target == 0 { p.bindings[i].global = true; }
            else { p.bindings[i].eval_target = target; }
        }
        i = b.next;
    }
}
fn bind(p: Tree&) -> bool {
    if !build_scopes(p) { return false; }
    if p.mode == Mode.DirectEval {
        if !import_site(p) { fail_at(p, Token {}, "Malformed direct eval site", true); return false; }
        eval_declarations(p);
    }
    for n in 1..p.nodes.len {
        let x = p.nodes[n];
        if x.kind == Kind.Super && x.scope != 0 { bind_super(p, n, p.scopes[x.scope].owner); }
        if x.kind == Kind.Call && x.flags & flag::Optional == 0 && p.nodes[x.a].kind == Kind.Name && spelling(p, x.a) == "eval" { prepare_site(p, n); }
    }
    resolve_references(p); return p.message.len == 0;
}
