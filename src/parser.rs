//! Pull-based syntax parsing. Reader expansion and namespace resolution are deferred.

use std::{fmt, ops::Range};

use crate::{LexError, Token, TokenKind, Tokenizer, literals};

/// An index into one parser/tree's node arena. IDs survive arena reallocation.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct NodeId(pub usize);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CollectionKind {
    List,
    Vector,
    Map,
    Set,
    AnonymousFn,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PrefixKind {
    Quote,
    SyntaxQuote,
    Unquote,
    UnquoteSplicing,
    Deref,
    VarQuote,
}

/// Validated spelling, without choosing a numeric runtime representation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NumberKind {
    Integer,
    BigInteger,
    Float,
    Decimal,
    Ratio,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SymbolicValue {
    Infinity,
    NegativeInfinity,
    NaN,
}

/// Unescaped strings borrow by offset. Decoded strings preserve JVM/JS UTF-16,
/// including unpaired surrogate escapes, which cannot be stored in a Rust str.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StringValue {
    Source(Range<usize>),
    Decoded(Vec<u16>),
}

impl StringValue {
    /// Materialize the value using the exact original source buffer.
    pub fn to_utf16(&self, source: &str) -> Vec<u16> {
        match self {
            Self::Source(span) => source[span.clone()].encode_utf16().collect(),
            Self::Decoded(value) => value.clone(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NodeKind {
    Nil,
    Boolean(bool),
    Symbol,
    Keyword {
        auto_resolve: bool,
    },
    Number(NumberKind),
    String(StringValue),
    /// Raw pattern inside #"..."; compilation belongs to the target runtime.
    Regex,
    Character(char),
    SymbolicValue(SymbolicValue),
    Collection {
        kind: CollectionKind,
        children: Vec<NodeId>,
    },
    Prefix {
        kind: PrefixKind,
        form: NodeId,
    },
    Metadata {
        metadata: NodeId,
        target: NodeId,
    },
    /// Only retained in the semantic reader's discard side table. The prefix
    /// span preserves nested discard ownership before conditional selection.
    Discard {
        form: NodeId,
    },
    /// Preserved structurally so suppressed or unselected `#=` forms can be
    /// skipped and selected `#=` forms can be folded or rejected during lowering.
    ReadEval {
        form: NodeId,
    },
    Tagged {
        tag: NodeId,
        form: NodeId,
    },
    Conditional {
        splicing: bool,
        branches: NodeId,
    },
    NamespacedMap {
        auto_resolve: bool,
        namespace: Range<usize>,
        map: NodeId,
    },
    /// `%`, `%&`, or `%<index form>` inside #(). None is the implicit %1;
    /// explicit indices remain numeric nodes until anonymous-function expansion.
    /// Interpretation of ratio indices belongs to the semantic reader profile.
    Argument {
        rest: bool,
        index: Option<NodeId>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Node {
    pub kind: NodeKind,
    pub span: Range<usize>,
}

/// Owns syntax storage, not the source. Keep the original source alongside it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SyntaxTree {
    pub nodes: Vec<Node>,
    pub roots: Vec<NodeId>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ErrorKind {
    Lexical(LexError),
    UnexpectedDelimiter(char),
    MismatchedDelimiter { expected: char, found: char },
    UnexpectedEof(&'static str),
    NestingLimit,
    OddMap,
    InvalidNumber,
    InvalidSymbol,
    InvalidKeyword,
    InvalidEscape,
    InvalidCharacter,
    InvalidMetadata,
    InvalidTag,
    InvalidConditional,
    ReservedConditionalFeature(&'static str),
    InvalidNamespace,
    InvalidSymbolicValue,
    InvalidArgument,
    NestedAnonymousFunction,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParseError {
    pub kind: ErrorKind,
    /// Primary byte span; EOF errors use an empty span at source.len().
    pub span: Range<usize>,
    /// Opening delimiter or prefix responsible for a missing/mismatched form.
    pub related: Option<Range<usize>>,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            ErrorKind::Lexical(error) => write!(f, "lexical error: {error:?}"),
            ErrorKind::UnexpectedDelimiter(found) => {
                write!(f, "unexpected closing delimiter {found}")
            }
            ErrorKind::MismatchedDelimiter { expected, found } => {
                write!(f, "expected {expected}, found {found}")
            }
            ErrorKind::UnexpectedEof(expected) => {
                write!(f, "unexpected end of input; expected {expected}")
            }
            ErrorKind::NestingLimit => f.write_str("nesting limit exceeded"),
            ErrorKind::OddMap => f.write_str("map requires an even number of forms"),
            ErrorKind::ReservedConditionalFeature(feature) => write!(
                f,
                "reader conditional feature {feature} is reserved; use :default for a fallback branch"
            ),
            ErrorKind::NestedAnonymousFunction => f.write_str("nested #() forms are not allowed"),
            other => write!(f, "invalid reader form: {other:?}"),
        }
    }
}

impl std::error::Error for ParseError {}

/// Newline index built separately from parsing, so diagnostics impose no scan
/// or allocation on successful parses. Positions are 1-based lines/byte columns.
#[derive(Clone, Debug)]
pub struct LineIndex {
    starts: Vec<usize>,
    length: usize,
}

impl LineIndex {
    pub fn new(source: &str) -> Self {
        let bytes = source.as_bytes();
        let mut starts = vec![0];
        let mut i = 0;
        while i < bytes.len() {
            let ch = bytes[i];
            i += 1;
            if ch == b'\r' && matches!(bytes.get(i), Some(b'\n' | b'\x0c')) {
                i += 1;
            }
            if matches!(ch, b'\r' | b'\n') {
                starts.push(i);
            }
        }
        Self {
            starts,
            length: source.len(),
        }
    }

    pub fn line_column(&self, offset: usize) -> Option<(usize, usize)> {
        if offset > self.length {
            return None;
        }
        let line = self.starts.partition_point(|&start| start <= offset) - 1;
        Some((line + 1, offset - self.starts[line] + 1))
    }
}

/// Recursive descent over a borrowing scanner.
/// Siblings use loops; only nested forms recurse. An error terminates the parser.
pub struct Parser<'src> {
    lexer: Tokenizer<'src>,
    nodes: Vec<Node>,
    nesting_limit: usize,
    in_anonymous_fn: bool,
    suppressed_conditionals: usize,
    finished: bool,
    retain_discards: bool,
    discarded: Vec<NodeId>,
}

impl<'src> Parser<'src> {
    /// The default and hard maximum nesting limit is 128, including prefixes.
    pub fn new(source: &'src str) -> Self {
        Self::with_nesting_limit(source, 128)
    }

    /// Lower the limit (clamped to 128); zero permits only an empty input.
    pub fn with_nesting_limit(source: &'src str, limit: usize) -> Self {
        Self {
            lexer: Tokenizer::new(source),
            nodes: Vec::new(),
            nesting_limit: limit.min(128),
            in_anonymous_fn: false,
            suppressed_conditionals: 0,
            finished: false,
            retain_discards: false,
            discarded: Vec::new(),
        }
    }

    // Resume an owned semantic cursor without borrowing a previous parser arena.
    // Offsets are validated by the caller against this exact source.
    pub(crate) fn at_offset(source: &'src str, offset: usize) -> Self {
        let mut parser = Self::new(source);
        parser.lexer.cursor = offset;
        parser
    }

    #[inline(always)]
    fn source(&self) -> &'src str {
        self.lexer.source
    }

    pub(crate) fn position(&self) -> usize {
        self.lexer.cursor
    }

    /// Retain discarded subtrees in a side table for semantic reader validation.
    /// Ordinary roots/children still exclude them. Default parsing is unchanged.
    pub fn retaining_discards(mut self) -> Self {
        self.retain_discards = true;
        self
    }

    pub fn discarded(&self) -> &[NodeId] {
        &self.discarded
    }

    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    pub fn into_nodes(self) -> Vec<Node> {
        self.nodes
    }

    /// Read one retained top-level form. The caller can inspect/analyze it before
    /// requesting the next. After EOF or the first error, returns Ok(None).
    pub fn read_form(&mut self) -> Result<Option<NodeId>, ParseError> {
        if self.finished {
            return Ok(None);
        }
        let mark = self.nodes.len();
        let discarded_mark = self.discarded.len();
        let result = (|| {
            let Some(token) = self.next_non_discard(0, false)? else {
                return Ok(None);
            };
            self.read_token_hot(token, 0, false).map(Some)
        })();
        if !matches!(result, Ok(Some(_))) {
            self.finished = true;
            if result.is_err() {
                self.nodes.truncate(mark);
                self.discarded.truncate(discarded_mark);
            }
        }
        result
    }

    #[inline(always)]
    fn take(&mut self) -> Option<Token> {
        loop {
            let token = self.lexer.next()?;
            if token.kind != TokenKind::Comment {
                return Some(token);
            }
        }
    }

    #[cold]
    #[inline(never)]
    fn error(&self, kind: ErrorKind, span: Range<usize>) -> ParseError {
        ParseError {
            kind,
            span,
            related: None,
        }
    }

    #[cold]
    #[inline(never)]
    fn eof_error(&self, expected: &'static str, related: Option<Range<usize>>) -> ParseError {
        let len = self.source().len();
        ParseError {
            kind: ErrorKind::UnexpectedEof(expected),
            span: len..len,
            related,
        }
    }

    #[cold]
    #[inline(never)]
    fn mismatched_delimiter_error(
        &self,
        expected: char,
        found: char,
        span: Range<usize>,
        related: Range<usize>,
    ) -> ParseError {
        ParseError {
            kind: ErrorKind::MismatchedDelimiter { expected, found },
            span,
            related: Some(related),
        }
    }

    #[inline(always)]
    fn add(&mut self, kind: NodeKind, span: Range<usize>) -> NodeId {
        let id = NodeId(self.nodes.len());
        self.nodes.push(Node { kind, span });
        id
    }

    #[inline(always)]
    fn next_non_discard(
        &mut self,
        depth: usize,
        in_collection: bool,
    ) -> Result<Option<Token>, ParseError> {
        let Some(token) = self.take() else {
            return Ok(None);
        };
        if token.kind == TokenKind::Discard {
            return self.skip_discarded_slow(token, depth, in_collection);
        }
        Ok(Some(token))
    }

    #[cold]
    #[inline(never)]
    fn skip_discarded_slow(
        &mut self,
        mut prefix: Token,
        depth: usize,
        in_collection: bool,
    ) -> Result<Option<Token>, ParseError> {
        loop {
            if depth >= self.nesting_limit {
                return Err(self.error(ErrorKind::NestingLimit, prefix.span));
            }
            let mark = self.nodes.len();
            let form = self.required(depth + 1, in_collection, &prefix.span)?;
            // Discard the entire syntax subtree, keeping capacity for later nodes.
            if self.retain_discards {
                let end = self.nodes[form.0].span.end;
                let discard = self.add(NodeKind::Discard { form }, prefix.span.start..end);
                self.discarded.push(discard);
            } else {
                self.nodes.truncate(mark);
            }
            let Some(next) = self.take() else {
                return Ok(None);
            };
            if next.kind != TokenKind::Discard {
                return Ok(Some(next));
            }
            prefix = next;
        }
    }

    fn required(
        &mut self,
        depth: usize,
        in_collection: bool,
        prefix: &Range<usize>,
    ) -> Result<NodeId, ParseError> {
        self.read_one(depth, in_collection).map_err(|mut error| {
            if error.related.is_none() {
                error.related = Some(prefix.clone());
            }
            error
        })
    }

    fn read_one(&mut self, depth: usize, in_collection: bool) -> Result<NodeId, ParseError> {
        let Some(token) = self.next_non_discard(depth, in_collection)? else {
            return Err(self.eof_error("a form", None));
        };
        self.read_token(token, depth, in_collection)
    }

    #[inline(always)]
    fn read_token_hot(
        &mut self,
        token: Token,
        depth: usize,
        in_collection: bool,
    ) -> Result<NodeId, ParseError> {
        if depth >= self.nesting_limit {
            return Err(self.error(ErrorKind::NestingLimit, token.span));
        }
        use TokenKind as T;
        match token.kind {
            T::Atom => {
                if self.in_anonymous_fn && self.source().as_bytes()[token.span.start] == b'%' {
                    return self.argument(token, depth, in_collection);
                }
                let kind = match literals::atom(&self.source()[token.span.clone()]) {
                    Ok(kind) => kind,
                    Err(kind) => return Err(self.error(kind, token.span)),
                };
                Ok(self.add(kind, token.span))
            }
            T::OpenParen | T::OpenBracket | T::OpenBrace | T::SetStart | T::AnonymousFnStart => {
                self.collection(token, depth)
            }
            T::String => {
                let span = token.span;
                let value = literals::string(self.source(), span.start + 1..span.end - 1)
                    .map_err(|err_span| self.error(ErrorKind::InvalidEscape, err_span))?;
                Ok(self.add(NodeKind::String(value), span))
            }
            _ => self.read_token_rare(token, depth, in_collection),
        }
    }

    fn read_token(
        &mut self,
        token: Token,
        depth: usize,
        in_collection: bool,
    ) -> Result<NodeId, ParseError> {
        self.read_token_hot(token, depth, in_collection)
    }

    #[cold]
    #[inline(never)]
    fn read_token_rare(
        &mut self,
        token: Token,
        depth: usize,
        in_collection: bool,
    ) -> Result<NodeId, ParseError> {
        use TokenKind as T;
        let start = token.span.start;
        let mut end = token.span.end;
        let child_depth = depth + 1;
        let kind = match token.kind {
            T::Error(error) => return Err(self.error(ErrorKind::Lexical(error), token.span)),
            T::CloseParen | T::CloseBracket | T::CloseBrace => {
                return Err(self.error(
                    ErrorKind::UnexpectedDelimiter(close_char(token.kind).unwrap()),
                    token.span,
                ));
            }
            T::Regex => NodeKind::Regex,
            T::Character => NodeKind::Character(
                literals::character(&self.source()[start + 1..end])
                    .ok_or_else(|| self.error(ErrorKind::InvalidCharacter, token.span.clone()))?,
            ),
            T::Quote
            | T::SyntaxQuote
            | T::Unquote
            | T::UnquoteSplicing
            | T::Deref
            | T::VarQuote => {
                let kind = match token.kind {
                    T::Quote => PrefixKind::Quote,
                    T::SyntaxQuote => PrefixKind::SyntaxQuote,
                    T::Unquote => PrefixKind::Unquote,
                    T::UnquoteSplicing => PrefixKind::UnquoteSplicing,
                    T::Deref => PrefixKind::Deref,
                    _ => PrefixKind::VarQuote,
                };
                let form = self.required(child_depth, in_collection, &token.span)?;
                end = self.nodes[form.0].span.end;
                NodeKind::Prefix { kind, form }
            }
            T::Metadata => {
                let metadata = self.required(child_depth, in_collection, &token.span)?;
                if !matches!(
                    self.nodes[metadata.0].kind,
                    NodeKind::Keyword { .. }
                        | NodeKind::Symbol
                        | NodeKind::String(_)
                        | NodeKind::Collection {
                            kind: CollectionKind::Map,
                            ..
                        }
                        | NodeKind::NamespacedMap { .. }
                ) {
                    return Err(self.error(
                        ErrorKind::InvalidMetadata,
                        self.nodes[metadata.0].span.clone(),
                    ));
                }
                let target = self.required(child_depth, in_collection, &token.span)?;
                end = self.nodes[target.0].span.end;
                NodeKind::Metadata { metadata, target }
            }
            T::Dispatch => {
                let tag = self.required(child_depth, in_collection, &token.span)?;
                if self.nodes[tag.0].kind != NodeKind::Symbol {
                    return Err(self.error(ErrorKind::InvalidTag, self.nodes[tag.0].span.clone()));
                }
                let form = self.required(child_depth, in_collection, &token.span)?;
                end = self.nodes[form.0].span.end;
                NodeKind::Tagged { tag, form }
            }
            T::ReaderConditional | T::ReaderConditionalSplicing => {
                return self.read_conditional(token, depth, in_collection);
            }
            T::NamespacedMap | T::AutoNamespacedMap => {
                let auto_resolve = token.kind == T::AutoNamespacedMap;
                let namespace = start + if auto_resolve { 3 } else { 2 }..end;
                let spelling = &self.source()[namespace.clone()];
                if (!auto_resolve || !spelling.is_empty())
                    && (!literals::symbol(spelling)
                        || spelling.contains('/')
                        || spelling.starts_with(':'))
                {
                    return Err(self.error(ErrorKind::InvalidNamespace, token.span));
                }
                let map = self.required(child_depth, in_collection, &token.span)?;
                if !matches!(
                    self.nodes[map.0].kind,
                    NodeKind::Collection {
                        kind: CollectionKind::Map,
                        ..
                    }
                ) {
                    return Err(
                        self.error(ErrorKind::InvalidNamespace, self.nodes[map.0].span.clone())
                    );
                }
                end = self.nodes[map.0].span.end;
                NodeKind::NamespacedMap {
                    auto_resolve,
                    namespace,
                    map,
                }
            }
            T::SymbolicValue => {
                let mark = self.nodes.len();
                let value = self.required(child_depth, in_collection, &token.span)?;
                let node = &self.nodes[value.0];
                let spelling = &self.source()[node.span.clone()];
                let value = match (&node.kind, spelling) {
                    (NodeKind::Symbol, "Inf") => SymbolicValue::Infinity,
                    (NodeKind::Symbol, "-Inf") => SymbolicValue::NegativeInfinity,
                    (NodeKind::Symbol, "NaN") => SymbolicValue::NaN,
                    _ => return Err(self.error(ErrorKind::InvalidSymbolicValue, node.span.clone())),
                };
                end = node.span.end;
                if !self.retain_discards {
                    self.nodes.truncate(mark);
                }
                NodeKind::SymbolicValue(value)
            }
            T::ReadEval => {
                let form = self.required(child_depth, in_collection, &token.span)?;
                end = self.nodes[form.0].span.end;
                NodeKind::ReadEval { form }
            }
            T::OpenParen
            | T::OpenBracket
            | T::OpenBrace
            | T::SetStart
            | T::AnonymousFnStart
            | T::Atom
            | T::String
            | T::Discard
            | T::Comment => unreachable!("hot tokens and trivia handled before rare dispatch"),
        };
        Ok(self.add(kind, start..end))
    }

    #[cold]
    #[inline(never)]
    fn check_odd_map(&self, children: &[NodeId], span: Range<usize>) -> Result<(), ParseError> {
        // Conditional forms can contribute zero or multiple children.
        // Validate arity after selection/expansion when one is present.
        if !children
            .iter()
            .any(|id: &NodeId| matches!(self.nodes[id.0].kind, NodeKind::Conditional { .. }))
        {
            return Err(self.error(ErrorKind::OddMap, span));
        }
        Ok(())
    }

    #[inline(never)]
    fn collection(&mut self, token: Token, depth: usize) -> Result<NodeId, ParseError> {
        let (kind, expected) = match token.kind {
            TokenKind::OpenParen => (CollectionKind::List, ')'),
            TokenKind::OpenBracket => (CollectionKind::Vector, ']'),
            TokenKind::OpenBrace => (CollectionKind::Map, '}'),
            TokenKind::SetStart => (CollectionKind::Set, '}'),
            _ => (CollectionKind::AnonymousFn, ')'),
        };
        let previous_fn = self.in_anonymous_fn;
        if kind == CollectionKind::AnonymousFn {
            if previous_fn {
                return Err(self.error(ErrorKind::NestedAnonymousFunction, token.span));
            }
            self.in_anonymous_fn = true;
        }
        let mut children = Vec::new();
        let child_depth = depth + 1;
        loop {
            let Some(next) = self.next_non_discard(child_depth, true)? else {
                return Err(self.eof_error("a closing delimiter", Some(token.span)));
            };
            if let Some(found) = close_char(next.kind) {
                if found != expected {
                    return Err(
                        self.mismatched_delimiter_error(expected, found, next.span, token.span)
                    );
                }
                let span = token.span.start..next.span.end;
                if kind == CollectionKind::Map && children.len() % 2 != 0 {
                    self.check_odd_map(&children, span.clone())?;
                }
                self.in_anonymous_fn = previous_fn;
                return Ok(self.add(NodeKind::Collection { kind, children }, span));
            }
            let child = self.read_token_hot(next, child_depth, true)?;
            if children.is_empty() {
                children.reserve_exact(8);
            }
            children.push(child);
        }
    }

    #[cold]
    #[inline(never)]
    fn argument(
        &mut self,
        token: Token,
        depth: usize,
        in_collection: bool,
    ) -> Result<NodeId, ParseError> {
        let start = token.span.start;
        // The context-free lexer keeps %&rest / %1:kw together. Re-scan after
        // the % (or %&) so the numeric reader's boundaries apply inside #().
        self.lexer.cursor = start + 1;
        let (rest, index, end) = if token.span.end == start + 1 {
            (false, None, start + 1)
        } else if self.source().as_bytes()[start + 1] == b'&' {
            self.lexer.cursor += 1;
            (true, None, start + 2)
        } else {
            let index = self.required(depth + 1, in_collection, &token.span)?;
            if !matches!(
                self.nodes[index.0].kind,
                NodeKind::Number(NumberKind::Integer | NumberKind::BigInteger | NumberKind::Ratio)
            ) {
                return Err(self.error(
                    ErrorKind::InvalidArgument,
                    start..self.nodes[index.0].span.end,
                ));
            }
            (false, Some(index), self.nodes[index.0].span.end)
        };
        Ok(self.add(NodeKind::Argument { rest, index }, start..end))
    }

    fn with_suppressed_conditionals<T>(
        &mut self,
        suppressed: bool,
        f: impl FnOnce(&mut Self) -> T,
    ) -> T {
        if suppressed {
            self.suppressed_conditionals += 1;
        }
        let result = f(self);
        if suppressed {
            self.suppressed_conditionals -= 1;
        }
        result
    }

    #[cold]
    #[inline(never)]
    fn read_conditional(
        &mut self,
        token: Token,
        depth: usize,
        in_collection: bool,
    ) -> Result<NodeId, ParseError> {
        let splicing = token.kind == TokenKind::ReaderConditionalSplicing;
        if splicing && !in_collection {
            return Err(self.error(ErrorKind::InvalidConditional, token.span));
        }
        let child_depth = depth + 1;
        let branches = self.read_conditional_branches(&token.span, child_depth, in_collection);
        let branches = branches.map_err(|mut error| {
            if error.related.is_none()
                && !matches!(
                    error.kind,
                    ErrorKind::InvalidConditional | ErrorKind::ReservedConditionalFeature(_)
                )
            {
                error.related = Some(token.span.clone());
            }
            error
        })?;
        let end = self.nodes[branches.0].span.end;
        Ok(self.add(
            NodeKind::Conditional { splicing, branches },
            token.span.start..end,
        ))
    }

    fn read_conditional_branches(
        &mut self,
        prefix: &Range<usize>,
        depth: usize,
        in_collection: bool,
    ) -> Result<NodeId, ParseError> {
        let Some(open) = self.next_non_discard(depth, in_collection)? else {
            return Err(self.eof_error("a form", Some(prefix.clone())));
        };
        if open.kind != TokenKind::OpenParen {
            let bad = self
                .read_token(open, depth, in_collection)
                .map_err(|mut error| {
                    if error.related.is_none() {
                        error.related = Some(prefix.clone());
                    }
                    error
                })?;
            return Err(self.error(
                ErrorKind::InvalidConditional,
                self.nodes[bad.0].span.clone(),
            ));
        }
        if depth >= self.nesting_limit {
            return Err(self.error(ErrorKind::NestingLimit, open.span));
        }
        let elem_depth = depth + 1;
        let mut children = Vec::new();
        let mut matched = false;
        loop {
            let suppress_feature = matched || self.suppressed_conditionals > 0;
            let Some(next) = self.with_suppressed_conditionals(suppress_feature, |p| {
                p.next_non_discard(elem_depth, true)
            })?
            else {
                return Err(self.eof_error("a closing delimiter", Some(open.span)));
            };
            if let Some(found) = close_char(next.kind) {
                if found != ')' {
                    return Err(self.mismatched_delimiter_error(')', found, next.span, open.span));
                }
                let span = open.span.start..next.span.end;
                return Ok(self.add(
                    NodeKind::Collection {
                        kind: CollectionKind::List,
                        children,
                    },
                    span,
                ));
            }

            let feature = self.with_suppressed_conditionals(suppress_feature, |p| {
                p.read_token(next, elem_depth, true)
            })?;
            let mut selected_branch = false;
            if !suppress_feature {
                if !matches!(
                    self.nodes[feature.0].kind,
                    NodeKind::Keyword {
                        auto_resolve: false
                    }
                ) {
                    return Err(self.error(
                        ErrorKind::InvalidConditional,
                        self.nodes[feature.0].span.clone(),
                    ));
                }
                let feature_text = &self.source()[self.nodes[feature.0].span.clone()];
                if let Some(reserved) = reserved_conditional_feature(feature_text) {
                    return Err(self.error(
                        ErrorKind::ReservedConditionalFeature(reserved),
                        self.nodes[feature.0].span.clone(),
                    ));
                }
                if crate::compiler_reader::selects(feature_text) {
                    selected_branch = true;
                }
            }
            children.push(feature);

            let suppress_value = !selected_branch;
            let Some(next) = self.with_suppressed_conditionals(suppress_value, |p| {
                p.next_non_discard(elem_depth, true)
            })?
            else {
                return Err(self.eof_error("a closing delimiter", Some(open.span)));
            };
            if let Some(found) = close_char(next.kind) {
                if found != ')' {
                    return Err(self.mismatched_delimiter_error(')', found, next.span, open.span));
                }
                return Err(self.error(
                    ErrorKind::InvalidConditional,
                    open.span.start..next.span.end,
                ));
            }

            let value = self.with_suppressed_conditionals(suppress_value, |p| {
                p.read_token(next, elem_depth, true)
            })?;
            children.push(value);
            if selected_branch {
                matched = true;
            }
        }
    }
}

fn reserved_conditional_feature(feature: &str) -> Option<&'static str> {
    match feature {
        ":else" => Some(":else"),
        ":none" => Some(":none"),
        _ => None,
    }
}

#[inline(always)]
fn close_char(kind: TokenKind) -> Option<char> {
    match kind {
        TokenKind::CloseParen => Some(')'),
        TokenKind::CloseBracket => Some(']'),
        TokenKind::CloseBrace => Some('}'),
        _ => None,
    }
}

pub fn parse(source: &str) -> Result<SyntaxTree, ParseError> {
    let mut parser = Parser::new(source);
    let mut roots = Vec::new();
    while let Some(form) = parser.read_form()? {
        roots.push(form);
    }
    Ok(SyntaxTree {
        nodes: parser.into_nodes(),
        roots,
    })
}
