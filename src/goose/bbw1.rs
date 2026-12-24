//! Compact binary wire (BBW1) encoder and decoder mirroring
//! `crates/big-boy-pants-js/src/session_wire.goose`.
use super::*;

pub(super) const TAG_NULL: u8 = 0;
pub(super) const TAG_FALSE: u8 = 1;
pub(super) const TAG_TRUE: u8 = 2;
pub(super) const TAG_I32: u8 = 3;
pub(super) const TAG_F64: u8 = 4;
pub(super) const TAG_LATIN1: u8 = 5;
pub(super) const TAG_UTF16: u8 = 6;
pub(super) const TAG_TOKEN: u8 = 7;
pub(super) const TAG_ARRAY: u8 = 8;
pub(super) const TAG_LEAF_REF: u8 = 9;

pub(super) const SNAP_LEAF_REF: u8 = 0;
pub(super) const SNAP_NIL: u8 = 1;
pub(super) const SNAP_FALSE: u8 = 2;
pub(super) const SNAP_TRUE: u8 = 3;
pub(super) const SNAP_NUMBER: u8 = 4;
pub(super) const SNAP_STRING: u8 = 5;
pub(super) const SNAP_KEYWORD: u8 = 6;
pub(super) const SNAP_SYMBOL: u8 = 7;
pub(super) const SNAP_LIST: u8 = 8;
pub(super) const SNAP_VECTOR: u8 = 9;
pub(super) const SNAP_MAP: u8 = 10;
pub(super) const SNAP_SET: u8 = 11;

const MAX_DEPTH: usize = 1024;

#[inline]
pub(super) fn write_null(out: &mut Vec<u8>) {
    out.push(TAG_NULL);
}

#[inline]
pub(super) fn write_bool(out: &mut Vec<u8>, value: bool) {
    out.push(if value { TAG_TRUE } else { TAG_FALSE });
}

#[inline]
pub(super) fn write_i32(out: &mut Vec<u8>, value: i32) {
    out.push(TAG_I32);
    out.extend_from_slice(&value.to_le_bytes());
}

#[inline]
pub(super) fn write_f64(out: &mut Vec<u8>, value: f64) {
    if (-2147483648.0..=2147483647.0).contains(&value) {
        let iv = value as i32;
        if f64::from(iv) == value && (iv != 0 || value.is_sign_positive()) {
            write_i32(out, iv);
            return;
        }
    }
    out.push(TAG_F64);
    out.extend_from_slice(&value.to_le_bytes());
}

#[inline]
pub(super) fn write_u64(out: &mut Vec<u8>, value: u64) {
    if value <= i32::MAX as u64 {
        write_i32(out, value as i32);
    } else {
        write_f64(out, value as f64);
    }
}

#[inline]
pub(super) fn write_usize(out: &mut Vec<u8>, value: usize) {
    write_u64(out, value as u64);
}

#[inline]
pub(super) fn write_token(out: &mut Vec<u8>, id: u32) {
    out.push(TAG_TOKEN);
    out.extend_from_slice(&id.to_le_bytes());
}

#[inline]
pub(super) fn write_array_head(out: &mut Vec<u8>, len: usize) {
    out.push(TAG_ARRAY);
    out.extend_from_slice(&(len as u32).to_le_bytes());
}

#[inline]
pub(super) fn begin_array(out: &mut Vec<u8>) -> usize {
    out.push(TAG_ARRAY);
    let pos = out.len();
    out.extend_from_slice(&0u32.to_le_bytes());
    pos
}

#[inline]
pub(super) fn finish_array(out: &mut [u8], pos: usize, count: u32) {
    out[pos..pos + 4].copy_from_slice(&count.to_le_bytes());
}

#[inline]
pub(super) fn write_str(out: &mut Vec<u8>, text: &str) {
    if text.is_ascii() {
        out.push(TAG_LATIN1);
        out.extend_from_slice(&(text.len() as u32).to_le_bytes());
        out.extend_from_slice(text.as_bytes());
        return;
    }
    if text.chars().all(|c| (c as u32) <= 0xff) {
        out.push(TAG_LATIN1);
        let pos = out.len();
        out.extend_from_slice(&0u32.to_le_bytes());
        let start = out.len();
        for c in text.chars() {
            out.push(c as u8);
        }
        let len = (out.len() - start) as u32;
        out[pos..pos + 4].copy_from_slice(&len.to_le_bytes());
        return;
    }
    out.push(TAG_UTF16);
    let pos = out.len();
    out.extend_from_slice(&0u32.to_le_bytes());
    let mut count = 0u32;
    for unit in text.encode_utf16() {
        out.extend_from_slice(&unit.to_le_bytes());
        count += 1;
    }
    out[pos..pos + 4].copy_from_slice(&count.to_le_bytes());
}

#[inline]
pub(super) fn write_utf16(out: &mut Vec<u8>, units: &[u16]) {
    if units.iter().all(|&u| u <= 0xff) {
        out.push(TAG_LATIN1);
        out.extend_from_slice(&(units.len() as u32).to_le_bytes());
        out.reserve(units.len());
        for &u in units {
            out.push(u as u8);
        }
    } else {
        out.push(TAG_UTF16);
        out.extend_from_slice(&(units.len() as u32).to_le_bytes());
        out.reserve(units.len() * 2);
        for &u in units {
            out.extend_from_slice(&u.to_le_bytes());
        }
    }
}

pub(super) fn write_json(out: &mut Vec<u8>, value: &Json) -> Result<(), EvalError> {
    match value {
        Json::Null => write_null(out),
        Json::Boolean(b) => write_bool(out, *b),
        Json::Number(n) => write_f64(out, *n),
        Json::String(units) => write_utf16(out, units),
        Json::Short(len, units) => write_utf16(out, &units[..usize::from(*len)]),
        Json::Array(items) => {
            write_array_head(out, items.len());
            for item in items {
                write_json(out, item)?;
            }
        }
        Json::Leaf(_) | Json::SnapshotScalar(..) | Json::Branch(..) => {
            return Err(error("unexpected snapshot value in BBW1 request"));
        }
    }
    Ok(())
}

pub(super) fn json_str_to_bin(text: &str) -> Result<Vec<u8>, EvalError> {
    let value = Json::parse(text)?;
    let mut out = Vec::with_capacity(text.len());
    write_json(&mut out, &value)?;
    Ok(out)
}

pub(super) fn parse(bytes: &[u8]) -> Result<Json, EvalError> {
    parse_wire(bytes, false, WireSlot::Ordinary)
}

pub(super) fn parse_wire(
    bytes: &[u8],
    references: bool,
    slot: WireSlot,
) -> Result<Json, EvalError> {
    let mut parser = BinParser {
        bytes,
        at: 0,
        references,
        snapshots: !matches!(slot, WireSlot::Ordinary),
        previous: 0,
    };
    let value = parser.value(slot, 0)?;
    if parser.at != parser.bytes.len() {
        return Err(error("invalid BBW1 answer: trailing bytes"));
    }
    Ok(value)
}

struct BinParser<'a> {
    bytes: &'a [u8],
    at: usize,
    references: bool,
    snapshots: bool,
    previous: u32,
}

impl BinParser<'_> {
    fn fail<T>(&self) -> Result<T, EvalError> {
        Err(EvalError(format!(
            "invalid BBW1 answer at byte {}",
            self.at
        )))
    }

    #[inline]
    fn read_u8(&mut self) -> Result<u8, EvalError> {
        let Some(&b) = self.bytes.get(self.at) else {
            return self.fail();
        };
        self.at += 1;
        Ok(b)
    }

    #[inline]
    fn read_u32(&mut self) -> Result<u32, EvalError> {
        let end = self
            .at
            .checked_add(4)
            .ok_or_else(|| error("BBW1 overflow"))?;
        let Some(slice) = self.bytes.get(self.at..end) else {
            return self.fail();
        };
        self.at = end;
        Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
    }

    #[inline]
    fn read_i32(&mut self) -> Result<i32, EvalError> {
        Ok(self.read_u32()? as i32)
    }

    #[inline]
    fn read_f64(&mut self) -> Result<f64, EvalError> {
        let end = self
            .at
            .checked_add(8)
            .ok_or_else(|| error("BBW1 overflow"))?;
        let Some(slice) = self.bytes.get(self.at..end) else {
            return self.fail();
        };
        self.at = end;
        Ok(f64::from_le_bytes(slice.try_into().unwrap()))
    }

    fn read_latin1(&mut self) -> Result<Json, EvalError> {
        let len = self.read_u32()? as usize;
        let end = self
            .at
            .checked_add(len)
            .ok_or_else(|| error("BBW1 overflow"))?;
        let Some(slice) = self.bytes.get(self.at..end) else {
            return self.fail();
        };
        self.at = end;
        if len <= SHORT_UNITS {
            let mut units = [0u16; SHORT_UNITS];
            for (dst, &b) in units.iter_mut().zip(slice) {
                *dst = u16::from(b);
            }
            return Ok(Json::Short(len as u8, units));
        }
        let mut units = Vec::with_capacity(len);
        for &b in slice {
            units.push(u16::from(b));
        }
        Ok(Json::String(units))
    }

    fn read_utf16(&mut self) -> Result<Json, EvalError> {
        let count = self.read_u32()? as usize;
        let byte_len = count.checked_mul(2).ok_or_else(|| error("BBW1 overflow"))?;
        let end = self
            .at
            .checked_add(byte_len)
            .ok_or_else(|| error("BBW1 overflow"))?;
        let Some(slice) = self.bytes.get(self.at..end) else {
            return self.fail();
        };
        self.at = end;
        if count <= SHORT_UNITS {
            let mut units = [0u16; SHORT_UNITS];
            for (dst, chunk) in units.iter_mut().zip(slice.chunks_exact(2)) {
                *dst = u16::from_le_bytes([chunk[0], chunk[1]]);
            }
            return Ok(Json::Short(count as u8, units));
        }
        let mut units = Vec::with_capacity(count);
        for chunk in slice.chunks_exact(2) {
            units.push(u16::from_le_bytes([chunk[0], chunk[1]]));
        }
        Ok(Json::String(units))
    }

    fn read_string_value(&mut self) -> Result<Json, EvalError> {
        match self.read_u8()? {
            TAG_LATIN1 => self.read_latin1(),
            TAG_UTF16 => self.read_utf16(),
            _ => self.fail(),
        }
    }

    fn read_opt_string_value(&mut self) -> Result<Json, EvalError> {
        match self.read_u8()? {
            TAG_NULL => Ok(Json::Null),
            TAG_LATIN1 => self.read_latin1(),
            TAG_UTF16 => self.read_utf16(),
            _ => self.fail(),
        }
    }

    fn read_number_value(&mut self) -> Result<Json, EvalError> {
        match self.read_u8()? {
            TAG_I32 => Ok(Json::Number(f64::from(self.read_i32()?))),
            TAG_F64 => Ok(Json::Number(self.read_f64()?)),
            _ => self.fail(),
        }
    }

    fn snapshot_scalar(&mut self, id: u32, code: u8, slot: WireSlot) -> Result<Json, EvalError> {
        let tag = match code {
            SNAP_LEAF_REF if id != 0 => return Ok(Json::Leaf(id)),
            SNAP_NIL => "nil",
            SNAP_FALSE | SNAP_TRUE => "bool",
            SNAP_NUMBER => "number",
            SNAP_STRING => "string",
            SNAP_KEYWORD => "keyword",
            SNAP_SYMBOL => "symbol",
            _ => return self.fail(),
        };
        let a = match code {
            SNAP_NIL => Json::Null,
            SNAP_FALSE => Json::Boolean(false),
            SNAP_TRUE => Json::Boolean(true),
            SNAP_NUMBER => self.read_number_value()?,
            SNAP_STRING => self.read_string_value()?,
            SNAP_KEYWORD | SNAP_SYMBOL => self.read_opt_string_value()?,
            _ => unreachable!(),
        };
        let b = if matches!(code, SNAP_KEYWORD | SNAP_SYMBOL) {
            self.read_string_value()?
        } else {
            Json::Null
        };
        if matches!(slot, WireSlot::Snapshot)
            && !matches!(a, Json::String(_))
            && !matches!(b, Json::String(_))
            && let Ok(kind) = Json::scalar_kind(tag, &a, &b)
        {
            return Ok(Json::SnapshotScalar(id, Datum::new(kind)));
        }
        let mut units = [0; SHORT_UNITS];
        for (unit, byte) in units.iter_mut().zip(tag.bytes()) {
            *unit = u16::from(byte);
        }
        let token = if id == 0 {
            Json::Null
        } else {
            Json::Number(f64::from(id))
        };
        Ok(Json::Array(vec![
            Json::Short(tag.len() as u8, units),
            token,
            Json::Null,
            a,
            b,
        ]))
    }

    fn value(&mut self, initial_slot: WireSlot, _level: usize) -> Result<Json, EvalError> {
        enum Container {
            Array {
                slot: WireSlot,
                remaining: usize,
                items: Vec<Json>,
            },
            Branch {
                kind: C,
                id: u32,
                remaining: usize,
                items: Vec<Json>,
            },
        }
        let mut stack: Vec<Container> = Vec::new();
        let mut slot = initial_slot;
        loop {
            if stack.len() > MAX_DEPTH {
                return self.fail();
            }
            let tag = self.read_u8()?;
            let produced = match tag {
                TAG_NULL => Some(Json::Null),
                TAG_FALSE => Some(Json::Boolean(false)),
                TAG_TRUE => Some(Json::Boolean(true)),
                TAG_I32 => Some(Json::Number(f64::from(self.read_i32()?))),
                TAG_F64 => Some(Json::Number(self.read_f64()?)),
                TAG_LATIN1 => Some(self.read_latin1()?),
                TAG_UTF16 => Some(self.read_utf16()?),
                TAG_TOKEN => {
                    let id = self.read_u32()?;
                    if id == 0 {
                        return self.fail();
                    }
                    Some(Json::Number(f64::from(id)))
                }
                TAG_LEAF_REF if self.references => {
                    let id = self.read_u32()?;
                    if id == 0 {
                        return self.fail();
                    }
                    Some(Json::Leaf(id))
                }
                TAG_ARRAY => {
                    let count = self.read_u32()? as usize;
                    if count > self.bytes.len() - self.at {
                        return self.fail();
                    }
                    if count == 0 {
                        Some(Json::Array(Vec::new()))
                    } else {
                        stack.push(Container::Array {
                            slot,
                            remaining: count,
                            items: Vec::with_capacity(count),
                        });
                        slot = match slot {
                            WireSlot::Snapshots => WireSlot::Snapshot,
                            _ => WireSlot::Ordinary,
                        };
                        None
                    }
                }
                edge if self.snapshots && matches!(edge & 0xF0, 0x10 | 0x20 | 0x30) => {
                    let id = match edge & 0xF0 {
                        0x10 => {
                            let Some(next) = self.previous.checked_add(1) else {
                                return self.fail();
                            };
                            self.previous = next;
                            next
                        }
                        0x20 => 0,
                        0x30 => {
                            let explicit = self.read_u32()?;
                            if explicit == 0 {
                                return self.fail();
                            }
                            self.previous = explicit;
                            explicit
                        }
                        _ => unreachable!(),
                    };
                    let code = edge & 0x0F;
                    let kind = match code {
                        SNAP_LIST => Some(C::List),
                        SNAP_VECTOR => Some(C::Vector),
                        SNAP_MAP => Some(C::Map),
                        SNAP_SET => Some(C::Set),
                        _ => None,
                    };
                    if let Some(kind) = kind {
                        let count = self.read_u32()? as usize;
                        if count > self.bytes.len() - self.at {
                            return self.fail();
                        }
                        if count == 0 {
                            Some(Json::Branch(kind, id, Vec::new()))
                        } else {
                            stack.push(Container::Branch {
                                kind,
                                id,
                                remaining: count,
                                items: Vec::with_capacity(count),
                            });
                            slot = WireSlot::Snapshot;
                            None
                        }
                    } else {
                        Some(self.snapshot_scalar(id, code, slot)?)
                    }
                }
                _ => return self.fail(),
            };
            let Some(mut val) = produced else {
                continue;
            };
            loop {
                let Some(top) = stack.last_mut() else {
                    return Ok(val);
                };
                match top {
                    Container::Array {
                        slot: parent_slot,
                        remaining,
                        items,
                    } => {
                        items.push(val);
                        *remaining -= 1;
                        if *remaining > 0 {
                            let next_idx = items.len();
                            slot = match *parent_slot {
                                WireSlot::Snapshots => WireSlot::Snapshot,
                                WireSlot::SingleReply if next_idx == 1 => WireSlot::Snapshot,
                                WireSlot::MultiReply if next_idx == 1 => WireSlot::Snapshots,
                                _ => WireSlot::Ordinary,
                            };
                            break;
                        }
                        let Some(Container::Array { items, .. }) = stack.pop() else {
                            unreachable!()
                        };
                        val = Json::Array(items);
                    }
                    Container::Branch {
                        remaining, items, ..
                    } => {
                        items.push(val);
                        *remaining -= 1;
                        if *remaining > 0 {
                            slot = WireSlot::Snapshot;
                            break;
                        }
                        let Some(Container::Branch {
                            kind, id, items, ..
                        }) = stack.pop()
                        else {
                            unreachable!()
                        };
                        val = Json::Branch(kind, id, items);
                    }
                }
            }
        }
    }
}
