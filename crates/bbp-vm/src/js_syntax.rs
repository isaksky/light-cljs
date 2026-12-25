// Emitted from crates/big-boy-pants-js/src/js_syntax.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Empty,
    Script,
    Block,
    Expression,
    Declaration,
    Declarator,
    Function,
    Return,
    Throw,
    If,
    While,
    DoWhile,
    For,
    ForEach,
    Break,
    Continue,
    Label,
    Switch,
    Case,
    Try,
    Catch,
    With,
    Debugger,
    Class,
    Field,
    StaticBlock,
    Name,
    Literal,
    This,
    Super,
    NewTarget,
    Array,
    Hole,
    Object,
    Property,
    Spread,
    Unary,
    Update,
    Binary,
    Assignment,
    Conditional,
    Member,
    Call,
    Construct,
    Template,
    Tagged,
    Yield,
    Await,
}
unsafe impl bbp_rt::Pod for Kind {}
impl bbp_rt::GooseDisplay for Kind {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            Kind::Empty => b"Kind.Empty",
            Kind::Script => b"Kind.Script",
            Kind::Block => b"Kind.Block",
            Kind::Expression => b"Kind.Expression",
            Kind::Declaration => b"Kind.Declaration",
            Kind::Declarator => b"Kind.Declarator",
            Kind::Function => b"Kind.Function",
            Kind::Return => b"Kind.Return",
            Kind::Throw => b"Kind.Throw",
            Kind::If => b"Kind.If",
            Kind::While => b"Kind.While",
            Kind::DoWhile => b"Kind.DoWhile",
            Kind::For => b"Kind.For",
            Kind::ForEach => b"Kind.ForEach",
            Kind::Break => b"Kind.Break",
            Kind::Continue => b"Kind.Continue",
            Kind::Label => b"Kind.Label",
            Kind::Switch => b"Kind.Switch",
            Kind::Case => b"Kind.Case",
            Kind::Try => b"Kind.Try",
            Kind::Catch => b"Kind.Catch",
            Kind::With => b"Kind.With",
            Kind::Debugger => b"Kind.Debugger",
            Kind::Class => b"Kind.Class",
            Kind::Field => b"Kind.Field",
            Kind::StaticBlock => b"Kind.StaticBlock",
            Kind::Name => b"Kind.Name",
            Kind::Literal => b"Kind.Literal",
            Kind::This => b"Kind.This",
            Kind::Super => b"Kind.Super",
            Kind::NewTarget => b"Kind.NewTarget",
            Kind::Array => b"Kind.Array",
            Kind::Hole => b"Kind.Hole",
            Kind::Object => b"Kind.Object",
            Kind::Property => b"Kind.Property",
            Kind::Spread => b"Kind.Spread",
            Kind::Unary => b"Kind.Unary",
            Kind::Update => b"Kind.Update",
            Kind::Binary => b"Kind.Binary",
            Kind::Assignment => b"Kind.Assignment",
            Kind::Conditional => b"Kind.Conditional",
            Kind::Member => b"Kind.Member",
            Kind::Call => b"Kind.Call",
            Kind::Construct => b"Kind.Construct",
            Kind::Template => b"Kind.Template",
            Kind::Tagged => b"Kind.Tagged",
            Kind::Yield => b"Kind.Yield",
            Kind::Await => b"Kind.Await",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum BindingKind {
    Parameter,
    Var,
    Let,
    Const,
    Function,
    Self_,
    Arguments,
    Receiver,
    Target,
    Catch,
    External,
    Private,
    Internal,
    Home,
}
unsafe impl bbp_rt::Pod for BindingKind {}
impl bbp_rt::GooseDisplay for BindingKind {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            BindingKind::Parameter => b"BindingKind.Parameter",
            BindingKind::Var => b"BindingKind.Var",
            BindingKind::Let => b"BindingKind.Let",
            BindingKind::Const => b"BindingKind.Const",
            BindingKind::Function => b"BindingKind.Function",
            BindingKind::Self_ => b"Self",
            BindingKind::Arguments => b"BindingKind.Arguments",
            BindingKind::Receiver => b"BindingKind.Receiver",
            BindingKind::Target => b"BindingKind.Target",
            BindingKind::Catch => b"BindingKind.Catch",
            BindingKind::External => b"BindingKind.External",
            BindingKind::Private => b"BindingKind.Private",
            BindingKind::Internal => b"BindingKind.Internal",
            BindingKind::Home => b"BindingKind.Home",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Script,
    IndirectEval,
    DirectEval,
    DynamicFunction,
}
unsafe impl bbp_rt::Pod for Mode {}
impl bbp_rt::GooseDisplay for Mode {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            Mode::Script => b"Mode.Script",
            Mode::IndirectEval => b"Mode.IndirectEval",
            Mode::DirectEval => b"Mode.DirectEval",
            Mode::DynamicFunction => b"Mode.DynamicFunction",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Node {
    pub kind: Kind,
    pub tok: crate::js_lexer::Token,
    pub start: i64,
    pub end: i64,
    pub a: i64,
    pub b: i64,
    pub c: i64,
    pub d: i64,
    pub flags: i64,
    pub next: i64,
    pub scope: i64,
    pub binding: i64,
    pub ref_slot: i64,
}
unsafe impl bbp_rt::Pod for Node {}
impl Default for Node {
    fn default() -> Self {
        Self {
            kind: Kind::Empty,
            tok: crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, },
            start: 0i64,
            end: 0i64,
            a: 0i64,
            b: 0i64,
            c: 0i64,
            d: 0i64,
            flags: 0i64,
            next: 0i64,
            scope: 0i64,
            binding: 0i64,
            ref_slot: (((-(1i64))) as i64),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct List {
    pub first: i64,
    pub last: i64,
}
unsafe impl bbp_rt::Pod for List {}
impl Default for List {
    fn default() -> Self {
        Self {
            first: 0i64,
            last: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Binding {
    pub kind: BindingKind,
    pub name: crate::js_lexer::Token,
    pub scope: i64,
    pub owner: i64,
    pub slot: i64,
    pub next: i64,
    pub node: i64,
    pub cell: bool,
    pub fixed: bool,
    pub global: bool,
    pub referenced: bool,
    pub initialized: bool,
    pub ready: i64,
    pub eval_target: i64,
    pub lexical: bool,
    pub reassigned: bool,
}
unsafe impl bbp_rt::Pod for Binding {}
impl Default for Binding {
    fn default() -> Self {
        Self {
            kind: BindingKind::Parameter,
            name: crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, },
            scope: 0i64,
            owner: 0i64,
            slot: (((-(1i64))) as i64),
            next: 0i64,
            node: 0i64,
            cell: false,
            fixed: false,
            global: false,
            referenced: false,
            initialized: false,
            ready: 0i64,
            eval_target: 0i64,
            lexical: false,
            reassigned: false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Scope {
    pub parent: i64,
    pub owner: i64,
    pub head: i64,
    pub tail: i64,
    pub environment: i64,
    pub variables: bool,
}
unsafe impl bbp_rt::Pod for Scope {}
impl Default for Scope {
    fn default() -> Self {
        Self {
            parent: 0i64,
            owner: 0i64,
            head: 0i64,
            tail: 0i64,
            environment: 0i64,
            variables: false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Capture {
    pub binding: i64,
    pub slot: i64,
    pub next: i64,
}
unsafe impl bbp_rt::Pod for Capture {}
impl Default for Capture {
    fn default() -> Self {
        Self {
            binding: 0i64,
            slot: 0i64,
            next: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Function {
    pub node: i64,
    pub parent: i64,
    pub scope: i64,
    pub body: i64,
    pub params: i64,
    pub length: i64,
    pub locals: i64,
    pub simple: bool,
    pub captures: i64,
    pub first_capture: i64,
    pub last_capture: i64,
    pub strict: bool,
    pub arrow: bool,
    pub mapped: bool,
    pub name: crate::js_lexer::Token,
    pub arguments: i64,
    pub receiver: i64,
    pub target: i64,
    pub result: i64,
    pub self_name: i64,
    pub class_node: i64,
    pub fields: i64,
    pub home: i64,
}
unsafe impl bbp_rt::Pod for Function {}
impl Default for Function {
    fn default() -> Self {
        Self {
            node: 0i64,
            parent: (((-(1i64))) as i64),
            scope: 0i64,
            body: 0i64,
            params: 0i64,
            length: 0i64,
            locals: 0i64,
            simple: true,
            captures: 0i64,
            first_capture: 0i64,
            last_capture: 0i64,
            strict: false,
            arrow: false,
            mapped: false,
            name: crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, },
            arguments: 0i64,
            receiver: 0i64,
            target: 0i64,
            result: (((-(1i64))) as i64),
            self_name: 0i64,
            class_node: 0i64,
            fields: 0i64,
            home: 0i64,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Tree {
    pub external: bbp_rt::ArenaVec<u8>,
    pub site: bbp_rt::ArenaVec<u8>,
    pub parameter_end: i64,
    pub source: bbp_rt::ArenaVec<u8>,
    pub cur: crate::js_lexer::Token,
    pub previous: i64,
    pub root: i64,
    pub message: bbp_rt::ArenaVec<u8>,
    pub error_at: i64,
    pub refused: bool,
    pub nodes: bbp_rt::ArenaVec<Node>,
    pub scopes: bbp_rt::ArenaVec<Scope>,
    pub bindings: bbp_rt::ArenaVec<Binding>,
    pub functions: bbp_rt::ArenaVec<Function>,
    pub captures: bbp_rt::ArenaVec<Capture>,
    pub depth: i64,
    pub in_function: bool,
    pub context: i64,
    pub no_in: bool,
    pub mode: Mode,
    pub inherited_strict: bool,
}
impl Default for Tree {
    fn default() -> Self {
        Self {
            external: bbp_rt::ArenaVec::new(),
            site: bbp_rt::ArenaVec::new(),
            parameter_end: 0i64,
            source: bbp_rt::ArenaVec::new(),
            cur: crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, },
            previous: 0i64,
            root: 0i64,
            message: bbp_rt::ArenaVec::new(),
            error_at: 0i64,
            refused: false,
            nodes: bbp_rt::ArenaVec::new(),
            scopes: bbp_rt::ArenaVec::new(),
            bindings: bbp_rt::ArenaVec::new(),
            functions: bbp_rt::ArenaVec::new(),
            captures: bbp_rt::ArenaVec::new(),
            depth: 0i64,
            in_function: false,
            context: 0i64,
            no_in: false,
            mode: Mode::Script,
            inherited_strict: false,
        }
    }
}

pub const flag__Arrow: i64 = 1i64;
pub const flag__Declaration: i64 = 2i64;
pub const flag__Method: i64 = 4i64;
pub const flag__Generator: i64 = 8i64;
pub const flag__Async: i64 = 16i64;
pub const flag__Getter: i64 = 32i64;
pub const flag__Setter: i64 = 64i64;
pub const flag__Computed: i64 = 128i64;
pub const flag__Postfix: i64 = 256i64;
pub const flag__Optional: i64 = 512i64;
pub const flag__Parenthesized: i64 = 1024i64;
pub const flag__Static: i64 = 2048i64;
pub const flag__Private: i64 = 4096i64;
pub const flag__Delegated: i64 = 8192i64;
pub const flag__Shorthand: i64 = 16384i64;
pub const flag__Of: i64 = 32768i64;
pub const flag__Strict: i64 = 65536i64;
pub const flag__Constructor: i64 = 131072i64;
pub const flag__Derived: i64 = 262144i64;
pub const flag__ExpressionBody: i64 = 524288i64;
pub const flag__Chain: i64 = 1048576i64;
pub const flag__Reference: i64 = 2097152i64;
pub const flag__Written: i64 = 4194304i64;
pub const flag__DefaultConstructor: i64 = 8388608i64;
pub const flag__FieldInitializer: i64 = 16777216i64;
pub const flag__Dynamic: i64 = 33554432i64;

pub fn fail_at(p: &mut Tree, mut tok: crate::js_lexer::Token, reason: &[u8], refused: bool) {
    if (((p.message).len() as i64) != 0i64) {
        return;
    }
    p.error_at = tok.start;
    (p.message).append_slice(&(reason)[..]);
    p.refused = refused;
    p.cur = crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: ((p.source).len() as i64), end: ((p.source).len() as i64), newline: false, escaped: false, external: false, };
}

pub fn fail(p: &mut Tree, reason: &[u8]) {
    { let _a0 = p.cur; fail_at(p, _a0, reason, false) };
}

pub fn done(p: &Tree) -> bool {
    return (p.cur.kind == crate::js_lexer::Lexeme::End);
}

pub fn at(p: &Tree, word: &[u8]) -> bool {
    return (&({ let _a0 = p.cur; text(p, _a0) })[..] == &(word)[..]);
}

pub fn text(p: &Tree, mut tok: crate::js_lexer::Token) -> &[u8] {
    if tok.external {
        return &(p.external)[(tok.start) as usize..(tok.end) as usize];
    }
    return &(p.source)[(tok.start) as usize..(tok.end) as usize];
}

pub fn enter(p: &mut Tree) -> bool {
    if (((p.message).len() as i64) != 0i64) {
        return false;
    }
    if (p.depth >= 256i64) {
        { let _a0 = p.cur; fail_at(p, _a0, b"JavaScript nesting limit exceeded" as &[u8], true) };
        return false;
    }
    p.depth = (p.depth).wrapping_add(1i64);
    return true;
}

pub fn eat(p: &mut Tree, word: &[u8]) -> bool {
    if !(at(&*(p), word)) {
        return false;
    }
    advance(p);
    return true;
}

pub fn advance(p: &mut Tree) -> crate::js_lexer::Token {
    let mut t: crate::js_lexer::Token = p.cur;
    if (t.kind == crate::js_lexer::Lexeme::Invalid) {
        fail(p, b"Invalid or unexpected token" as &[u8]);
    }
    if (((p.message).len() as i64) == 0i64) {
        p.previous = t.end;
        p.cur = { let _a0 = t.end; crate::js_lexer::scan(&(p.source)[..], _a0) };
    }
    return t;
}

pub fn add(p: &mut Tree, mut kind: Kind, mut tok: crate::js_lexer::Token, a: i64, b: i64, c: i64, d: i64, flags: i64) -> i64 {
    if (((p.message).len() as i64) != 0i64) {
        return 0i64;
    }
    let mut n: i64 = ((p.nodes).len() as i64);
    if (n >= 16777216i64) {
        fail_at(p, tok, b"JavaScript syntax tree limit exceeded" as &[u8], true);
        return 0i64;
    }
    { let _pv0 = Node { kind: kind, tok: tok, start: tok.start, end: crate::gs_std_std::max__i64(tok.end, p.previous), a: a, b: b, c: c, d: d, flags: flags, next: 0i64, scope: 0i64, binding: 0i64, ref_slot: -1i64, }; (p.nodes).push(_pv0) };
    return n;
}

pub fn expect(p: &mut Tree, word: &[u8]) {
    if !(eat(p, word)) {
        fail(p, &({ let mut _out = bbp_rt::ArenaVec::<u8>::new(); bbp_rt::fmt_write(&mut _out, &(b"Expected '" as &[u8])); bbp_rt::fmt_write(&mut _out, &(word)); bbp_rt::fmt_write(&mut _out, &(b"'" as &[u8])); _out })[..]);
    }
}

pub fn ahead(p: &Tree) -> crate::js_lexer::Token {
    return { let _a0 = p.cur.end; crate::js_lexer::scan(&(p.source)[..], _a0) };
}

pub fn follows(p: &Tree, word: &[u8]) -> bool {
    return (&({ let _a0 = ahead(p); text(p, _a0) })[..] == &(word)[..]);
}

pub fn link(p: &mut Tree, list: &mut List, n: i64) {
    if (n == 0i64) {
        return;
    }
    if (list.last == 0i64) {
        list.first = n;
    } else {
        { let _ix0 = (list.last) as usize; let _rhs1 = n; p.nodes[_ix0].next = _rhs1; }
    }
    list.last = n;
}

pub fn join(p: &mut Tree, mut kind: Kind, mut tok: crate::js_lexer::Token, left: i64, right: i64, flags: i64) -> i64 {
    let mut n: i64 = add(p, kind, tok, left, right, 0i64, 0i64, flags);
    if (n != 0i64) {
        { let _ix0 = (n) as usize; let _rhs1 = p.nodes[(left) as usize].start; p.nodes[_ix0].start = _rhs1; }
    }
    return n;
}

pub fn name_token(p: &mut Tree) -> i64 {
    if (p.cur.kind != crate::js_lexer::Lexeme::Identifier) {
        fail(p, b"Expected identifier" as &[u8]);
        return 0i64;
    }
    let mut token: crate::js_lexer::Token = advance(p);
    return { let _a0 = Kind::Name; add(p, _a0, token, 0i64, 0i64, 0i64, 0i64, 0i64) };
}

pub fn spelling(p: &Tree, n: i64) -> &[u8] {
    return { let _a0 = p.nodes[(n) as usize].tok; text(p, _a0) };
}

pub fn list_length(p: &Tree, first: i64) -> i64 {
    let mut len: i64 = 0i64;
    let mut n: i64 = first;
    while (n != 0i64) {
        len = (len).wrapping_add(1i64);
        n = p.nodes[(n) as usize].next;
    }
    return len;
}

pub fn semi(p: &mut Tree) {
    if (((!(eat(p, b";" as &[u8])) && !(done(&*(p)))) && !(at(&*(p), b"}" as &[u8]))) && !(p.cur.newline)) {
        fail(p, b"Missing semicolon" as &[u8]);
    }
}

pub fn keyword(s: &[u8]) -> bool {
    return ((((((((((((((((((((((((((((((((((((&(s)[..] == &(b"break" as &[u8])[..]) || (&(s)[..] == &(b"case" as &[u8])[..])) || (&(s)[..] == &(b"catch" as &[u8])[..])) || (&(s)[..] == &(b"class" as &[u8])[..])) || (&(s)[..] == &(b"const" as &[u8])[..])) || (&(s)[..] == &(b"continue" as &[u8])[..])) || (&(s)[..] == &(b"debugger" as &[u8])[..])) || (&(s)[..] == &(b"default" as &[u8])[..])) || (&(s)[..] == &(b"delete" as &[u8])[..])) || (&(s)[..] == &(b"do" as &[u8])[..])) || (&(s)[..] == &(b"else" as &[u8])[..])) || (&(s)[..] == &(b"enum" as &[u8])[..])) || (&(s)[..] == &(b"export" as &[u8])[..])) || (&(s)[..] == &(b"extends" as &[u8])[..])) || (&(s)[..] == &(b"false" as &[u8])[..])) || (&(s)[..] == &(b"finally" as &[u8])[..])) || (&(s)[..] == &(b"for" as &[u8])[..])) || (&(s)[..] == &(b"function" as &[u8])[..])) || (&(s)[..] == &(b"if" as &[u8])[..])) || (&(s)[..] == &(b"import" as &[u8])[..])) || (&(s)[..] == &(b"in" as &[u8])[..])) || (&(s)[..] == &(b"instanceof" as &[u8])[..])) || (&(s)[..] == &(b"new" as &[u8])[..])) || (&(s)[..] == &(b"null" as &[u8])[..])) || (&(s)[..] == &(b"return" as &[u8])[..])) || (&(s)[..] == &(b"super" as &[u8])[..])) || (&(s)[..] == &(b"switch" as &[u8])[..])) || (&(s)[..] == &(b"this" as &[u8])[..])) || (&(s)[..] == &(b"throw" as &[u8])[..])) || (&(s)[..] == &(b"true" as &[u8])[..])) || (&(s)[..] == &(b"try" as &[u8])[..])) || (&(s)[..] == &(b"typeof" as &[u8])[..])) || (&(s)[..] == &(b"var" as &[u8])[..])) || (&(s)[..] == &(b"void" as &[u8])[..])) || (&(s)[..] == &(b"while" as &[u8])[..])) || (&(s)[..] == &(b"with" as &[u8])[..]));
}

