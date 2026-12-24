// Emitted from crates/big-boy-pants-js/src/js_ops.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub fn place(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, index: i64) {
    let mut b: crate::js_syntax::Binding = p.bindings[(index) as usize];
    if (b.owner != o.id) {
        let mut slot: i64 = { let _a0 = o.id; crate::js_bind::capture_slot(&*(p), _a0, index) };
        if (slot < 0i64) {
            { let _a1 = b.name; crate::js_syntax::fail_at(p, _a1, b"Missing closure capture" as &[u8], true) };
            return;
        }
        crate::js_image::emit(o, 46i64, slot);
    } else if ((b.kind == crate::js_syntax::BindingKind::Self_) || (b.kind == crate::js_syntax::BindingKind::Home)) {
        crate::js_image::emit(o, 45i64, 0i64);
    } else if (b.kind == crate::js_syntax::BindingKind::Target) {
        crate::js_image::emit(o, 154i64, 0i64);
    } else if (b.kind == crate::js_syntax::BindingKind::Receiver) {
        if (p.nodes[(p.functions[(o.id) as usize].node) as usize].kind == crate::js_syntax::Kind::Script) {
            crate::js_image::emit(o, 105i64, 0i64);
        } else {
            { let _a2 = if o.strict {
                145i64
            } else { 86i64 }; crate::js_image::emit(o, _a2, 0i64) };
        }
    } else {
        { let _a3 = b.slot; crate::js_image::emit(o, 3i64, _a3) };
    }
}

pub fn init_scope(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, scope: i64) {
    let mut f: crate::js_syntax::Function = p.functions[(o.id) as usize];
    if p.scopes[(scope) as usize].variables {
        let mut env: i64 = p.scopes[(scope) as usize].environment;
        crate::js_image::emit(o, 47i64, 0i64);
        crate::js_image::emit(o, 6i64, 0i64);
        crate::js_image::emit(o, 16i64, 0i64);
        crate::js_image::emit(o, 48i64, 0i64);
        { let _a0 = p.bindings[(env) as usize].slot; crate::js_image::emit(o, 4i64, _a0) };
    }
    if ((scope == f.scope) && (f.arguments != 0i64)) {
        { let _a1 = if f.mapped {
            199i64
        } else { 101i64 }; crate::js_image::emit(o, _a1, 0i64) };
        { let _a2 = p.bindings[(f.arguments) as usize].slot; crate::js_image::emit(o, 4i64, _a2) };
    }
    let mut first: i64 = p.scopes[(scope) as usize].head;
    let mut i: i64 = first;
    while (i != 0i64) {
        let mut b: crate::js_syntax::Binding = p.bindings[(i) as usize];
        i = b.next;
        if (b.global && ((b.kind == crate::js_syntax::BindingKind::Function) || (b.kind == crate::js_syntax::BindingKind::Var))) {
            { let _a3 = b.name; crate::js_image::name_op(p, o, 144i64, _a3) };
            { let _a4 = if (b.kind == crate::js_syntax::BindingKind::Function) {
                141i64
            } else { 140i64 }; let _a5 = b.name; crate::js_image::name_op(p, o, _a4, _a5) };
        }
    }
    i = first;
    while (i != 0i64) {
        let mut b: crate::js_syntax::Binding = p.bindings[(i) as usize];
        i = b.next;
        if b.global {
            if ((b.kind == crate::js_syntax::BindingKind::Let) || (b.kind == crate::js_syntax::BindingKind::Const)) {
                crate::js_image::emit(o, 47i64, 0i64);
                { let _a6 = if b.fixed {
                    138i64
                } else { 137i64 }; let _a7 = b.name; crate::js_image::name_op(p, o, _a6, _a7) };
                crate::js_image::emit(o, 5i64, 0i64);
            } else {
                { let _a8 = if (b.kind == crate::js_syntax::BindingKind::Function) {
                    110i64
                } else { 109i64 }; let _a9 = b.name; crate::js_image::name_op(p, o, _a8, _a9) };
            }
            continue;
        }
        if (b.eval_target != 0i64) {
            if (p.bindings[(b.eval_target) as usize].kind == crate::js_syntax::BindingKind::Internal) {
                { let _a10 = b.name; crate::js_image::name_op(p, o, 1i64, _a10) };
                { let _a11 = b.eval_target; place(p, o, _a11) };
                crate::js_image::emit(o, 49i64, 0i64);
                crate::js_image::emit(o, 98i64, 0i64);
                crate::js_image::emit(o, 12i64, 0i64);
                let mut exists: i64 = crate::js_image::emit(o, 14i64, 0i64);
                { let _a12 = b.eval_target; place(p, o, _a12) };
                crate::js_image::emit(o, 49i64, 0i64);
                crate::js_image::emit(o, 2i64, 0i64);
                { let _a13 = b.name; crate::js_image::name_op(p, o, 80i64, _a13) };
                crate::js_image::emit(o, 5i64, 0i64);
                crate::js_image::patch(o, exists, -1i64);
            }
            continue;
        }
        if (!(b.cell) || (f.mapped && (b.kind == crate::js_syntax::BindingKind::Parameter))) {
            continue;
        }
        { let _a14 = if b.fixed {
            197i64
        } else { 47i64 }; crate::js_image::emit(o, _a14, 0i64) };
        if ((((b.kind == crate::js_syntax::BindingKind::Parameter) && f.simple) || (b.kind == crate::js_syntax::BindingKind::Var)) || (b.kind == crate::js_syntax::BindingKind::Arguments)) {
            crate::js_image::emit(o, 6i64, 0i64);
            { let _a15 = b.slot; crate::js_image::emit(o, 3i64, _a15) };
            crate::js_image::emit(o, 48i64, 0i64);
        }
        { let _a16 = b.slot; crate::js_image::emit(o, 4i64, _a16) };
    }
    i = first;
    while (i != 0i64) {
        let mut b: crate::js_syntax::Binding = p.bindings[(i) as usize];
        if (b.kind == crate::js_syntax::BindingKind::Function) {
            { let _a17 = b.node; closure(p, o, _a17, false) };
            { let _a18 = b.name; store_name(p, o, _a18, i, true, false) };
        }
        i = b.next;
    }
}

pub fn closure(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, n: i64, method: bool) {
    let mut id: i64 = p.nodes[(n) as usize].ref_slot;
    if (id < 0i64) {
        { let _a0 = p.nodes[(n) as usize].tok; crate::js_syntax::fail_at(p, _a0, b"Missing function body" as &[u8], true) };
        return;
    }
    let mut i: i64 = p.functions[(id) as usize].first_capture;
    while (i != 0i64) {
        let mut c: crate::js_syntax::Capture = p.captures[(i) as usize];
        { let _a1 = c.binding; place(p, o, _a1) };
        i = c.next;
    }
    let mut child: i64 = (((o.children).len() as i64)).wrapping_sub(o.children_start);
    { let _pv2 = ((id) as u32); (o.children).push(_pv2) };
    { let _a3 = if method {
        102i64
    } else { 43i64 }; crate::js_image::emit(o, _a3, child) };
}

pub fn store_name(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut name: crate::js_lexer::Token, index: i64, init: bool, keep: bool) {
    let mut b: crate::js_syntax::Binding = p.bindings[(index) as usize];
    if (b.eval_target != 0i64) {
        let mut target: crate::js_syntax::Binding = p.bindings[(b.eval_target) as usize];
        let mut saved: i64 = crate::js_image::temp(o);
        crate::js_image::emit(o, 4i64, saved);
        { let _a0 = b.eval_target; place(p, o, _a0) };
        if (target.kind == crate::js_syntax::BindingKind::Internal) {
            crate::js_image::emit(o, 49i64, 0i64);
            crate::js_image::emit(o, 3i64, saved);
            crate::js_image::name_op(p, o, 80i64, name);
            if !(keep) {
                crate::js_image::emit(o, 5i64, 0i64);
            }
        } else {
            crate::js_image::emit(o, 3i64, saved);
            crate::js_image::emit(o, 50i64, 0i64);
            if keep {
                crate::js_image::emit(o, 3i64, saved);
            }
        }
        return;
    }
    if ((index == 0i64) || b.global) {
        if ((init && b.global) && ((b.kind == crate::js_syntax::BindingKind::Let) || (b.kind == crate::js_syntax::BindingKind::Const))) {
            if keep {
                crate::js_image::emit(o, 6i64, 0i64);
            }
            crate::js_image::name_op(p, o, 139i64, name);
        } else {
            { let _a1 = if o.strict {
                150i64
            } else { 108i64 }; crate::js_image::name_op(p, o, _a1, name) };
            if !(keep) {
                crate::js_image::emit(o, 5i64, 0i64);
            }
        }
    } else if (b.kind == crate::js_syntax::BindingKind::Self_) {
        if o.strict {
            crate::js_image::emit(o, 5i64, 0i64);
            crate::js_image::emit(o, 42i64, 2i64);
        }
        if !(keep) {
            crate::js_image::emit(o, 5i64, 0i64);
        }
    } else if b.cell {
        let mut saved: i64 = crate::js_image::temp(o);
        if keep {
            crate::js_image::emit(o, 6i64, 0i64);
        }
        crate::js_image::emit(o, 4i64, saved);
        place(p, o, index);
        crate::js_image::emit(o, 3i64, saved);
        { let _a2 = if init {
            48i64
        } else { 50i64 }; crate::js_image::emit(o, _a2, 0i64) };
    } else {
        if (b.owner != o.id) {
            crate::js_syntax::fail_at(p, name, b"Unwritable closure capture" as &[u8], true);
            return;
        }
        if keep {
            crate::js_image::emit(o, 6i64, 0i64);
        }
        { let _a3 = b.slot; crate::js_image::emit(o, 4i64, _a3) };
    }
}

pub fn read_name(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut x: crate::js_syntax::Node, allow_missing: bool) {
    if ((x.flags & 33554432i64) != 0i64) {
        select_environment(p, o, x);
        read_selected(p, o, x, allow_missing, false);
        return;
    }
    read_static(p, o, x, allow_missing);
}

pub fn select_environment(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut x: crate::js_syntax::Node) {
    let mut stop: i64 = if (x.binding != 0i64) {
        p.bindings[(x.binding) as usize].scope
    } else { 0i64 };
    let mut scope: i64 = x.scope;
    let mut selected: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let mut name: i64 = { let _a0 = x.tok; crate::js_image::name_index(p, o, _a0) };
    let mut symbol: i64 = crate::js_image::constant_index(o, 6i64, 7i64, 0i64);
    while ((scope != 0i64) && (scope != stop)) {
        let mut env: i64 = p.scopes[(scope) as usize].environment;
        let mut variables: bool = p.scopes[(scope) as usize].variables;
        scope = p.scopes[(scope) as usize].parent;
        if (env == 0i64) {
            continue;
        }
        crate::js_image::emit(o, 1i64, name);
        place(p, o, env);
        if variables {
            crate::js_image::emit(o, 49i64, 0i64);
        }
        crate::js_image::emit(o, 98i64, 0i64);
        let mut absent: i64 = crate::js_image::emit(o, 14i64, 0i64);
        if variables {
            place(p, o, env);
            let mut chosen: i64 = crate::js_image::emit(o, 13i64, 0i64);
            (selected).push(chosen);
            crate::js_image::patch(o, absent, -1i64);
            continue;
        }
        place(p, o, env);
        crate::js_image::emit(o, 1i64, symbol);
        crate::js_image::emit(o, 90i64, 0i64);
        crate::js_image::emit(o, 6i64, 0i64);
        crate::js_image::emit(o, 175i64, 0i64);
        let mut primitive: i64 = crate::js_image::emit(o, 14i64, 0i64);
        crate::js_image::emit(o, 79i64, name);
        crate::js_image::emit(o, 12i64, 0i64);
        let mut blocked: i64 = crate::js_image::emit(o, 14i64, 0i64);
        let mut found: i64 = crate::js_image::emit(o, 13i64, 0i64);
        crate::js_image::patch(o, primitive, -1i64);
        crate::js_image::emit(o, 5i64, 0i64);
        crate::js_image::patch(o, found, -1i64);
        place(p, o, env);
        let mut end: i64 = crate::js_image::emit(o, 13i64, 0i64);
        (selected).push(end);
        crate::js_image::patch(o, absent, -1i64);
        crate::js_image::patch(o, blocked, -1i64);
    }
    crate::js_image::emit(o, 2i64, 0i64);
    for &jump in (selected)[..].iter() {
        crate::js_image::patch(o, jump, -1i64);
    }
}

pub fn read_selected(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut x: crate::js_syntax::Node, allow_missing: bool, receiver: bool) {
    crate::js_image::emit(o, 6i64, 0i64);
    let mut fallback: i64 = crate::js_image::emit(o, 14i64, 0i64);
    selected_object(o, receiver);
    check_selected(p, o, x);
    { let _a0 = x.tok; crate::js_image::name_op(p, o, 79i64, _a0) };
    let mut end: i64 = crate::js_image::emit(o, 13i64, 0i64);
    crate::js_image::patch(o, fallback, -1i64);
    if !(receiver) {
        crate::js_image::emit(o, 5i64, 0i64);
    }
    read_static(p, o, x, allow_missing);
    crate::js_image::patch(o, end, -1i64);
}

pub fn selected_object(o: &mut crate::js_image::Output, receiver: bool) {
    crate::js_image::emit(o, 6i64, 0i64);
    crate::js_image::emit(o, 174i64, 0i64);
    let mut object: i64 = crate::js_image::emit(o, 14i64, 0i64);
    if receiver {
        let mut env: i64 = crate::js_image::temp(o);
        crate::js_image::emit(o, 4i64, env);
        crate::js_image::emit(o, 2i64, 0i64);
        crate::js_image::emit(o, 3i64, env);
    }
    crate::js_image::emit(o, 49i64, 0i64);
    let mut done: i64 = crate::js_image::emit(o, 13i64, 0i64);
    crate::js_image::patch(o, object, -1i64);
    if receiver {
        crate::js_image::emit(o, 6i64, 0i64);
    }
    crate::js_image::patch(o, done, -1i64);
}

pub fn check_selected(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut x: crate::js_syntax::Node) {
    if !(o.strict) {
        return;
    }
    let mut slot: i64 = crate::js_image::temp(o);
    crate::js_image::emit(o, 6i64, 0i64);
    crate::js_image::emit(o, 4i64, slot);
    { let _a0 = x.tok; crate::js_image::name_op(p, o, 1i64, _a0) };
    crate::js_image::emit(o, 3i64, slot);
    crate::js_image::emit(o, 98i64, 0i64);
    crate::js_image::emit(o, 12i64, 0i64);
    let mut valid: i64 = crate::js_image::emit(o, 14i64, 0i64);
    crate::js_image::emit(o, 42i64, 0i64);
    crate::js_image::emit(o, 5i64, 0i64);
    crate::js_image::patch(o, valid, -1i64);
}

pub fn read_static(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut x: crate::js_syntax::Node, allow_missing: bool) {
    if ((x.binding == 0i64) || p.bindings[(x.binding) as usize].global) {
        if (&({ let _a0 = x.tok; crate::js_syntax::text(&*(p), _a0) })[..] == &(b"__rt" as &[u8])[..]) {
            { let _a1 = x.tok; crate::js_syntax::fail_at(p, _a1, b"An intrinsic must be called directly" as &[u8], false) };
            return;
        }
        { let _a2 = if allow_missing {
            107i64
        } else { 106i64 }; let _a3 = x.tok; crate::js_image::name_op(p, o, _a2, _a3) };
        return;
    }
    { let _a4 = x.binding; place(p, o, _a4) };
    if p.bindings[(x.binding) as usize].cell {
        crate::js_image::emit(o, 49i64, 0i64);
    }
    if ((x.kind == crate::js_syntax::Kind::This) && ((p.bindings[(x.binding) as usize].owner < 0i64) || ((p.nodes[(p.functions[(p.bindings[(x.binding) as usize].owner) as usize].node) as usize].flags & 262144i64) != 0i64))) {
        crate::js_image::emit(o, 161i64, 0i64);
    }
}

pub fn intrinsic(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut key: crate::js_lexer::Token, first: i64, argc: i64) -> (i64, i64) {
    let name_buf = bbp_rt::ArenaVec::from_slice(crate::js_syntax::text(&*(p), key));
    let name: &[u8] = &name_buf[..];
    let mut op: i64 = intrinsic_opcode(name);
    let mut operand: i64 = 0i64;
    let mut valid: bool = true;
    if (op == 194i64) {
        while ((crate::export_schema::export_form_arity(operand) >= 0i64) && (&(crate::export_schema::export_form_op_name(operand))[..] != &(name)[..])) {
            operand = (operand).wrapping_add(1i64);
        }
        if (crate::export_schema::export_form_arity(operand) < 0i64) {
            crate::js_syntax::fail_at(p, key, &({ let mut _out = bbp_rt::ArenaVec::<u8>::new(); bbp_rt::fmt_write(&mut _out, &(b"Unknown intrinsic '__rt." as &[u8])); bbp_rt::fmt_write(&mut _out, &(name)); bbp_rt::fmt_write(&mut _out, &(b"'" as &[u8])); _out })[..], false);
            return (op, 0i64);
        }
        valid = (argc == crate::export_schema::export_form_arity(operand));
    } else if (op == 17i64) {
        valid = ((argc == 2i64) && (p.nodes[(first) as usize].tok.kind == crate::js_lexer::Lexeme::Number));
        if valid {
            let mut n: f64 = { let _a0 = p.nodes[(first) as usize].tok; let _a1 = o.strict; crate::js_image::numeric_value(p, _a0, _a1) };
            valid = (((n >= 0.0f64) && (n <= 65535.0f64)) && (((((n) as i64)) as f64) == n));
            if valid {
                operand = ((n) as i64);
            }
        }
    } else if (op == 83i64) {
        valid = (argc >= 2i64);
        operand = (argc).wrapping_sub(2i64);
    } else if ((op == 19i64) || (op == 193i64)) {
        valid = (bbp_rt::euclid_mod(argc, 2i64) == 0i64);
        operand = (argc / 2i64);
    } else if (((((op == 18i64) || (op == 192i64)) || (op == 191i64)) || (op == 195i64)) || (op == 196i64)) {
        operand = argc;
    } else {
        valid = (argc == (crate::export_schema::export_stack_effect(op) & 255i64));
    }
    if !(valid) {
        crate::js_syntax::fail_at(p, key, &({ let mut _out = bbp_rt::ArenaVec::<u8>::new(); bbp_rt::fmt_write(&mut _out, &(b"Invalid arguments to '__rt." as &[u8])); bbp_rt::fmt_write(&mut _out, &(name)); bbp_rt::fmt_write(&mut _out, &(b"'" as &[u8])); _out })[..], false);
    }
    return (op, operand);
}

pub fn intrinsic_opcode(name: &[u8]) -> i64 {
    if (&(name)[..] == &(b"call" as &[u8])[..]) {
        return 83i64;
    }
    if (&(name)[..] == &(b"effect" as &[u8])[..]) {
        return 17i64;
    }
    if (&(name)[..] == &(b"vector" as &[u8])[..]) {
        return 18i64;
    }
    if (&(name)[..] == &(b"map" as &[u8])[..]) {
        return 19i64;
    }
    if (&(name)[..] == &(b"count" as &[u8])[..]) {
        return 20i64;
    }
    if (&(name)[..] == &(b"nth" as &[u8])[..]) {
        return 21i64;
    }
    if (&(name)[..] == &(b"get" as &[u8])[..]) {
        return 22i64;
    }
    if (&(name)[..] == &(b"getOr" as &[u8])[..]) {
        return 23i64;
    }
    if (&(name)[..] == &(b"assoc" as &[u8])[..]) {
        return 24i64;
    }
    if (&(name)[..] == &(b"dissoc" as &[u8])[..]) {
        return 25i64;
    }
    if (&(name)[..] == &(b"conj" as &[u8])[..]) {
        return 26i64;
    }
    if (&(name)[..] == &(b"popLast" as &[u8])[..]) {
        return 27i64;
    }
    if (&(name)[..] == &(b"vectorBuilder" as &[u8])[..]) {
        return 28i64;
    }
    if (&(name)[..] == &(b"mapBuilder" as &[u8])[..]) {
        return 29i64;
    }
    if (&(name)[..] == &(b"builderConj" as &[u8])[..]) {
        return 30i64;
    }
    if (&(name)[..] == &(b"builderAssoc" as &[u8])[..]) {
        return 31i64;
    }
    if (&(name)[..] == &(b"freeze" as &[u8])[..]) {
        return 32i64;
    }
    if (&(name)[..] == &(b"atomNew" as &[u8])[..]) {
        return 51i64;
    }
    if (&(name)[..] == &(b"atomLoad" as &[u8])[..]) {
        return 52i64;
    }
    if (&(name)[..] == &(b"atomCas" as &[u8])[..]) {
        return 53i64;
    }
    if (&(name)[..] == &(b"reduce" as &[u8])[..]) {
        return 61i64;
    }
    if (&(name)[..] == &(b"need" as &[u8])[..]) {
        return 54i64;
    }
    if (&(name)[..] == &(b"needAll" as &[u8])[..]) {
        return 62i64;
    }
    if (&(name)[..] == &(b"formList" as &[u8])[..]) {
        return 191i64;
    }
    if (&(name)[..] == &(b"formVector" as &[u8])[..]) {
        return 192i64;
    }
    if (&(name)[..] == &(b"formMap" as &[u8])[..]) {
        return 193i64;
    }
    if (&(name)[..] == &(b"formSet" as &[u8])[..]) {
        return 195i64;
    }
    if (&(name)[..] == &(b"structNew" as &[u8])[..]) {
        return 196i64;
    }
    return 194i64;
}

pub fn logical_jump(o: &mut crate::js_image::Output, op: &[u8]) -> i64 {
    crate::js_image::emit(o, 6i64, 0i64);
    if ((&(op)[..] == &(b"||" as &[u8])[..]) || (&(op)[..] == &(b"||=" as &[u8])[..])) {
        crate::js_image::emit(o, 12i64, 0i64);
    } else if ((&(op)[..] == &(b"??" as &[u8])[..]) || (&(op)[..] == &(b"??=" as &[u8])[..])) {
        crate::js_image::push_null(o);
        crate::js_image::emit(o, 41i64, 0i64);
    }
    let mut jump: i64 = crate::js_image::emit(o, 14i64, 0i64);
    crate::js_image::emit(o, 5i64, 0i64);
    return jump;
}

pub fn binary_op(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, op: &[u8]) {
    if (&(op)[..] == &(b"+" as &[u8])[..]) {
        crate::js_image::emit(o, 73i64, 0i64);
        return;
    }
    if (&(op)[..] == &(b"<" as &[u8])[..]) {
        crate::js_image::emit(o, 74i64, 0i64);
        return;
    }
    if (&(op)[..] == &(b">" as &[u8])[..]) {
        crate::js_image::emit(o, 75i64, 0i64);
        return;
    }
    if (&(op)[..] == &(b"<=" as &[u8])[..]) {
        crate::js_image::emit(o, 76i64, 0i64);
        return;
    }
    if (&(op)[..] == &(b">=" as &[u8])[..]) {
        crate::js_image::emit(o, 77i64, 0i64);
        return;
    }
    if (&(op)[..] == &(b"instanceof" as &[u8])[..]) {
        crate::js_image::emit(o, 96i64, 0i64);
        return;
    }
    if (&(op)[..] == &(b"in" as &[u8])[..]) {
        crate::js_image::emit(o, 98i64, 0i64);
        return;
    }
    if ((((&(op)[..] == &(b"==" as &[u8])[..]) || (&(op)[..] == &(b"!=" as &[u8])[..])) || (&(op)[..] == &(b"===" as &[u8])[..])) || (&(op)[..] == &(b"!==" as &[u8])[..])) {
        { let _a0 = if (((op).len() as i64) == 3i64) {
            11i64
        } else { 41i64 }; crate::js_image::emit(o, _a0, 0i64) };
        if (op[(0i64) as usize] == 33u8) {
            crate::js_image::emit(o, 12i64, 0i64);
        }
        return;
    }
    crate::js_image::emit(o, 37i64, 0i64);
    if (&(op)[..] == &(b"-" as &[u8])[..]) {
        crate::js_image::emit(o, 8i64, 0i64);
    } else if (&(op)[..] == &(b"*" as &[u8])[..]) {
        crate::js_image::emit(o, 9i64, 0i64);
    } else if (&(op)[..] == &(b"/" as &[u8])[..]) {
        crate::js_image::emit(o, 33i64, 0i64);
    } else if (&(op)[..] == &(b"%" as &[u8])[..]) {
        crate::js_image::emit(o, 34i64, 0i64);
    } else if (&(op)[..] == &(b"**" as &[u8])[..]) {
        crate::js_image::emit(o, 70i64, 0i64);
    } else if (&(op)[..] == &(b"|" as &[u8])[..]) {
        crate::js_image::emit(o, 64i64, 0i64);
    } else if (&(op)[..] == &(b"^" as &[u8])[..]) {
        crate::js_image::emit(o, 65i64, 0i64);
    } else if (&(op)[..] == &(b"&" as &[u8])[..]) {
        crate::js_image::emit(o, 63i64, 0i64);
    } else if (&(op)[..] == &(b"<<" as &[u8])[..]) {
        crate::js_image::emit(o, 66i64, 0i64);
    } else if (&(op)[..] == &(b">>" as &[u8])[..]) {
        crate::js_image::emit(o, 67i64, 0i64);
    } else if (&(op)[..] == &(b">>>" as &[u8])[..]) {
        crate::js_image::emit(o, 68i64, 0i64);
    } else {
        { let _a1 = o.token; crate::js_syntax::fail_at(p, _a1, b"Unsupported binary operator" as &[u8], true) };
    }
}

pub fn store_selected(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut x: crate::js_syntax::Node, keep: bool) {
    let mut value: i64 = crate::js_image::temp(o);
    crate::js_image::emit(o, 4i64, value);
    crate::js_image::emit(o, 6i64, 0i64);
    let mut fallback: i64 = crate::js_image::emit(o, 14i64, 0i64);
    selected_object(o, false);
    check_selected(p, o, x);
    crate::js_image::emit(o, 3i64, value);
    { let _a0 = if o.strict {
        151i64
    } else { 80i64 }; let _a1 = x.tok; crate::js_image::name_op(p, o, _a0, _a1) };
    if !(keep) {
        crate::js_image::emit(o, 5i64, 0i64);
    }
    let mut end: i64 = crate::js_image::emit(o, 13i64, 0i64);
    crate::js_image::patch(o, fallback, -1i64);
    crate::js_image::emit(o, 5i64, 0i64);
    crate::js_image::emit(o, 3i64, value);
    { let _a2 = x.tok; let _a3 = x.binding; store_name(p, o, _a2, _a3, false, keep) };
    crate::js_image::patch(o, end, -1i64);
}

