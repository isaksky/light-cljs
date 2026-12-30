# Katamari sources and third-party notices

The shared reader and portable runtime routines were extracted from
[Blood Jolt](https://github.com/jolt-lang/compiler-playground/tree/main/blood-jolt/) and
[light-cljs at d92012121](https://github.com/isaksky/light-cljs/tree/d92012121c1b4e77f0cb9cdc4c72f1773e31df1f).
See the [repository license](../LICENSE) and the
[light-cljs notices](https://github.com/isaksky/light-cljs/blob/master/THIRD_PARTY_NOTICES.md).

## Runtime code

Parts of the BBP runtime now under `prims/src/` were ported from
[Goose](https://github.com/aardappel/goose/tree/5c0acb398f50f6c10e6665bc02cfdd543540c493)
under the [Apache License 2.0](licenses/GOOSE-LICENSE).
The integer operations, number formatting and regex engine have been
adapted to work independently of the JavaScript VM.

## Generated data

The identifier, emoji, case-folding and property tables under
`prims/src/tables_*.blood` incorporate data from
[QuickJS](https://github.com/bellard/quickjs/tree/7d1c13c5d8f8c6b32893786ed35cdcebd88194d2)
([MIT license](licenses/QUICKJS-LICENSE)) and the
[Unicode 17.0.0 Character Database](https://www.unicode.org/Public/17.0.0/ucd/)
([Unicode License v3](licenses/UNICODE-LICENSE)).
See the [upstream source hashes](https://github.com/isaksky/light-cljs/blob/master/runtime/licenses/case_fold_provenance.txt).

The original files differed only in the comment naming the generator.
The table data is unchanged. The original generator,
`experiments/blood-cljs/scripts/gen_bbp_tables.bb`, is outside this workspace.
