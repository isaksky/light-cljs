import std;
import .js_lexer;

namespace js;

// An entire compilation belongs to the invoking job. No source slices,
// parser storage or symbols escape it. Index 0 is the empty node/list.
enum Kind {
    Empty, Script, Block, Expression, Declaration, Declarator, Function,
    Return, Throw, If, While, DoWhile, For, ForEach, Break, Continue, Label,
    Switch, Case, Try, Catch, With, Debugger, Class, Field, StaticBlock,
    Name, Literal, This, Super, NewTarget, Array, Hole, Object, Property, Spread,
    Unary, Update, Binary, Assignment, Conditional, Member, Call, Construct,
    Template, Tagged, Yield, Await,
}
let flag::Arrow = 1;
let flag::Declaration = 2;
let flag::Method = 4;
let flag::Generator = 8;
let flag::Async = 16;
let flag::Getter = 32;
let flag::Setter = 64;
let flag::Computed = 128;
let flag::Postfix = 256;
let flag::Optional = 512;
let flag::Parenthesized = 1024;
let flag::Static = 2048;
let flag::Private = 4096;
let flag::Delegated = 8192;
let flag::Shorthand = 16384;
let flag::Of = 32768;
let flag::Strict = 65536;
let flag::Constructor = 131072;
let flag::Derived = 262144;
let flag::ExpressionBody = 524288;
let flag::Chain = 1048576;
let flag::Reference = 2097152;
let flag::Written = 4194304;
let flag::DefaultConstructor = 8388608;
let flag::FieldInitializer = 16777216;
let flag::Dynamic = 33554432;
struct Node {
    kind:  Kind = Kind.Empty, tok: Token = Token {}, start: i64 = 0, end: i64 = 0,
    a:     i64  = 0, b: i64 = 0, c: i64 = 0, d: i64 = 0, flags: i64 = 0, next: i64 = 0,
    scope: i64  = 0, binding: i64 = 0, ref_slot: i64 = -1,
}
struct List { first: i64 = 0, last: i64 = 0 }

enum BindingKind { Parameter, Var, Let, Const, Function, Self, Arguments, Receiver, Target, Catch, External, Private, Internal, Home }
struct Binding {
    kind:        BindingKind, name: Token = Token {}, scope: i64, owner: i64, slot: i64 = -1,
    next:        i64                      = 0, node: i64 = 0, cell: bool = false, fixed: bool = false,
    global:      bool                     = false, referenced: bool = false, initialized: bool = false, ready: i64 = 0,
    eval_target: i64                      = 0, lexical: bool = false, reassigned: bool = false,
}
struct Scope { parent: i64, owner: i64, head: i64 = 0, tail: i64 = 0, environment: i64 = 0, variables: bool = false }
struct Capture { binding: i64, slot: i64, next: i64 = 0 }
struct Function {
    node:       i64, parent: i64 = -1, scope: i64 = 0, body: i64 = 0,
    params:     i64              = 0, length: i64 = 0, locals: i64 = 0, simple: bool = true,
    captures:   i64              = 0, first_capture: i64 = 0, last_capture: i64 = 0,
    strict:     bool             = false, arrow: bool = false, mapped: bool = false,
    name:       Token            = Token {}, arguments: i64 = 0, receiver: i64 = 0, target: i64 = 0,
    result:     i64              = -1, self_name: i64 = 0,
    class_node: i64              = 0, fields: i64 = 0, home: i64 = 0,
}
enum Mode { Script, IndirectEval, DirectEval, DynamicFunction }
root struct Tree {
    external:  u8[>..]       = [], site: u8[>..] = [], parameter_end: i64 = 0,
    source:    u8[>..]       = [], cur: Token = Token {}, previous: i64 = 0, root: i64 = 0,
    message:   u8[>..]       = [], error_at: i64 = 0, refused: bool = false,
    nodes:     Node[>..]     = [], scopes: Scope[>..] = [], bindings: Binding[>..] = [],
    functions: Function[>..] = [], captures: Capture[>..] = [],
    depth:     i64           = 0, in_function: bool = false, context: i64 = 0, no_in: bool = false,
    mode:      Mode          = Mode.Script, inherited_strict: bool = false,
}
fn fail_at(p: Tree&, tok: Token, reason: const u8[:], refused: bool = false) {
    if p.message.len != 0 { return; }
    p.error_at = tok.start; p.message.append(reason); p.refused = refused;
    p.cur = Token { start: p.source.len, end: p.source.len };
}
fn fail(p: Tree&, reason: const u8[:]) { fail_at(p, p.cur, reason); }
fn enter(p: Tree&) -> bool {
    if p.message.len != 0 { return false; }
    if p.depth >= 256 { fail_at(p, p.cur, "JavaScript nesting limit exceeded", true); return false; }
    p.depth += 1; return true;
}
fn text(p: const Tree&, tok: Token) -> const u8[:] { if tok.external { return p.external[tok.start..tok.end]; } return p.source[tok.start..tok.end]; }
fn spelling(p: const Tree&, n: i64) -> const u8[:] { return text(p, p.nodes[n].tok); }
fn at(p: const Tree&, word: const u8[:]) -> bool { return text(p, p.cur) == word; }
fn ahead(p: const Tree&) -> Token { return scan(p.source, p.cur.end); }
fn follows(p: const Tree&, word: const u8[:]) -> bool { return text(p, ahead(p)) == word; }
fn done(p: const Tree&) -> bool { return p.cur.kind == Lexeme.End; }
fn advance(p: Tree&) -> Token {
    let t = p.cur;
    if t.kind == Lexeme.Invalid { fail(p, "Invalid or unexpected token"); }
    if p.message.len == 0 { p.previous = t.end; p.cur = scan(p.source, t.end); }
    return t;
}
fn eat(p: Tree&, word: const u8[:]) -> bool {
    if !at(p, word) { return false; }
    advance(p); return true;
}
fn expect(p: Tree&, word: const u8[:]) {
    if !eat(p, word) { fail(p, str("Expected '", word, "'")); }
}
fn semi(p: Tree&) {
    if !eat(p, ";") && !done(p) && !at(p, "}") && !p.cur.newline { fail(p, "Missing semicolon"); }
}
fn add(p: Tree&, kind: Kind, tok: Token, a: i64 = 0, b: i64 = 0, c: i64 = 0, d: i64 = 0, flags: i64 = 0) -> i64 {
    if p.message.len != 0 { return 0; }
    let n = p.nodes.len;
    if n >= 1048576 { fail_at(p, tok, "JavaScript syntax tree limit exceeded", true); return 0; }
    p.nodes.push(Node { kind: kind, tok: tok, start: tok.start, end: max(tok.end, p.previous), a: a, b: b, c: c, d: d, flags: flags });
    return n;
}
fn join(p: Tree&, kind: Kind, tok: Token, left: i64, right: i64, flags: i64 = 0) -> i64 {
    let n = add(p, kind, tok, left, right, 0, 0, flags);
    if n != 0 { p.nodes[n].start = p.nodes[left].start; }
    return n;
}
fn link(p: Tree&, list: List&, n: i64) {
    if n == 0 { return; }
    if list.last == 0 { list.first = n; } else { p.nodes[list.last].next = n; }
    list.last = n;
}
fn list_length(p: const Tree&, first: i64) -> i64 {
    var len: i64 = 0; var n = first;
    while n != 0 { len += 1; n = p.nodes[n].next; }
    return len;
}
fn name_token(p: Tree&) -> i64 {
    if p.cur.kind != Lexeme.Identifier { fail(p, "Expected identifier"); return 0; }
    let token = advance(p); return add(p, Kind.Name, token);
}
fn keyword(s: const u8[:]) -> bool {
    return s == "break" || s == "case" || s == "catch" || s == "class" || s == "const" ||
        s == "continue" || s == "debugger" || s == "default" || s == "delete" ||
        s == "do" || s == "else" || s == "enum" || s == "export" || s == "extends" ||
        s == "false" || s == "finally" || s == "for" || s == "function" || s == "if" ||
        s == "import" || s == "in" || s == "instanceof" || s == "new" || s == "null" ||
        s == "return" || s == "super" || s == "switch" || s == "this" || s == "throw" ||
        s == "true" || s == "try" || s == "typeof" || s == "var" || s == "void" ||
        s == "while" || s == "with";
}
