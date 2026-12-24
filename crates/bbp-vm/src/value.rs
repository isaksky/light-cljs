// Emitted from crates/big-boy-pants-js/src/value.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum ValueParts {
    Undefined,
    Null,
    Bool {
        v: bool,
    },
    Number {
        v: f64,
    },
    String {
        s: u32,
    },
    Symbol {
        s: u32,
    },
    BigInt {
        b: u32,
    },
    Object {
        o: u32,
    },
    Empty,
    Accessor {
        a: u32,
    },
}
unsafe impl bbp_rt::Pod for ValueParts {}
impl bbp_rt::GooseDisplay for ValueParts {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            ValueParts::Undefined => b"ValueParts.Undefined",
            ValueParts::Null => b"ValueParts.Null",
            ValueParts::Bool { .. } => b"ValueParts.Bool",
            ValueParts::Number { .. } => b"ValueParts.Number",
            ValueParts::String { .. } => b"ValueParts.String",
            ValueParts::Symbol { .. } => b"ValueParts.Symbol",
            ValueParts::BigInt { .. } => b"ValueParts.BigInt",
            ValueParts::Object { .. } => b"ValueParts.Object",
            ValueParts::Empty => b"ValueParts.Empty",
            ValueParts::Accessor { .. } => b"ValueParts.Accessor",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Value {
    pub word: u64,
}
unsafe impl bbp_rt::Pod for Value {}
impl Default for Value {
    fn default() -> Self {
        Self {
            word: 0u64,
        }
    }
}

pub const value_tag__Accessor: i64 = -2i64;
pub const value_tag__Empty: i64 = -1i64;
pub const value_tag__Undefined: i64 = 0i64;
pub const value_tag__Null: i64 = 1i64;
pub const value_tag__Bool: i64 = 2i64;
pub const value_tag__Number: i64 = 3i64;
pub const value_tag__String: i64 = 4i64;
pub const value_tag__Object: i64 = 5i64;
pub const value_tag__Symbol: i64 = 6i64;
pub const value_tag__BigInt: i64 = 7i64;
pub const high_word__First: i64 = 4293918721i64;
pub const high_word__Accessor: i64 = 4293918721i64;
pub const high_word__Empty: i64 = 4293918722i64;
pub const high_word__Undefined: i64 = 4293918723i64;
pub const high_word__Null: i64 = 4293918724i64;
pub const high_word__Bool: i64 = 4293918725i64;
pub const high_word__Unused: i64 = 4293918726i64;
pub const high_word__String: i64 = 4293918727i64;
pub const high_word__Symbol: i64 = 4293918729i64;
pub const high_word__BigInt: i64 = 4293918730i64;
pub const high_word__Object: i64 = 4293918728i64;

#[inline(always)]
pub const fn js_undefined() -> Value {
    return Value { word: 18442240486967083008u64, };
}

#[inline(always)]
pub const fn js_null() -> Value {
    return Value { word: 18442240491262050304u64, };
}

#[inline(always)]
pub fn number(n: f64) -> Value {
    let mut bits: u64 = f64_bits(n);
    return Value { word: if (bits >= 18442240478377148416u64) {
        9221120237041090560u64
    } else { bits }, };
}

#[inline(always)]
pub fn f64_bits(x: f64) -> u64 {
    return crate::gs_std_binary::bits_of_f64(x);
}

#[inline(always)]
pub const fn symbol_value(row: i64) -> Value {
    return Value { word: (18442240512736886784u64 | ((((row) as u32)) as u64)), };
}

#[inline(always)]
pub const fn bigint_value(row: i64) -> Value {
    return Value { word: (18442240517031854080u64 | ((((row) as u32)) as u64)), };
}

#[inline(always)]
pub const fn boolean(b: bool) -> Value {
    return Value { word: (18442240495557017600u64 | if b {
        1u64
    } else { 0u64 }), };
}

#[inline(always)]
pub const fn string_value(row: i64) -> Value {
    return Value { word: (18442240504146952192u64 | ((((row) as u32)) as u64)), };
}

#[inline(always)]
pub fn is_null(mut v: Value) -> bool {
    return (v.word == js_null().word);
}

#[inline(always)]
pub fn is_string(mut v: Value) -> bool {
    return ((v.word).wrapping_shr((32i64) as u32) == 4293918727u64);
}

#[inline(always)]
pub fn sid(mut v: Value) -> u32 {
    return if is_string(v) {
        payload(v)
    } else { no_row() };
}

#[inline(always)]
pub fn payload(mut v: Value) -> u32 {
    return (((v.word & 4294967295u64)) as u32);
}

#[inline(always)]
pub const fn no_row() -> u32 {
    return 4294967295u32;
}

#[inline(always)]
pub const fn js_hole() -> Value {
    return Value { word: 18442240482672115712u64, };
}

#[inline(always)]
pub fn is_symbol(mut v: Value) -> bool {
    return ((v.word).wrapping_shr((32i64) as u32) == 4293918729u64);
}

#[inline(always)]
pub fn is_undefined(mut v: Value) -> bool {
    return (v.word == js_undefined().word);
}

#[inline(always)]
pub const fn object(row: i64) -> Value {
    return Value { word: (18442240508441919488u64 | ((((row) as u32)) as u64)), };
}

#[inline(always)]
pub fn tag(mut v: Value) -> i64 {
    return if is_number(v) {
        3i64
    } else { (((((v.word).wrapping_shr((32i64) as u32)) as i64)).wrapping_sub(4293918721i64)).wrapping_add(-2i64) };
}

#[inline(always)]
pub fn is_number(mut v: Value) -> bool {
    return (v.word < 18442240478377148416u64);
}

#[inline(always)]
pub fn id(mut v: Value) -> u32 {
    return if is_object(v) {
        payload(v)
    } else { no_row() };
}

#[inline(always)]
pub fn is_object(mut v: Value) -> bool {
    return ((v.word).wrapping_shr((32i64) as u32) == 4293918728u64);
}

#[inline(always)]
pub fn is_hole(mut v: Value) -> bool {
    return (v.word == js_hole().word);
}

#[inline(always)]
pub fn parts(mut v: Value) -> ValueParts {
    if is_number(v) {
        return ValueParts::Number { v: bits_f64(v.word), };
    }
    return match (v.word).wrapping_shr((32i64) as u32) {
        4293918723u64 => ValueParts::Undefined,
        4293918724u64 => ValueParts::Null,
        4293918725u64 => ValueParts::Bool { v: flag(v), },
        4293918727u64 => ValueParts::String { s: payload(v), },
        4293918729u64 => ValueParts::Symbol { s: payload(v), },
        4293918730u64 => ValueParts::BigInt { b: payload(v), },
        4293918728u64 => ValueParts::Object { o: payload(v), },
        4293918721u64 => ValueParts::Accessor { a: payload(v), },
        _ => ValueParts::Empty,
    };
}

#[inline(always)]
pub fn bits_f64(b: u64) -> f64 {
    return crate::gs_std_binary::f64_of_bits(b);
}

#[inline(always)]
pub fn flag(mut v: Value) -> bool {
    return (v.word == 18442240495557017601u64);
}

#[inline(always)]
pub fn num(mut v: Value) -> f64 {
    return if is_number(v) {
        bits_f64(v.word)
    } else { 0.0f64 };
}

#[inline(always)]
pub fn big_id(mut v: Value) -> u32 {
    return if is_bigint(v) {
        payload(v)
    } else { no_row() };
}

#[inline(always)]
pub fn is_bigint(mut v: Value) -> bool {
    return ((v.word).wrapping_shr((32i64) as u32) == 4293918730u64);
}

#[inline(always)]
pub fn symbol_index(mut v: Value) -> i64 {
    return if is_symbol(v) {
        ((payload(v)) as i64)
    } else { -1i64 };
}

#[inline(always)]
pub const fn accessor_value(row: i64) -> Value {
    return Value { word: (18442240478377148416u64 | ((((row) as u32)) as u64)), };
}

#[inline(always)]
pub fn is_accessor(mut v: Value) -> bool {
    return ((v.word).wrapping_shr((32i64) as u32) == 4293918721u64);
}

#[inline(always)]
pub fn is_bool(mut v: Value) -> bool {
    return ((v.word).wrapping_shr((32i64) as u32) == 4293918725u64);
}

pub fn valid_encoding(mut v: Value) -> bool {
    if is_number(v) {
        return true;
    }
    return match (v.word).wrapping_shr((32i64) as u32) {
        4293918725u64 => (payload(v) <= 1u32),
        4293918723u64 | 4293918724u64 | 4293918722u64 => (payload(v) == 0u32),
        4293918727u64 | 4293918728u64 | 4293918729u64 | 4293918730u64 | 4293918721u64 => true,
        _ => false,
    };
}

