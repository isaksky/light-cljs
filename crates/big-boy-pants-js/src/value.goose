import std;
import binary;
import .export_schema;

namespace source;

// Keep a JavaScript value in one machine word. A Number holds its IEEE
// bits, including both zeros and both infinities. The high words above
// negative Infinity are NaNs. Reserve that range for the other variants,
// with a 32-bit payload. A NaN coming from arithmetic, data views, or a
// constant with one of those high words becomes a numeric quiet NaN before
// it can be mistaken for a link. The buffer bytes themselves never change.
//
// Word comparison tests representation. Use equal, same_entry_key or
// same_value when JavaScript observes the result.
struct Value { word: u64 }

// Object and String point into heap.nodes and heap.strings. A string
// header selects Latin-1 whenever all units fit, otherwise UTF-16.
// Symbol identifies a well-known symbol below symbol_floor(), or a
// JsSymbol row above that threshold. BigInt points to an immutable
// sign and magnitude run. All links are relative to the owning heap.
//
// Empty marks a hole, a deferred arguments local or the default object
// prototype (see Node). Accessor names a row of heap.accessors. Neither
// marker may escape to JavaScript.

// Match parts(v) to inspect several alternatives together. For a single
// variant use its is_* predicate. Only ordered comparisons use tag().
enum ValueParts { Undefined, Null, Bool { v: bool }, Number { v: f64 }, String { s: u32 }, Symbol { s: u32 }, BigInt { b: u32 }, Object { o: u32 }, Empty, Accessor { a: u32 } }
let value_tag::Accessor = -2;
let value_tag::Empty = -1;
let value_tag::Undefined = constant::Undefined;
let value_tag::Null = constant::Null;
let value_tag::Bool = constant::Bool;
let value_tag::Number = constant::Number;
let value_tag::String = constant::String;
let value_tag::Object = 5;
let value_tag::Symbol = constant::Symbol;
let value_tag::BigInt = constant::BigInt;

let high_word::First = 0xfff00001;
let high_word::Accessor = high_word::First;
let high_word::Empty = high_word::First + value_tag::Empty - value_tag::Accessor;
let high_word::Undefined = high_word::First + value_tag::Undefined - value_tag::Accessor;
let high_word::Null = high_word::First + value_tag::Null - value_tag::Accessor;
let high_word::Bool = high_word::First + value_tag::Bool - value_tag::Accessor;
// The logical Number tag has no boxed equivalent.
let high_word::Unused = high_word::First + value_tag::Number - value_tag::Accessor;
let high_word::String = high_word::First + value_tag::String - value_tag::Accessor;
let high_word::Symbol = high_word::First + value_tag::Symbol - value_tag::Accessor;
let high_word::BigInt = high_word::First + value_tag::BigInt - value_tag::Accessor;
let high_word::Object = high_word::First + value_tag::Object - value_tag::Accessor;

// Snapshot, continuation and worker messages carry plain u32 row IDs.
// no_row() marks an absent link. Snapshot validation caps all tables
// well below this limit.
inline fn no_row() -> u32 { return 4294967295; }

inline fn js_undefined() -> Value { return Value { word: (high_word::Undefined as u64) << 32 }; }
inline fn js_null() -> Value { return Value { word: (high_word::Null as u64) << 32 }; }
inline fn js_hole() -> Value { return Value { word: (high_word::Empty as u64) << 32 }; }

fn f64_bits(x: f64) -> u64 { let one: f64[1] = [x]; let b, ok = binary::read_u64le(bytes_of(one), 0); assert(ok); return b; }
fn bits_f64(b: u64) -> f64 { let one: u64[1] = [b]; let x, ok = binary::read_f64le(bytes_of(one), 0); assert(ok); return x; }
inline fn number(n: f64) -> Value {
    let bits = f64_bits(n);
    return Value { word: if bits >= ((high_word::First as u64) << 32) { 0x7ff8000000000000 } else { bits } };
}
inline fn boolean(b: bool) -> Value { return Value { word: ((high_word::Bool as u64) << 32) | (if b { 1 } else { 0 }) }; }
inline fn string_value(row: i64) -> Value { return Value { word: ((high_word::String as u64) << 32) | (row as u32) }; }
inline fn symbol_value(row: i64) -> Value { return Value { word: ((high_word::Symbol as u64) << 32) | (row as u32) }; }
inline fn bigint_value(row: i64) -> Value { return Value { word: ((high_word::BigInt as u64) << 32) | (row as u32) }; }
inline fn object(row: i64) -> Value { return Value { word: ((high_word::Object as u64) << 32) | (row as u32) }; }
inline fn accessor_value(row: i64) -> Value { return Value { word: ((high_word::Accessor as u64) << 32) | (row as u32) }; }

inline fn is_number(v: Value) -> bool { return v.word < ((high_word::First as u64) << 32); }
inline fn is_accessor(v: Value) -> bool { return v.word >> 32 == high_word::Accessor; }
inline fn is_hole(v: Value) -> bool { return v.word == js_hole().word; }
inline fn is_undefined(v: Value) -> bool { return v.word == js_undefined().word; }
inline fn is_null(v: Value) -> bool { return v.word == js_null().word; }
inline fn is_bool(v: Value) -> bool { return v.word >> 32 == high_word::Bool; }
inline fn is_string(v: Value) -> bool { return v.word >> 32 == high_word::String; }
inline fn is_symbol(v: Value) -> bool { return v.word >> 32 == high_word::Symbol; }
inline fn is_bigint(v: Value) -> bool { return v.word >> 32 == high_word::BigInt; }
inline fn is_object(v: Value) -> bool { return v.word >> 32 == high_word::Object; }
inline fn tag(v: Value) -> i64 {
    return if v.is_number() { value_tag::Number } else { (v.word >> 32) as i64 - high_word::First + value_tag::Accessor };
}
inline fn payload(v: Value) -> u32 { return (v.word & 4294967295) as u32; }
inline fn id(v: Value) -> u32 { return if v.is_object() { v.payload() } else { no_row() }; }
inline fn sid(v: Value) -> u32 { return if v.is_string() { v.payload() } else { no_row() }; }
inline fn big_id(v: Value) -> u32 { return if v.is_bigint() { v.payload() } else { no_row() }; }
inline fn symbol_index(v: Value) -> i64 { return if v.is_symbol() { v.payload() } else { -1 }; }
inline fn num(v: Value) -> f64 { return if v.is_number() { bits_f64(v.word) } else { 0 }; }
inline fn flag(v: Value) -> bool { return v.word == ((high_word::Bool as u64) << 32) + 1; }

// A snapshot reads raw words. Reject noncanonical booleans, sentinels
// with payloads and unused NaN prefixes before following a graph edge.
fn valid_encoding(v: Value) -> bool {
    if v.is_number() { return true; }
    return match v.word >> 32 {
        high_word::Bool => v.payload() <= 1,
        high_word::Undefined, high_word::Null, high_word::Empty => v.payload() == 0,
        high_word::String, high_word::Object, high_word::Symbol, high_word::BigInt, high_word::Accessor => true,
        _ => false,
    };
}

inline fn parts(v: Value) -> ValueParts {
    if v.is_number() { return ValueParts.Number { v: bits_f64(v.word) }; }
    return match v.word >> 32 {
        high_word::Undefined => ValueParts.Undefined, high_word::Null => ValueParts.Null,
        high_word::Bool => ValueParts.Bool { v: v.flag() },
        high_word::String => ValueParts.String { s: v.payload() }, high_word::Symbol => ValueParts.Symbol { s: v.payload() },
        high_word::BigInt => ValueParts.BigInt { b: v.payload() }, high_word::Object => ValueParts.Object { o: v.payload() },
        high_word::Accessor => ValueParts.Accessor { a: v.payload() }, _ => ValueParts.Empty,
    };
}
