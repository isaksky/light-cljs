// Emitted from crates/big-boy-pants-js/src/js_lower.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub fn compile_runtime(out: &mut bbp_rt::ArenaVec<u8>, units: &[u16], mut mode: crate::js_syntax::Mode, strict: bool, parameter_units: i64, site: &[u8]) -> (bool, bool) {
    let mut p: crate::js_syntax::Tree = crate::js_syntax::Tree { external: bbp_rt::ArenaVec::new(), site: bbp_rt::ArenaVec::new(), parameter_end: 0i64, source: bbp_rt::ArenaVec::new(), cur: crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }, previous: 0i64, root: 0i64, message: bbp_rt::ArenaVec::new(), error_at: 0i64, refused: false, nodes: bbp_rt::ArenaVec::new(), scopes: bbp_rt::ArenaVec::new(), bindings: bbp_rt::ArenaVec::new(), functions: bbp_rt::ArenaVec::new(), captures: bbp_rt::ArenaVec::new(), depth: 0i64, in_function: false, context: 0i64, no_in: false, mode: mode, inherited_strict: strict, };
    (p.site).append_slice(&(site)[..]);
    let mut bytes: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    if (mode == crate::js_syntax::Mode::DynamicFunction) {
        if ((parameter_units > ((units).len() as i64)) || (parameter_units < 1i64)) {
            (out).append_slice(&(b"Invalid parameter boundary" as &[u8])[..]);
            return (false, false);
        }
        crate::js_lexer::encode_source(&mut bytes, &(units)[..(parameter_units) as usize]);
        p.parameter_end = ((bytes).len() as i64);
        crate::js_lexer::encode_source(&mut bytes, &(units)[(parameter_units) as usize..]);
    } else {
        crate::js_lexer::encode_source(&mut bytes, units);
    }
    if !(compile(&mut p, &(bytes)[..], out)) {
        (out).clear();
        (out).append_slice(&(&(p.message)[..])[..]);
        return (false, p.refused);
    }
    return (true, false);
}

pub fn compile(p: &mut crate::js_syntax::Tree, source: &[u8], out: &mut bbp_rt::ArenaVec<u8>) -> bool {
    if (p.mode == crate::js_syntax::Mode::DirectEval) {
        if ((((p.site).len() as i64) < 8i64) || (&(&(p.site)[..(4i64) as usize])[..] != &(b"GSE1" as &[u8])[..])) {
            { let _a0 = crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }; crate::js_syntax::fail_at(p, _a0, b"Unknown direct eval site" as &[u8], true) };
            return false;
        }
        p.inherited_strict = (crate::program::word(&(p.site)[..], 4i64) != 0i64);
    }
    if !(crate::js_parser::parse(p, source)) {
        return false;
    }
    if (p.mode == crate::js_syntax::Mode::DynamicFunction) {
        let mut first: i64 = p.nodes[(p.root) as usize].a;
        let mut f: crate::js_syntax::Node = p.nodes[(first) as usize];
        if (((f.kind != crate::js_syntax::Kind::Function) || (f.next != 0i64)) || (p.nodes[(f.c) as usize].tok.start != (p.parameter_end).wrapping_add(1i64))) {
            { let _a1 = f.tok; crate::js_syntax::fail_at(p, _a1, b"Invalid function parameters" as &[u8], false) };
            return false;
        }
        p.nodes[(first) as usize].flags &= -3i64;
        p.root = first;
    }
    return (crate::js_eval::bind(p) && lower(p, out));
}

pub fn lower(p: &mut crate::js_syntax::Tree, out: &mut bbp_rt::ArenaVec<u8>) -> bool {
    let mut o: crate::js_image::Output = crate::js_image::Output { rows: bbp_rt::ArenaVec::new(), constants: bbp_rt::ArenaVec::new(), children: bbp_rt::ArenaVec::new(), ops: bbp_rt::ArenaVec::new(), units: bbp_rt::ArenaVec::new(), sites: bbp_rt::ArenaVec::new(), sources: bbp_rt::ArenaVec::new(), records: bbp_rt::ArenaVec::new(), patterns: bbp_rt::ArenaVec::new(), pattern_ops: bbp_rt::ArenaVec::new(), pattern_units: bbp_rt::ArenaVec::new(), id: 0i64, pc: 0i64, locals: 0i64, strict: false, constants_start: 0i64, children_start: 0i64, ops_start: 0i64, token: crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }, jumps: bbp_rt::ArenaVec::new(), controls: bbp_rt::ArenaVec::new(), early: bbp_rt::ArenaVec::new(), excluded: bbp_rt::ArenaVec::new(), handlers: bbp_rt::ArenaVec::new(), invalid: false, const_buckets: bbp_rt::ArenaVec::new(), };
    for id in 0i64..(((p.functions).len() as i64)) {
        lower_function(p, &mut o, id);
        if (((p.message).len() as i64) != 0i64) {
            return false;
        }
    }
    crate::js_image::write_image(out, &*(p), &o);
    return true;
}

pub fn lower_function(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, id: i64) {
    crate::js_image::begin_function(p, o, id);
    let mut f: crate::js_syntax::Function = p.functions[(id) as usize];
    let mut x: crate::js_syntax::Node = p.nodes[(f.node) as usize];
    let mut gen_: bool = ((x.flags & 8i64) != 0i64);
    let mut asynchronous: bool = ((x.flags & 16i64) != 0i64);
    if asynchronous {
        { let _a0 = if gen_ {
            181i64
        } else { 131i64 }; crate::js_image::emit(o, _a0, 0i64) };
    } else if gen_ {
        crate::js_image::emit(o, 123i64, 0i64);
    }
    if ((x.flags & 131072i64) != 0i64) {
        if ((x.flags & 262144i64) == 0i64) {
            crate::js_image::emit(o, 145i64, 0i64);
            { let _a1 = f.fields; crate::js_expr::initialize_instance(p, o, _a1) };
        } else if ((x.flags & 8388608i64) != 0i64) {
            crate::js_image::emit(o, 145i64, 0i64);
            crate::js_image::emit(o, 45i64, 0i64);
            crate::js_image::emit(o, 157i64, 0i64);
            crate::js_image::emit(o, 154i64, 0i64);
            crate::js_image::emit(o, 162i64, 0i64);
            crate::js_image::emit(o, 159i64, 0i64);
            crate::js_image::emit(o, 160i64, 0i64);
            { let _a2 = f.fields; crate::js_expr::initialize_instance(p, o, _a2) };
        }
    }
    { let _a3 = f.scope; crate::js_ops::init_scope(p, o, _a3) };
    if ((x.flags & 16777216i64) != 0i64) {
        { let _a4 = x.flags; init_class_elements(p, o, f, _a4) };
    }
    if !(f.simple) {
        let mut i: i64 = x.b;
        let mut slot: i64 = 0i64;
        while (i != 0i64) {
            { let _a5 = if (p.nodes[(i) as usize].kind == crate::js_syntax::Kind::Spread) {
                179i64
            } else { 3i64 }; crate::js_image::emit(o, _a5, slot) };
            crate::js_expr::pattern_store(p, o, i, true, false);
            i = p.nodes[(i) as usize].next;
            slot = (slot).wrapping_add(1i64);
        }
    }
    if gen_ {
        crate::js_image::emit(o, 125i64, 0i64);
    }
    if ((x.flags & 524288i64) != 0i64) {
        { let _a6 = f.body; crate::js_expr::value(p, o, _a6) };
    } else {
        { let _a7 = p.nodes[(f.body) as usize].a; statements(p, o, _a7) };
        if (f.result >= 0i64) {
            { let _a8 = f.result; crate::js_image::emit(o, 3i64, _a8) };
        } else {
            crate::js_image::emit(o, 2i64, 0i64);
        }
    }
    crate::js_image::emit(o, 15i64, 0i64);
    crate::js_image::finish_function(p, o);
}

pub fn init_class_elements(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut f: crate::js_syntax::Function, flags: i64) {
    for pass in 0i64..(2i64) {
        let mut i: i64 = p.nodes[(f.class_node) as usize].c;
        while ((i != 0i64) && (((p.message).len() as i64) == 0i64)) {
            let mut e: crate::js_syntax::Node = p.nodes[(i) as usize];
            i = e.next;
            if (e.kind == crate::js_syntax::Kind::StaticBlock) {
                if ((pass != 0i64) && ((flags & 2048i64) != 0i64)) {
                    { let _a0 = e.a; let _a1 = crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }; emit_statement(p, o, _a0, _a1) };
                }
                continue;
            }
            if ((e.flags & 2048i64) != (flags & 2048i64)) {
                continue;
            }
            let mut field: bool = (e.kind == crate::js_syntax::Kind::Field);
            if (((pass == 0i64) && (field || ((e.flags & 4096i64) == 0i64))) || ((pass != 0i64) && !(field))) {
                continue;
            }
            let mut key: crate::js_syntax::Node = p.nodes[(e.a) as usize];
            crate::js_image::emit(o, 145i64, 0i64);
            if ((e.flags & 4096i64) != 0i64) {
                { let _a2 = key.binding; crate::js_ops::place(p, o, _a2) };
                if field {
                    { let _a3 = e.b; crate::js_expr::value(p, o, _a3) };
                    crate::js_image::emit(o, 186i64, 0i64);
                } else {
                    { let _a4 = e.ref_slot; crate::js_ops::place(p, o, _a4) };
                    { let _a5 = if ((e.flags & 32i64) != 0i64) {
                        188i64
                    } else if ((e.flags & 64i64) != 0i64) {
                        189i64
                    } else { 187i64 }; crate::js_image::emit(o, _a5, 0i64) };
                }
            } else {
                if ((e.flags & 128i64) != 0i64) {
                    { let _a6 = e.ref_slot; crate::js_ops::place(p, o, _a6) };
                } else {
                    { let _a7 = key.tok; crate::js_image::name_op(p, o, 1i64, _a7) };
                }
                { let _a8 = e.b; crate::js_expr::value(p, o, _a8) };
                crate::js_image::emit(o, 130i64, 0i64);
            }
            crate::js_image::emit(o, 5i64, 0i64);
        }
    }
}

pub fn emit_statement(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, n: i64, mut label: crate::js_lexer::Token) {
    if ((n == 0i64) || (((p.message).len() as i64) != 0i64)) {
        return;
    }
    let mut x: crate::js_syntax::Node = p.nodes[(n) as usize];
    let mut token: crate::js_lexer::Token = o.token;
    o.token = x.tok;
    let mut labelled: bool = ((((((label.end > label.start) && (x.kind != crate::js_syntax::Kind::While)) && (x.kind != crate::js_syntax::Kind::DoWhile)) && (x.kind != crate::js_syntax::Kind::For)) && (x.kind != crate::js_syntax::Kind::ForEach)) && (x.kind != crate::js_syntax::Kind::Switch));
    if labelled {
        control(o, false, false, label);
    }
    match x.kind {
        crate::js_syntax::Kind::Empty | crate::js_syntax::Kind::Function | crate::js_syntax::Kind::Debugger => {
        },
        crate::js_syntax::Kind::Expression => {
            { let _a0 = x.a; crate::js_expr::value(p, o, _a0) };
            let mut result: i64 = p.functions[(o.id) as usize].result;
            if (result >= 0i64) {
                crate::js_image::emit(o, 4i64, result);
            } else {
                crate::js_image::emit(o, 5i64, 0i64);
            }
        },
        crate::js_syntax::Kind::Block => {
            { let _a1 = x.scope; crate::js_ops::init_scope(p, o, _a1) };
            { let _a2 = x.a; statements(p, o, _a2) };
        },
        crate::js_syntax::Kind::With => {
            reset_result(&*(p), o);
            { let _a3 = x.a; crate::js_expr::value(p, o, _a3) };
            crate::js_image::emit(o, 176i64, 0i64);
            let mut slot: i64 = p.bindings[(x.binding) as usize].slot;
            crate::js_image::emit(o, 4i64, slot);
            { let _a4 = x.b; let _a5 = crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }; emit_statement(p, o, _a4, _a5) };
            crate::js_image::emit(o, 2i64, 0i64);
            crate::js_image::emit(o, 4i64, slot);
        },
        crate::js_syntax::Kind::Return | crate::js_syntax::Kind::Throw => {
            { let _a6 = x.a; crate::js_expr::value(p, o, _a6) };
            if (((x.kind == crate::js_syntax::Kind::Return) && (x.a != 0i64)) && ((p.nodes[(p.functions[(o.id) as usize].node) as usize].flags & 24i64) == 24i64)) {
                crate::js_image::emit(o, 132i64, 0i64);
            }
            { let _a7 = if (x.kind == crate::js_syntax::Kind::Return) {
                15i64
            } else { 55i64 }; crate::js_image::emit(o, _a7, 0i64) };
        },
        crate::js_syntax::Kind::Declaration => {
            emit_declaration(p, o, x);
        },
        crate::js_syntax::Kind::Class => {
            crate::js_expr::class_value(p, o, x);
            let mut name: crate::js_syntax::Node = p.nodes[(x.a) as usize];
            { let _a8 = name.tok; let _a9 = name.binding; crate::js_ops::store_name(p, o, _a8, _a9, true, false) };
        },
        crate::js_syntax::Kind::If => {
            reset_result(&*(p), o);
            { let _a10 = x.a; crate::js_expr::value(p, o, _a10) };
            let mut alt: i64 = crate::js_image::emit(o, 14i64, 0i64);
            { let _a11 = x.b; let _a12 = crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }; emit_statement(p, o, _a11, _a12) };
            if (x.c == 0i64) {
                crate::js_image::patch(o, alt, -1i64);
            } else {
                let mut end: i64 = crate::js_image::emit(o, 13i64, 0i64);
                crate::js_image::patch(o, alt, -1i64);
                { let _a13 = x.c; let _a14 = crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }; emit_statement(p, o, _a13, _a14) };
                crate::js_image::patch(o, end, -1i64);
            }
        },
        crate::js_syntax::Kind::While | crate::js_syntax::Kind::DoWhile | crate::js_syntax::Kind::For => {
            loop_statement(p, o, x, label);
        },
        crate::js_syntax::Kind::ForEach => {
            each_statement(p, o, x, label);
        },
        crate::js_syntax::Kind::Label => {
            { let _a15 = x.b; let _a16 = p.nodes[(x.a) as usize].tok; emit_statement(p, o, _a15, _a16) };
        },
        crate::js_syntax::Kind::Break | crate::js_syntax::Kind::Continue => {
            exit_control(p, o, x);
        },
        crate::js_syntax::Kind::Switch => {
            select_statement(p, o, x, label);
        },
        crate::js_syntax::Kind::Try => {
            protect(p, o, x);
        },
        _ => {
            { let _a17 = x.tok; crate::js_syntax::fail_at(p, _a17, &({ let mut _out = bbp_rt::ArenaVec::<u8>::new(); bbp_rt::fmt_write(&mut _out, &(b"Unsupported JavaScript statement " as &[u8])); bbp_rt::fmt_write(&mut _out, &(x.kind)); _out })[..], true) };
        },
    }
    if labelled {
        end_control(o, -1i64);
    }
    o.token = token;
}

pub fn control(o: &mut crate::js_image::Output, looping: bool, selection: bool, mut label: crate::js_lexer::Token) {
    { let _pv0 = crate::js_image::Control { loop_body: looping, switch_body: selection, label: label, handlers: ((o.handlers).len() as i64), iterator: false, }; (o.controls).push(_pv0) };
}

pub fn statements(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, first: i64) {
    let mut i: i64 = first;
    while ((i != 0i64) && (((p.message).len() as i64) == 0i64)) {
        { let _a0 = crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }; emit_statement(p, o, i, _a0) };
        i = p.nodes[(i) as usize].next;
    }
}

pub fn reset_result(p: &crate::js_syntax::Tree, o: &mut crate::js_image::Output) {
    let mut slot: i64 = p.functions[(o.id) as usize].result;
    if (slot >= 0i64) {
        crate::js_image::emit(o, 2i64, 0i64);
        crate::js_image::emit(o, 4i64, slot);
    }
}

pub fn emit_declaration(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut x: crate::js_syntax::Node) {
    let mut i: i64 = x.a;
    while (i != 0i64) {
        let mut item: crate::js_syntax::Node = p.nodes[(i) as usize];
        if ((item.b != 0i64) || (&({ let _a0 = x.tok; crate::js_syntax::text(&*(p), _a0) })[..] != &(b"var" as &[u8])[..])) {
            let mut target: crate::js_syntax::Node = p.nodes[(item.a) as usize];
            if ((target.flags & 33554432i64) != 0i64) {
                crate::js_ops::select_environment(p, o, target);
                { let _a1 = item.b; crate::js_expr::value(p, o, _a1) };
                crate::js_ops::store_selected(p, o, target, false);
            } else {
                { let _a2 = item.b; crate::js_expr::value(p, o, _a2) };
                { let _a3 = item.a; crate::js_expr::pattern_store(p, o, _a3, true, false) };
            }
        }
        i = item.next;
    }
}

pub fn loop_statement(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut x: crate::js_syntax::Node, mut label: crate::js_lexer::Token) {
    reset_result(&*(p), o);
    control(o, true, false, label);
    if (x.kind == crate::js_syntax::Kind::For) {
        { let _a0 = x.scope; crate::js_ops::init_scope(p, o, _a0) };
        if (x.a != 0i64) {
            if (p.nodes[(x.a) as usize].kind == crate::js_syntax::Kind::Declaration) {
                { let _a1 = p.nodes[(x.a) as usize]; emit_declaration(p, o, _a1) };
            } else {
                { let _a2 = x.a; crate::js_expr::value(p, o, _a2) };
                crate::js_image::emit(o, 5i64, 0i64);
            }
        }
        { let _a3 = x.scope; iteration_bindings(&*(p), o, _a3) };
    }
    let mut start: i64 = o.pc;
    let mut finish: i64 = -1i64;
    if ((x.kind == crate::js_syntax::Kind::While) || ((x.kind == crate::js_syntax::Kind::For) && (x.b != 0i64))) {
        { let _a4 = if (x.kind == crate::js_syntax::Kind::For) {
            x.b
        } else { x.a }; crate::js_expr::value(p, o, _a4) };
        finish = crate::js_image::emit(o, 14i64, 0i64);
    }
    { let _a5 = if (x.kind == crate::js_syntax::Kind::For) {
        x.d
    } else { x.b }; let _a6 = crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }; emit_statement(p, o, _a5, _a6) };
    let mut next: i64 = o.pc;
    if (x.kind == crate::js_syntax::Kind::DoWhile) {
        { let _a7 = x.a; crate::js_expr::value(p, o, _a7) };
        finish = crate::js_image::emit(o, 14i64, 0i64);
    }
    if (x.kind == crate::js_syntax::Kind::For) {
        { let _a8 = x.scope; iteration_bindings(&*(p), o, _a8) };
        if (x.c != 0i64) {
            { let _a9 = x.c; crate::js_expr::value(p, o, _a9) };
            crate::js_image::emit(o, 5i64, 0i64);
        }
    }
    crate::js_image::emit(o, 13i64, start);
    crate::js_image::patch(o, finish, -1i64);
    end_control(o, next);
}

pub fn iteration_bindings(p: &crate::js_syntax::Tree, o: &mut crate::js_image::Output, scope: i64) {
    let mut i: i64 = p.scopes[(scope) as usize].head;
    while (i != 0i64) {
        let mut b: crate::js_syntax::Binding = p.bindings[(i) as usize];
        if (b.cell && (b.kind == crate::js_syntax::BindingKind::Let)) {
            crate::js_image::emit(o, 47i64, 0i64);
            crate::js_image::emit(o, 6i64, 0i64);
            { let _a0 = b.slot; crate::js_image::emit(o, 3i64, _a0) };
            crate::js_image::emit(o, 49i64, 0i64);
            crate::js_image::emit(o, 48i64, 0i64);
            { let _a1 = b.slot; crate::js_image::emit(o, 4i64, _a1) };
        }
        i = b.next;
    }
}

pub fn end_control(o: &mut crate::js_image::Output, next: i64) {
    let mut level: i64 = (((o.controls).len() as i64)).wrapping_sub(1i64);
    (o.controls).pop_checked();
    let mut kept: i64 = 0i64;
    for j in (0i64)..(((o.jumps).len() as i64)) {
        let mut item: crate::js_image::Jump = bbp_rt::idx_nobc(&(o.jumps)[..], (j) as usize);
        if (item.level == level) {
            { let _a0 = item.instruction; let _a1 = if item.continuing {
                next
            } else { o.pc }; crate::js_image::patch(o, _a0, _a1) };
        } else {
            o.jumps[(kept) as usize] = item;
            kept = (kept).wrapping_add(1i64);
        }
    }
    (o.jumps).truncate_checked((kept) as usize);
}

pub fn each_statement(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut x: crate::js_syntax::Node, mut label: crate::js_lexer::Token) {
    let mut of_loop: bool = ((x.flags & 32768i64) != 0i64);
    reset_result(&*(p), o);
    control(o, true, false, label);
    { let _a0 = x.scope; crate::js_ops::init_scope(p, o, _a0) };
    { let _a1 = x.b; crate::js_expr::value(p, o, _a1) };
    let mut it: crate::js_expr::Iterator = crate::js_expr::Iterator { object: 0i64, next: 0i64, result: 0i64, asynchronous: false, sync: -1i64, };
    let mut close: i64 = -1i64;
    let mut start: i64 = 0i64;
    let mut finish: i64 = -1i64;
    if of_loop {
        it = { let _a2 = ((x.flags & 16i64) != 0i64); crate::js_expr::iterator(o, _a2) };
        start = o.pc;
        finish = crate::js_expr::step(o, it, true);
        { let _a3 = it.result; crate::js_image::emit(o, 4i64, _a3) };
        close = crate::js_image::emit(o, 57i64, 0i64);
        { let _pv4 = crate::js_image::Handler::Finally; (o.handlers).push(_pv4) };
        { let _ix5 = ((((o.controls).len() as i64)).wrapping_sub(1i64)) as usize; let _rhs6 = true; o.controls[_ix5].iterator = _rhs6; }
        { let _a7 = it.result; crate::js_image::emit(o, 3i64, _a7) };
    } else {
        let mut keys: i64 = crate::js_image::temp(o);
        crate::js_image::emit(o, 99i64, 0i64);
        crate::js_image::emit(o, 4i64, keys);
        start = o.pc;
        crate::js_image::emit(o, 3i64, keys);
        crate::js_image::emit(o, 100i64, 0i64);
        finish = crate::js_image::emit(o, 14i64, 0i64);
    }
    { let _a8 = x.scope; crate::js_ops::init_scope(p, o, _a8) };
    let mut init: crate::js_syntax::Node = p.nodes[(x.a) as usize];
    if (init.kind == crate::js_syntax::Kind::Declaration) {
        let mut decl: crate::js_syntax::Node = p.nodes[(init.a) as usize];
        if ((decl.next != 0i64) || (decl.b != 0i64)) {
            { let _a9 = init.tok; crate::js_syntax::fail_at(p, _a9, b"Invalid loop declaration" as &[u8], false) };
            return;
        }
        { let _a10 = decl.a; crate::js_expr::pattern_store(p, o, _a10, true, false) };
    } else {
        { let _a11 = x.a; crate::js_expr::pattern_store(p, o, _a11, false, false) };
    }
    { let _a12 = x.c; let _a13 = crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }; emit_statement(p, o, _a12, _a13) };
    let mut next: i64 = o.pc;
    if of_loop {
        (o.handlers).pop_checked();
        crate::js_image::emit(o, 59i64, 0i64);
        crate::js_image::emit(o, 60i64, 0i64);
    }
    crate::js_image::emit(o, 13i64, start);
    if of_loop {
        crate::js_image::patch(o, close, -1i64);
        crate::js_expr::close_pending(o, it);
        crate::js_image::emit(o, 60i64, 0i64);
    }
    crate::js_image::patch(o, finish, -1i64);
    if !(of_loop) {
        crate::js_image::emit(o, 5i64, 0i64);
    }
    end_control(o, next);
}

pub fn exit_control(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut x: crate::js_syntax::Node) {
    let mut cont: bool = (x.kind == crate::js_syntax::Kind::Continue);
    let mut level: i64 = ((o.controls).len() as i64);
    while (level > 0i64) {
        level = (level).wrapping_sub(1i64);
        let mut c: crate::js_image::Control = o.controls[(level) as usize];
        if (x.a != 0i64) {
            if !({ let _a0 = c.label; let _a1 = p.nodes[(x.a) as usize].tok; crate::js_bind::same_identifier(&*(p), _a0, _a1) }) {
                continue;
            }
            if (cont && !(c.loop_body)) {
                break;
            }
        } else if (!(c.loop_body) && (cont || !(c.switch_body))) {
            continue;
        }
        let mut h: i64 = ((o.handlers).len() as i64);
        let mut keep: i64 = (c.handlers).wrapping_add(if (cont && c.iterator) {
            1i64
        } else { 0i64 });
        while (h > keep) {
            h = (h).wrapping_sub(1i64);
            let mut op: i64 = match o.handlers[(h) as usize] {
                crate::js_image::Handler::Catch => 58i64,
                crate::js_image::Handler::Finally => 71i64,
                crate::js_image::Handler::Pending => 72i64,
            };
            crate::js_image::emit(o, op, 0i64);
        }
        let mut j: i64 = crate::js_image::emit(o, 13i64, 0i64);
        { let _pv2 = crate::js_image::Jump { instruction: j, level: level, continuing: cont, }; (o.jumps).push(_pv2) };
        return;
    }
    { let _a3 = x.tok; crate::js_syntax::fail_at(p, _a3, b"Invalid break or continue target" as &[u8], false) };
}

pub fn select_statement(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut x: crate::js_syntax::Node, mut label: crate::js_lexer::Token) {
    reset_result(&*(p), o);
    control(o, false, true, label);
    { let _a0 = x.a; crate::js_expr::value(p, o, _a0) };
    let mut slot: i64 = crate::js_image::temp(o);
    crate::js_image::emit(o, 4i64, slot);
    { let _a1 = x.scope; crate::js_ops::init_scope(p, o, _a1) };
    let mut i: i64 = x.b;
    while (i != 0i64) {
        let mut clause: crate::js_syntax::Node = p.nodes[(i) as usize];
        let mut target: i64 = -1i64;
        if (clause.a != 0i64) {
            crate::js_image::emit(o, 3i64, slot);
            { let _a2 = clause.a; crate::js_expr::value(p, o, _a2) };
            crate::js_image::emit(o, 11i64, 0i64);
            crate::js_image::emit(o, 12i64, 0i64);
            target = crate::js_image::emit(o, 14i64, 0i64);
        }
        p.nodes[(i) as usize].ref_slot = target;
        i = clause.next;
    }
    let mut other: i64 = crate::js_image::emit(o, 13i64, 0i64);
    let mut fallback: bool = false;
    i = x.b;
    while (i != 0i64) {
        let mut branch: i64 = p.nodes[(i) as usize].ref_slot;
        let mut clause: crate::js_syntax::Node = bbp_rt::idx_nobc(&(p.nodes)[..], (i) as usize);
        if (branch < 0i64) {
            crate::js_image::patch(o, other, -1i64);
            fallback = true;
        } else {
            crate::js_image::patch(o, branch, -1i64);
        }
        { let _a3 = clause.b; statements(p, o, _a3) };
        i = clause.next;
    }
    if !(fallback) {
        crate::js_image::patch(o, other, -1i64);
    }
    end_control(o, -1i64);
}

pub fn protect(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut x: crate::js_syntax::Node) {
    reset_result(&*(p), o);
    let mut cleanup: i64 = -1i64;
    let mut handler: i64 = -1i64;
    if (x.c != 0i64) {
        cleanup = crate::js_image::emit(o, 57i64, 0i64);
        { let _pv0 = crate::js_image::Handler::Finally; (o.handlers).push(_pv0) };
    }
    if (x.b != 0i64) {
        handler = crate::js_image::emit(o, 56i64, 0i64);
        { let _pv1 = crate::js_image::Handler::Catch; (o.handlers).push(_pv1) };
    }
    { let _a2 = x.a; let _a3 = crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }; emit_statement(p, o, _a2, _a3) };
    if (x.b != 0i64) {
        (o.handlers).pop_checked();
        crate::js_image::emit(o, 58i64, 0i64);
        let mut end: i64 = crate::js_image::emit(o, 13i64, 0i64);
        crate::js_image::patch(o, handler, -1i64);
        reset_result(&*(p), o);
        let mut clause: crate::js_syntax::Node = p.nodes[(x.b) as usize];
        { let _a4 = clause.scope; crate::js_ops::init_scope(p, o, _a4) };
        { let _a5 = clause.a; crate::js_expr::pattern_store(p, o, _a5, true, false) };
        { let _a6 = clause.b; let _a7 = crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }; emit_statement(p, o, _a6, _a7) };
        crate::js_image::patch(o, end, -1i64);
    }
    if (x.c != 0i64) {
        crate::js_image::emit(o, 59i64, 0i64);
        crate::js_image::patch(o, cleanup, -1i64);
        { let _ix8 = ((((o.handlers).len() as i64)).wrapping_sub(1i64)) as usize; let _rhs9 = crate::js_image::Handler::Pending; o.handlers[_ix8] = _rhs9; }
        let mut result: i64 = p.functions[(o.id) as usize].result;
        let mut saved: i64 = -1i64;
        if (result >= 0i64) {
            saved = crate::js_image::temp(o);
            crate::js_image::emit(o, 3i64, result);
            crate::js_image::emit(o, 4i64, saved);
            reset_result(&*(p), o);
        }
        { let _a10 = x.c; let _a11 = crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }; emit_statement(p, o, _a10, _a11) };
        if (saved >= 0i64) {
            crate::js_image::emit(o, 3i64, saved);
            crate::js_image::emit(o, 4i64, result);
        }
        (o.handlers).pop_checked();
        crate::js_image::emit(o, 60i64, 0i64);
    }
}

