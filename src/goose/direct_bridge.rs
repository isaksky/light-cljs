//! Zero-wire direct bridge between Rust `light-cljs` (`Datum`, `Json`, `Bridge`)
//! and `#![no_std]` `bbp_vm::source_vm::Heap` on the same thread.
//!
//! Eliminates BBW1 serialization (`Bridge::encode_bin`), `req_buf` copying,
//! `session_wire::read_bin`, `session_wire::encode_bin`, `reply_buf` copying,
//! `bbw1::parse_wire`, and intermediate `Json` tree allocations on all hot
//! macro-expansion and form-bridge calls.

use super::*;
use bbp_host::bbp_rt::ArenaVec;
use bbp_host::bbp_vm::regexp_object;
use bbp_host::bbp_vm::session_wire;
use bbp_host::bbp_vm::source_vm::{self, Fault, Heap};
use bbp_host::bbp_vm::value::{self, Value, ValueParts};
use std::sync::Arc;

// ---- Direct Heap Value constructors (mirroring session_wire::read_bin) ---

#[inline]
pub(super) fn str_latin1(heap: &mut Heap, bytes: &[u8]) -> Value {
    if bytes.len() <= 32 {
        let found = source_vm::find_key(heap, bytes);
        if value::is_string(found) {
            let _ = source_vm::charge(heap, bytes.len() as i64);
            return found;
        }
    }
    source_vm::text(heap, bytes)
}

#[inline]
pub(super) fn str_utf16(heap: &mut Heap, units: &[u16]) -> Value {
    if units.len() <= 256 && units.iter().all(|&u| u < 256) {
        let mut buf = [0u8; 256];
        for (dst, &u) in buf.iter_mut().zip(units.iter()) {
            *dst = u as u8;
        }
        return str_latin1(heap, &buf[..units.len()]);
    }
    source_vm::string(heap, units)
}

#[inline]
pub(super) fn str_rust(heap: &mut Heap, s: &str) -> Value {
    if s.is_ascii() {
        return str_latin1(heap, s.as_bytes());
    }
    let units: Vec<u16> = s.encode_utf16().collect();
    str_utf16(heap, &units)
}

#[inline]
pub(super) fn token_val(heap: &mut Heap, id: u32) -> Value {
    let node = source_vm::Node {
        kind: 28i8,
        flags: 0u8,
        small: 0u8,
        tail: 0u8,
        link: 0u32,
        shape_or_count: 0u32,
        keys: 0u32,
        function: id,
        length: 0u32,
        start: 0u32,
        count: 0u32,
        value: value::js_undefined(),
        namespace_value: value::js_null(),
    };
    let tok = source_vm::allocate(heap, node);
    if !value::is_object(tok) {
        return value::js_undefined();
    }
    heap.tokens.push(value::id(tok));
    source_vm::symbol_at(value::id(tok) as i64)
}

#[inline]
pub(super) fn make_array(heap: &mut Heap, items: &[Value]) -> Value {
    regexp_object::new_array(heap, items)
}

#[inline]
pub(super) fn make_descriptor(heap: &mut Heap, fields: &[Value]) -> Value {
    session_wire::remember_leaf(heap, fields);
    regexp_object::new_array(heap, fields)
}

#[inline]
pub(super) fn call_envelope(heap: &mut Heap, name: &str, args: Value, frame: Option<u32>) -> Value {
    let call_s = str_latin1(heap, b"call");
    let name_s = str_latin1(heap, name.as_bytes());
    if let Some(f) = frame {
        let items = [call_s, name_s, args, value::number(f64::from(f))];
        make_array(heap, &items)
    } else {
        let items = [call_s, name_s, args];
        make_array(heap, &items)
    }
}

// ---- Direct Heap Value readers (mirroring session_wire::encode_bin) ------

#[inline(always)]
fn array_meta(heap: &Heap, v: Value) -> Option<(u32, u32, u32, bool)> {
    if !value::is_object(v) {
        return None;
    }
    let row = source_vm::node(heap, value::id(v) as i64);
    if row.kind != 1i8 {
        return None;
    }
    Some((row.length, row.count, row.start, !source_vm::initialized(row)))
}

#[inline(always)]
fn array_elem(
    heap: &mut Heap,
    array: Value,
    len: u32,
    count: u32,
    start: u32,
    dense: bool,
    i: u32,
) -> Result<Value, EvalError> {
    if i >= len {
        return Ok(value::js_null());
    }
    if dense {
        if i >= count {
            return Err(error("Unsupported BBP service result"));
        }
        let v = heap.values[(start as usize) + (i as usize)];
        if value::is_hole(v) {
            return Err(error("Unsupported BBP service result"));
        }
        return Ok(v);
    }
    let (v, found) = source_vm::own_element(heap, array, i as i64);
    if !found {
        return Err(error("Unsupported BBP service result"));
    }
    Ok(v)
}

#[inline(always)]
pub(super) fn read_id(v: Value) -> Result<u64, EvalError> {
    if value::is_number(v) {
        let n = value::num(v);
        if n >= 0.0 && n.fract() == 0.0 {
            return Ok(n as u64);
        }
    }
    Err(error("Expected a value ID"))
}

#[inline]
fn str_eq_ascii(heap: &Heap, v: Value, expected: &[u8]) -> bool {
    if !value::is_string(v) {
        return false;
    }
    let s = source_vm::header(heap, value::sid(v) as i64);
    if s.len as usize != expected.len() {
        return false;
    }
    if !s.wide {
        source_vm::narrow_run(heap, s) == expected
    } else {
        source_vm::wide_run(heap, s)
            .iter()
            .zip(expected.iter())
            .all(|(&u, &b)| u == u16::from(b))
    }
}

#[inline]
fn read_str_arc_utf16(heap: &Heap, v: Value) -> Result<Arc<[u16]>, EvalError> {
    if !value::is_string(v) {
        return Err(error("Expected compiler string"));
    }
    let s = source_vm::header(heap, value::sid(v) as i64);
    if !s.wide {
        let bytes = source_vm::narrow_run(heap, s);
        let mut out = Vec::with_capacity(bytes.len());
        for &b in bytes {
            out.push(u16::from(b));
        }
        Ok(out.into())
    } else {
        Ok(Arc::from(source_vm::wide_run(heap, s)))
    }
}

#[inline]
fn read_str_utf16_into<'a>(
    heap: &'a Heap,
    v: Value,
    scratch: &'a mut Vec<u16>,
) -> Result<&'a [u16], EvalError> {
    if !value::is_string(v) {
        return Err(error("Expected compiler string"));
    }
    let s = source_vm::header(heap, value::sid(v) as i64);
    if !s.wide {
        let bytes = source_vm::narrow_run(heap, s);
        scratch.clear();
        scratch.reserve(bytes.len());
        for &b in bytes {
            scratch.push(u16::from(b));
        }
        Ok(scratch.as_slice())
    } else {
        Ok(source_vm::wide_run(heap, s))
    }
}

pub(super) fn read_rust_string(heap: &Heap, v: Value) -> Result<String, EvalError> {
    if !value::is_string(v) {
        return Err(error("Expected compiler string"));
    }
    let s = source_vm::header(heap, value::sid(v) as i64);
    if !s.wide {
        let bytes = source_vm::narrow_run(heap, s);
        if bytes.is_ascii() {
            // SAFETY: checked ASCII above.
            return Ok(unsafe { std::str::from_utf8_unchecked(bytes) }.to_owned());
        }
        let mut out = String::with_capacity(bytes.len());
        for &b in bytes {
            out.push(b as char);
        }
        Ok(out)
    } else {
        String::from_utf16(source_vm::wide_run(heap, s))
            .map_err(|_| error("Invalid UTF-16 string from BBP"))
    }
}

/// Inspect a `TAG_HOST` value directly on `Heap` without BBW1 encoding:
/// - `["return", val]` → `HostMessage::Return(val)`
/// - `["throw", msg]` → `HostMessage::Throw(msg)`
/// - anything else → `HostMessage::Callback(Json)`
pub(super) enum HostMessage {
    Return(Value),
    Throw(String),
    Callback(Json),
}

pub(super) fn classify_host_message(heap: &mut Heap, req: Value) -> Result<HostMessage, EvalError> {
    if let Some((len, count, start, dense)) = array_meta(heap, req)
        && len >= 2
    {
        let head = array_elem(heap, req, len, count, start, dense, 0)?;
        if str_eq_ascii(heap, head, b"return") && len == 2 {
            let val = array_elem(heap, req, len, count, start, dense, 1)?;
            return Ok(HostMessage::Return(val));
        }
        if str_eq_ascii(heap, head, b"throw") {
            let arg = array_elem(heap, req, len, count, start, dense, 1)?;
            let msg = read_rust_string(heap, arg).unwrap_or_else(|e| e.0);
            return Ok(HostMessage::Throw(msg));
        }
    }
    Ok(HostMessage::Callback(bbp_to_json(heap, req, 0)?))
}

pub(super) fn bbp_to_json(heap: &mut Heap, v: Value, level: usize) -> Result<Json, EvalError> {
    if level > 1024 || heap.fault != Fault::None {
        return Err(error("Unsupported BBP service result"));
    }
    match value::parts(v) {
        ValueParts::Undefined | ValueParts::Null => Ok(Json::Null),
        ValueParts::Bool { .. } => Ok(Json::Boolean(value::flag(v))),
        ValueParts::Number { .. } => Ok(Json::Number(value::num(v))),
        ValueParts::String { .. } => {
            let s = source_vm::header(heap, value::sid(v) as i64);
            let n = s.len as usize;
            if n <= SHORT_UNITS {
                let mut buf = [0u16; SHORT_UNITS];
                if !s.wide {
                    for (dst, &b) in buf.iter_mut().zip(source_vm::narrow_run(heap, s)) {
                        *dst = u16::from(b);
                    }
                } else {
                    buf[..n].copy_from_slice(source_vm::wide_run(heap, s));
                }
                Ok(Json::Short(n as u8, buf))
            } else if !s.wide {
                let bytes = source_vm::narrow_run(heap, s);
                let mut out = Vec::with_capacity(n);
                for &b in bytes {
                    out.push(u16::from(b));
                }
                Ok(Json::String(out))
            } else {
                Ok(Json::String(source_vm::wide_run(heap, s).to_vec()))
            }
        }
        ValueParts::Symbol { .. } => {
            let o = source_vm::symbol_node(v);
            if o < 0 {
                return Err(error("Unsupported BBP service result"));
            }
            let id = source_vm::node(heap, o).function;
            if id == 0 {
                return Err(error("Unsupported BBP service result"));
            }
            Ok(Json::Number(f64::from(id)))
        }
        ValueParts::Object { .. } => {
            let Some((len, count, start, dense)) = array_meta(heap, v) else {
                return Err(error("Unsupported BBP service result"));
            };
            let mut items = Vec::with_capacity(len as usize);
            for i in 0..len {
                let elem = array_elem(heap, v, len, count, start, dense, i)?;
                items.push(bbp_to_json(heap, elem, level + 1)?);
            }
            Ok(Json::Array(items))
        }
        _ => Err(error("Unsupported BBP service result")),
    }
}

/// Fast check matching `session_wire::leaf_reference_bin`: returns `Some(token_id)`
/// when a dense 5-element descriptor is an unmodified interned string/symbol/keyword
/// leaf carrying its original provenance token.
#[inline]
fn check_leaf_reference(heap: &Heap, start: u32) -> Option<u32> {
    let base = start as usize;
    let slot1 = heap.values[base + 1];
    let slot2 = heap.values[base + 2];
    if !value::is_null(slot2) {
        return None;
    }
    let o = source_vm::symbol_node(slot1);
    if o < 0 {
        return None;
    }
    let token = source_vm::node(heap, o);
    if token.function == 0 || !value::is_string(token.namespace_value) {
        return None;
    }
    let tag = heap.values[base];
    let a = heap.values[base + 3];
    let b = heap.values[base + 4];
    let is_str = token.length == 3u32;
    if is_str {
        if !value::is_undefined(b) || !str_eq_ascii(heap, tag, b"string") {
            return None;
        }
    } else {
        let expected = if token.length == 4u32 {
            &b"symbol"[..]
        } else if token.length == 5u32 {
            &b"keyword"[..]
        } else {
            return None;
        };
        if !value::is_null(a) || !str_eq_ascii(heap, tag, expected) {
            return None;
        }
    }
    let payload = if is_str { a } else { b };
    if !value::is_string(payload) || !source_vm::same_text(heap, payload, token.namespace_value) {
        return None;
    }
    Some(token.function)
}

#[inline]
fn read_tag_ascii(heap: &Heap, tag_val: Value, buf: &mut [u8; 16]) -> Result<usize, EvalError> {
    if !value::is_string(tag_val) {
        return Err(error("invalid descriptor tag"));
    }
    let s = source_vm::header(heap, value::sid(tag_val) as i64);
    let len = s.len as usize;
    if len > buf.len() {
        return Err(error("unknown compiler output descriptor"));
    }
    if !s.wide {
        let bytes = source_vm::narrow_run(heap, s);
        if bytes.iter().any(|&b| b > 127) {
            return Err(error("unknown compiler output descriptor"));
        }
        buf[..len].copy_from_slice(bytes);
    } else {
        let units = source_vm::wide_run(heap, s);
        for (dst, &u) in buf[..len].iter_mut().zip(units.iter()) {
            if u > 127 {
                return Err(error("unknown compiler output descriptor"));
            }
            *dst = u as u8;
        }
    }
    Ok(len)
}

#[inline]
fn read_provenance_token(heap: &Heap, tok: Value) -> Result<Option<u32>, EvalError> {
    if value::is_null(tok) || value::is_undefined(tok) {
        return Ok(None);
    }
    if value::is_symbol(tok) {
        let o = source_vm::symbol_node(tok);
        if o < 0 {
            return Err(error("invalid compiler provenance"));
        }
        let id = source_vm::node(heap, o).function;
        if id == 0 {
            return Err(error("invalid compiler provenance"));
        }
        return Ok(Some(id));
    }
    if value::is_number(tok) {
        let n = value::num(tok);
        if n >= 1.0 && n.fract() == 0.0 && n <= f64::from(u32::MAX) {
            return Ok(Some(n as u32));
        }
    }
    Err(error("invalid compiler provenance"))
}

// ---- Direct Bridge encode / decode methods -------------------------------

impl Bridge {
    pub(super) fn encode_direct(
        &mut self,
        heap: &mut Heap,
        data: &Datum,
        control: &ExecutionControl,
        limits: ConversionLimits,
    ) -> Result<Value, EvalError> {
        control.poll()?;
        let result = self.encode_node_direct(
            heap,
            data,
            control,
            limits.depth,
            &mut limits.nodes.clone(),
            (true, false, None),
        );
        self.forms.clear();
        result
    }

    pub(super) fn encode_environment_direct(
        &mut self,
        heap: &mut Heap,
        children: &[Datum],
        control: &ExecutionControl,
        limits: ConversionLimits,
    ) -> Result<Value, EvalError> {
        control.poll()?;
        if limits.depth < 2 || limits.nodes == 0 {
            control.invalidate();
            return Err(error("compiler input conversion limit"));
        }
        let mut remaining = limits.nodes - 1;
        let mut sharing = ChildImport::new();
        let mut child_vals = ArenaVec::new();
        for (i, data) in children.iter().enumerate() {
            let is_val = i % 2 == 1;
            let elem = if is_val
                && let Some(slot) =
                    self.environments
                        .root(data, &mut remaining, limits.depth - 1, control)?
            {
                let env_tag = str_latin1(heap, b"environment");
                let fields = [
                    env_tag,
                    value::js_null(),
                    value::js_null(),
                    value::number(slot as f64),
                ];
                make_array(heap, &fields)
            } else {
                self.encode_node_direct(
                    heap,
                    data,
                    control,
                    limits.depth - 1,
                    &mut remaining,
                    (is_val, is_val, is_val.then_some(&mut sharing)),
                )?
            };
            if heap.fault != Fault::None {
                return Ok(value::js_undefined());
            }
            child_vals.push(elem);
        }
        let children_arr = make_array(heap, &child_vals[..]);
        let mut added_vals = ArenaVec::new();
        for (data, ()) in sharing.added {
            let slot = self.environments.insert_child(data);
            let pair = [value::number(slot as f64), value::js_null()];
            added_vals.push(make_array(heap, &pair));
            if heap.fault != Fault::None {
                return Ok(value::js_undefined());
            }
        }
        let added_arr = make_array(heap, &added_vals[..]);
        let map_tag = str_latin1(heap, b"map");
        let fields = [
            map_tag,
            value::js_null(),
            value::js_null(),
            children_arr,
            value::js_null(),
            value::js_null(),
            added_arr,
        ];
        Ok(make_array(heap, &fields))
    }

    #[allow(clippy::too_many_arguments)]
    fn encode_node_direct(
        &mut self,
        heap: &mut Heap,
        data: &Datum,
        control: &ExecutionControl,
        depth: usize,
        remaining: &mut usize,
        (provenance, root, mut sharing): (bool, bool, Option<&mut ChildImport<()>>),
    ) -> Result<Value, EvalError> {
        if (*remaining & 63) == 0 {
            control.poll()?;
        }
        if depth == 0 || *remaining == 0 {
            control.invalidate();
            return Err(error("compiler input conversion limit"));
        }
        if heap.fault != Fault::None {
            return Ok(value::js_undefined());
        }
        if sharing.is_some()
            && let Some(slot) = self.environments.child(data, remaining, depth, control)?
        {
            let root_id = if root {
                self.environments.insert_root(data)
            } else {
                None
            };
            let env_tag = str_latin1(heap, b"environment");
            return Ok(if let Some(id) = root_id {
                let fields = [
                    env_tag,
                    value::js_null(),
                    value::js_null(),
                    value::number(slot as f64),
                    value::js_null(),
                    value::number(id as f64),
                ];
                make_array(heap, &fields)
            } else {
                let fields = [
                    env_tag,
                    value::js_null(),
                    value::js_null(),
                    value::number(slot as f64),
                ];
                make_array(heap, &fields)
            });
        }
        *remaining -= 1;
        let tag: &[u8] = match data.kind() {
            D::Nil => b"nil",
            D::Boolean(_) => b"bool",
            D::Integer(_) | D::Double(_) | D::Ratio { .. } => b"number",
            D::CompilerLiteral {
                kind: L::BigInteger,
                ..
            } => b"number",
            D::Character(_) => b"character",
            D::String(_) => b"string",
            D::Symbol(_) => b"symbol",
            D::Keyword(_) => b"keyword",
            D::Collection { kind, .. } => match kind {
                C::List | C::AnonymousFn => b"list",
                C::Vector => b"vector",
                C::Map => b"map",
                C::Set => b"set",
            },
            D::CompilerLiteral { kind, .. } => match kind {
                L::Regex => b"regex",
                L::Instant => b"instant",
                L::Uuid => b"uuid",
                L::JsArray => b"js-array",
                L::JsObject => b"js-object",
                L::Queue => b"queue",
                L::BigInteger => unreachable!(),
            },
        };
        let token = if provenance {
            self.next_token = self
                .next_token
                .checked_add(1)
                .ok_or_else(|| error("compiler provenance limit"))?;
            let id = self.next_token;
            self.borrowed.insert(
                id,
                Borrowed {
                    _live: crate::compile_stats::Live::new(
                        &crate::compile_stats::LIVE_BRIDGE_PAYLOADS,
                    ),
                    original: data.clone(),
                    canonical: None,
                    form: BridgeOccurrence::for_token(self.forms.get(&data.identity())),
                },
            );
            Some(id)
        } else {
            None
        };

        let mut fields = [value::js_undefined(); 8];
        let mut count = 3usize;
        fields[0] = str_latin1(heap, tag);
        fields[1] = match token {
            Some(id) if self.managed_tokens => token_val(heap, id),
            Some(id) => value::number(f64::from(id)),
            None => value::js_null(),
        };
        fields[2] = match data.metadata() {
            Some(meta) => self.encode_node_direct(
                heap,
                &meta,
                control,
                depth - 1,
                remaining,
                (provenance, false, sharing.as_deref_mut()),
            )?,
            None => value::js_null(),
        };
        if heap.fault != Fault::None {
            return Ok(value::js_undefined());
        }
        match data.kind() {
            D::Nil => {}
            D::Boolean(b) => {
                fields[count] = value::boolean(*b);
                count += 1;
            }
            D::Integer(v) => {
                fields[count] = value::number(*v as f64);
                count += 1;
            }
            D::Double(v) => {
                fields[count] = value::number(*v);
                count += 1;
            }
            D::Ratio {
                numerator,
                denominator,
            } => {
                fields[count] = value::number(*numerator as f64 / *denominator as f64);
                count += 1;
            }
            D::Character(ch) => {
                fields[count] = str_utf16(heap, &[*ch]);
                count += 1;
            }
            D::String(units) => {
                fields[count] = str_utf16(heap, units);
                count += 1;
            }
            D::Symbol(name) | D::Keyword(name) => {
                fields[count] = match name.namespace() {
                    Some(ns) => str_utf16(heap, ns),
                    None => value::js_null(),
                };
                fields[count + 1] = str_utf16(heap, name.name());
                count += 2;
            }
            D::Collection { children, .. } => {
                let arr = if children.len() <= 16 {
                    let mut buf = [value::js_undefined(); 16];
                    for (dst, child) in buf.iter_mut().zip(children.iter()) {
                        *dst = self.encode_node_direct(
                            heap,
                            child,
                            control,
                            depth - 1,
                            remaining,
                            (provenance, false, sharing.as_deref_mut()),
                        )?;
                        if heap.fault != Fault::None {
                            return Ok(value::js_undefined());
                        }
                    }
                    make_array(heap, &buf[..children.len()])
                } else {
                    let mut vals = ArenaVec::new();
                    for child in children.iter() {
                        let v = self.encode_node_direct(
                            heap,
                            child,
                            control,
                            depth - 1,
                            remaining,
                            (provenance, false, sharing.as_deref_mut()),
                        )?;
                        if heap.fault != Fault::None {
                            return Ok(value::js_undefined());
                        }
                        vals.push(v);
                    }
                    make_array(heap, &vals[..])
                };
                fields[count] = arr;
                count += 1;
            }
            D::CompilerLiteral {
                kind: L::BigInteger,
                payload,
            } => {
                let D::String(text) = payload.kind() else {
                    return Err(error("invalid Number payload"));
                };
                let value = String::from_utf16(text)
                    .ok()
                    .and_then(|s| s.parse::<f64>().ok())
                    .ok_or_else(|| error("invalid Number payload"))?;
                fields[count] = value::number(value);
                count += 1;
            }
            D::CompilerLiteral { payload, .. } => {
                fields[count] = self.encode_node_direct(
                    heap,
                    payload,
                    control,
                    depth - 1,
                    remaining,
                    (provenance, false, sharing.as_deref_mut()),
                )?;
                count += 1;
            }
        }
        if let Some(sharing) = sharing {
            let slot = if root {
                self.environments.insert_root(data)
            } else {
                None
            };
            let update = sharing.remember(data, ());
            if slot.is_some() || update.is_some() {
                fields[count] = value::js_null();
                fields[count + 1] = match slot {
                    Some(slot) => value::number(slot as f64),
                    None => value::js_null(),
                };
                count += 2;
                if let Some(index) = update {
                    fields[count] = value::number(index as f64);
                    count += 1;
                }
            }
        }
        if heap.fault != Fault::None {
            return Ok(value::js_undefined());
        }
        Ok(make_descriptor(heap, &fields[..count]))
    }

    pub(super) fn decode_bbp(
        &mut self,
        heap: &mut Heap,
        descriptor: Value,
        control: &ExecutionControl,
        limits: ConversionLimits,
        snapshot: bool,
    ) -> Result<Datum, EvalError> {
        control.poll()?;
        self.forms.clear();
        let mut scratch = Vec::new();
        let mut ns_scratch = Vec::new();
        if heap.direct_export_valid && value::is_null(descriptor) {
            heap.direct_export_valid = false;
            let res = if heap.direct_export_plan.items.is_empty() {
                Err(error("invalid direct export plan"))
            } else {
                self.decode_export_plan_item(
                    heap,
                    0,
                    control,
                    limits.depth,
                    &mut limits.nodes.clone(),
                    snapshot,
                    &mut scratch,
                    &mut ns_scratch,
                )
                .map(|(value, _)| value)
            };
            heap.direct_export_plan.items.clear();
            return res;
        }
        self.decode_bbp_node(
            heap,
            descriptor,
            control,
            limits.depth,
            &mut limits.nodes.clone(),
            snapshot,
            &mut scratch,
            &mut ns_scratch,
        )
        .map(|(value, _)| value)
    }

    #[allow(clippy::too_many_arguments)]
    fn decode_export_plan_item(
        &mut self,
        heap: &Heap,
        idx: usize,
        control: &ExecutionControl,
        depth: usize,
        remaining: &mut usize,
        snapshot: bool,
        scratch: &mut Vec<u16>,
        ns_scratch: &mut Vec<u16>,
    ) -> Result<(Datum, Datum), EvalError> {
        if (*remaining & 63) == 0 {
            control.poll()?;
        }
        if depth == 0 || *remaining == 0 {
            control.invalidate();
            return Err(error("compiler output conversion limit"));
        }
        *remaining -= 1;

        let items = &heap.direct_export_plan.items[..];
        let row = items[idx];
        let keys = &heap.intrinsic_keys;

        // Fast path: verified unchanged interned leaf (string / unqualified symbol / keyword).
        if row.metadata < 0
            && self.managed_tokens
            && value::is_symbol(row.token)
            && let Some(id) = {
                let o = source_vm::symbol_node(row.token);
                if o >= 0 {
                    let token = source_vm::node(heap, o);
                    if token.function != 0 && value::is_string(token.namespace_value) {
                        if token.length == 3u32
                            && row.tag == keys.descriptors.string_tag
                            && value::is_string(row.a)
                            && source_vm::same_text(heap, row.a, token.namespace_value)
                        {
                            Some(token.function)
                        } else if ((token.length == 4u32 && row.tag == keys.symbol)
                            || (token.length == 5u32 && row.tag == keys.keyword))
                            && value::is_null(row.a)
                            && value::is_string(row.b)
                            && source_vm::same_text(heap, row.b, token.namespace_value)
                        {
                            Some(token.function)
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
        {
            let borrowed = self
                .borrowed
                .get_mut(&id)
                .filter(|b| {
                    b.original.metadata().is_none()
                        && match b.original.kind() {
                            D::String(_) => true,
                            D::Symbol(n) | D::Keyword(n) => n.namespace().is_none(),
                            _ => false,
                        }
                })
                .ok_or_else(|| error("invalid compiler provenance"))?;
            let original = borrowed.original.clone();
            if snapshot {
                borrowed.canonical = Some(original.clone());
            } else if borrowed
                .canonical
                .as_ref()
                .is_some_and(|c| crate::form_bridge::exact(c, &original))
            {
                borrowed.form.restore(&mut self.forms);
            } else {
                let fresh = Datum::new(original.kind().clone());
                return Ok((fresh.clone(), fresh));
            }
            return Ok((original.clone(), original));
        }

        // Fast path for snapshots of collections without metadata.
        if snapshot && row.metadata < 0 && row.count >= 0 {
            let kind = if row.tag == keys.descriptors.list {
                C::List
            } else if row.tag == keys.descriptors.vector {
                C::Vector
            } else if row.tag == keys.descriptors.map {
                C::Map
            } else {
                return Err(error("unknown compiler output descriptor"));
            };
            let clen = row.count as usize;
            let cstart = row.start as usize;
            let id = read_provenance_token(heap, row.token)?.unwrap_or(0);
            let original = if id != 0 {
                self.borrowed.get(&id).map(|b| b.original.clone())
            } else {
                None
            };
            let prior = original.as_ref().and_then(|d| match d.kind() {
                D::Collection { kind: k, children }
                    if *k == kind && children.len() == clen && d.metadata().is_none() =>
                {
                    Some(children.as_ref())
                }
                _ => None,
            });
            let mut changed = prior.is_none().then(|| Vec::with_capacity(clen));
            for i in 0..clen {
                let (_, child) = self.decode_export_plan_item(
                    heap,
                    cstart + i,
                    control,
                    depth - 1,
                    remaining,
                    true,
                    scratch,
                    ns_scratch,
                )?;
                if let Some(children) = &mut changed {
                    children.push(child);
                } else if let Some(prior) = prior
                    && prior[i].identity() != child.identity()
                {
                    let mut children = Vec::with_capacity(clen);
                    children.extend_from_slice(&prior[..i]);
                    children.push(child);
                    changed = Some(children);
                }
            }
            if kind == C::Map && !clen.is_multiple_of(2) {
                return Err(error("odd map descriptor"));
            }
            let canonical = match changed {
                None => original.unwrap(),
                Some(children) => Datum::new(D::Collection {
                    kind,
                    children: children.into(),
                }),
            };
            return self.finish_snapshot(id, canonical);
        }

        let (metadata, canonical_metadata) = if row.metadata < 0 {
            (None, None)
        } else {
            let (value, canonical) = self.decode_export_plan_item(
                heap,
                row.metadata as usize,
                control,
                depth - 1,
                remaining,
                snapshot,
                scratch,
                ns_scratch,
            )?;
            (Some(value), Some(canonical))
        };

        let mut restored = None;
        let canonical_kind = if row.count >= 0 {
            let kind = if row.tag == keys.descriptors.list {
                C::List
            } else if row.tag == keys.descriptors.vector {
                C::Vector
            } else if row.tag == keys.descriptors.map {
                C::Map
            } else {
                return Err(error("unknown compiler output descriptor"));
            };
            let clen = row.count as usize;
            let cstart = row.start as usize;
            let mut values: Option<Vec<Datum>> = None;
            let mut canonical = Vec::with_capacity(clen);
            for i in 0..clen {
                let (value, canon) = self.decode_export_plan_item(
                    heap,
                    cstart + i,
                    control,
                    depth - 1,
                    remaining,
                    snapshot,
                    scratch,
                    ns_scratch,
                )?;
                if values.is_none() && value.identity() != canon.identity() {
                    let mut prior = Vec::with_capacity(clen);
                    prior.extend_from_slice(&canonical);
                    values = Some(prior);
                }
                if let Some(values) = &mut values {
                    values.push(value);
                }
                canonical.push(canon);
            }
            if kind == C::Map && !clen.is_multiple_of(2) {
                return Err(error("odd map descriptor"));
            }
            restored = values.map(|values| D::Collection {
                kind,
                children: values.into(),
            });
            D::Collection {
                kind,
                children: canonical.into(),
            }
        } else if row.tag == keys.symbol || row.tag == keys.keyword {
            let namespace = if value::is_null(row.a) || value::is_undefined(row.a) {
                None
            } else {
                Some(read_str_utf16_into(heap, row.a, ns_scratch)?)
            };
            let name_units = read_str_utf16_into(heap, row.b, scratch)?;
            let name = crate::compiler_data::Name::from_utf16(namespace, name_units);
            if row.tag == keys.symbol {
                D::Symbol(name)
            } else {
                D::Keyword(name)
            }
        } else if row.tag == keys.descriptors.string_tag {
            D::String(read_str_arc_utf16(heap, row.a)?)
        } else if row.tag == keys.descriptors.nil {
            D::Nil
        } else if row.tag == keys.descriptors.boolean_tag {
            if !value::is_bool(row.a) {
                return Err(error("invalid bool descriptor"));
            }
            D::Boolean(value::flag(row.a))
        } else if row.tag == keys.descriptors.number_tag {
            if !value::is_number(row.a) {
                return Err(error("Expected compiler Number"));
            }
            D::Double(value::num(row.a))
        } else {
            return Err(error("unknown compiler output descriptor"));
        };

        let mut canonical = Datum::new(canonical_kind);
        if let Some(canon) = canonical_metadata {
            if restored.is_none()
                && metadata
                    .as_ref()
                    .is_some_and(|m| m.identity() != canon.identity())
            {
                restored = Some(canonical.kind().clone());
            }
            canonical = canonical.with_metadata(canon);
        }
        let mut value = if let Some(kind) = restored {
            let value = Datum::new(kind);
            match metadata {
                Some(m) => value.with_metadata(m),
                None => value,
            }
        } else {
            canonical.clone()
        };

        if let Some(id) = read_provenance_token(heap, row.token)? {
            let borrowed = self
                .borrowed
                .get_mut(&id)
                .ok_or_else(|| error("invalid compiler provenance"))?;
            if snapshot {
                borrowed.canonical = Some(canonical.clone());
            } else if borrowed
                .canonical
                .as_ref()
                .is_some_and(|c| crate::form_bridge::exact(c, &canonical))
            {
                value = borrowed.original.clone();
                borrowed.form.restore(&mut self.forms);
            }
        }
        Ok((value, canonical))
    }

    #[allow(clippy::too_many_arguments)]
    fn decode_bbp_node(
        &mut self,
        heap: &mut Heap,
        descriptor: Value,
        control: &ExecutionControl,
        depth: usize,
        remaining: &mut usize,
        snapshot: bool,
        scratch: &mut Vec<u16>,
        ns_scratch: &mut Vec<u16>,
    ) -> Result<(Datum, Datum), EvalError> {
        if (*remaining & 63) == 0 {
            control.poll()?;
        }
        if depth == 0 || *remaining == 0 {
            control.invalidate();
            return Err(error("compiler output conversion limit"));
        }
        *remaining -= 1;

        let Some((len, count, start, dense)) = array_meta(heap, descriptor) else {
            return Err(error("invalid descriptor tag"));
        };

        // Fast path: verified unchanged interned leaf (string / unqualified symbol / keyword).
        if dense
            && len == 5
            && count >= 5
            && self.managed_tokens
            && let Some(id) = check_leaf_reference(heap, start)
        {
            let borrowed = self
                .borrowed
                .get_mut(&id)
                .filter(|b| {
                    b.original.metadata().is_none()
                        && match b.original.kind() {
                            D::String(_) => true,
                            D::Symbol(n) | D::Keyword(n) => n.namespace().is_none(),
                            _ => false,
                        }
                })
                .ok_or_else(|| error("invalid compiler provenance"))?;
            let original = borrowed.original.clone();
            if snapshot {
                borrowed.canonical = Some(original.clone());
            } else if borrowed
                .canonical
                .as_ref()
                .is_some_and(|c| crate::form_bridge::exact(c, &original))
            {
                borrowed.form.restore(&mut self.forms);
            } else {
                let fresh = Datum::new(original.kind().clone());
                return Ok((fresh.clone(), fresh));
            }
            return Ok((original.clone(), original));
        }

        let tag_val = array_elem(heap, descriptor, len, count, start, dense, 0)?;
        let tok_val = array_elem(heap, descriptor, len, count, start, dense, 1)?;
        let meta_val = array_elem(heap, descriptor, len, count, start, dense, 2)?;
        let a_val = array_elem(heap, descriptor, len, count, start, dense, 3)?;
        let b_val = array_elem(heap, descriptor, len, count, start, dense, 4)?;

        let mut tag_buf = [0u8; 16];
        let tag_len = read_tag_ascii(heap, tag_val, &mut tag_buf)?;
        let tag = std::str::from_utf8(&tag_buf[..tag_len]).unwrap();

        // Fast path for snapshots of collections without metadata (mirrors `snapshot_collection`):
        // reuses the original `Datum` when all children are unchanged.
        if snapshot
            && (value::is_null(meta_val) || value::is_undefined(meta_val))
            && matches!(tag, "list" | "vector" | "map" | "set")
        {
            let kind = match tag {
                "list" => C::List,
                "vector" => C::Vector,
                "map" => C::Map,
                _ => C::Set,
            };
            let Some((clen, ccount, cstart, cdense)) = array_meta(heap, a_val) else {
                return Err(error("Expected compiler descriptor array"));
            };
            let id = read_provenance_token(heap, tok_val)?.unwrap_or(0);
            let original = if id != 0 {
                self.borrowed.get(&id).map(|b| b.original.clone())
            } else {
                None
            };
            let prior = original.as_ref().and_then(|d| match d.kind() {
                D::Collection { kind: k, children }
                    if *k == kind
                        && children.len() == clen as usize
                        && d.metadata().is_none() =>
                {
                    Some(children.as_ref())
                }
                _ => None,
            });
            let mut changed = prior.is_none().then(|| Vec::with_capacity(clen as usize));
            for i in 0..clen {
                let item = array_elem(heap, a_val, clen, ccount, cstart, cdense, i)?;
                let (_, child) = self.decode_bbp_node(
                    heap,
                    item,
                    control,
                    depth - 1,
                    remaining,
                    true,
                    scratch,
                    ns_scratch,
                )?;
                if let Some(children) = &mut changed {
                    children.push(child);
                } else if let Some(prior) = prior
                    && prior[i as usize].identity() != child.identity()
                {
                    let mut children = Vec::with_capacity(clen as usize);
                    children.extend_from_slice(&prior[..i as usize]);
                    children.push(child);
                    changed = Some(children);
                }
            }
            if kind == C::Map && !clen.is_multiple_of(2) {
                return Err(error("odd map descriptor"));
            }
            let canonical = match changed {
                None => original.unwrap(),
                Some(children) => Datum::new(D::Collection {
                    kind,
                    children: children.into(),
                }),
            };
            return self.finish_snapshot(id, canonical);
        }

        let (metadata, canonical_metadata) =
            if value::is_null(meta_val) || value::is_undefined(meta_val) {
                (None, None)
            } else {
                let (value, canonical) = self.decode_bbp_node(
                    heap,
                    meta_val,
                    control,
                    depth - 1,
                    remaining,
                    snapshot,
                    scratch,
                    ns_scratch,
                )?;
                (Some(value), Some(canonical))
            };

        let mut restored = None;
        let canonical_kind = match tag {
            "list" | "vector" | "map" | "set" => {
                let Some((clen, ccount, cstart, cdense)) = array_meta(heap, a_val) else {
                    return Err(error("Expected compiler descriptor array"));
                };
                let mut values: Option<Vec<Datum>> = None;
                let mut canonical = Vec::with_capacity(clen as usize);
                for i in 0..clen {
                    let child = array_elem(heap, a_val, clen, ccount, cstart, cdense, i)?;
                    let (value, canon) = self.decode_bbp_node(
                        heap,
                        child,
                        control,
                        depth - 1,
                        remaining,
                        snapshot,
                        scratch,
                        ns_scratch,
                    )?;
                    if values.is_none() && value.identity() != canon.identity() {
                        let mut prior = Vec::with_capacity(clen as usize);
                        prior.extend_from_slice(&canonical);
                        values = Some(prior);
                    }
                    if let Some(values) = &mut values {
                        values.push(value);
                    }
                    canonical.push(canon);
                }
                let kind = match tag {
                    "list" => C::List,
                    "vector" => C::Vector,
                    "map" => C::Map,
                    _ => C::Set,
                };
                if kind == C::Map && !clen.is_multiple_of(2) {
                    return Err(error("odd map descriptor"));
                }
                restored = values.map(|values| D::Collection {
                    kind,
                    children: values.into(),
                });
                D::Collection {
                    kind,
                    children: canonical.into(),
                }
            }
            "regex" | "instant" | "uuid" | "js-array" | "js-object" | "queue" => {
                let (payload, canonical) = self.decode_bbp_node(
                    heap,
                    a_val,
                    control,
                    depth - 1,
                    remaining,
                    snapshot,
                    scratch,
                    ns_scratch,
                )?;
                let kind = match tag {
                    "regex" => L::Regex,
                    "instant" => L::Instant,
                    "uuid" => L::Uuid,
                    "js-array" => L::JsArray,
                    "js-object" => L::JsObject,
                    _ => L::Queue,
                };
                if kind == L::Uuid {
                    let D::String(text) = canonical.kind() else {
                        return Err(error("invalid UUID payload"));
                    };
                    if String::from_utf16(text)
                        .ok()
                        .and_then(|s| crate::reader_literals::uuid(&s))
                        .is_none()
                    {
                        return Err(error("unsupported invalid UUID at $.payload"));
                    }
                }
                if canonical.identity() != payload.identity() {
                    restored = Some(D::CompilerLiteral { kind, payload });
                }
                D::CompilerLiteral {
                    kind,
                    payload: canonical,
                }
            }
            "nil" => D::Nil,
            "bool" => {
                if !value::is_bool(a_val) {
                    return Err(error("invalid bool descriptor"));
                }
                D::Boolean(value::flag(a_val))
            }
            "number" => {
                if !value::is_number(a_val) {
                    return Err(error("Expected compiler Number"));
                }
                D::Double(value::num(a_val))
            }
            "string" | "character" => D::String(read_str_arc_utf16(heap, a_val)?),
            "symbol" | "keyword" => {
                let namespace = if value::is_null(a_val) || value::is_undefined(a_val) {
                    None
                } else {
                    Some(read_str_utf16_into(heap, a_val, ns_scratch)?)
                };
                let name_units = read_str_utf16_into(heap, b_val, scratch)?;
                let name = crate::compiler_data::Name::from_utf16(namespace, name_units);
                if tag == "symbol" {
                    D::Symbol(name)
                } else {
                    D::Keyword(name)
                }
            }
            _ => return Err(error("unknown compiler output descriptor")),
        };

        let mut canonical = Datum::new(canonical_kind);
        if let Some(canon) = canonical_metadata {
            if restored.is_none()
                && metadata
                    .as_ref()
                    .is_some_and(|m| m.identity() != canon.identity())
            {
                restored = Some(canonical.kind().clone());
            }
            canonical = canonical.with_metadata(canon);
        }
        let mut value = if let Some(kind) = restored {
            let value = Datum::new(kind);
            match metadata {
                Some(m) => value.with_metadata(m),
                None => value,
            }
        } else {
            canonical.clone()
        };

        if let Some(id) = read_provenance_token(heap, tok_val)? {
            let borrowed = self
                .borrowed
                .get_mut(&id)
                .ok_or_else(|| error("invalid compiler provenance"))?;
            if snapshot {
                borrowed.canonical = Some(canonical.clone());
            } else if borrowed
                .canonical
                .as_ref()
                .is_some_and(|c| crate::form_bridge::exact(c, &canonical))
            {
                value = borrowed.original.clone();
                borrowed.form.restore(&mut self.forms);
            }
        }
        Ok((value, canonical))
    }

    pub(super) fn decode_bbp_array_elem(
        heap: &mut Heap,
        arr: Value,
        index: u32,
    ) -> Result<Value, EvalError> {
        let Some((len, count, start, dense)) = array_meta(heap, arr) else {
            return Err(error("Expected compiler descriptor array"));
        };
        array_elem(heap, arr, len, count, start, dense, index)
    }

    pub(super) fn decode_bbp_array_len(heap: &Heap, arr: Value) -> Result<u32, EvalError> {
        let Some((len, _, _, _)) = array_meta(heap, arr) else {
            return Err(error("Expected compiler descriptor array"));
        };
        Ok(len)
    }
}
