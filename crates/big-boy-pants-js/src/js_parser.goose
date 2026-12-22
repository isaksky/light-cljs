import std;
import .js_syntax;
import .program;

namespace js;

// Precedence 1 admits a comma expression, 2 an AssignmentExpression.
// The operand of 'new' admits member accesses but not a call.
fn precedence(op: const u8[:]) -> i64 {
    if op == "," { return 1; }
    if op == "=" || op == "+=" || op == "-=" || op == "*=" || op == "/=" || op == "%=" ||
        op == "&=" || op == "|=" || op == "^=" || op == "**=" || op == "<<=" || op == ">>=" ||
        op == ">>>=" || op == "&&=" || op == "||=" || op == "??=" { return 2; }
    if op == "?" { return 3; }
    if op == "??" { return 4; }
    if op == "||" { return 5; }
    if op == "&&" { return 6; }
    if op == "|" { return 7; }
    if op == "^" { return 8; }
    if op == "&" { return 9; }
    if op == "==" || op == "!=" || op == "===" || op == "!==" { return 10; }
    if op == "<" || op == "<=" || op == ">" || op == ">=" || op == "in" || op == "instanceof" { return 11; }
    if op == "<<" || op == ">>" || op == ">>>" { return 12; }
    if op == "+" || op == "-" { return 13; }
    if op == "*" || op == "/" || op == "%" { return 14; }
    if op == "**" { return 15; }
    return 0;
}
fn prefix_operator(op: const u8[:]) -> bool {
    return op == "+" || op == "-" || op == "~" || op == "!" || op == "typeof" || op == "void" || op == "delete" || op == "++" || op == "--";
}
fn assignable(p: const Tree&, n: i64, pattern: bool) -> bool {
    let x = p.nodes[n];
    return x.kind == Kind.Name || (x.kind == Kind.Member && x.flags & flag::Chain == 0) ||
        (pattern && (x.kind == Kind.Array || x.kind == Kind.Object));
}
fn chain_flags(p: const Tree&, left: i64, optional: bool) -> i64 {
    let f = p.nodes[left].flags;
    if optional { return flag::Optional | flag::Chain; }
    return if f & flag::Parenthesized == 0 { f & flag::Chain } else { 0 };
}
fn logical_mixture(p: const Tree&, operand: i64, op: const u8[:]) -> bool {
    let x = p.nodes[operand];
    if x.kind != Kind.Binary || x.flags & flag::Parenthesized != 0 { return false; }
    let inner = text(p, x.tok);
    return op == "??" && (inner == "&&" || inner == "||") || inner == "??" && (op == "&&" || op == "||");
}
recursive fn parenthesized(p: Tree&) -> i64 {
    expect(p, "("); let n = expression(p, 1); expect(p, ")"); return n;
}
recursive fn spread_or_value(p: Tree&) -> i64 {
    let token = p.cur;
    if eat(p, "...") { let value = expression(p, 2); return add(p, Kind.Spread, token, value); }
    return expression(p, 2);
}
recursive fn items(p: Tree&, close: const u8[:], holes: bool = false) -> i64 {
    let old = p.no_in; p.no_in = false;
    var list = List {};
    while !done(p) && !at(p, close) {
        if holes && at(p, ",") {
            let token = advance(p); let hole = add(p, Kind.Hole, token); link(p, list, hole); continue;
        }
        let item = spread_or_value(p); link(p, list, item);
        if !eat(p, ",") { break; }
    }
    expect(p, close); p.no_in = old;
    return list.first;
}
// Function, arrow and method bodies share the same parsing context.
// Parameters are reinterpreted as binding patterns in the scope pass.
recursive fn function_body(p: Tree&, token: Token, name: i64, params: i64, flags: i64) -> i64 {
    let enclosing = p.context; let inner = p.in_function; let no_in = p.no_in;
    p.context = flags; p.in_function = true; p.no_in = false;
    let concise = flags & flag::Arrow != 0 && !at(p, "{");
    let body = if concise { expression(p, 2) } else { parse_block(p) };
    p.context = enclosing; p.in_function = inner; p.no_in = no_in;
    let f = if concise { flags | flag::ExpressionBody } else { flags };
    return add(p, Kind.Function, token, name, params, body, p.previous, f);
}
recursive fn function_expression(p: Tree&, token: Token, flags: i64) -> i64 {
    let generator = eat(p, "*"); var name: i64 = 0;
    if p.cur.kind == Lexeme.Identifier || flags & flag::Declaration != 0 { name = name_token(p); }
    expect(p, "("); let params = items(p, ")");
    return function_body(p, token, name, params, if generator { flags | flag::Generator } else { flags });
}
recursive fn group(p: Tree&, start: Token, async_head: i64 = 0) -> i64 {
    var list = List {}; var comma = Token {}; var comma_end = false; var spread = false;
    let old = p.no_in; p.no_in = false;
    while !done(p) && !at(p, ")") {
        let item = spread_or_value(p); link(p, list, item);
        spread = spread || p.nodes[item].kind == Kind.Spread;
        comma = p.cur; comma_end = eat(p, ","); if !comma_end { break; }
    }
    expect(p, ")"); p.no_in = old;
    if !p.cur.newline && eat(p, "=>") {
        if comma_end && p.nodes[list.last].kind == Kind.Spread { fail_at(p, comma, "Rest parameter must be last"); }
        return function_body(p, start, 0, list.first, if async_head == 0 { flag::Arrow } else { flag::Arrow | flag::Async });
    }
    if async_head != 0 { return join(p, Kind.Call, start, async_head, list.first); }
    if list.first == 0 || spread || comma_end { fail_at(p, start, "Invalid parenthesized expression"); return 0; }
    var n = list.first; var right = p.nodes[n].next; p.nodes[n].next = 0;
    while right != 0 {
        let next = p.nodes[right].next; p.nodes[right].next = 0;
        // The comma operator needs its spelling, even across comments.
        let separator = scan(p.source, p.nodes[n].end);
        let end = p.nodes[right].end;
        n = join(p, Kind.Binary, separator, n, right); p.nodes[n].end = end; right = next;
    }
    p.nodes[n].flags |= flag::Parenthesized; p.nodes[n].end = p.previous;
    return n;
}
recursive fn property_key(p: Tree&) -> i64, i64 {
    if eat(p, "[") { let key = expression(p, 2); expect(p, "]"); return key, flag::Computed; }
    if eat(p, "#") { let key = name_token(p); return key, flag::Private; }
    if p.cur.kind == Lexeme.String || p.cur.kind == Lexeme.Number || p.cur.kind == Lexeme.BigInt {
        let token = advance(p); return add(p, Kind.Literal, token), 0;
    }
    return name_token(p), 0;
}
fn property_modifier(p: const Tree&) -> bool {
    let t = ahead(p); let s = text(p, t);
    return t.kind == Lexeme.Identifier || t.kind == Lexeme.String || t.kind == Lexeme.Number || t.kind == Lexeme.BigInt || s == "[" || s == "#" || s == "*";
}
recursive fn property(p: Tree&, class_body: bool, derived: bool = false) -> i64 {
    let start = p.cur; var flags: i64 = 0;
    if !class_body && at(p, "...") { return spread_or_value(p); }
    if class_body && at(p, "static") {
        if follows(p, "{") { advance(p); let body = parse_block(p); return add(p, Kind.StaticBlock, start, body); }
        if property_modifier(p) { advance(p); flags |= flag::Static; }
    }
    if at(p, "async") && property_modifier(p) && !ahead(p).newline { advance(p); flags |= flag::Async; }
    else if at(p, "get") && property_modifier(p) { advance(p); flags |= flag::Getter; }
    else if at(p, "set") && property_modifier(p) { advance(p); flags |= flag::Setter; }
    if eat(p, "*") { flags |= flag::Generator; }
    let key, key_flags = property_key(p); flags |= key_flags;
    if !class_body && flags & flag::Private != 0 { fail_at(p, start, "Private name outside a class"); }
    var value: i64 = 0;
    if eat(p, "(") {
        flags |= flag::Method;
        if class_body {
            flags |= flag::Strict;
            if flags & (flag::Computed | flag::Static | flag::Private) == 0 && spelling(p, key) == "constructor" {
                flags |= flag::Constructor;
                if derived { flags |= flag::Derived; }
            }
        }
        let params = items(p, ")");
        if (flags & flag::Getter != 0 && params != 0) || (flags & flag::Setter != 0 && list_length(p, params) != 1) { fail_at(p, start, "Invalid accessor parameter list"); }
        value = function_body(p, start, 0, params, flags);
    } else if flags & (flag::Async | flag::Generator | flag::Getter | flag::Setter) != 0 {
        fail(p, "Expected method parameters");
    } else if class_body {
        if eat(p, "=") { value = expression(p, 2); }
        semi(p); return add(p, Kind.Field, start, key, value, 0, 0, flags);
    } else if eat(p, ":") { value = expression(p, 2); }
    else {
        if key_flags != 0 || p.nodes[key].kind != Kind.Name { fail(p, "Expected property value"); }
        flags |= flag::Shorthand; value = add(p, Kind.Name, start);
        let eq = p.cur;
        if eat(p, "=") { let init = expression(p, 2); value = join(p, Kind.Assignment, eq, value, init); }
    }
    return add(p, Kind.Property, start, key, value, 0, 0, flags);
}
recursive fn properties(p: Tree&, class_body: bool, derived: bool = false) -> i64 {
    var list = List {};
    while !done(p) && !at(p, "}") {
        if class_body && eat(p, ";") { continue; }
        let n = property(p, class_body, derived); link(p, list, n);
        if !class_body && !eat(p, ",") { break; }
    }
    expect(p, "}"); return list.first;
}
recursive fn class_expression(p: Tree&, token: Token, flags: i64) -> i64 {
    var name: i64 = 0;
    if flags & flag::Declaration != 0 || (p.cur.kind == Lexeme.Identifier && !at(p, "extends")) { name = name_token(p); }
    var base: i64 = 0;
    if eat(p, "extends") { base = expression(p, 18); }
    expect(p, "{"); let body = properties(p, true, base != 0);
    return add(p, Kind.Class, token, name, base, body, 0, flags);
}
recursive fn template_literal(p: Tree&) -> i64 {
    let start = p.cur; var parts = List {};
    loop {
        let t = scan_template(p.source, p.cur.start);
        if t.kind == Lexeme.Invalid { fail(p, "Unterminated template literal"); return 0; }
        p.cur = t; advance(p); let part = add(p, Kind.Literal, t); link(p, parts, part);
        if p.source[t.end - 1] == 96 { break; }
        let n = expression(p, 1); link(p, parts, n);
        if !at(p, "}") { fail(p, "Missing } in template expression"); return 0; }
    }
    return add(p, Kind.Template, start, parts.first);
}

recursive fn primary(p: Tree&, min_prec: i64) -> i64 {
    let token = p.cur; let s = text(p, token);
    if token.kind == Lexeme.String || token.kind == Lexeme.Number || token.kind == Lexeme.BigInt || s == "null" || s == "true" || s == "false" {
        advance(p); return add(p, Kind.Literal, token);
    }
    if s == "/" || s == "/=" {
        let t = scan_regexp(p.source, token.start); p.cur = t; advance(p); return add(p, Kind.Literal, t);
    }
    if s == "`" { return template_literal(p); }
    if eat(p, "(") { return group(p, token); }
    if eat(p, "[") { let elements = items(p, "]", true); return add(p, Kind.Array, token, elements); }
    if eat(p, "{") { let fields = properties(p, false); return add(p, Kind.Object, token, fields); }
    if eat(p, "this") { return add(p, Kind.This, token); }
    if eat(p, "super") { return add(p, Kind.Super, token); }
    if eat(p, "function") { return function_expression(p, token, 0); }
    if eat(p, "class") { return class_expression(p, token, 0); }
    if eat(p, "new") {
        if eat(p, ".") { expect(p, "target"); return add(p, Kind.NewTarget, token); }
        let ctor = expression(p, 19);
        if p.nodes[ctor].flags & (flag::Chain | flag::Parenthesized) == flag::Chain { fail_at(p, token, "Optional chain in new expression"); }
        var args: i64 = 0; if eat(p, "(") { args = items(p, ")"); }
        return add(p, Kind.Construct, token, ctor, args);
    }
    if p.context & flag::Generator != 0 && eat(p, "yield") {
        if p.cur.newline || done(p) || at(p, ";") || at(p, "}") || at(p, ")") || at(p, "]") || at(p, ",") || at(p, ":") { return add(p, Kind.Yield, token); }
        let delegated = eat(p, "*"); let arg = expression(p, 2);
        return add(p, Kind.Yield, token, arg, 0, 0, 0, if delegated { flag::Delegated } else { 0 });
    }
    if p.context & flag::Async != 0 && eat(p, "await") { let arg = expression(p, 16); return add(p, Kind.Await, token, arg); }
    if prefix_operator(s) {
        advance(p); let arg = expression(p, 16);
        if s == "++" || s == "--" {
            if !assignable(p, arg, false) { fail_at(p, token, "Invalid update target"); }
            return add(p, Kind.Update, token, arg);
        }
        return add(p, Kind.Unary, token, arg);
    }
    if eat(p, "#") { let private_name = name_token(p); p.nodes[private_name].flags |= flag::Private; return private_name; }
    if token.kind != Lexeme.Identifier || keyword(s) { fail(p, "Unexpected token in expression"); return 0; }
    let name = name_token(p);
    if s == "async" && !p.cur.newline {
        if eat(p, "function") { return function_expression(p, token, flag::Async); }
        if min_prec <= 2 && p.cur.kind == Lexeme.Identifier && follows(p, "=>") {
            let param = name_token(p); expect(p, "=>"); return function_body(p, token, 0, param, flag::Arrow | flag::Async);
        }
        if min_prec <= 2 && eat(p, "(") { return group(p, token, name); }
    }
    if min_prec <= 2 && !p.cur.newline && eat(p, "=>") { return function_body(p, token, 0, name, flag::Arrow); }
    return name;
}
recursive fn expression(p: Tree&, min_prec: i64) -> i64 {
    if !enter(p) { return 0; }
    var left = primary(p, min_prec);
    var operations: i64 = 0;
    while !done(p) {
        operations += 1;
        if operations > 4096 { fail_at(p, p.cur, "JavaScript expression limit exceeded", true); break; }
        let op = p.cur; let s = text(p, op);
        let optional = eat(p, "?.");
        let flags = chain_flags(p, left, optional);
        if optional || s == "." || s == "[" || (s == "(" && min_prec <= 18) {
            if eat(p, "(") {
                let args = items(p, ")"); left = join(p, Kind.Call, op, left, args, flags);
            } else if eat(p, "[") {
                let old = p.no_in; p.no_in = false; let key = expression(p, 1); p.no_in = old;
                expect(p, "]"); left = join(p, Kind.Member, op, left, key, flags | flag::Computed);
            } else {
                if !optional { expect(p, "."); }
                let private_key = eat(p, "#"); let key = name_token(p);
                left = join(p, Kind.Member, op, left, key, if private_key { flags | flag::Private } else { flags });
            }
            continue;
        }
        if s == "`" {
            if flags & flag::Chain != 0 { fail(p, "Tagged template on optional chain"); break; }
            let template = template_literal(p); left = join(p, Kind.Tagged, op, left, template); continue;
        }
        if (s == "++" || s == "--") && min_prec <= 17 && !op.newline {
            if !assignable(p, left, false) { fail(p, "Invalid update target"); break; }
            advance(p); left = join(p, Kind.Update, op, left, 0, flag::Postfix); continue;
        }
        let prec = precedence(s); if prec < min_prec || (s == "in" && p.no_in) { break; }
        advance(p);
        if prec == 3 {
            let old = p.no_in; p.no_in = false; let yes = expression(p, 2); p.no_in = old;
            expect(p, ":"); let no = expression(p, 2); let start = p.nodes[left].start;
            left = add(p, Kind.Conditional, op, left, yes, no); p.nodes[left].start = start; continue;
        }
        if prec == 2 && !assignable(p, left, s == "=") { fail_at(p, op, "Invalid assignment target"); break; }
        if prec == 15 && p.nodes[left].kind == Kind.Unary && p.nodes[left].flags & flag::Parenthesized == 0 { fail_at(p, op, "Unary expression before exponentiation"); break; }
        let right = expression(p, if prec == 2 || prec == 15 { prec } else { prec + 1 });
        if prec >= 4 && prec <= 6 && (logical_mixture(p, left, s) || logical_mixture(p, right, s)) { fail_at(p, op, "Nullish coalescing requires parentheses with logical operations"); break; }
        left = join(p, if prec == 2 { Kind.Assignment } else { Kind.Binary }, op, left, right);
    }
    p.depth -= 1; return left;
}

recursive fn pattern(p: Tree&) -> i64 {
    let t = p.cur;
    if eat(p, "[") { let parts = items(p, "]", true); return add(p, Kind.Array, t, parts); }
    if eat(p, "{") { let parts = properties(p, false); return add(p, Kind.Object, t, parts); }
    return name_token(p);
}
recursive fn declaration(p: Tree&, in_for: bool) -> i64 {
    let token = advance(p); var list = List {};
    loop {
        let start = p.cur; let lhs = pattern(p); var init: i64 = 0;
        if eat(p, "=") { init = expression(p, 2); }
        else if (text(p, token) == "const" || p.nodes[lhs].kind != Kind.Name) && !(in_for && (at(p, "of") || at(p, "in"))) { fail_at(p, start, "Missing initializer"); }
        let n = add(p, Kind.Declarator, start, lhs, init); link(p, list, n);
        if !eat(p, ",") { break; }
    }
    if !in_for { semi(p); }
    return add(p, Kind.Declaration, token, list.first);
}
recursive fn for_statement(p: Tree&, token: Token) -> i64 {
    let asynchronous = eat(p, "await");
    if asynchronous && p.context & flag::Async == 0 { fail(p, "for await outside async function"); }
    expect(p, "(");
    let old = p.no_in; p.no_in = true;
    var init: i64 = 0;
    if at(p, "var") || at(p, "let") || at(p, "const") { init = declaration(p, true); }
    else if !at(p, ";") { init = expression(p, 1); }
    p.no_in = old;
    if at(p, "of") || at(p, "in") {
        let of_loop = at(p, "of"); advance(p);
        if asynchronous && !of_loop { fail(p, "Expected for await of"); }
        let value = expression(p, if of_loop { 2 } else { 1 }); expect(p, ")");
        let body = statement(p); let flags: i64 = if asynchronous { flag::Async | flag::Of } else if of_loop { flag::Of } else { 0 };
        return add(p, Kind.ForEach, token, init, value, body, 0, flags);
    }
    if asynchronous { fail(p, "Expected for await of"); }
    expect(p, ";"); var test: i64 = 0; var update: i64 = 0;
    if !at(p, ";") { test = expression(p, 1); } expect(p, ";");
    if !at(p, ")") { update = expression(p, 1); } expect(p, ")");
    let body = statement(p); return add(p, Kind.For, token, init, test, update, body);
}
recursive fn statement_list(p: Tree&, cases: bool = false) -> i64 {
    var list = List {};
    while !done(p) && !at(p, "}") && !(cases && (at(p, "case") || at(p, "default"))) {
        let before = p.cur.start; let n = statement(p); link(p, list, n);
        if p.cur.start == before && !done(p) { fail(p, "Unexpected token"); break; }
    }
    return list.first;
}
recursive fn parse_block(p: Tree&) -> i64 {
    let token = p.cur; expect(p, "{"); let body = statement_list(p); expect(p, "}");
    return add(p, Kind.Block, token, body);
}
recursive fn switch_statement(p: Tree&, token: Token) -> i64 {
    let arg = parenthesized(p); expect(p, "{"); var cases = List {}; var has_default = false;
    while !done(p) && !at(p, "}") {
        let start = p.cur; var value: i64 = 0;
        if eat(p, "case") { value = expression(p, 1); }
        else if !has_default && eat(p, "default") { has_default = true; }
        else { fail(p, "Expected case label"); break; }
        expect(p, ":"); let body = statement_list(p, true);
        let clause = add(p, Kind.Case, start, value, body); link(p, cases, clause);
    }
    expect(p, "}"); return add(p, Kind.Switch, token, arg, cases.first);
}
recursive fn try_statement(p: Tree&, token: Token) -> i64 {
    let body = parse_block(p); var handler: i64 = 0; var cleanup: i64 = 0;
    let start = p.cur;
    if eat(p, "catch") {
        var param: i64 = 0;
        if eat(p, "(") { param = pattern(p); expect(p, ")"); }
        let alt = parse_block(p); handler = add(p, Kind.Catch, start, param, alt);
    }
    if eat(p, "finally") { cleanup = parse_block(p); }
    if handler == 0 && cleanup == 0 { fail(p, "Expected catch or finally"); }
    return add(p, Kind.Try, token, body, handler, cleanup);
}
recursive fn statement(p: Tree&) -> i64 {
    if !enter(p) { return 0; }
    let n = statement_inner(p); p.depth -= 1; return n;
}
recursive fn statement_inner(p: Tree&) -> i64 {
    let token = p.cur;
    if eat(p, ";") { return add(p, Kind.Empty, token); }
    if at(p, "{") { return parse_block(p); }
    if at(p, "var") || at(p, "const") || (at(p, "let") && (ahead(p).kind == Lexeme.Identifier || follows(p, "[") || follows(p, "{"))) { return declaration(p, false); }
    if eat(p, "function") { return function_expression(p, token, flag::Declaration); }
    if at(p, "async") && follows(p, "function") && !ahead(p).newline { advance(p); advance(p); return function_expression(p, token, flag::Declaration | flag::Async); }
    if eat(p, "class") { return class_expression(p, token, flag::Declaration); }
    if eat(p, "with") {
        let object = parenthesized(p); let body = statement(p); return add(p, Kind.With, token, object, body);
    }
    if eat(p, "if") {
        let test = parenthesized(p); let yes = statement(p); var no: i64 = 0;
        if eat(p, "else") { no = statement(p); }
        return add(p, Kind.If, token, test, yes, no);
    }
    if eat(p, "while") { let test = parenthesized(p); let body = statement(p); return add(p, Kind.While, token, test, body); }
    if eat(p, "do") { let body = statement(p); expect(p, "while"); let test = parenthesized(p); eat(p, ";"); return add(p, Kind.DoWhile, token, test, body); }
    if eat(p, "for") { return for_statement(p, token); }
    if eat(p, "switch") { return switch_statement(p, token); }
    if eat(p, "try") { return try_statement(p, token); }
    if eat(p, "debugger") { semi(p); return add(p, Kind.Debugger, token); }
    if eat(p, "return") {
        if !p.in_function { fail_at(p, token, "Illegal return statement"); return 0; }
        var value: i64 = 0;
        if !p.cur.newline && !done(p) && !at(p, "}") && !at(p, ";") { value = expression(p, 1); }
        semi(p); return add(p, Kind.Return, token, value);
    }
    if eat(p, "throw") {
        if p.cur.newline { fail(p, "Illegal newline after throw"); return 0; }
        let value = expression(p, 1); semi(p); return add(p, Kind.Throw, token, value);
    }
    if eat(p, "break") || eat(p, "continue") {
        var name: i64 = 0; if !p.cur.newline && p.cur.kind == Lexeme.Identifier { name = name_token(p); }
        semi(p); return add(p, if text(p, token) == "break" { Kind.Break } else { Kind.Continue }, token, name);
    }
    if token.kind == Lexeme.Identifier && follows(p, ":") {
        let name = name_token(p); advance(p); let body = statement(p); return add(p, Kind.Label, token, name, body);
    }
    let expr = expression(p, 1); semi(p); return add(p, Kind.Expression, token, expr);
}
fn parse(p: Tree&, source: const u8[:]) -> bool {
    if source.len > 8388608 { fail_at(p, Token {}, "JavaScript source limit exceeded", true); return false; }
    if !program::source_text(source) { fail(p, "Invalid source encoding"); return false; }
    p.source.append(source); p.nodes.push(Node {}); p.cur = scan(p.source, 0);
    let start = p.cur; let statements = statement_list(p);
    if !done(p) { fail(p, "Unexpected token"); }
    p.root = add(p, Kind.Script, start, statements); return p.message.len == 0;
}
