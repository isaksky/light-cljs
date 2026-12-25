// Emitted from crates/big-boy-pants-js/src/js_bind.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub fn build_scopes(p: &mut crate::js_syntax::Tree) -> bool {
    { let _pv0 = crate::js_syntax::Scope { parent: 0i64, owner: 0i64, head: 0i64, tail: 0i64, environment: 0i64, variables: false, }; (p.scopes).push(_pv0) };
    { let _pv1 = crate::js_syntax::Binding { kind: crate::js_syntax::BindingKind::Var, name: crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }, scope: 0i64, owner: 0i64, slot: -1i64, next: 0i64, node: 0i64, cell: false, fixed: false, global: false, referenced: false, initialized: false, ready: 0i64, eval_target: 0i64, lexical: false, reassigned: false, }; (p.bindings).push(_pv1) };
    { let _pv2 = crate::js_syntax::Capture { binding: 0i64, slot: 0i64, next: 0i64, }; (p.captures).push(_pv2) };
    { let _a3 = p.root; let _a4 = crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }; enter_function(p, _a3, 0i64, _a4) };
    return (((p.message).len() as i64) == 0i64);
}

pub fn enter_function(p: &mut crate::js_syntax::Tree, n: i64, outer: i64, mut name: crate::js_lexer::Token) {
    if (((p.functions).len() as i64) >= 1048576i64) {
        { let _a0 = p.nodes[(n) as usize].tok; crate::js_syntax::fail_at(p, _a0, b"Too many functions" as &[u8], true) };
        return;
    }
    let mut x: crate::js_syntax::Node = p.nodes[(n) as usize];
    let mut id: i64 = ((p.functions).len() as i64);
    let mut script: bool = (x.kind == crate::js_syntax::Kind::Script);
    let mut parent: i64 = if (outer == 0i64) {
        -1i64
    } else { p.scopes[(outer) as usize].owner };
    let mut body: i64 = if script {
        n
    } else { x.c };
    let mut directive: bool = (((x.flags & 524288i64) == 0i64) && strict_directive(&*(p), body));
    let mut strict: bool = ((directive || ((x.flags & 65536i64) != 0i64)) || if (parent < 0i64) {
        p.inherited_strict
    } else { p.functions[(parent) as usize].strict });
    let mut arrow: bool = ((x.flags & 1i64) != 0i64);
    let mut title: crate::js_lexer::Token = name;
    if (!(script) && (x.a != 0i64)) {
        title = p.nodes[(x.a) as usize].tok;
    }
    let mut scope: i64 = open_scope(p, outer, id);
    { let _pv1 = crate::js_syntax::Function { node: n, parent: parent, scope: scope, body: body, params: 0i64, length: 0i64, locals: 0i64, simple: true, captures: 0i64, first_capture: 0i64, last_capture: 0i64, strict: strict, arrow: arrow, mapped: false, name: title, arguments: 0i64, receiver: 0i64, target: 0i64, result: -1i64, self_name: 0i64, class_node: 0i64, fields: 0i64, home: 0i64, }; (p.functions).push(_pv1) };
    p.nodes[(n) as usize].ref_slot = id;
    if script {
        p.nodes[(n) as usize].scope = scope;
        { let _ix2 = (id) as usize; let _rhs3 = local(p, id); p.functions[_ix2].result = _rhs3; }
        { let _a4 = x.a; walk_list(p, _a4, scope) };
        return;
    }
    if (((x.a != 0i64) && ((x.flags & 2i64) == 0i64)) && !(((p.mode == crate::js_syntax::Mode::DynamicFunction) && (parent < 0i64)))) {
        let mut self_scope: i64 = open_scope(p, outer, id);
        p.scopes[(scope) as usize].parent = self_scope;
        let mut i: i64 = { let _a5 = x.a; let _a6 = crate::js_syntax::BindingKind::Self_; bind_name(p, self_scope, _a5, _a6, n, -1i64, 0i64) };
        p.functions[(id) as usize].self_name = i;
    }
    let mut param: i64 = x.b;
    let mut simple: bool = true;
    let mut length: i64 = 0i64;
    let mut short: bool = false;
    let mut count: i64 = 0i64;
    while (param != 0i64) {
        let mut kind: crate::js_syntax::Kind = p.nodes[(param) as usize].kind;
        if (kind != crate::js_syntax::Kind::Name) {
            simple = false;
        }
        if ((kind == crate::js_syntax::Kind::Assignment) || (kind == crate::js_syntax::Kind::Spread)) {
            short = true;
        }
        if !(short) {
            length = (length).wrapping_add(1i64);
        }
        if (kind != crate::js_syntax::Kind::Spread) {
            count = (count).wrapping_add(1i64);
        }
        param = p.nodes[(param) as usize].next;
    }
    if (!(simple) && directive) {
        { let _a7 = x.tok; crate::js_syntax::fail_at(p, _a7, b"Illegal use strict directive with non-simple parameters" as &[u8], false) };
        return;
    }
    p.functions[(id) as usize].simple = simple;
    p.functions[(id) as usize].length = length;
    p.functions[(id) as usize].params = count;
    p.functions[(id) as usize].locals = count;
    param = x.b;
    let mut pos: i64 = 0i64;
    while (param != 0i64) {
        { let _a8 = crate::js_syntax::BindingKind::Parameter; let _a9 = if simple {
            pos
        } else { -1i64 }; let _a10 = if simple {
            0i64
        } else { p.nodes[(param) as usize].end }; bind_pattern(p, scope, param, _a8, param, _a9, _a10) };
        pos = (pos).wrapping_add(1i64);
        param = p.nodes[(param) as usize].next;
    }
    if ((x.flags & 524288i64) != 0i64) {
        walk(p, body, scope);
    } else {
        p.nodes[(body) as usize].scope = scope;
        { let _a11 = p.nodes[(body) as usize].a; walk_list(p, _a11, scope) };
    }
}

pub fn strict_directive(p: &crate::js_syntax::Tree, body: i64) -> bool {
    let mut n: i64 = p.nodes[(body) as usize].a;
    while ((n != 0i64) && (p.nodes[(n) as usize].kind == crate::js_syntax::Kind::Expression)) {
        let mut literal: crate::js_syntax::Node = p.nodes[(p.nodes[(n) as usize].a) as usize];
        if (((literal.kind != crate::js_syntax::Kind::Literal) || (literal.tok.kind != crate::js_lexer::Lexeme::String)) || ((literal.flags & 1024i64) != 0i64)) {
            break;
        }
        let s: &[u8] = { let _a0 = literal.tok; crate::js_syntax::text(p, _a0) };
        if ((&(s)[..] == &(b"\"use strict\"" as &[u8])[..]) || (&(s)[..] == &(b"'use strict'" as &[u8])[..])) {
            return true;
        }
        n = p.nodes[(n) as usize].next;
    }
    return false;
}

pub fn open_scope(p: &mut crate::js_syntax::Tree, parent: i64, owner: i64) -> i64 {
    let mut id: i64 = ((p.scopes).len() as i64);
    { let _pv0 = crate::js_syntax::Scope { parent: parent, owner: owner, head: 0i64, tail: 0i64, environment: 0i64, variables: false, }; (p.scopes).push(_pv0) };
    return id;
}

pub fn local(p: &mut crate::js_syntax::Tree, owner: i64) -> i64 {
    let mut slot: i64 = p.functions[(owner) as usize].locals;
    p.functions[(owner) as usize].locals = (p.functions[(owner) as usize].locals).wrapping_add(1i64);
    return slot;
}

pub fn walk_list(p: &mut crate::js_syntax::Tree, n: i64, scope: i64) {
    let mut item: i64 = n;
    while ((item != 0i64) && (((p.message).len() as i64) == 0i64)) {
        walk(p, item, scope);
        item = p.nodes[(item) as usize].next;
    }
}

pub fn walk(p: &mut crate::js_syntax::Tree, n: i64, enclosing: i64) {
    if ((n == 0i64) || !(crate::js_syntax::enter(p))) {
        return;
    }
    let mut x: crate::js_syntax::Node = p.nodes[(n) as usize];
    let mut owner: i64 = p.scopes[(enclosing) as usize].owner;
    let mut scope: i64 = enclosing;
    if ((((((x.kind == crate::js_syntax::Kind::Block) || (x.kind == crate::js_syntax::Kind::For)) || (x.kind == crate::js_syntax::Kind::ForEach)) || (x.kind == crate::js_syntax::Kind::Switch)) || (x.kind == crate::js_syntax::Kind::Catch)) || (x.kind == crate::js_syntax::Kind::Class)) {
        scope = open_scope(p, enclosing, owner);
    }
    p.nodes[(n) as usize].scope = scope;
    match x.kind {
        crate::js_syntax::Kind::Name | crate::js_syntax::Kind::This | crate::js_syntax::Kind::NewTarget => {
            p.nodes[(n) as usize].flags |= 2097152i64;
        },
        crate::js_syntax::Kind::With => {
            if p.functions[(owner) as usize].strict {
                { let _a0 = x.tok; crate::js_syntax::fail_at(p, _a0, b"with is not allowed in strict mode" as &[u8], false) };
            }
            { let _a1 = x.a; walk(p, _a1, enclosing) };
            let mut body: i64 = open_scope(p, enclosing, owner);
            let mut environment: i64 = internal_binding(p, body, false);
            p.scopes[(body) as usize].environment = environment;
            p.nodes[(n) as usize].scope = body;
            p.nodes[(n) as usize].binding = environment;
            { let _a2 = x.b; walk(p, _a2, body) };
        },
        crate::js_syntax::Kind::Declaration => {
            let s: &[u8] = { let _a3 = x.tok; crate::js_syntax::text(&*(p), _a3) };
            let mut k: crate::js_syntax::BindingKind = if (&(s)[..] == &(b"const" as &[u8])[..]) {
                crate::js_syntax::BindingKind::Const
            } else if (&(s)[..] == &(b"let" as &[u8])[..]) {
                crate::js_syntax::BindingKind::Let
            } else { crate::js_syntax::BindingKind::Var };
            let mut home: i64 = if (k == crate::js_syntax::BindingKind::Var) {
                p.functions[(owner) as usize].scope
            } else { scope };
            let mut part: i64 = x.a;
            while (part != 0i64) {
                let mut item: crate::js_syntax::Node = p.nodes[(part) as usize];
                p.nodes[(part) as usize].scope = scope;
                { let _a4 = item.a; let _a5 = if (k == crate::js_syntax::BindingKind::Var) {
                    0i64
                } else { item.end }; bind_pattern(p, home, _a4, k, part, -1i64, _a5) };
                if (((k == crate::js_syntax::BindingKind::Var) && (p.nodes[(item.a) as usize].kind == crate::js_syntax::Kind::Name)) && ((scope != home) || (((p.mode == crate::js_syntax::Mode::DirectEval) && (owner == 0i64)) && !(p.functions[(owner) as usize].strict)))) {
                    { let _ix6 = (item.a) as usize; let _rhs7 = scope; p.nodes[_ix6].scope = _rhs7; }
                    p.nodes[(item.a) as usize].flags |= 2097152i64;
                }
                if (((item.b != 0i64) && ((p.nodes[(item.b) as usize].kind == crate::js_syntax::Kind::Function) || (p.nodes[(item.b) as usize].kind == crate::js_syntax::Kind::Class))) && (p.nodes[(item.a) as usize].kind == crate::js_syntax::Kind::Name)) {
                    if (p.nodes[(item.b) as usize].kind == crate::js_syntax::Kind::Class) {
                        let mut inner: i64 = open_scope(p, scope, owner);
                        { let _ix8 = (item.b) as usize; let _rhs9 = inner; p.nodes[_ix8].scope = _rhs9; }
                        { let _a10 = item.b; let _a11 = p.nodes[(item.a) as usize].tok; walk_class(p, _a10, inner, scope, _a11) };
                    } else {
                        { let _ix12 = (item.b) as usize; let _rhs13 = scope; p.nodes[_ix12].scope = _rhs13; }
                        { let _a14 = item.b; let _a15 = p.nodes[(item.a) as usize].tok; enter_function(p, _a14, scope, _a15) };
                    }
                } else {
                    { let _a16 = item.b; walk(p, _a16, scope) };
                }
                part = item.next;
            }
        },
        crate::js_syntax::Kind::Function => {
            if ((x.flags & 2i64) != 0i64) {
                { let _a17 = x.a; let _a18 = crate::js_syntax::BindingKind::Function; bind_name(p, scope, _a17, _a18, n, -1i64, 0i64) };
            }
            { let _a19 = crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }; enter_function(p, n, scope, _a19) };
        },
        crate::js_syntax::Kind::Class => {
            { let _a20 = crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }; walk_class(p, n, scope, enclosing, _a20) };
        },
        crate::js_syntax::Kind::Property | crate::js_syntax::Kind::Field => {
            if ((x.flags & 128i64) != 0i64) {
                { let _a21 = x.a; walk(p, _a21, scope) };
            }
            if ((x.flags & 4096i64) != 0i64) {
                { let _a22 = x.a; let _a23 = crate::js_syntax::BindingKind::Private; bind_name(p, scope, _a22, _a23, n, -1i64, 0i64) };
            }
            if (((x.b != 0i64) && (p.nodes[(x.b) as usize].kind == crate::js_syntax::Kind::Function)) && ((x.flags & 128i64) == 0i64)) {
                { let _ix24 = (x.b) as usize; let _rhs25 = scope; p.nodes[_ix24].scope = _rhs25; }
                { let _a26 = x.b; let _a27 = p.nodes[(x.a) as usize].tok; enter_function(p, _a26, scope, _a27) };
            } else {
                { let _a28 = x.b; walk(p, _a28, scope) };
            }
        },
        crate::js_syntax::Kind::Catch => {
            { let _a29 = x.a; let _a30 = crate::js_syntax::BindingKind::Catch; bind_pattern(p, scope, _a29, _a30, n, -1i64, 0i64) };
            { let _a31 = x.b; walk(p, _a31, scope) };
        },
        crate::js_syntax::Kind::Member => {
            { let _a32 = x.a; walk(p, _a32, scope) };
            if ((x.flags & 4224i64) != 0i64) {
                p.nodes[(x.b) as usize].flags |= (x.flags & 4096i64);
                { let _a33 = x.b; walk(p, _a33, scope) };
            }
        },
        crate::js_syntax::Kind::Call | crate::js_syntax::Kind::Construct | crate::js_syntax::Kind::Switch | crate::js_syntax::Kind::Case => {
            if ((x.kind == crate::js_syntax::Kind::Call) && (p.nodes[(x.a) as usize].kind == crate::js_syntax::Kind::Super)) {
                p.nodes[(x.a) as usize].flags |= 131072i64;
            }
            { let _a34 = x.a; let _a35 = if (x.kind == crate::js_syntax::Kind::Switch) {
                enclosing
            } else { scope }; walk(p, _a34, _a35) };
            { let _a36 = x.b; walk_list(p, _a36, scope) };
        },
        crate::js_syntax::Kind::Block | crate::js_syntax::Kind::Array | crate::js_syntax::Kind::Object | crate::js_syntax::Kind::Template => {
            { let _a37 = x.a; walk_list(p, _a37, scope) };
        },
        crate::js_syntax::Kind::Label => {
            { let _a38 = x.b; walk(p, _a38, scope) };
        },
        crate::js_syntax::Kind::Super => {
        },
        crate::js_syntax::Kind::Break | crate::js_syntax::Kind::Continue | crate::js_syntax::Kind::Literal | crate::js_syntax::Kind::Empty | crate::js_syntax::Kind::Debugger | crate::js_syntax::Kind::Hole => {
        },
        crate::js_syntax::Kind::ForEach => {
            if (p.nodes[(x.a) as usize].kind != crate::js_syntax::Kind::Declaration) {
                { let _a39 = x.a; mark_written(p, _a39) };
            }
            { let _a40 = x.a; walk(p, _a40, scope) };
            { let _a41 = x.b; walk(p, _a41, scope) };
            { let _a42 = x.c; walk(p, _a42, scope) };
        },
        crate::js_syntax::Kind::Assignment | crate::js_syntax::Kind::Update => {
            { let _a43 = x.a; mark_written(p, _a43) };
            { let _a44 = x.a; walk(p, _a44, scope) };
            { let _a45 = x.b; walk(p, _a45, scope) };
        },
        _ => {
            { let _a46 = x.a; walk(p, _a46, scope) };
            { let _a47 = x.b; walk(p, _a47, scope) };
            { let _a48 = x.c; walk(p, _a48, scope) };
            { let _a49 = x.d; walk(p, _a49, scope) };
        },
    }
    p.depth = (p.depth).wrapping_sub(1i64);
}

pub fn internal_binding(p: &mut crate::js_syntax::Tree, scope: i64, cell: bool) -> i64 {
    let mut owner: i64 = p.scopes[(scope) as usize].owner;
    let mut slot: i64 = local(p, owner);
    return { let _a0 = crate::js_syntax::Binding { kind: crate::js_syntax::BindingKind::Internal, name: crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }, scope: scope, owner: owner, slot: slot, next: 0i64, node: 0i64, cell: cell, fixed: true, global: false, referenced: false, initialized: false, ready: 0i64, eval_target: 0i64, lexical: false, reassigned: false, }; install_binding(p, _a0) };
}

pub fn install_binding(p: &mut crate::js_syntax::Tree, mut b: crate::js_syntax::Binding) -> i64 {
    let mut i: i64 = ((p.bindings).len() as i64);
    (p.bindings).push(b);
    let mut tail: i64 = p.scopes[(b.scope) as usize].tail;
    if (tail == 0i64) {
        { let _ix0 = (b.scope) as usize; let _rhs1 = i; p.scopes[_ix0].head = _rhs1; }
    } else {
        p.bindings[(tail) as usize].next = i;
    }
    { let _ix2 = (b.scope) as usize; let _rhs3 = i; p.scopes[_ix2].tail = _rhs3; }
    return i;
}

pub fn bind_pattern(p: &mut crate::js_syntax::Tree, scope: i64, n: i64, mut what: crate::js_syntax::BindingKind, definition: i64, slot: i64, ready: i64) {
    if ((n == 0i64) || (((p.message).len() as i64) != 0i64)) {
        return;
    }
    let mut x: crate::js_syntax::Node = p.nodes[(n) as usize];
    p.nodes[(n) as usize].scope = scope;
    if (x.kind == crate::js_syntax::Kind::Name) {
        bind_name(p, scope, n, what, definition, slot, ready);
        return;
    }
    if ((x.kind == crate::js_syntax::Kind::Assignment) && (&({ let _a0 = x.tok; crate::js_syntax::text(&*(p), _a0) })[..] == &(b"=" as &[u8])[..])) {
        { let _a1 = x.a; bind_pattern(p, scope, _a1, what, definition, -1i64, ready) };
        { let _a2 = x.b; walk(p, _a2, scope) };
        return;
    }
    if (x.kind == crate::js_syntax::Kind::Property) {
        if ((x.flags & 128i64) != 0i64) {
            { let _a3 = x.a; walk(p, _a3, scope) };
        }
        { let _a4 = x.b; bind_pattern(p, scope, _a4, what, definition, -1i64, ready) };
        return;
    }
    if (x.kind == crate::js_syntax::Kind::Spread) {
        if ((x.next != 0i64) || (p.nodes[(x.a) as usize].kind == crate::js_syntax::Kind::Assignment)) {
            { let _a5 = x.tok; crate::js_syntax::fail_at(p, _a5, b"Invalid rest binding" as &[u8], false) };
            return;
        }
        { let _a6 = x.a; bind_pattern(p, scope, _a6, what, definition, -1i64, ready) };
        return;
    }
    if ((x.kind == crate::js_syntax::Kind::Array) || (x.kind == crate::js_syntax::Kind::Object)) {
        let mut part: i64 = x.a;
        while (part != 0i64) {
            bind_pattern(p, scope, part, what, definition, -1i64, ready);
            part = p.nodes[(part) as usize].next;
        }
        return;
    }
    if (x.kind != crate::js_syntax::Kind::Hole) {
        { let _a7 = x.tok; crate::js_syntax::fail_at(p, _a7, b"Invalid binding pattern" as &[u8], false) };
    }
}

pub fn bind_name(p: &mut crate::js_syntax::Tree, scope: i64, n: i64, mut what: crate::js_syntax::BindingKind, definition: i64, slot: i64, ready: i64) -> i64 {
    let mut owner: i64 = p.scopes[(scope) as usize].owner;
    let mut f: crate::js_syntax::Function = p.functions[(owner) as usize];
    let mut tok: crate::js_lexer::Token = p.nodes[(n) as usize].tok;
    let s_buf = bbp_rt::ArenaVec::from_slice(crate::js_syntax::text(&*(p), tok));
    let s: &[u8] = &s_buf[..];
    if ((what != crate::js_syntax::BindingKind::Private) && ((crate::js_syntax::keyword(s) || (&(s)[..] == &(b"__rt" as &[u8])[..])) || (f.strict && (((&(s)[..] == &(b"arguments" as &[u8])[..]) || (&(s)[..] == &(b"eval" as &[u8])[..])) || strict_word(s))))) {
        crate::js_syntax::fail_at(p, tok, b"Invalid binding identifier" as &[u8], false);
        return 0i64;
    }
    p.nodes[(n) as usize].scope = scope;
    let mut existing: i64 = { let _a0 = (what == crate::js_syntax::BindingKind::Private); name_in(&*(p), scope, tok, _a0) };
    if (existing != 0i64) {
        let mut prior: crate::js_syntax::Binding = p.bindings[(existing) as usize];
        let mut old_var: bool = (((prior.kind == crate::js_syntax::BindingKind::Var) || (prior.kind == crate::js_syntax::BindingKind::Parameter)) || (prior.kind == crate::js_syntax::BindingKind::Function));
        if (old_var && ((what == crate::js_syntax::BindingKind::Var) || (what == crate::js_syntax::BindingKind::Function))) {
            if (prior.kind == crate::js_syntax::BindingKind::Parameter) {
                p.bindings[(existing) as usize].reassigned = true;
            }
            if (what == crate::js_syntax::BindingKind::Function) {
                p.bindings[(existing) as usize].node = definition;
                p.bindings[(existing) as usize].kind = what;
            }
        } else if (((((prior.kind == crate::js_syntax::BindingKind::Parameter) && (what == crate::js_syntax::BindingKind::Parameter)) && !(f.strict)) && f.simple) && !(f.arrow)) {
            p.bindings[(existing) as usize].slot = slot;
        } else {
            crate::js_syntax::fail_at(p, tok, &({ let mut _out = bbp_rt::ArenaVec::<u8>::new(); bbp_rt::fmt_write(&mut _out, &(b"Duplicate binding '" as &[u8])); bbp_rt::fmt_write(&mut _out, &(s)); bbp_rt::fmt_write(&mut _out, &(b"'" as &[u8])); _out })[..], false);
            return 0i64;
        }
        p.nodes[(n) as usize].binding = existing;
        return existing;
    }
    let mut root: bool = ((scope == f.scope) && (p.nodes[(f.node) as usize].kind == crate::js_syntax::Kind::Script));
    let mut global: bool = (root && ((p.mode == crate::js_syntax::Mode::Script) || ((!(f.strict) && ((what == crate::js_syntax::BindingKind::Var) || (what == crate::js_syntax::BindingKind::Function))) && (p.mode == crate::js_syntax::Mode::IndirectEval))));
    let mut place: i64 = if (global || (what == crate::js_syntax::BindingKind::Self_)) {
        -1i64
    } else if (slot >= 0i64) {
        slot
    } else { local(p, owner) };
    let mut fixed: bool = ((what == crate::js_syntax::BindingKind::Const) || (what == crate::js_syntax::BindingKind::Self_));
    let mut id: i64 = { let _a1 = crate::js_syntax::Binding { kind: what, name: tok, scope: scope, owner: owner, slot: place, next: 0i64, node: definition, cell: false, fixed: fixed, global: global, referenced: false, initialized: false, ready: ready, eval_target: 0i64, lexical: false, reassigned: false, }; install_binding(p, _a1) };
    p.nodes[(n) as usize].binding = id;
    return id;
}

pub fn strict_word(s: &[u8]) -> bool {
    return (((((((((&(s)[..] == &(b"let" as &[u8])[..]) || (&(s)[..] == &(b"yield" as &[u8])[..])) || (&(s)[..] == &(b"implements" as &[u8])[..])) || (&(s)[..] == &(b"interface" as &[u8])[..])) || (&(s)[..] == &(b"package" as &[u8])[..])) || (&(s)[..] == &(b"private" as &[u8])[..])) || (&(s)[..] == &(b"protected" as &[u8])[..])) || (&(s)[..] == &(b"public" as &[u8])[..])) || (&(s)[..] == &(b"static" as &[u8])[..]));
}

pub fn name_in(p: &crate::js_syntax::Tree, scope: i64, mut name: crate::js_lexer::Token, private_name: bool) -> i64 {
    let mut i: i64 = p.scopes[(scope) as usize].head;
    while (i != 0i64) {
        let mut b: crate::js_syntax::Binding = p.bindings[(i) as usize];
        if (((((((b.eval_target == 0i64) && (b.kind != crate::js_syntax::BindingKind::Receiver)) && (b.kind != crate::js_syntax::BindingKind::Target)) && (b.kind != crate::js_syntax::BindingKind::Internal)) && (b.kind != crate::js_syntax::BindingKind::Home)) && ((b.kind == crate::js_syntax::BindingKind::Private) == private_name)) && { let _a0 = b.name; same_identifier(p, name, _a0) }) {
            return i;
        }
        i = b.next;
    }
    return 0i64;
}

pub fn same_identifier(p: &crate::js_syntax::Tree, mut a: crate::js_lexer::Token, mut b: crate::js_lexer::Token) -> bool {
    if (!(a.escaped) && !(b.escaped)) {
        return (&(crate::js_syntax::text(p, a))[..] == &(crate::js_syntax::text(p, b))[..]);
    }
    let mut x: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    let mut y: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    return ((crate::js_lexer::decode(&mut x, crate::js_syntax::text(p, a), true, true) && crate::js_lexer::decode(&mut y, crate::js_syntax::text(p, b), true, true)) && (&(&(x)[..])[..] == &(&(y)[..])[..]));
}

pub fn walk_class(p: &mut crate::js_syntax::Tree, n: i64, scope: i64, outer: i64, mut inferred: crate::js_lexer::Token) {
    let mut x: crate::js_syntax::Node = p.nodes[(n) as usize];
    let mut title: crate::js_lexer::Token = inferred;
    let mut fields: i64 = internal_binding(p, scope, true);
    if (x.a != 0i64) {
        title = p.nodes[(x.a) as usize].tok;
        if ((x.flags & 2i64) != 0i64) {
            { let _a0 = x.a; let _a1 = crate::js_syntax::BindingKind::Let; let _a2 = x.end; bind_name(p, outer, _a0, _a1, n, -1i64, _a2) };
        }
        let mut name: i64 = { let _a3 = crate::js_syntax::Kind::Name; crate::js_syntax::add(p, _a3, title, 0i64, 0i64, 0i64, 0i64, 0i64) };
        let mut inner: i64 = { let _a4 = crate::js_syntax::BindingKind::Const; let _a5 = x.end; bind_name(p, scope, name, _a4, n, -1i64, _a5) };
        p.nodes[(n) as usize].binding = inner;
        p.bindings[(inner) as usize].cell = true;
    }
    { let _a6 = x.b; walk(p, _a6, scope) };
    let mut ctor: i64 = 0i64;
    let mut need_static: bool = false;
    let mut item: i64 = x.c;
    while ((item != 0i64) && (((p.message).len() as i64) == 0i64)) {
        let mut e: crate::js_syntax::Node = p.nodes[(item) as usize];
        let mut key: crate::js_syntax::Node = p.nodes[(e.a) as usize];
        if (e.kind == crate::js_syntax::Kind::StaticBlock) {
            need_static = true;
            item = e.next;
            continue;
        }
        if ((e.flags & 131072i64) != 0i64) {
            if ((ctor != 0i64) || ((e.flags & 120i64) != 0i64)) {
                { let _a7 = e.tok; crate::js_syntax::fail_at(p, _a7, b"Invalid or duplicate class constructor" as &[u8], false) };
                return;
            }
            ctor = e.b;
        } else if ((e.flags & 128i64) == 0i64) {
            let k: &[u8] = { let _a8 = key.tok; crate::js_syntax::text(&*(p), _a8) };
            if (((((e.flags & 2048i64) != 0i64) && (&(k)[..] == &(b"prototype" as &[u8])[..])) && ((e.flags & 4096i64) == 0i64)) || ((&(k)[..] == &(b"constructor" as &[u8])[..]) && (((e.flags & 4096i64) != 0i64) || (e.kind == crate::js_syntax::Kind::Field)))) {
                { let _a9 = key.tok; crate::js_syntax::fail_at(p, _a9, b"Invalid class element name" as &[u8], false) };
                return;
            }
        }
        if ((e.flags & 4096i64) != 0i64) {
            let mut previous: i64 = { let _a10 = key.tok; name_in(&*(p), scope, _a10, true) };
            if (previous != 0i64) {
                let mut old: crate::js_syntax::Node = p.nodes[(p.bindings[(previous) as usize].node) as usize];
                if ((((e.flags ^ old.flags) & 2144i64) != 96i64) || (old.d != 0i64)) {
                    { let _a11 = key.tok; crate::js_syntax::fail_at(p, _a11, b"Duplicate private name" as &[u8], false) };
                    return;
                }
                { let _ix12 = (p.bindings[(previous) as usize].node) as usize; let _rhs13 = item; p.nodes[_ix12].d = _rhs13; }
                { let _ix14 = (e.a) as usize; let _rhs15 = previous; p.nodes[_ix14].binding = _rhs15; }
            } else {
                { let _a16 = e.a; let _a17 = crate::js_syntax::BindingKind::Private; bind_name(p, scope, _a16, _a17, item, -1i64, 0i64) };
            }
        }
        if (((e.flags & 2048i64) != 0i64) && ((e.kind == crate::js_syntax::Kind::Field) || ((e.flags & 4096i64) != 0i64))) {
            need_static = true;
        }
        item = e.next;
    }
    if (((p.message).len() as i64) != 0i64) {
        return;
    }
    if (ctor == 0i64) {
        ctor = { let _a18 = (8519680i64 | if (x.b != 0i64) {
            262144i64
        } else { 0i64 }); class_function(p, x, _a18) };
    }
    p.nodes[(n) as usize].d = ctor;
    p.nodes[(ctor) as usize].scope = scope;
    p.nodes[(ctor) as usize].binding = fields;
    enter_function(p, ctor, scope, title);
    if (((p.message).len() as i64) != 0i64) {
        return;
    }
    let mut id: i64 = p.nodes[(ctor) as usize].ref_slot;
    p.functions[(id) as usize].fields = fields;
    p.functions[(id) as usize].class_node = n;
    capture(p, id, fields);
    let mut initializer: i64 = class_function(p, x, 16777216i64);
    p.nodes[(n) as usize].ref_slot = initializer;
    p.nodes[(initializer) as usize].binding = fields;
    { let _a19 = crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }; enter_function(p, initializer, scope, _a19) };
    if (((p.message).len() as i64) != 0i64) {
        return;
    }
    let mut instance: i64 = p.nodes[(initializer) as usize].ref_slot;
    p.functions[(instance) as usize].class_node = n;
    let mut statics: i64 = -1i64;
    if need_static {
        let mut static_fn: i64 = class_function(p, x, 16779264i64);
        p.nodes[(initializer) as usize].next = static_fn;
        { let _a20 = crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }; enter_function(p, static_fn, scope, _a20) };
        if (((p.message).len() as i64) != 0i64) {
            return;
        }
        statics = p.nodes[(static_fn) as usize].ref_slot;
        p.functions[(statics) as usize].class_node = n;
    }
    item = x.c;
    while ((item != 0i64) && (((p.message).len() as i64) == 0i64)) {
        let mut e: crate::js_syntax::Node = p.nodes[(item) as usize];
        let mut key: crate::js_syntax::Node = p.nodes[(e.a) as usize];
        let mut holder: i64 = if (((e.flags & 2048i64) != 0i64) || (e.kind == crate::js_syntax::Kind::StaticBlock)) {
            statics
        } else { instance };
        if (e.kind == crate::js_syntax::Kind::StaticBlock) {
            { let _a21 = e.a; let _a22 = p.functions[(holder) as usize].scope; walk(p, _a21, _a22) };
            item = e.next;
            continue;
        }
        if ((e.flags & 128i64) != 0i64) {
            { let _a23 = e.a; walk(p, _a23, scope) };
        }
        if ((e.kind == crate::js_syntax::Kind::Field) || ((e.flags & 4096i64) != 0i64)) {
            if ((e.flags & 4096i64) != 0i64) {
                { let _a24 = key.binding; capture(p, holder, _a24) };
            }
            if (((e.flags & 128i64) != 0i64) || (e.kind != crate::js_syntax::Kind::Field)) {
                let mut slot: i64 = internal_binding(p, scope, false);
                p.nodes[(item) as usize].ref_slot = slot;
                capture(p, holder, slot);
            }
        }
        if (e.kind == crate::js_syntax::Kind::Field) {
            { let _a25 = e.b; let _a26 = p.functions[(holder) as usize].scope; walk(p, _a25, _a26) };
        } else if (e.b != ctor) {
            { let _ix27 = (e.b) as usize; let _rhs28 = scope; p.nodes[_ix27].scope = _rhs28; }
            { let _a29 = e.b; let _a30 = if ((e.flags & 128i64) == 0i64) {
                key.tok
            } else { crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, } }; enter_function(p, _a29, scope, _a30) };
        }
        item = e.next;
    }
}

pub fn class_function(p: &mut crate::js_syntax::Tree, mut x: crate::js_syntax::Node, flags: i64) -> i64 {
    let mut body: i64 = { let _a0 = crate::js_syntax::Kind::Block; let _a1 = x.tok; crate::js_syntax::add(p, _a0, _a1, 0i64, 0i64, 0i64, 0i64, 0i64) };
    return { let _a2 = crate::js_syntax::Kind::Function; let _a3 = x.tok; let _a4 = x.end; let _a5 = (65540i64 | flags); crate::js_syntax::add(p, _a2, _a3, 0i64, 0i64, body, _a4, _a5) };
}

pub fn capture(p: &mut crate::js_syntax::Tree, owner: i64, binding: i64) -> i64 {
    let mut b: crate::js_syntax::Binding = p.bindings[(binding) as usize];
    if (b.global || (owner == b.owner)) {
        return -1i64;
    }
    let mut id: i64 = owner;
    let mut result: i64 = -1i64;
    while ((id != b.owner) && (id >= 0i64)) {
        let mut prev: i64 = capture_slot(&*(p), id, binding);
        if (prev >= 0i64) {
            if (id == owner) {
                return prev;
            }
            break;
        }
        let mut f: crate::js_syntax::Function = p.functions[(id) as usize];
        if (f.captures >= 65535i64) {
            { let _a0 = b.name; crate::js_syntax::fail_at(p, _a0, b"Too many captures" as &[u8], true) };
            return -1i64;
        }
        let mut index: i64 = ((p.captures).len() as i64);
        { let _pv1 = crate::js_syntax::Capture { binding: binding, slot: f.captures, next: 0i64, }; (p.captures).push(_pv1) };
        if (f.last_capture == 0i64) {
            p.functions[(id) as usize].first_capture = index;
        } else {
            { let _ix2 = (f.last_capture) as usize; let _rhs3 = index; p.captures[_ix2].next = _rhs3; }
        }
        p.functions[(id) as usize].last_capture = index;
        p.functions[(id) as usize].captures = (p.functions[(id) as usize].captures).wrapping_add(1i64);
        if (id == owner) {
            result = f.captures;
        }
        id = f.parent;
    }
    return result;
}

pub fn capture_slot(p: &crate::js_syntax::Tree, id: i64, binding: i64) -> i64 {
    let mut i: i64 = p.functions[(id) as usize].first_capture;
    while (i != 0i64) {
        let mut item: crate::js_syntax::Capture = p.captures[(i) as usize];
        if (item.binding == binding) {
            return item.slot;
        }
        i = item.next;
    }
    return -1i64;
}

pub fn mark_written(p: &mut crate::js_syntax::Tree, n: i64) {
    let mut x: crate::js_syntax::Node = p.nodes[(n) as usize];
    if ((x.kind == crate::js_syntax::Kind::Array) || (x.kind == crate::js_syntax::Kind::Object)) {
        let mut i: i64 = x.a;
        while (i != 0i64) {
            mark_written(p, i);
            i = p.nodes[(i) as usize].next;
        }
    } else if (x.kind == crate::js_syntax::Kind::Property) {
        { let _a0 = x.b; mark_written(p, _a0) };
    } else if ((x.kind == crate::js_syntax::Kind::Spread) || (x.kind == crate::js_syntax::Kind::Assignment)) {
        { let _a1 = x.a; mark_written(p, _a1) };
    } else {
        p.nodes[(n) as usize].flags |= 4194304i64;
    }
}

pub fn bind_super(p: &mut crate::js_syntax::Tree, n: i64, owner: i64) {
    let mut x: crate::js_syntax::Node = p.nodes[(n) as usize];
    let mut home: i64 = owner;
    while ((home >= 0i64) && p.functions[(home) as usize].arrow) {
        home = p.functions[(home) as usize].parent;
    }
    if (home < 0i64) {
        { let _a0 = x.tok; crate::js_syntax::fail_at(p, _a0, b"super outside a method" as &[u8], false) };
        return;
    }
    let mut f: crate::js_syntax::Function = p.functions[(home) as usize];
    let mut flags: i64 = p.nodes[(f.node) as usize].flags;
    if (((flags & 4i64) == 0i64) && (f.home == 0i64)) {
        { let _a1 = x.tok; crate::js_syntax::fail_at(p, _a1, b"super outside a method" as &[u8], false) };
        return;
    }
    if (f.home == 0i64) {
        let mut id: i64 = { let _a2 = crate::js_syntax::Binding { kind: crate::js_syntax::BindingKind::Home, name: crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }, scope: f.scope, owner: home, slot: -1i64, next: 0i64, node: 0i64, cell: false, fixed: false, global: false, referenced: false, initialized: false, ready: 0i64, eval_target: 0i64, lexical: false, reassigned: false, }; install_binding(p, _a2) };
        p.functions[(home) as usize].home = id;
    }
    let mut current: i64 = p.functions[(home) as usize].home;
    let mut receiver: i64 = { let _a3 = crate::js_syntax::BindingKind::Receiver; let _a4 = x.tok; implicit(p, home, _a3, _a4) };
    p.nodes[(n) as usize].binding = receiver;
    p.nodes[(n) as usize].a = current;
    capture(p, owner, receiver);
    capture(p, owner, current);
    if ((x.flags & 131072i64) != 0i64) {
        if (((flags & 262144i64) == 0i64) && !(((p.nodes[(f.node) as usize].kind == crate::js_syntax::Kind::Script) && (f.fields != 0i64)))) {
            { let _a5 = x.tok; crate::js_syntax::fail_at(p, _a5, b"super() outside a derived constructor" as &[u8], false) };
            return;
        }
        let mut target: i64 = { let _a6 = crate::js_syntax::BindingKind::Target; let _a7 = x.tok; implicit(p, home, _a6, _a7) };
        p.nodes[(n) as usize].b = target;
        capture(p, owner, target);
        let mut fields: i64 = f.fields;
        p.nodes[(n) as usize].c = fields;
        capture(p, owner, fields);
    }
}

pub fn implicit(p: &mut crate::js_syntax::Tree, id: i64, mut kind: crate::js_syntax::BindingKind, mut tok: crate::js_lexer::Token) -> i64 {
    let mut f: crate::js_syntax::Function = p.functions[(id) as usize];
    let mut previous: i64 = if (kind == crate::js_syntax::BindingKind::Arguments) {
        f.arguments
    } else if (kind == crate::js_syntax::BindingKind::Target) {
        f.target
    } else { f.receiver };
    if (previous != 0i64) {
        return previous;
    }
    let mut slot: i64 = if (kind == crate::js_syntax::BindingKind::Arguments) {
        local(p, id)
    } else { -1i64 };
    let mut index: i64 = { let _a0 = crate::js_syntax::Binding { kind: kind, name: tok, scope: f.scope, owner: id, slot: slot, next: 0i64, node: 0i64, cell: false, fixed: false, global: false, referenced: false, initialized: false, ready: 0i64, eval_target: 0i64, lexical: false, reassigned: false, }; install_binding(p, _a0) };
    if (kind == crate::js_syntax::BindingKind::Arguments) {
        p.functions[(id) as usize].arguments = index;
    } else if (kind == crate::js_syntax::BindingKind::Target) {
        p.functions[(id) as usize].target = index;
    } else {
        p.functions[(id) as usize].receiver = index;
    }
    return index;
}

pub fn resolve_references(p: &mut crate::js_syntax::Tree) {
    for i in (1i64)..(((p.nodes).len() as i64)) {
        let mut x: crate::js_syntax::Node = p.nodes[(i) as usize];
        if ((x.flags & 2097152i64) == 0i64) {
            continue;
        }
        let mut owner: i64 = p.scopes[(x.scope) as usize].owner;
        if ((x.kind == crate::js_syntax::Kind::Name) && ((x.flags & 4096i64) == 0i64)) {
            let name: &[u8] = { let _a0 = x.tok; crate::js_syntax::text(&*(p), _a0) };
            if (crate::js_syntax::keyword(name) || (p.functions[(owner) as usize].strict && (strict_word(name) || (((x.flags & 4194304i64) != 0i64) && ((&(name)[..] == &(b"eval" as &[u8])[..]) || (&(name)[..] == &(b"arguments" as &[u8])[..])))))) {
                { let _a1 = x.tok; crate::js_syntax::fail_at(p, _a1, b"Invalid identifier" as &[u8], false) };
                return;
            }
        }
        let mut index: i64 = lookup(p, i);
        p.nodes[(i) as usize].binding = index;
        if (index == 0i64) {
            continue;
        }
        let mut b: crate::js_syntax::Binding = p.bindings[(index) as usize];
        p.bindings[(index) as usize].referenced = true;
        if ((x.flags & 4194304i64) != 0i64) {
            p.bindings[(index) as usize].reassigned = true;
        }
        if b.global {
            continue;
        }
        if (b.owner != owner) {
            if (((((b.kind != crate::js_syntax::BindingKind::External) && (b.kind != crate::js_syntax::BindingKind::Receiver)) && (b.kind != crate::js_syntax::BindingKind::Target)) && (b.kind != crate::js_syntax::BindingKind::Self_)) && (b.kind != crate::js_syntax::BindingKind::Private)) {
                let mut child: i64 = owner;
                while ((p.functions[(child) as usize].parent != b.owner) && (p.functions[(child) as usize].parent >= 0i64)) {
                    child = p.functions[(child) as usize].parent;
                }
                let mut boundary: crate::js_syntax::Node = p.nodes[(p.functions[(child) as usize].node) as usize];
                let mut parameter: bool = ((b.kind == crate::js_syntax::BindingKind::Parameter) && p.functions[(b.owner) as usize].simple);
                if (!(parameter) && ((!(b.fixed) || (b.ready >= boundary.start)) || ((boundary.flags & 2i64) != 0i64))) {
                    p.bindings[(index) as usize].cell = true;
                }
            }
            let mut slot: i64 = capture(p, owner, index);
            p.nodes[(i) as usize].ref_slot = slot;
        }
        if ((b.ready > x.start) || ((((x.flags & 4194304i64) != 0i64) && b.fixed) && (b.kind != crate::js_syntax::BindingKind::Self_))) {
            p.bindings[(index) as usize].cell = true;
        }
    }
    for &c in (p.captures)[..].iter() {
        if (p.bindings[(c.binding) as usize].reassigned && (p.bindings[(c.binding) as usize].kind == crate::js_syntax::BindingKind::Parameter)) {
            { let _ix2 = (c.binding) as usize; let _rhs3 = true; p.bindings[_ix2].cell = _rhs3; }
        }
    }
    for id in 0i64..(((p.functions).len() as i64)) {
        let mut f: crate::js_syntax::Function = bbp_rt::idx_nobc(&(p.functions)[..], (id) as usize);
        if ((((f.arguments == 0i64) || f.strict) || !(f.simple)) || f.arrow) {
            continue;
        }
        p.functions[(id) as usize].mapped = true;
        let mut i: i64 = p.scopes[(f.scope) as usize].head;
        while (i != 0i64) {
            let mut b: crate::js_syntax::Binding = p.bindings[(i) as usize];
            if (b.kind == crate::js_syntax::BindingKind::Parameter) {
                p.bindings[(i) as usize].cell = true;
            }
            i = b.next;
        }
    }
}

pub fn lookup(p: &mut crate::js_syntax::Tree, n: i64) -> i64 {
    let mut x: crate::js_syntax::Node = p.nodes[(n) as usize];
    let mut scope: i64 = x.scope;
    let mut special: bool = ((x.kind == crate::js_syntax::Kind::This) || (x.kind == crate::js_syntax::Kind::NewTarget));
    let mut args: bool = ((x.kind == crate::js_syntax::Kind::Name) && (&(crate::js_syntax::spelling(&*(p), n))[..] == &(b"arguments" as &[u8])[..]));
    while (scope > 0i64) {
        let mut owner: i64 = p.scopes[(scope) as usize].owner;
        let mut f: crate::js_syntax::Function = p.functions[(owner) as usize];
        if !(special) {
            let mut index: i64 = { let _a0 = x.tok; let _a1 = ((x.flags & 4096i64) != 0i64); name_in(&*(p), scope, _a0, _a1) };
            if (index != 0i64) {
                return index;
            }
            let mut env: i64 = p.scopes[(scope) as usize].environment;
            if ((env != 0i64) && ((x.flags & 4096i64) == 0i64)) {
                p.nodes[(n) as usize].flags |= 33554432i64;
                { let _a2 = p.scopes[(x.scope) as usize].owner; capture(p, _a2, env) };
            }
        }
        if ((scope == f.scope) && !(f.arrow)) {
            if (x.kind == crate::js_syntax::Kind::This) {
                return { let _a3 = crate::js_syntax::BindingKind::Receiver; let _a4 = x.tok; implicit(p, owner, _a3, _a4) };
            }
            if (p.nodes[(f.node) as usize].kind != crate::js_syntax::Kind::Script) {
                if args {
                    return { let _a5 = crate::js_syntax::BindingKind::Arguments; let _a6 = x.tok; implicit(p, owner, _a5, _a6) };
                }
                if (x.kind == crate::js_syntax::Kind::NewTarget) {
                    return { let _a7 = crate::js_syntax::BindingKind::Target; let _a8 = x.tok; implicit(p, owner, _a7, _a8) };
                }
            }
            if ((x.kind == crate::js_syntax::Kind::NewTarget) && (f.target != 0i64)) {
                return f.target;
            }
            if (x.kind == crate::js_syntax::Kind::NewTarget) {
                { let _a9 = x.tok; crate::js_syntax::fail_at(p, _a9, b"new.target outside a function" as &[u8], false) };
                return 0i64;
            }
        }
        scope = p.scopes[(scope) as usize].parent;
    }
    if ((x.flags & 4096i64) != 0i64) {
        { let _a10 = x.tok; crate::js_syntax::fail_at(p, _a10, b"Unknown private name" as &[u8], false) };
    }
    return 0i64;
}

