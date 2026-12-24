// Emitted from crates/big-boy-pants-js/src/js_eval.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub const site_flag__Fixed: i64 = 512i64;
pub const site_flag__Escaped: i64 = 1024i64;
pub const site_flag__Direct: i64 = 16777216i64;
pub const site_flag__LevelShift: i64 = 11i64;
pub const site_flag__LevelMask: i64 = 2095104i64;
pub const site_flag__Variables: i64 = 2097152i64;
pub const site_flag__Lexical: i64 = 4194304i64;
pub const site_flag__Private: i64 = 8388608i64;

pub fn bind(p: &mut crate::js_syntax::Tree) -> bool {
    if !(crate::js_bind::build_scopes(p)) {
        return false;
    }
    if (p.mode == crate::js_syntax::Mode::DirectEval) {
        if !(import_site(p)) {
            { let _a0 = crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }; crate::js_syntax::fail_at(p, _a0, b"Malformed direct eval site" as &[u8], true) };
            return false;
        }
        eval_declarations(p);
    }
    for n in (1i64)..(((p.nodes).len() as i64)) {
        let mut x: crate::js_syntax::Node = p.nodes[(n) as usize];
        if ((x.kind == crate::js_syntax::Kind::Super) && (x.scope != 0i64)) {
            { let _a1 = p.scopes[(x.scope) as usize].owner; crate::js_bind::bind_super(p, n, _a1) };
        }
        if ((((x.kind == crate::js_syntax::Kind::Call) && ((x.flags & 512i64) == 0i64)) && (p.nodes[(x.a) as usize].kind == crate::js_syntax::Kind::Name)) && (&({ let _a2 = x.a; crate::js_syntax::spelling(&*(p), _a2) })[..] == &(b"eval" as &[u8])[..])) {
            prepare_site(p, n);
        }
    }
    crate::js_bind::resolve_references(p);
    return (((p.message).len() as i64) == 0i64);
}

pub fn import_site(p: &mut crate::js_syntax::Tree) -> bool {
    let mut scope: i64 = crate::js_bind::open_scope(p, 0i64, 0i64);
    { let _ix0 = (p.functions[(0i64) as usize].scope) as usize; let _rhs1 = scope; p.scopes[_ix0].parent = _rhs1; }
    let mut scopes: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    (scopes).push(scope);
    let mut at: i64 = 8i64;
    let mut receiver: bool = false;
    while (at < ((p.site).len() as i64)) {
        if (at > (((p.site).len() as i64)).wrapping_sub(8i64)) {
            return false;
        }
        let mut flags: i64 = crate::program::word(&(p.site)[..], at);
        let mut size: i64 = { let _a2 = (at).wrapping_add(4i64); crate::program::word(&(p.site)[..], _a2) };
        at = (at).wrapping_add(8i64);
        if ((size > (((p.site).len() as i64)).wrapping_sub(at)) || ((flags & -16777216i64) != 0i64)) {
            return false;
        }
        let mut role: i64 = (flags & 255i64);
        let mut kind: crate::js_syntax::BindingKind = crate::js_syntax::BindingKind::External;
        let mut level: i64 = ((flags & 2095104i64)).wrapping_shr((11i64) as u32);
        while (((scopes).len() as i64) <= level) {
            let mut outer: i64 = crate::js_bind::open_scope(p, 0i64, 0i64);
            { let _ix3 = (bbp_rt::idx_nobc(&(scopes)[..], ((((scopes).len() as i64)).wrapping_sub(1i64)) as usize)) as usize; let _rhs4 = outer; p.scopes[_ix3].parent = _rhs4; }
            (scopes).push(outer);
        }
        let mut home: i64 = bbp_rt::idx_nobc(&(scopes)[..], (level) as usize);
        if (role == 1i64) {
            kind = crate::js_syntax::BindingKind::Receiver;
            receiver = true;
        } else if (role == 2i64) {
            kind = crate::js_syntax::BindingKind::Target;
        } else if (role == 4i64) {
            kind = crate::js_syntax::BindingKind::Home;
        } else if (role == 5i64) {
            kind = crate::js_syntax::BindingKind::Internal;
        } else if (role == 3i64) {
            if ((p.scopes[(home) as usize].environment != 0i64) || ((flags & 256i64) != 0i64)) {
                return false;
            }
            kind = crate::js_syntax::BindingKind::Internal;
        } else if ((role != 0i64) || (size == 0i64)) {
            return false;
        }
        if ((flags & 8388608i64) != 0i64) {
            if (role != 0i64) {
                return false;
            }
            kind = crate::js_syntax::BindingKind::Private;
        }
        let mut start: i64 = ((p.external).len() as i64);
        (p.external).append_slice(&(&(p.site)[(at) as usize..((at).wrapping_add(size)) as usize])[..]);
        at = (at).wrapping_add(size);
        let mut name: crate::js_lexer::Token = crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::Identifier, start: start, end: ((p.external).len() as i64), newline: false, escaped: ((flags & 1024i64) != 0i64), external: true, };
        let mut index: i64 = { let _a5 = crate::js_syntax::Binding { kind: kind, name: name, scope: home, owner: -1i64, slot: -1i64, next: 0i64, node: 0i64, cell: ((flags & 256i64) != 0i64), fixed: ((flags & 512i64) != 0i64), global: false, referenced: false, initialized: false, ready: 0i64, eval_target: 0i64, lexical: false, reassigned: false, }; crate::js_bind::install_binding(p, _a5) };
        if (role == 3i64) {
            p.scopes[(home) as usize].environment = index;
            { let _ix6 = (home) as usize; let _rhs7 = ((flags & 2097152i64) != 0i64); p.scopes[_ix6].variables = _rhs7; }
        }
        { let _ix8 = (index) as usize; let _rhs9 = ((flags & 4194304i64) != 0i64); p.bindings[_ix8].lexical = _rhs9; }
        if (role == 1i64) {
            p.functions[(0i64) as usize].receiver = index;
        }
        if (role == 2i64) {
            p.functions[(0i64) as usize].target = index;
        }
        if (role == 4i64) {
            p.functions[(0i64) as usize].home = index;
        }
        if (role == 5i64) {
            p.functions[(0i64) as usize].fields = index;
        }
        crate::js_bind::capture(p, 0i64, index);
    }
    return receiver;
}

pub fn eval_declarations(p: &mut crate::js_syntax::Tree) {
    let mut script: crate::js_syntax::Function = p.functions[(0i64) as usize];
    if script.strict {
        return;
    }
    let mut i: i64 = p.scopes[(script.scope) as usize].head;
    while (i != 0i64) {
        let mut b: crate::js_syntax::Binding = p.bindings[(i) as usize];
        if ((b.kind == crate::js_syntax::BindingKind::Var) || (b.kind == crate::js_syntax::BindingKind::Function)) {
            let mut scope: i64 = p.scopes[(script.scope) as usize].parent;
            let mut target: i64 = 0i64;
            while (scope != 0i64) {
                let mut prior: i64 = { let _a0 = b.name; crate::js_bind::name_in(&*(p), scope, _a0, false) };
                if ((prior != 0i64) && p.bindings[(prior) as usize].lexical) {
                    { let _a1 = b.name; crate::js_syntax::fail_at(p, _a1, b"Eval declaration conflicts with lexical binding" as &[u8], false) };
                    return;
                }
                if p.scopes[(scope) as usize].variables {
                    target = if (prior != 0i64) {
                        prior
                    } else { p.scopes[(scope) as usize].environment };
                    break;
                }
                scope = p.scopes[(scope) as usize].parent;
            }
            if (target == 0i64) {
                p.bindings[(i) as usize].global = true;
            } else {
                p.bindings[(i) as usize].eval_target = target;
            }
        }
        i = b.next;
    }
}

pub fn prepare_site(p: &mut crate::js_syntax::Tree, n: i64) {
    let mut x: crate::js_syntax::Node = p.nodes[(n) as usize];
    let mut owner: i64 = p.scopes[(x.scope) as usize].owner;
    let mut home: i64 = owner;
    while (p.functions[(home) as usize].arrow && (p.functions[(home) as usize].parent >= 0i64)) {
        home = p.functions[(home) as usize].parent;
    }
    let mut target_node: crate::js_syntax::Node = p.nodes[(p.functions[(home) as usize].node) as usize];
    let mut script: bool = (target_node.kind == crate::js_syntax::Kind::Script);
    if (((target_node.flags & 4i64) != 0i64) && (p.functions[(home) as usize].home == 0i64)) {
        let mut id: i64 = { let _a0 = crate::js_syntax::Binding { kind: crate::js_syntax::BindingKind::Home, name: crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }, scope: p.functions[(home) as usize].scope, owner: home, slot: -1i64, next: 0i64, node: 0i64, cell: false, fixed: false, global: false, referenced: false, initialized: false, ready: 0i64, eval_target: 0i64, lexical: false, reassigned: false, }; crate::js_bind::install_binding(p, _a0) };
        p.functions[(home) as usize].home = id;
    }
    let mut current: crate::js_syntax::Function = p.functions[(home) as usize];
    if (current.home != 0i64) {
        { let _a1 = current.home; crate::js_bind::capture(p, owner, _a1) };
    }
    if ((script || ((target_node.flags & 262144i64) != 0i64)) && (current.fields != 0i64)) {
        { let _a2 = current.fields; crate::js_bind::capture(p, owner, _a2) };
    }
    let mut variable_scope: i64 = p.functions[(owner) as usize].scope;
    if ((!(p.functions[(owner) as usize].strict) && (p.nodes[(p.functions[(owner) as usize].node) as usize].kind != crate::js_syntax::Kind::Script)) && (p.scopes[(variable_scope) as usize].environment == 0i64)) {
        let mut env: i64 = crate::js_bind::internal_binding(p, variable_scope, false);
        p.scopes[(variable_scope) as usize].environment = env;
        p.scopes[(variable_scope) as usize].variables = true;
    }
    let mut receiver: i64 = { let _a3 = crate::js_syntax::BindingKind::Receiver; let _a4 = crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }; crate::js_bind::implicit(p, home, _a3, _a4) };
    crate::js_bind::capture(p, owner, receiver);
    if (!(script) || (p.functions[(home) as usize].target != 0i64)) {
        let mut target: i64 = { let _a5 = crate::js_syntax::BindingKind::Target; let _a6 = crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }; crate::js_bind::implicit(p, home, _a5, _a6) };
        crate::js_bind::capture(p, owner, target);
    }
    if (!(script) && (p.functions[(home) as usize].arguments == 0i64)) {
        let mut args: crate::js_lexer::Token = external_token(p, b"arguments" as &[u8], false);
        if ({ let _a7 = p.functions[(home) as usize].scope; crate::js_bind::name_in(&*(p), _a7, args, false) } == 0i64) {
            { let _a8 = crate::js_syntax::BindingKind::Arguments; crate::js_bind::implicit(p, home, _a8, args) };
        }
    }
    let mut scope: i64 = x.scope;
    while (scope > 0i64) {
        if (p.scopes[(scope) as usize].environment != 0i64) {
            { let _a9 = p.scopes[(scope) as usize].environment; crate::js_bind::capture(p, owner, _a9) };
        }
        let mut i: i64 = p.scopes[(scope) as usize].head;
        while (i != 0i64) {
            let mut b: crate::js_syntax::Binding = p.bindings[(i) as usize];
            if ((((((b.eval_target == 0i64) && !(b.global)) && (b.kind != crate::js_syntax::BindingKind::Receiver)) && (b.kind != crate::js_syntax::BindingKind::Target)) && (b.kind != crate::js_syntax::BindingKind::Internal)) && (b.kind != crate::js_syntax::BindingKind::Home)) {
                if ((b.slot >= 0i64) && (b.kind != crate::js_syntax::BindingKind::Private)) {
                    p.bindings[(i) as usize].cell = true;
                }
                crate::js_bind::capture(p, owner, i);
            }
            i = b.next;
        }
        scope = p.scopes[(scope) as usize].parent;
    }
}

pub fn external_token(p: &mut crate::js_syntax::Tree, name: &[u8], escaped: bool) -> crate::js_lexer::Token {
    let mut start: i64 = ((p.external).len() as i64);
    (p.external).append_slice(&(name)[..]);
    return crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::Identifier, start: start, end: ((p.external).len() as i64), newline: false, escaped: escaped, external: true, };
}

pub fn record_site(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, scope: i64, instruction: i64) {
    if (instruction < 0i64) {
        return;
    }
    let mut first: i64 = (((o.sources).len() as i64) / 3i64);
    let mut record: i64 = ((o.records).len() as i64);
    (o.records).append_slice(&(b"GSE1" as &[u8])[..]);
    { let _a0 = if o.strict {
        1i64
    } else { 0i64 }; crate::js_image::write_word(&mut o.records, _a0) };
    let mut s: i64 = scope;
    let mut names: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let mut environments: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    while (s > 0i64) {
        let mut i: i64 = p.scopes[(s) as usize].head;
        while (i != 0i64) {
            let mut b: crate::js_syntax::Binding = p.bindings[(i) as usize];
            if (((((b.eval_target == 0i64) && (b.kind != crate::js_syntax::BindingKind::Receiver)) && (b.kind != crate::js_syntax::BindingKind::Target)) && (b.kind != crate::js_syntax::BindingKind::Internal)) && (b.kind != crate::js_syntax::BindingKind::Home)) {
                let mut hidden: bool = false;
                for &prev in (names)[..].iter() {
                    if (((b.kind == crate::js_syntax::BindingKind::Private) == (p.bindings[(prev) as usize].kind == crate::js_syntax::BindingKind::Private)) && { let _a1 = b.name; let _a2 = p.bindings[(prev) as usize].name; crate::js_bind::same_identifier(&*(p), _a1, _a2) }) {
                        hidden = true;
                        break;
                    }
                }
                if !(hidden) {
                    (names).push(i);
                    if !(b.global) {
                        { let _a3 = ((environments).len() as i64); site_source(p, o, i, 0i64, _a3) };
                    }
                }
            }
            i = b.next;
        }
        if (p.scopes[(s) as usize].environment != 0i64) {
            { let _pv4 = p.scopes[(s) as usize].environment; (environments).push(_pv4) };
        }
        s = p.scopes[(s) as usize].parent;
    }
    let mut owner: i64 = o.id;
    while (p.functions[(owner) as usize].arrow && (p.functions[(owner) as usize].parent >= 0i64)) {
        owner = p.functions[(owner) as usize].parent;
    }
    let mut f: crate::js_syntax::Function = bbp_rt::idx_nobc(&(p.functions)[..], (owner) as usize);
    { let _a5 = f.receiver; site_source(p, o, _a5, 1i64, 0i64) };
    if (f.target != 0i64) {
        { let _a6 = f.target; site_source(p, o, _a6, 2i64, 0i64) };
    }
    for (_i7, &env) in (environments)[..].iter().enumerate() {
        let i: i64 = _i7 as i64;
        site_source(p, o, env, 3i64, i);
    }
    if (f.home != 0i64) {
        { let _a8 = f.home; site_source(p, o, _a8, 4i64, 0i64) };
    }
    if ((f.fields != 0i64) && ((p.nodes[(f.node) as usize].kind == crate::js_syntax::Kind::Script) || ((p.nodes[(f.node) as usize].flags & 262144i64) != 0i64))) {
        { let _a9 = f.fields; site_source(p, o, _a9, 5i64, 0i64) };
    }
    for &v in ([instruction, first, ((((o.sources).len() as i64) / 3i64)).wrapping_sub(first), record, (((o.records).len() as i64)).wrapping_sub(record)])[..].iter() {
        { let _pv10 = ((v) as u32); (o.sites).push(_pv10) };
    }
    o.ops[(instruction) as usize].descriptor |= 16777216u32;
}

pub fn site_source(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, index: i64, role: i64, level: i64) {
    let mut b: crate::js_syntax::Binding = p.bindings[(index) as usize];
    let mut kind: i64 = 0i64;
    let mut slot: i64 = 0i64;
    if (b.owner != o.id) {
        kind = 1i64;
        slot = { let _a0 = o.id; crate::js_bind::capture_slot(&*(p), _a0, index) };
    } else if ((b.kind == crate::js_syntax::BindingKind::Self_) || (b.kind == crate::js_syntax::BindingKind::Home)) {
        kind = 2i64;
    } else if (b.kind == crate::js_syntax::BindingKind::Target) {
        kind = 5i64;
    } else if (b.kind == crate::js_syntax::BindingKind::Receiver) {
        kind = if (p.nodes[(p.functions[(o.id) as usize].node) as usize].kind == crate::js_syntax::Kind::Script) {
            4i64
        } else { 3i64 };
    } else {
        slot = b.slot;
    }
    if (slot < 0i64) {
        { let _a1 = o.token; crate::js_syntax::fail_at(p, _a1, b"Invalid direct eval capture" as &[u8], true) };
        return;
    }
    let mut flags: i64 = role;
    if b.cell {
        flags |= 256i64;
    }
    { let _pv2 = ((kind) as u32); (o.sources).push(_pv2) };
    { let _pv3 = ((slot) as u32); (o.sources).push(_pv3) };
    { let _pv4 = ((flags) as u32); (o.sources).push(_pv4) };
    if (level > 1023i64) {
        { let _a5 = o.token; crate::js_syntax::fail_at(p, _a5, b"Too many nested object environments" as &[u8], true) };
        return;
    }
    flags |= (level).wrapping_shl((11i64) as u32);
    if ((role == 3i64) && p.scopes[(b.scope) as usize].variables) {
        flags |= 2097152i64;
    }
    if ((b.lexical || (b.kind == crate::js_syntax::BindingKind::Let)) || (b.kind == crate::js_syntax::BindingKind::Const)) {
        flags |= 4194304i64;
    }
    if (b.kind == crate::js_syntax::BindingKind::Private) {
        flags |= 8388608i64;
    }
    if b.fixed {
        flags |= 512i64;
    }
    if b.name.escaped {
        flags |= 1024i64;
    }
    let name: &[u8] = { let _a6 = b.name; crate::js_syntax::text(&*(p), _a6) };
    crate::js_image::write_word(&mut o.records, flags);
    { let _a7 = ((name).len() as i64); crate::js_image::write_word(&mut o.records, _a7) };
    (o.records).append_slice(&(name)[..]);
}

