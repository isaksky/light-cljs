// Emitted from /Users/admin/src/goose/stdlib/binary.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Reader<'a> {
    pub data: &'a [u8],
    pub pos: i64,
}
impl<'a> Default for Reader<'a> {
    fn default() -> Self {
        Self {
            data: &[],
            pos: 0i64,
        }
    }
}

pub fn read_f64le(data: &[u8], at: i64) -> (f64, bool) {
    let (mut bits, mut ok) = read_u64le(data, at);
    return (f64_of_bits(bits), ok);
}

pub fn read_u64le(data: &[u8], at: i64) -> (u64, bool) {
    if !(range_ok(data, at, 8i64)) {
        return (0u64, false);
    }
    return (u64le(data, at), true);
}

pub fn range_ok(data: &[u8], at: i64, size: i64) -> bool {
    let mut start: u64 = ((at) as u64);
    ((start <= ((((data).len() as i64)) as u64)) && (((size) as u64) <= (((((data).len() as i64)) as u64)).wrapping_sub(start)))
}

pub fn u64le(data: &[u8], at: i64) -> u64 {
    (((u32le(data, at)) as u64) | ((({ let _a0 = (at).wrapping_add(4i64); u32le(data, _a0) }) as u64)).wrapping_shl((32i64) as u32))
}

pub fn u32le(data: &[u8], at: i64) -> u32 {
    (((u16le(data, at)) as u32) | ((({ let _a0 = (at).wrapping_add(2i64); u16le(data, _a0) }) as u32)).wrapping_shl((16i64) as u32))
}

pub fn u16le(data: &[u8], at: i64) -> u16 {
    (((data[(at) as usize]) as u16) | (((data[((at).wrapping_add(1i64)) as usize]) as u16)).wrapping_shl((8i64) as u32))
}

pub fn read_u32le(data: &[u8], at: i64) -> (u32, bool) {
    if !(range_ok(data, at, 4i64)) {
        return (0u32, false);
    }
    return (u32le(data, at), true);
}

pub fn read_f32le(data: &[u8], at: i64) -> (f32, bool) {
    let (mut bits, mut ok) = read_u32le(data, at);
    return (f32_of_bits(bits), ok);
}

pub fn read_u16le(data: &[u8], at: i64) -> (u16, bool) {
    if !(range_ok(data, at, 2i64)) {
        return (0u16, false);
    }
    return (u16le(data, at), true);
}

pub fn write_u32le(out: &mut bbp_rt::ArenaVec<u8>, v: u32) {
    { let _a0 = ((v) as u16); write_u16le(out, _a0) };
    { let _a1 = (((v).wrapping_shr((16i64) as u32)) as u16); write_u16le(out, _a1) };
}

pub fn write_u16le(out: &mut bbp_rt::ArenaVec<u8>, v: u16) {
    { let _pv0 = ((v) as u8); (out).push(_pv0) };
    { let _pv1 = (((v).wrapping_shr((8i64) as u32)) as u8); (out).push(_pv1) };
}

pub fn write_u64le(out: &mut bbp_rt::ArenaVec<u8>, v: u64) {
    { let _a0 = ((v) as u32); write_u32le(out, _a0) };
    { let _a1 = (((v).wrapping_shr((32i64) as u32)) as u32); write_u32le(out, _a1) };
}

#[inline(always)]
pub fn f64_of_bits(bits: u64) -> f64 { bbp_rt::externs::gs_f64_from_bits(bits) }

#[inline(always)]
pub fn bits_of_f64(v: f64) -> u64 { bbp_rt::externs::gs_f64_to_bits(v) }

#[inline(always)]
pub fn f32_of_bits(bits: u32) -> f32 { bbp_rt::externs::gs_f32_from_bits(bits) }

#[inline(always)]
pub fn bits_of_f32(v: f32) -> u32 { bbp_rt::externs::gs_f32_to_bits(v) }



pub fn read_i32le(data: &[u8], at: i64) -> (i32, bool) {
    let (mut value, mut ok) = read_u32le(data, at);
    return (((value) as i32), ok);
}

pub fn write_f64le(out: &mut bbp_rt::ArenaVec<u8>, v: f64) {
    { let _a0 = bits_of_f64(v); write_u64le(out, _a0) };
}

pub fn write_i32le(out: &mut bbp_rt::ArenaVec<u8>, v: i32) {
    { let _a0 = ((v) as u32); write_u32le(out, _a0) };
}

pub fn write_i64le(out: &mut bbp_rt::ArenaVec<u8>, v: i64) {
    { let _a0 = ((v) as u64); write_u64le(out, _a0) };
}
