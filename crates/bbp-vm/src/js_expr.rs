// Emitted from crates/big-boy-pants-js/src/js_expr.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Iterator {
    pub object: i64,
    pub next: i64,
    pub result: i64,
    pub asynchronous: bool,
    pub sync: i64,
}
unsafe impl bbp_rt::Pod for Iterator {}
impl Default for Iterator {
    fn default() -> Self {
        Self {
            object: 0i64,
            next: 0i64,
            result: 0i64,
            asynchronous: false,
            sync: (((-(1i64))) as i64),
        }
    }
}

pub fn initialize_instance(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, fields: i64) {
    crate::js_ops::place(p, o, fields);
    crate::js_image::emit(o, 49i64, 0i64);
    crate::js_image::emit(o, 83i64, 0i64);
    crate::js_image::emit(o, 5i64, 0i64);
}

pub fn value(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, n: i64) {
    if (((p.message).len() as i64) != 0i64) {
        return;
    }
    if (n == 0i64) {
        crate::js_image::emit(o, 2i64, 0i64);
        return;
    }
    let mut token: crate::js_lexer::Token = o.token;
    let mut mark: i64 = ((o.early).len() as i64);
    value_inner(p, o, n);
    while (((o.early).len() as i64) > mark) {
        let mut j: i64 = (o.early).pop_nobc();
        crate::js_image::patch(o, j, -1i64);
    }
    o.token = token;
}

pub fn value_inner(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, n: i64) {
    let mut x: crate::js_syntax::Node = p.nodes[(n) as usize];
    o.token = x.tok;
    match x.kind {
        crate::js_syntax::Kind::Name | crate::js_syntax::Kind::This | crate::js_syntax::Kind::NewTarget => {
            crate::js_ops::read_name(p, o, x, false);
        },
        crate::js_syntax::Kind::Literal => {
            { let _a0 = x.tok; literal(p, o, _a0) };
        },
        crate::js_syntax::Kind::Function => {
            crate::js_ops::closure(p, o, n, false);
        },
        crate::js_syntax::Kind::Class => {
            class_value(p, o, x);
        },
        crate::js_syntax::Kind::Array => {
            { let _a1 = x.a; array_values(p, o, _a1, false) };
        },
        crate::js_syntax::Kind::Object => {
            { let _a2 = x.a; object_literal(p, o, _a2) };
        },
        crate::js_syntax::Kind::Member => {
            member(p, o, x, false);
        },
        crate::js_syntax::Kind::Call | crate::js_syntax::Kind::Construct | crate::js_syntax::Kind::Tagged => {
            call_value(p, o, x);
        },
        crate::js_syntax::Kind::Binary => {
            binary_value(p, o, x);
        },
        crate::js_syntax::Kind::Unary => {
            unary_value(p, o, x);
        },
        crate::js_syntax::Kind::Assignment | crate::js_syntax::Kind::Update => {
            assignment(p, o, x);
        },
        crate::js_syntax::Kind::Template => {
            { let _a3 = x.a; template_value(p, o, _a3, false) };
        },
        crate::js_syntax::Kind::Conditional => {
            { let _a4 = x.a; value(p, o, _a4) };
            let mut alt: i64 = crate::js_image::emit(o, 14i64, 0i64);
            { let _a5 = x.b; value(p, o, _a5) };
            let mut end: i64 = crate::js_image::emit(o, 13i64, 0i64);
            crate::js_image::patch(o, alt, -1i64);
            { let _a6 = x.c; value(p, o, _a6) };
            crate::js_image::patch(o, end, -1i64);
        },
        crate::js_syntax::Kind::Await => {
            { let _a7 = x.a; value(p, o, _a7) };
            crate::js_image::emit(o, 132i64, 0i64);
        },
        crate::js_syntax::Kind::Yield => {
            { let _a8 = x.a; value(p, o, _a8) };
            if ((x.flags & 8192i64) != 0i64) {
                { let _a9 = ((p.nodes[(p.functions[(o.id) as usize].node) as usize].flags & 16i64) != 0i64); yield_star(o, _a9) };
            } else {
                { let _a10 = ((p.nodes[(p.functions[(o.id) as usize].node) as usize].flags & 16i64) != 0i64); yield_resume(o, _a10) };
            }
        },
        _ => {
            { let _a11 = x.tok; crate::js_syntax::fail_at(p, _a11, &({ let mut _out = bbp_rt::ArenaVec::<u8>::new(); bbp_rt::fmt_write(&mut _out, &(b"Unsupported JavaScript expression " as &[u8])); bbp_rt::fmt_write(&mut _out, &(x.kind)); _out })[..], true) };
        },
    }
}

pub fn literal(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut t: crate::js_lexer::Token) {
    if (t.kind == crate::js_lexer::Lexeme::String) {
        crate::js_image::name_op(p, o, 1i64, t);
    } else if (t.kind == crate::js_lexer::Lexeme::Number) {
        let mut n: f64 = { let _a0 = o.strict; crate::js_image::numeric_value(p, t, _a0) };
        crate::js_image::push_number(o, n);
    } else if (t.kind == crate::js_lexer::Lexeme::BigInt) {
        crate::js_image::bigint_literal(p, o, t);
    } else if (t.kind == crate::js_lexer::Lexeme::RegExp) {
        crate::regexp_compile::literal(p, o, t);
    } else if (&(crate::js_syntax::text(&*(p), t))[..] == &(b"null" as &[u8])[..]) {
        crate::js_image::push_null(o);
    } else {
        { let _a1 = (&(crate::js_syntax::text(&*(p), t))[..] == &(b"true" as &[u8])[..]); crate::js_image::push_boolean(o, _a1) };
    }
}

pub fn class_value(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut x: crate::js_syntax::Node) {
    { let _a0 = x.scope; crate::js_ops::init_scope(p, o, _a0) };
    let mut ctor: i64 = crate::js_image::temp(o);
    let mut proto: i64 = crate::js_image::temp(o);
    let mut parent: i64 = -1i64;
    if (x.b != 0i64) {
        parent = crate::js_image::temp(o);
        { let _a1 = x.b; value(p, o, _a1) };
        crate::js_image::emit(o, 155i64, 0i64);
        crate::js_image::emit(o, 4i64, parent);
    }
    let mut i: i64 = x.c;
    while (i != 0i64) {
        let mut e: crate::js_syntax::Node = p.nodes[(i) as usize];
        let mut key: crate::js_syntax::Node = p.nodes[(e.a) as usize];
        if (((e.flags & 4096i64) != 0i64) && (p.bindings[(key.binding) as usize].node == i)) {
            { let _a2 = key.tok; crate::js_image::name_op(p, o, 183i64, _a2) };
            { let _a3 = key.tok; let _a4 = key.binding; crate::js_ops::store_name(p, o, _a3, _a4, true, false) };
        }
        i = e.next;
    }
    { let _a5 = x.d; crate::js_ops::closure(p, o, _a5, false) };
    if (parent >= 0i64) {
        crate::js_image::emit(o, 3i64, parent);
        crate::js_image::emit(o, 6i64, 0i64);
        crate::js_image::push_null(o);
        crate::js_image::emit(o, 11i64, 0i64);
        let mut object: i64 = crate::js_image::emit(o, 14i64, 0i64);
        crate::js_image::emit(o, 2i64, 0i64);
        let mut done: i64 = crate::js_image::emit(o, 13i64, 0i64);
        crate::js_image::patch(o, object, -1i64);
        crate::js_image::emit(o, 6i64, 0i64);
        crate::js_image::named(o, 79i64, b"prototype" as &[u8]);
        crate::js_image::patch(o, done, -1i64);
        crate::js_image::emit(o, 156i64, 0i64);
    }
    crate::js_image::emit(o, 6i64, 0i64);
    crate::js_image::emit(o, 4i64, ctor);
    crate::js_image::named(o, 79i64, b"prototype" as &[u8]);
    crate::js_image::emit(o, 4i64, proto);
    i = x.c;
    while ((i != 0i64) && (((p.message).len() as i64) == 0i64)) {
        let mut e: crate::js_syntax::Node = p.nodes[(i) as usize];
        i = e.next;
        if ((e.kind == crate::js_syntax::Kind::StaticBlock) || ((e.flags & 131072i64) != 0i64)) {
            continue;
        }
        let mut key: crate::js_syntax::Node = p.nodes[(e.a) as usize];
        let mut computed: bool = ((e.flags & 128i64) != 0i64);
        let mut key_slot: i64 = -1i64;
        if computed {
            { let _a6 = e.a; value(p, o, _a6) };
            crate::js_image::emit(o, 166i64, 0i64);
            if (e.kind == crate::js_syntax::Kind::Field) {
                { let _a7 = key.tok; let _a8 = e.ref_slot; crate::js_ops::store_name(p, o, _a7, _a8, true, false) };
            } else {
                key_slot = crate::js_image::temp(o);
                crate::js_image::emit(o, 4i64, key_slot);
            }
        }
        if (e.kind == crate::js_syntax::Kind::Field) {
            continue;
        }
        { let _a9 = if ((e.flags & 2048i64) != 0i64) {
            ctor
        } else { proto }; crate::js_image::emit(o, 3i64, _a9) };
        { let _a10 = e.b; crate::js_ops::closure(p, o, _a10, true) };
        if ((e.flags & 4096i64) != 0i64) {
            { let _a11 = key.tok; let _a12 = e.ref_slot; crate::js_ops::store_name(p, o, _a11, _a12, true, false) };
        } else {
            let mut method: i64 = crate::js_image::temp(o);
            crate::js_image::emit(o, 4i64, method);
            if computed {
                crate::js_image::emit(o, 3i64, key_slot);
            } else {
                { let _a13 = key.tok; crate::js_image::name_op(p, o, 1i64, _a13) };
            }
            crate::js_image::emit(o, 3i64, method);
            { let _a14 = e.flags; set_method_name(o, _a14) };
            { let _a15 = if ((e.flags & 32i64) != 0i64) {
                148i64
            } else if ((e.flags & 64i64) != 0i64) {
                149i64
            } else { 147i64 }; crate::js_image::emit(o, _a15, 0i64) };
        }
        crate::js_image::emit(o, 5i64, 0i64);
    }
    crate::js_image::emit(o, 3i64, ctor);
    if (x.binding != 0i64) {
        { let _a16 = p.nodes[(x.a) as usize].tok; let _a17 = x.binding; crate::js_ops::store_name(p, o, _a16, _a17, true, true) };
    }
    let mut initializer: crate::js_syntax::Node = p.nodes[(x.ref_slot) as usize];
    crate::js_image::emit(o, 3i64, proto);
    { let _a18 = x.ref_slot; crate::js_ops::closure(p, o, _a18, true) };
    { let _a19 = x.tok; let _a20 = initializer.binding; crate::js_ops::store_name(p, o, _a19, _a20, true, false) };
    crate::js_image::emit(o, 5i64, 0i64);
    if (initializer.next != 0i64) {
        crate::js_image::emit(o, 6i64, 0i64);
        { let _a21 = initializer.next; crate::js_ops::closure(p, o, _a21, true) };
        crate::js_image::emit(o, 83i64, 0i64);
        crate::js_image::emit(o, 5i64, 0i64);
    }
}

pub fn set_method_name(o: &mut crate::js_image::Output, flags: i64) {
    { let _a0 = if ((flags & 32i64) != 0i64) {
        b"get " as &[u8]
    } else if ((flags & 64i64) != 0i64) {
        b"set " as &[u8]
    } else { b"" as &[u8] }; crate::js_image::named(o, 135i64, _a0) };
}

pub fn array_values(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, first: i64, arguments: bool) {
    crate::js_image::emit(o, 87i64, 0i64);
    let mut i: i64 = first;
    while (i != 0i64) {
        let mut x: crate::js_syntax::Node = p.nodes[(i) as usize];
        if (x.kind == crate::js_syntax::Kind::Hole) {
            crate::js_image::emit(o, 89i64, 0i64);
        } else if (x.kind == crate::js_syntax::Kind::Spread) {
            { let _a0 = x.a; value(p, o, _a0) };
            let mut it: Iterator = iterator(o, false);
            let mut start: i64 = o.pc;
            let mut end: i64 = step(o, it, true);
            crate::js_image::emit(o, 88i64, 0i64);
            if arguments {
                crate::js_image::emit(o, 122i64, 0i64);
            }
            crate::js_image::emit(o, 13i64, start);
            crate::js_image::patch(o, end, -1i64);
        } else {
            value(p, o, i);
            crate::js_image::emit(o, 88i64, 0i64);
            if arguments {
                crate::js_image::emit(o, 122i64, 0i64);
            }
        }
        i = x.next;
    }
}

pub fn iterator(o: &mut crate::js_image::Output, asynchronous: bool) -> Iterator {
    let mut object: i64 = crate::js_image::temp(o);
    let mut next: i64 = crate::js_image::temp(o);
    let mut result: i64 = crate::js_image::temp(o);
    { let _a0 = if asynchronous {
        182i64
    } else { 116i64 }; crate::js_image::emit(o, _a0, 0i64) };
    let mut sync: i64 = -1i64;
    if asynchronous {
        sync = crate::js_image::temp(o);
        crate::js_image::emit(o, 6i64, 0i64);
        crate::js_image::named(o, 79i64, b"sync" as &[u8]);
        crate::js_image::emit(o, 4i64, sync);
    }
    crate::js_image::emit(o, 6i64, 0i64);
    crate::js_image::named(o, 79i64, b"next" as &[u8]);
    crate::js_image::emit(o, 4i64, next);
    crate::js_image::named(o, 79i64, b"iterator" as &[u8]);
    crate::js_image::emit(o, 4i64, object);
    return Iterator { object: object, next: next, result: result, asynchronous: asynchronous, sync: sync, };
}

pub fn step(o: &mut crate::js_image::Output, mut it: Iterator, read_value: bool) -> i64 {
    { let _a0 = it.object; crate::js_image::emit(o, 3i64, _a0) };
    { let _a1 = it.next; crate::js_image::emit(o, 3i64, _a1) };
    crate::js_image::emit(o, 83i64, 0i64);
    await_result(o, it);
    crate::js_image::emit(o, 117i64, 0i64);
    crate::js_image::emit(o, 6i64, 0i64);
    crate::js_image::named(o, 79i64, b"done" as &[u8]);
    let mut more: i64 = crate::js_image::emit(o, 14i64, 0i64);
    crate::js_image::emit(o, 5i64, 0i64);
    let mut finish: i64 = crate::js_image::emit(o, 13i64, 0i64);
    crate::js_image::patch(o, more, -1i64);
    if read_value {
        crate::js_image::named(o, 79i64, b"value" as &[u8]);
    } else {
        crate::js_image::emit(o, 5i64, 0i64);
        crate::js_image::emit(o, 2i64, 0i64);
    }
    return finish;
}

pub fn await_result(o: &mut crate::js_image::Output, mut it: Iterator) {
    if !(it.asynchronous) {
        return;
    }
    { let _a0 = it.sync; crate::js_image::emit(o, 3i64, _a0) };
    let mut native_async: i64 = crate::js_image::emit(o, 14i64, 0i64);
    let mut done: i64 = crate::js_image::temp(o);
    let mut value: i64 = crate::js_image::temp(o);
    crate::js_image::emit(o, 117i64, 0i64);
    crate::js_image::emit(o, 6i64, 0i64);
    crate::js_image::named(o, 79i64, b"done" as &[u8]);
    crate::js_image::emit(o, 12i64, 0i64);
    crate::js_image::emit(o, 12i64, 0i64);
    crate::js_image::emit(o, 4i64, done);
    crate::js_image::named(o, 79i64, b"value" as &[u8]);
    crate::js_image::emit(o, 132i64, 0i64);
    crate::js_image::emit(o, 4i64, value);
    crate::js_image::emit(o, 84i64, 0i64);
    crate::js_image::emit(o, 3i64, value);
    crate::js_image::named(o, 81i64, b"value" as &[u8]);
    crate::js_image::emit(o, 3i64, done);
    crate::js_image::named(o, 81i64, b"done" as &[u8]);
    crate::js_image::patch(o, native_async, -1i64);
    crate::js_image::emit(o, 132i64, 0i64);
}

pub fn object_literal(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, first: i64) {
    crate::js_image::emit(o, 84i64, 0i64);
    let mut i: i64 = first;
    let mut proto: bool = false;
    while (i != 0i64) {
        let mut x: crate::js_syntax::Node = p.nodes[(i) as usize];
        i = x.next;
        if (x.kind == crate::js_syntax::Kind::Spread) {
            { let _a0 = x.a; value(p, o, _a0) };
            crate::js_image::emit(o, 180i64, 0i64);
            continue;
        }
        let mut computed: bool = ((x.flags & 128i64) != 0i64);
        let mut method: bool = ((x.flags & 4i64) != 0i64);
        if computed {
            { let _a1 = x.a; value(p, o, _a1) };
            crate::js_image::emit(o, 93i64, 0i64);
        }
        if (method && computed) {
            let mut key: i64 = crate::js_image::temp(o);
            let mut fn_slot: i64 = crate::js_image::temp(o);
            crate::js_image::emit(o, 4i64, key);
            { let _a2 = x.b; crate::js_ops::closure(p, o, _a2, true) };
            crate::js_image::emit(o, 4i64, fn_slot);
            crate::js_image::emit(o, 3i64, key);
            crate::js_image::emit(o, 3i64, fn_slot);
        } else if method {
            { let _a3 = x.b; crate::js_ops::closure(p, o, _a3, true) };
        } else {
            { let _a4 = x.b; value(p, o, _a4) };
        }
        if computed {
            if (method || ((p.nodes[(x.b) as usize].kind == crate::js_syntax::Kind::Function) && (p.nodes[(x.b) as usize].a == 0i64))) {
                { let _a5 = x.flags; set_method_name(o, _a5) };
            }
            { let _a6 = if ((x.flags & 32i64) != 0i64) {
                133i64
            } else if ((x.flags & 64i64) != 0i64) {
                134i64
            } else { 130i64 }; crate::js_image::emit(o, _a6, 0i64) };
        } else {
            let s: &[u8] = { let _a7 = x.a; crate::js_syntax::spelling(&*(p), _a7) };
            if ((!(method) && ((x.flags & 16384i64) == 0i64)) && (((&(s)[..] == &(b"__proto__" as &[u8])[..]) || (&(s)[..] == &(b"'__proto__'" as &[u8])[..])) || (&(s)[..] == &(b"\"__proto__\"" as &[u8])[..]))) {
                if proto {
                    { let _a8 = x.tok; crate::js_syntax::fail_at(p, _a8, b"Duplicate __proto__ property" as &[u8], false) };
                    return;
                }
                proto = true;
                crate::js_image::emit(o, 95i64, 0i64);
            } else {
                let mut op: i64 = if ((x.flags & 32i64) != 0i64) {
                    103i64
                } else if ((x.flags & 64i64) != 0i64) {
                    104i64
                } else { 81i64 };
                { let _a9 = p.nodes[(x.a) as usize].tok; crate::js_image::name_op(p, o, op, _a9) };
            }
        }
    }
}

pub fn member(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut x: crate::js_syntax::Node, receiver: bool) {
    if (p.nodes[(x.a) as usize].kind == crate::js_syntax::Kind::Super) {
        super_reference(p, o, x, receiver);
        crate::js_image::emit(o, 164i64, 0i64);
        return;
    }
    { let _a0 = x.a; chain_base(p, o, _a0) };
    if ((x.flags & 512i64) != 0i64) {
        optional_guard(o, false);
    }
    if receiver {
        crate::js_image::emit(o, 6i64, 0i64);
    }
    if ((x.flags & 4096i64) != 0i64) {
        { let _a1 = x.b; value(p, o, _a1) };
        crate::js_image::emit(o, 184i64, 0i64);
    } else if ((x.flags & 128i64) != 0i64) {
        { let _a2 = x.b; value(p, o, _a2) };
        crate::js_image::emit(o, 90i64, 0i64);
    } else {
        { let _a3 = p.nodes[(x.b) as usize].tok; crate::js_image::name_op(p, o, 79i64, _a3) };
    }
}

pub fn super_reference(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut x: crate::js_syntax::Node, call: bool) {
    let mut home: crate::js_syntax::Node = p.nodes[(x.a) as usize];
    { let _a0 = home.binding; crate::js_ops::place(p, o, _a0) };
    crate::js_image::emit(o, 161i64, 0i64);
    if call {
        crate::js_image::emit(o, 6i64, 0i64);
    }
    { let _a1 = home.a; crate::js_ops::place(p, o, _a1) };
    crate::js_image::emit(o, 163i64, 0i64);
    if ((x.flags & 128i64) != 0i64) {
        { let _a2 = x.b; value(p, o, _a2) };
        crate::js_image::emit(o, 166i64, 0i64);
    } else {
        { let _a3 = p.nodes[(x.b) as usize].tok; crate::js_image::name_op(p, o, 1i64, _a3) };
    }
}

pub fn chain_base(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, n: i64) {
    if ((p.nodes[(n) as usize].flags & 1049600i64) == 1048576i64) {
        value_inner(p, o, n);
    } else {
        value(p, o, n);
    }
}

pub fn optional_guard(o: &mut crate::js_image::Output, method: bool) {
    crate::js_image::emit(o, 6i64, 0i64);
    crate::js_image::push_null(o);
    crate::js_image::emit(o, 41i64, 0i64);
    let mut proceed: i64 = crate::js_image::emit(o, 14i64, 0i64);
    crate::js_image::emit(o, 5i64, 0i64);
    if method {
        crate::js_image::emit(o, 5i64, 0i64);
    }
    crate::js_image::emit(o, 2i64, 0i64);
    let mut jump: i64 = crate::js_image::emit(o, 13i64, 0i64);
    (o.early).push(jump);
    crate::js_image::patch(o, proceed, -1i64);
}

pub fn call_value(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut x: crate::js_syntax::Node) {
    let mut target: crate::js_syntax::Node = p.nodes[(x.a) as usize];
    let mut construct: bool = (x.kind == crate::js_syntax::Kind::Construct);
    let mut dynamic: bool = (((target.kind == crate::js_syntax::Kind::Name) && ((target.flags & 33554432i64) != 0i64)) && !(construct));
    let mut method: bool = (((target.kind == crate::js_syntax::Kind::Member) && !(construct)) || dynamic);
    if ((target.kind == crate::js_syntax::Kind::Super) && (x.kind == crate::js_syntax::Kind::Call)) {
        { let _a0 = x.b; super_call(p, o, target, _a0) };
        return;
    }
    if (((!(dynamic) && method) && (p.nodes[(target.a) as usize].kind == crate::js_syntax::Kind::Name)) && (&({ let _a1 = target.a; crate::js_syntax::spelling(&*(p), _a1) })[..] == &(b"__rt" as &[u8])[..])) {
        if (((((target.flags & 640i64) != 0i64) || ((x.flags & 512i64) != 0i64)) || (x.kind != crate::js_syntax::Kind::Call)) || { let _a2 = x.b; has_spread(&*(p), _a2) }) {
            { let _a3 = target.tok; crate::js_syntax::fail_at(p, _a3, b"Invalid intrinsic call" as &[u8], false) };
            return;
        }
        let mut key: crate::js_lexer::Token = p.nodes[(target.b) as usize].tok;
        let (mut op, mut arg) = { let _a4 = x.b; let _a5 = { let _a6 = x.b; crate::js_syntax::list_length(&*(p), _a6) }; crate::js_ops::intrinsic(p, o, key, _a4, _a5) };
        if (((p.message).len() as i64) != 0i64) {
            return;
        }
        let mut i: i64 = if (op == 17i64) {
            p.nodes[(x.b) as usize].next
        } else { x.b };
        while (i != 0i64) {
            value(p, o, i);
            i = p.nodes[(i) as usize].next;
        }
        o.token = key;
        crate::js_image::emit(o, op, arg);
        if (op == 53i64) {
            crate::js_image::emit(o, 5i64, 0i64);
        }
        return;
    }
    if dynamic {
        crate::js_ops::select_environment(p, o, target);
        crate::js_ops::read_selected(p, o, target, false, true);
    } else if method {
        member(p, o, target, true);
    } else {
        { let _a7 = x.a; chain_base(p, o, _a7) };
    }
    if ((x.flags & 512i64) != 0i64) {
        optional_guard(o, method);
    }
    let mut direct: bool = ((((x.kind == crate::js_syntax::Kind::Call) && ((x.flags & 512i64) == 0i64)) && (target.kind == crate::js_syntax::Kind::Name)) && (&({ let _a8 = target.tok; crate::js_syntax::text(&*(p), _a8) })[..] == &(b"eval" as &[u8])[..]));
    let mut argc: i64 = 0i64;
    let mut spread: bool = ((x.kind != crate::js_syntax::Kind::Tagged) && { let _a9 = x.b; has_spread(&*(p), _a9) });
    if (x.kind == crate::js_syntax::Kind::Tagged) {
        argc = { let _a10 = p.nodes[(x.b) as usize].a; template_value(p, o, _a10, true) };
    } else if spread {
        { let _a11 = x.b; array_values(p, o, _a11, true) };
    } else {
        let mut i: i64 = x.b;
        while (i != 0i64) {
            value(p, o, i);
            argc = (argc).wrapping_add(1i64);
            i = p.nodes[(i) as usize].next;
        }
    }
    o.token = target.tok;
    if spread {
        { let _a12 = if construct {
            121i64
        } else if method {
            120i64
        } else { 119i64 }; crate::js_image::emit(o, _a12, 0i64) };
    } else {
        { let _a13 = if construct {
            94i64
        } else if method {
            83i64
        } else { 44i64 }; crate::js_image::emit(o, _a13, argc) };
    }
    if direct {
        { let _a14 = x.scope; let _a15 = (((o.ops).len() as i64)).wrapping_sub(1i64); crate::js_eval::record_site(p, o, _a14, _a15) };
    }
}

pub fn super_call(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut target: crate::js_syntax::Node, args: i64) {
    { let _a0 = target.binding; crate::js_ops::place(p, o, _a0) };
    { let _a1 = target.a; crate::js_ops::place(p, o, _a1) };
    crate::js_image::emit(o, 157i64, 0i64);
    { let _a2 = target.b; crate::js_ops::place(p, o, _a2) };
    if has_spread(&*(p), args) {
        array_values(p, o, args, true);
        crate::js_image::emit(o, 159i64, 0i64);
    } else {
        let mut i: i64 = args;
        let mut count: i64 = 0i64;
        while (i != 0i64) {
            value(p, o, i);
            i = p.nodes[(i) as usize].next;
            count = (count).wrapping_add(1i64);
        }
        crate::js_image::emit(o, 158i64, count);
    }
    crate::js_image::emit(o, 160i64, 0i64);
    crate::js_image::emit(o, 6i64, 0i64);
    { let _a3 = target.c; initialize_instance(p, o, _a3) };
}

pub fn has_spread(p: &crate::js_syntax::Tree, n: i64) -> bool {
    let mut i: i64 = n;
    while (i != 0i64) {
        if (p.nodes[(i) as usize].kind == crate::js_syntax::Kind::Spread) {
            return true;
        }
        i = p.nodes[(i) as usize].next;
    }
    return false;
}

pub fn template_value(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, first: i64, tagged: bool) -> i64 {
    let mut i: i64 = first;
    let mut count: i64 = 0i64;
    while (i != 0i64) {
        let mut x: crate::js_syntax::Node = p.nodes[(i) as usize];
        { let _a0 = x.tok; quasi(p, o, _a0, tagged) };
        count = (count).wrapping_add(1i64);
        if (!(tagged) && (count > 1i64)) {
            crate::js_image::emit(o, 73i64, 0i64);
        }
        i = x.next;
        if (i != 0i64) {
            if !(tagged) {
                value(p, o, i);
                crate::js_image::emit(o, 85i64, 0i64);
                crate::js_image::emit(o, 73i64, 0i64);
            }
            i = p.nodes[(i) as usize].next;
        }
    }
    if tagged {
        crate::js_image::emit(o, 111i64, count);
        i = p.nodes[(first) as usize].next;
        while (i != 0i64) {
            value(p, o, i);
            i = p.nodes[(p.nodes[(i) as usize].next) as usize].next;
        }
    }
    return count;
}

pub fn quasi(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut t: crate::js_lexer::Token, tagged: bool) {
    let mut end: i64 = if (p.source[((t.end).wrapping_sub(1i64)) as usize] == 96u8) {
        (t.end).wrapping_sub(1i64)
    } else { (t.end).wrapping_sub(2i64) };
    let mut raw: &mut [u8] = &mut (p.source)[((t.start).wrapping_add(1i64)) as usize..(end) as usize];
    let mut first: i64 = ((o.units).len() as i64);
    if crate::js_lexer::decode(&mut o.units, &*(raw), true, true) {
        let mut k: i64 = crate::js_image::finish_string(o, first);
        crate::js_image::emit(o, 1i64, k);
    } else if tagged {
        (o.units).truncate_checked((first) as usize);
        crate::js_image::emit(o, 2i64, 0i64);
    } else {
        crate::js_syntax::fail_at(p, t, b"Invalid template escape" as &[u8], false);
        return;
    }
    if tagged {
        crate::js_image::named(o, 1i64, &*(raw));
    }
}

pub fn binary_value(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut x: crate::js_syntax::Node) {
    let op_buf = bbp_rt::InlineVec::<u8, 16>::from_slice({ let _a0 = x.tok; crate::js_syntax::text(&*(p), _a0) });
    let op: &[u8] = &op_buf[..];
    { let _a1 = x.a; value(p, o, _a1) };
    if (&(op)[..] == &(b"," as &[u8])[..]) {
        crate::js_image::emit(o, 5i64, 0i64);
        { let _a2 = x.b; value(p, o, _a2) };
    } else if (((&(op)[..] == &(b"&&" as &[u8])[..]) || (&(op)[..] == &(b"||" as &[u8])[..])) || (&(op)[..] == &(b"??" as &[u8])[..])) {
        let mut jump: i64 = crate::js_ops::logical_jump(o, op);
        { let _a3 = x.b; value(p, o, _a3) };
        crate::js_image::patch(o, jump, -1i64);
    } else {
        { let _a4 = x.b; value(p, o, _a4) };
        if ((&(op)[..] == &(b"in" as &[u8])[..]) && ((p.nodes[(x.a) as usize].flags & 4096i64) != 0i64)) {
            crate::js_image::emit(o, 190i64, 0i64);
        } else {
            crate::js_ops::binary_op(p, o, op);
        }
    }
}

pub fn unary_value(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut x: crate::js_syntax::Node) {
    let op_buf = bbp_rt::InlineVec::<u8, 16>::from_slice({ let _a0 = x.tok; crate::js_syntax::text(&*(p), _a0) });
    let op: &[u8] = &op_buf[..];
    let mut operand: crate::js_syntax::Node = p.nodes[(x.a) as usize];
    if ((&(op)[..] == &(b"typeof" as &[u8])[..]) && (operand.kind == crate::js_syntax::Kind::Name)) {
        crate::js_ops::read_name(p, o, operand, true);
        crate::js_image::emit(o, 78i64, 0i64);
        return;
    }
    if (&(op)[..] == &(b"delete" as &[u8])[..]) {
        if (operand.kind == crate::js_syntax::Kind::Name) {
            if o.strict {
                { let _a1 = operand.tok; crate::js_syntax::fail_at(p, _a1, b"Cannot delete an identifier in strict mode" as &[u8], false) };
                return;
            }
            let mut deleted: i64 = -1i64;
            if ((operand.flags & 33554432i64) != 0i64) {
                crate::js_ops::select_environment(p, o, operand);
                crate::js_image::emit(o, 6i64, 0i64);
                let mut outer: i64 = crate::js_image::emit(o, 14i64, 0i64);
                crate::js_ops::selected_object(o, false);
                { let _a2 = operand.tok; crate::js_image::name_op(p, o, 1i64, _a2) };
                crate::js_image::emit(o, 97i64, 0i64);
                deleted = crate::js_image::emit(o, 13i64, 0i64);
                crate::js_image::patch(o, outer, -1i64);
                crate::js_image::emit(o, 5i64, 0i64);
            }
            if ((operand.binding != 0i64) && !(p.bindings[(operand.binding) as usize].global)) {
                crate::js_image::push_boolean(o, false);
            } else {
                { let _a3 = operand.tok; crate::js_image::name_op(p, o, 142i64, _a3) };
            }
            crate::js_image::patch(o, deleted, -1i64);
        } else if (operand.kind == crate::js_syntax::Kind::Member) {
            { let _a4 = operand.a; value(p, o, _a4) };
            if ((operand.flags & 128i64) != 0i64) {
                { let _a5 = operand.b; value(p, o, _a5) };
            } else {
                { let _a6 = p.nodes[(operand.b) as usize].tok; crate::js_image::name_op(p, o, 1i64, _a6) };
            }
            { let _a7 = if o.strict {
                153i64
            } else { 97i64 }; crate::js_image::emit(o, _a7, 0i64) };
        } else {
            { let _a8 = x.a; value(p, o, _a8) };
            crate::js_image::emit(o, 5i64, 0i64);
            crate::js_image::push_boolean(o, true);
        }
        return;
    }
    { let _a9 = x.a; value(p, o, _a9) };
    if (&(op)[..] == &(b"!" as &[u8])[..]) {
        crate::js_image::emit(o, 12i64, 0i64);
    } else if (&(op)[..] == &(b"void" as &[u8])[..]) {
        crate::js_image::emit(o, 5i64, 0i64);
        crate::js_image::emit(o, 2i64, 0i64);
    } else if (&(op)[..] == &(b"typeof" as &[u8])[..]) {
        crate::js_image::emit(o, 78i64, 0i64);
    } else if (&(op)[..] == &(b"+" as &[u8])[..]) {
        crate::js_image::emit(o, 36i64, 0i64);
    } else {
        crate::js_image::emit(o, 112i64, 0i64);
        { let _a10 = if (&(op)[..] == &(b"~" as &[u8])[..]) {
            69i64
        } else { 35i64 }; crate::js_image::emit(o, _a10, 0i64) };
    }
}

pub fn assignment(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut x: crate::js_syntax::Node) {
    let mut target: crate::js_syntax::Node = p.nodes[(x.a) as usize];
    let op_buf = bbp_rt::InlineVec::<u8, 16>::from_slice({ let _a0 = x.tok; crate::js_syntax::text(&*(p), _a0) });
    let op: &[u8] = &op_buf[..];
    let mut update: bool = (x.kind == crate::js_syntax::Kind::Update);
    let mut postfix: bool = ((x.flags & 256i64) != 0i64);
    let mut property: bool = (target.kind == crate::js_syntax::Kind::Member);
    let mut indexed: bool = ((target.flags & 128i64) != 0i64);
    let mut private_key: bool = ((target.flags & 4096i64) != 0i64);
    let mut super_key: bool = (property && (p.nodes[(target.a) as usize].kind == crate::js_syntax::Kind::Super));
    let mut logical: bool = (((&(op)[..] == &(b"||=" as &[u8])[..]) || (&(op)[..] == &(b"&&=" as &[u8])[..])) || (&(op)[..] == &(b"??=" as &[u8])[..]));
    if ((&(op)[..] == &(b"=" as &[u8])[..]) && ((target.kind == crate::js_syntax::Kind::Array) || (target.kind == crate::js_syntax::Kind::Object))) {
        { let _a1 = x.b; value(p, o, _a1) };
        crate::js_image::emit(o, 6i64, 0i64);
        { let _a2 = x.a; pattern_store(p, o, _a2, false, false) };
        return;
    }
    if ((target.kind != crate::js_syntax::Kind::Name) && !(property)) {
        { let _a3 = target.tok; crate::js_syntax::fail_at(p, _a3, b"Invalid assignment target" as &[u8], false) };
        return;
    }
    let mut dynamic: bool = ((target.kind == crate::js_syntax::Kind::Name) && ((target.flags & 33554432i64) != 0i64));
    if dynamic {
        crate::js_ops::select_environment(p, o, target);
    }
    if super_key {
        super_reference(p, o, target, false);
    } else if property {
        { let _a4 = target.a; value(p, o, _a4) };
        if (indexed || private_key) {
            { let _a5 = target.b; value(p, o, _a5) };
            if (indexed && (&(op)[..] != &(b"=" as &[u8])[..])) {
                crate::js_image::emit(o, 93i64, 0i64);
            }
        }
    }
    let mut end: i64 = -1i64;
    if (&(op)[..] != &(b"=" as &[u8])[..]) {
        if dynamic {
            crate::js_image::emit(o, 6i64, 0i64);
            crate::js_ops::read_selected(p, o, target, false, false);
        } else if !(property) {
            crate::js_ops::read_name(p, o, target, false);
        } else if super_key {
            let mut key: i64 = crate::js_image::temp(o);
            let mut base: i64 = crate::js_image::temp(o);
            let mut receiver: i64 = crate::js_image::temp(o);
            crate::js_image::emit(o, 4i64, key);
            crate::js_image::emit(o, 4i64, base);
            crate::js_image::emit(o, 4i64, receiver);
            for _ in 0i64..(2i64) {
                crate::js_image::emit(o, 3i64, receiver);
                crate::js_image::emit(o, 3i64, base);
                crate::js_image::emit(o, 3i64, key);
            }
            crate::js_image::emit(o, 164i64, 0i64);
        } else if (indexed || private_key) {
            crate::js_image::emit(o, 92i64, 0i64);
            { let _a6 = if indexed {
                90i64
            } else { 184i64 }; crate::js_image::emit(o, _a6, 0i64) };
        } else {
            crate::js_image::emit(o, 6i64, 0i64);
            { let _a7 = p.nodes[(target.b) as usize].tok; crate::js_image::name_op(p, o, 79i64, _a7) };
        }
        if logical {
            end = crate::js_ops::logical_jump(o, op);
        }
    }
    let mut saved: i64 = -1i64;
    if update {
        crate::js_image::emit(o, 112i64, 0i64);
        if postfix {
            saved = crate::js_image::temp(o);
            crate::js_image::emit(o, 6i64, 0i64);
            crate::js_image::emit(o, 4i64, saved);
        }
        { let _a8 = if (&(op)[..] == &(b"++" as &[u8])[..]) {
            113i64
        } else { 114i64 }; crate::js_image::emit(o, _a8, 0i64) };
    } else {
        { let _a9 = x.b; value(p, o, _a9) };
        if ((&(op)[..] != &(b"=" as &[u8])[..]) && !(logical)) {
            crate::js_ops::binary_op(p, o, &(op)[..((((op).len() as i64)).wrapping_sub(1i64)) as usize]);
        }
    }
    if dynamic {
        crate::js_ops::store_selected(p, o, target, true);
    } else if !(property) {
        { let _a10 = target.tok; let _a11 = target.binding; crate::js_ops::store_name(p, o, _a10, _a11, false, true) };
    } else if super_key {
        { let _a12 = if o.strict {
            168i64
        } else { 165i64 }; crate::js_image::emit(o, _a12, 0i64) };
    } else if private_key {
        crate::js_image::emit(o, 185i64, 0i64);
    } else if indexed {
        { let _a13 = if o.strict {
            152i64
        } else { 91i64 }; crate::js_image::emit(o, _a13, 0i64) };
    } else {
        { let _a14 = if o.strict {
            151i64
        } else { 80i64 }; let _a15 = p.nodes[(target.b) as usize].tok; crate::js_image::name_op(p, o, _a14, _a15) };
    }
    if postfix {
        crate::js_image::emit(o, 5i64, 0i64);
        crate::js_image::emit(o, 3i64, saved);
    }
    if (logical && (property || dynamic)) {
        let mut skip: i64 = crate::js_image::emit(o, 13i64, 0i64);
        crate::js_image::patch(o, end, -1i64);
        let mut old: i64 = crate::js_image::temp(o);
        crate::js_image::emit(o, 4i64, old);
        crate::js_image::emit(o, 5i64, 0i64);
        if super_key {
            crate::js_image::emit(o, 5i64, 0i64);
            crate::js_image::emit(o, 5i64, 0i64);
        } else if (indexed || private_key) {
            crate::js_image::emit(o, 5i64, 0i64);
        }
        crate::js_image::emit(o, 3i64, old);
        crate::js_image::patch(o, skip, -1i64);
    } else {
        crate::js_image::patch(o, end, -1i64);
    }
}

pub fn pattern_store(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, n: i64, init: bool, prepared: bool) {
    let mut x: crate::js_syntax::Node = p.nodes[(n) as usize];
    if (x.kind == crate::js_syntax::Kind::Name) {
        if ((x.flags & 33554432i64) != 0i64) {
            if !(prepared) {
                let mut saved: i64 = crate::js_image::temp(o);
                crate::js_image::emit(o, 4i64, saved);
                crate::js_ops::select_environment(p, o, x);
                crate::js_image::emit(o, 3i64, saved);
            }
            crate::js_ops::store_selected(p, o, x, false);
        } else {
            { let _a0 = x.tok; let _a1 = x.binding; crate::js_ops::store_name(p, o, _a0, _a1, init, false) };
        }
        return;
    }
    if ((x.kind == crate::js_syntax::Kind::Member) && !(init)) {
        if !(prepared) {
            let mut saved: i64 = crate::js_image::temp(o);
            crate::js_image::emit(o, 4i64, saved);
            pattern_reference(p, o, n, false);
            crate::js_image::emit(o, 3i64, saved);
        }
        if (p.nodes[(x.a) as usize].kind == crate::js_syntax::Kind::Super) {
            { let _a2 = if o.strict {
                168i64
            } else { 165i64 }; crate::js_image::emit(o, _a2, 0i64) };
        } else if ((x.flags & 4096i64) != 0i64) {
            crate::js_image::emit(o, 185i64, 0i64);
        } else if ((x.flags & 128i64) != 0i64) {
            { let _a3 = if o.strict {
                152i64
            } else { 91i64 }; crate::js_image::emit(o, _a3, 0i64) };
        } else {
            { let _a4 = if o.strict {
                151i64
            } else { 80i64 }; let _a5 = p.nodes[(x.b) as usize].tok; crate::js_image::name_op(p, o, _a4, _a5) };
        }
        crate::js_image::emit(o, 5i64, 0i64);
        return;
    }
    if (x.kind == crate::js_syntax::Kind::Spread) {
        { let _a6 = x.a; pattern_store(p, o, _a6, init, prepared) };
        return;
    }
    if ((x.kind == crate::js_syntax::Kind::Hole) || (n == 0i64)) {
        crate::js_image::emit(o, 5i64, 0i64);
        return;
    }
    if (x.kind == crate::js_syntax::Kind::Assignment) {
        crate::js_image::emit(o, 6i64, 0i64);
        crate::js_image::emit(o, 2i64, 0i64);
        crate::js_image::emit(o, 11i64, 0i64);
        let mut defined: i64 = crate::js_image::emit(o, 14i64, 0i64);
        crate::js_image::emit(o, 5i64, 0i64);
        { let _a7 = x.b; value(p, o, _a7) };
        crate::js_image::patch(o, defined, -1i64);
        { let _a8 = x.a; pattern_store(p, o, _a8, init, prepared) };
        return;
    }
    if (x.kind == crate::js_syntax::Kind::Object) {
        let mut src: i64 = crate::js_image::temp(o);
        crate::js_image::emit(o, 127i64, 0i64);
        crate::js_image::emit(o, 4i64, src);
        let mut part: i64 = x.a;
        let mut rest: bool = false;
        while (part != 0i64) {
            if (p.nodes[(part) as usize].kind == crate::js_syntax::Kind::Spread) {
                rest = true;
                break;
            }
            part = p.nodes[(part) as usize].next;
        }
        let mut first: i64 = ((o.excluded).len() as i64);
        part = x.a;
        while (part != 0i64) {
            let mut entry: crate::js_syntax::Node = p.nodes[(part) as usize];
            if (entry.kind == crate::js_syntax::Kind::Spread) {
                let mut ref_ready: bool = { let _a9 = entry.a; pattern_reference(p, o, _a9, init) };
                copy_rest(o, src, first);
                { let _a10 = entry.a; pattern_store(p, o, _a10, init, ref_ready) };
            } else {
                let mut computed: bool = ((entry.flags & 128i64) != 0i64);
                let mut slot: i64 = -1i64;
                if (rest || computed) {
                    slot = crate::js_image::temp(o);
                    crate::js_image::emit(o, 3i64, src);
                    if computed {
                        { let _a11 = entry.a; value(p, o, _a11) };
                    } else {
                        { let _a12 = p.nodes[(entry.a) as usize].tok; crate::js_image::name_op(p, o, 1i64, _a12) };
                    }
                    crate::js_image::emit(o, 93i64, 0i64);
                    crate::js_image::emit(o, 4i64, slot);
                    crate::js_image::emit(o, 5i64, 0i64);
                    if rest {
                        (o.excluded).push(slot);
                    }
                }
                let mut ref_ready: bool = { let _a13 = entry.b; pattern_reference(p, o, _a13, init) };
                crate::js_image::emit(o, 3i64, src);
                if (slot >= 0i64) {
                    crate::js_image::emit(o, 3i64, slot);
                    crate::js_image::emit(o, 90i64, 0i64);
                } else {
                    { let _a14 = p.nodes[(entry.a) as usize].tok; crate::js_image::name_op(p, o, 79i64, _a14) };
                }
                { let _a15 = entry.b; pattern_store(p, o, _a15, init, ref_ready) };
            }
            part = entry.next;
        }
        while (((o.excluded).len() as i64) > first) {
            (o.excluded).pop_nobc();
        }
        return;
    }
    if (x.kind == crate::js_syntax::Kind::Array) {
        let mut it: Iterator = iterator(o, false);
        let mut active: i64 = crate::js_image::temp(o);
        crate::js_image::push_boolean(o, true);
        crate::js_image::emit(o, 4i64, active);
        let mut cleanup: i64 = crate::js_image::emit(o, 57i64, 0i64);
        let mut part: i64 = x.a;
        while (part != 0i64) {
            let mut element: crate::js_syntax::Node = p.nodes[(part) as usize];
            let mut ref_ready: bool = pattern_reference(p, o, part, init);
            let mut rest: bool = (element.kind == crate::js_syntax::Kind::Spread);
            if rest {
                crate::js_image::emit(o, 87i64, 0i64);
            }
            crate::js_image::emit(o, 3i64, active);
            let mut empty: i64 = crate::js_image::emit(o, 14i64, 0i64);
            crate::js_image::push_boolean(o, false);
            crate::js_image::emit(o, 4i64, active);
            let mut start: i64 = o.pc;
            let mut finish: i64 = { let _a16 = (element.kind != crate::js_syntax::Kind::Hole); step(o, it, _a16) };
            if rest {
                crate::js_image::emit(o, 88i64, 0i64);
                crate::js_image::emit(o, 13i64, start);
                crate::js_image::patch(o, finish, -1i64);
                crate::js_image::patch(o, empty, -1i64);
            } else {
                crate::js_image::push_boolean(o, true);
                crate::js_image::emit(o, 4i64, active);
                let mut got: i64 = crate::js_image::emit(o, 13i64, 0i64);
                crate::js_image::patch(o, finish, -1i64);
                crate::js_image::patch(o, empty, -1i64);
                crate::js_image::emit(o, 2i64, 0i64);
                crate::js_image::patch(o, got, -1i64);
            }
            pattern_store(p, o, part, init, ref_ready);
            part = element.next;
        }
        crate::js_image::emit(o, 59i64, 0i64);
        crate::js_image::patch(o, cleanup, -1i64);
        crate::js_image::emit(o, 3i64, active);
        let mut done: i64 = crate::js_image::emit(o, 14i64, 0i64);
        close_pending(o, it);
        crate::js_image::patch(o, done, -1i64);
        crate::js_image::emit(o, 60i64, 0i64);
        return;
    }
    { let _a17 = x.tok; crate::js_syntax::fail_at(p, _a17, b"Invalid pattern" as &[u8], false) };
}

pub fn pattern_reference(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, target: i64, init: bool) -> bool {
    if init {
        return false;
    }
    let mut x: crate::js_syntax::Node = p.nodes[(target) as usize];
    while ((x.kind == crate::js_syntax::Kind::Assignment) || (x.kind == crate::js_syntax::Kind::Spread)) {
        x = p.nodes[(x.a) as usize];
    }
    if ((x.kind == crate::js_syntax::Kind::Name) && ((x.flags & 33554432i64) != 0i64)) {
        crate::js_ops::select_environment(p, o, x);
        return true;
    }
    if (x.kind != crate::js_syntax::Kind::Member) {
        return false;
    }
    if (p.nodes[(x.a) as usize].kind == crate::js_syntax::Kind::Super) {
        super_reference(p, o, x, false);
    } else {
        { let _a0 = x.a; value(p, o, _a0) };
        if ((x.flags & 4224i64) != 0i64) {
            { let _a1 = x.b; value(p, o, _a1) };
        }
    }
    return true;
}

pub fn copy_rest(o: &mut crate::js_image::Output, src: i64, first: i64) {
    let mut dest: i64 = crate::js_image::temp(o);
    let mut keys: i64 = crate::js_image::temp(o);
    let mut index: i64 = crate::js_image::temp(o);
    let mut key: i64 = crate::js_image::temp(o);
    crate::js_image::emit(o, 84i64, 0i64);
    crate::js_image::emit(o, 4i64, dest);
    crate::js_image::emit(o, 3i64, src);
    crate::js_image::emit(o, 128i64, 0i64);
    crate::js_image::emit(o, 4i64, keys);
    crate::js_image::push_number(o, 0.0f64);
    crate::js_image::emit(o, 4i64, index);
    let mut start: i64 = o.pc;
    crate::js_image::emit(o, 3i64, index);
    crate::js_image::emit(o, 3i64, keys);
    crate::js_image::named(o, 79i64, b"length" as &[u8]);
    crate::js_image::emit(o, 10i64, 0i64);
    let mut end: i64 = crate::js_image::emit(o, 14i64, 0i64);
    crate::js_image::emit(o, 3i64, keys);
    crate::js_image::emit(o, 3i64, index);
    crate::js_image::emit(o, 90i64, 0i64);
    crate::js_image::emit(o, 4i64, key);
    let mut skip: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    for i in (first)..(((o.excluded).len() as i64)) {
        let mut slot: i64 = o.excluded[(i) as usize];
        crate::js_image::emit(o, 3i64, key);
        crate::js_image::emit(o, 3i64, slot);
        crate::js_image::emit(o, 11i64, 0i64);
        crate::js_image::emit(o, 12i64, 0i64);
        let mut jump: i64 = crate::js_image::emit(o, 14i64, 0i64);
        (skip).push(jump);
    }
    crate::js_image::emit(o, 3i64, src);
    crate::js_image::emit(o, 3i64, key);
    crate::js_image::emit(o, 129i64, 0i64);
    let mut hidden: i64 = crate::js_image::emit(o, 14i64, 0i64);
    crate::js_image::emit(o, 3i64, dest);
    crate::js_image::emit(o, 3i64, key);
    crate::js_image::emit(o, 3i64, src);
    crate::js_image::emit(o, 3i64, key);
    crate::js_image::emit(o, 90i64, 0i64);
    crate::js_image::emit(o, 130i64, 0i64);
    crate::js_image::emit(o, 5i64, 0i64);
    for &jump in (skip)[..].iter() {
        crate::js_image::patch(o, jump, -1i64);
    }
    crate::js_image::patch(o, hidden, -1i64);
    crate::js_image::emit(o, 3i64, index);
    crate::js_image::emit(o, 113i64, 0i64);
    crate::js_image::emit(o, 4i64, index);
    crate::js_image::emit(o, 13i64, start);
    crate::js_image::patch(o, end, -1i64);
    crate::js_image::emit(o, 3i64, dest);
}

pub fn close_pending(o: &mut crate::js_image::Output, mut it: Iterator) {
    let mut suppress: i64 = crate::js_image::temp(o);
    crate::js_image::emit(o, 118i64, 0i64);
    crate::js_image::emit(o, 6i64, 0i64);
    crate::js_image::emit(o, 4i64, suppress);
    let mut ordinary: i64 = crate::js_image::emit(o, 14i64, 0i64);
    let mut caught: i64 = crate::js_image::emit(o, 56i64, 0i64);
    crate::js_image::patch(o, ordinary, -1i64);
    iterator_close(o, it);
    crate::js_image::emit(o, 3i64, suppress);
    let mut no_catch: i64 = crate::js_image::emit(o, 14i64, 0i64);
    crate::js_image::emit(o, 58i64, 0i64);
    let mut end: i64 = crate::js_image::emit(o, 13i64, 0i64);
    crate::js_image::patch(o, caught, -1i64);
    crate::js_image::emit(o, 5i64, 0i64);
    crate::js_image::patch(o, no_catch, -1i64);
    crate::js_image::patch(o, end, -1i64);
}

pub fn iterator_close(o: &mut crate::js_image::Output, mut it: Iterator) {
    { let _a0 = it.object; crate::js_image::emit(o, 3i64, _a0) };
    crate::js_image::named(o, 79i64, b"return" as &[u8]);
    { let _a1 = it.result; crate::js_image::emit(o, 4i64, _a1) };
    { let _a2 = it.result; crate::js_image::emit(o, 3i64, _a2) };
    crate::js_image::push_null(o);
    crate::js_image::emit(o, 41i64, 0i64);
    crate::js_image::emit(o, 12i64, 0i64);
    let mut empty: i64 = crate::js_image::emit(o, 14i64, 0i64);
    { let _a3 = it.object; crate::js_image::emit(o, 3i64, _a3) };
    { let _a4 = it.result; crate::js_image::emit(o, 3i64, _a4) };
    crate::js_image::emit(o, 83i64, 0i64);
    await_result(o, it);
    crate::js_image::emit(o, 117i64, 0i64);
    crate::js_image::emit(o, 5i64, 0i64);
    crate::js_image::patch(o, empty, -1i64);
}

pub fn yield_star(o: &mut crate::js_image::Output, asynchronous: bool) {
    let mut it: Iterator = iterator(o, asynchronous);
    let mut kind: i64 = crate::js_image::temp(o);
    let mut received: i64 = crate::js_image::temp(o);
    let mut method: i64 = crate::js_image::temp(o);
    crate::js_image::emit(o, 2i64, 0i64);
    crate::js_image::emit(o, 4i64, received);
    crate::js_image::push_number(o, 0.0f64);
    crate::js_image::emit(o, 4i64, kind);
    let mut start: i64 = o.pc;
    let mut abrupt: i64 = resume_is(o, kind, 0i64);
    { let _a0 = it.next; crate::js_image::emit(o, 3i64, _a0) };
    crate::js_image::emit(o, 4i64, method);
    let mut next_call: i64 = crate::js_image::emit(o, 13i64, 0i64);
    crate::js_image::patch(o, abrupt, -1i64);
    let mut throwing: i64 = resume_is(o, kind, 1i64);
    if asynchronous {
        let mut failed: i64 = crate::js_image::emit(o, 56i64, 0i64);
        crate::js_image::emit(o, 3i64, received);
        crate::js_image::emit(o, 132i64, 0i64);
        crate::js_image::emit(o, 58i64, 0i64);
        crate::js_image::emit(o, 4i64, received);
        let mut resolved: i64 = crate::js_image::emit(o, 13i64, 0i64);
        crate::js_image::patch(o, failed, -1i64);
        crate::js_image::emit(o, 4i64, received);
        crate::js_image::push_number(o, 2.0f64);
        crate::js_image::emit(o, 4i64, kind);
        crate::js_image::emit(o, 13i64, start);
        crate::js_image::patch(o, resolved, -1i64);
    }
    let mut missing_return: i64 = delegate_method(o, it, method, b"return" as &[u8]);
    let mut return_call: i64 = crate::js_image::emit(o, 13i64, 0i64);
    crate::js_image::patch(o, missing_return, -1i64);
    crate::js_image::emit(o, 3i64, received);
    crate::js_image::emit(o, 15i64, 0i64);
    crate::js_image::patch(o, throwing, -1i64);
    let mut missing_throw: i64 = delegate_method(o, it, method, b"throw" as &[u8]);
    let mut throw_call: i64 = crate::js_image::emit(o, 13i64, 0i64);
    crate::js_image::patch(o, missing_throw, -1i64);
    iterator_close(o, it);
    crate::js_image::emit(o, 42i64, 4i64);
    crate::js_image::emit(o, 5i64, 0i64);
    crate::js_image::patch(o, next_call, -1i64);
    crate::js_image::patch(o, return_call, -1i64);
    crate::js_image::patch(o, throw_call, -1i64);
    { let _a1 = it.object; crate::js_image::emit(o, 3i64, _a1) };
    crate::js_image::emit(o, 3i64, method);
    crate::js_image::emit(o, 3i64, received);
    crate::js_image::emit(o, 83i64, 1i64);
    await_result(o, it);
    crate::js_image::emit(o, 117i64, 0i64);
    crate::js_image::emit(o, 6i64, 0i64);
    { let _a2 = it.result; crate::js_image::emit(o, 4i64, _a2) };
    crate::js_image::named(o, 79i64, b"done" as &[u8]);
    crate::js_image::emit(o, 12i64, 0i64);
    let mut finished: i64 = crate::js_image::emit(o, 14i64, 0i64);
    { let _a3 = it.result; crate::js_image::emit(o, 3i64, _a3) };
    if asynchronous {
        crate::js_image::named(o, 79i64, b"value" as &[u8]);
        crate::js_image::emit(o, 124i64, 0i64);
    } else {
        crate::js_image::emit(o, 126i64, 0i64);
    }
    crate::js_image::emit(o, 4i64, kind);
    crate::js_image::emit(o, 4i64, received);
    crate::js_image::emit(o, 13i64, start);
    crate::js_image::patch(o, finished, -1i64);
    { let _a4 = it.result; crate::js_image::emit(o, 3i64, _a4) };
    crate::js_image::named(o, 79i64, b"value" as &[u8]);
    let mut normal: i64 = resume_is(o, kind, 1i64);
    crate::js_image::emit(o, 15i64, 0i64);
    crate::js_image::patch(o, normal, -1i64);
    for &slot in ([it.object, it.next, it.result, kind, received, method])[..].iter() {
        crate::js_image::emit(o, 2i64, 0i64);
        crate::js_image::emit(o, 4i64, slot);
    }
}

pub fn resume_is(o: &mut crate::js_image::Output, kind: i64, wanted: i64) -> i64 {
    crate::js_image::emit(o, 3i64, kind);
    { let _a0 = ((wanted) as f64); crate::js_image::push_number(o, _a0) };
    crate::js_image::emit(o, 11i64, 0i64);
    return crate::js_image::emit(o, 14i64, 0i64);
}

pub fn delegate_method(o: &mut crate::js_image::Output, mut it: Iterator, method: i64, name: &[u8]) -> i64 {
    { let _a0 = it.object; crate::js_image::emit(o, 3i64, _a0) };
    crate::js_image::named(o, 79i64, name);
    crate::js_image::emit(o, 4i64, method);
    crate::js_image::emit(o, 3i64, method);
    crate::js_image::push_null(o);
    crate::js_image::emit(o, 41i64, 0i64);
    crate::js_image::emit(o, 12i64, 0i64);
    return crate::js_image::emit(o, 14i64, 0i64);
}

pub fn yield_resume(o: &mut crate::js_image::Output, asynchronous: bool) {
    if asynchronous {
        crate::js_image::emit(o, 132i64, 0i64);
    }
    crate::js_image::emit(o, 124i64, 0i64);
    crate::js_image::emit(o, 6i64, 0i64);
    crate::js_image::push_number(o, 0.0f64);
    crate::js_image::emit(o, 11i64, 0i64);
    let mut abrupt: i64 = crate::js_image::emit(o, 14i64, 0i64);
    crate::js_image::emit(o, 5i64, 0i64);
    let mut end: i64 = crate::js_image::emit(o, 13i64, 0i64);
    crate::js_image::patch(o, abrupt, -1i64);
    crate::js_image::push_number(o, 1.0f64);
    crate::js_image::emit(o, 11i64, 0i64);
    let mut throwing: i64 = crate::js_image::emit(o, 14i64, 0i64);
    if asynchronous {
        crate::js_image::emit(o, 132i64, 0i64);
    }
    crate::js_image::emit(o, 15i64, 0i64);
    crate::js_image::patch(o, throwing, -1i64);
    crate::js_image::emit(o, 55i64, 0i64);
    crate::js_image::patch(o, end, -1i64);
}

