# Syntax parser

[Katamari](https://github.com/jolt-lang/compiler-playground/blob/main/katamari/syntax/src/parser.blood) provides the Blood parser
for light-cljs and Blood Jolt. It reads tokens on demand, loops over siblings
and recurses only for nested forms. The light-cljs entry point selects the
`:lcljs` and `:cljs` reader features.

## Ownership and streaming

Keep the exact UTF-8 source alongside the syntax tree. Each node holds a kind
and a half-open byte span. The tree owns the nodes, roots, child IDs and
decoded UTF-16 units. Node IDs and ranges belong to one tree and remain valid
across vector growth. Children precede their parents in the node arena.
Use `tree.child_slice(range)` to borrow a collection's direct children.
When copying a subtree into a different tree, remap its child IDs and copy
its decoded units into the destination.

Symbols, keywords, numbers and regexes retain their source spelling. Ordinary
strings store an interior source span. Escapes and CR normalization produce a
range in the string arena, preserving unpaired surrogates. Calling
`sv.to_utf16(bytes, tree.strings)` materializes either kind of string.
Character literals are BMP code points.
The parser rejects surrogate escapes and supplementary characters in character
literals to match the JVM reader.

For incremental reading, initialize `p` with
`katamari.syntax.Parser.new(light_cljs.parser.features())`. Each successful
`p.read_form(bytes)` returns one root ID. Inspect it through `p.tree` before
requesting another form. The parser retains earlier forms. Call
`p.into_tree(move roots)` to transfer the arenas and the roots you collected.

## Supported construction

- Lists, vectors, maps, sets, and anonymous-function bodies; every collection has
  a full span including delimiters. Siblings do not consume recursive stack depth.
- Symbols, normal and auto-resolved keyword syntax, booleans, `nil`, integers,
  `N` big-integer spellings, floats, `M` decimals, ratios, and `##Inf`/`##-Inf`/`##NaN`.
  Numeric grammar is validated without choosing a runtime representation or
  converting arbitrarily large integers. Zero ratio denominators are rejected.
- Strings with standard, Unicode, and octal escapes; named, Unicode, octal, and
  literal characters. CR, CRLF, and CRFF in strings normalize to LF, following
  the reference indexing reader. Numeric escapes accept the reference BMP digit
  classes and fullwidth hexadecimal letters.
- Quote, syntax quote, unquote, unquote-splicing, deref, and var quote as prefix
  nodes; metadata as a metadata/target pair; tagged literals as tag/form pairs.
- Namespaced maps with the namespace/alias span and a map child. Auto-resolved
  namespaces remain marked for later resolution.
- Reader conditionals retain all feature/form pairs. Features reached before
  the first selected branch (`:lcljs`, `:cljs`, or `:default`) must be ordinary
  keywords, with `:else` and `:none` rejected as reserved (suggesting
  `:default`). Remaining pairs after the selected branch — and conditionals
  nested inside unselected branches — are still read as even feature/form pairs
  without validating their feature keys. `#?@` requires collection
  context. Ordinary maps must have even arity; maps containing direct conditional
  children defer arity validation until selection and splicing determine members.
- Anonymous-function argument nodes, including splitting `%&rest` and `%1:kw`
  inside `#()`. Explicit integer indices retain their source-backed numeric node.
  Ratio indices such as `%1/1` and `%3/2` are accepted structurally; the semantic
  reader applies its selected compatibility profile to these spellings. Nested `#()` is rejected.

Comments disappear. `#_` reads and validates one complete following form, then
removes that subtree from the arena. For `#_#_a b c`, only `c` remains. Discarded
collections/literals can allocate temporarily; their arena capacity is reused.
Call `retaining_discards()` on a new parser to keep discarded subtrees in
`p.discarded` for semantic validation. Ordinary children and roots still omit them.
The tree is not a lossless concrete syntax tree, although enclosing spans retain
the original whitespace/comments/discards between their delimiters.

## Errors and deferred meanings

Errors include unexpected/mismatched closing delimiters, missing forms,
unterminated literals, invalid spelling/escapes, odd ordinary maps, malformed
prefix operands, and excessive nesting. `ParseError` provides a primary byte
span plus an optional related opener/prefix span. EOF spans are empty at the
end of the source; all spans are valid UTF-8 slicing boundaries.

The default and hard maximum nesting limit is 128, counting nested collections,
prefixes, and discard operands. `with_nesting_limit` can lower it (larger requests
are clamped). A flat vector may have any number of siblings subject to memory.
On the first error the parser rolls back nodes, children, decoded units and
retained discards for the current form. Earlier forms remain intact. Subsequent
`read_form(bytes)` calls return `.None`, as after EOF.
There is no error recovery. `LineIndex` builds newline offsets separately and
reports 1-based line and **byte** column positions; the CLI constructs it only
when reporting a parser error.

This is a syntax parser, not a full ClojureScript reader or compiler. It does not
resolve aliases or symbols; apply/desugar metadata or validate metadata targets;
expand quotes, gensyms, or anonymous functions; choose conditional branches;
namespace map keys; invoke tags/constructors; compile regex patterns; detect
duplicate map keys/set members; or materialize/reduce numeric values. Numeric
overflow and target-specific restrictions belong to value construction. `if`,
`let`, and `defn` are ordinary symbols. Tagged literals and patterns can therefore
be structurally valid but semantically invalid. `#=` is preserved structurally
as `NodeKind::ReadEval` everywhere so suppressed or unselected `#=` forms
(under `#_` or in unselected `#?` / `#?@` branches) are skipped, while the
compiler reader folds a fixed subset of selected `#=` integer arithmetic forms
— `+`, `-`, `*`, `inc` and `dec` (unqualified or `cljs.core`-qualified, matched
by spelling without resolving aliases or bindings) over ordinary integer
literals and nested `#=` forms whose operands, intermediates and result all lie
in the safe integer range `[-9007199254740991, 9007199254740991]` — and rejects
all other selected `#=` forms. General reader evaluation is never performed.

Preserving syntax is deliberately distinct from tools.reader's behavior: for
example, metadata is a node rather than merged properties, and this parser
validates conditional feature/pair structure even though reference `:preserve`
mode can retain malformed branch lists. It validates literal spelling in all
branches. Context-specific interpretation has separate compatibility tests in
`tests/compiler/reader.rs`; these execute the compiler-owned Rust reader,
canonical macro computation, and emitted JavaScript independently of parsing.

## Tests and reference data

Tests cover incremental reading, every node family, source/child-span invariants,
UTF-16 values, invalid literals, discards, contextual argument boundaries,
delimiter diagnostics, fused errors/EOF, 100,000 vector siblings, deep malicious
nesting, malformed fragment combinations, and every UTF-8 truncation of the parser
fixture. A committed [literal snapshot](../tests/reference/parser_literals.tsv)
contains 99 cases from the vendored JVM reader; the
[generator](../tests/reference/parser_literals.clj) documents regeneration.
Normal tests need no Java or research checkout.

The committed [complete reader corpus](../tests/reference/reader-sources.tsv)
pins seven upstream source files, 137 complete bodies and their UTF-8 byte spans,
including reader/tag/syntax-quote/metadata tests and both vendored tools.reader
implementations; `tests/reference/generate_reader_coverage.py` regenerates it
(`--verify` checks the stored data). `tests/frontend/parser_corpus.rs` independently
checks parsing, token progress, incremental body locations and fused EOF.
`tests/frontend/parser.rs` truncates every reader family at every UTF-8 boundary and
verifies rollback and terminal behavior after malformed partial forms.

The ignored corpus tests (`corpus::clojurescript_checkout_has_no_lexical_errors`
and `parser_corpus::parse_clojurescript_checkout` in `cargo test --release --test
frontend -- --ignored`) parse every `.clj`, `.cljs` and `.cljc` file in the
gitignored `research/clojurescript` checkout pinned at
`a5e94c988fd0b50ffcff1ce6add12ffbb7839a3e`. This is structural coverage, not
proof of semantic equivalence. See [benchmark results](https://github.com/isaksky/light-cljs/blob/7a729fefb1f609020e36c598264a8da059a60ed2/benchmarks/parser.md)
for allocation and construction measurements.
