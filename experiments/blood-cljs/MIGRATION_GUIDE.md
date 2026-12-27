# Blood v0.0.22 Migration Guide (`light-cljs`)

Empirically verified rules for porting `src/*.rs` to Blood `v0.0.22` cleanly and fast.

## 1. Core Syntax Differences

| Rust | Blood `v0.0.22` | Notes |
|---|---|---|
| `let mut x = 0;` | `let x: u64 = 0` | `let` is mutable until borrowed; `let mut` is rejected |
| `x as u64` / `x as i32` | `x.to_u64()` / `x.to_i32()` | No `as`; `cast_signed()` / `cast_unsigned()` for bit reinterpretation |
| `usize` | `u64` | Blood has no `usize` |
| `Some(x)` / `None` / `Ok(x)` / `Err(e)` | `.Some(x)` / `.None` / `.Ok(x)` / `.Err(e)` | Leading-dot variants in expressions |
| `Result<T, E>` | `T fails { E }` | Idiomatic error propagation via `?`, `catch`, `??` |
| `/* block */` | `// line` or `/// doc` | Block comments are refused |
| `loop { ... }` / recursion | `loop (i: u64 = 0) { ... continue(i + 1) }` | No guaranteed TCO; use stateful `loop` |
| `pub(crate)` / bare helper | `pub` (exports) / `priv` (local) | Avoid `unwired_export` lints by marking internal helpers `priv` |
| `b'x'` | `'x'` | Char literals take slot's integer type (`u8`, `u32`, etc.) |
| `String` concat `a + b` | `std.bytes.Bytes` / `"$a$b"` | No `+` on `str`; build hot strings with `Bytes` |

## 2. Lifetimes, Arenas & Zero-RC Ownership

- **Stateless lifetime structs**: Rust `Parser<'src>`, `Selection<'a>`, `Lowerer<'a>`, `Analyzer<'a>` become structs with no source/tree references, passing `bytes: [u8]`, `source: str`, `mut tree: SyntaxTree`, etc. by parameter.
- **No `Arc<T>` graphs**: Replace `Arc<DatumNode>` with arena-indexed `DatumArena { entries: Vec<DatumEntry> }` + `DatumId { index: u64 }` (O(1) copy, deterministic identity via `index`).
- **Compact spans**: Replace cloned `Source` per `SourceSpan` with `SpanRef { source_id: SourceId, start: u64, end: u64 }` referencing `sources: Vec<Source>`.
- **No `VecDeque` / `remove(0)`**: Use a reversed `Vec<T>` stack (`push` = push_front, `pop` = pop_front) or a leading cursor index (`start += 1`). Avoids O(n) shifts and the `remove_front_in_loop` lint.
- **Scope cleanup & borrows**: Use `.get_view()` / `.get_view_str()` instead of `.get()` / `.lookup()`. Use `Vec.append_move` / `Vec.append_copy` instead of `append_cloned`. Do not clone keys passed to `contains`/`remove`.

## 3. Performance Rules (`blood v0.0.22`)

1. **Flatten hot-path enums**: Avoid nested-enum payloads like `TokenKind.Error(LexError)` — in `v0.0.22` they can trigger 29-step tag-remap chains in LLVM IR. Use flat variants (`ErrUnterminatedString`, `EmptyVector`, etc.).
2. **Wrapping arithmetic**: Annotate proven-bounded index loops and Murmur3/wrapping hash functions with `@overflow(wrap)` to avoid checked-arithmetic overhead. Division and remainder stay checked.
3. **Zero-copy string slices**: Annotate `: view str` on `let` bindings slicing strings (`let tail: view str = s[a..b]`) to avoid heap allocations for slices > 23 B.
4. **Avoid `str.clear()` in pure code**: It taints tests to `HostEffectful`; reuse `std.bytes.Bytes` (`.clear()` only resets `len = 0`) or bind a fresh `""`.
5. **Check hot functions with `blood profile --static`**: Catch unexpected spill frames or tag-remap chains immediately at each stage gate.

## 4. Reserved Keywords

Rename struct fields or identifiers that clash with Blood keywords (or quote with `r#...`):
`requires`, `region`, `recur`, `namespace`, `service`, `layer`, `needs`, `fails`, `provide`, `ensures`.
Convention: use `ns` instead of `namespace`, `r#region` / `r#recur` when preserving exact terminology.

## 5. Services & Effects

- Wire host layers with `provide { ... }` only at `main` / `test`.
- Helper functions declare `needs { std.sys.Fs }` / `needs { std.sys.Stdio }` / etc.
- Prefer the narrowest service needed.

## 6. Verification & Tooling

- See [Verification](VERIFICATION.md) for the model bounds, property tests and replay instructions.
- Use Babashka (`bb`) for all helper, generator, and differential-oracle scripts (per `AGENTS.md`).
- Run the stage checks
  - `blood check && blood test --all-reaching && blood lint` (0 errors, 0 warnings)
  - `blood profile --static` on hot functions
  - Rust-vs-Blood stage-boundary differential oracle (0 diffs)
  - `cargo check` clean (do not modify Rust compiler logic)

## 7. Stage 7 (`crates/bbp-*` JS Runtime)

`crates/bbp-{tables,rt,host,vm}` is maintained directly as Rust and will be ported to Blood in Stage 7 (after Stages 1–6 verify the compiler pipeline end-to-end):
- Use NaN-boxed `Value` via `f64.to_bits`/`from_bits`, bounded arenas, and `MAP_JIT` / W^X / `sys_icache_invalidate` / `@indirect` JIT calls following the proven pattern in `experiments/blood-systems-eval/src/jit.blood`.
