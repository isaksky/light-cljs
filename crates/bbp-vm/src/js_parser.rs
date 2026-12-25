// Emitted from crates/big-boy-pants-js/src/js_parser.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub fn parse(p: &mut crate::js_syntax::Tree, source: &[u8]) -> bool {
    if (((source).len() as i64) > 67108864i64) {
        { let _a0 = crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }; crate::js_syntax::fail_at(p, _a0, b"JavaScript source limit exceeded" as &[u8], true) };
        return false;
    }
    if !(crate::program::source_text(source)) {
        crate::js_syntax::fail(p, b"Invalid source encoding" as &[u8]);
        return false;
    }
    (p.source).append_slice(&(source)[..]);
    { let _pv1 = crate::js_syntax::Node { kind: crate::js_syntax::Kind::Empty, tok: crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }, start: 0i64, end: 0i64, a: 0i64, b: 0i64, c: 0i64, d: 0i64, flags: 0i64, next: 0i64, scope: 0i64, binding: 0i64, ref_slot: -1i64, }; (p.nodes).push(_pv1) };
    p.cur = crate::js_lexer::scan(&(p.source)[..], 0i64);
    let mut start: crate::js_lexer::Token = p.cur;
    let mut statements: i64 = statement_list(p, false);
    if !(crate::js_syntax::done(&*(p))) {
        crate::js_syntax::fail(p, b"Unexpected token" as &[u8]);
    }
    p.root = { let _a2 = crate::js_syntax::Kind::Script; crate::js_syntax::add(p, _a2, start, statements, 0i64, 0i64, 0i64, 0i64) };
    return (((p.message).len() as i64) == 0i64);
}

pub fn statement_list(p: &mut crate::js_syntax::Tree, cases: bool) -> i64 {
    let mut list: crate::js_syntax::List = crate::js_syntax::List { first: 0i64, last: 0i64, };
    while ((!(crate::js_syntax::done(&*(p))) && !(crate::js_syntax::at(&*(p), b"}" as &[u8]))) && !((cases && (crate::js_syntax::at(&*(p), b"case" as &[u8]) || crate::js_syntax::at(&*(p), b"default" as &[u8]))))) {
        let mut before: i64 = p.cur.start;
        let mut n: i64 = statement(p);
        crate::js_syntax::link(p, &mut list, n);
        if ((p.cur.start == before) && !(crate::js_syntax::done(&*(p)))) {
            crate::js_syntax::fail(p, b"Unexpected token" as &[u8]);
            break;
        }
    }
    return list.first;
}

pub fn statement(p: &mut crate::js_syntax::Tree) -> i64 {
    if !(crate::js_syntax::enter(p)) {
        return 0i64;
    }
    let mut n: i64 = statement_inner(p);
    p.depth = (p.depth).wrapping_sub(1i64);
    return n;
}

pub fn statement_inner(p: &mut crate::js_syntax::Tree) -> i64 {
    let mut token: crate::js_lexer::Token = p.cur;
    if crate::js_syntax::eat(p, b";" as &[u8]) {
        return { let _a0 = crate::js_syntax::Kind::Empty; crate::js_syntax::add(p, _a0, token, 0i64, 0i64, 0i64, 0i64, 0i64) };
    }
    if crate::js_syntax::at(&*(p), b"{" as &[u8]) {
        return parse_block(p);
    }
    if ((crate::js_syntax::at(&*(p), b"var" as &[u8]) || crate::js_syntax::at(&*(p), b"const" as &[u8])) || (crate::js_syntax::at(&*(p), b"let" as &[u8]) && (((crate::js_syntax::ahead(&*(p)).kind == crate::js_lexer::Lexeme::Identifier) || crate::js_syntax::follows(&*(p), b"[" as &[u8])) || crate::js_syntax::follows(&*(p), b"{" as &[u8])))) {
        return declaration(p, false);
    }
    if crate::js_syntax::eat(p, b"function" as &[u8]) {
        return function_expression(p, token, 2i64);
    }
    if ((crate::js_syntax::at(&*(p), b"async" as &[u8]) && crate::js_syntax::follows(&*(p), b"function" as &[u8])) && !(crate::js_syntax::ahead(&*(p)).newline)) {
        crate::js_syntax::advance(p);
        crate::js_syntax::advance(p);
        return function_expression(p, token, 18i64);
    }
    if crate::js_syntax::eat(p, b"class" as &[u8]) {
        return class_expression(p, token, 2i64);
    }
    if crate::js_syntax::eat(p, b"with" as &[u8]) {
        let mut object: i64 = parenthesized(p);
        let mut body: i64 = statement(p);
        return { let _a1 = crate::js_syntax::Kind::With; crate::js_syntax::add(p, _a1, token, object, body, 0i64, 0i64, 0i64) };
    }
    if crate::js_syntax::eat(p, b"if" as &[u8]) {
        let mut test: i64 = parenthesized(p);
        let mut yes: i64 = statement(p);
        let mut no: i64 = 0i64;
        if crate::js_syntax::eat(p, b"else" as &[u8]) {
            no = statement(p);
        }
        return { let _a2 = crate::js_syntax::Kind::If; crate::js_syntax::add(p, _a2, token, test, yes, no, 0i64, 0i64) };
    }
    if crate::js_syntax::eat(p, b"while" as &[u8]) {
        let mut test: i64 = parenthesized(p);
        let mut body: i64 = statement(p);
        return { let _a3 = crate::js_syntax::Kind::While; crate::js_syntax::add(p, _a3, token, test, body, 0i64, 0i64, 0i64) };
    }
    if crate::js_syntax::eat(p, b"do" as &[u8]) {
        let mut body: i64 = statement(p);
        crate::js_syntax::expect(p, b"while" as &[u8]);
        let mut test: i64 = parenthesized(p);
        crate::js_syntax::eat(p, b";" as &[u8]);
        return { let _a4 = crate::js_syntax::Kind::DoWhile; crate::js_syntax::add(p, _a4, token, test, body, 0i64, 0i64, 0i64) };
    }
    if crate::js_syntax::eat(p, b"for" as &[u8]) {
        return for_statement(p, token);
    }
    if crate::js_syntax::eat(p, b"switch" as &[u8]) {
        return switch_statement(p, token);
    }
    if crate::js_syntax::eat(p, b"try" as &[u8]) {
        return try_statement(p, token);
    }
    if crate::js_syntax::eat(p, b"debugger" as &[u8]) {
        crate::js_syntax::semi(p);
        return { let _a5 = crate::js_syntax::Kind::Debugger; crate::js_syntax::add(p, _a5, token, 0i64, 0i64, 0i64, 0i64, 0i64) };
    }
    if crate::js_syntax::eat(p, b"return" as &[u8]) {
        if !(p.in_function) {
            crate::js_syntax::fail_at(p, token, b"Illegal return statement" as &[u8], false);
            return 0i64;
        }
        let mut value: i64 = 0i64;
        if (((!(p.cur.newline) && !(crate::js_syntax::done(&*(p)))) && !(crate::js_syntax::at(&*(p), b"}" as &[u8]))) && !(crate::js_syntax::at(&*(p), b";" as &[u8]))) {
            value = expression(p, 1i64);
        }
        crate::js_syntax::semi(p);
        return { let _a6 = crate::js_syntax::Kind::Return; crate::js_syntax::add(p, _a6, token, value, 0i64, 0i64, 0i64, 0i64) };
    }
    if crate::js_syntax::eat(p, b"throw" as &[u8]) {
        if p.cur.newline {
            crate::js_syntax::fail(p, b"Illegal newline after throw" as &[u8]);
            return 0i64;
        }
        let mut value: i64 = expression(p, 1i64);
        crate::js_syntax::semi(p);
        return { let _a7 = crate::js_syntax::Kind::Throw; crate::js_syntax::add(p, _a7, token, value, 0i64, 0i64, 0i64, 0i64) };
    }
    if (crate::js_syntax::eat(p, b"break" as &[u8]) || crate::js_syntax::eat(p, b"continue" as &[u8])) {
        let mut name: i64 = 0i64;
        if (!(p.cur.newline) && (p.cur.kind == crate::js_lexer::Lexeme::Identifier)) {
            name = crate::js_syntax::name_token(p);
        }
        crate::js_syntax::semi(p);
        return { let _a8 = if (&(crate::js_syntax::text(&*(p), token))[..] == &(b"break" as &[u8])[..]) {
            crate::js_syntax::Kind::Break
        } else { crate::js_syntax::Kind::Continue }; crate::js_syntax::add(p, _a8, token, name, 0i64, 0i64, 0i64, 0i64) };
    }
    if ((token.kind == crate::js_lexer::Lexeme::Identifier) && crate::js_syntax::follows(&*(p), b":" as &[u8])) {
        let mut name: i64 = crate::js_syntax::name_token(p);
        crate::js_syntax::advance(p);
        let mut body: i64 = statement(p);
        return { let _a9 = crate::js_syntax::Kind::Label; crate::js_syntax::add(p, _a9, token, name, body, 0i64, 0i64, 0i64) };
    }
    let mut expr: i64 = expression(p, 1i64);
    crate::js_syntax::semi(p);
    return { let _a10 = crate::js_syntax::Kind::Expression; crate::js_syntax::add(p, _a10, token, expr, 0i64, 0i64, 0i64, 0i64) };
}

pub fn parse_block(p: &mut crate::js_syntax::Tree) -> i64 {
    let mut token: crate::js_lexer::Token = p.cur;
    crate::js_syntax::expect(p, b"{" as &[u8]);
    let mut body: i64 = statement_list(p, false);
    crate::js_syntax::expect(p, b"}" as &[u8]);
    return { let _a0 = crate::js_syntax::Kind::Block; crate::js_syntax::add(p, _a0, token, body, 0i64, 0i64, 0i64, 0i64) };
}

pub fn declaration(p: &mut crate::js_syntax::Tree, in_for: bool) -> i64 {
    let mut token: crate::js_lexer::Token = crate::js_syntax::advance(p);
    let mut list: crate::js_syntax::List = crate::js_syntax::List { first: 0i64, last: 0i64, };
    loop {
        let mut start: crate::js_lexer::Token = p.cur;
        let mut lhs: i64 = pattern(p);
        let mut init: i64 = 0i64;
        if crate::js_syntax::eat(p, b"=" as &[u8]) {
            init = expression(p, 2i64);
        } else if (((&(crate::js_syntax::text(&*(p), token))[..] == &(b"const" as &[u8])[..]) || (p.nodes[(lhs) as usize].kind != crate::js_syntax::Kind::Name)) && !((in_for && (crate::js_syntax::at(&*(p), b"of" as &[u8]) || crate::js_syntax::at(&*(p), b"in" as &[u8]))))) {
            crate::js_syntax::fail_at(p, start, b"Missing initializer" as &[u8], false);
        }
        let mut n: i64 = { let _a0 = crate::js_syntax::Kind::Declarator; crate::js_syntax::add(p, _a0, start, lhs, init, 0i64, 0i64, 0i64) };
        crate::js_syntax::link(p, &mut list, n);
        if !(crate::js_syntax::eat(p, b"," as &[u8])) {
            break;
        }
    }
    if !(in_for) {
        crate::js_syntax::semi(p);
    }
    return { let _a1 = crate::js_syntax::Kind::Declaration; let _a2 = list.first; crate::js_syntax::add(p, _a1, token, _a2, 0i64, 0i64, 0i64, 0i64) };
}

pub fn pattern(p: &mut crate::js_syntax::Tree) -> i64 {
    let mut t: crate::js_lexer::Token = p.cur;
    if crate::js_syntax::eat(p, b"[" as &[u8]) {
        let mut parts: i64 = items(p, b"]" as &[u8], true);
        return { let _a0 = crate::js_syntax::Kind::Array; crate::js_syntax::add(p, _a0, t, parts, 0i64, 0i64, 0i64, 0i64) };
    }
    if crate::js_syntax::eat(p, b"{" as &[u8]) {
        let mut parts: i64 = properties(p, false, false);
        return { let _a1 = crate::js_syntax::Kind::Object; crate::js_syntax::add(p, _a1, t, parts, 0i64, 0i64, 0i64, 0i64) };
    }
    return crate::js_syntax::name_token(p);
}

pub fn items(p: &mut crate::js_syntax::Tree, close: &[u8], holes: bool) -> i64 {
    let mut old: bool = p.no_in;
    p.no_in = false;
    let mut list: crate::js_syntax::List = crate::js_syntax::List { first: 0i64, last: 0i64, };
    while (!(crate::js_syntax::done(&*(p))) && !(crate::js_syntax::at(&*(p), close))) {
        if (holes && crate::js_syntax::at(&*(p), b"," as &[u8])) {
            let mut token: crate::js_lexer::Token = crate::js_syntax::advance(p);
            let mut hole: i64 = { let _a0 = crate::js_syntax::Kind::Hole; crate::js_syntax::add(p, _a0, token, 0i64, 0i64, 0i64, 0i64, 0i64) };
            crate::js_syntax::link(p, &mut list, hole);
            continue;
        }
        let mut item: i64 = spread_or_value(p);
        crate::js_syntax::link(p, &mut list, item);
        if !(crate::js_syntax::eat(p, b"," as &[u8])) {
            break;
        }
    }
    crate::js_syntax::expect(p, close);
    p.no_in = old;
    return list.first;
}

pub fn spread_or_value(p: &mut crate::js_syntax::Tree) -> i64 {
    let mut token: crate::js_lexer::Token = p.cur;
    if crate::js_syntax::eat(p, b"..." as &[u8]) {
        let mut value: i64 = expression(p, 2i64);
        return { let _a0 = crate::js_syntax::Kind::Spread; crate::js_syntax::add(p, _a0, token, value, 0i64, 0i64, 0i64, 0i64) };
    }
    return expression(p, 2i64);
}

pub fn expression(p: &mut crate::js_syntax::Tree, min_prec: i64) -> i64 {
    if !(crate::js_syntax::enter(p)) {
        return 0i64;
    }
    let mut left: i64 = primary(p, min_prec);
    let mut operations: i64 = 0i64;
    while !(crate::js_syntax::done(&*(p))) {
        operations = (operations).wrapping_add(1i64);
        if (operations > 4096i64) {
            { let _a0 = p.cur; crate::js_syntax::fail_at(p, _a0, b"JavaScript expression limit exceeded" as &[u8], true) };
            break;
        }
        let mut op: crate::js_lexer::Token = p.cur;
        let s_buf = bbp_rt::ArenaVec::from_slice(crate::js_syntax::text(&*(p), op));
        let s: &[u8] = &s_buf[..];
        let mut optional: bool = crate::js_syntax::eat(p, b"?." as &[u8]);
        let mut flags: i64 = chain_flags(&*(p), left, optional);
        if (((optional || (&(s)[..] == &(b"." as &[u8])[..])) || (&(s)[..] == &(b"[" as &[u8])[..])) || ((&(s)[..] == &(b"(" as &[u8])[..]) && (min_prec <= 18i64))) {
            if crate::js_syntax::eat(p, b"(" as &[u8]) {
                let mut args: i64 = items(p, b")" as &[u8], false);
                left = { let _a1 = crate::js_syntax::Kind::Call; crate::js_syntax::join(p, _a1, op, left, args, flags) };
            } else if crate::js_syntax::eat(p, b"[" as &[u8]) {
                let mut old: bool = p.no_in;
                p.no_in = false;
                let mut key: i64 = expression(p, 1i64);
                p.no_in = old;
                crate::js_syntax::expect(p, b"]" as &[u8]);
                left = { let _a2 = crate::js_syntax::Kind::Member; let _a3 = (flags | 128i64); crate::js_syntax::join(p, _a2, op, left, key, _a3) };
            } else {
                if !(optional) {
                    crate::js_syntax::expect(p, b"." as &[u8]);
                }
                let mut private_key: bool = crate::js_syntax::eat(p, b"#" as &[u8]);
                let mut key: i64 = crate::js_syntax::name_token(p);
                left = { let _a4 = crate::js_syntax::Kind::Member; let _a5 = if private_key {
                    (flags | 4096i64)
                } else { flags }; crate::js_syntax::join(p, _a4, op, left, key, _a5) };
            }
            continue;
        }
        if (&(s)[..] == &(b"`" as &[u8])[..]) {
            if ((flags & 1048576i64) != 0i64) {
                crate::js_syntax::fail(p, b"Tagged template on optional chain" as &[u8]);
                break;
            }
            let mut template: i64 = template_literal(p);
            left = { let _a6 = crate::js_syntax::Kind::Tagged; crate::js_syntax::join(p, _a6, op, left, template, 0i64) };
            continue;
        }
        if ((((&(s)[..] == &(b"++" as &[u8])[..]) || (&(s)[..] == &(b"--" as &[u8])[..])) && (min_prec <= 17i64)) && !(op.newline)) {
            if !(assignable(&*(p), left, false)) {
                crate::js_syntax::fail(p, b"Invalid update target" as &[u8]);
                break;
            }
            crate::js_syntax::advance(p);
            left = { let _a7 = crate::js_syntax::Kind::Update; crate::js_syntax::join(p, _a7, op, left, 0i64, 256i64) };
            continue;
        }
        let mut prec: i64 = precedence(s);
        if ((prec < min_prec) || ((&(s)[..] == &(b"in" as &[u8])[..]) && p.no_in)) {
            break;
        }
        crate::js_syntax::advance(p);
        if (prec == 3i64) {
            let mut old: bool = p.no_in;
            p.no_in = false;
            let mut yes: i64 = expression(p, 2i64);
            p.no_in = old;
            crate::js_syntax::expect(p, b":" as &[u8]);
            let mut no: i64 = expression(p, 2i64);
            let mut start: i64 = p.nodes[(left) as usize].start;
            left = { let _a8 = crate::js_syntax::Kind::Conditional; crate::js_syntax::add(p, _a8, op, left, yes, no, 0i64, 0i64) };
            p.nodes[(left) as usize].start = start;
            continue;
        }
        if ((prec == 2i64) && !({ let _a9 = (&(s)[..] == &(b"=" as &[u8])[..]); assignable(&*(p), left, _a9) })) {
            crate::js_syntax::fail_at(p, op, b"Invalid assignment target" as &[u8], false);
            break;
        }
        if (((prec == 15i64) && (p.nodes[(left) as usize].kind == crate::js_syntax::Kind::Unary)) && ((p.nodes[(left) as usize].flags & 1024i64) == 0i64)) {
            crate::js_syntax::fail_at(p, op, b"Unary expression before exponentiation" as &[u8], false);
            break;
        }
        let mut right: i64 = { let _a10 = if ((prec == 2i64) || (prec == 15i64)) {
            prec
        } else { (prec).wrapping_add(1i64) }; expression(p, _a10) };
        if (((prec >= 4i64) && (prec <= 6i64)) && (logical_mixture(&*(p), left, s) || logical_mixture(&*(p), right, s))) {
            crate::js_syntax::fail_at(p, op, b"Nullish coalescing requires parentheses with logical operations" as &[u8], false);
            break;
        }
        left = { let _a11 = if (prec == 2i64) {
            crate::js_syntax::Kind::Assignment
        } else { crate::js_syntax::Kind::Binary }; crate::js_syntax::join(p, _a11, op, left, right, 0i64) };
    }
    p.depth = (p.depth).wrapping_sub(1i64);
    return left;
}

pub fn primary(p: &mut crate::js_syntax::Tree, min_prec: i64) -> i64 {
    let mut token: crate::js_lexer::Token = p.cur;
    let s_buf = bbp_rt::ArenaVec::from_slice(crate::js_syntax::text(&*(p), token));
    let s: &[u8] = &s_buf[..];
    if ((((((token.kind == crate::js_lexer::Lexeme::String) || (token.kind == crate::js_lexer::Lexeme::Number)) || (token.kind == crate::js_lexer::Lexeme::BigInt)) || (&(s)[..] == &(b"null" as &[u8])[..])) || (&(s)[..] == &(b"true" as &[u8])[..])) || (&(s)[..] == &(b"false" as &[u8])[..])) {
        crate::js_syntax::advance(p);
        return { let _a0 = crate::js_syntax::Kind::Literal; crate::js_syntax::add(p, _a0, token, 0i64, 0i64, 0i64, 0i64, 0i64) };
    }
    if ((&(s)[..] == &(b"/" as &[u8])[..]) || (&(s)[..] == &(b"/=" as &[u8])[..])) {
        let mut t: crate::js_lexer::Token = { let _a1 = token.start; crate::js_lexer::scan_regexp(&(p.source)[..], _a1) };
        p.cur = t;
        crate::js_syntax::advance(p);
        return { let _a2 = crate::js_syntax::Kind::Literal; crate::js_syntax::add(p, _a2, t, 0i64, 0i64, 0i64, 0i64, 0i64) };
    }
    if (&(s)[..] == &(b"`" as &[u8])[..]) {
        return template_literal(p);
    }
    if crate::js_syntax::eat(p, b"(" as &[u8]) {
        return group(p, token, 0i64);
    }
    if crate::js_syntax::eat(p, b"[" as &[u8]) {
        let mut elements: i64 = items(p, b"]" as &[u8], true);
        return { let _a3 = crate::js_syntax::Kind::Array; crate::js_syntax::add(p, _a3, token, elements, 0i64, 0i64, 0i64, 0i64) };
    }
    if crate::js_syntax::eat(p, b"{" as &[u8]) {
        let mut fields: i64 = properties(p, false, false);
        return { let _a4 = crate::js_syntax::Kind::Object; crate::js_syntax::add(p, _a4, token, fields, 0i64, 0i64, 0i64, 0i64) };
    }
    if crate::js_syntax::eat(p, b"this" as &[u8]) {
        return { let _a5 = crate::js_syntax::Kind::This; crate::js_syntax::add(p, _a5, token, 0i64, 0i64, 0i64, 0i64, 0i64) };
    }
    if crate::js_syntax::eat(p, b"super" as &[u8]) {
        return { let _a6 = crate::js_syntax::Kind::Super; crate::js_syntax::add(p, _a6, token, 0i64, 0i64, 0i64, 0i64, 0i64) };
    }
    if crate::js_syntax::eat(p, b"function" as &[u8]) {
        return function_expression(p, token, 0i64);
    }
    if crate::js_syntax::eat(p, b"class" as &[u8]) {
        return class_expression(p, token, 0i64);
    }
    if crate::js_syntax::eat(p, b"new" as &[u8]) {
        if crate::js_syntax::eat(p, b"." as &[u8]) {
            crate::js_syntax::expect(p, b"target" as &[u8]);
            return { let _a7 = crate::js_syntax::Kind::NewTarget; crate::js_syntax::add(p, _a7, token, 0i64, 0i64, 0i64, 0i64, 0i64) };
        }
        let mut ctor: i64 = expression(p, 19i64);
        if ((p.nodes[(ctor) as usize].flags & 1049600i64) == 1048576i64) {
            crate::js_syntax::fail_at(p, token, b"Optional chain in new expression" as &[u8], false);
        }
        let mut args: i64 = 0i64;
        if crate::js_syntax::eat(p, b"(" as &[u8]) {
            args = items(p, b")" as &[u8], false);
        }
        return { let _a8 = crate::js_syntax::Kind::Construct; crate::js_syntax::add(p, _a8, token, ctor, args, 0i64, 0i64, 0i64) };
    }
    if (((p.context & 8i64) != 0i64) && crate::js_syntax::eat(p, b"yield" as &[u8])) {
        if (((((((p.cur.newline || crate::js_syntax::done(&*(p))) || crate::js_syntax::at(&*(p), b";" as &[u8])) || crate::js_syntax::at(&*(p), b"}" as &[u8])) || crate::js_syntax::at(&*(p), b")" as &[u8])) || crate::js_syntax::at(&*(p), b"]" as &[u8])) || crate::js_syntax::at(&*(p), b"," as &[u8])) || crate::js_syntax::at(&*(p), b":" as &[u8])) {
            return { let _a9 = crate::js_syntax::Kind::Yield; crate::js_syntax::add(p, _a9, token, 0i64, 0i64, 0i64, 0i64, 0i64) };
        }
        let mut delegated: bool = crate::js_syntax::eat(p, b"*" as &[u8]);
        let mut arg: i64 = expression(p, 2i64);
        return { let _a10 = crate::js_syntax::Kind::Yield; let _a11 = if delegated {
            8192i64
        } else { 0i64 }; crate::js_syntax::add(p, _a10, token, arg, 0i64, 0i64, 0i64, _a11) };
    }
    if (((p.context & 16i64) != 0i64) && crate::js_syntax::eat(p, b"await" as &[u8])) {
        let mut arg: i64 = expression(p, 16i64);
        return { let _a12 = crate::js_syntax::Kind::Await; crate::js_syntax::add(p, _a12, token, arg, 0i64, 0i64, 0i64, 0i64) };
    }
    if prefix_operator(s) {
        crate::js_syntax::advance(p);
        let mut arg: i64 = expression(p, 16i64);
        if ((&(s)[..] == &(b"++" as &[u8])[..]) || (&(s)[..] == &(b"--" as &[u8])[..])) {
            if !(assignable(&*(p), arg, false)) {
                crate::js_syntax::fail_at(p, token, b"Invalid update target" as &[u8], false);
            }
            return { let _a13 = crate::js_syntax::Kind::Update; crate::js_syntax::add(p, _a13, token, arg, 0i64, 0i64, 0i64, 0i64) };
        }
        return { let _a14 = crate::js_syntax::Kind::Unary; crate::js_syntax::add(p, _a14, token, arg, 0i64, 0i64, 0i64, 0i64) };
    }
    if crate::js_syntax::eat(p, b"#" as &[u8]) {
        let mut private_name: i64 = crate::js_syntax::name_token(p);
        p.nodes[(private_name) as usize].flags |= 4096i64;
        return private_name;
    }
    if ((token.kind != crate::js_lexer::Lexeme::Identifier) || crate::js_syntax::keyword(s)) {
        crate::js_syntax::fail(p, b"Unexpected token in expression" as &[u8]);
        return 0i64;
    }
    let mut name: i64 = crate::js_syntax::name_token(p);
    if ((&(s)[..] == &(b"async" as &[u8])[..]) && !(p.cur.newline)) {
        if crate::js_syntax::eat(p, b"function" as &[u8]) {
            return function_expression(p, token, 16i64);
        }
        if (((min_prec <= 2i64) && (p.cur.kind == crate::js_lexer::Lexeme::Identifier)) && crate::js_syntax::follows(&*(p), b"=>" as &[u8])) {
            let mut param: i64 = crate::js_syntax::name_token(p);
            crate::js_syntax::expect(p, b"=>" as &[u8]);
            return function_body(p, token, 0i64, param, 17i64);
        }
        if ((min_prec <= 2i64) && crate::js_syntax::eat(p, b"(" as &[u8])) {
            return group(p, token, name);
        }
    }
    if (((min_prec <= 2i64) && !(p.cur.newline)) && crate::js_syntax::eat(p, b"=>" as &[u8])) {
        return function_body(p, token, 0i64, name, 1i64);
    }
    return name;
}

pub fn template_literal(p: &mut crate::js_syntax::Tree) -> i64 {
    let mut start: crate::js_lexer::Token = p.cur;
    let mut parts: crate::js_syntax::List = crate::js_syntax::List { first: 0i64, last: 0i64, };
    loop {
        let mut t: crate::js_lexer::Token = { let _a0 = p.cur.start; crate::js_lexer::scan_template(&(p.source)[..], _a0) };
        if (t.kind == crate::js_lexer::Lexeme::Invalid) {
            crate::js_syntax::fail(p, b"Unterminated template literal" as &[u8]);
            return 0i64;
        }
        p.cur = t;
        crate::js_syntax::advance(p);
        let mut part: i64 = { let _a1 = crate::js_syntax::Kind::Literal; crate::js_syntax::add(p, _a1, t, 0i64, 0i64, 0i64, 0i64, 0i64) };
        crate::js_syntax::link(p, &mut parts, part);
        if (p.source[((t.end).wrapping_sub(1i64)) as usize] == 96u8) {
            break;
        }
        let mut n: i64 = expression(p, 1i64);
        crate::js_syntax::link(p, &mut parts, n);
        if !(crate::js_syntax::at(&*(p), b"}" as &[u8])) {
            crate::js_syntax::fail(p, b"Missing } in template expression" as &[u8]);
            return 0i64;
        }
    }
    return { let _a2 = crate::js_syntax::Kind::Template; let _a3 = parts.first; crate::js_syntax::add(p, _a2, start, _a3, 0i64, 0i64, 0i64, 0i64) };
}

pub fn group(p: &mut crate::js_syntax::Tree, mut start: crate::js_lexer::Token, async_head: i64) -> i64 {
    let mut list: crate::js_syntax::List = crate::js_syntax::List { first: 0i64, last: 0i64, };
    let mut comma: crate::js_lexer::Token = crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, };
    let mut comma_end: bool = false;
    let mut spread: bool = false;
    let mut old: bool = p.no_in;
    p.no_in = false;
    while (!(crate::js_syntax::done(&*(p))) && !(crate::js_syntax::at(&*(p), b")" as &[u8]))) {
        let mut item: i64 = spread_or_value(p);
        crate::js_syntax::link(p, &mut list, item);
        spread = (spread || (p.nodes[(item) as usize].kind == crate::js_syntax::Kind::Spread));
        comma = p.cur;
        comma_end = crate::js_syntax::eat(p, b"," as &[u8]);
        if !(comma_end) {
            break;
        }
    }
    crate::js_syntax::expect(p, b")" as &[u8]);
    p.no_in = old;
    if (!(p.cur.newline) && crate::js_syntax::eat(p, b"=>" as &[u8])) {
        if (comma_end && (p.nodes[(list.last) as usize].kind == crate::js_syntax::Kind::Spread)) {
            crate::js_syntax::fail_at(p, comma, b"Rest parameter must be last" as &[u8], false);
        }
        return { let _a0 = list.first; let _a1 = if (async_head == 0i64) {
            1i64
        } else { 17i64 }; function_body(p, start, 0i64, _a0, _a1) };
    }
    if (async_head != 0i64) {
        return { let _a2 = crate::js_syntax::Kind::Call; let _a3 = list.first; crate::js_syntax::join(p, _a2, start, async_head, _a3, 0i64) };
    }
    if (((list.first == 0i64) || spread) || comma_end) {
        crate::js_syntax::fail_at(p, start, b"Invalid parenthesized expression" as &[u8], false);
        return 0i64;
    }
    let mut n: i64 = list.first;
    let mut right: i64 = p.nodes[(n) as usize].next;
    p.nodes[(n) as usize].next = 0i64;
    while (right != 0i64) {
        let mut next: i64 = p.nodes[(right) as usize].next;
        p.nodes[(right) as usize].next = 0i64;
        let mut separator: crate::js_lexer::Token = { let _a4 = p.nodes[(n) as usize].end; crate::js_lexer::scan(&(p.source)[..], _a4) };
        let mut end: i64 = p.nodes[(right) as usize].end;
        n = { let _a5 = crate::js_syntax::Kind::Binary; crate::js_syntax::join(p, _a5, separator, n, right, 0i64) };
        p.nodes[(n) as usize].end = end;
        right = next;
    }
    p.nodes[(n) as usize].flags |= 1024i64;
    { let _ix6 = (n) as usize; let _rhs7 = p.previous; p.nodes[_ix6].end = _rhs7; }
    return n;
}

pub fn function_body(p: &mut crate::js_syntax::Tree, mut token: crate::js_lexer::Token, name: i64, params: i64, flags: i64) -> i64 {
    let mut enclosing: i64 = p.context;
    let mut inner: bool = p.in_function;
    let mut no_in: bool = p.no_in;
    p.context = flags;
    p.in_function = true;
    p.no_in = false;
    let mut concise: bool = (((flags & 1i64) != 0i64) && !(crate::js_syntax::at(&*(p), b"{" as &[u8])));
    let mut body: i64 = if concise {
        expression(p, 2i64)
    } else { parse_block(p) };
    p.context = enclosing;
    p.in_function = inner;
    p.no_in = no_in;
    let mut f: i64 = if concise {
        (flags | 524288i64)
    } else { flags };
    return { let _a0 = crate::js_syntax::Kind::Function; let _a1 = p.previous; crate::js_syntax::add(p, _a0, token, name, params, body, _a1, f) };
}

pub fn properties(p: &mut crate::js_syntax::Tree, class_body: bool, derived: bool) -> i64 {
    let mut list: crate::js_syntax::List = crate::js_syntax::List { first: 0i64, last: 0i64, };
    while (!(crate::js_syntax::done(&*(p))) && !(crate::js_syntax::at(&*(p), b"}" as &[u8]))) {
        if (class_body && crate::js_syntax::eat(p, b";" as &[u8])) {
            continue;
        }
        let mut n: i64 = property(p, class_body, derived);
        crate::js_syntax::link(p, &mut list, n);
        if (!(class_body) && !(crate::js_syntax::eat(p, b"," as &[u8]))) {
            break;
        }
    }
    crate::js_syntax::expect(p, b"}" as &[u8]);
    return list.first;
}

pub fn property(p: &mut crate::js_syntax::Tree, class_body: bool, derived: bool) -> i64 {
    let mut start: crate::js_lexer::Token = p.cur;
    let mut flags: i64 = 0i64;
    if (!(class_body) && crate::js_syntax::at(&*(p), b"..." as &[u8])) {
        return spread_or_value(p);
    }
    if (class_body && crate::js_syntax::at(&*(p), b"static" as &[u8])) {
        if crate::js_syntax::follows(&*(p), b"{" as &[u8]) {
            crate::js_syntax::advance(p);
            let mut body: i64 = parse_block(p);
            return { let _a0 = crate::js_syntax::Kind::StaticBlock; crate::js_syntax::add(p, _a0, start, body, 0i64, 0i64, 0i64, 0i64) };
        }
        if property_modifier(&*(p)) {
            crate::js_syntax::advance(p);
            flags |= 2048i64;
        }
    }
    if ((crate::js_syntax::at(&*(p), b"async" as &[u8]) && property_modifier(&*(p))) && !(crate::js_syntax::ahead(&*(p)).newline)) {
        crate::js_syntax::advance(p);
        flags |= 16i64;
    } else if (crate::js_syntax::at(&*(p), b"get" as &[u8]) && property_modifier(&*(p))) {
        crate::js_syntax::advance(p);
        flags |= 32i64;
    } else if (crate::js_syntax::at(&*(p), b"set" as &[u8]) && property_modifier(&*(p))) {
        crate::js_syntax::advance(p);
        flags |= 64i64;
    }
    if crate::js_syntax::eat(p, b"*" as &[u8]) {
        flags |= 8i64;
    }
    let (mut key, mut key_flags) = property_key(p);
    flags |= key_flags;
    if (!(class_body) && ((flags & 4096i64) != 0i64)) {
        crate::js_syntax::fail_at(p, start, b"Private name outside a class" as &[u8], false);
    }
    let mut value: i64 = 0i64;
    if crate::js_syntax::eat(p, b"(" as &[u8]) {
        flags |= 4i64;
        if class_body {
            flags |= 65536i64;
            if (((flags & 6272i64) == 0i64) && (&(crate::js_syntax::spelling(&*(p), key))[..] == &(b"constructor" as &[u8])[..])) {
                flags |= 131072i64;
                if derived {
                    flags |= 262144i64;
                }
            }
        }
        let mut params: i64 = items(p, b")" as &[u8], false);
        if ((((flags & 32i64) != 0i64) && (params != 0i64)) || (((flags & 64i64) != 0i64) && (crate::js_syntax::list_length(&*(p), params) != 1i64))) {
            crate::js_syntax::fail_at(p, start, b"Invalid accessor parameter list" as &[u8], false);
        }
        value = function_body(p, start, 0i64, params, flags);
    } else if ((flags & 120i64) != 0i64) {
        crate::js_syntax::fail(p, b"Expected method parameters" as &[u8]);
    } else if class_body {
        if crate::js_syntax::eat(p, b"=" as &[u8]) {
            value = expression(p, 2i64);
        }
        crate::js_syntax::semi(p);
        return { let _a1 = crate::js_syntax::Kind::Field; crate::js_syntax::add(p, _a1, start, key, value, 0i64, 0i64, flags) };
    } else if crate::js_syntax::eat(p, b":" as &[u8]) {
        value = expression(p, 2i64);
    } else {
        if ((key_flags != 0i64) || (p.nodes[(key) as usize].kind != crate::js_syntax::Kind::Name)) {
            crate::js_syntax::fail(p, b"Expected property value" as &[u8]);
        }
        flags |= 16384i64;
        value = { let _a2 = crate::js_syntax::Kind::Name; crate::js_syntax::add(p, _a2, start, 0i64, 0i64, 0i64, 0i64, 0i64) };
        let mut eq: crate::js_lexer::Token = p.cur;
        if crate::js_syntax::eat(p, b"=" as &[u8]) {
            let mut init: i64 = expression(p, 2i64);
            value = { let _a3 = crate::js_syntax::Kind::Assignment; crate::js_syntax::join(p, _a3, eq, value, init, 0i64) };
        }
    }
    return { let _a4 = crate::js_syntax::Kind::Property; crate::js_syntax::add(p, _a4, start, key, value, 0i64, 0i64, flags) };
}

pub fn property_modifier(p: &crate::js_syntax::Tree) -> bool {
    let mut t: crate::js_lexer::Token = crate::js_syntax::ahead(p);
    let s: &[u8] = crate::js_syntax::text(p, t);
    return (((((((t.kind == crate::js_lexer::Lexeme::Identifier) || (t.kind == crate::js_lexer::Lexeme::String)) || (t.kind == crate::js_lexer::Lexeme::Number)) || (t.kind == crate::js_lexer::Lexeme::BigInt)) || (&(s)[..] == &(b"[" as &[u8])[..])) || (&(s)[..] == &(b"#" as &[u8])[..])) || (&(s)[..] == &(b"*" as &[u8])[..]));
}

pub fn property_key(p: &mut crate::js_syntax::Tree) -> (i64, i64) {
    if crate::js_syntax::eat(p, b"[" as &[u8]) {
        let mut key: i64 = expression(p, 2i64);
        crate::js_syntax::expect(p, b"]" as &[u8]);
        return (key, 128i64);
    }
    if crate::js_syntax::eat(p, b"#" as &[u8]) {
        let mut key: i64 = crate::js_syntax::name_token(p);
        return (key, 4096i64);
    }
    if (((p.cur.kind == crate::js_lexer::Lexeme::String) || (p.cur.kind == crate::js_lexer::Lexeme::Number)) || (p.cur.kind == crate::js_lexer::Lexeme::BigInt)) {
        let mut token: crate::js_lexer::Token = crate::js_syntax::advance(p);
        return ({ let _a0 = crate::js_syntax::Kind::Literal; crate::js_syntax::add(p, _a0, token, 0i64, 0i64, 0i64, 0i64, 0i64) }, 0i64);
    }
    return (crate::js_syntax::name_token(p), 0i64);
}

pub fn function_expression(p: &mut crate::js_syntax::Tree, mut token: crate::js_lexer::Token, flags: i64) -> i64 {
    let mut generator: bool = crate::js_syntax::eat(p, b"*" as &[u8]);
    let mut name: i64 = 0i64;
    if ((p.cur.kind == crate::js_lexer::Lexeme::Identifier) || ((flags & 2i64) != 0i64)) {
        name = crate::js_syntax::name_token(p);
    }
    crate::js_syntax::expect(p, b"(" as &[u8]);
    let mut params: i64 = items(p, b")" as &[u8], false);
    return { let _a0 = if generator {
        (flags | 8i64)
    } else { flags }; function_body(p, token, name, params, _a0) };
}

pub fn class_expression(p: &mut crate::js_syntax::Tree, mut token: crate::js_lexer::Token, flags: i64) -> i64 {
    let mut name: i64 = 0i64;
    if (((flags & 2i64) != 0i64) || ((p.cur.kind == crate::js_lexer::Lexeme::Identifier) && !(crate::js_syntax::at(&*(p), b"extends" as &[u8])))) {
        name = crate::js_syntax::name_token(p);
    }
    let mut base: i64 = 0i64;
    if crate::js_syntax::eat(p, b"extends" as &[u8]) {
        base = expression(p, 18i64);
    }
    crate::js_syntax::expect(p, b"{" as &[u8]);
    let mut body: i64 = { let _a0 = (base != 0i64); properties(p, true, _a0) };
    return { let _a1 = crate::js_syntax::Kind::Class; crate::js_syntax::add(p, _a1, token, name, base, body, 0i64, flags) };
}

pub fn prefix_operator(op: &[u8]) -> bool {
    return (((((((((&(op)[..] == &(b"+" as &[u8])[..]) || (&(op)[..] == &(b"-" as &[u8])[..])) || (&(op)[..] == &(b"~" as &[u8])[..])) || (&(op)[..] == &(b"!" as &[u8])[..])) || (&(op)[..] == &(b"typeof" as &[u8])[..])) || (&(op)[..] == &(b"void" as &[u8])[..])) || (&(op)[..] == &(b"delete" as &[u8])[..])) || (&(op)[..] == &(b"++" as &[u8])[..])) || (&(op)[..] == &(b"--" as &[u8])[..]));
}

pub fn assignable(p: &crate::js_syntax::Tree, n: i64, pattern: bool) -> bool {
    let mut x: crate::js_syntax::Node = p.nodes[(n) as usize];
    return (((x.kind == crate::js_syntax::Kind::Name) || ((x.kind == crate::js_syntax::Kind::Member) && ((x.flags & 1048576i64) == 0i64))) || (pattern && ((x.kind == crate::js_syntax::Kind::Array) || (x.kind == crate::js_syntax::Kind::Object))));
}

pub fn chain_flags(p: &crate::js_syntax::Tree, left: i64, optional: bool) -> i64 {
    let mut f: i64 = p.nodes[(left) as usize].flags;
    if optional {
        return 1049088i64;
    }
    return if ((f & 1024i64) == 0i64) {
        (f & 1048576i64)
    } else { 0i64 };
}

pub fn precedence(op: &[u8]) -> i64 {
    if (&(op)[..] == &(b"," as &[u8])[..]) {
        return 1i64;
    }
    if ((((((((((((((((&(op)[..] == &(b"=" as &[u8])[..]) || (&(op)[..] == &(b"+=" as &[u8])[..])) || (&(op)[..] == &(b"-=" as &[u8])[..])) || (&(op)[..] == &(b"*=" as &[u8])[..])) || (&(op)[..] == &(b"/=" as &[u8])[..])) || (&(op)[..] == &(b"%=" as &[u8])[..])) || (&(op)[..] == &(b"&=" as &[u8])[..])) || (&(op)[..] == &(b"|=" as &[u8])[..])) || (&(op)[..] == &(b"^=" as &[u8])[..])) || (&(op)[..] == &(b"**=" as &[u8])[..])) || (&(op)[..] == &(b"<<=" as &[u8])[..])) || (&(op)[..] == &(b">>=" as &[u8])[..])) || (&(op)[..] == &(b">>>=" as &[u8])[..])) || (&(op)[..] == &(b"&&=" as &[u8])[..])) || (&(op)[..] == &(b"||=" as &[u8])[..])) || (&(op)[..] == &(b"??=" as &[u8])[..])) {
        return 2i64;
    }
    if (&(op)[..] == &(b"?" as &[u8])[..]) {
        return 3i64;
    }
    if (&(op)[..] == &(b"??" as &[u8])[..]) {
        return 4i64;
    }
    if (&(op)[..] == &(b"||" as &[u8])[..]) {
        return 5i64;
    }
    if (&(op)[..] == &(b"&&" as &[u8])[..]) {
        return 6i64;
    }
    if (&(op)[..] == &(b"|" as &[u8])[..]) {
        return 7i64;
    }
    if (&(op)[..] == &(b"^" as &[u8])[..]) {
        return 8i64;
    }
    if (&(op)[..] == &(b"&" as &[u8])[..]) {
        return 9i64;
    }
    if ((((&(op)[..] == &(b"==" as &[u8])[..]) || (&(op)[..] == &(b"!=" as &[u8])[..])) || (&(op)[..] == &(b"===" as &[u8])[..])) || (&(op)[..] == &(b"!==" as &[u8])[..])) {
        return 10i64;
    }
    if ((((((&(op)[..] == &(b"<" as &[u8])[..]) || (&(op)[..] == &(b"<=" as &[u8])[..])) || (&(op)[..] == &(b">" as &[u8])[..])) || (&(op)[..] == &(b">=" as &[u8])[..])) || (&(op)[..] == &(b"in" as &[u8])[..])) || (&(op)[..] == &(b"instanceof" as &[u8])[..])) {
        return 11i64;
    }
    if (((&(op)[..] == &(b"<<" as &[u8])[..]) || (&(op)[..] == &(b">>" as &[u8])[..])) || (&(op)[..] == &(b">>>" as &[u8])[..])) {
        return 12i64;
    }
    if ((&(op)[..] == &(b"+" as &[u8])[..]) || (&(op)[..] == &(b"-" as &[u8])[..])) {
        return 13i64;
    }
    if (((&(op)[..] == &(b"*" as &[u8])[..]) || (&(op)[..] == &(b"/" as &[u8])[..])) || (&(op)[..] == &(b"%" as &[u8])[..])) {
        return 14i64;
    }
    if (&(op)[..] == &(b"**" as &[u8])[..]) {
        return 15i64;
    }
    return 0i64;
}

pub fn logical_mixture(p: &crate::js_syntax::Tree, operand: i64, op: &[u8]) -> bool {
    let mut x: crate::js_syntax::Node = p.nodes[(operand) as usize];
    if ((x.kind != crate::js_syntax::Kind::Binary) || ((x.flags & 1024i64) != 0i64)) {
        return false;
    }
    let inner: &[u8] = { let _a0 = x.tok; crate::js_syntax::text(p, _a0) };
    return (((&(op)[..] == &(b"??" as &[u8])[..]) && ((&(inner)[..] == &(b"&&" as &[u8])[..]) || (&(inner)[..] == &(b"||" as &[u8])[..]))) || ((&(inner)[..] == &(b"??" as &[u8])[..]) && ((&(op)[..] == &(b"&&" as &[u8])[..]) || (&(op)[..] == &(b"||" as &[u8])[..]))));
}

pub fn parenthesized(p: &mut crate::js_syntax::Tree) -> i64 {
    crate::js_syntax::expect(p, b"(" as &[u8]);
    let mut n: i64 = expression(p, 1i64);
    crate::js_syntax::expect(p, b")" as &[u8]);
    return n;
}

pub fn for_statement(p: &mut crate::js_syntax::Tree, mut token: crate::js_lexer::Token) -> i64 {
    let mut asynchronous: bool = crate::js_syntax::eat(p, b"await" as &[u8]);
    if (asynchronous && ((p.context & 16i64) == 0i64)) {
        crate::js_syntax::fail(p, b"for await outside async function" as &[u8]);
    }
    crate::js_syntax::expect(p, b"(" as &[u8]);
    let mut old: bool = p.no_in;
    p.no_in = true;
    let mut init: i64 = 0i64;
    if ((crate::js_syntax::at(&*(p), b"var" as &[u8]) || crate::js_syntax::at(&*(p), b"let" as &[u8])) || crate::js_syntax::at(&*(p), b"const" as &[u8])) {
        init = declaration(p, true);
    } else if !(crate::js_syntax::at(&*(p), b";" as &[u8])) {
        init = expression(p, 1i64);
    }
    p.no_in = old;
    if (crate::js_syntax::at(&*(p), b"of" as &[u8]) || crate::js_syntax::at(&*(p), b"in" as &[u8])) {
        let mut of_loop: bool = crate::js_syntax::at(&*(p), b"of" as &[u8]);
        crate::js_syntax::advance(p);
        if (asynchronous && !(of_loop)) {
            crate::js_syntax::fail(p, b"Expected for await of" as &[u8]);
        }
        let mut value: i64 = { let _a0 = if of_loop {
            2i64
        } else { 1i64 }; expression(p, _a0) };
        crate::js_syntax::expect(p, b")" as &[u8]);
        let mut body: i64 = statement(p);
        let mut flags: i64 = if asynchronous {
            32784i64
        } else if of_loop {
            32768i64
        } else { 0i64 };
        return { let _a1 = crate::js_syntax::Kind::ForEach; crate::js_syntax::add(p, _a1, token, init, value, body, 0i64, flags) };
    }
    if asynchronous {
        crate::js_syntax::fail(p, b"Expected for await of" as &[u8]);
    }
    crate::js_syntax::expect(p, b";" as &[u8]);
    let mut test: i64 = 0i64;
    let mut update: i64 = 0i64;
    if !(crate::js_syntax::at(&*(p), b";" as &[u8])) {
        test = expression(p, 1i64);
    }
    crate::js_syntax::expect(p, b";" as &[u8]);
    if !(crate::js_syntax::at(&*(p), b")" as &[u8])) {
        update = expression(p, 1i64);
    }
    crate::js_syntax::expect(p, b")" as &[u8]);
    let mut body: i64 = statement(p);
    return { let _a2 = crate::js_syntax::Kind::For; crate::js_syntax::add(p, _a2, token, init, test, update, body, 0i64) };
}

pub fn switch_statement(p: &mut crate::js_syntax::Tree, mut token: crate::js_lexer::Token) -> i64 {
    let mut arg: i64 = parenthesized(p);
    crate::js_syntax::expect(p, b"{" as &[u8]);
    let mut cases: crate::js_syntax::List = crate::js_syntax::List { first: 0i64, last: 0i64, };
    let mut has_default: bool = false;
    while (!(crate::js_syntax::done(&*(p))) && !(crate::js_syntax::at(&*(p), b"}" as &[u8]))) {
        let mut start: crate::js_lexer::Token = p.cur;
        let mut value: i64 = 0i64;
        if crate::js_syntax::eat(p, b"case" as &[u8]) {
            value = expression(p, 1i64);
        } else if (!(has_default) && crate::js_syntax::eat(p, b"default" as &[u8])) {
            has_default = true;
        } else {
            crate::js_syntax::fail(p, b"Expected case label" as &[u8]);
            break;
        }
        crate::js_syntax::expect(p, b":" as &[u8]);
        let mut body: i64 = statement_list(p, true);
        let mut clause: i64 = { let _a0 = crate::js_syntax::Kind::Case; crate::js_syntax::add(p, _a0, start, value, body, 0i64, 0i64, 0i64) };
        crate::js_syntax::link(p, &mut cases, clause);
    }
    crate::js_syntax::expect(p, b"}" as &[u8]);
    return { let _a1 = crate::js_syntax::Kind::Switch; let _a2 = cases.first; crate::js_syntax::add(p, _a1, token, arg, _a2, 0i64, 0i64, 0i64) };
}

pub fn try_statement(p: &mut crate::js_syntax::Tree, mut token: crate::js_lexer::Token) -> i64 {
    let mut body: i64 = parse_block(p);
    let mut handler: i64 = 0i64;
    let mut cleanup: i64 = 0i64;
    let mut start: crate::js_lexer::Token = p.cur;
    if crate::js_syntax::eat(p, b"catch" as &[u8]) {
        let mut param: i64 = 0i64;
        if crate::js_syntax::eat(p, b"(" as &[u8]) {
            param = pattern(p);
            crate::js_syntax::expect(p, b")" as &[u8]);
        }
        let mut alt: i64 = parse_block(p);
        handler = { let _a0 = crate::js_syntax::Kind::Catch; crate::js_syntax::add(p, _a0, start, param, alt, 0i64, 0i64, 0i64) };
    }
    if crate::js_syntax::eat(p, b"finally" as &[u8]) {
        cleanup = parse_block(p);
    }
    if ((handler == 0i64) && (cleanup == 0i64)) {
        crate::js_syntax::fail(p, b"Expected catch or finally" as &[u8]);
    }
    return { let _a1 = crate::js_syntax::Kind::Try; crate::js_syntax::add(p, _a1, token, body, handler, cleanup, 0i64, 0i64) };
}

