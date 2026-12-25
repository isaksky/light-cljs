// Emitted from crates/big-boy-pants-js/src/snapshot.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum Error {
    None,
    Boundary,
    Version,
    Allocator,
    Identity,
    Length,
    Link,
    Code,
    Unsupported,
    Bytes,
    Work,
    Destination,
}
unsafe impl bbp_rt::Pod for Error {}
impl bbp_rt::GooseDisplay for Error {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            Error::None => b"Error.None",
            Error::Boundary => b"Error.Boundary",
            Error::Version => b"Error.Version",
            Error::Allocator => b"Error.Allocator",
            Error::Identity => b"Error.Identity",
            Error::Length => b"Error.Length",
            Error::Link => b"Error.Link",
            Error::Code => b"Error.Code",
            Error::Unsupported => b"Error.Unsupported",
            Error::Bytes => b"Error.Bytes",
            Error::Work => b"Error.Work",
            Error::Destination => b"Error.Destination",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Binding {
    pub id: i64,
    pub generation: i64,
    pub value: crate::value::Value,
}
unsafe impl bbp_rt::Pod for Binding {}
impl Default for Binding {
    fn default() -> Self {
        Self {
            id: 0i64,
            generation: 0i64,
            value: crate::value::Value::default(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Header {
    pub version: i64,
    pub allocator: i64,
    pub base: i64,
    pub checkpoint: i64,
    pub ends: [i64; 28],
    pub extras: i64,
    pub buffer_end: i64,
    pub limits: crate::source_vm::Limits,
    pub work: i64,
    pub global: crate::value::Value,
    pub call_method: crate::value::Value,
    pub boot: i64,
    pub initializers: i64,
    pub producers: i64,
    pub property_rows: i64,
    pub registry: crate::value::Value,
    pub random: u64,
}
unsafe impl bbp_rt::Pod for Header {}
impl Default for Header {
    fn default() -> Self {
        Self {
            version: ((VERSION) as i64),
            allocator: 1i64,
            base: 0i64,
            checkpoint: 1i64,
            ends: [0i64; 28i64 as usize],
            extras: 0i64,
            buffer_end: 0i64,
            limits: crate::source_vm::Limits { nodes: 100000i64, values: 1048576i64, units: 1048576i64, properties: 1048576i64, work: 10000000i64, steps: 1000000i64, frames: 10000i64, stack: 1048576i64, shapes: 1048576i64, conts: 1048576i64, code: 16777216i64, buffer_bytes: 67108864i64, },
            work: 0i64,
            global: crate::value::js_undefined(),
            call_method: crate::value::js_undefined(),
            boot: 0i64,
            initializers: 0i64,
            producers: 0i64,
            property_rows: 0i64,
            registry: crate::value::js_null(),
            random: 0u64,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Snapshot {
    pub header: Header,
    pub code_bytes: bbp_rt::ArenaVec<u8>,
    pub functions: bbp_rt::ArenaVec<crate::source_vm::Function>,
    pub code_constants: bbp_rt::ArenaVec<crate::value::Value>,
    pub children: bbp_rt::ArenaVec<u32>,
    pub ops: bbp_rt::ArenaVec<crate::source_vm::Op>,
    pub code_units: bbp_rt::ArenaVec<u16>,
    pub code_strings: bbp_rt::ArenaVec<crate::source_vm::Str>,
    pub extras: bbp_rt::ArenaVec<crate::source_vm::NodeExtra>,
    pub nodes: bbp_rt::ArenaVec<crate::source_vm::Node>,
    pub values: bbp_rt::ArenaVec<crate::value::Value>,
    pub properties: bbp_rt::ArenaVec<crate::source_vm::Property>,
    pub units: bbp_rt::ArenaVec<u16>,
    pub strings: bbp_rt::ArenaVec<crate::source_vm::Str>,
    pub constants: bbp_rt::ArenaVec<crate::value::Value>,
    pub bytes: bbp_rt::ArenaVec<u8>,
    pub sources: bbp_rt::ArenaVec<crate::source_vm::SourceRange>,
    pub locations: bbp_rt::ArenaVec<crate::source_vm::Location>,
    pub bindings: bbp_rt::ArenaVec<Binding>,
    pub latin1: bbp_rt::ArenaVec<u8>,
    pub shapes: bbp_rt::ArenaVec<crate::source_vm::Shape>,
    pub accessors: bbp_rt::ArenaVec<crate::source_vm::Pair>,
    pub keys: bbp_rt::ArenaVec<crate::source_vm::KeySlot>,
    pub conts: bbp_rt::ArenaVec<crate::continuations::Cont>,
    pub sites: bbp_rt::ArenaVec<crate::source_vm::Site>,
    pub site_sources: bbp_rt::ArenaVec<crate::source_vm::SiteSource>,
    pub site_records: bbp_rt::ArenaVec<u8>,
    pub patterns: bbp_rt::ArenaVec<crate::program::Pattern>,
    pub pattern_ops: bbp_rt::ArenaVec<crate::program::PatternOp>,
    pub buffer_data: bbp_rt::ArenaVec<u8>,
}
impl Default for Snapshot {
    fn default() -> Self {
        Self {
            header: Header { version: ((VERSION) as i64), allocator: 1i64, base: 0i64, checkpoint: 1i64, ends: [0i64; 28i64 as usize], extras: 0i64, buffer_end: 0i64, limits: crate::source_vm::Limits { nodes: 100000i64, values: 1048576i64, units: 1048576i64, properties: 1048576i64, work: 10000000i64, steps: 1000000i64, frames: 10000i64, stack: 1048576i64, shapes: 1048576i64, conts: 1048576i64, code: 16777216i64, buffer_bytes: 67108864i64, }, work: 0i64, global: crate::value::js_undefined(), call_method: crate::value::js_undefined(), boot: 0i64, initializers: 0i64, producers: 0i64, property_rows: 0i64, registry: crate::value::js_null(), random: 0u64, },
            code_bytes: bbp_rt::ArenaVec::new(),
            functions: bbp_rt::ArenaVec::new(),
            code_constants: bbp_rt::ArenaVec::new(),
            children: bbp_rt::ArenaVec::new(),
            ops: bbp_rt::ArenaVec::new(),
            code_units: bbp_rt::ArenaVec::new(),
            code_strings: bbp_rt::ArenaVec::new(),
            extras: bbp_rt::ArenaVec::new(),
            nodes: bbp_rt::ArenaVec::new(),
            values: bbp_rt::ArenaVec::new(),
            properties: bbp_rt::ArenaVec::new(),
            units: bbp_rt::ArenaVec::new(),
            strings: bbp_rt::ArenaVec::new(),
            constants: bbp_rt::ArenaVec::new(),
            bytes: bbp_rt::ArenaVec::new(),
            sources: bbp_rt::ArenaVec::new(),
            locations: bbp_rt::ArenaVec::new(),
            bindings: bbp_rt::ArenaVec::new(),
            latin1: bbp_rt::ArenaVec::new(),
            shapes: bbp_rt::ArenaVec::new(),
            accessors: bbp_rt::ArenaVec::new(),
            keys: bbp_rt::ArenaVec::new(),
            conts: bbp_rt::ArenaVec::new(),
            sites: bbp_rt::ArenaVec::new(),
            site_sources: bbp_rt::ArenaVec::new(),
            site_records: bbp_rt::ArenaVec::new(),
            patterns: bbp_rt::ArenaVec::new(),
            pattern_ops: bbp_rt::ArenaVec::new(),
            buffer_data: bbp_rt::ArenaVec::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct ArrayImage<'a> {
    pub omitted: i64,
    pub fills: &'a [crate::source_vm::ArrayFill],
    pub filled: &'a [crate::value::Value],
}
impl<'a> Default for ArrayImage<'a> {
    fn default() -> Self {
        Self {
            omitted: 0i64,
            fills: &[],
            filled: &[],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct View<'a> {
    pub arrays: ArrayImage<'a>,
    pub header: Header,
    pub code_bytes: &'a [u8],
    pub functions: &'a [crate::source_vm::Function],
    pub code_constants: &'a [crate::value::Value],
    pub children: &'a [u32],
    pub ops: &'a [crate::source_vm::Op],
    pub code_units: &'a [u16],
    pub code_strings: &'a [crate::source_vm::Str],
    pub extras: &'a [crate::source_vm::NodeExtra],
    pub nodes: &'a [crate::source_vm::Node],
    pub values: &'a [crate::value::Value],
    pub properties: &'a [crate::source_vm::Property],
    pub units: &'a [u16],
    pub strings: &'a [crate::source_vm::Str],
    pub constants: &'a [crate::value::Value],
    pub bytes: &'a [u8],
    pub sources: &'a [crate::source_vm::SourceRange],
    pub locations: &'a [crate::source_vm::Location],
    pub bindings: &'a [Binding],
    pub latin1: &'a [u8],
    pub shapes: &'a [crate::source_vm::Shape],
    pub accessors: &'a [crate::source_vm::Pair],
    pub keys: &'a [crate::source_vm::KeySlot],
    pub conts: &'a [crate::continuations::Cont],
    pub sites: &'a [crate::source_vm::Site],
    pub site_sources: &'a [crate::source_vm::SiteSource],
    pub site_records: &'a [u8],
    pub patterns: &'a [crate::program::Pattern],
    pub pattern_ops: &'a [crate::program::PatternOp],
    pub buffer_data: &'a [u8],
}
impl<'a> Default for View<'a> {
    fn default() -> Self {
        Self {
            arrays: ArrayImage { omitted: 0i64, fills: &[], filled: &[], },
            header: Header::default(),
            code_bytes: &[],
            functions: &[],
            code_constants: &[],
            children: &[],
            ops: &[],
            code_units: &[],
            code_strings: &[],
            extras: &[],
            nodes: &[],
            values: &[],
            properties: &[],
            units: &[],
            strings: &[],
            constants: &[],
            bytes: &[],
            sources: &[],
            locations: &[],
            bindings: &[],
            latin1: &[],
            shapes: &[],
            accessors: &[],
            keys: &[],
            conts: &[],
            sites: &[],
            site_sources: &[],
            site_records: &[],
            patterns: &[],
            pattern_ops: &[],
            buffer_data: &[],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Control {
    pub bytes: i64,
    pub work: i64,
    pub visited: i64,
    pub error: Error,
    pub snapshot_bytes: i64,
    pub copied_bytes: i64,
    pub validation_peak: i64,
    pub capture_ns: i64,
    pub restore_ns: i64,
}
unsafe impl bbp_rt::Pod for Control {}
impl Default for Control {
    fn default() -> Self {
        Self {
            bytes: 67108864i64,
            work: 10000000i64,
            visited: 0i64,
            error: Error::None,
            snapshot_bytes: 0i64,
            copied_bytes: 0i64,
            validation_peak: 0i64,
            capture_ns: 0i64,
            restore_ns: 0i64,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Delta {
    pub image: i64,
    pub above: Snapshot,
    pub node_rows: bbp_rt::ArenaVec<u32>,
    pub nodes: bbp_rt::ArenaVec<crate::source_vm::Node>,
    pub value_rows: bbp_rt::ArenaVec<u32>,
    pub values: bbp_rt::ArenaVec<crate::value::Value>,
    pub property_rows: bbp_rt::ArenaVec<u32>,
    pub properties: bbp_rt::ArenaVec<crate::source_vm::Property>,
    pub shape_rows: bbp_rt::ArenaVec<u32>,
    pub shapes: bbp_rt::ArenaVec<crate::source_vm::Shape>,
    pub key_rows: bbp_rt::ArenaVec<u32>,
    pub keys: bbp_rt::ArenaVec<crate::source_vm::KeySlot>,
}
impl Default for Delta {
    fn default() -> Self {
        Self {
            image: 0i64,
            above: Snapshot { header: Header { version: ((VERSION) as i64), allocator: 1i64, base: 0i64, checkpoint: 1i64, ends: [0i64; 28i64 as usize], extras: 0i64, buffer_end: 0i64, limits: crate::source_vm::Limits { nodes: 100000i64, values: 1048576i64, units: 1048576i64, properties: 1048576i64, work: 10000000i64, steps: 1000000i64, frames: 10000i64, stack: 1048576i64, shapes: 1048576i64, conts: 1048576i64, code: 16777216i64, buffer_bytes: 67108864i64, }, work: 0i64, global: crate::value::js_undefined(), call_method: crate::value::js_undefined(), boot: 0i64, initializers: 0i64, producers: 0i64, property_rows: 0i64, registry: crate::value::js_null(), random: 0u64, }, code_bytes: bbp_rt::ArenaVec::new(), functions: bbp_rt::ArenaVec::new(), code_constants: bbp_rt::ArenaVec::new(), children: bbp_rt::ArenaVec::new(), ops: bbp_rt::ArenaVec::new(), code_units: bbp_rt::ArenaVec::new(), code_strings: bbp_rt::ArenaVec::new(), extras: bbp_rt::ArenaVec::new(), nodes: bbp_rt::ArenaVec::new(), values: bbp_rt::ArenaVec::new(), properties: bbp_rt::ArenaVec::new(), units: bbp_rt::ArenaVec::new(), strings: bbp_rt::ArenaVec::new(), constants: bbp_rt::ArenaVec::new(), bytes: bbp_rt::ArenaVec::new(), sources: bbp_rt::ArenaVec::new(), locations: bbp_rt::ArenaVec::new(), bindings: bbp_rt::ArenaVec::new(), latin1: bbp_rt::ArenaVec::new(), shapes: bbp_rt::ArenaVec::new(), accessors: bbp_rt::ArenaVec::new(), keys: bbp_rt::ArenaVec::new(), conts: bbp_rt::ArenaVec::new(), sites: bbp_rt::ArenaVec::new(), site_sources: bbp_rt::ArenaVec::new(), site_records: bbp_rt::ArenaVec::new(), patterns: bbp_rt::ArenaVec::new(), pattern_ops: bbp_rt::ArenaVec::new(), buffer_data: bbp_rt::ArenaVec::new(), },
            node_rows: bbp_rt::ArenaVec::new(),
            nodes: bbp_rt::ArenaVec::new(),
            value_rows: bbp_rt::ArenaVec::new(),
            values: bbp_rt::ArenaVec::new(),
            property_rows: bbp_rt::ArenaVec::new(),
            properties: bbp_rt::ArenaVec::new(),
            shape_rows: bbp_rt::ArenaVec::new(),
            shapes: bbp_rt::ArenaVec::new(),
            key_rows: bbp_rt::ArenaVec::new(),
            keys: bbp_rt::ArenaVec::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Resources {
    pub limit: i64,
    pub workers: i64,
    pub active: i64,
    pub retained: i64,
    pub peak: i64,
}
unsafe impl bbp_rt::Pod for Resources {}
impl Default for Resources {
    fn default() -> Self {
        Self {
            limit: 268435456i64,
            workers: 2i64,
            active: 0i64,
            retained: 0i64,
            peak: 0i64,
        }
    }
}

pub const VERSION: i64 = 20i64;
pub const no_fills: [crate::source_vm::ArrayFill; 0] = [];

#[inline(always)]
pub fn has_values(n: &crate::source_vm::Node) -> bool {
    let mut kind: i8 = n.kind;
    return ((((((((((((crate::source_vm::indexed(n) || (kind == 1i8)) || (kind == 2i8)) || ((kind >= 5i8) && (kind <= 8i8))) || (kind == 12i8)) || (kind == 14i8)) || (kind == 15i8)) || (kind == 25i8)) || (kind == 26i8)) || (kind == 31i8)) || (kind == 32i8)) || (kind == 33i8)) || (kind == 35i8));
}

pub fn shaped(n: &crate::source_vm::Node) -> bool {
    return (named(((n.kind) as i64)) && !(crate::source_vm::initialized(n)));
}

pub const fn named(kind: i64) -> bool {
    return (((((((((((((((kind >= 0i64) && (kind <= 2i64)) || (kind == 14i64)) || (kind == 4i64)) || (kind == 13i64)) || (kind == 20i64)) || (kind == 21i64)) || (kind == 22i64)) || (kind == 23i64)) || (kind == 34i64)) || (kind == 35i64)) || (kind == 36i64)) || (kind == 25i64)) || (kind == 37i64)) || (kind == 38i64));
}

pub fn record_run(n: &crate::source_vm::Node) -> bool {
    return ((dictionary(n) || (n.kind == 16i8)) || (n.kind == 29i8));
}

pub fn dictionary(n: &crate::source_vm::Node) -> bool {
    return (named(((n.kind) as i64)) && crate::source_vm::initialized(n));
}

pub fn poll(c: &mut Control, n: i64) -> bool {
    if (c.error != Error::None) {
        return false;
    }
    if ((n < 0i64) || (n > (c.work).wrapping_sub(c.visited))) {
        return { let _a0 = Error::Work; reject(c, _a0) };
    }
    c.visited = (c.visited).wrapping_add(n);
    return true;
}

pub fn reject(c: &mut Control, mut error: Error) -> bool {
    if (c.error == Error::None) {
        c.error = error;
    }
    return false;
}

pub fn validate__Snapshot(s: &Snapshot, c: &mut Control, cold: &[u32], application: bool, prefix: &[crate::source_vm::Ins], base_nodes: i64, base_values: i64) -> bool {
    if !(poll(c, 1i64)) {
        return false;
    }
    if (s.header.version != 20i64) {
        return { let _a0 = Error::Version; reject(c, _a0) };
    }
    if (s.header.allocator != 1i64) {
        return { let _a1 = Error::Allocator; reject(c, _a1) };
    }
    if (((((s.header.base <= 0i64) || (s.header.base > 2147483647i64)) || (s.header.checkpoint <= 0i64)) || (s.header.checkpoint > 2147483647i64)) || (s.header.checkpoint == s.header.base)) {
        return { let _a2 = Error::Identity; reject(c, _a2) };
    }
    let mut lengths: [i64; 28] = ends__Snapshot(s);
    lengths[(4i64) as usize] = (lengths[(4i64) as usize]).wrapping_add(((prefix).len() as i64));
    if (((&(lengths)[..] != &(s.header.ends)[..]) || (s.header.extras != ((s.extras).len() as i64))) || (((s.extras).len() as i64) > ((s.nodes).len() as i64))) {
        return { let _a3 = Error::Length; reject(c, _a3) };
    }
    for &n in (lengths)[..].iter() {
        if ((n < 0i64) || (n > 8388608i64)) {
            return { let _a4 = Error::Length; reject(c, _a4) };
        }
    }
    let mut arrays: ArrayImage<'_> = array_image__cref_Snapshot(s);
    if (((((arrays.omitted < 0i64) || (arrays.omitted > (8388608i64).wrapping_sub(((s.values).len() as i64)))) || (((arrays.fills).len() as i64) > ((s.nodes).len() as i64))) || (((arrays.filled).len() as i64) > (((s.values).len() as i64)).wrapping_add(arrays.omitted))) || (!(application) && (arrays.omitted != 0i64))) {
        return { let _a5 = Error::Length; reject(c, _a5) };
    }
    let mut omitted: i64 = 0i64;
    let mut fill_count: i64 = 0i64;
    c.snapshot_bytes = footprint__Snapshot(s);
    if (c.snapshot_bytes > c.bytes) {
        return { let _a6 = Error::Bytes; reject(c, _a6) };
    }
    if !({ let _a7 = (((((((s.code_bytes).len() as i64)).wrapping_add(((s.code_units).len() as i64))).wrapping_add(((s.units).len() as i64))).wrapping_add(((s.latin1).len() as i64))).wrapping_add(((s.bytes).len() as i64))).wrapping_add(((s.buffer_data).len() as i64)); poll(c, _a7) }) {
        return false;
    }
    let mut l: crate::source_vm::Limits = s.header.limits;
    if ((s.header.buffer_end < ((s.buffer_data).len() as i64)) || (s.header.buffer_end > crate::gs_std_std::min__i64(4294967295i64, l.buffer_bytes))) {
        return { let _a8 = Error::Length; reject(c, _a8) };
    }
    if (((((((((((((((((l.nodes < 0i64) || (l.values < 0i64)) || (l.units < 0i64)) || (l.properties < 0i64)) || (l.shapes < 0i64)) || (l.work < 0i64)) || (l.steps < 0i64)) || (l.frames < 0i64)) || (l.stack < 0i64)) || (s.header.work < 0i64)) || (s.header.work > l.work)) || (s.header.property_rows < 0i64)) || (s.header.property_rows > ((s.properties).len() as i64))) || (s.header.boot < 0i64)) || (s.header.boot > 1i64)) || (s.header.initializers < 0i64)) || (s.header.producers < 0i64)) {
        return { let _a9 = Error::Allocator; reject(c, _a9) };
    }
    if !(code_valid__Snapshot(s, c, cold, prefix)) {
        return false;
    }
    if ((!({ let _a10 = s.header.global; value__Snapshot(s, _a10, false, false) }) || !(crate::value::is_object(s.header.global))) || (s.nodes[(crate::value::id(s.header.global)) as usize].kind != 0i8)) {
        return { let _a11 = Error::Link; reject(c, _a11) };
    }
    if (((!({ let _a12 = s.header.call_method; value__Snapshot(s, _a12, false, false) }) || !(crate::value::is_object(s.header.call_method))) || (s.nodes[(crate::value::id(s.header.call_method)) as usize].kind != 4i8)) || (s.nodes[(crate::value::id(s.header.call_method)) as usize].function != 14u32)) {
        return { let _a13 = Error::Link; reject(c, _a13) };
    }
    if !({ let _a14 = s.header.global; let _a15 = s.header.call_method; crate::realm::realm_valid(&(s.nodes)[..], &(s.extras)[..], &(s.values)[..], &(s.accessors)[..], _a14, _a15) }) {
        return { let _a16 = Error::Link; reject(c, _a16) };
    }
    for &r in (s.strings)[..].iter() {
        if !(poll(c, 1i64)) {
            return false;
        }
        if !(range(((r.start) as i64), ((r.len) as i64), if r.wide {
            ((s.units).len() as i64)
        } else { ((s.latin1).len() as i64) })) {
            return { let _a17 = Error::Link; reject(c, _a17) };
        }
        if (r.wide && (!({ let _a18 = ((r.len) as i64); poll(c, _a18) }) || crate::source_vm::fits_latin1(&(s.units)[(r.start) as usize..((r.start).wrapping_add(r.len)) as usize]))) {
            return { let _a19 = Error::Link; reject(c, _a19) };
        }
    }
    let mut holes: i64 = 0i64;
    if !({ let _a20 = arrays.omitted; poll(c, _a20) }) {
        return false;
    }
    for &v in (s.values)[..].iter() {
        if !(poll(c, 1i64)) {
            return false;
        }
        if crate::value::is_hole(v) {
            holes = (holes).wrapping_add(1i64);
            continue;
        }
        if !(slot_value__Snapshot(s, v)) {
            return { let _a21 = Error::Link; reject(c, _a21) };
        }
    }
    if (((s.constants).len() as i64) != ((s.code_constants).len() as i64)) {
        return { let _a22 = Error::Length; reject(c, _a22) };
    }
    for (_i23, &v) in (s.constants)[..].iter().enumerate() {
        let i: i64 = _i23 as i64;
        if !(poll(c, 1i64)) {
            return false;
        }
        let mut original: crate::value::Value = bbp_rt::idx_nobc(&(s.code_constants)[..], (i) as usize);
        if !(value__Snapshot(s, v, false, true)) {
            return { let _a24 = Error::Link; reject(c, _a24) };
        }
        if (crate::value::is_string(original) || crate::value::is_bigint(original)) {
            let mut o: crate::source_vm::Str = s.code_strings[(crate::bigint::text_id(original)) as usize];
            if !({ let _a25 = ((o.len) as i64); poll(c, _a25) }) {
                return false;
            }
            if (crate::value::tag(original) != crate::value::tag(v)) {
                return { let _a26 = Error::Link; reject(c, _a26) };
            }
            let mut r: crate::source_vm::Str = s.strings[(crate::bigint::text_id(v)) as usize];
            if ((r.len != o.len) || !(same_units__Snapshot(s, r, &(s.code_units)[(o.start) as usize..((o.start).wrapping_add(o.len)) as usize]))) {
                return { let _a27 = Error::Link; reject(c, _a27) };
            }
        } else if !(crate::source_vm::same_bits(v, original)) {
            return { let _a28 = Error::Link; reject(c, _a28) };
        }
    }
    for (_i29, &p) in (s.properties)[..].iter().enumerate() {
        let i: i64 = _i29 as i64;
        if !(poll(c, 1i64)) {
            return false;
        }
        if ((!(crate::value::is_undefined(p.key)) && !({ let _a30 = p.key; key_value__Snapshot(s, _a30) })) || !({ let _a31 = p.value; slot_value__Snapshot(s, _a31) })) {
            return { let _a32 = Error::Link; reject(c, _a32) };
        }
    }
    for &r in (s.sources)[..].iter() {
        if !(crate::source_vm::source_row_ok(r, ((s.bytes).len() as i64))) {
            return { let _a33 = Error::Link; reject(c, _a33) };
        }
        if !({ let _a34 = (((r.count).wrapping_add(1u32)) as i64); poll(c, _a34) }) {
            return false;
        }
        if (crate::source_vm::has_text(r) && !(utf8(&(s.bytes)[(r.start) as usize..((r.start).wrapping_add(r.count)) as usize]))) {
            return { let _a35 = Error::Link; reject(c, _a35) };
        }
    }
    for &site in (s.locations)[..].iter() {
        if !(poll(c, 1i64)) {
            return false;
        }
        if !(valid_location(&(s.bytes)[..], &(s.sources)[..], site)) {
            return { let _a36 = Error::Link; reject(c, _a36) };
        }
    }
    let mut has_memo: bool = false;
    let mut array_holes: i64 = 0i64;
    let mut registrations: i64 = 0i64;
    let mut extensions: i64 = 0i64;
    let mut owners: i64 = 0i64;
    let mut private_rows: i64 = 0i64;
    let mut end_of_buffers: i64 = 0i64;
    for (_i37, &n) in (s.nodes)[..].iter().enumerate() {
        let row: i64 = _i37 as i64;
        if !(poll(c, 1i64)) {
            return false;
        }
        if (!(crate::source_vm::valid_flags(&n)) || !({ let _a38: crate::source_vm::Node = *(&n); crate::source_vm::valid_storage(&_a38, &(s.extras)[..], row) })) {
            return { let _a39 = Error::Link; reject(c, _a39) };
        }
        if crate::source_vm::extended(&n) {
            extensions = (extensions).wrapping_add(1i64);
        }
        if ((n.kind < 0i8) || (n.kind > 38i8)) {
            return { let _a40 = Error::Unsupported; reject(c, _a40) };
        }
        if (n.kind == 37i8) {
            if ((((((n.start) as i64) != end_of_buffers) || (n.function != 0u32)) || (n.count != 0u32)) || !(crate::value::is_undefined(n.value))) {
                return { let _a41 = Error::Link; reject(c, _a41) };
            }
            end_of_buffers = (end_of_buffers).wrapping_add(((n.length) as i64));
        }
        if (n.kind == 38i8) {
            if (((((n.count != 0u32) || !(crate::value::is_object(n.value))) || (((crate::value::id(n.value)) as i64) >= row)) || (s.nodes[(crate::value::id(n.value)) as usize].kind != 37i8)) || !(range(((n.start) as i64), ((n.length) as i64), ((s.nodes[(crate::value::id(n.value)) as usize].length) as i64)))) {
                return { let _a42 = Error::Link; reject(c, _a42) };
            }
            let mut width: i64 = crate::buffers::view_width(((n.function) as i64));
            if (((width == 0i64) || (bbp_rt::euclid_mod(((n.start) as i64), width) != 0i64)) || (bbp_rt::euclid_mod(((n.length) as i64), width) != 0i64)) {
                return { let _a43 = Error::Link; reject(c, _a43) };
            }
        }
        if ((n.kind == 36i8) && ((((!(crate::value::is_number(n.value)) || !(crate::date::valid_time_value(crate::value::num(n.value)))) || (n.count != 0u32)) || (n.function != 0u32)) || (!(crate::value::is_null(n.namespace_value)) && !((crate::value::is_number(n.namespace_value) && crate::date::valid_time_value(crate::value::num(n.namespace_value))))))) {
            return { let _a44 = Error::Link; reject(c, _a44) };
        }
        if ((n.kind == 34i8) && (((((((n.function) as i64) >= ((s.patterns).len() as i64)) || (s.patterns[(n.function) as usize].failure != 0u8)) || !(crate::value::is_string(n.value))) || (n.count != 0u32)) || (crate::source_vm::initialized(&n) && !(crate::value::is_undefined(n.namespace_value))))) {
            return { let _a45 = Error::Link; reject(c, _a45) };
        }
        if (((n.kind == 34i8) && crate::source_vm::immutable(&n)) && !(shared_regexp_layout__Snapshot(s, n))) {
            return { let _a46 = Error::Link; reject(c, _a46) };
        }
        if ((n.kind == 31i8) && (((((((((((((!(crate::value::is_string(n.value)) || ((n.count % 2u32) != 0u32)) || (n.length > 2u32)) || (n.function > (n.count / 2u32))) || ((n.function != 0u32) && (n.length == 2u32))) || !(crate::value::is_null(n.namespace_value))) || !(crate::value::is_undefined({ let _a47: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a47, &(s.extras)[..]) }))) || !(crate::source_vm::implicit_parent(&n))) || (n.keys != 0u32)) || (crate::source_vm::key_count(&n) != 0u32)) || ({ let _a48: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a48, &(s.extras)[..]) } != 0u32)) || (crate::source_vm::shape_id(&n) != 0u32)) || !(crate::source_vm::immutable(&n))) || crate::source_vm::non_extensible(&n))) {
            return { let _a49 = Error::Link; reject(c, _a49) };
        }
        if ((n.kind == 32i8) && !(struct_row__Snapshot(s, n))) {
            return { let _a50 = Error::Link; reject(c, _a50) };
        }
        if ((n.kind == 33i8) && (((((((((((n.length > 3u32) || (n.count != 1u32)) || !(crate::value::is_undefined({ let _a51: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a51, &(s.extras)[..]) }))) || (n.keys != 0u32)) || (crate::source_vm::key_count(&n) != 0u32)) || ({ let _a52: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a52, &(s.extras)[..]) } != 0u32)) || (crate::source_vm::shape_id(&n) != 0u32)) || (n.function != 0u32)) || !(crate::source_vm::implicit_parent(&n))) || crate::source_vm::immutable(&n)) || crate::source_vm::non_extensible(&n))) {
            return { let _a53 = Error::Link; reject(c, _a53) };
        }
        if ((n.kind == 30i8) && (((((((((((((!(crate::value::is_null(n.namespace_value)) || !(crate::value::is_undefined({ let _a54: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a54, &(s.extras)[..]) }))) || !(crate::source_vm::implicit_parent(&n))) || (n.count != 0u32)) || (n.start != 0u32)) || (n.keys != 0u32)) || (crate::source_vm::key_count(&n) != 0u32)) || ({ let _a55: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a55, &(s.extras)[..]) } != 0u32)) || (crate::source_vm::shape_id(&n) != 0u32)) || (n.function != 0u32)) || (n.length != 0u32)) || crate::source_vm::initialized(&n)) || crate::source_vm::immutable(&n)) || crate::source_vm::non_extensible(&n))) {
            return { let _a56 = Error::Link; reject(c, _a56) };
        }
        if ((n.kind == 29i8) && (((((((((((!(crate::value::is_undefined(n.value)) || !(crate::value::is_null(n.namespace_value))) || !(crate::value::is_undefined({ let _a57: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a57, &(s.extras)[..]) }))) || !(crate::source_vm::implicit_parent(&n))) || (n.count != 0u32)) || (n.start != 0u32)) || (crate::source_vm::shape_id(&n) != 0u32)) || (n.function != 0u32)) || (n.length != 0u32)) || crate::source_vm::initialized(&n)) || crate::source_vm::immutable(&n)) || crate::source_vm::non_extensible(&n))) {
            return { let _a58 = Error::Link; reject(c, _a58) };
        }
        if ((n.kind == 28i8) && (((((((((((((!(crate::value::is_string(n.value)) && (crate::source_vm::initialized(&n) || !(crate::value::is_undefined(n.value)))) || (!(crate::value::is_null(n.namespace_value)) && ((!(crate::source_vm::initialized(&n)) || !({ let _a59 = n.namespace_value; registered__Snapshot(s, _a59) })) || (crate::source_vm::symbol_node(n.namespace_value) >= row)))) || (n.count != 0u32)) || (n.start != 0u32)) || (n.keys != 0u32)) || (crate::source_vm::key_count(&n) != 0u32)) || ({ let _a60: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a60, &(s.extras)[..]) } != 0u32)) || (crate::source_vm::shape_id(&n) != 0u32)) || (n.function != 0u32)) || (n.length != 0u32)) || !(crate::source_vm::implicit_parent(&n))) || !(crate::value::is_undefined({ let _a61: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a61, &(s.extras)[..]) }))) || crate::source_vm::non_extensible(&n))) {
            return { let _a62 = Error::Link; reject(c, _a62) };
        }
        if ((n.kind == 28i8) && crate::source_vm::initialized(&n)) {
            registrations = (registrations).wrapping_add(1i64);
        }
        if ((n.kind == 24i8) && (((((!(crate::value::is_object(n.value)) || (((crate::value::id(n.value)) as i64) >= row)) || !(crate::value::is_object(n.namespace_value))) || (n.count != 0u32)) || (n.start != 0u32)) || !(crate::value::is_null({ let _a63: crate::source_vm::Node = *(&n); crate::source_vm::proto(&_a63, &(s.extras)[..]) })))) {
            return { let _a64 = Error::Link; reject(c, _a64) };
        }
        if ((((n.kind == 4i8) && crate::realm::builtin_code_is(n.function, crate::realm::Builtin::ProxyRevoke)) && !(crate::value::is_null(n.value))) && !(((crate::value::is_object(n.value) && (((crate::value::id(n.value)) as i64) < row)) && (s.nodes[(crate::value::id(n.value)) as usize].kind == 24i8)))) {
            return { let _a65 = Error::Link; reject(c, _a65) };
        }
        if ((n.kind == 25i8) && ((((!(crate::value::is_object(n.value)) || (((crate::value::id(n.value)) as i64) >= row)) || !(callable_kind(((s.nodes[(crate::value::id(n.value)) as usize].kind) as i64)))) || (n.function != 0u32)) || (n.length != 0u32))) {
            return { let _a66 = Error::Link; reject(c, _a66) };
        }
        if ((n.kind == 16i8) && ((n.function > 1u32) || ((n.function == 1u32) && !(((crate::value::is_object(n.value) && (((crate::value::id(n.value)) as i64) < ((s.nodes).len() as i64))) && (s.nodes[(crate::value::id(n.value)) as usize].kind == 24i8)))))) {
            return { let _a67 = Error::Link; reject(c, _a67) };
        }
        if ((n.kind == 23i8) && !({ let _a68: crate::source_vm::Node = *(&n); iterator_valid__Snapshot(s, &_a68) })) {
            return { let _a69 = Error::Link; reject(c, _a69) };
        }
        if ((n.kind == 22i8) && (((((crate::realm::wrapper_type(n.value) < 0i64) && !(crate::value::is_symbol(n.value))) && !(crate::value::is_bigint(n.value))) || (n.count != 0u32)) || (n.start != 0u32))) {
            return { let _a70 = Error::Link; reject(c, _a70) };
        }
        if (((n.kind == 20i8) && (((n.length > 3u32) || ((n.function != crate::value::no_row()) && !({ let _a71 = n.function; cont_is__Snapshot(s, _a71, 0i64) }))) || ((n.length != 3u32) && (n.function == crate::value::no_row())))) || ((n.kind == 21i8) && !({ let _a72 = n.function; cont_is__Snapshot(s, _a72, 2i64) }))) {
            return { let _a73 = Error::Link; reject(c, _a73) };
        }
        if ((((((((n.kind == 17i8) && (n.length > 1u32)) || ((n.kind == 18i8) && (((n.length > 2u32) || (!(crate::value::is_undefined(n.value)) && ((n.length != 2u32) || !(crate::value::is_object(n.value))))) || (n.function > 2147483647u32)))) || ((n.kind == 19i8) && (n.length != 0u32))) || (((n.kind == 7i8) || (n.kind == 8i8)) && (n.length > 1u32))) || ((n.kind == 12i8) && (n.length > 1u32))) || ((n.kind == 6i8) && (n.length > 1u32))) || ((n.kind == 5i8) && (n.length > 1u32))) {
            return { let _a74 = Error::Link; reject(c, _a74) };
        }
        if ((n.kind == 3i8) && (((n.length > 2u32) || ((n.length == 1u32) && crate::source_vm::immutable(&n))) || ((n.length == 2u32) && (!(crate::source_vm::immutable(&n)) || !(crate::source_vm::initialized(&n)))))) {
            return { let _a75 = Error::Link; reject(c, _a75) };
        }
        if ((n.kind == 1i8) && ((((n.length) as i64) > l.values) || (n.length > 4294967295u32))) {
            return { let _a76 = Error::Allocator; reject(c, _a76) };
        }
        if ((n.kind == 1i8) && (((crate::source_vm::array_flags(&n) > 15u32) || (((n.function & 2u32) != 0u32) && !(crate::source_vm::initialized(&n)))) || (((n.function & 12u32) != 0u32) && ((crate::source_vm::initialized(&n) || !(crate::source_vm::non_extensible(&n))) || ((n.function & 4u32) == 0u32))))) {
            return { let _a77 = Error::Link; reject(c, _a77) };
        }
        if (crate::source_vm::non_extensible(&n) && (!(named(((n.kind) as i64))) || (((n.kind == 2i8) && (crate::source_vm::key_count(&n) == 0u32)) && !(crate::source_vm::initialized(&n))))) {
            return { let _a78 = Error::Link; reject(c, _a78) };
        }
        if (((n.kind == 14i8) && (n.length != 0u32)) || ((n.kind == 16i8) && (((((n.count != 0u32) || crate::source_vm::initialized(&n)) || (n.start > n.length)) || (n.length > crate::source_vm::key_count(&n))) || (!(crate::value::is_undefined(n.value)) && !(crate::value::is_object(n.value)))))) {
            return { let _a79 = Error::Link; reject(c, _a79) };
        }
        let mut local: i64 = if shaped(&n) {
            crate::gs_std_std::min__i64(crate::source_vm::inline_slots__cref_Node(&n), ((crate::source_vm::key_count(&n)) as i64))
        } else { 0i64 };
        if (n.kind == 0i8) {
            if if (local >= 3i64) {
                !({ let _a80 = { let _a81: crate::source_vm::Node = *(&n); crate::source_vm::inline_field(&_a81, 2i64) }; slot_value__Snapshot(s, _a80) })
            } else { ((n.function != 0u32) || (n.length != 0u32)) } {
                return { let _a82 = Error::Link; reject(c, _a82) };
            }
            if crate::source_vm::object_slots(&n) {
                if if (local >= 4i64) {
                    !({ let _a83 = { let _a84: crate::source_vm::Node = *(&n); crate::source_vm::inline_field(&_a84, 3i64) }; slot_value__Snapshot(s, _a83) })
                } else { ((n.start != 0u32) || (n.count != 0u32)) } {
                    return { let _a85 = Error::Link; reject(c, _a85) };
                }
            }
        }
        let mut first: bool = ((local > 0i64) && (n.kind != 34i8));
        let mut second: bool = ((local > 1i64) || ((local > 0i64) && (n.kind == 34i8)));
        if (((((!(if first {
            { let _a86 = n.value; slot_value__Snapshot(s, _a86) }
        } else { { let _a87 = n.value; value__Snapshot(s, _a87, false, false) } }) || !(if second {
            { let _a88 = n.namespace_value; slot_value__Snapshot(s, _a88) }
        } else { { let _a89 = n.namespace_value; value__Snapshot(s, _a89, false, false) } })) || !({ let _a90 = { let _a91: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a91, &(s.extras)[..]) }; value__Snapshot(s, _a90, false, false) })) || ((crate::source_vm::site_row(&n) != crate::value::no_row()) && (((crate::source_vm::site_row(&n)) as i64) >= ((s.locations).len() as i64)))) || (crate::source_vm::form_origin(&n) > 2147483647i64)) || ((!(crate::source_vm::implicit_parent(&n)) && !(crate::value::is_null({ let _a92: crate::source_vm::Node = *(&n); crate::source_vm::proto(&_a92, &(s.extras)[..]) }))) && (!(crate::value::is_object({ let _a93: crate::source_vm::Node = *(&n); crate::source_vm::proto(&_a93, &(s.extras)[..]) })) || !({ let _a94 = { let _a95: crate::source_vm::Node = *(&n); crate::source_vm::proto(&_a95, &(s.extras)[..]) }; value__Snapshot(s, _a94, false, false) })))) {
            return { let _a96 = Error::Link; reject(c, _a96) };
        }
        has_memo = (((has_memo || (shaped(&n) && ({ let _a97: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a97, &(s.extras)[..]) } > 0u32))) || ((n.kind == 26i8) && (n.count > 0u32))) || ((n.kind == 35i8) && (n.count > 0u32)));
        if !({ let _a98: crate::source_vm::Node = *(&n); argument_links__Snapshot(s, &_a98, row, c) }) {
            return { let _a99 = Error::Link; reject(c, _a99) };
        }
        if ((n.kind == 2i8) && ((!(range(((n.function) as i64), 1i64, ((s.functions).len() as i64))) || (n.count != s.functions[(n.function) as usize].captures)) || (!(crate::value::is_undefined(n.value)) && !(crate::value::is_object(n.value))))) {
            return { let _a100 = Error::Link; reject(c, _a100) };
        }
        if ((((n.kind == 2i8) && (s.functions[(n.function) as usize].kind >= 2i64)) && (crate::source_vm::key_count(&n) == 0u32)) && !(crate::source_vm::initialized(&n))) {
            return { let _a101 = Error::Link; reject(c, _a101) };
        }
        if crate::source_vm::bitmap_array(&n) {
            if ((((((!(application) || (row < base_nodes)) || (((n.start) as i64) < base_values)) || crate::source_vm::initialized(&n)) || (n.count < 9u32)) || (n.count > 8388608u32)) || (((n.start) as i64) >= ((s.values).len() as i64))) {
                return { let _a102 = Error::Link; reject(c, _a102) };
            }
            let mut header: crate::value::Value = s.values[(n.start) as usize];
            let mut mask: u32 = crate::value::payload(header);
            let mut count: i64 = crate::gs_std_std::popcount(((mask) as u64));
            if ((count < 4i64) || ((((mask) as u64)).wrapping_shr((crate::gs_std_std::min__u32(n.count, 32u32)) as u32) != 0u64)) {
                return { let _a103 = Error::Link; reject(c, _a103) };
            }
            omitted = (omitted).wrapping_add((count).wrapping_sub(1i64));
            let mut index: i64 = crate::source_vm::fill_index(header);
            if (index != 0i64) {
                if (index > ((arrays.fills).len() as i64)) {
                    return { let _a104 = Error::Link; reject(c, _a104) };
                }
                let mut fill: crate::source_vm::ArrayFill = arrays.fills[((index).wrapping_sub(1i64)) as usize];
                let mut end: i64 = if (index == ((arrays.fills).len() as i64)) {
                    ((arrays.filled).len() as i64)
                } else { ((arrays.fills[(index) as usize].start) as i64) };
                if ((((((fill.owner) as i64) != row) || !(range(((fill.start) as i64), count, ((arrays.filled).len() as i64)))) || ((((fill.start) as i64)).wrapping_add(count) != end)) || ((index == 1i64) && (fill.start != 0u32))) {
                    return { let _a105 = Error::Link; reject(c, _a105) };
                }
                fill_count = (fill_count).wrapping_add(1i64);
            }
        }
        if has_values(&n) {
            if (!(range(((n.start) as i64), { let _a106: crate::source_vm::Node = *(&n); crate::source_vm::element_width(&_a106, &(s.values)[..]) }, ((s.values).len() as i64))) || ((n.kind == 7i8) && ((n.count % 2u32) != 0u32))) {
                return { let _a107 = Error::Link; reject(c, _a107) };
            }
        }
        if (((n.kind == 7i8) || (n.kind == 8i8)) && !(routes_row__Snapshot(s, n, c))) {
            return if (c.error == Error::None) {
                { let _a108 = Error::Link; reject(c, _a108) }
            } else { false };
        }
        if (n.kind == 35i8) {
            if !({ let _a109 = ((n.count) as i64); poll(c, _a109) }) {
                return false;
            }
            let mut h: i64 = { let _a110: crate::source_vm::Node = *(&n); collection_holes__Snapshot(s, &_a110, c) };
            if (h == -2i64) {
                return false;
            }
            if (h < 0i64) {
                return { let _a111 = Error::Link; reject(c, _a111) };
            }
            array_holes = (array_holes).wrapping_add(h);
        }
        if (n.kind == 31i8) {
            if !({ let _a112 = ((n.count) as i64); poll(c, _a112) }) {
                return false;
            }
            for &v in (&(s.values)[(n.start) as usize..((n.start).wrapping_add(n.count)) as usize])[..].iter() {
                if !(crate::value::is_string(v)) {
                    return { let _a113 = Error::Link; reject(c, _a113) };
                }
            }
        }
        if elements(&n) {
            if (((n.kind == 1i8) && crate::source_vm::initialized(&n)) && (n.count != 0u32)) {
                return { let _a114 = Error::Link; reject(c, _a114) };
            }
            has_memo = (has_memo || (n.count > 0u32));
            if !({ let _a115 = ((n.count) as i64); poll(c, _a115) }) {
                return false;
            }
            if crate::source_vm::bitmap_array(&n) {
                let mut header: crate::value::Value = s.values[(n.start) as usize];
                for i in 0u32..(n.count) {
                    let mut offset: i64 = crate::source_vm::bitmap_offset(crate::value::payload(header), ((i) as i64));
                    let mut v: crate::value::Value = { let _a116 = ((n.start) as i64); crate::source_vm::bitmap_slot(&(s.values)[..], arrays.fills, arrays.filled, _a116, ((i) as i64)) };
                    if crate::value::is_hole(v) {
                        if (offset >= 0i64) {
                            array_holes = (array_holes).wrapping_add(1i64);
                        }
                    } else if ((i >= n.length) || !(value__Snapshot(s, v, false, false))) {
                        return { let _a117 = Error::Link; reject(c, _a117) };
                    }
                }
            } else { { for (_i118, &v) in (&(s.values)[(n.start) as usize..((n.start).wrapping_add(n.count)) as usize])[..].iter().enumerate() {
                    let i: i64 = _i118 as i64;
                    if crate::value::is_hole(v) {
                        array_holes = (array_holes).wrapping_add(1i64);
                    } else if ((n.kind == 1i8) && (i >= ((n.length) as i64))) {
                        return { let _a119 = Error::Link; reject(c, _a119) };
                    }
                } } }
        }
        if (n.kind == 15i8) {
            has_memo = (has_memo || (n.count > 0u32));
            if (n.length > n.count) {
                return { let _a120 = Error::Link; reject(c, _a120) };
            }
            let mut input: crate::value::Value = n.namespace_value;
            if (((crate::value::tag(input) > 1i64) && ((!(crate::value::is_object(input)) || ((s.nodes[(crate::value::id(input)) as usize].kind != 5i8) && (s.nodes[(crate::value::id(input)) as usize].kind != 12i8))) || (s.nodes[(crate::value::id(input)) as usize].count != n.count))) || ((crate::value::tag(input) <= 1i64) && (n.count != 0u32))) {
                return { let _a121 = Error::Link; reject(c, _a121) };
            }
        }
        if ((n.kind == 4i8) && ((((n.function) as i64) >= crate::realm::builtin_count()) || (n.function == 9u32))) {
            return { let _a122 = Error::Unsupported; reject(c, _a122) };
        }
        if (n.kind == 13i8) {
            if ((n.function != 0u32) && (crate::source_vm::error_fault(((n.function) as i64)) == crate::source_vm::Fault::InvalidState)) {
                return { let _a123 = Error::Unsupported; reject(c, _a123) };
            }
            if (!(crate::value::is_undefined(n.value)) && ((n.function == 0u32) || !(crate::value::is_string(n.value)))) {
                return { let _a124 = Error::Link; reject(c, _a124) };
            }
        }
        if ((((n.kind == 9i8) || (n.kind == 10i8)) && (!(crate::value::is_string(n.value)) || (!(crate::value::is_null(n.namespace_value)) && !(crate::value::is_string(n.namespace_value))))) || ((n.kind == 11i8) && (crate::value::tag(n.value) > 4i64))) {
            return { let _a125 = Error::Link; reject(c, _a125) };
        }
        if (application && crate::value::is_symbol({ let _a126: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a126, &(s.extras)[..]) })) {
            let mut brand: i64 = crate::source_vm::symbol_node({ let _a127: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a127, &(s.extras)[..]) });
            if ((!(crate::private::private_holder(((n.kind) as i64))) || (brand < 0i64)) || crate::source_vm::initialized(&s.nodes[(brand) as usize])) {
                return { let _a128 = Error::Link; reject(c, _a128) };
            }
        } else if ((!(crate::value::is_undefined({ let _a129: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a129, &(s.extras)[..]) })) && !(crate::value::is_null({ let _a130: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a130, &(s.extras)[..]) }))) && (!(crate::value::is_object({ let _a131: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a131, &(s.extras)[..]) })) || (s.nodes[(crate::value::id({ let _a132: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a132, &(s.extras)[..]) })) as usize].kind != 7i8))) {
            if (((!(crate::value::is_object({ let _a133: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a133, &(s.extras)[..]) })) || (s.nodes[(crate::value::id({ let _a134: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a134, &(s.extras)[..]) })) as usize].kind != 29i8)) || !(crate::private::private_holder(((n.kind) as i64)))) || (((crate::value::id({ let _a135: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a135, &(s.extras)[..]) })) as i64) <= row)) {
                return { let _a136 = Error::Link; reject(c, _a136) };
            }
            owners = (owners).wrapping_add(1i64);
        }
        if (n.kind == 29i8) {
            private_rows = (private_rows).wrapping_add(1i64);
        }
    }
    if (((omitted != arrays.omitted) || (fill_count != ((arrays.fills).len() as i64))) || ((fill_count == 0i64) && (((arrays.filled).len() as i64) != 0i64))) {
        return { let _a137 = Error::Link; reject(c, _a137) };
    }
    if ((extensions != ((s.extras).len() as i64)) || (end_of_buffers != s.header.buffer_end)) {
        return { let _a138 = Error::Link; reject(c, _a138) };
    }
    if ((private_rows > 0i64) && !(private_owners__Snapshot(s, c, owners, private_rows))) {
        return false;
    }
    let mut chained: i64 = 0i64;
    let mut at: crate::value::Value = s.header.registry;
    while !(crate::value::is_null(at)) {
        if !(poll(c, 1i64)) {
            return false;
        }
        if (!(registered__Snapshot(s, at)) || (chained >= registrations)) {
            return { let _a139 = Error::Link; reject(c, _a139) };
        }
        chained = (chained).wrapping_add(1i64);
        at = s.nodes[(crate::source_vm::symbol_node(at)) as usize].namespace_value;
    }
    if (chained != registrations) {
        return { let _a140 = Error::Link; reject(c, _a140) };
    }
    if (has_memo && !(memo_ranges__Snapshot(s, c))) {
        return false;
    }
    if (!(property_model__Snapshot(s, c)) || !(key_runs__Snapshot(s, c))) {
        return false;
    }
    if !(conts_valid__Snapshot(s, c)) {
        return false;
    }
    if (holes != array_holes) {
        return { let _a141 = Error::Link; reject(c, _a141) };
    }
    let mut previous: i64 = -1i64;
    for &b in (s.bindings)[..].iter() {
        if !(poll(c, 1i64)) {
            return false;
        }
        if (((b.id <= previous) || (b.generation <= 0i64)) || !({ let _a142 = b.value; value__Snapshot(s, _a142, false, false) })) {
            return { let _a143 = Error::Identity; reject(c, _a143) };
        }
        previous = b.id;
    }
    return true;
}

pub fn ends__Snapshot(s: &Snapshot) -> [i64; 28] {
    return [
        ((s.code_bytes).len() as i64), ((s.functions).len() as i64), ((s.code_constants).len() as i64), ((s.children).len() as i64), ((s.ops).len() as i64), ((s.code_units).len() as i64), ((s.nodes).len() as i64), ((s.values).len() as i64), ((s.properties).len() as i64), ((s.units).len() as i64), ((s.constants).len() as i64), ((s.bytes).len() as i64), ((s.sources).len() as i64), ((s.bindings).len() as i64), ((s.code_strings).len() as i64), ((s.strings).len() as i64), 
        ((s.latin1).len() as i64), ((s.shapes).len() as i64), ((s.accessors).len() as i64), ((s.keys).len() as i64), ((s.conts).len() as i64), ((s.sites).len() as i64), ((s.site_sources).len() as i64), ((s.site_records).len() as i64), ((s.patterns).len() as i64), ((s.pattern_ops).len() as i64), ((s.buffer_data).len() as i64), ((s.locations).len() as i64)
    ];
}

pub fn array_image__cref_Snapshot(s: &Snapshot) -> ArrayImage<'_> {
    return ArrayImage { omitted: 0i64, fills: &(no_fills)[..], filled: &(s.values)[..(0i64) as usize], };
}

pub fn footprint__Snapshot(s: &Snapshot) -> i64 {
    return (core::mem::size_of::<Snapshot>() as i64).wrapping_add(payload_bytes__Snapshot(s));
}

pub fn payload_bytes__Snapshot(s: &Snapshot) -> i64 {
    let mut a: ArrayImage<'_> = array_image__cref_Snapshot(s);
    return ((((((((((((((((((((((((((((((((bbp_rt::bytes_of(&(a.fills)[..])).len() as i64)).wrapping_add(((bbp_rt::bytes_of(&(a.filled)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.code_bytes)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.functions)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.code_constants)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.children)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.ops)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.code_units)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.nodes)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.extras)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.values)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.properties)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.units)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.constants)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.bytes)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.sources)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.locations)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.bindings)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.latin1)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.code_strings)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.strings)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.shapes)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.accessors)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.keys)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.conts)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.sites)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.site_sources)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.site_records)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.patterns)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.pattern_ops)[..])).len() as i64))).wrapping_add(((s.buffer_data).len() as i64));
}

pub fn code_valid__Snapshot(s: &Snapshot, c: &mut Control, cold: &[u32], prefix: &[crate::source_vm::Ins]) -> bool {
    let mut total: i64 = (((prefix).len() as i64)).wrapping_add(((s.ops).len() as i64));
    if (((((s.functions).len() as i64) == 0i64) || (((s.functions).len() as i64) > 1048576i64)) || (((s.code_bytes).len() as i64) > 67108864i64)) {
        return { let _a0 = Error::Code; reject(c, _a0) };
    }
    for &r in (s.code_strings)[..].iter() {
        if !(poll(c, 1i64)) {
            return false;
        }
        if !(range(((r.start) as i64), ((r.len) as i64), ((s.code_units).len() as i64))) {
            return { let _a1 = Error::Code; reject(c, _a1) };
        }
    }
    for &v in (s.code_constants)[..].iter() {
        if !(poll(c, 1i64)) {
            return false;
        }
        if !(value__Snapshot(s, v, true, false)) {
            return { let _a2 = Error::Code; reject(c, _a2) };
        }
    }
    for &id in (s.children)[..].iter() {
        if !(poll(c, 1i64)) {
            return false;
        }
        if !(range(((id) as i64), 1i64, ((s.functions).len() as i64))) {
            return { let _a3 = Error::Code; reject(c, _a3) };
        }
    }
    if !(crate::program::source_text(&(s.code_bytes)[..])) {
        return { let _a4 = Error::Code; reject(c, _a4) };
    }
    let mut scratch: i64 = code_scratch(total, ((s.sites).len() as i64), ((s.pattern_ops).len() as i64));
    if (scratch > (c.bytes).wrapping_sub(footprint__Snapshot(s))) {
        return { let _a5 = Error::Bytes; reject(c, _a5) };
    }
    c.validation_peak = crate::gs_std_std::max__i64(c.validation_peak, scratch);
    let mut used: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
    (used).resize_with_val((total) as usize, false);
    let mut next: i64 = 0i64;
    for (_i6, &f) in (s.functions)[..].iter().enumerate() {
        let id: i64 = _i6 as i64;
        if !(poll(c, 1i64)) {
            return false;
        }
        if ((id < ((cold).len() as i64)) && (bbp_rt::idx_nobc(&(cold)[..], (id) as usize) != 0u32)) {
            continue;
        }
        if (((((((((((((f.count <= 0u32) || !(range(((f.start) as i64), ((f.count) as i64), total))) || !(range(((f.constants) as i64), 0i64, ((s.code_constants).len() as i64)))) || !(range(((f.children) as i64), 0i64, ((s.children).len() as i64)))) || (f.params < 0u32)) || (f.params > f.locals)) || (f.locals > 65535u32)) || (f.captures < 0u32)) || (f.captures > 65535u32)) || (f.kind < 0i64)) || (f.kind > 4i64)) || !(range(((f.name_start) as i64), ((f.name_len) as i64), ((s.code_units).len() as i64)))) || (f.length > 65535u32)) {
            return { let _a7 = Error::Code; reject(c, _a7) };
        }
        if ((f.has_text && ((((f.text_start >= f.text_end) || !(range(((f.text_start) as i64), (((f.text_end).wrapping_sub(f.text_start)) as i64), ((s.code_bytes).len() as i64)))) || !({ let _a8 = ((f.text_start) as i64); crate::program::boundary(&(s.code_bytes)[..], _a8) })) || !({ let _a9 = ((f.text_end) as i64); crate::program::boundary(&(s.code_bytes)[..], _a9) }))) || (!(f.has_text) && ((f.text_start != 0u32) || (f.text_end != 0u32)))) {
            return { let _a10 = Error::Code; reject(c, _a10) };
        }
        if (((f.start) as i64) < ((prefix).len() as i64)) {
            if (!(range(((f.start) as i64), ((f.count) as i64), ((prefix).len() as i64))) || !({ let _a11 = ((f.count) as i64); poll(c, _a11) })) {
                return { let _a12 = Error::Code; reject(c, _a12) };
            }
            for pc in (f.start)..((f.start).wrapping_add(f.count)) {
                if used[(pc) as usize] {
                    return { let _a13 = Error::Code; reject(c, _a13) };
                }
                used[(pc) as usize] = true;
            }
            next = (next).wrapping_add(((f.count) as i64));
            continue;
        }
        if (s.ops[((((f.start) as i64)).wrapping_sub(((prefix).len() as i64))) as usize].depth != 0i32) {
            return { let _a14 = Error::Code; reject(c, _a14) };
        }
        let mut offset: i64 = 0i64;
        for pc in (f.start)..((f.start).wrapping_add(f.count)) {
            if !(poll(c, 1i64)) {
                return false;
            }
            if used[(pc) as usize] {
                return { let _a15 = Error::Code; reject(c, _a15) };
            }
            used[(pc) as usize] = true;
            let mut op: crate::source_vm::Op = bbp_rt::idx_nobc(&(s.ops)[..], ((((pc) as i64)).wrapping_sub(((prefix).len() as i64))) as usize);
            let mut descriptor: i64 = crate::export_schema::export_descriptor(((op.code) as i64));
            if (((((((descriptor < 0i64) || (op.direct_eval && !(crate::export_schema::export_direct_eval_call(((op.code) as i64))))) || (((op.offset) as i64) != offset)) || (op.end < op.start)) || !(range(((op.start) as i64), (((op.end).wrapping_sub(op.start)) as i64), ((s.code_bytes).len() as i64)))) || (op.depth < -1i32)) || (op.depth > 65536i32)) {
                return { let _a16 = Error::Code; reject(c, _a16) };
            }
            if (!({ let _a17 = ((op.start) as i64); crate::program::boundary(&(s.code_bytes)[..], _a17) }) || !({ let _a18 = ((op.end) as i64); crate::program::boundary(&(s.code_bytes)[..], _a18) })) {
                return { let _a19 = Error::Code; reject(c, _a19) };
            }
            let mut kind: i64 = ((descriptor).wrapping_shr((8i64) as u32) & 255i64);
            let mut width: i64 = (descriptor).wrapping_shr((16i64) as u32);
            offset = (offset).wrapping_add((width).wrapping_add(1i64));
            if (((width == 0i64) && (op.arg != 0u32)) || ((width == 2i64) && (op.arg > 65535u32))) {
                return { let _a20 = Error::Code; reject(c, _a20) };
            }
            if (((((kind == 1i64) && !(range(((op.arg) as i64), 1i64, (((s.code_constants).len() as i64)).wrapping_sub(((f.constants) as i64))))) || ((kind == 2i64) && (op.arg >= f.locals))) || ((kind == 4i64) && !(range(((op.arg) as i64), 1i64, (((s.children).len() as i64)).wrapping_sub(((f.children) as i64)))))) || ((kind == 5i64) && (op.arg >= f.captures))) {
                return { let _a21 = Error::Code; reject(c, _a21) };
            }
            if (((kind == 1i64) && crate::export_schema::export_name_operand(((op.code) as i64))) && !(crate::value::is_string(s.code_constants[((f.constants).wrapping_add(op.arg)) as usize]))) {
                return { let _a22 = Error::Code; reject(c, _a22) };
            }
            if ((((kind == 3i64) && !(range((((op.arg) as i64)).wrapping_sub(((f.start) as i64)), 1i64, ((f.count) as i64)))) || ((op.code == 194u8) && (crate::export_schema::export_form_arity(((op.arg) as i64)) < 0i64))) || ((kind == 6i64) && !(crate::program::selector(((op.code) as i64), ((op.arg) as i64))))) {
                return { let _a23 = Error::Code; reject(c, _a23) };
            }
            let (mut pop, mut push) = effect__Snapshot(s, f, op);
            if ((pop < 0i64) || (push < 0i64)) {
                return { let _a24 = Error::Code; reject(c, _a24) };
            }
            if (op.depth >= 0i32) {
                if ((((op.depth) as i64) < pop) || (((((op.depth) as i64)).wrapping_sub(pop)).wrapping_add(push) > 65536i64)) {
                    return { let _a25 = Error::Code; reject(c, _a25) };
                }
                let mut next_flow: i64 = crate::source_vm::flow(((op.code) as i64));
                if (next_flow != 4i64) {
                    for edge in 0i64..(if ((next_flow == 2i64) || (next_flow == 3i64)) {
                        2i64
                    } else { 1i64 }) {
                        let mut target: u32 = if ((next_flow != 0i64) && (edge == 0i64)) {
                            op.arg
                        } else { (pc).wrapping_add(1u32) };
                        let mut extra: i64 = if ((next_flow == 3i64) && (edge == 0i64)) {
                            1i64
                        } else { 0i64 };
                        if (!(range((((target) as i64)).wrapping_sub(((f.start) as i64)), 1i64, ((f.count) as i64))) || (((s.ops[((((target) as i64)).wrapping_sub(((prefix).len() as i64))) as usize].depth) as i64) != (((((op.depth) as i64)).wrapping_sub(pop)).wrapping_add(push)).wrapping_add(extra))) {
                            return { let _a26 = Error::Code; reject(c, _a26) };
                        }
                    }
                }
            }
        }
        next = (next).wrapping_add(((f.count) as i64));
    }
    if (next != total) {
        return { let _a27 = Error::Code; reject(c, _a27) };
    }
    return (sites_valid__Snapshot(s, c, cold, prefix) && patterns_valid__Snapshot(s, c, prefix));
}

pub const fn range(start: i64, count: i64, len: i64) -> bool {
    return ((((start >= 0i64) && (count >= 0i64)) && (start <= len)) && (count <= (len).wrapping_sub(start)));
}

pub fn value__Snapshot(s: &Snapshot, mut v: crate::value::Value, code: bool, constant: bool) -> bool {
    if !(crate::value::valid_encoding(v)) {
        return false;
    }
    return match crate::value::parts(v) {
        crate::value::ValueParts::Symbol { s: x__s, } => {
            struct _Payload { s: u32, }
            let x = _Payload { s: x__s, };
            if (code || constant) {
                (((crate::export_schema::export_well_known_symbol(((x.s) as i64))).len() as i64) > 0i64)
            } else { { let _a0 = ((x.s) as i64); crate::source_vm::symbol_payload(&(s.nodes)[..], _a0) } }
        },
        crate::value::ValueParts::BigInt { b: x__b, } => {
            struct _Payload { b: u32, }
            let x = _Payload { b: x__b, };
            { let _a1 = ((x.b) as i64); integer_value__Snapshot(s, _a1, code) }
        },
        crate::value::ValueParts::Empty | crate::value::ValueParts::Accessor { .. } => false,
        crate::value::ValueParts::Object { o: o__o, } => {
            struct _Payload { o: u32, }
            let o = _Payload { o: o__o, };
            (!(code) && range(((o.o) as i64), 1i64, ((s.nodes).len() as i64)))
        },
        crate::value::ValueParts::String { s: x__s, } => {
            struct _Payload { s: u32, }
            let x = _Payload { s: x__s, };
            range(((x.s) as i64), 1i64, if code {
                ((s.code_strings).len() as i64)
            } else { ((s.strings).len() as i64) })
        },
        _ => true,
    };
}

pub fn integer_value__Snapshot(s: &Snapshot, id: i64, code: bool) -> bool {
    if !(range(id, 1i64, if code {
        ((s.code_strings).len() as i64)
    } else { ((s.strings).len() as i64) })) {
        return false;
    }
    let mut r: crate::source_vm::Str = if code {
        s.code_strings[(id) as usize]
    } else { s.strings[(id) as usize] };
    if ((r.len == 0u32) || !(range(((r.start) as i64), ((r.len) as i64), if code {
        ((s.code_units).len() as i64)
    } else if r.wide {
        ((s.units).len() as i64)
    } else { ((s.latin1).len() as i64) }))) {
        return false;
    }
    let mut sign: u32 = if code {
        ((s.code_units[(r.start) as usize]) as u32)
    } else { unit_at__Snapshot(s, r, 0i64) };
    let mut high: u32 = if code {
        ((s.code_units[(((r.start).wrapping_add(r.len)).wrapping_sub(1u32)) as usize]) as u32)
    } else { { let _a0 = (((r.len).wrapping_sub(1u32)) as i64); unit_at__Snapshot(s, r, _a0) } };
    return ((sign <= 1u32) && if (r.len == 1u32) {
        (sign == 0u32)
    } else { (high != 0u32) });
}

#[inline(always)]
pub fn unit_at__Snapshot(s: &Snapshot, mut r: crate::source_vm::Str, i: i64) -> u32 {
    return if r.wide {
        ((s.units[((((r.start) as i64)).wrapping_add(i)) as usize]) as u32)
    } else { ((s.latin1[((((r.start) as i64)).wrapping_add(i)) as usize]) as u32) };
}

pub fn code_scratch(pcs: i64, sites: i64, pattern_ops: i64) -> i64 {
    return (pcs).wrapping_add(crate::gs_std_std::max__i64(if (sites > 0i64) {
        (4i64).wrapping_mul(pcs)
    } else { 0i64 }, (2i64).wrapping_mul(pattern_ops)));
}

pub fn effect__Snapshot(s: &Snapshot, mut f: crate::source_vm::Function, mut op: crate::source_vm::Op) -> (i64, i64) {
    let mut e: i64 = crate::export_schema::export_stack_effect(((op.code) as i64));
    let mut captures: u32 = if ((e >= 0i64) && (((e).wrapping_shr((24i64) as u32) & 15i64) == 2i64)) {
        s.functions[(s.children[((f.children).wrapping_add(op.arg)) as usize]) as usize].captures
    } else { 0u32 };
    return crate::source_vm::effect_word(e, op, ((captures) as i64));
}

pub fn sites_valid__Snapshot(s: &Snapshot, c: &mut Control, cold: &[u32], prefix: &[crate::source_vm::Ins]) -> bool {
    let mut marked: i64 = 0i64;
    for &op in (s.ops)[..].iter() {
        if op.direct_eval {
            marked = (marked).wrapping_add(1i64);
        }
    }
    for &ins in (prefix)[..].iter() {
        match ins {
            crate::source_vm::Ins::DirectEval { .. } => {
                marked = (marked).wrapping_add(1i64);
            },
            _ => {
            },
        }
    }
    if ((marked != ((s.sites).len() as i64)) || !({ let _a0 = (((s.sites).len() as i64)).wrapping_add(((s.site_sources).len() as i64)); poll(c, _a0) })) {
        return { let _a1 = Error::Code; reject(c, _a1) };
    }
    if (((s.sites).len() as i64) == 0i64) {
        return if ((((s.site_sources).len() as i64) == 0i64) && (((s.site_records).len() as i64) == 0i64)) {
            true
        } else { { let _a2 = Error::Code; reject(c, _a2) } };
    }
    let mut owner: bbp_rt::ArenaVec<u32> = bbp_rt::ArenaVec::new();
    { let _rn3 = ((((prefix).len() as i64)).wrapping_add(((s.ops).len() as i64))) as usize; let _rv4 = 0u32; (owner).resize_with_val(_rn3, _rv4) };
    for (_i5, &f) in (s.functions)[..].iter().enumerate() {
        let id: i64 = _i5 as i64;
        if ((id < ((cold).len() as i64)) && (bbp_rt::idx_nobc(&(cold)[..], (id) as usize) != 0u32)) {
            continue;
        }
        for pc in (f.start)..((f.start).wrapping_add(f.count)) {
            { let _ix6 = (pc) as usize; let _rhs7 = ((id) as u32); owner[_ix6] = _rhs7; }
        }
    }
    let mut sources: i64 = 0i64;
    let mut records: i64 = 0i64;
    let mut previous: i64 = -1i64;
    for &site in (s.sites)[..].iter() {
        if (((((((((((site.op) as i64) <= previous) || (((site.op) as i64) >= ((owner).len() as i64))) || !({ let _a8 = ((site.op) as i64); direct_at(prefix, &(s.ops)[..], _a8) })) || (((site.sources) as i64) != sources)) || (((site.record) as i64) != records)) || (site.length == 0u32)) || (site.count > 65535u32)) || !(range(sources, ((site.count) as i64), ((s.site_sources).len() as i64)))) || !(range(records, ((site.length) as i64), ((s.site_records).len() as i64)))) {
            return { let _a9 = Error::Code; reject(c, _a9) };
        }
        let mut f: crate::source_vm::Function = s.functions[(owner[(site.op) as usize]) as usize];
        let mut last: i64 = -1i64;
        let mut receivers: i64 = 0i64;
        for &x in (&(s.site_sources)[(sources) as usize..((sources).wrapping_add(((site.count) as i64))) as usize])[..].iter() {
            let mut kind: i64 = ((x.kind) as i64);
            let mut role: i64 = ((x.role) as i64);
            if (((((kind > 5i64) || (role > 5i64)) || (role < last)) || (((role == last) && (role != 0i64)) && (role != 3i64))) || ((x.cell && (role != 0i64)) && (role != 5i64))) {
                return { let _a10 = Error::Code; reject(c, _a10) };
            }
            if ((((kind == 0i64) && (x.index >= f.locals)) || ((kind == 1i64) && (x.index >= f.captures))) || (((kind != 0i64) && (kind != 1i64)) && (x.index != 0u32))) {
                return { let _a11 = Error::Code; reject(c, _a11) };
            }
            if (role == 1i64) {
                receivers = (receivers).wrapping_add(1i64);
            }
            last = role;
        }
        if (receivers != 1i64) {
            return { let _a12 = Error::Code; reject(c, _a12) };
        }
        previous = ((site.op) as i64);
        sources = (sources).wrapping_add(((site.count) as i64));
        records = (records).wrapping_add(((site.length) as i64));
    }
    return if ((sources == ((s.site_sources).len() as i64)) && (records == ((s.site_records).len() as i64))) {
        true
    } else { { let _a13 = Error::Code; reject(c, _a13) } };
}

pub fn direct_at(prefix: &[crate::source_vm::Ins], ops: &[crate::source_vm::Op], pc: i64) -> bool {
    if (pc >= ((prefix).len() as i64)) {
        return ops[((pc).wrapping_sub(((prefix).len() as i64))) as usize].direct_eval;
    }
    return match prefix[(pc) as usize] {
        crate::source_vm::Ins::DirectEval { .. } => true,
        _ => false,
    };
}

pub fn patterns_valid__Snapshot(s: &Snapshot, c: &mut Control, prefix: &[crate::source_vm::Ins]) -> bool {
    let mut count: i64 = (((prefix).len() as i64)).wrapping_add(((s.ops).len() as i64));
    if !({ let _a0 = (((s.patterns).len() as i64)).wrapping_add(((s.pattern_ops).len() as i64)); poll(c, _a0) }) {
        return false;
    }
    let mut literals: i64 = 0i64;
    for &ins in (prefix)[..].iter() {
        match ins {
            crate::source_vm::Ins::RegExpLiteral { .. } => {
                literals = (literals).wrapping_add(1i64);
            },
            _ => {
            },
        }
    }
    for &op in (s.ops)[..].iter() {
        if (op.code == 115u8) {
            literals = (literals).wrapping_add(1i64);
        }
    }
    let mut ops: i64 = 0i64;
    let mut previous: i64 = -1i64;
    let mut last_literal: i64 = -1i64;
    let mut found: i64 = 0i64;
    for &p in (s.patterns)[..].iter() {
        if (((((p.op) as i64) < previous) || (((p.op) as i64) > count)) || (p.literal && (((((p.op) as i64) == count) || ({ let _a1 = ((p.op) as i64); opcode_at(prefix, &(s.ops)[..], _a1) } != 115u8)) || (((p.op) as i64) <= last_literal)))) {
            return { let _a2 = Error::Code; reject(c, _a2) };
        }
        if p.literal {
            last_literal = ((p.op) as i64);
            found = (found).wrapping_add(1i64);
        }
        previous = ((p.op) as i64);
        let mut total: i64 = ((((p.instructions).wrapping_add(p.members)).wrapping_add(p.names)) as i64);
        if (((((p.start) as i64) != ops) || !(range(ops, total, ((s.pattern_ops).len() as i64)))) || !(range(((p.units) as i64), ((p.unit_count) as i64), ((s.code_units).len() as i64)))) {
            return { let _a3 = Error::Code; reject(c, _a3) };
        }
        if !(crate::program::pattern_valid(p, &(s.pattern_ops)[(ops) as usize..((ops).wrapping_add(total)) as usize], &(s.code_units)[(p.units) as usize..((p.units).wrapping_add(p.unit_count)) as usize])) {
            return { let _a4 = Error::Code; reject(c, _a4) };
        }
        ops = (ops).wrapping_add(total);
    }
    return if ((ops == ((s.pattern_ops).len() as i64)) && (found == literals)) {
        true
    } else { { let _a5 = Error::Code; reject(c, _a5) } };
}

pub fn opcode_at(prefix: &[crate::source_vm::Ins], ops: &[crate::source_vm::Op], pc: i64) -> u8 {
    if (pc >= ((prefix).len() as i64)) {
        return ops[((pc).wrapping_sub(((prefix).len() as i64))) as usize].code;
    }
    let (mut op, _, _) = crate::source_vm::op_parts(prefix[(pc) as usize]);
    return op;
}

pub fn slot_value__Snapshot(s: &Snapshot, mut v: crate::value::Value) -> bool {
    return match crate::value::parts(v) {
        crate::value::ValueParts::Accessor { a: a__a, } => {
            struct _Payload { a: u32, }
            let a = _Payload { a: a__a, };
            range(((a.a) as i64), 1i64, ((s.accessors).len() as i64))
        },
        _ => value__Snapshot(s, v, false, false),
    };
}

pub fn same_units__Snapshot(s: &Snapshot, mut r: crate::source_vm::Str, units: &[u16]) -> bool {
    if r.wide {
        return (&(&(s.units)[(r.start) as usize..((r.start).wrapping_add(r.len)) as usize])[..] == &(units)[..]);
    }
    for (_i0, &b) in (&(s.latin1)[(r.start) as usize..((r.start).wrapping_add(r.len)) as usize])[..].iter().enumerate() {
        let i: i64 = _i0 as i64;
        if (units[(i) as usize] != ((b) as u16)) {
            return false;
        }
    }
    return true;
}

pub fn key_value__Snapshot(s: &Snapshot, mut k: crate::value::Value) -> bool {
    return match crate::value::parts(k) {
        crate::value::ValueParts::String { s: x__s, } => {
            struct _Payload { s: u32, }
            let x = _Payload { s: x__s, };
            (range(((x.s) as i64), 1i64, ((s.strings).len() as i64)) && s.strings[(x.s) as usize].key)
        },
        crate::value::ValueParts::Symbol { s: x__s, } => {
            struct _Payload { s: u32, }
            let x = _Payload { s: x__s, };
            { let _a0 = ((x.s) as i64); crate::source_vm::symbol_payload(&(s.nodes)[..], _a0) }
        },
        _ => false,
    };
}

pub fn utf8(bytes: &[u8]) -> bool {
    let mut remaining: i64 = 0i64;
    let mut cp: i64 = 0i64;
    let mut minimum: i64 = 0i64;
    for &byte in (bytes)[..].iter() {
        if (remaining == 0i64) {
            if (byte < 128u8) {
                continue;
            }
            if ((byte >= 194u8) && (byte <= 223u8)) {
                remaining = 1i64;
                cp = (((byte & 31u8)) as i64);
                minimum = 128i64;
            } else if ((byte >= 224u8) && (byte <= 239u8)) {
                remaining = 2i64;
                cp = (((byte & 15u8)) as i64);
                minimum = 2048i64;
            } else if ((byte >= 240u8) && (byte <= 244u8)) {
                remaining = 3i64;
                cp = (((byte & 7u8)) as i64);
                minimum = 65536i64;
            } else {
                return false;
            }
        } else {
            if ((byte & 192u8) != 128u8) {
                return false;
            }
            cp = ((cp).wrapping_mul(64i64)).wrapping_add((((byte & 63u8)) as i64));
            remaining = (remaining).wrapping_sub(1i64);
            if ((remaining == 0i64) && (((cp < minimum) || (cp > 1114111i64)) || ((cp >= 55296i64) && (cp <= 57343i64)))) {
                return false;
            }
        }
    }
    return (remaining == 0i64);
}

pub fn valid_location(bytes: &[u8], sources: &[crate::source_vm::SourceRange], mut site: crate::source_vm::Location) -> bool {
    if (((site.source) as i64) >= ((sources).len() as i64)) {
        return false;
    }
    let mut r: crate::source_vm::SourceRange = sources[(site.source) as usize];
    if ((!(crate::source_vm::source_row_ok(r, ((bytes).len() as i64))) || (site.start > site.end)) || (site.end > r.count)) {
        return false;
    }
    if !(crate::source_vm::has_text(r)) {
        return true;
    }
    let text: &[u8] = &(bytes)[(r.start) as usize..((r.start).wrapping_add(r.count)) as usize];
    return ({ let _a0 = ((site.start) as i64); crate::program::boundary(text, _a0) } && { let _a1 = ((site.end) as i64); crate::program::boundary(text, _a1) });
}

pub fn shared_regexp_layout__Snapshot(s: &Snapshot, mut n: crate::source_vm::Node) -> bool {
    let mut t: i64 = crate::realm::regexp_template_row();
    if ((((((n.kind != 34i8) || !(crate::source_vm::immutable(&n))) || !(crate::source_vm::non_extensible(&n))) || crate::source_vm::initialized(&n)) || (t >= ((s.nodes).len() as i64))) || (((n.function) as i64) >= ((s.patterns).len() as i64))) {
        return false;
    }
    return ((((((((crate::source_vm::shape_id(&n) == crate::source_vm::shape_id(&s.nodes[(t) as usize])) && (crate::source_vm::key_count(&n) == 1u32)) && (n.keys == 0u32)) && ({ let _a0: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a0, &(s.extras)[..]) } == 0u32)) && crate::source_vm::same_bits({ let _a1: crate::source_vm::Node = *(&n); crate::source_vm::proto(&_a1, &(s.extras)[..]) }, crate::value::object(crate::realm::regexp_prototype_row()))) && crate::source_vm::same_bits(n.namespace_value, crate::value::number(0.0f64))) && crate::value::is_undefined({ let _a2: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a2, &(s.extras)[..]) })) && !(crate::regexp_object::stateful_pattern(&s.patterns[(n.function) as usize])));
}

pub fn struct_row__Snapshot(s: &Snapshot, mut n: crate::source_vm::Node) -> bool {
    if (!(crate::value::is_object(n.value)) || (((crate::value::id(n.value)) as i64) >= ((s.nodes).len() as i64))) {
        return false;
    }
    let mut t: crate::source_vm::Node = s.nodes[(crate::value::id(n.value)) as usize];
    if (((t.kind != 31i8) || (n.count != (t.count / 2u32))) || (crate::source_vm::immutable(&n) == (t.length == 2u32))) {
        return false;
    }
    let mut record: bool = (t.length == 1u32);
    if ((!(crate::value::is_null(n.namespace_value)) && !((record && { let _a0 = n.namespace_value; map_row__Snapshot(s, _a0) }))) || (!(crate::value::is_undefined({ let _a1: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a1, &(s.extras)[..]) })) && !((record && { let _a2 = { let _a3: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a3, &(s.extras)[..]) }; map_row__Snapshot(s, _a2) })))) {
        return false;
    }
    return ((((((((crate::source_vm::implicit_parent(&n) && (n.keys == 0u32)) && (crate::source_vm::key_count(&n) == 0u32)) && ({ let _a4: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a4, &(s.extras)[..]) } == 0u32)) && (crate::source_vm::shape_id(&n) == 0u32)) && (n.function == 0u32)) && (n.length == 0u32)) && !(crate::source_vm::initialized(&n))) && !(crate::source_vm::non_extensible(&n)));
}

pub fn map_row__Snapshot(s: &Snapshot, mut v: crate::value::Value) -> bool {
    return ((crate::value::is_object(v) && (((crate::value::id(v)) as i64) < ((s.nodes).len() as i64))) && (s.nodes[(crate::value::id(v)) as usize].kind == 7i8));
}

pub fn registered__Snapshot(s: &Snapshot, mut v: crate::value::Value) -> bool {
    let mut r: i64 = crate::source_vm::symbol_node(v);
    return ((((r >= 0i64) && (r < ((s.nodes).len() as i64))) && (s.nodes[(r) as usize].kind == 28i8)) && crate::source_vm::initialized(&s.nodes[(r) as usize]));
}

pub const fn callable_kind(kind: i64) -> bool {
    return ((((kind == 2i64) || (kind == 4i64)) || (kind == 24i64)) || (kind == 25i64));
}

pub fn iterator_valid__Snapshot(s: &Snapshot, n: &crate::source_vm::Node) -> bool {
    if (((n.count != 0u32) || (n.start != 0u32)) || (n.function > 9u32)) {
        return false;
    }
    if (n.function == 9u32) {
        if (n.length > 3u32) {
            return false;
        }
        if crate::value::is_undefined(n.value) {
            return crate::value::is_null(n.namespace_value);
        }
        return ({ let _a0 = n.value; object_of__Snapshot(s, _a0, -1i64) } && ({ let _a1 = n.namespace_value; string_units__Snapshot(s, _a1) } >= 0i64));
    }
    if (crate::iterators::map_iteration(((n.function) as i64)) || crate::iterators::set_iteration(((n.function) as i64))) {
        if (!(crate::collections::collection_position(n.namespace_value)) || (n.length != 0u32)) {
            return false;
        }
        if crate::value::is_undefined(n.value) {
            return true;
        }
        return (({ let _a2 = n.value; object_of__Snapshot(s, _a2, 35i64) } && (s.nodes[(crate::value::id(n.value)) as usize].length == if crate::iterators::map_iteration(((n.function) as i64)) {
            0u32
        } else { 1u32 })) && (crate::value::num(n.namespace_value) <= crate::value::num(s.nodes[(crate::value::id(n.value)) as usize].namespace_value)));
    }
    return (crate::value::is_undefined(n.value) || if (n.function == 3u32) {
        crate::value::is_string(n.value)
    } else { { let _a3 = n.value; object_of__Snapshot(s, _a3, -1i64) } });
}

pub fn object_of__Snapshot(s: &Snapshot, mut v: crate::value::Value, kind: i64) -> bool {
    return ((crate::value::is_object(v) && (((crate::value::id(v)) as i64) < ((s.nodes).len() as i64))) && ((kind == -1i64) || (((s.nodes[(crate::value::id(v)) as usize].kind) as i64) == kind)));
}

pub fn string_units__Snapshot(s: &Snapshot, mut v: crate::value::Value) -> i64 {
    return if (crate::value::is_string(v) && (((crate::value::sid(v)) as i64) < ((s.strings).len() as i64))) {
        ((s.strings[(crate::value::sid(v)) as usize].len) as i64)
    } else { -1i64 };
}

pub fn cont_is__Snapshot(s: &Snapshot, r: u32, kind: i64) -> bool {
    return ((((r) as i64) < ((s.conts).len() as i64)) && (cont_kind(bbp_rt::idx_nobc(&(s.conts)[..], (r) as usize)) == kind));
}

pub fn cont_kind(mut c: crate::continuations::Cont) -> i64 {
    return match c {
        crate::continuations::Cont::Activation { .. } => 0i64,
        crate::continuations::Cont::Saved { .. } => 1i64,
        crate::continuations::Cont::Promise { .. } => 2i64,
        crate::continuations::Cont::Reaction { .. } => 3i64,
        crate::continuations::Cont::Frame { .. } => 4i64,
    };
}

pub fn argument_links__Snapshot(s: &Snapshot, n: &crate::source_vm::Node, row: i64, c: &mut Control) -> bool {
    if ((n.kind == 14i8) && !(crate::value::is_null(n.namespace_value))) {
        if !({ let _a0 = n.namespace_value; object_of__Snapshot(s, _a0, 26i64) }) {
            return false;
        }
        let mut m: crate::source_vm::Node = s.nodes[(crate::value::id(n.namespace_value)) as usize];
        if ((!((crate::value::is_object(m.value) && (((crate::value::id(m.value)) as i64) == row))) || !(range(((m.start) as i64), ((m.count) as i64), ((s.values).len() as i64)))) || !({ let _a1 = ((m.count) as i64); poll(c, _a1) })) {
            return false;
        }
        for (_i2, &v) in (&(s.values)[(m.start) as usize..((m.start).wrapping_add(m.count)) as usize])[..].iter().enumerate() {
            let i: i64 = _i2 as i64;
            if crate::value::is_undefined(v) {
                continue;
            }
            if !(object_of__Snapshot(s, v, 27i64)) {
                return false;
            }
            let mut cell: crate::source_vm::Node = s.nodes[(crate::value::id(v)) as usize];
            if (!((crate::value::is_object(cell.value) && (((crate::value::id(cell.value)) as i64) == row))) || (((cell.length) as i64) != i)) {
                return false;
            }
        }
    }
    if (n.kind == 26i8) {
        if ((((!({ let _a3 = n.value; object_of__Snapshot(s, _a3, 14i64) }) || !(crate::value::is_null(n.namespace_value))) || (n.function != 0u32)) || (n.length != 0u32)) || crate::source_vm::initialized(n)) {
            return false;
        }
        let mut o: crate::source_vm::Node = s.nodes[(crate::value::id(n.value)) as usize];
        if !((crate::value::is_object(o.namespace_value) && (((crate::value::id(o.namespace_value)) as i64) == row))) {
            return false;
        }
    }
    if (n.kind == 27i8) {
        if ((((!(crate::source_vm::initialized(n)) || crate::source_vm::immutable(n)) || (n.start != 0u32)) || (n.count != 0u32)) || !({ let _a4 = n.value; object_of__Snapshot(s, _a4, 14i64) })) {
            return false;
        }
        let mut o: crate::source_vm::Node = s.nodes[(crate::value::id(n.value)) as usize];
        if !({ let _a5 = o.namespace_value; object_of__Snapshot(s, _a5, 26i64) }) {
            return false;
        }
        let mut m: crate::source_vm::Node = s.nodes[(crate::value::id(o.namespace_value)) as usize];
        if (((n.length >= m.count) || !(range(((m.start) as i64), ((m.count) as i64), ((s.values).len() as i64)))) || !(range(((o.start) as i64), ((o.count) as i64), ((s.values).len() as i64)))) {
            return false;
        }
        let mut entry: crate::value::Value = s.values[((m.start).wrapping_add(n.length)) as usize];
        if !((crate::value::is_object(entry) && (((crate::value::id(entry)) as i64) == row))) {
            return false;
        }
        let mut present: bool = ((n.length < o.count) && !(crate::value::is_hole(s.values[((o.start).wrapping_add(n.length)) as usize])));
        if crate::value::is_null(n.namespace_value) {
            return present;
        }
        return ((!(present) && { let _a6 = n.namespace_value; key_value__Snapshot(s, _a6) }) && { let _a7 = n.namespace_value; let _a8 = ((n.length) as i64); index_text__Snapshot(s, _a7, _a8) });
    }
    return true;
}

pub fn index_text__Snapshot(s: &Snapshot, mut k: crate::value::Value, i: i64) -> bool {
    if !(crate::value::is_string(k)) {
        return false;
    }
    let mut h: crate::source_vm::Str = s.strings[(crate::value::sid(k)) as usize];
    if (((h.wide || (h.len == 0u32)) || (h.len > 10u32)) || !(range(((h.start) as i64), ((h.len) as i64), ((s.latin1).len() as i64)))) {
        return false;
    }
    let mut v: i64 = 0i64;
    for (_i0, &b) in (&(s.latin1)[(h.start) as usize..((h.start).wrapping_add(h.len)) as usize])[..].iter().enumerate() {
        let j: i64 = _i0 as i64;
        if (((b < 48u8) || (b > 57u8)) || (((j == 0i64) && (b == 48u8)) && (h.len > 1u32))) {
            return false;
        }
        v = (((v).wrapping_mul(10i64)).wrapping_add(((b) as i64))).wrapping_sub(48i64);
    }
    return (v == i);
}

pub fn routes_row__Snapshot(s: &Snapshot, mut n: crate::source_vm::Node, c: &mut Control) -> bool {
    if crate::value::is_undefined(n.value) {
        return true;
    }
    if (((n.length != 1u32) || !(crate::value::is_object(n.value))) || (((crate::value::id(n.value)) as i64) >= ((s.nodes).len() as i64))) {
        return false;
    }
    let mut r: crate::source_vm::Node = s.nodes[(crate::value::id(n.value)) as usize];
    if ((((r.kind != 6i8) || (r.count != if (n.kind == 7i8) {
        (n.count / 2u32)
    } else { n.count })) || !(range(((r.start) as i64), ((r.count) as i64), ((s.values).len() as i64)))) || !({ let _a0 = ((r.count) as i64); poll(c, _a0) })) {
        return false;
    }
    for &v in (&(s.values)[(r.start) as usize..((r.start).wrapping_add(r.count)) as usize])[..].iter() {
        if (!(crate::value::is_undefined(v)) && !((((crate::value::is_number(v) && (crate::value::num(v) >= 0.0f64)) && (crate::value::num(v) < 34359738368.0f64)) && (crate::value::num(v) == crate::gs_std_math::trunc__f64(crate::value::num(v)))))) {
            return false;
        }
    }
    return true;
}

pub fn collection_holes__Snapshot(s: &Snapshot, n: &crate::source_vm::Node, c: &mut Control) -> i64 {
    if (((n.length > 3u32) || !(crate::value::is_number(n.value))) || !(crate::collections::collection_position(n.namespace_value))) {
        return -1i64;
    }
    let mut size_value: f64 = crate::value::num(n.value);
    if (!(((size_value >= 0.0f64) && (size_value <= 4294967295.0f64))) || (crate::gs_std_math::trunc__f64(size_value) != size_value)) {
        return -1i64;
    }
    let mut size: i64 = ((size_value) as i64);
    let mut used: i64 = ((n.function) as i64);
    let mut count: i64 = ((n.count) as i64);
    if (count == 0i64) {
        return if ((used == 0i64) && (size == 0i64)) {
            0i64
        } else { -1i64 };
    }
    let mut flavor: i64 = ((n.length) as i64);
    let mut stride: i64 = crate::collections::entry_stride(flavor);
    if (bbp_rt::euclid_mod(count, (stride).wrapping_add(2i64)) != 0i64) {
        return -1i64;
    }
    let mut capacity: i64 = (count / (stride).wrapping_add(2i64));
    if ((((capacity < crate::collections::collection_minimum()) || ((capacity & (capacity).wrapping_sub(1i64)) != 0i64)) || (used > capacity)) || (size > used)) {
        return -1i64;
    }
    let mut start: i64 = ((n.start) as i64);
    let run: &[crate::value::Value] = &(s.values)[(start) as usize..((start).wrapping_add(count)) as usize];
    let mut holes: i64 = 0i64;
    let mut live: i64 = 0i64;
    let mut previous: f64 = -1.0f64;
    for i in 0i64..(capacity) {
        let mut k: crate::value::Value = run[((i).wrapping_mul(stride)) as usize];
        let mut v: crate::value::Value = if crate::collections::valued_flavor(flavor) {
            run[(((i).wrapping_mul(stride)).wrapping_add(1i64)) as usize]
        } else { crate::value::js_hole() };
        let mut position: crate::value::Value = run[((((i).wrapping_mul(stride)).wrapping_add(stride)).wrapping_sub(1i64)) as usize];
        if (i >= used) {
            for j in 0i64..(stride) {
                if !(crate::value::is_hole(run[(((i).wrapping_mul(stride)).wrapping_add(j)) as usize])) {
                    return -1i64;
                }
            }
            holes = (holes).wrapping_add(stride);
            continue;
        }
        if ((!(crate::collections::collection_position(position)) || (crate::value::num(position) <= previous)) || (crate::value::num(position) >= crate::value::num(n.namespace_value))) {
            return -1i64;
        }
        previous = crate::value::num(position);
        if crate::value::is_hole(k) {
            if !(crate::value::is_hole(v)) {
                return -1i64;
            }
            holes = (holes).wrapping_add((stride).wrapping_sub(1i64));
            continue;
        }
        if ((crate::value::is_accessor(k) || ((crate::value::is_number(k) && (crate::value::num(k) == 0.0f64)) && ((1.0f64 / crate::value::num(k)) < 0.0f64))) || (crate::collections::valued_flavor(flavor) && (crate::value::is_hole(v) || crate::value::is_accessor(v)))) {
            return -1i64;
        }
        if ((crate::collections::weak_flavor(flavor) && !(crate::value::is_object(k))) && (!(crate::value::is_symbol(k)) || registered__Snapshot(s, k))) {
            return -1i64;
        }
        live = (live).wrapping_add(1i64);
    }
    if (live != size) {
        return -1i64;
    }
    let mut seen: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
    (seen).resize_with_val((used) as usize, false);
    let mut indexed: i64 = 0i64;
    for j in 0i64..((2i64).wrapping_mul(capacity)) {
        let mut x: crate::value::Value = run[(((capacity).wrapping_mul(stride)).wrapping_add(j)) as usize];
        if crate::value::is_hole(x) {
            holes = (holes).wrapping_add(1i64);
            continue;
        }
        if !(crate::value::is_number(x)) {
            return -1i64;
        }
        let mut p: f64 = crate::value::num(x);
        if (!(((p >= 0.0f64) && (p < ((used) as f64)))) || (crate::gs_std_math::trunc__f64(p) != p)) {
            return -1i64;
        }
        let mut at: i64 = ((p) as i64);
        if seen[(at) as usize] {
            return -1i64;
        }
        seen[(at) as usize] = true;
        if !(crate::value::is_hole(run[((at).wrapping_mul(stride)) as usize])) {
            indexed = (indexed).wrapping_add(1i64);
        }
    }
    if (indexed != live) {
        return -1i64;
    }
    let mut mask: i64 = ((2i64).wrapping_mul(capacity)).wrapping_sub(1i64);
    for j in 0i64..((2i64).wrapping_mul(capacity)) {
        let mut x: crate::value::Value = run[(((capacity).wrapping_mul(stride)).wrapping_add(j)) as usize];
        if crate::value::is_hole(x) {
            continue;
        }
        let mut k: crate::value::Value = run[((((crate::value::num(x)) as i64)).wrapping_mul(stride)) as usize];
        if crate::value::is_hole(k) {
            continue;
        }
        let mut at: i64 = (((collection_key_hash__Snapshot(s, k)) as i64) & mask);
        while (at != j) {
            if !(poll(c, 1i64)) {
                return -2i64;
            }
            let mut y: crate::value::Value = run[(((capacity).wrapping_mul(stride)).wrapping_add(at)) as usize];
            if crate::value::is_hole(y) {
                return -1i64;
            }
            let mut other: crate::value::Value = run[((((crate::value::num(y)) as i64)).wrapping_mul(stride)) as usize];
            if (!(crate::value::is_hole(other)) && same_collection_key__Snapshot(s, other, k)) {
                return -1i64;
            }
            at = ((at).wrapping_add(1i64) & mask);
        }
    }
    return holes;
}

pub fn collection_key_hash__Snapshot(s: &Snapshot, mut k: crate::value::Value) -> u32 {
    return match crate::value::parts(k) {
        crate::value::ValueParts::String { s: x__s, } => {
            struct _Payload { s: u32, }
            let x = _Payload { s: x__s, };
            crate::collections::string_entry_hash({ let _a0 = s.strings[(x.s) as usize]; key_hash__Snapshot(s, _a0) })
        },
        crate::value::ValueParts::BigInt { b: x__b, } => {
            struct _Payload { b: u32, }
            let x = _Payload { b: x__b, };
            crate::collections::string_entry_hash({ let _a1 = s.strings[(x.b) as usize]; key_hash__Snapshot(s, _a1) })
        },
        crate::value::ValueParts::Object { o: x__o, } => {
            struct _Payload { o: u32, }
            let x = _Payload { o: x__o, };
            {
                let mut n: crate::source_vm::Node = s.nodes[(x.o) as usize];
                if ((((n.kind != 10i8) || crate::source_vm::initialized(&n)) || !(crate::value::is_string(n.value))) || (!(crate::value::is_null(n.namespace_value)) && !(crate::value::is_string(n.namespace_value)))) {
                    crate::collections::plain_entry_hash(k)
                } else { crate::collections::keyword_entry_hash({ let _a2 = s.strings[(crate::value::sid(n.value)) as usize]; key_hash__Snapshot(s, _a2) }, crate::value::is_string(n.namespace_value), if crate::value::is_string(n.namespace_value) {
                        { let _a3 = s.strings[(crate::value::sid(n.namespace_value)) as usize]; key_hash__Snapshot(s, _a3) }
                    } else { 0u32 }) }
            }
        },
        _ => crate::collections::plain_entry_hash(k),
    };
}

pub fn key_hash__Snapshot(s: &Snapshot, mut r: crate::source_vm::Str) -> u32 {
    let mut h: u32 = 2166136261u32;
    if r.wide {
        for &u in (&(s.units)[(r.start) as usize..((r.start).wrapping_add(r.len)) as usize])[..].iter() {
            h = ((h ^ ((u) as u32))).wrapping_mul(16777619u32);
        }
    } else { { for &b in (&(s.latin1)[(r.start) as usize..((r.start).wrapping_add(r.len)) as usize])[..].iter() {
            h = ((h ^ ((b) as u32))).wrapping_mul(16777619u32);
        } } }
    return h;
}

pub fn same_collection_key__Snapshot(s: &Snapshot, mut a: crate::value::Value, mut b: crate::value::Value) -> bool {
    return match crate::value::parts(a) {
        crate::value::ValueParts::Number { v: x__v, } => {
            struct _Payload { v: f64, }
            let x = _Payload { v: x__v, };
            (crate::value::is_number(b) && ((x.v == crate::value::num(b)) || ((x.v != x.v) && (crate::value::num(b) != crate::value::num(b)))))
        },
        crate::value::ValueParts::String { .. } => (crate::value::is_string(b) && same_strings__Snapshot(s, a, b)),
        crate::value::ValueParts::BigInt { .. } => (crate::value::is_bigint(b) && { let _a0 = crate::bigint::big_raw(a); let _a1 = crate::bigint::big_raw(b); same_strings__Snapshot(s, _a0, _a1) }),
        crate::value::ValueParts::Object { o: x__o, } => {
            struct _Payload { o: u32, }
            let x = _Payload { o: x__o, };
            (crate::value::is_object(b) && ((x.o == crate::value::id(b)) || (((({ let _a2 = ((x.o) as i64); keyword_row__Snapshot(s, _a2) } && { let _a3 = ((crate::value::id(b)) as i64); keyword_row__Snapshot(s, _a3) }) && { let _a4 = s.nodes[(x.o) as usize].value; let _a5 = s.nodes[(crate::value::id(b)) as usize].value; same_strings__Snapshot(s, _a4, _a5) }) && (crate::value::is_string(s.nodes[(x.o) as usize].namespace_value) == crate::value::is_string(s.nodes[(crate::value::id(b)) as usize].namespace_value))) && (!(crate::value::is_string(s.nodes[(x.o) as usize].namespace_value)) || { let _a6 = s.nodes[(x.o) as usize].namespace_value; let _a7 = s.nodes[(crate::value::id(b)) as usize].namespace_value; same_strings__Snapshot(s, _a6, _a7) }))))
        },
        crate::value::ValueParts::Symbol { s: x__s, } => {
            struct _Payload { s: u32, }
            let x = _Payload { s: x__s, };
            (crate::value::is_symbol(b) && (((x.s) as i64) == crate::value::symbol_index(b)))
        },
        crate::value::ValueParts::Bool { v: x__v, } => {
            struct _Payload { v: bool, }
            let x = _Payload { v: x__v, };
            (crate::value::is_bool(b) && (x.v == crate::value::flag(b)))
        },
        crate::value::ValueParts::Undefined => crate::value::is_undefined(b),
        crate::value::ValueParts::Null => crate::value::is_null(b),
        _ => false,
    };
}

pub fn same_strings__Snapshot(s: &Snapshot, mut a: crate::value::Value, mut b: crate::value::Value) -> bool {
    if (crate::value::sid(a) == crate::value::sid(b)) {
        return true;
    }
    let mut x: crate::source_vm::Str = s.strings[(crate::value::sid(a)) as usize];
    let mut y: crate::source_vm::Str = s.strings[(crate::value::sid(b)) as usize];
    if (x.len != y.len) {
        return false;
    }
    for i in 0u32..(x.len) {
        if (unit_at__Snapshot(s, x, ((i) as i64)) != unit_at__Snapshot(s, y, ((i) as i64))) {
            return false;
        }
    }
    return true;
}

pub fn keyword_row__Snapshot(s: &Snapshot, o: i64) -> bool {
    let mut n: crate::source_vm::Node = s.nodes[(o) as usize];
    return ((((n.kind == 10i8) && !(crate::source_vm::initialized(&n))) && crate::value::is_string(n.value)) && (crate::value::is_null(n.namespace_value) || crate::value::is_string(n.namespace_value)));
}

pub fn elements(n: &crate::source_vm::Node) -> bool {
    return ((crate::source_vm::indexed(n) || (n.kind == 14i8)) || (n.kind == 1i8));
}

pub fn private_owners__Snapshot(s: &Snapshot, c: &mut Control, owners: i64, rows: i64) -> bool {
    if (owners != rows) {
        return { let _a0 = Error::Link; reject(c, _a0) };
    }
    if (((s.nodes).len() as i64) > (c.bytes).wrapping_sub(footprint__Snapshot(s))) {
        return { let _a1 = Error::Bytes; reject(c, _a1) };
    }
    if !({ let _a2 = ((s.nodes).len() as i64); poll(c, _a2) }) {
        return false;
    }
    c.validation_peak = crate::gs_std_std::max__i64(c.validation_peak, ((s.nodes).len() as i64));
    let mut owned: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    { let _rn3 = (((s.nodes).len() as i64)) as usize; let _rv4 = 0u8; (owned).resize_with_val(_rn3, _rv4) };
    for &n in (s.nodes)[..].iter() {
        if !(poll(c, 1i64)) {
            return false;
        }
        if (!(crate::value::is_object({ let _a5: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a5, &(s.extras)[..]) })) || (s.nodes[(crate::value::id({ let _a6: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a6, &(s.extras)[..]) })) as usize].kind != 29i8)) {
            continue;
        }
        if (owned[(crate::value::id({ let _a7: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a7, &(s.extras)[..]) })) as usize] != 0u8) {
            return { let _a8 = Error::Link; reject(c, _a8) };
        }
        { let _ix9 = (crate::value::id({ let _a11: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a11, &(s.extras)[..]) })) as usize; let _rhs10 = 1u8; owned[_ix9] = _rhs10; }
    }
    return true;
}

pub fn memo_ranges__Snapshot(s: &Snapshot, c: &mut Control) -> bool {
    if (((s.values).len() as i64) > (c.bytes).wrapping_sub(footprint__Snapshot(s))) {
        return { let _a0 = Error::Bytes; reject(c, _a0) };
    }
    if !({ let _a1 = (((s.values).len() as i64)).wrapping_add(array_image__cref_Snapshot(s).omitted); poll(c, _a1) }) {
        return false;
    }
    c.validation_peak = crate::gs_std_std::max__i64(c.validation_peak, ((s.values).len() as i64));
    let mut used: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    { let _rn2 = (((s.values).len() as i64)) as usize; let _rv3 = 0u8; (used).resize_with_val(_rn2, _rv3) };
    for &n in (s.nodes)[..].iter() {
        if !(poll(c, 1i64)) {
            return false;
        }
        if shaped(&n) {
            if !(range(((n.keys) as i64), (({ let _a4: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a4, &(s.extras)[..]) }) as i64), ((s.values).len() as i64))) {
                return { let _a5 = Error::Link; reject(c, _a5) };
            }
            if !({ let _a6 = (({ let _a7: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a7, &(s.extras)[..]) }) as i64); poll(c, _a6) }) {
                return false;
            }
            for slot in (n.keys)..((n.keys).wrapping_add({ let _a8: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a8, &(s.extras)[..]) })) {
                if (used[(slot) as usize] != 0u8) {
                    return { let _a9 = Error::Link; reject(c, _a9) };
                }
                used[(slot) as usize] = 2u8;
            }
        }
        if !(has_values(&n)) {
            continue;
        }
        if !({ let _a10 = ((n.count) as i64); poll(c, _a10) }) {
            return false;
        }
        for slot in (((n.start) as i64))..((((n.start) as i64)).wrapping_add({ let _a11: crate::source_vm::Node = *(&n); crate::source_vm::element_width(&_a11, &(s.values)[..]) })) {
            if ((((((n.kind == 15i8) || elements(&n)) || (n.kind == 26i8)) || (n.kind == 33i8)) || ((n.kind == 32i8) && !(crate::source_vm::immutable(&n)))) || (n.kind == 35i8)) {
                if (used[(slot) as usize] != 0u8) {
                    return { let _a12 = Error::Link; reject(c, _a12) };
                }
                used[(slot) as usize] = 2u8;
            } else {
                if (used[(slot) as usize] == 2u8) {
                    return { let _a13 = Error::Link; reject(c, _a13) };
                }
                used[(slot) as usize] = 1u8;
            }
        }
    }
    return true;
}

pub fn property_model__Snapshot(s: &Snapshot, c: &mut Control) -> bool {
    if !({ let _a0 = ((((s.shapes).len() as i64)).wrapping_add(((s.accessors).len() as i64))).wrapping_add(((s.keys).len() as i64)); poll(c, _a0) }) {
        return false;
    }
    for (_i1, &e) in (s.shapes)[..].iter().enumerate() {
        let r: i64 = _i1 as i64;
        if (r == 0i64) {
            if ((((((e.parent != 0u32) || !(crate::value::is_undefined(e.key))) || (e.attrs != 0u8)) || (e.count != 0u32)) || (e.sibling != crate::value::no_row())) || ((e.child != crate::value::no_row()) && !(range(((e.child) as i64), 1i64, ((s.shapes).len() as i64))))) {
                return { let _a2 = Error::Link; reject(c, _a2) };
            }
            continue;
        }
        if ((((((e.parent) as i64) >= r) || !({ let _a3 = e.key; key_value__Snapshot(s, _a3) })) || (e.attrs > 7u8)) || (e.count != (s.shapes[(e.parent) as usize].count).wrapping_add(1u32))) {
            return { let _a4 = Error::Link; reject(c, _a4) };
        }
        if ((e.sibling != crate::value::no_row()) && ((((e.sibling) as i64) >= r) || (s.shapes[(e.sibling) as usize].parent != e.parent))) {
            return { let _a5 = Error::Link; reject(c, _a5) };
        }
        if ((e.child != crate::value::no_row()) && (((((e.child) as i64) <= r) || (((e.child) as i64) >= ((s.shapes).len() as i64))) || (((s.shapes[(e.child) as usize].parent) as i64) != r))) {
            return { let _a6 = Error::Link; reject(c, _a6) };
        }
    }
    if (((((s.shapes).len() as i64) > 0i64) && (s.shapes[(0i64) as usize].child != crate::value::no_row())) && (s.shapes[(s.shapes[(0i64) as usize].child) as usize].parent != 0u32)) {
        return { let _a7 = Error::Link; reject(c, _a7) };
    }
    for &p in (s.accessors)[..].iter() {
        if (!({ let _a8 = p.get; accessor_half__Snapshot(s, _a8) }) || !({ let _a9 = p.set; accessor_half__Snapshot(s, _a9) })) {
            return { let _a10 = Error::Link; reject(c, _a10) };
        }
    }
    if ((((s.keys).len() as i64) != 0i64) && ((((s.keys).len() as i64) < 64i64) || ((((s.keys).len() as i64) & (((s.keys).len() as i64)).wrapping_sub(1i64)) != 0i64))) {
        return { let _a11 = Error::Link; reject(c, _a11) };
    }
    let mut seen: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
    { let _rn12 = (((s.strings).len() as i64)) as usize; let _rv13 = false; (seen).resize_with_val(_rn12, _rv13) };
    let mut occupied: i64 = 0i64;
    for (_i14, &e) in (s.keys)[..].iter().enumerate() {
        let i: i64 = _i14 as i64;
        if (e.row == crate::value::no_row()) {
            continue;
        }
        if ((!(range(((e.row) as i64), 1i64, ((s.strings).len() as i64))) || !(s.strings[(e.row) as usize].key)) || seen[(e.row) as usize]) {
            return { let _a15 = Error::Link; reject(c, _a15) };
        }
        let mut r: crate::source_vm::Str = s.strings[(e.row) as usize];
        if !({ let _a16 = (((r.len).wrapping_add(1u32)) as i64); poll(c, _a16) }) {
            return false;
        }
        if (key_hash__Snapshot(s, r) != e.hash) {
            return { let _a17 = Error::Link; reject(c, _a17) };
        }
        let mut at: i64 = (((e.hash) as i64) & (((s.keys).len() as i64)).wrapping_sub(1i64));
        while (at != i) {
            if !(poll(c, 1i64)) {
                return false;
            }
            if (s.keys[(at) as usize].row == crate::value::no_row()) {
                return { let _a18 = Error::Link; reject(c, _a18) };
            }
            at = ((at).wrapping_add(1i64) & (((s.keys).len() as i64)).wrapping_sub(1i64));
        }
        { let _ix19 = (e.row) as usize; let _rhs20 = true; seen[_ix19] = _rhs20; }
        occupied = (occupied).wrapping_add(1i64);
    }
    let mut flagged: i64 = 0i64;
    for &r in (s.strings)[..].iter() {
        if r.key {
            flagged = (flagged).wrapping_add(1i64);
        }
    }
    if ((flagged != occupied) || ((2i64).wrapping_mul(occupied) > ((s.keys).len() as i64))) {
        return { let _a21 = Error::Link; reject(c, _a21) };
    }
    if !({ let _a22 = (2i64).wrapping_mul(((s.nodes).len() as i64)); poll(c, _a22) }) {
        return false;
    }
    let mut state: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    { let _rn23 = (((s.nodes).len() as i64)) as usize; let _rv24 = 0u8; (state).resize_with_val(_rn23, _rv24) };
    let mut path: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    for (_i25, &n) in (s.nodes)[..].iter().enumerate() {
        let i: i64 = _i25 as i64;
        let mut at: i64 = i;
        (path).clear();
        while (state[(at) as usize] == 0u8) {
            state[(at) as usize] = 1u8;
            (path).push(at);
            let mut p: crate::value::Value = { let _a26: crate::source_vm::Node = *(&s.nodes[(at) as usize]); crate::source_vm::proto(&_a26, &(s.extras)[..]) };
            if !(crate::value::is_object(p)) {
                break;
            }
            at = ((crate::value::id(p)) as i64);
            if (state[(at) as usize] == 1u8) {
                return { let _a27 = Error::Link; reject(c, _a27) };
            }
        }
        for &r in (path)[..].iter() {
            state[(r) as usize] = 2u8;
        }
    }
    return true;
}

pub fn accessor_half__Snapshot(s: &Snapshot, mut v: crate::value::Value) -> bool {
    return (crate::value::is_undefined(v) || (crate::value::is_object(v) && value__Snapshot(s, v, false, false)));
}

pub fn key_runs__Snapshot(s: &Snapshot, c: &mut Control) -> bool {
    if (((s.properties).len() as i64) > (c.bytes).wrapping_sub(footprint__Snapshot(s))) {
        return { let _a0 = Error::Bytes; reject(c, _a0) };
    }
    if !({ let _a1 = ((s.properties).len() as i64); poll(c, _a1) }) {
        return false;
    }
    c.validation_peak = crate::gs_std_std::max__i64(c.validation_peak, ((s.properties).len() as i64));
    let mut used: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
    { let _rn2 = (((s.properties).len() as i64)) as usize; let _rv3 = false; (used).resize_with_val(_rn2, _rv3) };
    let mut records: i64 = 0i64;
    for &n in (s.nodes)[..].iter() {
        if !({ let _a4 = (((1u32).wrapping_add({ let _a5: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a5, &(s.extras)[..]) })) as i64); poll(c, _a4) }) {
            return false;
        }
        if (((crate::source_vm::key_count(&n)) as i64) > ((({ let _a6: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a6, &(s.extras)[..]) }) as i64)).wrapping_add(if shaped(&n) {
            crate::source_vm::inline_slots__cref_Node(&n)
        } else { 0i64 })) {
            return { let _a7 = Error::Link; reject(c, _a7) };
        }
        if (!(shaped(&n)) && (crate::source_vm::shape_id(&n) != 0u32)) {
            return { let _a8 = Error::Link; reject(c, _a8) };
        }
        if shaped(&n) {
            if (((crate::source_vm::key_count(&n)) as i64) > crate::source_vm::shape_limit()) {
                return { let _a9 = Error::Link; reject(c, _a9) };
            }
            if ((((crate::source_vm::key_count(&n) == 1u32) && (crate::source_vm::inline_slots__cref_Node(&n) >= 2i64)) && !(crate::value::is_null(n.namespace_value))) && !(crate::value::is_undefined(n.namespace_value))) {
                return { let _a10 = Error::Link; reject(c, _a10) };
            }
            if ((!(range(((n.keys) as i64), (({ let _a11: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a11, &(s.extras)[..]) }) as i64), ((s.values).len() as i64))) || ((crate::source_vm::shape_id(&n) != 0u32) && !(range(((crate::source_vm::shape_id(&n)) as i64), 1i64, ((s.shapes).len() as i64))))) || (if (crate::source_vm::shape_id(&n) == 0u32) {
                0u32
            } else { s.shapes[(crate::source_vm::shape_id(&n)) as usize].count } != crate::source_vm::key_count(&n))) {
                return { let _a12 = Error::Link; reject(c, _a12) };
            }
            continue;
        }
        if (!(record_run(&n)) && ((crate::source_vm::key_count(&n) != 0u32) || ({ let _a13: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a13, &(s.extras)[..]) } != 0u32))) {
            return { let _a14 = Error::Link; reject(c, _a14) };
        }
        if crate::source_vm::form_storage(((n.kind) as i64)) {
            continue;
        }
        if !(range(((n.keys) as i64), (({ let _a15: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a15, &(s.extras)[..]) }) as i64), ((s.properties).len() as i64))) {
            return { let _a16 = Error::Link; reject(c, _a16) };
        }
        for row in (n.keys)..((n.keys).wrapping_add({ let _a17: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a17, &(s.extras)[..]) })) {
            if used[(row) as usize] {
                return { let _a18 = Error::Link; reject(c, _a18) };
            }
            used[(row) as usize] = true;
        }
        for row in (n.keys)..((n.keys).wrapping_add({ let _a19: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a19, &(s.extras)[..]) })) {
            let mut p: crate::source_vm::Property = s.properties[(row) as usize];
            let mut private: bool = ((n.kind == 29i8) && (((crate::source_vm::symbol_node(p.key) < 0i64) || (p.attrs > crate::source_vm::attr_writable())) || ((p.attrs != 0u8) && crate::value::is_accessor(p.value))));
            if if (row < (n.keys).wrapping_add(crate::source_vm::key_count(&n))) {
                (((private || !({ let _a20 = p.key; key_value__Snapshot(s, _a20) })) || !({ let _a21 = p.value; slot_value__Snapshot(s, _a21) })) || (p.attrs > 7u8))
            } else { ((!(crate::value::is_undefined(p.key)) || !(crate::value::is_undefined(p.value))) || (p.attrs != 0u8)) } {
                return { let _a22 = Error::Link; reject(c, _a22) };
            }
        }
        records = (records).wrapping_add((({ let _a23: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a23, &(s.extras)[..]) }) as i64));
    }
    return if (records <= s.header.property_rows) {
        true
    } else { { let _a24 = Error::Allocator; reject(c, _a24) } };
}

pub fn conts_valid__Snapshot(s: &Snapshot, c: &mut Control) -> bool {
    for &row in (s.conts)[..].iter() {
        if !(poll(c, 1i64)) {
            return false;
        }
        match row {
            crate::continuations::Cont::Activation { a: x__a, } => {
                struct _Payload { a: crate::continuations::Activation, }
                let x = _Payload { a: x__a, };
                if !({ let _a0 = x.a; activation_valid__Snapshot(s, _a0, c) }) {
                    return false;
                }
            },
            crate::continuations::Cont::Frame { f: x__f, } => {
                struct _Payload { f: crate::continuations::SavedFrame, }
                let x = _Payload { f: x__f, };
                {
                    let mut f: crate::continuations::SavedFrame = x.f;
                    if (((!({ let _a1 = f.callee; value__Snapshot(s, _a1, false, false) }) || !({ let _a2 = f.receiver; value__Snapshot(s, _a2, false, false) })) || !({ let _a3 = f.input; value__Snapshot(s, _a3, false, false) })) || !({ let _a4 = f.output; value__Snapshot(s, _a4, false, false) })) {
                        return { let _a5 = Error::Link; reject(c, _a5) };
                    }
                }
            },
            crate::continuations::Cont::Saved { h: x__h, } => {
                struct _Payload { h: crate::continuations::SavedHandler, }
                let x = _Payload { h: x__h, };
                if ((!({ let _a6 = x.h.value; value__Snapshot(s, _a6, false, false) }) || (x.h.pc < -1i64)) || ((x.h.kind == crate::source_vm::HandlerKind::Async) && (!(crate::value::is_object(x.h.value)) || (s.nodes[(crate::value::id(x.h.value)) as usize].kind != 21i8)))) {
                    return { let _a7 = Error::Link; reject(c, _a7) };
                }
            },
            crate::continuations::Cont::Promise { p: x__p, } => {
                struct _Payload { p: crate::continuations::PromiseState, }
                let x = _Payload { p: x__p, };
                {
                    let mut p: crate::continuations::PromiseState = x.p;
                    if (((((((p.state > 2u8) || !({ let _a8 = p.result; value__Snapshot(s, _a8, false, false) })) || !({ let _a9 = p.first; link_or_none__Snapshot(s, _a9, 3i64) })) || !({ let _a10 = p.last; link_or_none__Snapshot(s, _a10, 3i64) })) || ((p.first == crate::value::no_row()) != (p.last == crate::value::no_row()))) || ((p.state != 0u8) && (p.first != crate::value::no_row()))) || !({ let _a11 = p.activation; link_or_none__Snapshot(s, _a11, 0i64) })) {
                        return { let _a12 = Error::Link; reject(c, _a12) };
                    }
                    let mut at: u32 = p.first;
                    let mut tail: u32 = crate::value::no_row();
                    let mut steps: i64 = 0i64;
                    while (at != crate::value::no_row()) {
                        if !(poll(c, 1i64)) {
                            return false;
                        }
                        steps = (steps).wrapping_add(1i64);
                        if ((steps > ((s.conts).len() as i64)) || (((at) as i64) >= ((s.conts).len() as i64))) {
                            return { let _a13 = Error::Link; reject(c, _a13) };
                        }
                        tail = at;
                        match bbp_rt::idx_nobc(&(s.conts)[..], (at) as usize) {
                            crate::continuations::Cont::Reaction { r: y__r, } => {
                                struct _Payload { r: crate::continuations::Reaction, }
                                let y = _Payload { r: y__r, };
                                {
                                    at = y.r.next;
                                }
                            },
                            _ => {
                                return { let _a14 = Error::Link; reject(c, _a14) };
                            },
                        }
                    }
                    if (tail != p.last) {
                        return { let _a15 = Error::Link; reject(c, _a15) };
                    }
                }
            },
            crate::continuations::Cont::Reaction { r: x__r, } => {
                struct _Payload { r: crate::continuations::Reaction, }
                let x = _Payload { r: x__r, };
                {
                    let mut r: crate::continuations::Reaction = x.r;
                    if (((r.target) as i64) >= ((s.nodes).len() as i64)) {
                        return { let _a16 = Error::Link; reject(c, _a16) };
                    }
                    if (r.mode == 2u8) {
                        if (r.resume || !({ let _a17 = crate::value::object(((r.target) as i64)); capability_valid__Snapshot(s, _a17, c) })) {
                            return { let _a18 = Error::Link; reject(c, _a18) };
                        }
                    } else if (s.nodes[(r.target) as usize].kind != 21i8) {
                        return { let _a19 = Error::Link; reject(c, _a19) };
                    }
                    if (((!({ let _a20 = r.next; link_or_none__Snapshot(s, _a20, 3i64) }) || !({ let _a21 = r.success; value__Snapshot(s, _a21, false, false) })) || !({ let _a22 = r.failure; value__Snapshot(s, _a22, false, false) })) || (r.mode > 7u8)) {
                        return { let _a23 = Error::Link; reject(c, _a23) };
                    }
                    if (r.mode >= 5u8) {
                        if (((!({ let _a24 = r.success; object_of__Snapshot(s, _a24, 0i64) }) || !(crate::value::is_number(r.failure))) || !(((crate::value::num(r.failure) >= 0.0f64) && (crate::value::num(r.failure) < 4294967295.0f64)))) || (crate::value::num(r.failure) != ((((crate::value::num(r.failure)) as u32)) as f64))) {
                            return { let _a25 = Error::Link; reject(c, _a25) };
                        }
                    } else {
                        if (((r.mode < 3u8) && !(crate::value::is_undefined(r.success))) && !({ let _a26 = r.success; promise_callback__Snapshot(s, _a26, c) })) {
                            return { let _a27 = Error::Link; reject(c, _a27) };
                        }
                        if (!(crate::value::is_undefined(r.failure)) && !({ let _a28 = r.failure; promise_callback__Snapshot(s, _a28, c) })) {
                            return { let _a29 = Error::Link; reject(c, _a29) };
                        }
                    }
                }
            },
        }
    }
    return true;
}

pub fn activation_valid__Snapshot(s: &Snapshot, mut a: crate::continuations::Activation, c: &mut Control) -> bool {
    let mut locals: i64 = ((a.locals) as i64);
    let mut operands: i64 = ((a.operands) as i64);
    let mut count: i64 = ((a.frame_count) as i64);
    if ((((a.frame_count > a.frame_capacity) || (a.handler_count > a.handler_capacity)) || ((locals).wrapping_add(operands) > ((a.capacity) as i64))) || !(range(((a.values) as i64), ((a.capacity) as i64), ((s.values).len() as i64)))) {
        return { let _a0 = Error::Link; reject(c, _a0) };
    }
    if (!({ let _a1 = a.frames; let _a2 = a.frame_capacity; cont_run__Snapshot(s, _a1, _a2, 4i64) }) || !({ let _a3 = a.handlers; let _a4 = a.handler_capacity; cont_run__Snapshot(s, _a3, _a4, 1i64) })) {
        return { let _a5 = Error::Link; reject(c, _a5) };
    }
    if ((count == 0i64) && (((locals != 0i64) || (operands != 0i64)) || (a.handler_count != 0u32))) {
        return { let _a6 = Error::Link; reject(c, _a6) };
    }
    if !({ let _a7 = (count).wrapping_add(((a.handler_count) as i64)); poll(c, _a7) }) {
        return false;
    }
    let mut below: crate::continuations::SavedFrame = crate::continuations::SavedFrame { function: 4294967295u32, pc: 0u32, local_base: 0u32, operand_base: 0u32, argument_count: 0i64, index: 0i64, callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), input: crate::value::js_undefined(), output: crate::value::js_undefined(), native: crate::source_vm::Native::None, };
    for i in 0i64..(count) {
        let mut f: crate::continuations::SavedFrame = match s.conts[((((a.frames) as i64)).wrapping_add(i)) as usize] {
            crate::continuations::Cont::Frame { f: y__f, } => {
                struct _Payload { f: crate::continuations::SavedFrame, }
                let y = _Payload { f: y__f, };
                y.f
            },
            _ => crate::continuations::SavedFrame { function: 4294967295u32, pc: 0u32, local_base: 0u32, operand_base: 0u32, argument_count: 0i64, index: 0i64, callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), input: crate::value::js_undefined(), output: crate::value::js_undefined(), native: crate::source_vm::Native::None, },
        };
        if (((((i == 0i64) && ((f.local_base != 0u32) || (f.operand_base != 0u32))) || ((i > 0i64) && ((f.local_base < below.local_base) || (f.operand_base < below.operand_base)))) || (f.local_base > a.locals)) || (f.operand_base > a.operands)) {
            return { let _a8 = Error::Link; reject(c, _a8) };
        }
        let mut end: i64 = if ((i).wrapping_add(1i64) < count) {
            match s.conts[(((((a.frames) as i64)).wrapping_add(i)).wrapping_add(1i64)) as usize] {
                crate::continuations::Cont::Frame { f: y__f, } => {
                    struct _Payload { f: crate::continuations::SavedFrame, }
                    let y = _Payload { f: y__f, };
                    ((y.f.local_base) as i64)
                },
                _ => 0i64,
            }
        } else { locals };
        let mut span: i64 = (end).wrapping_sub(((f.local_base) as i64));
        let mut native: bool = match f.native {
            crate::source_vm::Native::None => false,
            _ => true,
        };
        if (f.function == crate::value::no_row()) {
            if ((!(native) || (f.argument_count < 0i64)) || !(native_valid__Snapshot(s, f, c))) {
                return { let _a9 = Error::Link; reject(c, _a9) };
            }
            match f.native {
                crate::source_vm::Native::Promise { .. } => if (f.pc >= 8u32) {
                    if ((i).wrapping_add(1i64) == count) {
                        if ((operands).wrapping_sub(((f.operand_base) as i64)) != 1i64) {
                            return { let _a10 = Error::Link; reject(c, _a10) };
                        }
                        if ((f.pc == 12u32) && !(crate::value::is_object(s.values[(((((a.values) as i64)).wrapping_add(locals)).wrapping_add(((f.operand_base) as i64))) as usize]))) {
                            return { let _a11 = Error::Link; reject(c, _a11) };
                        }
                    } else {
                        let mut child: crate::continuations::SavedFrame = match s.conts[(((((a.frames) as i64)).wrapping_add(i)).wrapping_add(1i64)) as usize] {
                            crate::continuations::Cont::Frame { f: y__f, } => {
                                struct _Payload { f: crate::continuations::SavedFrame, }
                                let y = _Payload { f: y__f, };
                                y.f
                            },
                            _ => crate::continuations::SavedFrame { function: 4294967295u32, pc: 0u32, local_base: 0u32, operand_base: 0u32, argument_count: 0i64, index: 0i64, callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), input: crate::value::js_undefined(), output: crate::value::js_undefined(), native: crate::source_vm::Native::None, },
                        };
                        if (child.operand_base != f.operand_base) {
                            return { let _a12 = Error::Link; reject(c, _a12) };
                        }
                    }
                },
                crate::source_vm::Native::Resume { .. } => if (f.pc == 5u32) {
                    if ((i).wrapping_add(1i64) == count) {
                        if (((operands).wrapping_sub(((f.operand_base) as i64)) != 1i64) || !(crate::value::is_undefined(s.values[(((((a.values) as i64)).wrapping_add(locals)).wrapping_add(((f.operand_base) as i64))) as usize]))) {
                            return { let _a13 = Error::Link; reject(c, _a13) };
                        }
                    } else {
                        let mut child: crate::continuations::SavedFrame = match s.conts[(((((a.frames) as i64)).wrapping_add(i)).wrapping_add(1i64)) as usize] {
                            crate::continuations::Cont::Frame { f: y__f, } => {
                                struct _Payload { f: crate::continuations::SavedFrame, }
                                let y = _Payload { f: y__f, };
                                y.f
                            },
                            _ => crate::continuations::SavedFrame { function: 4294967295u32, pc: 0u32, local_base: 0u32, operand_base: 0u32, argument_count: 0i64, index: 0i64, callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), input: crate::value::js_undefined(), output: crate::value::js_undefined(), native: crate::source_vm::Native::None, },
                        };
                        if (((child.operand_base != f.operand_base) || !(crate::value::is_undefined(child.receiver))) || !(match child.native {
                            crate::source_vm::Native::Promise { which: p__which, } => {
                                struct _Payload { which: crate::realm::Builtin, }
                                let p = _Payload { which: p__which, };
                                ((p.which == crate::realm::Builtin::PromiseResolve) && (child.pc <= 1u32))
                            },
                            _ => false,
                        })) {
                            return { let _a14 = Error::Link; reject(c, _a14) };
                        }
                    }
                },
                crate::source_vm::Native::Binary { .. } => if ((f.pc == 3u32) || (f.pc == 6u32)) {
                    if (((i).wrapping_add(1i64) != count) || (operands != ((f.operand_base) as i64))) {
                        return { let _a15 = Error::Link; reject(c, _a15) };
                    }
                } else if (((i).wrapping_add(1i64) == count) && ((operands).wrapping_sub(((f.operand_base) as i64)) != 1i64)) {
                    return { let _a16 = Error::Link; reject(c, _a16) };
                },
                crate::source_vm::Native::StringMethod { which: m__which, } => {
                    struct _Payload { which: crate::realm::Builtin, }
                    let m = _Payload { which: m__which, };
                    {
                        if ((((m.which == crate::realm::Builtin::StringPrototypeSplit) || crate::string_methods::string_pad(m.which)) && ((i).wrapping_add(1i64) == count)) && ((operands).wrapping_sub(((f.operand_base) as i64)) != 1i64)) {
                            return { let _a17 = Error::Link; reject(c, _a17) };
                        }
                        if ((crate::string_case::string_locale_case(m.which) && ((i).wrapping_add(1i64) == count)) && ((operands).wrapping_sub(((f.operand_base) as i64)) != if (f.pc == 22u32) {
                            0i64
                        } else { 1i64 })) {
                            return { let _a18 = Error::Link; reject(c, _a18) };
                        }
                        if ((m.which == crate::realm::Builtin::StringPrototypeSplit) && (f.pc == 20u32)) {
                            if ((i).wrapping_add(1i64) != count) {
                                return { let _a19 = Error::Link; reject(c, _a19) };
                            }
                            let mut cursor: crate::value::Value = s.values[(((((a.values) as i64)).wrapping_add(locals)).wrapping_add(((f.operand_base) as i64))) as usize];
                            if ((!(crate::value::is_number(cursor)) || !(((crate::value::num(cursor) >= 0.0f64) && (crate::value::num(cursor) <= ((f.index) as f64))))) || (crate::gs_std_math::trunc__f64(crate::value::num(cursor)) != crate::value::num(cursor))) {
                                return { let _a20 = Error::Link; reject(c, _a20) };
                            }
                        }
                    }
                },
                crate::source_vm::Native::RegExp { which: r__which, } => {
                    struct _Payload { which: crate::realm::Builtin, }
                    let r = _Payload { which: r__which, };
                    if (crate::regexp_symbols::symbols_native(r.which) && !(crate::regexp_symbols::string_symbol(r.which))) {
                        let mut top: i64 = if ((i).wrapping_add(1i64) < count) {
                            match s.conts[(((((a.frames) as i64)).wrapping_add(i)).wrapping_add(1i64)) as usize] {
                                crate::continuations::Cont::Frame { f: y__f, } => {
                                    struct _Payload { f: crate::continuations::SavedFrame, }
                                    let y = _Payload { f: y__f, };
                                    ((y.f.operand_base) as i64)
                                },
                                _ => 0i64,
                            }
                        } else { operands };
                        if (top < (((f.operand_base) as i64)).wrapping_add(crate::regexp_symbols::sym_registers())) {
                            return { let _a21 = Error::Link; reject(c, _a21) };
                        }
                        if (r.which == crate::realm::Builtin::RegExpPrototypeSplit) {
                            let mut p: crate::value::Value = s.values[((((((a.values) as i64)).wrapping_add(locals)).wrapping_add(((f.operand_base) as i64))).wrapping_add(2i64)) as usize];
                            let mut q: crate::value::Value = s.values[((((((a.values) as i64)).wrapping_add(locals)).wrapping_add(((f.operand_base) as i64))).wrapping_add(3i64)) as usize];
                            let mut capturing: bool = ((f.pc == 23u32) || (f.pc == 24u32));
                            if (((((!(crate::value::is_number(p)) || !(crate::value::is_number(q))) || !(((crate::value::num(p) >= 0.0f64) && (crate::value::num(q) >= 0.0f64)))) || (!(capturing) && (crate::value::num(p) > crate::value::num(q)))) || (crate::gs_std_math::trunc__f64(crate::value::num(p)) != crate::value::num(p))) || (crate::gs_std_math::trunc__f64(crate::value::num(q)) != crate::value::num(q))) {
                                return { let _a22 = Error::Link; reject(c, _a22) };
                            }
                            if ((f.pc > 0u32) && ((crate::value::num(p) > (({ let _a23 = f.input; string_units__Snapshot(s, _a23) }) as f64)) || (crate::value::num(q) > (({ let _a24 = f.input; string_units__Snapshot(s, _a24) }) as f64)))) {
                                return { let _a25 = Error::Link; reject(c, _a25) };
                            }
                        }
                    }
                },
                _ => {
                },
            }
        } else {
            if ((((f.function) as i64) >= ((s.functions).len() as i64)) || native) {
                return { let _a26 = Error::Link; reject(c, _a26) };
            }
            let mut code: crate::source_vm::Function = s.functions[(f.function) as usize];
            if ((((f.pc < code.start) || (f.pc >= (code.start).wrapping_add(code.count))) || (span < ((code.locals) as i64))) || (f.argument_count > (span).wrapping_sub(((code.locals) as i64)))) {
                return { let _a27 = Error::Link; reject(c, _a27) };
            }
        }
        below = f;
    }
    for i in 0u32..(a.handler_count) {
        let mut h: crate::continuations::SavedHandler = match s.conts[((a.handlers).wrapping_add(i)) as usize] {
            crate::continuations::Cont::Saved { h: y__h, } => {
                struct _Payload { h: crate::continuations::SavedHandler, }
                let y = _Payload { h: y__h, };
                y.h
            },
            _ => crate::continuations::SavedHandler { frame: 0u32, pc: 0i64, operands: 0u32, locals: 0u32, kind: crate::source_vm::HandlerKind::Catch, value: crate::value::js_undefined(), },
        };
        if (((h.frame >= a.frame_count) || (h.locals > a.locals)) || (h.operands > a.operands)) {
            return { let _a28 = Error::Link; reject(c, _a28) };
        }
    }
    return true;
}

pub fn cont_run__Snapshot(s: &Snapshot, first: u32, capacity: u32, kind: i64) -> bool {
    if (capacity == 0u32) {
        return (first == crate::value::no_row());
    }
    if !(range(((first) as i64), ((capacity) as i64), ((s.conts).len() as i64))) {
        return false;
    }
    for i in 0u32..(capacity) {
        if !({ let _a0 = (first).wrapping_add(i); cont_is__Snapshot(s, _a0, kind) }) {
            return false;
        }
    }
    return true;
}

pub fn native_valid__Snapshot(s: &Snapshot, mut f: crate::continuations::SavedFrame, control: &mut Control) -> bool {
    return match f.native {
        crate::source_vm::Native::Resume { kind: r__kind, } => {
            struct _Payload { kind: u8, }
            let r = _Payload { kind: r__kind, };
            (({ let _a0 = f.input; object_of__Snapshot(s, _a0, 20i64) } && (r.kind <= 2u8)) && if (f.index == 1i64) {
                ((((f.pc <= 5u32) && { let _a1 = s.nodes[(crate::value::id(f.input)) as usize].value; object_of__Snapshot(s, _a1, 1i64) }) && { let _a2 = f.callee; object_of__Snapshot(s, _a2, 21i64) }) && { let _a3 = f.receiver; object_of__Snapshot(s, _a3, 21i64) })
            } else { (((f.index == 0i64) && (f.pc <= 2u32)) && crate::value::is_undefined(s.nodes[(crate::value::id(f.input)) as usize].value)) })
        },
        crate::source_vm::Native::MapSeq => { let _a4 = f.input; object_of__Snapshot(s, _a4, 15i64) },
        crate::source_vm::Native::Force { .. } => { let _a5 = f.input; object_of__Snapshot(s, _a5, -1i64) },
        crate::source_vm::Native::Swap { .. } => { let _a6 = f.callee; object_of__Snapshot(s, _a6, -1i64) },
        crate::source_vm::Native::CopyData => copy_frame_valid__Snapshot(s, f),
        crate::source_vm::Native::HasInstance => ((((f.pc >= 1u32) && (f.pc <= 5u32)) && (f.pc != 4u32)) && (((f.pc != 5u32) || crate::value::is_undefined(f.callee)) || { let _a7 = f.callee; object_of__Snapshot(s, _a7, -1i64) })),
        crate::source_vm::Native::ArrayMethod { which: m__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let m = _Payload { which: m__which, };
            ({ let _a8 = f.input; object_of__Snapshot(s, _a8, -1i64) } && (!(crate::array_mutators::array_mutator(m.which)) || (((f.index >= 0i64) && (f.argument_count >= 0i64)) && ((((f.pc >= 0u32) && (f.pc <= 2u32)) || ((m.which == crate::realm::Builtin::ArrayFrom) && ((f.pc == 3u32) || (f.pc == 4u32)))) || ((crate::array_copy::copier_species(m.which) && (f.pc >= 5u32)) && (f.pc <= 7u32))))))
        },
        crate::source_vm::Native::ArrayCallbacks { which: a__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let a = _Payload { which: a__which, };
            ((((((({ let _a9 = f.input; object_of__Snapshot(s, _a9, -1i64) } && (f.pc >= 0u32)) && (f.pc <= 13u32)) && ((f.pc < 9u32) || (a.which == crate::realm::Builtin::ArrayPrototypeFlatMap))) && ((f.pc < 5u32) || crate::array_callbacks::callbacks_species(a.which))) && (f.argument_count >= 0i64)) && (f.index >= -1i64)) && (((!(crate::array_callbacks::callbacks_species(a.which)) || (f.pc == 0u32)) || ((f.pc >= 5u32) && (f.pc <= 7u32))) || { let _a10 = f.output; object_of__Snapshot(s, _a10, -1i64) }))
        },
        crate::source_vm::Native::GetIterator => (((((f.pc >= 1u32) && (f.pc <= 4u32)) && (f.index >= 0i64)) && (f.index <= 2i64)) && ((f.pc != 3u32) || { let _a11 = f.input; object_of__Snapshot(s, _a11, -1i64) })),
        crate::source_vm::Native::BuiltinIterator { which: m__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let m = _Payload { which: m__which, };
            if (m.which == crate::realm::Builtin::ArrayIteratorPrototypeNext) {
                ((((((f.pc >= 0u32) && (f.pc <= 1u32)) && (f.index >= 0i64)) && { let _a12 = f.input; object_of__Snapshot(s, _a12, 23i64) }) && (s.nodes[(crate::value::id(f.input)) as usize].function <= 2u32)) && { let _a13 = f.receiver; object_of__Snapshot(s, _a13, -1i64) })
            } else { ((m.which == crate::realm::Builtin::StringPrototypeIterator) && (f.pc == 0u32)) }
        },
        crate::source_vm::Native::ForIn => (((f.pc >= 1u32) && (f.pc <= 3u32)) && { let _a14 = f.input; object_of__Snapshot(s, _a14, 16i64) }),
        crate::source_vm::Native::Proxy { method: p__method, } => {
            struct _Payload { method: u8, }
            let p = _Payload { method: p__method, };
            ({ let _a15 = f.input; object_of__Snapshot(s, _a15, 24i64) } && if (p.method <= 2u8) {
                { let _a16 = ((p.method) as i64); enumeration_frame_valid__Snapshot(s, f, _a16) }
            } else { { let _a17 = ((p.method) as i64); property_frame_valid__Snapshot(s, f, _a17) } })
        },
        crate::source_vm::Native::Forward { .. } => ((((((f.pc >= 0u32) && (f.pc <= 3u32)) && { let _a18 = f.callee; object_of__Snapshot(s, _a18, -1i64) }) && ((f.pc == 3u32) || { let _a19 = f.input; object_of__Snapshot(s, _a19, -1i64) })) && (f.index >= 0i64)) && crate::value::is_number(f.output)),
        crate::source_vm::Native::Bind => (((((f.pc >= 0u32) && (f.pc <= 2u32)) && { let _a20 = f.callee; object_of__Snapshot(s, _a20, -1i64) }) && { let _a21 = f.receiver; object_of__Snapshot(s, _a21, 25i64) }) && crate::value::is_number(f.output)),
        crate::source_vm::Native::FunctionText => (((f.pc == 0u32) && { let _a22 = f.callee; object_of__Snapshot(s, _a22, -1i64) }) && callable_kind(((s.nodes[(crate::value::id(f.callee)) as usize].kind) as i64))),
        crate::source_vm::Native::DynamicFunction => ((((((f.pc == 0u32) || (((f.pc == 1u32) && { let _a23 = f.output; object_of__Snapshot(s, _a23, 2i64) }) && crate::value::is_object(f.receiver))) && (f.argument_count >= 0i64)) && (f.index >= 0i64)) && (f.index <= f.argument_count)) && (crate::value::is_undefined(f.receiver) || { let _a24 = f.receiver; object_of__Snapshot(s, _a24, -1i64) })),
        crate::source_vm::Native::ErrorConstruct { which: e__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let e = _Payload { which: e__which, };
            ((((crate::realm::error_type(e.which) >= 0i64) && (((f.pc == 0u32) || (f.pc == 2u32)) || (f.pc == 3u32))) && { let _a25 = f.output; object_of__Snapshot(s, _a25, 13i64) }) && ((f.pc == 0u32) || { let _a26 = f.receiver; object_of__Snapshot(s, _a26, -1i64) }))
        },
        crate::source_vm::Native::ErrorText => ((((f.pc >= 0u32) && (f.pc <= 1u32)) && { let _a27 = f.receiver; object_of__Snapshot(s, _a27, -1i64) }) && ((f.pc == 0u32) || crate::value::is_string(f.input))),
        crate::source_vm::Native::Descriptor { which: d__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let d = _Payload { which: d__which, };
            if (f.pc == 6u32) {
                ((crate::descriptors::own_descriptor_reads(d.which) && { let _a28 = f.input; object_of__Snapshot(s, _a28, 24i64) }) && (crate::value::is_string(f.output) || crate::value::is_symbol(f.output)))
            } else if ((f.pc == 4u32) || (f.pc == 5u32)) {
                (crate::descriptors::descriptor_native(d.which) && { let _a29 = d.which; definition_frame_valid__Snapshot(s, f, _a29) })
            } else { (((((crate::descriptors::descriptor_native(d.which) && (f.pc >= 0u32)) && (f.pc <= 3u32)) && { let _a30 = f.input; object_of__Snapshot(s, _a30, -1i64) }) && if (d.which == crate::realm::Builtin::ObjectDefineProperties) {
                    ((((f.pc != 0u32) && { let _a31 = f.output; object_of__Snapshot(s, _a31, 16i64) }) && (f.argument_count >= 0i64)) && (f.argument_count < ((crate::source_vm::key_count(&s.nodes[(crate::value::id(f.output)) as usize])) as i64)))
                } else if (f.pc == 0u32) {
                    crate::value::is_undefined(f.output)
                } else { ((f.pc >= 2u32) && (crate::value::is_string(f.output) || crate::value::is_symbol(f.output))) }) && ((f.pc < 2u32) || ((((f.index >= 0i64) && (f.index < 6i64)) && { let _a32 = f.callee; object_of__Snapshot(s, _a32, 16i64) }) && { let _a33 = f.receiver; object_of__Snapshot(s, _a33, -1i64) }))) }
        },
        crate::source_vm::Native::Statics { which: x__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let x = _Payload { which: x__which, };
            { let _a34 = x.which; statics_frame_valid__Snapshot(s, f, _a34) }
        },
        crate::source_vm::Native::Construct => (((f.pc == 0u32) && ({ let _a35 = f.callee; object_of__Snapshot(s, _a35, 2i64) } || (({ let _a36 = f.callee; object_of__Snapshot(s, _a36, 4i64) } && (((s.nodes[(crate::value::id(f.callee)) as usize].function) as i64) < 470i64)) && crate::function_calls::constructor_builtin(crate::realm::BUILTINS[(s.nodes[(crate::value::id(f.callee)) as usize].function) as usize].which)))) && { let _a37 = f.input; object_of__Snapshot(s, _a37, -1i64) }),
        crate::source_vm::Native::Coerce { which: c__which, construct: c__construct, } => {
            struct _Payload { which: crate::realm::Builtin, construct: bool, }
            let c = _Payload { which: c__which, construct: c__construct, };
            (((((((((f.pc == 0u32) && { let _a38 = f.callee; object_of__Snapshot(s, _a38, 4i64) }) && (((s.nodes[(crate::value::id(f.callee)) as usize].function) as i64) < 470i64)) && (crate::realm::BUILTINS[(s.nodes[(crate::value::id(f.callee)) as usize].function) as usize].which == c.which)) && (crate::realm::BUILTINS[(s.nodes[(crate::value::id(f.callee)) as usize].function) as usize].plan != 0u8)) && (f.argument_count >= 0i64)) && (f.index >= 0i64)) && (f.index <= (f.argument_count).wrapping_add(1i64))) && (!(c.construct) || { let _a39 = f.input; object_of__Snapshot(s, _a39, -1i64) }))
        },
        crate::source_vm::Native::StringMethod { which: m__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let m = _Payload { which: m__which, };
            { let _a40 = m.which; string_frame_valid__Snapshot(s, f, _a40) }
        },
        crate::source_vm::Native::SumPrecise => sum_frame_valid__Snapshot(s, f),
        crate::source_vm::Native::RegExp { which: r__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let r = _Payload { which: r__which, };
            { let _a41 = r.which; regexp_frame_valid__Snapshot(s, f, _a41) }
        },
        crate::source_vm::Native::Collection { which: x__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let x = _Payload { which: x__which, };
            { let _a42 = x.which; collection_frame_valid__Snapshot(s, f, _a42) }
        },
        crate::source_vm::Native::Date { which: d__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let d = _Payload { which: d__which, };
            { let _a43 = d.which; date_frame_valid__Snapshot(s, f, _a43) }
        },
        crate::source_vm::Native::Binary { which: x__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let x = _Payload { which: x__which, };
            { let _a44 = x.which; binary_frame_valid__Snapshot(s, f, _a44) }
        },
        crate::source_vm::Native::Promise { which: p__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let p = _Payload { which: p__which, };
            { let _a45 = p.which; promise_frame_valid__Snapshot(s, f, _a45, control) }
        },
        crate::source_vm::Native::Json { which: j__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let j = _Payload { which: j__which, };
            ((((crate::json::json_builtin(j.which) && (f.pc <= 14u32)) && (f.index >= 0i64)) && (f.index <= f.argument_count)) && (f.argument_count <= 9007199254740991i64))
        },
        crate::source_vm::Native::CollectionForEach { which: x__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let x = _Payload { which: x__which, };
            (((((((crate::collections::collection_for_each(x.which) && ((f.pc == 0u32) || (f.pc == 1u32))) && { let _a46 = f.input; object_of__Snapshot(s, _a46, 35i64) }) && (s.nodes[(crate::value::id(f.input)) as usize].length == if (x.which == crate::realm::Builtin::MapPrototypeForEach) {
                0u32
            } else { 1u32 })) && { let _a47 = f.callee; object_of__Snapshot(s, _a47, -1i64) }) && callable_kind(((s.nodes[(crate::value::id(f.callee)) as usize].kind) as i64))) && (f.index >= 0i64)) && (((f.index) as f64) <= crate::value::num(s.nodes[(crate::value::id(f.input)) as usize].namespace_value)))
        },
        _ => true,
    };
}

pub fn copy_frame_valid__Snapshot(s: &Snapshot, mut f: crate::continuations::SavedFrame) -> bool {
    if ((f.pc == 0u32) || (f.pc == 1u32)) {
        return { let _a0 = f.callee; object_of__Snapshot(s, _a0, 16i64) };
    }
    if !({ let _a1 = f.input; object_of__Snapshot(s, _a1, 24i64) }) {
        return false;
    }
    if (f.pc == 2u32) {
        return (crate::value::is_undefined(f.callee) && { let _a2 = f.output; object_of__Snapshot(s, _a2, 0i64) });
    }
    if (f.pc == 3u32) {
        return ((({ let _a3 = f.callee; object_of__Snapshot(s, _a3, 16i64) } && (f.index >= 1i64)) && (f.index <= ((crate::source_vm::key_count(&s.nodes[(crate::value::id(f.callee)) as usize])) as i64))) && { let _a4 = f.output; object_of__Snapshot(s, _a4, 0i64) });
    }
    if (f.pc == 4u32) {
        return (crate::value::is_undefined(f.callee) && crate::value::is_undefined(f.output));
    }
    return (((f.pc == 5u32) && crate::value::is_undefined(f.callee)) && (crate::value::is_string(f.output) || crate::value::is_symbol(f.output)));
}

pub fn enumeration_frame_valid__Snapshot(s: &Snapshot, mut f: crate::continuations::SavedFrame, method: i64) -> bool {
    if ((method == 1i64) && (f.pc >= 12u32)) {
        if !({ let _a0 = f.callee; object_of__Snapshot(s, _a0, 16i64) }) {
            return false;
        }
        if (f.pc == 12u32) {
            return crate::value::is_undefined(f.receiver);
        }
        if ((f.argument_count < 0i64) || (f.argument_count > 1i64)) {
            return false;
        }
        if (f.pc == 14u32) {
            return crate::value::is_undefined(f.receiver);
        }
        return ((((f.pc == 15u32) && { let _a1 = f.receiver; object_of__Snapshot(s, _a1, 16i64) }) && (f.index >= 0i64)) && (f.index < ((crate::source_vm::key_count(&s.nodes[(crate::value::id(f.receiver)) as usize])) as i64)));
    }
    if ((method == 2i64) && ((f.pc == 6u32) || (f.pc == 12u32))) {
        if crate::value::is_undefined(f.receiver) {
            return ((f.pc == 6u32) || crate::value::is_undefined(f.callee));
        }
        return ({ let _a2 = f.receiver; object_of__Snapshot(s, _a2, -1i64) } && ((f.pc == 6u32) || { let _a3 = f.callee; object_of__Snapshot(s, _a3, 16i64) }));
    }
    if ((f.pc == 12u32) || (f.pc == 13u32)) {
        return ((method == 0i64) && (crate::value::is_null(f.receiver) || { let _a4 = f.receiver; object_of__Snapshot(s, _a4, -1i64) }));
    }
    if (((f.pc > 8u32) || (f.pc == 6u32)) || (f.pc == 7u32)) {
        return false;
    }
    if (f.pc < 3u32) {
        return true;
    }
    let mut fields: bool = ((f.pc == 5u32) || (f.pc == 8u32));
    return ((if fields {
        (((method == 2i64) && (f.index >= 0i64)) && (f.index < 6i64))
    } else { ((method == 1i64) && (f.index >= 0i64)) } && { let _a5 = f.callee; object_of__Snapshot(s, _a5, 16i64) }) && { let _a6 = f.receiver; object_of__Snapshot(s, _a6, -1i64) });
}

pub fn property_frame_valid__Snapshot(s: &Snapshot, mut f: crate::continuations::SavedFrame, method: i64) -> bool {
    if (((method > 12i64) || (f.index < 0i64)) || (f.argument_count < 0i64)) {
        return false;
    }
    if ((method == 8i64) || (method == 9i64)) {
        return (((f.pc <= 2u32) && (f.index == 0i64)) && { let _a0 = f.output; object_of__Snapshot(s, _a0, 1i64) });
    }
    if (method >= 10i64) {
        let mut modes: i64 = if (method == 10i64) {
            0i64
        } else if (method == 11i64) {
            2i64
        } else { 3i64 };
        let mut set: bool = (method == 12i64);
        let mut phase: bool = (((f.pc <= 2u32) || ((f.pc == 12u32) && (set || crate::value::is_bool(f.callee)))) || ((f.pc == 13u32) && set));
        return (((((phase && (f.index <= modes)) && (f.index != 1i64)) && ((f.index != 2i64) || { let _a1 = f.receiver; object_of__Snapshot(s, _a1, -1i64) })) && ((!(set) || crate::value::is_object(f.callee)) || crate::value::is_null(f.callee))) && crate::value::is_undefined(f.output));
    }
    if !((crate::value::is_string(f.output) || crate::value::is_symbol(f.output))) {
        return false;
    }
    if (method == 7i64) {
        return ((((((f.pc <= 2u32) || (f.pc == 6u32)) || ((f.pc == 12u32) && (crate::value::is_undefined(f.receiver) || { let _a2 = f.receiver; object_of__Snapshot(s, _a2, 16i64) }))) || ((f.pc == 9u32) && { let _a3 = s.nodes[(crate::value::id(f.input)) as usize].value; object_of__Snapshot(s, _a3, 1i64) })) && (f.index == 0i64)) && { let _a4 = f.callee; object_of__Snapshot(s, _a4, 16i64) });
    }
    let mut throws: bool = ((method == 4i64) || (method == 6i64));
    if (f.index > if throws {
        1i64
    } else { 0i64 }) {
        return false;
    }
    return ((((((f.pc <= 2u32) || (f.pc == 6u32)) || ((f.pc == 7u32) && ((method == 3i64) || (method == 4i64)))) || ((f.pc == 9u32) && (method == 4i64))) || ((((f.pc == 10u32) || (f.pc == 11u32)) && (method == 4i64)) && { let _a5 = f.receiver; object_of__Snapshot(s, _a5, 24i64) })) || ((f.pc == 12u32) && ((method == 5i64) || (method == 6i64))));
}

pub fn definition_frame_valid__Snapshot(s: &Snapshot, mut f: crate::continuations::SavedFrame, mut which: crate::realm::Builtin) -> bool {
    if !({ let _a0 = f.input; let _a1 = if (f.pc == 4u32) {
        24i64
    } else { 1i64 }; object_of__Snapshot(s, _a0, _a1) }) {
        return false;
    }
    if (which != crate::realm::Builtin::ObjectDefineProperties) {
        return ((crate::value::is_string(f.output) || ((f.pc == 4u32) && crate::value::is_symbol(f.output))) && { let _a2 = f.callee; object_of__Snapshot(s, _a2, 16i64) });
    }
    if (((!({ let _a3 = f.output; object_of__Snapshot(s, _a3, 16i64) }) || (f.argument_count != ((crate::source_vm::key_count(&s.nodes[(crate::value::id(f.output)) as usize])) as i64))) || (f.index < 0i64)) || (f.index >= f.argument_count)) {
        return false;
    }
    let mut row: i64 = (((s.nodes[(crate::value::id(f.output)) as usize].keys) as i64)).wrapping_add(f.index);
    return ((f.pc == 4u32) || ((row < ((s.properties).len() as i64)) && { let _a4 = s.properties[(row) as usize].value; object_of__Snapshot(s, _a4, 16i64) }));
}

pub fn statics_frame_valid__Snapshot(s: &Snapshot, mut f: crate::continuations::SavedFrame, mut b: crate::realm::Builtin) -> bool {
    let mut pc: u32 = f.pc;
    if crate::integrity::integrity_walks(b) {
        if (!({ let _a0 = f.input; object_of__Snapshot(s, _a0, 24i64) }) || !(crate::value::is_undefined(f.output))) {
            return false;
        }
        let mut tests: bool = crate::integrity::integrity_tests(b);
        if (((pc == 22u32) || (pc == 23u32)) || (pc == 1u32)) {
            return (((((pc != 22u32) || !(tests)) && ((pc != 23u32) || tests)) && crate::value::is_undefined(f.callee)) && (f.index == 0i64));
        }
        return ((((((pc == 2u32) && (b != crate::realm::Builtin::ObjectSeal)) || ((pc == 24u32) && !(tests))) && { let _a1 = f.callee; object_of__Snapshot(s, _a1, 16i64) }) && (f.index >= 1i64)) && (f.index <= ((crate::source_vm::key_count(&s.nodes[(crate::value::id(f.callee)) as usize])) as i64)));
    }
    if (crate::object_statics::statics_walks(b) || crate::object_statics::statics_names(b)) {
        if (!({ let _a2 = f.input; object_of__Snapshot(s, _a2, -1i64) }) || !({ let _a3 = f.output; object_of__Snapshot(s, _a3, -1i64) })) {
            return false;
        }
        if ((b == crate::realm::Builtin::ObjectAssign) && (!({ let _a4 = f.receiver; object_of__Snapshot(s, _a4, 1i64) }) || (f.argument_count < 1i64))) {
            return false;
        }
        if (pc == 1u32) {
            return ((crate::value::is_undefined(f.callee) && { let _a5 = f.input; object_of__Snapshot(s, _a5, 24i64) }) && (f.index == 0i64));
        }
        if crate::object_statics::statics_names(b) {
            return false;
        }
        return (((((((pc == 2u32) || (pc == 3u32)) || (pc == 4u32)) && { let _a6 = f.callee; object_of__Snapshot(s, _a6, 16i64) }) && (f.index >= 1i64)) && (f.index <= ((crate::source_vm::key_count(&s.nodes[(crate::value::id(f.callee)) as usize])) as i64))) && ((pc != 2u32) || { let _a7 = f.input; object_of__Snapshot(s, _a7, 24i64) }));
    }
    if crate::object_statics::statics_iterates(b) {
        if (!({ let _a8 = f.output; object_of__Snapshot(s, _a8, 0i64) }) || (((pc < 5u32) || (pc > 15u32)) && (pc != 19u32))) {
            return false;
        }
        if ((((b == crate::realm::Builtin::ObjectGroupBy) && (pc != 9u32)) && (pc != 10u32)) && !({ let _a9 = f.receiver; object_of__Snapshot(s, _a9, -1i64) })) {
            return false;
        }
        return (((pc == 5u32) || (pc == 19u32)) || { let _a10 = f.callee; object_of__Snapshot(s, _a10, 0i64) });
    }
    if crate::object_statics::statics_keyed(b) {
        return (((((pc == 11u32) && ((b != crate::realm::Builtin::ReflectHas) || { let _a11 = f.input; object_of__Snapshot(s, _a11, -1i64) })) || ((pc == 2u32) && { let _a12 = f.input; object_of__Snapshot(s, _a12, 24i64) })) || (((pc == 18u32) && (b == crate::realm::Builtin::ReflectHas)) && { let _a13 = f.input; object_of__Snapshot(s, _a13, -1i64) })) && crate::value::is_undefined(f.output));
    }
    if crate::object_statics::statics_receiver(b) {
        return (({ let _a14 = f.input; object_of__Snapshot(s, _a14, -1i64) } && (((pc == 11u32) || (pc == 18u32)) || ((b == crate::realm::Builtin::ReflectSet) && ((pc == 21u32) || ((pc == 20u32) && { let _a15 = f.receiver; object_of__Snapshot(s, _a15, 1i64) }))))) && ((b == crate::realm::Builtin::ReflectSet) || crate::value::is_undefined(f.output)));
    }
    if (b == crate::realm::Builtin::ObjectPrototypeToString) {
        return (pc == 16u32);
    }
    if (b == crate::realm::Builtin::ObjectPrototypeToLocaleString) {
        return ((pc == 17u32) || (pc == 18u32));
    }
    return false;
}

pub fn string_frame_valid__Snapshot(s: &Snapshot, mut f: crate::continuations::SavedFrame, mut b: crate::realm::Builtin) -> bool {
    if crate::string_case::string_locale_case(b) {
        if (((!(crate::value::is_string(f.receiver)) || !(crate::value::is_object(f.input))) || (f.pc < 21u32)) || (f.pc > 24u32)) {
            return false;
        }
        if (f.pc == 21u32) {
            return ((f.index == 0i64) && crate::value::is_undefined(f.output));
        }
        let mut n: crate::value::Value = f.callee;
        if (((((!(crate::value::is_number(n)) || !(((crate::value::num(n) >= 0.0f64) && (crate::value::num(n) <= 9007199254740991.0f64)))) || (crate::gs_std_math::trunc__f64(crate::value::num(n)) != crate::value::num(n))) || (f.index < 0i64)) || (((f.index) as f64) > crate::value::num(n))) || ((f.pc != 22u32) && (((f.index) as f64) >= crate::value::num(n)))) {
            return false;
        }
        if crate::value::is_undefined(f.output) {
            return true;
        }
        return (crate::value::is_number(f.output) && (((crate::value::num(f.output) == 0.0f64) || (crate::value::num(f.output) == 1.0f64)) || (crate::value::num(f.output) == 2.0f64)));
    }
    if crate::string_methods::string_pad(b) {
        return ((((((f.pc == 14u32) && crate::value::is_string(f.receiver)) && crate::value::is_number(f.callee)) && (crate::value::num(f.callee) > ((s.strings[(crate::value::sid(f.receiver)) as usize].len) as f64))) && (crate::value::num(f.callee) <= 9007199254740991.0f64)) && (crate::gs_std_math::trunc__f64(crate::value::num(f.callee)) == crate::value::num(f.callee)));
    }
    if (b == crate::realm::Builtin::StringPrototypeSplit) {
        if ((f.pc < 15u32) || (f.pc > 20u32)) {
            return false;
        }
        if (f.pc <= 17u32) {
            return true;
        }
        if !(crate::value::is_string(f.receiver)) {
            return false;
        }
        if (f.pc == 18u32) {
            return true;
        }
        if ((!(crate::value::is_number(f.callee)) || !(((crate::value::num(f.callee) >= 0.0f64) && (crate::value::num(f.callee) <= 4294967295.0f64)))) || (crate::gs_std_math::trunc__f64(crate::value::num(f.callee)) != crate::value::num(f.callee))) {
            return false;
        }
        if (f.pc == 19u32) {
            return true;
        }
        if (((!(crate::value::is_string(f.input)) || !(crate::value::is_object(f.output))) || (s.nodes[(crate::value::id(f.output)) as usize].kind != 1i8)) || (((s.nodes[(crate::value::id(f.output)) as usize].length) as f64) >= crate::value::num(f.callee))) {
            return false;
        }
        let mut len: i64 = ((s.strings[(crate::value::sid(f.receiver)) as usize].len) as i64);
        let mut size: i64 = ((s.strings[(crate::value::sid(f.input)) as usize].len) as i64);
        return ((((f.index >= 0i64) && (f.index <= len)) && (f.argument_count >= 0i64)) && if (size == 0i64) {
            (f.argument_count == 0i64)
        } else { ((f.argument_count < size) && ((f.index).wrapping_add(f.argument_count) <= len)) });
    }
    if crate::string_methods::string_points(b) {
        return ((((((((f.pc == 0u32) || (f.pc == 1u32)) || (f.pc == 13u32)) && (f.argument_count >= 0i64)) && (f.index >= 0i64)) && (f.index <= f.argument_count)) && ((f.pc != 1u32) || (f.index < f.argument_count))) && ((f.pc != 13u32) || (f.index == f.argument_count)));
    }
    if crate::string_methods::string_search(b) {
        if ((!(crate::value::is_string(f.receiver)) || (f.pc < 2u32)) || (f.pc > 5u32)) {
            return false;
        }
        if (f.pc == 2u32) {
            return (crate::string_methods::string_predicate(b) && crate::value::is_object(f.input));
        }
        if (f.pc == 3u32) {
            return true;
        }
        if !(crate::value::is_string(f.input)) {
            return false;
        }
        if (f.pc == 4u32) {
            return true;
        }
        let mut len: i64 = ((s.strings[(crate::value::sid(f.receiver)) as usize].len) as i64);
        let mut size: i64 = ((s.strings[(crate::value::sid(f.input)) as usize].len) as i64);
        return (((((size > 0i64) && (f.index >= -1i64)) && (f.index <= (len).wrapping_add(1i64))) && (f.argument_count >= 0i64)) && (f.argument_count < size));
    }
    if crate::string_methods::string_well_formed(b) {
        return ((((((f.pc == 12u32) || ((f.pc == 13u32) && (b == crate::realm::Builtin::StringPrototypeToWellFormed))) && crate::value::is_string(f.receiver)) && (f.index >= 0i64)) && (f.index <= ((s.strings[(crate::value::sid(f.receiver)) as usize].len) as i64))) && ((f.pc != 13u32) || (f.index == ((s.strings[(crate::value::sid(f.receiver)) as usize].len) as i64))));
    }
    if ((((((b != crate::realm::Builtin::StringRaw) || (f.pc < 6u32)) || ((f.pc > 11u32) && (f.pc != 13u32))) || !(crate::value::is_object(f.receiver))) || (f.argument_count < 1i64)) || (f.index < 0i64)) {
        return false;
    }
    if ((f.pc == 6u32) || (f.pc == 7u32)) {
        return (f.index == 0i64);
    }
    if ((((!(crate::value::is_number(f.callee)) || (crate::value::num(f.callee) < 1.0f64)) || (crate::value::num(f.callee) > 9007199254740991.0f64)) || (crate::gs_std_math::trunc__f64(crate::value::num(f.callee)) != crate::value::num(f.callee))) || (((f.index) as f64) >= crate::value::num(f.callee))) {
        return false;
    }
    if (f.pc == 13u32) {
        return ((((f.index).wrapping_add(1i64)) as f64) == crate::value::num(f.callee));
    }
    if ((f.pc == 10u32) || (f.pc == 11u32)) {
        if ((f.index).wrapping_add(1i64) >= f.argument_count) {
            return false;
        }
    }
    if ((f.pc == 9u32) || (f.pc == 11u32)) {
        return ((((crate::value::is_string(f.input) && crate::value::is_number(f.output)) && (crate::value::num(f.output) >= 0.0f64)) && (crate::value::num(f.output) <= ((s.strings[(crate::value::sid(f.input)) as usize].len) as f64))) && (crate::gs_std_math::trunc__f64(crate::value::num(f.output)) == crate::value::num(f.output)));
    }
    return true;
}

pub fn sum_frame_valid__Snapshot(s: &Snapshot, mut f: crate::continuations::SavedFrame) -> bool {
    if (((((((f.pc) as i64) < 0i64) || (((f.pc) as i64) > 7i64)) || (f.index < 0i64)) || (f.index > 9007199254740991i64)) || !({ let _a0 = f.output; object_of__Snapshot(s, _a0, 1i64) })) {
        return false;
    }
    let mut sum: crate::source_vm::Node = s.nodes[(crate::value::id(f.output)) as usize];
    if ((((crate::source_vm::initialized(&sum) || (((sum.count) as i64) != 137i64)) || (((sum.length) as i64) != 137i64)) || !(range(((sum.start) as i64), ((sum.count) as i64), ((s.values).len() as i64)))) || !(crate::math_object::sum_words_valid(&(s.values)[(sum.start) as usize..((sum.start).wrapping_add(sum.count)) as usize]))) {
        return false;
    }
    if (((f.pc) as i64) <= 1i64) {
        return crate::value::is_undefined(f.callee);
    }
    if !({ let _a1 = f.callee; object_of__Snapshot(s, _a1, 0i64) }) {
        return false;
    }
    return (((((f.pc) as i64) != 3i64) && (((f.pc) as i64) != 4i64)) || { let _a2 = f.input; object_of__Snapshot(s, _a2, -1i64) });
}

pub fn regexp_frame_valid__Snapshot(s: &Snapshot, mut f: crate::continuations::SavedFrame, mut which: crate::realm::Builtin) -> bool {
    if crate::regexp_symbols::symbols_native(which) {
        return symbols_frame_valid__Snapshot(s, f, which);
    }
    if (which == crate::realm::Builtin::RegExp) {
        let mut proto: bool = ((f.index & 8i64) != 0i64);
        return ((((((f.pc >= 0u32) && (f.pc <= 6u32)) && (f.index >= 0i64)) && (f.index <= 15i64)) && (proto == (f.pc >= 5u32))) && if proto {
            { let _a0 = f.callee; object_of__Snapshot(s, _a0, -1i64) }
        } else { (crate::value::is_undefined(f.callee) || { let _a1 = f.callee; object_of__Snapshot(s, _a1, -1i64) }) });
    }
    if crate::regexp_object::regexp_matching(which) {
        let mut test: bool = (which == crate::realm::Builtin::RegExpPrototypeTest);
        return ({ let _a2 = f.receiver; let _a3 = if (test && (f.pc != 3u32)) {
            -1i64
        } else { 34i64 }; object_of__Snapshot(s, _a2, _a3) } && ((f.pc == 0u32) || (crate::value::is_string(f.input) && ((f.pc == 3u32) || (test && ((f.pc == 1u32) || (f.pc == 2u32)))))));
    }
    if ((which == crate::realm::Builtin::StringPrototypeReplace) || (which == crate::realm::Builtin::StringPrototypeReplaceAll)) {
        let mut len: i64 = { let _a4 = f.receiver; string_units__Snapshot(s, _a4) };
        return ((((((((f.pc >= 0u32) && (f.pc <= 8u32)) && crate::value::is_number(f.output)) && (f.index >= 0i64)) && (f.argument_count >= 0i64)) && ((f.pc < 5u32) || (len >= 0i64))) && ((f.pc < 6u32) || crate::value::is_string(f.input))) && ((f.pc < 7u32) || (((crate::value::is_string(f.callee) || { let _a5 = f.callee; object_of__Snapshot(s, _a5, -1i64) }) && (f.argument_count <= len)) && (f.index <= if (f.pc == 7u32) {
            (len).wrapping_add(1i64)
        } else { len }))));
    }
    if (which == crate::realm::Builtin::RegExpPrototypeReplace) {
        return ((((((((f.pc >= 0u32) && (f.pc <= 17u32)) && { let _a6 = f.receiver; object_of__Snapshot(s, _a6, -1i64) }) && crate::value::is_number(f.output)) && (f.argument_count >= 0i64)) && ((f.pc <= 0u32) || crate::value::is_string(f.input))) && (((f.pc <= 1u32) || crate::value::is_string(f.callee)) || { let _a7 = f.callee; object_of__Snapshot(s, _a7, -1i64) })) && if (f.pc < 10u32) {
            ((f.index >= 0i64) && (f.index <= 3i64))
        } else { (((f.index >= 0i64) && (f.index <= f.argument_count)) && ((f.pc == 10u32) || (f.index < f.argument_count))) });
    }
    if !({ let _a8 = f.receiver; object_of__Snapshot(s, _a8, -1i64) }) {
        return false;
    }
    if (which == crate::realm::Builtin::RegExpPrototypeFlags) {
        return ((((f.pc >= 0u32) && (f.pc < 8u32)) && (f.argument_count >= 0i64)) && (f.argument_count < (1i64).wrapping_shl((f.pc) as u32)));
    }
    return ((which == crate::realm::Builtin::RegExpPrototypeToString) && ((f.pc == 0u32) || ((f.pc == 1u32) && crate::value::is_string(f.input))));
}

pub fn symbols_frame_valid__Snapshot(s: &Snapshot, mut f: crate::continuations::SavedFrame, mut which: crate::realm::Builtin) -> bool {
    if crate::regexp_symbols::string_symbol(which) {
        if ((f.pc > 6u32) || ((f.pc <= 1u32) && ((which != crate::realm::Builtin::StringPrototypeMatchAll) || !({ let _a0 = f.input; object_of__Snapshot(s, _a0, -1i64) })))) {
            return false;
        }
        if (((f.pc >= 5u32) && ({ let _a1 = f.receiver; string_units__Snapshot(s, _a1) } < 0i64)) || ((f.pc < 5u32) && (crate::value::tag(f.receiver) <= 1i64))) {
            return false;
        }
        return ((f.pc != 6u32) || { let _a2 = f.callee; object_of__Snapshot(s, _a2, -1i64) });
    }
    if ((((!({ let _a3 = f.receiver; let _a4 = if (f.pc == 10u32) {
        34i64
    } else { -1i64 }; object_of__Snapshot(s, _a3, _a4) }) || !(crate::value::is_number(f.output))) || (f.index < 0i64)) || (f.index > 3i64)) || (f.argument_count < 0i64)) {
        return false;
    }
    if ((f.pc > 0u32) && ({ let _a5 = f.input; string_units__Snapshot(s, _a5) } < 0i64)) {
        return false;
    }
    let mut exec: bool = ((f.pc >= 8u32) && (f.pc <= 10u32));
    let mut advance: bool = ((f.pc >= 11u32) && (f.pc <= 13u32));
    let mut species: bool = ((f.pc >= 1u32) && (f.pc <= 4u32));
    match which {
        crate::realm::Builtin::RegExpPrototypeMatch => {
            return (((((f.pc == 0u32) || (f.pc == 3u32)) || (f.pc == 7u32)) || exec) || advance);
        },
        crate::realm::Builtin::RegExpPrototypeSearch => {
            return (((f.pc == 0u32) || exec) || ((f.pc >= 14u32) && (f.pc <= 18u32)));
        },
        crate::realm::Builtin::RegExpPrototypeMatchAll => {
            return ((f.pc <= 4u32) || (((f.pc == 5u32) || (f.pc == 6u32)) && { let _a6 = f.callee; object_of__Snapshot(s, _a6, -1i64) }));
        },
        crate::realm::Builtin::RegExpPrototypeSplit => {
            if (((f.pc == 0u32) || species) || (f.pc == 19u32)) {
                return true;
            }
            if ((!(exec) && (f.pc < 20u32)) || (f.pc > 24u32)) {
                return false;
            }
            let mut lim: crate::value::Value = f.callee;
            return ((((crate::value::is_number(lim) && (crate::value::num(lim) >= 1.0f64)) && (crate::value::num(lim) <= 4294967295.0f64)) && (crate::gs_std_math::trunc__f64(crate::value::num(lim)) == crate::value::num(lim))) && (((f.argument_count) as f64) < crate::value::num(lim)));
        },
        crate::realm::Builtin::RegExpStringIteratorPrototypeNext => {
            if ((!(exec) && !(advance)) || !({ let _a7 = f.callee; object_of__Snapshot(s, _a7, 23i64) })) {
                return false;
            }
            let mut n: crate::source_vm::Node = s.nodes[(crate::value::id(f.callee)) as usize];
            return ((n.function == 9u32) && (f.index == ((n.length) as i64)));
        },
        _ => {
            return false;
        },
    }
}

pub fn collection_frame_valid__Snapshot(s: &Snapshot, mut f: crate::continuations::SavedFrame, mut which: crate::realm::Builtin) -> bool {
    let mut flavor: i64 = crate::collections::constructor_flavor(which);
    if (((((flavor < 0i64) || !({ let _a0 = f.receiver; object_of__Snapshot(s, _a0, 35i64) })) || (((s.nodes[(crate::value::id(f.receiver)) as usize].length) as i64) != flavor)) || (f.pc < 0u32)) || (f.pc > 11u32)) {
        return false;
    }
    if (f.pc == 0u32) {
        return (crate::value::is_undefined(f.output) && (crate::value::tag(f.callee) > 1i64));
    }
    if !({ let _a1 = f.output; object_of__Snapshot(s, _a1, -1i64) }) {
        return false;
    }
    if (f.pc == 11u32) {
        return ({ let _a2 = f.callee; object_of__Snapshot(s, _a2, 1i64) } && (f.index >= 0i64));
    }
    if (f.pc == 1u32) {
        return (crate::value::tag(f.callee) > 1i64);
    }
    if !({ let _a3 = f.callee; object_of__Snapshot(s, _a3, 0i64) }) {
        return false;
    }
    return ((((f.pc != 3u32) && (f.pc != 4u32)) && (f.pc != 5u32)) || { let _a4 = f.input; object_of__Snapshot(s, _a4, -1i64) });
}

pub fn date_frame_valid__Snapshot(s: &Snapshot, mut f: crate::continuations::SavedFrame, mut b: crate::realm::Builtin) -> bool {
    let mut construct: bool = (b == crate::realm::Builtin::Date);
    let mut target: bool = (crate::value::is_undefined(f.callee) || { let _a0 = f.callee; object_of__Snapshot(s, _a0, -1i64) });
    if (f.pc == 0u32) {
        if ((((f.argument_count < 0i64) || (f.argument_count > 7i64)) || (f.index < 0i64)) || (f.index > f.argument_count)) {
            return false;
        }
        if construct {
            return ((target && crate::value::is_undefined(f.receiver)) && crate::value::is_undefined(f.output));
        }
        if (b == crate::realm::Builtin::DateUTC) {
            return ((crate::value::is_undefined(f.receiver) && crate::value::is_undefined(f.output)) && crate::value::is_undefined(f.callee));
        }
        return ((((crate::date::date_setter(b) && (f.argument_count <= crate::date::setter_count(b))) && { let _a1 = f.receiver; object_of__Snapshot(s, _a1, 36i64) }) && crate::value::is_number(f.output)) && crate::date::valid_time_value(crate::value::num(f.output)));
    }
    if (f.pc == 1u32) {
        return (((construct && target) && (f.argument_count == 1i64)) && (f.index == 0i64));
    }
    if (f.pc == 2u32) {
        return ((((construct && { let _a2 = f.callee; object_of__Snapshot(s, _a2, -1i64) }) && crate::value::is_number(f.output)) && crate::date::valid_time_value(crate::value::num(f.output))) && (f.argument_count == 0i64));
    }
    if ((f.pc >= 3u32) && (f.pc <= 5u32)) {
        return ((b == crate::realm::Builtin::DatePrototypeToJSON) && { let _a3 = f.receiver; object_of__Snapshot(s, _a3, -1i64) });
    }
    if (f.pc == 6u32) {
        return ((b == crate::realm::Builtin::DatePrototypeToPrimitive) && { let _a4 = f.receiver; object_of__Snapshot(s, _a4, -1i64) });
    }
    return false;
}

pub fn binary_frame_valid__Snapshot(s: &Snapshot, mut f: crate::continuations::SavedFrame, mut b: crate::realm::Builtin) -> bool {
    if (((f.index < 0i64) || (f.argument_count < 0i64)) || (f.argument_count > 9007199254740991i64)) {
        return false;
    }
    if (b != crate::realm::Builtin::TypedSet) {
        return (((crate::buffers::binary_constructor(b) && (crate::buffers::binary_kind(b) > 0i64)) && (f.argument_count == 0i64)) && ((f.pc == 2u32) || (((((f.pc == 3u32) || (f.pc == 4u32)) && { let _a0 = f.input; object_of__Snapshot(s, _a0, 1i64) }) && { let _a1 = f.output; object_of__Snapshot(s, _a1, 38i64) }) && crate::buffers::typed(&s.nodes[(crate::value::id(f.output)) as usize]))));
    }
    if (!({ let _a2 = f.receiver; object_of__Snapshot(s, _a2, 38i64) }) || !(crate::buffers::typed(&s.nodes[(crate::value::id(f.receiver)) as usize]))) {
        return false;
    }
    if (f.pc == 1u32) {
        return crate::value::is_string(f.input);
    }
    if !({ let _a3 = f.input; object_of__Snapshot(s, _a3, -1i64) }) {
        return false;
    }
    let src: crate::source_vm::Node = *(&s.nodes[(crate::value::id(f.input)) as usize]);
    let dest: crate::source_vm::Node = *(&s.nodes[(crate::value::id(f.receiver)) as usize]);
    if (f.pc == 5u32) {
        return ((!(crate::buffers::typed(&src)) && (f.index == 0i64)) && crate::value::is_undefined(f.output));
    }
    if (!(crate::value::is_number(f.output)) || (crate::buffers::view_width(((dest.function) as i64)) == 0i64)) {
        return false;
    }
    let mut len: f64 = crate::value::num(f.output);
    if !((((len >= 0.0f64) && (crate::gs_std_math::trunc__f64(len) == len)) && ((len + ((f.argument_count) as f64)) <= ((crate::buffers::view_count(&dest)) as f64)))) {
        return false;
    }
    if (crate::buffers::typed(&src) && ((((f.pc != 6u32) || (crate::buffers::view_width(((src.function) as i64)) == 0i64)) || (len != ((crate::buffers::view_count(&src)) as f64))) || (crate::buffers::big_view(((src.function) as i64)) != crate::buffers::big_view(((dest.function) as i64))))) {
        return false;
    }
    return (((f.pc == 6u32) && (((f.index) as f64) <= len)) || ((f.pc == 7u32) && (((f.index) as f64) < len)));
}

pub fn promise_frame_valid__Snapshot(s: &Snapshot, mut f: crate::continuations::SavedFrame, mut b: crate::realm::Builtin, c: &mut Control) -> bool {
    if (f.pc >= 8u32) {
        if (b == crate::realm::Builtin::PromiseCatch) {
            return ((((f.pc == 8u32) || (f.pc == 9u32)) && (crate::value::tag(f.receiver) > 1i64)) && crate::value::is_undefined(f.output));
        }
        let mut then: bool = (b == crate::realm::Builtin::PromiseThen);
        if then {
            if !({ let _a0 = f.receiver; object_of__Snapshot(s, _a0, 21i64) }) {
                return false;
            }
        } else if (((b != crate::realm::Builtin::PromiseResolve) && (b != crate::realm::Builtin::PromiseReject)) || !({ let _a1 = f.receiver; object_of__Snapshot(s, _a1, -1i64) })) {
            return false;
        }
        return match f.pc {
            10u32 => (crate::value::is_undefined(f.output) && (then || ((b == crate::realm::Builtin::PromiseResolve) && { let _a2 = f.input; object_of__Snapshot(s, _a2, 21i64) }))),
            11u32 => (then && crate::value::is_undefined(f.output)),
            12u32 => { let _a3 = f.output; object_of__Snapshot(s, _a3, 0i64) },
            13u32 => (!(then) && { let _a4 = f.output; object_of__Snapshot(s, _a4, -1i64) }),
            _ => false,
        };
    }
    if (((b == crate::realm::Builtin::PromiseThen) && (f.pc <= 1u32)) && { let _a5 = f.output; capability_valid__Snapshot(s, _a5, c) }) {
        return true;
    }
    if !({ let _a6 = f.output; object_of__Snapshot(s, _a6, 21i64) }) {
        return false;
    }
    if ((((b == crate::realm::Builtin::PromiseAll) || (b == crate::realm::Builtin::PromiseRace)) || (b == crate::realm::Builtin::PromiseAny)) || (b == crate::realm::Builtin::PromiseAllSettled)) {
        return (((f.pc >= 1u32) && (f.pc <= 7u32)) && { let _a7 = f.receiver; object_of__Snapshot(s, _a7, 0i64) });
    }
    return ((f.pc <= 1u32) && (((((b == crate::realm::Builtin::Promise) || (b == crate::realm::Builtin::PromiseTry)) || (b == crate::realm::Builtin::PromiseThen)) || (b == crate::realm::Builtin::PromiseFinally)) || (b == crate::realm::Builtin::PromiseResolve)));
}

pub fn capability_valid__Snapshot(s: &Snapshot, mut box_: crate::value::Value, c: &mut Control) -> bool {
    if !(object_of__Snapshot(s, box_, 0i64)) {
        return false;
    }
    let mut pair: crate::source_vm::Node = s.nodes[(crate::value::id(box_)) as usize];
    return ({ let _a0 = pair.value; promise_callback__Snapshot(s, _a0, c) } && { let _a1 = pair.namespace_value; promise_callback__Snapshot(s, _a1, c) });
}

pub fn promise_callback__Snapshot(s: &Snapshot, mut v: crate::value::Value, c: &mut Control) -> bool {
    if !(object_of__Snapshot(s, v, -1i64)) {
        return false;
    }
    let mut row: u32 = crate::value::id(v);
    loop {
        let mut n: crate::source_vm::Node = s.nodes[(row) as usize];
        if ((n.kind != 24i8) && (n.kind != 25i8)) {
            return ((n.kind == 2i8) || (n.kind == 4i8));
        }
        if !(poll(c, 1i64)) {
            return false;
        }
        row = crate::value::id(n.value);
    }
}

pub fn link_or_none__Snapshot(s: &Snapshot, r: u32, kind: i64) -> bool {
    return ((r == crate::value::no_row()) || cont_is__Snapshot(s, r, kind));
}

pub fn heap_footprint(heap: &crate::source_vm::Heap, bindings: &[Binding]) -> i64 {
    return (core::mem::size_of::<Snapshot>() as i64).wrapping_add(heap_payload_bytes(heap, bindings));
}

pub fn heap_payload_bytes(heap: &crate::source_vm::Heap, bindings: &[Binding]) -> i64 {
    
    let mut op_bytes: i64 = crate::source_vm::op_bytes();
    return ((((((((((((((((((((((((((((((((bbp_rt::bytes_of(&(heap.code.source_bytes)[..])).len() as i64)).wrapping_add(((bbp_rt::bytes_of(&(heap.code.functions)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(heap.code.constants)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(heap.code.children)[..])).len() as i64))).wrapping_add((((heap.code.ins).len() as i64)).wrapping_mul(op_bytes))).wrapping_add(((bbp_rt::bytes_of(&(heap.code.units)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(heap.nodes)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(heap.extras)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(heap.values)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(heap.fills)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(heap.filled)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(heap.properties)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(heap.units)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(heap.constants)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(heap.source_bytes)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(heap.source_ranges)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(heap.locations)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(bindings)[..])).len() as i64))).wrapping_add(crate::source_vm::latin1_len(heap))).wrapping_add(((bbp_rt::bytes_of(&(heap.code.strings)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(heap.strings)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(heap.shapes)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(heap.accessors)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(heap.keys)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(heap.conts)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(heap.code.sites)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(heap.code.site_sources)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(heap.code.site_records)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(heap.code.patterns)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(heap.code.pattern_ops)[..])).len() as i64))).wrapping_add(((heap.buffer_data).len() as i64));
}

pub fn capture(heap: &crate::source_vm::Heap, bindings: &[Binding], c: &mut Control, checkpoint: i64, live: bool) -> Snapshot {
    let mut started: i64 = crate::gs_std_os::clock_ns();
    if ((((((heap.code.cold).len() as i64) != 0i64) || ((heap.live_jobs != 0i64) && !((live && (heap.live_jobs == 1i64))))) || (heap.fault != crate::source_vm::Fault::None)) || !(heap.code.valid)) {
        { let _a0 = Error::Boundary; reject(c, _a0) };
        {
            let _ret1 = Snapshot { header: Header { version: 20i64, allocator: 1i64, base: 0i64, checkpoint: 1i64, ends: [0i64; 28i64 as usize], extras: 0i64, buffer_end: 0i64, limits: crate::source_vm::Limits { nodes: 100000i64, values: 1048576i64, units: 1048576i64, properties: 1048576i64, work: 10000000i64, steps: 1000000i64, frames: 10000i64, stack: 1048576i64, shapes: 1048576i64, conts: 1048576i64, code: 16777216i64, buffer_bytes: 67108864i64, }, work: 0i64, global: crate::value::js_undefined(), call_method: crate::value::js_undefined(), boot: 0i64, initializers: 0i64, producers: 0i64, property_rows: 0i64, registry: crate::value::js_null(), random: 0u64, }, code_bytes: bbp_rt::ArenaVec::new(), functions: bbp_rt::ArenaVec::new(), code_constants: bbp_rt::ArenaVec::new(), children: bbp_rt::ArenaVec::new(), ops: bbp_rt::ArenaVec::new(), code_units: bbp_rt::ArenaVec::new(), code_strings: bbp_rt::ArenaVec::new(), extras: bbp_rt::ArenaVec::new(), nodes: bbp_rt::ArenaVec::new(), values: bbp_rt::ArenaVec::new(), properties: bbp_rt::ArenaVec::new(), units: bbp_rt::ArenaVec::new(), strings: bbp_rt::ArenaVec::new(), constants: bbp_rt::ArenaVec::new(), bytes: bbp_rt::ArenaVec::new(), sources: bbp_rt::ArenaVec::new(), locations: bbp_rt::ArenaVec::new(), bindings: bbp_rt::ArenaVec::new(), latin1: bbp_rt::ArenaVec::new(), shapes: bbp_rt::ArenaVec::new(), accessors: bbp_rt::ArenaVec::new(), keys: bbp_rt::ArenaVec::new(), conts: bbp_rt::ArenaVec::new(), sites: bbp_rt::ArenaVec::new(), site_sources: bbp_rt::ArenaVec::new(), site_records: bbp_rt::ArenaVec::new(), patterns: bbp_rt::ArenaVec::new(), pattern_ops: bbp_rt::ArenaVec::new(), buffer_data: bbp_rt::ArenaVec::new(), };
            {
                c.capture_ns = (c.capture_ns).wrapping_add((crate::gs_std_os::clock_ns()).wrapping_sub(started));
            }
            return _ret1;
        };
    }
    if !(export_fits(heap, bindings, c, true)) {
        {
            let _ret2 = Snapshot { header: Header { version: 20i64, allocator: 1i64, base: 0i64, checkpoint: 1i64, ends: [0i64; 28i64 as usize], extras: 0i64, buffer_end: 0i64, limits: crate::source_vm::Limits { nodes: 100000i64, values: 1048576i64, units: 1048576i64, properties: 1048576i64, work: 10000000i64, steps: 1000000i64, frames: 10000i64, stack: 1048576i64, shapes: 1048576i64, conts: 1048576i64, code: 16777216i64, buffer_bytes: 67108864i64, }, work: 0i64, global: crate::value::js_undefined(), call_method: crate::value::js_undefined(), boot: 0i64, initializers: 0i64, producers: 0i64, property_rows: 0i64, registry: crate::value::js_null(), random: 0u64, }, code_bytes: bbp_rt::ArenaVec::new(), functions: bbp_rt::ArenaVec::new(), code_constants: bbp_rt::ArenaVec::new(), children: bbp_rt::ArenaVec::new(), ops: bbp_rt::ArenaVec::new(), code_units: bbp_rt::ArenaVec::new(), code_strings: bbp_rt::ArenaVec::new(), extras: bbp_rt::ArenaVec::new(), nodes: bbp_rt::ArenaVec::new(), values: bbp_rt::ArenaVec::new(), properties: bbp_rt::ArenaVec::new(), units: bbp_rt::ArenaVec::new(), strings: bbp_rt::ArenaVec::new(), constants: bbp_rt::ArenaVec::new(), bytes: bbp_rt::ArenaVec::new(), sources: bbp_rt::ArenaVec::new(), locations: bbp_rt::ArenaVec::new(), bindings: bbp_rt::ArenaVec::new(), latin1: bbp_rt::ArenaVec::new(), shapes: bbp_rt::ArenaVec::new(), accessors: bbp_rt::ArenaVec::new(), keys: bbp_rt::ArenaVec::new(), conts: bbp_rt::ArenaVec::new(), sites: bbp_rt::ArenaVec::new(), site_sources: bbp_rt::ArenaVec::new(), site_records: bbp_rt::ArenaVec::new(), patterns: bbp_rt::ArenaVec::new(), pattern_ops: bbp_rt::ArenaVec::new(), buffer_data: bbp_rt::ArenaVec::new(), };
            {
                c.capture_ns = (c.capture_ns).wrapping_add((crate::gs_std_os::clock_ns()).wrapping_sub(started));
            }
            return _ret2;
        };
    }
    let mut ops: bbp_rt::ArenaVec<crate::source_vm::Op> = bbp_rt::ArenaVec::new();
    crate::source_vm::export_ops(&heap.code, &mut ops, 0i64);
    let mut s: View<'_> = { let _a3 = if (heap.identity == 1i64) {
        2i64
    } else { 1i64 }; borrow(heap, &(ops)[..], bindings, _a3) };
    if !({ let _a4: View<'_> = *(&s); validate__View(&_a4, c, &[], false, &[], 0i64, 0i64) }) {
        {
            let _ret5 = Snapshot { header: Header { version: 20i64, allocator: 1i64, base: 0i64, checkpoint: 1i64, ends: [0i64; 28i64 as usize], extras: 0i64, buffer_end: 0i64, limits: crate::source_vm::Limits { nodes: 100000i64, values: 1048576i64, units: 1048576i64, properties: 1048576i64, work: 10000000i64, steps: 1000000i64, frames: 10000i64, stack: 1048576i64, shapes: 1048576i64, conts: 1048576i64, code: 16777216i64, buffer_bytes: 67108864i64, }, work: 0i64, global: crate::value::js_undefined(), call_method: crate::value::js_undefined(), boot: 0i64, initializers: 0i64, producers: 0i64, property_rows: 0i64, registry: crate::value::js_null(), random: 0u64, }, code_bytes: bbp_rt::ArenaVec::new(), functions: bbp_rt::ArenaVec::new(), code_constants: bbp_rt::ArenaVec::new(), children: bbp_rt::ArenaVec::new(), ops: bbp_rt::ArenaVec::new(), code_units: bbp_rt::ArenaVec::new(), code_strings: bbp_rt::ArenaVec::new(), extras: bbp_rt::ArenaVec::new(), nodes: bbp_rt::ArenaVec::new(), values: bbp_rt::ArenaVec::new(), properties: bbp_rt::ArenaVec::new(), units: bbp_rt::ArenaVec::new(), strings: bbp_rt::ArenaVec::new(), constants: bbp_rt::ArenaVec::new(), bytes: bbp_rt::ArenaVec::new(), sources: bbp_rt::ArenaVec::new(), locations: bbp_rt::ArenaVec::new(), bindings: bbp_rt::ArenaVec::new(), latin1: bbp_rt::ArenaVec::new(), shapes: bbp_rt::ArenaVec::new(), accessors: bbp_rt::ArenaVec::new(), keys: bbp_rt::ArenaVec::new(), conts: bbp_rt::ArenaVec::new(), sites: bbp_rt::ArenaVec::new(), site_sources: bbp_rt::ArenaVec::new(), site_records: bbp_rt::ArenaVec::new(), patterns: bbp_rt::ArenaVec::new(), pattern_ops: bbp_rt::ArenaVec::new(), buffer_data: bbp_rt::ArenaVec::new(), };
            {
                c.capture_ns = (c.capture_ns).wrapping_add((crate::gs_std_os::clock_ns()).wrapping_sub(started));
            }
            return _ret5;
        };
    }
    s.header.checkpoint = if (checkpoint == 0i64) {
        crate::source_vm::reserve_identity()
    } else { checkpoint };
    if (((s.header.checkpoint <= 0i64) || (s.header.checkpoint > 2147483647i64)) || (s.header.checkpoint == heap.identity)) {
        { let _a6 = Error::Identity; reject(c, _a6) };
        {
            let _ret7 = Snapshot { header: Header { version: 20i64, allocator: 1i64, base: 0i64, checkpoint: 1i64, ends: [0i64; 28i64 as usize], extras: 0i64, buffer_end: 0i64, limits: crate::source_vm::Limits { nodes: 100000i64, values: 1048576i64, units: 1048576i64, properties: 1048576i64, work: 10000000i64, steps: 1000000i64, frames: 10000i64, stack: 1048576i64, shapes: 1048576i64, conts: 1048576i64, code: 16777216i64, buffer_bytes: 67108864i64, }, work: 0i64, global: crate::value::js_undefined(), call_method: crate::value::js_undefined(), boot: 0i64, initializers: 0i64, producers: 0i64, property_rows: 0i64, registry: crate::value::js_null(), random: 0u64, }, code_bytes: bbp_rt::ArenaVec::new(), functions: bbp_rt::ArenaVec::new(), code_constants: bbp_rt::ArenaVec::new(), children: bbp_rt::ArenaVec::new(), ops: bbp_rt::ArenaVec::new(), code_units: bbp_rt::ArenaVec::new(), code_strings: bbp_rt::ArenaVec::new(), extras: bbp_rt::ArenaVec::new(), nodes: bbp_rt::ArenaVec::new(), values: bbp_rt::ArenaVec::new(), properties: bbp_rt::ArenaVec::new(), units: bbp_rt::ArenaVec::new(), strings: bbp_rt::ArenaVec::new(), constants: bbp_rt::ArenaVec::new(), bytes: bbp_rt::ArenaVec::new(), sources: bbp_rt::ArenaVec::new(), locations: bbp_rt::ArenaVec::new(), bindings: bbp_rt::ArenaVec::new(), latin1: bbp_rt::ArenaVec::new(), shapes: bbp_rt::ArenaVec::new(), accessors: bbp_rt::ArenaVec::new(), keys: bbp_rt::ArenaVec::new(), conts: bbp_rt::ArenaVec::new(), sites: bbp_rt::ArenaVec::new(), site_sources: bbp_rt::ArenaVec::new(), site_records: bbp_rt::ArenaVec::new(), patterns: bbp_rt::ArenaVec::new(), pattern_ops: bbp_rt::ArenaVec::new(), buffer_data: bbp_rt::ArenaVec::new(), };
            {
                c.capture_ns = (c.capture_ns).wrapping_add((crate::gs_std_os::clock_ns()).wrapping_sub(started));
            }
            return _ret7;
        };
    }
    c.copied_bytes = (c.copied_bytes).wrapping_add(footprint__View(&s));
    {
        let _ret8 = Snapshot { header: s.header, code_bytes: bbp_rt::ArenaVec::from_slice(&(s.code_bytes)[..]), functions: bbp_rt::ArenaVec::from_slice(&(s.functions)[..]), code_constants: bbp_rt::ArenaVec::from_slice(&(s.code_constants)[..]), children: bbp_rt::ArenaVec::from_slice(&(s.children)[..]), ops: bbp_rt::ArenaVec::from_slice(&(s.ops)[..]), code_units: bbp_rt::ArenaVec::from_slice(&(s.code_units)[..]), code_strings: bbp_rt::ArenaVec::from_slice(&(s.code_strings)[..]), extras: bbp_rt::ArenaVec::from_slice(&(s.extras)[..]), nodes: bbp_rt::ArenaVec::from_slice(&(s.nodes)[..]), values: bbp_rt::ArenaVec::from_slice(&(s.values)[..]), properties: bbp_rt::ArenaVec::from_slice(&(s.properties)[..]), units: bbp_rt::ArenaVec::from_slice(&(s.units)[..]), strings: bbp_rt::ArenaVec::from_slice(&(s.strings)[..]), constants: bbp_rt::ArenaVec::from_slice(&(s.constants)[..]), bytes: bbp_rt::ArenaVec::from_slice(&(s.bytes)[..]), sources: bbp_rt::ArenaVec::from_slice(&(s.sources)[..]), locations: bbp_rt::ArenaVec::from_slice(&(s.locations)[..]), bindings: bbp_rt::ArenaVec::from_slice(&(s.bindings)[..]), latin1: bbp_rt::ArenaVec::from_slice(&(s.latin1)[..]), shapes: bbp_rt::ArenaVec::from_slice(&(s.shapes)[..]), accessors: bbp_rt::ArenaVec::from_slice(&(s.accessors)[..]), keys: bbp_rt::ArenaVec::from_slice(&(s.keys)[..]), conts: bbp_rt::ArenaVec::from_slice(&(s.conts)[..]), sites: bbp_rt::ArenaVec::from_slice(&(s.sites)[..]), site_sources: bbp_rt::ArenaVec::from_slice(&(s.site_sources)[..]), site_records: bbp_rt::ArenaVec::from_slice(&(s.site_records)[..]), patterns: bbp_rt::ArenaVec::from_slice(&(s.patterns)[..]), pattern_ops: bbp_rt::ArenaVec::from_slice(&(s.pattern_ops)[..]), buffer_data: bbp_rt::ArenaVec::from_slice(&(s.buffer_data)[..]), };
        {
            c.capture_ns = (c.capture_ns).wrapping_add((crate::gs_std_os::clock_ns()).wrapping_sub(started));
        }
        return _ret8;
    };
}

pub fn export_fits(heap: &crate::source_vm::Heap, bindings: &[Binding], c: &mut Control, copying: bool) -> bool {
    c.snapshot_bytes = heap_footprint(heap, bindings);
    let mut extra: i64 = if copying {
        (crate::source_vm::op_bytes()).wrapping_mul(((heap.code.ins).len() as i64))
    } else { 0i64 };
    if ((c.snapshot_bytes).wrapping_add(extra) > c.bytes) {
        return { let _a0 = Error::Bytes; reject(c, _a0) };
    }
    return { let _a1 = ((heap.code.ins).len() as i64); poll(c, _a1) };
}

pub fn borrow<'a>(heap: &'a crate::source_vm::Heap, ops: &'a [crate::source_vm::Op], bindings: &'a [Binding], checkpoint: i64) -> View<'a> {
    
    return View { arrays: ArrayImage { omitted: heap.omitted, fills: &(heap.fills)[..], filled: &(heap.filled)[..], }, header: heap_header(heap, bindings, checkpoint), code_bytes: &(heap.code.source_bytes)[..], functions: &(heap.code.functions)[..], code_constants: &(heap.code.constants)[..], children: &(heap.code.children)[..], ops: ops, code_units: &(heap.code.units)[..], code_strings: &(heap.code.strings)[..], extras: &(heap.extras)[..], nodes: &(heap.nodes)[..], values: &(heap.values)[..], properties: &(heap.properties)[..], units: &(heap.units)[..], strings: &(heap.strings)[..], constants: &(heap.constants)[..], bytes: &(heap.source_bytes)[..], sources: &(heap.source_ranges)[..], locations: &(heap.locations)[..], bindings: bindings, latin1: &(heap.latin1)[..(crate::source_vm::latin1_len(heap)) as usize], shapes: &(heap.shapes)[..], accessors: &(heap.accessors)[..], keys: &(heap.keys)[..], conts: &(heap.conts)[..], sites: &(heap.code.sites)[..], site_sources: &(heap.code.site_sources)[..], site_records: &(heap.code.site_records)[..], patterns: &(heap.code.patterns)[..], pattern_ops: &(heap.code.pattern_ops)[..], buffer_data: &(heap.buffer_data)[..], };
}

pub fn heap_header(heap: &crate::source_vm::Heap, bindings: &[Binding], checkpoint: i64) -> Header {
    let mut h: Header = Header { version: 20i64, allocator: 1i64, base: heap.identity, checkpoint: checkpoint, ends: [0i64; 28i64 as usize], extras: 0i64, buffer_end: heap.buffer_end, limits: heap.limits, work: heap.work, global: heap.global, call_method: heap.call_method, boot: heap.boot_count, initializers: heap.initializer_count, producers: heap.producer_count, property_rows: heap.property_rows, registry: heap.registry, random: heap.random, };
    h.ends = heap_ends(heap, bindings);
    h.extras = ((heap.extras).len() as i64);
    return h;
}

pub fn heap_ends(heap: &crate::source_vm::Heap, bindings: &[Binding]) -> [i64; 28] {
    
    return [
        ((heap.code.source_bytes).len() as i64), ((heap.code.functions).len() as i64), ((heap.code.constants).len() as i64), ((heap.code.children).len() as i64), ((heap.code.ins).len() as i64), ((heap.code.units).len() as i64), ((heap.nodes).len() as i64), ((heap.values).len() as i64), ((heap.properties).len() as i64), ((heap.units).len() as i64), ((heap.constants).len() as i64), ((heap.source_bytes).len() as i64), ((heap.source_ranges).len() as i64), ((bindings).len() as i64), ((heap.code.strings).len() as i64), ((heap.strings).len() as i64), 
        crate::source_vm::latin1_len(heap), ((heap.shapes).len() as i64), ((heap.accessors).len() as i64), ((heap.keys).len() as i64), ((heap.conts).len() as i64), ((heap.code.sites).len() as i64), ((heap.code.site_sources).len() as i64), ((heap.code.site_records).len() as i64), ((heap.code.patterns).len() as i64), ((heap.code.pattern_ops).len() as i64), ((heap.buffer_data).len() as i64), ((heap.locations).len() as i64)
    ];
}

pub fn validate__View(s: &View<'_>, c: &mut Control, cold: &[u32], application: bool, prefix: &[crate::source_vm::Ins], base_nodes: i64, base_values: i64) -> bool {
    if !(poll(c, 1i64)) {
        return false;
    }
    if (s.header.version != 20i64) {
        return { let _a0 = Error::Version; reject(c, _a0) };
    }
    if (s.header.allocator != 1i64) {
        return { let _a1 = Error::Allocator; reject(c, _a1) };
    }
    if (((((s.header.base <= 0i64) || (s.header.base > 2147483647i64)) || (s.header.checkpoint <= 0i64)) || (s.header.checkpoint > 2147483647i64)) || (s.header.checkpoint == s.header.base)) {
        return { let _a2 = Error::Identity; reject(c, _a2) };
    }
    let mut lengths: [i64; 28] = ends__View(s);
    lengths[(4i64) as usize] = (lengths[(4i64) as usize]).wrapping_add(((prefix).len() as i64));
    if (((&(lengths)[..] != &(s.header.ends)[..]) || (s.header.extras != ((s.extras).len() as i64))) || (((s.extras).len() as i64) > ((s.nodes).len() as i64))) {
        return { let _a3 = Error::Length; reject(c, _a3) };
    }
    for &n in (lengths)[..].iter() {
        if ((n < 0i64) || (n > 8388608i64)) {
            return { let _a4 = Error::Length; reject(c, _a4) };
        }
    }
    let mut arrays: ArrayImage<'_> = array_image__cref_View(s);
    if (((((arrays.omitted < 0i64) || (arrays.omitted > (8388608i64).wrapping_sub(((s.values).len() as i64)))) || (((arrays.fills).len() as i64) > ((s.nodes).len() as i64))) || (((arrays.filled).len() as i64) > (((s.values).len() as i64)).wrapping_add(arrays.omitted))) || (!(application) && (arrays.omitted != 0i64))) {
        return { let _a5 = Error::Length; reject(c, _a5) };
    }
    let mut omitted: i64 = 0i64;
    let mut fill_count: i64 = 0i64;
    c.snapshot_bytes = footprint__View(s);
    if (c.snapshot_bytes > c.bytes) {
        return { let _a6 = Error::Bytes; reject(c, _a6) };
    }
    if !({ let _a7 = (((((((s.code_bytes).len() as i64)).wrapping_add(((s.code_units).len() as i64))).wrapping_add(((s.units).len() as i64))).wrapping_add(((s.latin1).len() as i64))).wrapping_add(((s.bytes).len() as i64))).wrapping_add(((s.buffer_data).len() as i64)); poll(c, _a7) }) {
        return false;
    }
    let mut l: crate::source_vm::Limits = s.header.limits;
    if ((s.header.buffer_end < ((s.buffer_data).len() as i64)) || (s.header.buffer_end > crate::gs_std_std::min__i64(4294967295i64, l.buffer_bytes))) {
        return { let _a8 = Error::Length; reject(c, _a8) };
    }
    if (((((((((((((((((l.nodes < 0i64) || (l.values < 0i64)) || (l.units < 0i64)) || (l.properties < 0i64)) || (l.shapes < 0i64)) || (l.work < 0i64)) || (l.steps < 0i64)) || (l.frames < 0i64)) || (l.stack < 0i64)) || (s.header.work < 0i64)) || (s.header.work > l.work)) || (s.header.property_rows < 0i64)) || (s.header.property_rows > ((s.properties).len() as i64))) || (s.header.boot < 0i64)) || (s.header.boot > 1i64)) || (s.header.initializers < 0i64)) || (s.header.producers < 0i64)) {
        return { let _a9 = Error::Allocator; reject(c, _a9) };
    }
    if !(code_valid__View(s, c, cold, prefix)) {
        return false;
    }
    if ((!({ let _a10 = s.header.global; value__View(s, _a10, false, false) }) || !(crate::value::is_object(s.header.global))) || (s.nodes[(crate::value::id(s.header.global)) as usize].kind != 0i8)) {
        return { let _a11 = Error::Link; reject(c, _a11) };
    }
    if (((!({ let _a12 = s.header.call_method; value__View(s, _a12, false, false) }) || !(crate::value::is_object(s.header.call_method))) || (s.nodes[(crate::value::id(s.header.call_method)) as usize].kind != 4i8)) || (s.nodes[(crate::value::id(s.header.call_method)) as usize].function != 14u32)) {
        return { let _a13 = Error::Link; reject(c, _a13) };
    }
    if !({ let _a14 = s.header.global; let _a15 = s.header.call_method; crate::realm::realm_valid(s.nodes, s.extras, s.values, s.accessors, _a14, _a15) }) {
        return { let _a16 = Error::Link; reject(c, _a16) };
    }
    for &r in (s.strings)[..].iter() {
        if !(poll(c, 1i64)) {
            return false;
        }
        if !(range(((r.start) as i64), ((r.len) as i64), if r.wide {
            ((s.units).len() as i64)
        } else { ((s.latin1).len() as i64) })) {
            return { let _a17 = Error::Link; reject(c, _a17) };
        }
        if (r.wide && (!({ let _a18 = ((r.len) as i64); poll(c, _a18) }) || crate::source_vm::fits_latin1(&(s.units)[(r.start) as usize..((r.start).wrapping_add(r.len)) as usize]))) {
            return { let _a19 = Error::Link; reject(c, _a19) };
        }
    }
    let mut holes: i64 = 0i64;
    if !({ let _a20 = arrays.omitted; poll(c, _a20) }) {
        return false;
    }
    for &v in (s.values)[..].iter() {
        if !(poll(c, 1i64)) {
            return false;
        }
        if crate::value::is_hole(v) {
            holes = (holes).wrapping_add(1i64);
            continue;
        }
        if !(slot_value__View(s, v)) {
            return { let _a21 = Error::Link; reject(c, _a21) };
        }
    }
    if (((s.constants).len() as i64) != ((s.code_constants).len() as i64)) {
        return { let _a22 = Error::Length; reject(c, _a22) };
    }
    for (_i23, &v) in (s.constants)[..].iter().enumerate() {
        let i: i64 = _i23 as i64;
        if !(poll(c, 1i64)) {
            return false;
        }
        let mut original: crate::value::Value = bbp_rt::idx_nobc(&(s.code_constants)[..], (i) as usize);
        if !(value__View(s, v, false, true)) {
            return { let _a24 = Error::Link; reject(c, _a24) };
        }
        if (crate::value::is_string(original) || crate::value::is_bigint(original)) {
            let mut o: crate::source_vm::Str = s.code_strings[(crate::bigint::text_id(original)) as usize];
            if !({ let _a25 = ((o.len) as i64); poll(c, _a25) }) {
                return false;
            }
            if (crate::value::tag(original) != crate::value::tag(v)) {
                return { let _a26 = Error::Link; reject(c, _a26) };
            }
            let mut r: crate::source_vm::Str = s.strings[(crate::bigint::text_id(v)) as usize];
            if ((r.len != o.len) || !(same_units__View(s, r, &(s.code_units)[(o.start) as usize..((o.start).wrapping_add(o.len)) as usize]))) {
                return { let _a27 = Error::Link; reject(c, _a27) };
            }
        } else if !(crate::source_vm::same_bits(v, original)) {
            return { let _a28 = Error::Link; reject(c, _a28) };
        }
    }
    for (_i29, &p) in (s.properties)[..].iter().enumerate() {
        let i: i64 = _i29 as i64;
        if !(poll(c, 1i64)) {
            return false;
        }
        if ((!(crate::value::is_undefined(p.key)) && !({ let _a30 = p.key; key_value__View(s, _a30) })) || !({ let _a31 = p.value; slot_value__View(s, _a31) })) {
            return { let _a32 = Error::Link; reject(c, _a32) };
        }
    }
    for &r in (s.sources)[..].iter() {
        if !(crate::source_vm::source_row_ok(r, ((s.bytes).len() as i64))) {
            return { let _a33 = Error::Link; reject(c, _a33) };
        }
        if !({ let _a34 = (((r.count).wrapping_add(1u32)) as i64); poll(c, _a34) }) {
            return false;
        }
        if (crate::source_vm::has_text(r) && !(utf8(&(s.bytes)[(r.start) as usize..((r.start).wrapping_add(r.count)) as usize]))) {
            return { let _a35 = Error::Link; reject(c, _a35) };
        }
    }
    for &site in (s.locations)[..].iter() {
        if !(poll(c, 1i64)) {
            return false;
        }
        if !(valid_location(s.bytes, s.sources, site)) {
            return { let _a36 = Error::Link; reject(c, _a36) };
        }
    }
    let mut has_memo: bool = false;
    let mut array_holes: i64 = 0i64;
    let mut registrations: i64 = 0i64;
    let mut extensions: i64 = 0i64;
    let mut owners: i64 = 0i64;
    let mut private_rows: i64 = 0i64;
    let mut end_of_buffers: i64 = 0i64;
    for (_i37, &n) in (s.nodes)[..].iter().enumerate() {
        let row: i64 = _i37 as i64;
        if !(poll(c, 1i64)) {
            return false;
        }
        if (!(crate::source_vm::valid_flags(&n)) || !({ let _a38: crate::source_vm::Node = *(&n); crate::source_vm::valid_storage(&_a38, s.extras, row) })) {
            return { let _a39 = Error::Link; reject(c, _a39) };
        }
        if crate::source_vm::extended(&n) {
            extensions = (extensions).wrapping_add(1i64);
        }
        if ((n.kind < 0i8) || (n.kind > 38i8)) {
            return { let _a40 = Error::Unsupported; reject(c, _a40) };
        }
        if (n.kind == 37i8) {
            if ((((((n.start) as i64) != end_of_buffers) || (n.function != 0u32)) || (n.count != 0u32)) || !(crate::value::is_undefined(n.value))) {
                return { let _a41 = Error::Link; reject(c, _a41) };
            }
            end_of_buffers = (end_of_buffers).wrapping_add(((n.length) as i64));
        }
        if (n.kind == 38i8) {
            if (((((n.count != 0u32) || !(crate::value::is_object(n.value))) || (((crate::value::id(n.value)) as i64) >= row)) || (s.nodes[(crate::value::id(n.value)) as usize].kind != 37i8)) || !(range(((n.start) as i64), ((n.length) as i64), ((s.nodes[(crate::value::id(n.value)) as usize].length) as i64)))) {
                return { let _a42 = Error::Link; reject(c, _a42) };
            }
            let mut width: i64 = crate::buffers::view_width(((n.function) as i64));
            if (((width == 0i64) || (bbp_rt::euclid_mod(((n.start) as i64), width) != 0i64)) || (bbp_rt::euclid_mod(((n.length) as i64), width) != 0i64)) {
                return { let _a43 = Error::Link; reject(c, _a43) };
            }
        }
        if ((n.kind == 36i8) && ((((!(crate::value::is_number(n.value)) || !(crate::date::valid_time_value(crate::value::num(n.value)))) || (n.count != 0u32)) || (n.function != 0u32)) || (!(crate::value::is_null(n.namespace_value)) && !((crate::value::is_number(n.namespace_value) && crate::date::valid_time_value(crate::value::num(n.namespace_value))))))) {
            return { let _a44 = Error::Link; reject(c, _a44) };
        }
        if ((n.kind == 34i8) && (((((((n.function) as i64) >= ((s.patterns).len() as i64)) || (s.patterns[(n.function) as usize].failure != 0u8)) || !(crate::value::is_string(n.value))) || (n.count != 0u32)) || (crate::source_vm::initialized(&n) && !(crate::value::is_undefined(n.namespace_value))))) {
            return { let _a45 = Error::Link; reject(c, _a45) };
        }
        if (((n.kind == 34i8) && crate::source_vm::immutable(&n)) && !(shared_regexp_layout__View(s, n))) {
            return { let _a46 = Error::Link; reject(c, _a46) };
        }
        if ((n.kind == 31i8) && (((((((((((((!(crate::value::is_string(n.value)) || ((n.count % 2u32) != 0u32)) || (n.length > 2u32)) || (n.function > (n.count / 2u32))) || ((n.function != 0u32) && (n.length == 2u32))) || !(crate::value::is_null(n.namespace_value))) || !(crate::value::is_undefined({ let _a47: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a47, s.extras) }))) || !(crate::source_vm::implicit_parent(&n))) || (n.keys != 0u32)) || (crate::source_vm::key_count(&n) != 0u32)) || ({ let _a48: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a48, s.extras) } != 0u32)) || (crate::source_vm::shape_id(&n) != 0u32)) || !(crate::source_vm::immutable(&n))) || crate::source_vm::non_extensible(&n))) {
            return { let _a49 = Error::Link; reject(c, _a49) };
        }
        if ((n.kind == 32i8) && !(struct_row__View(s, n))) {
            return { let _a50 = Error::Link; reject(c, _a50) };
        }
        if ((n.kind == 33i8) && (((((((((((n.length > 3u32) || (n.count != 1u32)) || !(crate::value::is_undefined({ let _a51: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a51, s.extras) }))) || (n.keys != 0u32)) || (crate::source_vm::key_count(&n) != 0u32)) || ({ let _a52: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a52, s.extras) } != 0u32)) || (crate::source_vm::shape_id(&n) != 0u32)) || (n.function != 0u32)) || !(crate::source_vm::implicit_parent(&n))) || crate::source_vm::immutable(&n)) || crate::source_vm::non_extensible(&n))) {
            return { let _a53 = Error::Link; reject(c, _a53) };
        }
        if ((n.kind == 30i8) && (((((((((((((!(crate::value::is_null(n.namespace_value)) || !(crate::value::is_undefined({ let _a54: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a54, s.extras) }))) || !(crate::source_vm::implicit_parent(&n))) || (n.count != 0u32)) || (n.start != 0u32)) || (n.keys != 0u32)) || (crate::source_vm::key_count(&n) != 0u32)) || ({ let _a55: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a55, s.extras) } != 0u32)) || (crate::source_vm::shape_id(&n) != 0u32)) || (n.function != 0u32)) || (n.length != 0u32)) || crate::source_vm::initialized(&n)) || crate::source_vm::immutable(&n)) || crate::source_vm::non_extensible(&n))) {
            return { let _a56 = Error::Link; reject(c, _a56) };
        }
        if ((n.kind == 29i8) && (((((((((((!(crate::value::is_undefined(n.value)) || !(crate::value::is_null(n.namespace_value))) || !(crate::value::is_undefined({ let _a57: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a57, s.extras) }))) || !(crate::source_vm::implicit_parent(&n))) || (n.count != 0u32)) || (n.start != 0u32)) || (crate::source_vm::shape_id(&n) != 0u32)) || (n.function != 0u32)) || (n.length != 0u32)) || crate::source_vm::initialized(&n)) || crate::source_vm::immutable(&n)) || crate::source_vm::non_extensible(&n))) {
            return { let _a58 = Error::Link; reject(c, _a58) };
        }
        if ((n.kind == 28i8) && (((((((((((((!(crate::value::is_string(n.value)) && (crate::source_vm::initialized(&n) || !(crate::value::is_undefined(n.value)))) || (!(crate::value::is_null(n.namespace_value)) && ((!(crate::source_vm::initialized(&n)) || !({ let _a59 = n.namespace_value; registered__View(s, _a59) })) || (crate::source_vm::symbol_node(n.namespace_value) >= row)))) || (n.count != 0u32)) || (n.start != 0u32)) || (n.keys != 0u32)) || (crate::source_vm::key_count(&n) != 0u32)) || ({ let _a60: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a60, s.extras) } != 0u32)) || (crate::source_vm::shape_id(&n) != 0u32)) || (n.function != 0u32)) || (n.length != 0u32)) || !(crate::source_vm::implicit_parent(&n))) || !(crate::value::is_undefined({ let _a61: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a61, s.extras) }))) || crate::source_vm::non_extensible(&n))) {
            return { let _a62 = Error::Link; reject(c, _a62) };
        }
        if ((n.kind == 28i8) && crate::source_vm::initialized(&n)) {
            registrations = (registrations).wrapping_add(1i64);
        }
        if ((n.kind == 24i8) && (((((!(crate::value::is_object(n.value)) || (((crate::value::id(n.value)) as i64) >= row)) || !(crate::value::is_object(n.namespace_value))) || (n.count != 0u32)) || (n.start != 0u32)) || !(crate::value::is_null({ let _a63: crate::source_vm::Node = *(&n); crate::source_vm::proto(&_a63, s.extras) })))) {
            return { let _a64 = Error::Link; reject(c, _a64) };
        }
        if ((((n.kind == 4i8) && crate::realm::builtin_code_is(n.function, crate::realm::Builtin::ProxyRevoke)) && !(crate::value::is_null(n.value))) && !(((crate::value::is_object(n.value) && (((crate::value::id(n.value)) as i64) < row)) && (s.nodes[(crate::value::id(n.value)) as usize].kind == 24i8)))) {
            return { let _a65 = Error::Link; reject(c, _a65) };
        }
        if ((n.kind == 25i8) && ((((!(crate::value::is_object(n.value)) || (((crate::value::id(n.value)) as i64) >= row)) || !(callable_kind(((s.nodes[(crate::value::id(n.value)) as usize].kind) as i64)))) || (n.function != 0u32)) || (n.length != 0u32))) {
            return { let _a66 = Error::Link; reject(c, _a66) };
        }
        if ((n.kind == 16i8) && ((n.function > 1u32) || ((n.function == 1u32) && !(((crate::value::is_object(n.value) && (((crate::value::id(n.value)) as i64) < ((s.nodes).len() as i64))) && (s.nodes[(crate::value::id(n.value)) as usize].kind == 24i8)))))) {
            return { let _a67 = Error::Link; reject(c, _a67) };
        }
        if ((n.kind == 23i8) && !({ let _a68: crate::source_vm::Node = *(&n); iterator_valid__View(s, &_a68) })) {
            return { let _a69 = Error::Link; reject(c, _a69) };
        }
        if ((n.kind == 22i8) && (((((crate::realm::wrapper_type(n.value) < 0i64) && !(crate::value::is_symbol(n.value))) && !(crate::value::is_bigint(n.value))) || (n.count != 0u32)) || (n.start != 0u32))) {
            return { let _a70 = Error::Link; reject(c, _a70) };
        }
        if (((n.kind == 20i8) && (((n.length > 3u32) || ((n.function != crate::value::no_row()) && !({ let _a71 = n.function; cont_is__View(s, _a71, 0i64) }))) || ((n.length != 3u32) && (n.function == crate::value::no_row())))) || ((n.kind == 21i8) && !({ let _a72 = n.function; cont_is__View(s, _a72, 2i64) }))) {
            return { let _a73 = Error::Link; reject(c, _a73) };
        }
        if ((((((((n.kind == 17i8) && (n.length > 1u32)) || ((n.kind == 18i8) && (((n.length > 2u32) || (!(crate::value::is_undefined(n.value)) && ((n.length != 2u32) || !(crate::value::is_object(n.value))))) || (n.function > 2147483647u32)))) || ((n.kind == 19i8) && (n.length != 0u32))) || (((n.kind == 7i8) || (n.kind == 8i8)) && (n.length > 1u32))) || ((n.kind == 12i8) && (n.length > 1u32))) || ((n.kind == 6i8) && (n.length > 1u32))) || ((n.kind == 5i8) && (n.length > 1u32))) {
            return { let _a74 = Error::Link; reject(c, _a74) };
        }
        if ((n.kind == 3i8) && (((n.length > 2u32) || ((n.length == 1u32) && crate::source_vm::immutable(&n))) || ((n.length == 2u32) && (!(crate::source_vm::immutable(&n)) || !(crate::source_vm::initialized(&n)))))) {
            return { let _a75 = Error::Link; reject(c, _a75) };
        }
        if ((n.kind == 1i8) && ((((n.length) as i64) > l.values) || (n.length > 4294967295u32))) {
            return { let _a76 = Error::Allocator; reject(c, _a76) };
        }
        if ((n.kind == 1i8) && (((crate::source_vm::array_flags(&n) > 15u32) || (((n.function & 2u32) != 0u32) && !(crate::source_vm::initialized(&n)))) || (((n.function & 12u32) != 0u32) && ((crate::source_vm::initialized(&n) || !(crate::source_vm::non_extensible(&n))) || ((n.function & 4u32) == 0u32))))) {
            return { let _a77 = Error::Link; reject(c, _a77) };
        }
        if (crate::source_vm::non_extensible(&n) && (!(named(((n.kind) as i64))) || (((n.kind == 2i8) && (crate::source_vm::key_count(&n) == 0u32)) && !(crate::source_vm::initialized(&n))))) {
            return { let _a78 = Error::Link; reject(c, _a78) };
        }
        if (((n.kind == 14i8) && (n.length != 0u32)) || ((n.kind == 16i8) && (((((n.count != 0u32) || crate::source_vm::initialized(&n)) || (n.start > n.length)) || (n.length > crate::source_vm::key_count(&n))) || (!(crate::value::is_undefined(n.value)) && !(crate::value::is_object(n.value)))))) {
            return { let _a79 = Error::Link; reject(c, _a79) };
        }
        let mut local: i64 = if shaped(&n) {
            crate::gs_std_std::min__i64(crate::source_vm::inline_slots__cref_Node(&n), ((crate::source_vm::key_count(&n)) as i64))
        } else { 0i64 };
        if (n.kind == 0i8) {
            if if (local >= 3i64) {
                !({ let _a80 = { let _a81: crate::source_vm::Node = *(&n); crate::source_vm::inline_field(&_a81, 2i64) }; slot_value__View(s, _a80) })
            } else { ((n.function != 0u32) || (n.length != 0u32)) } {
                return { let _a82 = Error::Link; reject(c, _a82) };
            }
            if crate::source_vm::object_slots(&n) {
                if if (local >= 4i64) {
                    !({ let _a83 = { let _a84: crate::source_vm::Node = *(&n); crate::source_vm::inline_field(&_a84, 3i64) }; slot_value__View(s, _a83) })
                } else { ((n.start != 0u32) || (n.count != 0u32)) } {
                    return { let _a85 = Error::Link; reject(c, _a85) };
                }
            }
        }
        let mut first: bool = ((local > 0i64) && (n.kind != 34i8));
        let mut second: bool = ((local > 1i64) || ((local > 0i64) && (n.kind == 34i8)));
        if (((((!(if first {
            { let _a86 = n.value; slot_value__View(s, _a86) }
        } else { { let _a87 = n.value; value__View(s, _a87, false, false) } }) || !(if second {
            { let _a88 = n.namespace_value; slot_value__View(s, _a88) }
        } else { { let _a89 = n.namespace_value; value__View(s, _a89, false, false) } })) || !({ let _a90 = { let _a91: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a91, s.extras) }; value__View(s, _a90, false, false) })) || ((crate::source_vm::site_row(&n) != crate::value::no_row()) && (((crate::source_vm::site_row(&n)) as i64) >= ((s.locations).len() as i64)))) || (crate::source_vm::form_origin(&n) > 2147483647i64)) || ((!(crate::source_vm::implicit_parent(&n)) && !(crate::value::is_null({ let _a92: crate::source_vm::Node = *(&n); crate::source_vm::proto(&_a92, s.extras) }))) && (!(crate::value::is_object({ let _a93: crate::source_vm::Node = *(&n); crate::source_vm::proto(&_a93, s.extras) })) || !({ let _a94 = { let _a95: crate::source_vm::Node = *(&n); crate::source_vm::proto(&_a95, s.extras) }; value__View(s, _a94, false, false) })))) {
            return { let _a96 = Error::Link; reject(c, _a96) };
        }
        has_memo = (((has_memo || (shaped(&n) && ({ let _a97: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a97, s.extras) } > 0u32))) || ((n.kind == 26i8) && (n.count > 0u32))) || ((n.kind == 35i8) && (n.count > 0u32)));
        if !({ let _a98: crate::source_vm::Node = *(&n); argument_links__View(s, &_a98, row, c) }) {
            return { let _a99 = Error::Link; reject(c, _a99) };
        }
        if ((n.kind == 2i8) && ((!(range(((n.function) as i64), 1i64, ((s.functions).len() as i64))) || (n.count != s.functions[(n.function) as usize].captures)) || (!(crate::value::is_undefined(n.value)) && !(crate::value::is_object(n.value))))) {
            return { let _a100 = Error::Link; reject(c, _a100) };
        }
        if ((((n.kind == 2i8) && (s.functions[(n.function) as usize].kind >= 2i64)) && (crate::source_vm::key_count(&n) == 0u32)) && !(crate::source_vm::initialized(&n))) {
            return { let _a101 = Error::Link; reject(c, _a101) };
        }
        if crate::source_vm::bitmap_array(&n) {
            if ((((((!(application) || (row < base_nodes)) || (((n.start) as i64) < base_values)) || crate::source_vm::initialized(&n)) || (n.count < 9u32)) || (n.count > 8388608u32)) || (((n.start) as i64) >= ((s.values).len() as i64))) {
                return { let _a102 = Error::Link; reject(c, _a102) };
            }
            let mut header: crate::value::Value = s.values[(n.start) as usize];
            let mut mask: u32 = crate::value::payload(header);
            let mut count: i64 = crate::gs_std_std::popcount(((mask) as u64));
            if ((count < 4i64) || ((((mask) as u64)).wrapping_shr((crate::gs_std_std::min__u32(n.count, 32u32)) as u32) != 0u64)) {
                return { let _a103 = Error::Link; reject(c, _a103) };
            }
            omitted = (omitted).wrapping_add((count).wrapping_sub(1i64));
            let mut index: i64 = crate::source_vm::fill_index(header);
            if (index != 0i64) {
                if (index > ((arrays.fills).len() as i64)) {
                    return { let _a104 = Error::Link; reject(c, _a104) };
                }
                let mut fill: crate::source_vm::ArrayFill = arrays.fills[((index).wrapping_sub(1i64)) as usize];
                let mut end: i64 = if (index == ((arrays.fills).len() as i64)) {
                    ((arrays.filled).len() as i64)
                } else { ((arrays.fills[(index) as usize].start) as i64) };
                if ((((((fill.owner) as i64) != row) || !(range(((fill.start) as i64), count, ((arrays.filled).len() as i64)))) || ((((fill.start) as i64)).wrapping_add(count) != end)) || ((index == 1i64) && (fill.start != 0u32))) {
                    return { let _a105 = Error::Link; reject(c, _a105) };
                }
                fill_count = (fill_count).wrapping_add(1i64);
            }
        }
        if has_values(&n) {
            if (!(range(((n.start) as i64), { let _a106: crate::source_vm::Node = *(&n); crate::source_vm::element_width(&_a106, s.values) }, ((s.values).len() as i64))) || ((n.kind == 7i8) && ((n.count % 2u32) != 0u32))) {
                return { let _a107 = Error::Link; reject(c, _a107) };
            }
        }
        if (((n.kind == 7i8) || (n.kind == 8i8)) && !(routes_row__View(s, n, c))) {
            return if (c.error == Error::None) {
                { let _a108 = Error::Link; reject(c, _a108) }
            } else { false };
        }
        if (n.kind == 35i8) {
            if !({ let _a109 = ((n.count) as i64); poll(c, _a109) }) {
                return false;
            }
            let mut h: i64 = { let _a110: crate::source_vm::Node = *(&n); collection_holes__View(s, &_a110, c) };
            if (h == -2i64) {
                return false;
            }
            if (h < 0i64) {
                return { let _a111 = Error::Link; reject(c, _a111) };
            }
            array_holes = (array_holes).wrapping_add(h);
        }
        if (n.kind == 31i8) {
            if !({ let _a112 = ((n.count) as i64); poll(c, _a112) }) {
                return false;
            }
            for &v in (&(s.values)[(n.start) as usize..((n.start).wrapping_add(n.count)) as usize])[..].iter() {
                if !(crate::value::is_string(v)) {
                    return { let _a113 = Error::Link; reject(c, _a113) };
                }
            }
        }
        if elements(&n) {
            if (((n.kind == 1i8) && crate::source_vm::initialized(&n)) && (n.count != 0u32)) {
                return { let _a114 = Error::Link; reject(c, _a114) };
            }
            has_memo = (has_memo || (n.count > 0u32));
            if !({ let _a115 = ((n.count) as i64); poll(c, _a115) }) {
                return false;
            }
            if crate::source_vm::bitmap_array(&n) {
                let mut header: crate::value::Value = s.values[(n.start) as usize];
                for i in 0u32..(n.count) {
                    let mut offset: i64 = crate::source_vm::bitmap_offset(crate::value::payload(header), ((i) as i64));
                    let mut v: crate::value::Value = { let _a116 = ((n.start) as i64); crate::source_vm::bitmap_slot(s.values, arrays.fills, arrays.filled, _a116, ((i) as i64)) };
                    if crate::value::is_hole(v) {
                        if (offset >= 0i64) {
                            array_holes = (array_holes).wrapping_add(1i64);
                        }
                    } else if ((i >= n.length) || !(value__View(s, v, false, false))) {
                        return { let _a117 = Error::Link; reject(c, _a117) };
                    }
                }
            } else { { for (_i118, &v) in (&(s.values)[(n.start) as usize..((n.start).wrapping_add(n.count)) as usize])[..].iter().enumerate() {
                    let i: i64 = _i118 as i64;
                    if crate::value::is_hole(v) {
                        array_holes = (array_holes).wrapping_add(1i64);
                    } else if ((n.kind == 1i8) && (i >= ((n.length) as i64))) {
                        return { let _a119 = Error::Link; reject(c, _a119) };
                    }
                } } }
        }
        if (n.kind == 15i8) {
            has_memo = (has_memo || (n.count > 0u32));
            if (n.length > n.count) {
                return { let _a120 = Error::Link; reject(c, _a120) };
            }
            let mut input: crate::value::Value = n.namespace_value;
            if (((crate::value::tag(input) > 1i64) && ((!(crate::value::is_object(input)) || ((s.nodes[(crate::value::id(input)) as usize].kind != 5i8) && (s.nodes[(crate::value::id(input)) as usize].kind != 12i8))) || (s.nodes[(crate::value::id(input)) as usize].count != n.count))) || ((crate::value::tag(input) <= 1i64) && (n.count != 0u32))) {
                return { let _a121 = Error::Link; reject(c, _a121) };
            }
        }
        if ((n.kind == 4i8) && ((((n.function) as i64) >= crate::realm::builtin_count()) || (n.function == 9u32))) {
            return { let _a122 = Error::Unsupported; reject(c, _a122) };
        }
        if (n.kind == 13i8) {
            if ((n.function != 0u32) && (crate::source_vm::error_fault(((n.function) as i64)) == crate::source_vm::Fault::InvalidState)) {
                return { let _a123 = Error::Unsupported; reject(c, _a123) };
            }
            if (!(crate::value::is_undefined(n.value)) && ((n.function == 0u32) || !(crate::value::is_string(n.value)))) {
                return { let _a124 = Error::Link; reject(c, _a124) };
            }
        }
        if ((((n.kind == 9i8) || (n.kind == 10i8)) && (!(crate::value::is_string(n.value)) || (!(crate::value::is_null(n.namespace_value)) && !(crate::value::is_string(n.namespace_value))))) || ((n.kind == 11i8) && (crate::value::tag(n.value) > 4i64))) {
            return { let _a125 = Error::Link; reject(c, _a125) };
        }
        if (application && crate::value::is_symbol({ let _a126: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a126, s.extras) })) {
            let mut brand: i64 = crate::source_vm::symbol_node({ let _a127: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a127, s.extras) });
            if ((!(crate::private::private_holder(((n.kind) as i64))) || (brand < 0i64)) || crate::source_vm::initialized(&s.nodes[(brand) as usize])) {
                return { let _a128 = Error::Link; reject(c, _a128) };
            }
        } else if ((!(crate::value::is_undefined({ let _a129: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a129, s.extras) })) && !(crate::value::is_null({ let _a130: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a130, s.extras) }))) && (!(crate::value::is_object({ let _a131: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a131, s.extras) })) || (s.nodes[(crate::value::id({ let _a132: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a132, s.extras) })) as usize].kind != 7i8))) {
            if (((!(crate::value::is_object({ let _a133: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a133, s.extras) })) || (s.nodes[(crate::value::id({ let _a134: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a134, s.extras) })) as usize].kind != 29i8)) || !(crate::private::private_holder(((n.kind) as i64)))) || (((crate::value::id({ let _a135: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a135, s.extras) })) as i64) <= row)) {
                return { let _a136 = Error::Link; reject(c, _a136) };
            }
            owners = (owners).wrapping_add(1i64);
        }
        if (n.kind == 29i8) {
            private_rows = (private_rows).wrapping_add(1i64);
        }
    }
    if (((omitted != arrays.omitted) || (fill_count != ((arrays.fills).len() as i64))) || ((fill_count == 0i64) && (((arrays.filled).len() as i64) != 0i64))) {
        return { let _a137 = Error::Link; reject(c, _a137) };
    }
    if ((extensions != ((s.extras).len() as i64)) || (end_of_buffers != s.header.buffer_end)) {
        return { let _a138 = Error::Link; reject(c, _a138) };
    }
    if ((private_rows > 0i64) && !(private_owners__View(s, c, owners, private_rows))) {
        return false;
    }
    let mut chained: i64 = 0i64;
    let mut at: crate::value::Value = s.header.registry;
    while !(crate::value::is_null(at)) {
        if !(poll(c, 1i64)) {
            return false;
        }
        if (!(registered__View(s, at)) || (chained >= registrations)) {
            return { let _a139 = Error::Link; reject(c, _a139) };
        }
        chained = (chained).wrapping_add(1i64);
        at = s.nodes[(crate::source_vm::symbol_node(at)) as usize].namespace_value;
    }
    if (chained != registrations) {
        return { let _a140 = Error::Link; reject(c, _a140) };
    }
    if (has_memo && !(memo_ranges__View(s, c))) {
        return false;
    }
    if (!(property_model__View(s, c)) || !(key_runs__View(s, c))) {
        return false;
    }
    if !(conts_valid__View(s, c)) {
        return false;
    }
    if (holes != array_holes) {
        return { let _a141 = Error::Link; reject(c, _a141) };
    }
    let mut previous: i64 = -1i64;
    for &b in (s.bindings)[..].iter() {
        if !(poll(c, 1i64)) {
            return false;
        }
        if (((b.id <= previous) || (b.generation <= 0i64)) || !({ let _a142 = b.value; value__View(s, _a142, false, false) })) {
            return { let _a143 = Error::Identity; reject(c, _a143) };
        }
        previous = b.id;
    }
    return true;
}

pub fn ends__View(s: &View<'_>) -> [i64; 28] {
    return [
        ((s.code_bytes).len() as i64), ((s.functions).len() as i64), ((s.code_constants).len() as i64), ((s.children).len() as i64), ((s.ops).len() as i64), ((s.code_units).len() as i64), ((s.nodes).len() as i64), ((s.values).len() as i64), ((s.properties).len() as i64), ((s.units).len() as i64), ((s.constants).len() as i64), ((s.bytes).len() as i64), ((s.sources).len() as i64), ((s.bindings).len() as i64), ((s.code_strings).len() as i64), ((s.strings).len() as i64), 
        ((s.latin1).len() as i64), ((s.shapes).len() as i64), ((s.accessors).len() as i64), ((s.keys).len() as i64), ((s.conts).len() as i64), ((s.sites).len() as i64), ((s.site_sources).len() as i64), ((s.site_records).len() as i64), ((s.patterns).len() as i64), ((s.pattern_ops).len() as i64), ((s.buffer_data).len() as i64), ((s.locations).len() as i64)
    ];
}

pub fn array_image__cref_View<'a, 'b>(s: &'a View<'b>) -> ArrayImage<'b> {
    return s.arrays;
}

pub fn footprint__View(s: &View<'_>) -> i64 {
    return (core::mem::size_of::<Snapshot>() as i64).wrapping_add(payload_bytes__View(s));
}

pub fn payload_bytes__View(s: &View<'_>) -> i64 {
    let mut a: ArrayImage<'_> = array_image__cref_View(s);
    return ((((((((((((((((((((((((((((((((bbp_rt::bytes_of(&(a.fills)[..])).len() as i64)).wrapping_add(((bbp_rt::bytes_of(&(a.filled)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.code_bytes)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.functions)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.code_constants)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.children)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.ops)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.code_units)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.nodes)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.extras)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.values)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.properties)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.units)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.constants)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.bytes)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.sources)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.locations)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.bindings)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.latin1)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.code_strings)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.strings)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.shapes)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.accessors)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.keys)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.conts)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.sites)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.site_sources)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.site_records)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.patterns)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(s.pattern_ops)[..])).len() as i64))).wrapping_add(((s.buffer_data).len() as i64));
}

pub fn code_valid__View(s: &View<'_>, c: &mut Control, cold: &[u32], prefix: &[crate::source_vm::Ins]) -> bool {
    let mut total: i64 = (((prefix).len() as i64)).wrapping_add(((s.ops).len() as i64));
    if (((((s.functions).len() as i64) == 0i64) || (((s.functions).len() as i64) > 1048576i64)) || (((s.code_bytes).len() as i64) > 67108864i64)) {
        return { let _a0 = Error::Code; reject(c, _a0) };
    }
    for &r in (s.code_strings)[..].iter() {
        if !(poll(c, 1i64)) {
            return false;
        }
        if !(range(((r.start) as i64), ((r.len) as i64), ((s.code_units).len() as i64))) {
            return { let _a1 = Error::Code; reject(c, _a1) };
        }
    }
    for &v in (s.code_constants)[..].iter() {
        if !(poll(c, 1i64)) {
            return false;
        }
        if !(value__View(s, v, true, false)) {
            return { let _a2 = Error::Code; reject(c, _a2) };
        }
    }
    for &id in (s.children)[..].iter() {
        if !(poll(c, 1i64)) {
            return false;
        }
        if !(range(((id) as i64), 1i64, ((s.functions).len() as i64))) {
            return { let _a3 = Error::Code; reject(c, _a3) };
        }
    }
    if !(crate::program::source_text(s.code_bytes)) {
        return { let _a4 = Error::Code; reject(c, _a4) };
    }
    let mut scratch: i64 = code_scratch(total, ((s.sites).len() as i64), ((s.pattern_ops).len() as i64));
    if (scratch > (c.bytes).wrapping_sub(footprint__View(s))) {
        return { let _a5 = Error::Bytes; reject(c, _a5) };
    }
    c.validation_peak = crate::gs_std_std::max__i64(c.validation_peak, scratch);
    let mut used: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
    (used).resize_with_val((total) as usize, false);
    let mut next: i64 = 0i64;
    for (_i6, &f) in (s.functions)[..].iter().enumerate() {
        let id: i64 = _i6 as i64;
        if !(poll(c, 1i64)) {
            return false;
        }
        if ((id < ((cold).len() as i64)) && (bbp_rt::idx_nobc(&(cold)[..], (id) as usize) != 0u32)) {
            continue;
        }
        if (((((((((((((f.count <= 0u32) || !(range(((f.start) as i64), ((f.count) as i64), total))) || !(range(((f.constants) as i64), 0i64, ((s.code_constants).len() as i64)))) || !(range(((f.children) as i64), 0i64, ((s.children).len() as i64)))) || (f.params < 0u32)) || (f.params > f.locals)) || (f.locals > 65535u32)) || (f.captures < 0u32)) || (f.captures > 65535u32)) || (f.kind < 0i64)) || (f.kind > 4i64)) || !(range(((f.name_start) as i64), ((f.name_len) as i64), ((s.code_units).len() as i64)))) || (f.length > 65535u32)) {
            return { let _a7 = Error::Code; reject(c, _a7) };
        }
        if ((f.has_text && ((((f.text_start >= f.text_end) || !(range(((f.text_start) as i64), (((f.text_end).wrapping_sub(f.text_start)) as i64), ((s.code_bytes).len() as i64)))) || !({ let _a8 = ((f.text_start) as i64); crate::program::boundary(s.code_bytes, _a8) })) || !({ let _a9 = ((f.text_end) as i64); crate::program::boundary(s.code_bytes, _a9) }))) || (!(f.has_text) && ((f.text_start != 0u32) || (f.text_end != 0u32)))) {
            return { let _a10 = Error::Code; reject(c, _a10) };
        }
        if (((f.start) as i64) < ((prefix).len() as i64)) {
            if (!(range(((f.start) as i64), ((f.count) as i64), ((prefix).len() as i64))) || !({ let _a11 = ((f.count) as i64); poll(c, _a11) })) {
                return { let _a12 = Error::Code; reject(c, _a12) };
            }
            for pc in (f.start)..((f.start).wrapping_add(f.count)) {
                if used[(pc) as usize] {
                    return { let _a13 = Error::Code; reject(c, _a13) };
                }
                used[(pc) as usize] = true;
            }
            next = (next).wrapping_add(((f.count) as i64));
            continue;
        }
        if (s.ops[((((f.start) as i64)).wrapping_sub(((prefix).len() as i64))) as usize].depth != 0i32) {
            return { let _a14 = Error::Code; reject(c, _a14) };
        }
        let mut offset: i64 = 0i64;
        for pc in (f.start)..((f.start).wrapping_add(f.count)) {
            if !(poll(c, 1i64)) {
                return false;
            }
            if used[(pc) as usize] {
                return { let _a15 = Error::Code; reject(c, _a15) };
            }
            used[(pc) as usize] = true;
            let mut op: crate::source_vm::Op = bbp_rt::idx_nobc(&(s.ops)[..], ((((pc) as i64)).wrapping_sub(((prefix).len() as i64))) as usize);
            let mut descriptor: i64 = crate::export_schema::export_descriptor(((op.code) as i64));
            if (((((((descriptor < 0i64) || (op.direct_eval && !(crate::export_schema::export_direct_eval_call(((op.code) as i64))))) || (((op.offset) as i64) != offset)) || (op.end < op.start)) || !(range(((op.start) as i64), (((op.end).wrapping_sub(op.start)) as i64), ((s.code_bytes).len() as i64)))) || (op.depth < -1i32)) || (op.depth > 65536i32)) {
                return { let _a16 = Error::Code; reject(c, _a16) };
            }
            if (!({ let _a17 = ((op.start) as i64); crate::program::boundary(s.code_bytes, _a17) }) || !({ let _a18 = ((op.end) as i64); crate::program::boundary(s.code_bytes, _a18) })) {
                return { let _a19 = Error::Code; reject(c, _a19) };
            }
            let mut kind: i64 = ((descriptor).wrapping_shr((8i64) as u32) & 255i64);
            let mut width: i64 = (descriptor).wrapping_shr((16i64) as u32);
            offset = (offset).wrapping_add((width).wrapping_add(1i64));
            if (((width == 0i64) && (op.arg != 0u32)) || ((width == 2i64) && (op.arg > 65535u32))) {
                return { let _a20 = Error::Code; reject(c, _a20) };
            }
            if (((((kind == 1i64) && !(range(((op.arg) as i64), 1i64, (((s.code_constants).len() as i64)).wrapping_sub(((f.constants) as i64))))) || ((kind == 2i64) && (op.arg >= f.locals))) || ((kind == 4i64) && !(range(((op.arg) as i64), 1i64, (((s.children).len() as i64)).wrapping_sub(((f.children) as i64)))))) || ((kind == 5i64) && (op.arg >= f.captures))) {
                return { let _a21 = Error::Code; reject(c, _a21) };
            }
            if (((kind == 1i64) && crate::export_schema::export_name_operand(((op.code) as i64))) && !(crate::value::is_string(s.code_constants[((f.constants).wrapping_add(op.arg)) as usize]))) {
                return { let _a22 = Error::Code; reject(c, _a22) };
            }
            if ((((kind == 3i64) && !(range((((op.arg) as i64)).wrapping_sub(((f.start) as i64)), 1i64, ((f.count) as i64)))) || ((op.code == 194u8) && (crate::export_schema::export_form_arity(((op.arg) as i64)) < 0i64))) || ((kind == 6i64) && !(crate::program::selector(((op.code) as i64), ((op.arg) as i64))))) {
                return { let _a23 = Error::Code; reject(c, _a23) };
            }
            let (mut pop, mut push) = effect__View(s, f, op);
            if ((pop < 0i64) || (push < 0i64)) {
                return { let _a24 = Error::Code; reject(c, _a24) };
            }
            if (op.depth >= 0i32) {
                if ((((op.depth) as i64) < pop) || (((((op.depth) as i64)).wrapping_sub(pop)).wrapping_add(push) > 65536i64)) {
                    return { let _a25 = Error::Code; reject(c, _a25) };
                }
                let mut next_flow: i64 = crate::source_vm::flow(((op.code) as i64));
                if (next_flow != 4i64) {
                    for edge in 0i64..(if ((next_flow == 2i64) || (next_flow == 3i64)) {
                        2i64
                    } else { 1i64 }) {
                        let mut target: u32 = if ((next_flow != 0i64) && (edge == 0i64)) {
                            op.arg
                        } else { (pc).wrapping_add(1u32) };
                        let mut extra: i64 = if ((next_flow == 3i64) && (edge == 0i64)) {
                            1i64
                        } else { 0i64 };
                        if (!(range((((target) as i64)).wrapping_sub(((f.start) as i64)), 1i64, ((f.count) as i64))) || (((s.ops[((((target) as i64)).wrapping_sub(((prefix).len() as i64))) as usize].depth) as i64) != (((((op.depth) as i64)).wrapping_sub(pop)).wrapping_add(push)).wrapping_add(extra))) {
                            return { let _a26 = Error::Code; reject(c, _a26) };
                        }
                    }
                }
            }
        }
        next = (next).wrapping_add(((f.count) as i64));
    }
    if (next != total) {
        return { let _a27 = Error::Code; reject(c, _a27) };
    }
    return (sites_valid__View(s, c, cold, prefix) && patterns_valid__View(s, c, prefix));
}

pub fn value__View(s: &View<'_>, mut v: crate::value::Value, code: bool, constant: bool) -> bool {
    if !(crate::value::valid_encoding(v)) {
        return false;
    }
    return match crate::value::parts(v) {
        crate::value::ValueParts::Symbol { s: x__s, } => {
            struct _Payload { s: u32, }
            let x = _Payload { s: x__s, };
            if (code || constant) {
                (((crate::export_schema::export_well_known_symbol(((x.s) as i64))).len() as i64) > 0i64)
            } else { { let _a0 = ((x.s) as i64); crate::source_vm::symbol_payload(s.nodes, _a0) } }
        },
        crate::value::ValueParts::BigInt { b: x__b, } => {
            struct _Payload { b: u32, }
            let x = _Payload { b: x__b, };
            { let _a1 = ((x.b) as i64); integer_value__View(s, _a1, code) }
        },
        crate::value::ValueParts::Empty | crate::value::ValueParts::Accessor { .. } => false,
        crate::value::ValueParts::Object { o: o__o, } => {
            struct _Payload { o: u32, }
            let o = _Payload { o: o__o, };
            (!(code) && range(((o.o) as i64), 1i64, ((s.nodes).len() as i64)))
        },
        crate::value::ValueParts::String { s: x__s, } => {
            struct _Payload { s: u32, }
            let x = _Payload { s: x__s, };
            range(((x.s) as i64), 1i64, if code {
                ((s.code_strings).len() as i64)
            } else { ((s.strings).len() as i64) })
        },
        _ => true,
    };
}

pub fn integer_value__View(s: &View<'_>, id: i64, code: bool) -> bool {
    if !(range(id, 1i64, if code {
        ((s.code_strings).len() as i64)
    } else { ((s.strings).len() as i64) })) {
        return false;
    }
    let mut r: crate::source_vm::Str = if code {
        s.code_strings[(id) as usize]
    } else { s.strings[(id) as usize] };
    if ((r.len == 0u32) || !(range(((r.start) as i64), ((r.len) as i64), if code {
        ((s.code_units).len() as i64)
    } else if r.wide {
        ((s.units).len() as i64)
    } else { ((s.latin1).len() as i64) }))) {
        return false;
    }
    let mut sign: u32 = if code {
        ((s.code_units[(r.start) as usize]) as u32)
    } else { unit_at__View(s, r, 0i64) };
    let mut high: u32 = if code {
        ((s.code_units[(((r.start).wrapping_add(r.len)).wrapping_sub(1u32)) as usize]) as u32)
    } else { { let _a0 = (((r.len).wrapping_sub(1u32)) as i64); unit_at__View(s, r, _a0) } };
    return ((sign <= 1u32) && if (r.len == 1u32) {
        (sign == 0u32)
    } else { (high != 0u32) });
}

#[inline(always)]
pub fn unit_at__View(s: &View<'_>, mut r: crate::source_vm::Str, i: i64) -> u32 {
    return if r.wide {
        ((s.units[((((r.start) as i64)).wrapping_add(i)) as usize]) as u32)
    } else { ((s.latin1[((((r.start) as i64)).wrapping_add(i)) as usize]) as u32) };
}

pub fn effect__View(s: &View<'_>, mut f: crate::source_vm::Function, mut op: crate::source_vm::Op) -> (i64, i64) {
    let mut e: i64 = crate::export_schema::export_stack_effect(((op.code) as i64));
    let mut captures: u32 = if ((e >= 0i64) && (((e).wrapping_shr((24i64) as u32) & 15i64) == 2i64)) {
        s.functions[(s.children[((f.children).wrapping_add(op.arg)) as usize]) as usize].captures
    } else { 0u32 };
    return crate::source_vm::effect_word(e, op, ((captures) as i64));
}

pub fn sites_valid__View(s: &View<'_>, c: &mut Control, cold: &[u32], prefix: &[crate::source_vm::Ins]) -> bool {
    let mut marked: i64 = 0i64;
    for &op in (s.ops)[..].iter() {
        if op.direct_eval {
            marked = (marked).wrapping_add(1i64);
        }
    }
    for &ins in (prefix)[..].iter() {
        match ins {
            crate::source_vm::Ins::DirectEval { .. } => {
                marked = (marked).wrapping_add(1i64);
            },
            _ => {
            },
        }
    }
    if ((marked != ((s.sites).len() as i64)) || !({ let _a0 = (((s.sites).len() as i64)).wrapping_add(((s.site_sources).len() as i64)); poll(c, _a0) })) {
        return { let _a1 = Error::Code; reject(c, _a1) };
    }
    if (((s.sites).len() as i64) == 0i64) {
        return if ((((s.site_sources).len() as i64) == 0i64) && (((s.site_records).len() as i64) == 0i64)) {
            true
        } else { { let _a2 = Error::Code; reject(c, _a2) } };
    }
    let mut owner: bbp_rt::ArenaVec<u32> = bbp_rt::ArenaVec::new();
    { let _rn3 = ((((prefix).len() as i64)).wrapping_add(((s.ops).len() as i64))) as usize; let _rv4 = 0u32; (owner).resize_with_val(_rn3, _rv4) };
    for (_i5, &f) in (s.functions)[..].iter().enumerate() {
        let id: i64 = _i5 as i64;
        if ((id < ((cold).len() as i64)) && (bbp_rt::idx_nobc(&(cold)[..], (id) as usize) != 0u32)) {
            continue;
        }
        for pc in (f.start)..((f.start).wrapping_add(f.count)) {
            { let _ix6 = (pc) as usize; let _rhs7 = ((id) as u32); owner[_ix6] = _rhs7; }
        }
    }
    let mut sources: i64 = 0i64;
    let mut records: i64 = 0i64;
    let mut previous: i64 = -1i64;
    for &site in (s.sites)[..].iter() {
        if (((((((((((site.op) as i64) <= previous) || (((site.op) as i64) >= ((owner).len() as i64))) || !({ let _a8 = ((site.op) as i64); direct_at(prefix, s.ops, _a8) })) || (((site.sources) as i64) != sources)) || (((site.record) as i64) != records)) || (site.length == 0u32)) || (site.count > 65535u32)) || !(range(sources, ((site.count) as i64), ((s.site_sources).len() as i64)))) || !(range(records, ((site.length) as i64), ((s.site_records).len() as i64)))) {
            return { let _a9 = Error::Code; reject(c, _a9) };
        }
        let mut f: crate::source_vm::Function = s.functions[(owner[(site.op) as usize]) as usize];
        let mut last: i64 = -1i64;
        let mut receivers: i64 = 0i64;
        for &x in (&(s.site_sources)[(sources) as usize..((sources).wrapping_add(((site.count) as i64))) as usize])[..].iter() {
            let mut kind: i64 = ((x.kind) as i64);
            let mut role: i64 = ((x.role) as i64);
            if (((((kind > 5i64) || (role > 5i64)) || (role < last)) || (((role == last) && (role != 0i64)) && (role != 3i64))) || ((x.cell && (role != 0i64)) && (role != 5i64))) {
                return { let _a10 = Error::Code; reject(c, _a10) };
            }
            if ((((kind == 0i64) && (x.index >= f.locals)) || ((kind == 1i64) && (x.index >= f.captures))) || (((kind != 0i64) && (kind != 1i64)) && (x.index != 0u32))) {
                return { let _a11 = Error::Code; reject(c, _a11) };
            }
            if (role == 1i64) {
                receivers = (receivers).wrapping_add(1i64);
            }
            last = role;
        }
        if (receivers != 1i64) {
            return { let _a12 = Error::Code; reject(c, _a12) };
        }
        previous = ((site.op) as i64);
        sources = (sources).wrapping_add(((site.count) as i64));
        records = (records).wrapping_add(((site.length) as i64));
    }
    return if ((sources == ((s.site_sources).len() as i64)) && (records == ((s.site_records).len() as i64))) {
        true
    } else { { let _a13 = Error::Code; reject(c, _a13) } };
}

pub fn patterns_valid__View(s: &View<'_>, c: &mut Control, prefix: &[crate::source_vm::Ins]) -> bool {
    let mut count: i64 = (((prefix).len() as i64)).wrapping_add(((s.ops).len() as i64));
    if !({ let _a0 = (((s.patterns).len() as i64)).wrapping_add(((s.pattern_ops).len() as i64)); poll(c, _a0) }) {
        return false;
    }
    let mut literals: i64 = 0i64;
    for &ins in (prefix)[..].iter() {
        match ins {
            crate::source_vm::Ins::RegExpLiteral { .. } => {
                literals = (literals).wrapping_add(1i64);
            },
            _ => {
            },
        }
    }
    for &op in (s.ops)[..].iter() {
        if (op.code == 115u8) {
            literals = (literals).wrapping_add(1i64);
        }
    }
    let mut ops: i64 = 0i64;
    let mut previous: i64 = -1i64;
    let mut last_literal: i64 = -1i64;
    let mut found: i64 = 0i64;
    for &p in (s.patterns)[..].iter() {
        if (((((p.op) as i64) < previous) || (((p.op) as i64) > count)) || (p.literal && (((((p.op) as i64) == count) || ({ let _a1 = ((p.op) as i64); opcode_at(prefix, s.ops, _a1) } != 115u8)) || (((p.op) as i64) <= last_literal)))) {
            return { let _a2 = Error::Code; reject(c, _a2) };
        }
        if p.literal {
            last_literal = ((p.op) as i64);
            found = (found).wrapping_add(1i64);
        }
        previous = ((p.op) as i64);
        let mut total: i64 = ((((p.instructions).wrapping_add(p.members)).wrapping_add(p.names)) as i64);
        if (((((p.start) as i64) != ops) || !(range(ops, total, ((s.pattern_ops).len() as i64)))) || !(range(((p.units) as i64), ((p.unit_count) as i64), ((s.code_units).len() as i64)))) {
            return { let _a3 = Error::Code; reject(c, _a3) };
        }
        if !(crate::program::pattern_valid(p, &(s.pattern_ops)[(ops) as usize..((ops).wrapping_add(total)) as usize], &(s.code_units)[(p.units) as usize..((p.units).wrapping_add(p.unit_count)) as usize])) {
            return { let _a4 = Error::Code; reject(c, _a4) };
        }
        ops = (ops).wrapping_add(total);
    }
    return if ((ops == ((s.pattern_ops).len() as i64)) && (found == literals)) {
        true
    } else { { let _a5 = Error::Code; reject(c, _a5) } };
}

pub fn slot_value__View(s: &View<'_>, mut v: crate::value::Value) -> bool {
    return match crate::value::parts(v) {
        crate::value::ValueParts::Accessor { a: a__a, } => {
            struct _Payload { a: u32, }
            let a = _Payload { a: a__a, };
            range(((a.a) as i64), 1i64, ((s.accessors).len() as i64))
        },
        _ => value__View(s, v, false, false),
    };
}

pub fn same_units__View(s: &View<'_>, mut r: crate::source_vm::Str, units: &[u16]) -> bool {
    if r.wide {
        return (&(&(s.units)[(r.start) as usize..((r.start).wrapping_add(r.len)) as usize])[..] == &(units)[..]);
    }
    for (_i0, &b) in (&(s.latin1)[(r.start) as usize..((r.start).wrapping_add(r.len)) as usize])[..].iter().enumerate() {
        let i: i64 = _i0 as i64;
        if (units[(i) as usize] != ((b) as u16)) {
            return false;
        }
    }
    return true;
}

pub fn key_value__View(s: &View<'_>, mut k: crate::value::Value) -> bool {
    return match crate::value::parts(k) {
        crate::value::ValueParts::String { s: x__s, } => {
            struct _Payload { s: u32, }
            let x = _Payload { s: x__s, };
            (range(((x.s) as i64), 1i64, ((s.strings).len() as i64)) && s.strings[(x.s) as usize].key)
        },
        crate::value::ValueParts::Symbol { s: x__s, } => {
            struct _Payload { s: u32, }
            let x = _Payload { s: x__s, };
            { let _a0 = ((x.s) as i64); crate::source_vm::symbol_payload(s.nodes, _a0) }
        },
        _ => false,
    };
}

pub fn shared_regexp_layout__View(s: &View<'_>, mut n: crate::source_vm::Node) -> bool {
    let mut t: i64 = crate::realm::regexp_template_row();
    if ((((((n.kind != 34i8) || !(crate::source_vm::immutable(&n))) || !(crate::source_vm::non_extensible(&n))) || crate::source_vm::initialized(&n)) || (t >= ((s.nodes).len() as i64))) || (((n.function) as i64) >= ((s.patterns).len() as i64))) {
        return false;
    }
    return ((((((((crate::source_vm::shape_id(&n) == crate::source_vm::shape_id(&s.nodes[(t) as usize])) && (crate::source_vm::key_count(&n) == 1u32)) && (n.keys == 0u32)) && ({ let _a0: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a0, s.extras) } == 0u32)) && crate::source_vm::same_bits({ let _a1: crate::source_vm::Node = *(&n); crate::source_vm::proto(&_a1, s.extras) }, crate::value::object(crate::realm::regexp_prototype_row()))) && crate::source_vm::same_bits(n.namespace_value, crate::value::number(0.0f64))) && crate::value::is_undefined({ let _a2: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a2, s.extras) })) && !(crate::regexp_object::stateful_pattern(&s.patterns[(n.function) as usize])));
}

pub fn struct_row__View(s: &View<'_>, mut n: crate::source_vm::Node) -> bool {
    if (!(crate::value::is_object(n.value)) || (((crate::value::id(n.value)) as i64) >= ((s.nodes).len() as i64))) {
        return false;
    }
    let mut t: crate::source_vm::Node = s.nodes[(crate::value::id(n.value)) as usize];
    if (((t.kind != 31i8) || (n.count != (t.count / 2u32))) || (crate::source_vm::immutable(&n) == (t.length == 2u32))) {
        return false;
    }
    let mut record: bool = (t.length == 1u32);
    if ((!(crate::value::is_null(n.namespace_value)) && !((record && { let _a0 = n.namespace_value; map_row__View(s, _a0) }))) || (!(crate::value::is_undefined({ let _a1: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a1, s.extras) })) && !((record && { let _a2 = { let _a3: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a3, s.extras) }; map_row__View(s, _a2) })))) {
        return false;
    }
    return ((((((((crate::source_vm::implicit_parent(&n) && (n.keys == 0u32)) && (crate::source_vm::key_count(&n) == 0u32)) && ({ let _a4: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a4, s.extras) } == 0u32)) && (crate::source_vm::shape_id(&n) == 0u32)) && (n.function == 0u32)) && (n.length == 0u32)) && !(crate::source_vm::initialized(&n))) && !(crate::source_vm::non_extensible(&n)));
}

pub fn map_row__View(s: &View<'_>, mut v: crate::value::Value) -> bool {
    return ((crate::value::is_object(v) && (((crate::value::id(v)) as i64) < ((s.nodes).len() as i64))) && (s.nodes[(crate::value::id(v)) as usize].kind == 7i8));
}

pub fn registered__View(s: &View<'_>, mut v: crate::value::Value) -> bool {
    let mut r: i64 = crate::source_vm::symbol_node(v);
    return ((((r >= 0i64) && (r < ((s.nodes).len() as i64))) && (s.nodes[(r) as usize].kind == 28i8)) && crate::source_vm::initialized(&s.nodes[(r) as usize]));
}

pub fn iterator_valid__View(s: &View<'_>, n: &crate::source_vm::Node) -> bool {
    if (((n.count != 0u32) || (n.start != 0u32)) || (n.function > 9u32)) {
        return false;
    }
    if (n.function == 9u32) {
        if (n.length > 3u32) {
            return false;
        }
        if crate::value::is_undefined(n.value) {
            return crate::value::is_null(n.namespace_value);
        }
        return ({ let _a0 = n.value; object_of__View(s, _a0, -1i64) } && ({ let _a1 = n.namespace_value; string_units__View(s, _a1) } >= 0i64));
    }
    if (crate::iterators::map_iteration(((n.function) as i64)) || crate::iterators::set_iteration(((n.function) as i64))) {
        if (!(crate::collections::collection_position(n.namespace_value)) || (n.length != 0u32)) {
            return false;
        }
        if crate::value::is_undefined(n.value) {
            return true;
        }
        return (({ let _a2 = n.value; object_of__View(s, _a2, 35i64) } && (s.nodes[(crate::value::id(n.value)) as usize].length == if crate::iterators::map_iteration(((n.function) as i64)) {
            0u32
        } else { 1u32 })) && (crate::value::num(n.namespace_value) <= crate::value::num(s.nodes[(crate::value::id(n.value)) as usize].namespace_value)));
    }
    return (crate::value::is_undefined(n.value) || if (n.function == 3u32) {
        crate::value::is_string(n.value)
    } else { { let _a3 = n.value; object_of__View(s, _a3, -1i64) } });
}

pub fn object_of__View(s: &View<'_>, mut v: crate::value::Value, kind: i64) -> bool {
    return ((crate::value::is_object(v) && (((crate::value::id(v)) as i64) < ((s.nodes).len() as i64))) && ((kind == -1i64) || (((s.nodes[(crate::value::id(v)) as usize].kind) as i64) == kind)));
}

pub fn string_units__View(s: &View<'_>, mut v: crate::value::Value) -> i64 {
    return if (crate::value::is_string(v) && (((crate::value::sid(v)) as i64) < ((s.strings).len() as i64))) {
        ((s.strings[(crate::value::sid(v)) as usize].len) as i64)
    } else { -1i64 };
}

pub fn cont_is__View(s: &View<'_>, r: u32, kind: i64) -> bool {
    return ((((r) as i64) < ((s.conts).len() as i64)) && (cont_kind(bbp_rt::idx_nobc(&(s.conts)[..], (r) as usize)) == kind));
}

pub fn argument_links__View(s: &View<'_>, n: &crate::source_vm::Node, row: i64, c: &mut Control) -> bool {
    if ((n.kind == 14i8) && !(crate::value::is_null(n.namespace_value))) {
        if !({ let _a0 = n.namespace_value; object_of__View(s, _a0, 26i64) }) {
            return false;
        }
        let mut m: crate::source_vm::Node = s.nodes[(crate::value::id(n.namespace_value)) as usize];
        if ((!((crate::value::is_object(m.value) && (((crate::value::id(m.value)) as i64) == row))) || !(range(((m.start) as i64), ((m.count) as i64), ((s.values).len() as i64)))) || !({ let _a1 = ((m.count) as i64); poll(c, _a1) })) {
            return false;
        }
        for (_i2, &v) in (&(s.values)[(m.start) as usize..((m.start).wrapping_add(m.count)) as usize])[..].iter().enumerate() {
            let i: i64 = _i2 as i64;
            if crate::value::is_undefined(v) {
                continue;
            }
            if !(object_of__View(s, v, 27i64)) {
                return false;
            }
            let mut cell: crate::source_vm::Node = s.nodes[(crate::value::id(v)) as usize];
            if (!((crate::value::is_object(cell.value) && (((crate::value::id(cell.value)) as i64) == row))) || (((cell.length) as i64) != i)) {
                return false;
            }
        }
    }
    if (n.kind == 26i8) {
        if ((((!({ let _a3 = n.value; object_of__View(s, _a3, 14i64) }) || !(crate::value::is_null(n.namespace_value))) || (n.function != 0u32)) || (n.length != 0u32)) || crate::source_vm::initialized(n)) {
            return false;
        }
        let mut o: crate::source_vm::Node = s.nodes[(crate::value::id(n.value)) as usize];
        if !((crate::value::is_object(o.namespace_value) && (((crate::value::id(o.namespace_value)) as i64) == row))) {
            return false;
        }
    }
    if (n.kind == 27i8) {
        if ((((!(crate::source_vm::initialized(n)) || crate::source_vm::immutable(n)) || (n.start != 0u32)) || (n.count != 0u32)) || !({ let _a4 = n.value; object_of__View(s, _a4, 14i64) })) {
            return false;
        }
        let mut o: crate::source_vm::Node = s.nodes[(crate::value::id(n.value)) as usize];
        if !({ let _a5 = o.namespace_value; object_of__View(s, _a5, 26i64) }) {
            return false;
        }
        let mut m: crate::source_vm::Node = s.nodes[(crate::value::id(o.namespace_value)) as usize];
        if (((n.length >= m.count) || !(range(((m.start) as i64), ((m.count) as i64), ((s.values).len() as i64)))) || !(range(((o.start) as i64), ((o.count) as i64), ((s.values).len() as i64)))) {
            return false;
        }
        let mut entry: crate::value::Value = s.values[((m.start).wrapping_add(n.length)) as usize];
        if !((crate::value::is_object(entry) && (((crate::value::id(entry)) as i64) == row))) {
            return false;
        }
        let mut present: bool = ((n.length < o.count) && !(crate::value::is_hole(s.values[((o.start).wrapping_add(n.length)) as usize])));
        if crate::value::is_null(n.namespace_value) {
            return present;
        }
        return ((!(present) && { let _a6 = n.namespace_value; key_value__View(s, _a6) }) && { let _a7 = n.namespace_value; let _a8 = ((n.length) as i64); index_text__View(s, _a7, _a8) });
    }
    return true;
}

pub fn index_text__View(s: &View<'_>, mut k: crate::value::Value, i: i64) -> bool {
    if !(crate::value::is_string(k)) {
        return false;
    }
    let mut h: crate::source_vm::Str = s.strings[(crate::value::sid(k)) as usize];
    if (((h.wide || (h.len == 0u32)) || (h.len > 10u32)) || !(range(((h.start) as i64), ((h.len) as i64), ((s.latin1).len() as i64)))) {
        return false;
    }
    let mut v: i64 = 0i64;
    for (_i0, &b) in (&(s.latin1)[(h.start) as usize..((h.start).wrapping_add(h.len)) as usize])[..].iter().enumerate() {
        let j: i64 = _i0 as i64;
        if (((b < 48u8) || (b > 57u8)) || (((j == 0i64) && (b == 48u8)) && (h.len > 1u32))) {
            return false;
        }
        v = (((v).wrapping_mul(10i64)).wrapping_add(((b) as i64))).wrapping_sub(48i64);
    }
    return (v == i);
}

pub fn routes_row__View(s: &View<'_>, mut n: crate::source_vm::Node, c: &mut Control) -> bool {
    if crate::value::is_undefined(n.value) {
        return true;
    }
    if (((n.length != 1u32) || !(crate::value::is_object(n.value))) || (((crate::value::id(n.value)) as i64) >= ((s.nodes).len() as i64))) {
        return false;
    }
    let mut r: crate::source_vm::Node = s.nodes[(crate::value::id(n.value)) as usize];
    if ((((r.kind != 6i8) || (r.count != if (n.kind == 7i8) {
        (n.count / 2u32)
    } else { n.count })) || !(range(((r.start) as i64), ((r.count) as i64), ((s.values).len() as i64)))) || !({ let _a0 = ((r.count) as i64); poll(c, _a0) })) {
        return false;
    }
    for &v in (&(s.values)[(r.start) as usize..((r.start).wrapping_add(r.count)) as usize])[..].iter() {
        if (!(crate::value::is_undefined(v)) && !((((crate::value::is_number(v) && (crate::value::num(v) >= 0.0f64)) && (crate::value::num(v) < 34359738368.0f64)) && (crate::value::num(v) == crate::gs_std_math::trunc__f64(crate::value::num(v)))))) {
            return false;
        }
    }
    return true;
}

pub fn collection_holes__View(s: &View<'_>, n: &crate::source_vm::Node, c: &mut Control) -> i64 {
    if (((n.length > 3u32) || !(crate::value::is_number(n.value))) || !(crate::collections::collection_position(n.namespace_value))) {
        return -1i64;
    }
    let mut size_value: f64 = crate::value::num(n.value);
    if (!(((size_value >= 0.0f64) && (size_value <= 4294967295.0f64))) || (crate::gs_std_math::trunc__f64(size_value) != size_value)) {
        return -1i64;
    }
    let mut size: i64 = ((size_value) as i64);
    let mut used: i64 = ((n.function) as i64);
    let mut count: i64 = ((n.count) as i64);
    if (count == 0i64) {
        return if ((used == 0i64) && (size == 0i64)) {
            0i64
        } else { -1i64 };
    }
    let mut flavor: i64 = ((n.length) as i64);
    let mut stride: i64 = crate::collections::entry_stride(flavor);
    if (bbp_rt::euclid_mod(count, (stride).wrapping_add(2i64)) != 0i64) {
        return -1i64;
    }
    let mut capacity: i64 = (count / (stride).wrapping_add(2i64));
    if ((((capacity < crate::collections::collection_minimum()) || ((capacity & (capacity).wrapping_sub(1i64)) != 0i64)) || (used > capacity)) || (size > used)) {
        return -1i64;
    }
    let mut start: i64 = ((n.start) as i64);
    let run: &[crate::value::Value] = &(s.values)[(start) as usize..((start).wrapping_add(count)) as usize];
    let mut holes: i64 = 0i64;
    let mut live: i64 = 0i64;
    let mut previous: f64 = -1.0f64;
    for i in 0i64..(capacity) {
        let mut k: crate::value::Value = run[((i).wrapping_mul(stride)) as usize];
        let mut v: crate::value::Value = if crate::collections::valued_flavor(flavor) {
            run[(((i).wrapping_mul(stride)).wrapping_add(1i64)) as usize]
        } else { crate::value::js_hole() };
        let mut position: crate::value::Value = run[((((i).wrapping_mul(stride)).wrapping_add(stride)).wrapping_sub(1i64)) as usize];
        if (i >= used) {
            for j in 0i64..(stride) {
                if !(crate::value::is_hole(run[(((i).wrapping_mul(stride)).wrapping_add(j)) as usize])) {
                    return -1i64;
                }
            }
            holes = (holes).wrapping_add(stride);
            continue;
        }
        if ((!(crate::collections::collection_position(position)) || (crate::value::num(position) <= previous)) || (crate::value::num(position) >= crate::value::num(n.namespace_value))) {
            return -1i64;
        }
        previous = crate::value::num(position);
        if crate::value::is_hole(k) {
            if !(crate::value::is_hole(v)) {
                return -1i64;
            }
            holes = (holes).wrapping_add((stride).wrapping_sub(1i64));
            continue;
        }
        if ((crate::value::is_accessor(k) || ((crate::value::is_number(k) && (crate::value::num(k) == 0.0f64)) && ((1.0f64 / crate::value::num(k)) < 0.0f64))) || (crate::collections::valued_flavor(flavor) && (crate::value::is_hole(v) || crate::value::is_accessor(v)))) {
            return -1i64;
        }
        if ((crate::collections::weak_flavor(flavor) && !(crate::value::is_object(k))) && (!(crate::value::is_symbol(k)) || registered__View(s, k))) {
            return -1i64;
        }
        live = (live).wrapping_add(1i64);
    }
    if (live != size) {
        return -1i64;
    }
    let mut seen: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
    (seen).resize_with_val((used) as usize, false);
    let mut indexed: i64 = 0i64;
    for j in 0i64..((2i64).wrapping_mul(capacity)) {
        let mut x: crate::value::Value = run[(((capacity).wrapping_mul(stride)).wrapping_add(j)) as usize];
        if crate::value::is_hole(x) {
            holes = (holes).wrapping_add(1i64);
            continue;
        }
        if !(crate::value::is_number(x)) {
            return -1i64;
        }
        let mut p: f64 = crate::value::num(x);
        if (!(((p >= 0.0f64) && (p < ((used) as f64)))) || (crate::gs_std_math::trunc__f64(p) != p)) {
            return -1i64;
        }
        let mut at: i64 = ((p) as i64);
        if seen[(at) as usize] {
            return -1i64;
        }
        seen[(at) as usize] = true;
        if !(crate::value::is_hole(run[((at).wrapping_mul(stride)) as usize])) {
            indexed = (indexed).wrapping_add(1i64);
        }
    }
    if (indexed != live) {
        return -1i64;
    }
    let mut mask: i64 = ((2i64).wrapping_mul(capacity)).wrapping_sub(1i64);
    for j in 0i64..((2i64).wrapping_mul(capacity)) {
        let mut x: crate::value::Value = run[(((capacity).wrapping_mul(stride)).wrapping_add(j)) as usize];
        if crate::value::is_hole(x) {
            continue;
        }
        let mut k: crate::value::Value = run[((((crate::value::num(x)) as i64)).wrapping_mul(stride)) as usize];
        if crate::value::is_hole(k) {
            continue;
        }
        let mut at: i64 = (((collection_key_hash__View(s, k)) as i64) & mask);
        while (at != j) {
            if !(poll(c, 1i64)) {
                return -2i64;
            }
            let mut y: crate::value::Value = run[(((capacity).wrapping_mul(stride)).wrapping_add(at)) as usize];
            if crate::value::is_hole(y) {
                return -1i64;
            }
            let mut other: crate::value::Value = run[((((crate::value::num(y)) as i64)).wrapping_mul(stride)) as usize];
            if (!(crate::value::is_hole(other)) && same_collection_key__View(s, other, k)) {
                return -1i64;
            }
            at = ((at).wrapping_add(1i64) & mask);
        }
    }
    return holes;
}

pub fn collection_key_hash__View(s: &View<'_>, mut k: crate::value::Value) -> u32 {
    return match crate::value::parts(k) {
        crate::value::ValueParts::String { s: x__s, } => {
            struct _Payload { s: u32, }
            let x = _Payload { s: x__s, };
            crate::collections::string_entry_hash({ let _a0 = s.strings[(x.s) as usize]; key_hash__View(s, _a0) })
        },
        crate::value::ValueParts::BigInt { b: x__b, } => {
            struct _Payload { b: u32, }
            let x = _Payload { b: x__b, };
            crate::collections::string_entry_hash({ let _a1 = s.strings[(x.b) as usize]; key_hash__View(s, _a1) })
        },
        crate::value::ValueParts::Object { o: x__o, } => {
            struct _Payload { o: u32, }
            let x = _Payload { o: x__o, };
            {
                let mut n: crate::source_vm::Node = s.nodes[(x.o) as usize];
                if ((((n.kind != 10i8) || crate::source_vm::initialized(&n)) || !(crate::value::is_string(n.value))) || (!(crate::value::is_null(n.namespace_value)) && !(crate::value::is_string(n.namespace_value)))) {
                    crate::collections::plain_entry_hash(k)
                } else { crate::collections::keyword_entry_hash({ let _a2 = s.strings[(crate::value::sid(n.value)) as usize]; key_hash__View(s, _a2) }, crate::value::is_string(n.namespace_value), if crate::value::is_string(n.namespace_value) {
                        { let _a3 = s.strings[(crate::value::sid(n.namespace_value)) as usize]; key_hash__View(s, _a3) }
                    } else { 0u32 }) }
            }
        },
        _ => crate::collections::plain_entry_hash(k),
    };
}

pub fn key_hash__View(s: &View<'_>, mut r: crate::source_vm::Str) -> u32 {
    let mut h: u32 = 2166136261u32;
    if r.wide {
        for &u in (&(s.units)[(r.start) as usize..((r.start).wrapping_add(r.len)) as usize])[..].iter() {
            h = ((h ^ ((u) as u32))).wrapping_mul(16777619u32);
        }
    } else { { for &b in (&(s.latin1)[(r.start) as usize..((r.start).wrapping_add(r.len)) as usize])[..].iter() {
            h = ((h ^ ((b) as u32))).wrapping_mul(16777619u32);
        } } }
    return h;
}

pub fn same_collection_key__View(s: &View<'_>, mut a: crate::value::Value, mut b: crate::value::Value) -> bool {
    return match crate::value::parts(a) {
        crate::value::ValueParts::Number { v: x__v, } => {
            struct _Payload { v: f64, }
            let x = _Payload { v: x__v, };
            (crate::value::is_number(b) && ((x.v == crate::value::num(b)) || ((x.v != x.v) && (crate::value::num(b) != crate::value::num(b)))))
        },
        crate::value::ValueParts::String { .. } => (crate::value::is_string(b) && same_strings__View(s, a, b)),
        crate::value::ValueParts::BigInt { .. } => (crate::value::is_bigint(b) && { let _a0 = crate::bigint::big_raw(a); let _a1 = crate::bigint::big_raw(b); same_strings__View(s, _a0, _a1) }),
        crate::value::ValueParts::Object { o: x__o, } => {
            struct _Payload { o: u32, }
            let x = _Payload { o: x__o, };
            (crate::value::is_object(b) && ((x.o == crate::value::id(b)) || (((({ let _a2 = ((x.o) as i64); keyword_row__View(s, _a2) } && { let _a3 = ((crate::value::id(b)) as i64); keyword_row__View(s, _a3) }) && { let _a4 = s.nodes[(x.o) as usize].value; let _a5 = s.nodes[(crate::value::id(b)) as usize].value; same_strings__View(s, _a4, _a5) }) && (crate::value::is_string(s.nodes[(x.o) as usize].namespace_value) == crate::value::is_string(s.nodes[(crate::value::id(b)) as usize].namespace_value))) && (!(crate::value::is_string(s.nodes[(x.o) as usize].namespace_value)) || { let _a6 = s.nodes[(x.o) as usize].namespace_value; let _a7 = s.nodes[(crate::value::id(b)) as usize].namespace_value; same_strings__View(s, _a6, _a7) }))))
        },
        crate::value::ValueParts::Symbol { s: x__s, } => {
            struct _Payload { s: u32, }
            let x = _Payload { s: x__s, };
            (crate::value::is_symbol(b) && (((x.s) as i64) == crate::value::symbol_index(b)))
        },
        crate::value::ValueParts::Bool { v: x__v, } => {
            struct _Payload { v: bool, }
            let x = _Payload { v: x__v, };
            (crate::value::is_bool(b) && (x.v == crate::value::flag(b)))
        },
        crate::value::ValueParts::Undefined => crate::value::is_undefined(b),
        crate::value::ValueParts::Null => crate::value::is_null(b),
        _ => false,
    };
}

pub fn same_strings__View(s: &View<'_>, mut a: crate::value::Value, mut b: crate::value::Value) -> bool {
    if (crate::value::sid(a) == crate::value::sid(b)) {
        return true;
    }
    let mut x: crate::source_vm::Str = s.strings[(crate::value::sid(a)) as usize];
    let mut y: crate::source_vm::Str = s.strings[(crate::value::sid(b)) as usize];
    if (x.len != y.len) {
        return false;
    }
    for i in 0u32..(x.len) {
        if (unit_at__View(s, x, ((i) as i64)) != unit_at__View(s, y, ((i) as i64))) {
            return false;
        }
    }
    return true;
}

pub fn keyword_row__View(s: &View<'_>, o: i64) -> bool {
    let mut n: crate::source_vm::Node = s.nodes[(o) as usize];
    return ((((n.kind == 10i8) && !(crate::source_vm::initialized(&n))) && crate::value::is_string(n.value)) && (crate::value::is_null(n.namespace_value) || crate::value::is_string(n.namespace_value)));
}

pub fn private_owners__View(s: &View<'_>, c: &mut Control, owners: i64, rows: i64) -> bool {
    if (owners != rows) {
        return { let _a0 = Error::Link; reject(c, _a0) };
    }
    if (((s.nodes).len() as i64) > (c.bytes).wrapping_sub(footprint__View(s))) {
        return { let _a1 = Error::Bytes; reject(c, _a1) };
    }
    if !({ let _a2 = ((s.nodes).len() as i64); poll(c, _a2) }) {
        return false;
    }
    c.validation_peak = crate::gs_std_std::max__i64(c.validation_peak, ((s.nodes).len() as i64));
    let mut owned: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    { let _rn3 = (((s.nodes).len() as i64)) as usize; let _rv4 = 0u8; (owned).resize_with_val(_rn3, _rv4) };
    for &n in (s.nodes)[..].iter() {
        if !(poll(c, 1i64)) {
            return false;
        }
        if (!(crate::value::is_object({ let _a5: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a5, s.extras) })) || (s.nodes[(crate::value::id({ let _a6: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a6, s.extras) })) as usize].kind != 29i8)) {
            continue;
        }
        if (owned[(crate::value::id({ let _a7: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a7, s.extras) })) as usize] != 0u8) {
            return { let _a8 = Error::Link; reject(c, _a8) };
        }
        { let _ix9 = (crate::value::id({ let _a11: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a11, s.extras) })) as usize; let _rhs10 = 1u8; owned[_ix9] = _rhs10; }
    }
    return true;
}

pub fn memo_ranges__View(s: &View<'_>, c: &mut Control) -> bool {
    if (((s.values).len() as i64) > (c.bytes).wrapping_sub(footprint__View(s))) {
        return { let _a0 = Error::Bytes; reject(c, _a0) };
    }
    if !({ let _a1 = (((s.values).len() as i64)).wrapping_add(array_image__cref_View(s).omitted); poll(c, _a1) }) {
        return false;
    }
    c.validation_peak = crate::gs_std_std::max__i64(c.validation_peak, ((s.values).len() as i64));
    let mut used: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    { let _rn2 = (((s.values).len() as i64)) as usize; let _rv3 = 0u8; (used).resize_with_val(_rn2, _rv3) };
    for &n in (s.nodes)[..].iter() {
        if !(poll(c, 1i64)) {
            return false;
        }
        if shaped(&n) {
            if !(range(((n.keys) as i64), (({ let _a4: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a4, s.extras) }) as i64), ((s.values).len() as i64))) {
                return { let _a5 = Error::Link; reject(c, _a5) };
            }
            if !({ let _a6 = (({ let _a7: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a7, s.extras) }) as i64); poll(c, _a6) }) {
                return false;
            }
            for slot in (n.keys)..((n.keys).wrapping_add({ let _a8: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a8, s.extras) })) {
                if (used[(slot) as usize] != 0u8) {
                    return { let _a9 = Error::Link; reject(c, _a9) };
                }
                used[(slot) as usize] = 2u8;
            }
        }
        if !(has_values(&n)) {
            continue;
        }
        if !({ let _a10 = ((n.count) as i64); poll(c, _a10) }) {
            return false;
        }
        for slot in (((n.start) as i64))..((((n.start) as i64)).wrapping_add({ let _a11: crate::source_vm::Node = *(&n); crate::source_vm::element_width(&_a11, s.values) })) {
            if ((((((n.kind == 15i8) || elements(&n)) || (n.kind == 26i8)) || (n.kind == 33i8)) || ((n.kind == 32i8) && !(crate::source_vm::immutable(&n)))) || (n.kind == 35i8)) {
                if (used[(slot) as usize] != 0u8) {
                    return { let _a12 = Error::Link; reject(c, _a12) };
                }
                used[(slot) as usize] = 2u8;
            } else {
                if (used[(slot) as usize] == 2u8) {
                    return { let _a13 = Error::Link; reject(c, _a13) };
                }
                used[(slot) as usize] = 1u8;
            }
        }
    }
    return true;
}

pub fn property_model__View(s: &View<'_>, c: &mut Control) -> bool {
    if !({ let _a0 = ((((s.shapes).len() as i64)).wrapping_add(((s.accessors).len() as i64))).wrapping_add(((s.keys).len() as i64)); poll(c, _a0) }) {
        return false;
    }
    for (_i1, &e) in (s.shapes)[..].iter().enumerate() {
        let r: i64 = _i1 as i64;
        if (r == 0i64) {
            if ((((((e.parent != 0u32) || !(crate::value::is_undefined(e.key))) || (e.attrs != 0u8)) || (e.count != 0u32)) || (e.sibling != crate::value::no_row())) || ((e.child != crate::value::no_row()) && !(range(((e.child) as i64), 1i64, ((s.shapes).len() as i64))))) {
                return { let _a2 = Error::Link; reject(c, _a2) };
            }
            continue;
        }
        if ((((((e.parent) as i64) >= r) || !({ let _a3 = e.key; key_value__View(s, _a3) })) || (e.attrs > 7u8)) || (e.count != (s.shapes[(e.parent) as usize].count).wrapping_add(1u32))) {
            return { let _a4 = Error::Link; reject(c, _a4) };
        }
        if ((e.sibling != crate::value::no_row()) && ((((e.sibling) as i64) >= r) || (s.shapes[(e.sibling) as usize].parent != e.parent))) {
            return { let _a5 = Error::Link; reject(c, _a5) };
        }
        if ((e.child != crate::value::no_row()) && (((((e.child) as i64) <= r) || (((e.child) as i64) >= ((s.shapes).len() as i64))) || (((s.shapes[(e.child) as usize].parent) as i64) != r))) {
            return { let _a6 = Error::Link; reject(c, _a6) };
        }
    }
    if (((((s.shapes).len() as i64) > 0i64) && (s.shapes[(0i64) as usize].child != crate::value::no_row())) && (s.shapes[(s.shapes[(0i64) as usize].child) as usize].parent != 0u32)) {
        return { let _a7 = Error::Link; reject(c, _a7) };
    }
    for &p in (s.accessors)[..].iter() {
        if (!({ let _a8 = p.get; accessor_half__View(s, _a8) }) || !({ let _a9 = p.set; accessor_half__View(s, _a9) })) {
            return { let _a10 = Error::Link; reject(c, _a10) };
        }
    }
    if ((((s.keys).len() as i64) != 0i64) && ((((s.keys).len() as i64) < 64i64) || ((((s.keys).len() as i64) & (((s.keys).len() as i64)).wrapping_sub(1i64)) != 0i64))) {
        return { let _a11 = Error::Link; reject(c, _a11) };
    }
    let mut seen: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
    { let _rn12 = (((s.strings).len() as i64)) as usize; let _rv13 = false; (seen).resize_with_val(_rn12, _rv13) };
    let mut occupied: i64 = 0i64;
    for (_i14, &e) in (s.keys)[..].iter().enumerate() {
        let i: i64 = _i14 as i64;
        if (e.row == crate::value::no_row()) {
            continue;
        }
        if ((!(range(((e.row) as i64), 1i64, ((s.strings).len() as i64))) || !(s.strings[(e.row) as usize].key)) || seen[(e.row) as usize]) {
            return { let _a15 = Error::Link; reject(c, _a15) };
        }
        let mut r: crate::source_vm::Str = s.strings[(e.row) as usize];
        if !({ let _a16 = (((r.len).wrapping_add(1u32)) as i64); poll(c, _a16) }) {
            return false;
        }
        if (key_hash__View(s, r) != e.hash) {
            return { let _a17 = Error::Link; reject(c, _a17) };
        }
        let mut at: i64 = (((e.hash) as i64) & (((s.keys).len() as i64)).wrapping_sub(1i64));
        while (at != i) {
            if !(poll(c, 1i64)) {
                return false;
            }
            if (s.keys[(at) as usize].row == crate::value::no_row()) {
                return { let _a18 = Error::Link; reject(c, _a18) };
            }
            at = ((at).wrapping_add(1i64) & (((s.keys).len() as i64)).wrapping_sub(1i64));
        }
        { let _ix19 = (e.row) as usize; let _rhs20 = true; seen[_ix19] = _rhs20; }
        occupied = (occupied).wrapping_add(1i64);
    }
    let mut flagged: i64 = 0i64;
    for &r in (s.strings)[..].iter() {
        if r.key {
            flagged = (flagged).wrapping_add(1i64);
        }
    }
    if ((flagged != occupied) || ((2i64).wrapping_mul(occupied) > ((s.keys).len() as i64))) {
        return { let _a21 = Error::Link; reject(c, _a21) };
    }
    if !({ let _a22 = (2i64).wrapping_mul(((s.nodes).len() as i64)); poll(c, _a22) }) {
        return false;
    }
    let mut state: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    { let _rn23 = (((s.nodes).len() as i64)) as usize; let _rv24 = 0u8; (state).resize_with_val(_rn23, _rv24) };
    let mut path: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    for (_i25, &n) in (s.nodes)[..].iter().enumerate() {
        let i: i64 = _i25 as i64;
        let mut at: i64 = i;
        (path).clear();
        while (state[(at) as usize] == 0u8) {
            state[(at) as usize] = 1u8;
            (path).push(at);
            let mut p: crate::value::Value = { let _a26: crate::source_vm::Node = *(&s.nodes[(at) as usize]); crate::source_vm::proto(&_a26, s.extras) };
            if !(crate::value::is_object(p)) {
                break;
            }
            at = ((crate::value::id(p)) as i64);
            if (state[(at) as usize] == 1u8) {
                return { let _a27 = Error::Link; reject(c, _a27) };
            }
        }
        for &r in (path)[..].iter() {
            state[(r) as usize] = 2u8;
        }
    }
    return true;
}

pub fn accessor_half__View(s: &View<'_>, mut v: crate::value::Value) -> bool {
    return (crate::value::is_undefined(v) || (crate::value::is_object(v) && value__View(s, v, false, false)));
}

pub fn key_runs__View(s: &View<'_>, c: &mut Control) -> bool {
    if (((s.properties).len() as i64) > (c.bytes).wrapping_sub(footprint__View(s))) {
        return { let _a0 = Error::Bytes; reject(c, _a0) };
    }
    if !({ let _a1 = ((s.properties).len() as i64); poll(c, _a1) }) {
        return false;
    }
    c.validation_peak = crate::gs_std_std::max__i64(c.validation_peak, ((s.properties).len() as i64));
    let mut used: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
    { let _rn2 = (((s.properties).len() as i64)) as usize; let _rv3 = false; (used).resize_with_val(_rn2, _rv3) };
    let mut records: i64 = 0i64;
    for &n in (s.nodes)[..].iter() {
        if !({ let _a4 = (((1u32).wrapping_add({ let _a5: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a5, s.extras) })) as i64); poll(c, _a4) }) {
            return false;
        }
        if (((crate::source_vm::key_count(&n)) as i64) > ((({ let _a6: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a6, s.extras) }) as i64)).wrapping_add(if shaped(&n) {
            crate::source_vm::inline_slots__cref_Node(&n)
        } else { 0i64 })) {
            return { let _a7 = Error::Link; reject(c, _a7) };
        }
        if (!(shaped(&n)) && (crate::source_vm::shape_id(&n) != 0u32)) {
            return { let _a8 = Error::Link; reject(c, _a8) };
        }
        if shaped(&n) {
            if (((crate::source_vm::key_count(&n)) as i64) > crate::source_vm::shape_limit()) {
                return { let _a9 = Error::Link; reject(c, _a9) };
            }
            if ((((crate::source_vm::key_count(&n) == 1u32) && (crate::source_vm::inline_slots__cref_Node(&n) >= 2i64)) && !(crate::value::is_null(n.namespace_value))) && !(crate::value::is_undefined(n.namespace_value))) {
                return { let _a10 = Error::Link; reject(c, _a10) };
            }
            if ((!(range(((n.keys) as i64), (({ let _a11: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a11, s.extras) }) as i64), ((s.values).len() as i64))) || ((crate::source_vm::shape_id(&n) != 0u32) && !(range(((crate::source_vm::shape_id(&n)) as i64), 1i64, ((s.shapes).len() as i64))))) || (if (crate::source_vm::shape_id(&n) == 0u32) {
                0u32
            } else { s.shapes[(crate::source_vm::shape_id(&n)) as usize].count } != crate::source_vm::key_count(&n))) {
                return { let _a12 = Error::Link; reject(c, _a12) };
            }
            continue;
        }
        if (!(record_run(&n)) && ((crate::source_vm::key_count(&n) != 0u32) || ({ let _a13: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a13, s.extras) } != 0u32))) {
            return { let _a14 = Error::Link; reject(c, _a14) };
        }
        if crate::source_vm::form_storage(((n.kind) as i64)) {
            continue;
        }
        if !(range(((n.keys) as i64), (({ let _a15: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a15, s.extras) }) as i64), ((s.properties).len() as i64))) {
            return { let _a16 = Error::Link; reject(c, _a16) };
        }
        for row in (n.keys)..((n.keys).wrapping_add({ let _a17: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a17, s.extras) })) {
            if used[(row) as usize] {
                return { let _a18 = Error::Link; reject(c, _a18) };
            }
            used[(row) as usize] = true;
        }
        for row in (n.keys)..((n.keys).wrapping_add({ let _a19: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a19, s.extras) })) {
            let mut p: crate::source_vm::Property = s.properties[(row) as usize];
            let mut private: bool = ((n.kind == 29i8) && (((crate::source_vm::symbol_node(p.key) < 0i64) || (p.attrs > crate::source_vm::attr_writable())) || ((p.attrs != 0u8) && crate::value::is_accessor(p.value))));
            if if (row < (n.keys).wrapping_add(crate::source_vm::key_count(&n))) {
                (((private || !({ let _a20 = p.key; key_value__View(s, _a20) })) || !({ let _a21 = p.value; slot_value__View(s, _a21) })) || (p.attrs > 7u8))
            } else { ((!(crate::value::is_undefined(p.key)) || !(crate::value::is_undefined(p.value))) || (p.attrs != 0u8)) } {
                return { let _a22 = Error::Link; reject(c, _a22) };
            }
        }
        records = (records).wrapping_add((({ let _a23: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a23, s.extras) }) as i64));
    }
    return if (records <= s.header.property_rows) {
        true
    } else { { let _a24 = Error::Allocator; reject(c, _a24) } };
}

pub fn conts_valid__View(s: &View<'_>, c: &mut Control) -> bool {
    for &row in (s.conts)[..].iter() {
        if !(poll(c, 1i64)) {
            return false;
        }
        match row {
            crate::continuations::Cont::Activation { a: x__a, } => {
                struct _Payload { a: crate::continuations::Activation, }
                let x = _Payload { a: x__a, };
                if !({ let _a0 = x.a; activation_valid__View(s, _a0, c) }) {
                    return false;
                }
            },
            crate::continuations::Cont::Frame { f: x__f, } => {
                struct _Payload { f: crate::continuations::SavedFrame, }
                let x = _Payload { f: x__f, };
                {
                    let mut f: crate::continuations::SavedFrame = x.f;
                    if (((!({ let _a1 = f.callee; value__View(s, _a1, false, false) }) || !({ let _a2 = f.receiver; value__View(s, _a2, false, false) })) || !({ let _a3 = f.input; value__View(s, _a3, false, false) })) || !({ let _a4 = f.output; value__View(s, _a4, false, false) })) {
                        return { let _a5 = Error::Link; reject(c, _a5) };
                    }
                }
            },
            crate::continuations::Cont::Saved { h: x__h, } => {
                struct _Payload { h: crate::continuations::SavedHandler, }
                let x = _Payload { h: x__h, };
                if ((!({ let _a6 = x.h.value; value__View(s, _a6, false, false) }) || (x.h.pc < -1i64)) || ((x.h.kind == crate::source_vm::HandlerKind::Async) && (!(crate::value::is_object(x.h.value)) || (s.nodes[(crate::value::id(x.h.value)) as usize].kind != 21i8)))) {
                    return { let _a7 = Error::Link; reject(c, _a7) };
                }
            },
            crate::continuations::Cont::Promise { p: x__p, } => {
                struct _Payload { p: crate::continuations::PromiseState, }
                let x = _Payload { p: x__p, };
                {
                    let mut p: crate::continuations::PromiseState = x.p;
                    if (((((((p.state > 2u8) || !({ let _a8 = p.result; value__View(s, _a8, false, false) })) || !({ let _a9 = p.first; link_or_none__View(s, _a9, 3i64) })) || !({ let _a10 = p.last; link_or_none__View(s, _a10, 3i64) })) || ((p.first == crate::value::no_row()) != (p.last == crate::value::no_row()))) || ((p.state != 0u8) && (p.first != crate::value::no_row()))) || !({ let _a11 = p.activation; link_or_none__View(s, _a11, 0i64) })) {
                        return { let _a12 = Error::Link; reject(c, _a12) };
                    }
                    let mut at: u32 = p.first;
                    let mut tail: u32 = crate::value::no_row();
                    let mut steps: i64 = 0i64;
                    while (at != crate::value::no_row()) {
                        if !(poll(c, 1i64)) {
                            return false;
                        }
                        steps = (steps).wrapping_add(1i64);
                        if ((steps > ((s.conts).len() as i64)) || (((at) as i64) >= ((s.conts).len() as i64))) {
                            return { let _a13 = Error::Link; reject(c, _a13) };
                        }
                        tail = at;
                        match bbp_rt::idx_nobc(&(s.conts)[..], (at) as usize) {
                            crate::continuations::Cont::Reaction { r: y__r, } => {
                                struct _Payload { r: crate::continuations::Reaction, }
                                let y = _Payload { r: y__r, };
                                {
                                    at = y.r.next;
                                }
                            },
                            _ => {
                                return { let _a14 = Error::Link; reject(c, _a14) };
                            },
                        }
                    }
                    if (tail != p.last) {
                        return { let _a15 = Error::Link; reject(c, _a15) };
                    }
                }
            },
            crate::continuations::Cont::Reaction { r: x__r, } => {
                struct _Payload { r: crate::continuations::Reaction, }
                let x = _Payload { r: x__r, };
                {
                    let mut r: crate::continuations::Reaction = x.r;
                    if (((r.target) as i64) >= ((s.nodes).len() as i64)) {
                        return { let _a16 = Error::Link; reject(c, _a16) };
                    }
                    if (r.mode == 2u8) {
                        if (r.resume || !({ let _a17 = crate::value::object(((r.target) as i64)); capability_valid__View(s, _a17, c) })) {
                            return { let _a18 = Error::Link; reject(c, _a18) };
                        }
                    } else if (s.nodes[(r.target) as usize].kind != 21i8) {
                        return { let _a19 = Error::Link; reject(c, _a19) };
                    }
                    if (((!({ let _a20 = r.next; link_or_none__View(s, _a20, 3i64) }) || !({ let _a21 = r.success; value__View(s, _a21, false, false) })) || !({ let _a22 = r.failure; value__View(s, _a22, false, false) })) || (r.mode > 7u8)) {
                        return { let _a23 = Error::Link; reject(c, _a23) };
                    }
                    if (r.mode >= 5u8) {
                        if (((!({ let _a24 = r.success; object_of__View(s, _a24, 0i64) }) || !(crate::value::is_number(r.failure))) || !(((crate::value::num(r.failure) >= 0.0f64) && (crate::value::num(r.failure) < 4294967295.0f64)))) || (crate::value::num(r.failure) != ((((crate::value::num(r.failure)) as u32)) as f64))) {
                            return { let _a25 = Error::Link; reject(c, _a25) };
                        }
                    } else {
                        if (((r.mode < 3u8) && !(crate::value::is_undefined(r.success))) && !({ let _a26 = r.success; promise_callback__View(s, _a26, c) })) {
                            return { let _a27 = Error::Link; reject(c, _a27) };
                        }
                        if (!(crate::value::is_undefined(r.failure)) && !({ let _a28 = r.failure; promise_callback__View(s, _a28, c) })) {
                            return { let _a29 = Error::Link; reject(c, _a29) };
                        }
                    }
                }
            },
        }
    }
    return true;
}

pub fn activation_valid__View(s: &View<'_>, mut a: crate::continuations::Activation, c: &mut Control) -> bool {
    let mut locals: i64 = ((a.locals) as i64);
    let mut operands: i64 = ((a.operands) as i64);
    let mut count: i64 = ((a.frame_count) as i64);
    if ((((a.frame_count > a.frame_capacity) || (a.handler_count > a.handler_capacity)) || ((locals).wrapping_add(operands) > ((a.capacity) as i64))) || !(range(((a.values) as i64), ((a.capacity) as i64), ((s.values).len() as i64)))) {
        return { let _a0 = Error::Link; reject(c, _a0) };
    }
    if (!({ let _a1 = a.frames; let _a2 = a.frame_capacity; cont_run__View(s, _a1, _a2, 4i64) }) || !({ let _a3 = a.handlers; let _a4 = a.handler_capacity; cont_run__View(s, _a3, _a4, 1i64) })) {
        return { let _a5 = Error::Link; reject(c, _a5) };
    }
    if ((count == 0i64) && (((locals != 0i64) || (operands != 0i64)) || (a.handler_count != 0u32))) {
        return { let _a6 = Error::Link; reject(c, _a6) };
    }
    if !({ let _a7 = (count).wrapping_add(((a.handler_count) as i64)); poll(c, _a7) }) {
        return false;
    }
    let mut below: crate::continuations::SavedFrame = crate::continuations::SavedFrame { function: 4294967295u32, pc: 0u32, local_base: 0u32, operand_base: 0u32, argument_count: 0i64, index: 0i64, callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), input: crate::value::js_undefined(), output: crate::value::js_undefined(), native: crate::source_vm::Native::None, };
    for i in 0i64..(count) {
        let mut f: crate::continuations::SavedFrame = match s.conts[((((a.frames) as i64)).wrapping_add(i)) as usize] {
            crate::continuations::Cont::Frame { f: y__f, } => {
                struct _Payload { f: crate::continuations::SavedFrame, }
                let y = _Payload { f: y__f, };
                y.f
            },
            _ => crate::continuations::SavedFrame { function: 4294967295u32, pc: 0u32, local_base: 0u32, operand_base: 0u32, argument_count: 0i64, index: 0i64, callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), input: crate::value::js_undefined(), output: crate::value::js_undefined(), native: crate::source_vm::Native::None, },
        };
        if (((((i == 0i64) && ((f.local_base != 0u32) || (f.operand_base != 0u32))) || ((i > 0i64) && ((f.local_base < below.local_base) || (f.operand_base < below.operand_base)))) || (f.local_base > a.locals)) || (f.operand_base > a.operands)) {
            return { let _a8 = Error::Link; reject(c, _a8) };
        }
        let mut end: i64 = if ((i).wrapping_add(1i64) < count) {
            match s.conts[(((((a.frames) as i64)).wrapping_add(i)).wrapping_add(1i64)) as usize] {
                crate::continuations::Cont::Frame { f: y__f, } => {
                    struct _Payload { f: crate::continuations::SavedFrame, }
                    let y = _Payload { f: y__f, };
                    ((y.f.local_base) as i64)
                },
                _ => 0i64,
            }
        } else { locals };
        let mut span: i64 = (end).wrapping_sub(((f.local_base) as i64));
        let mut native: bool = match f.native {
            crate::source_vm::Native::None => false,
            _ => true,
        };
        if (f.function == crate::value::no_row()) {
            if ((!(native) || (f.argument_count < 0i64)) || !(native_valid__View(s, f, c))) {
                return { let _a9 = Error::Link; reject(c, _a9) };
            }
            match f.native {
                crate::source_vm::Native::Promise { .. } => if (f.pc >= 8u32) {
                    if ((i).wrapping_add(1i64) == count) {
                        if ((operands).wrapping_sub(((f.operand_base) as i64)) != 1i64) {
                            return { let _a10 = Error::Link; reject(c, _a10) };
                        }
                        if ((f.pc == 12u32) && !(crate::value::is_object(s.values[(((((a.values) as i64)).wrapping_add(locals)).wrapping_add(((f.operand_base) as i64))) as usize]))) {
                            return { let _a11 = Error::Link; reject(c, _a11) };
                        }
                    } else {
                        let mut child: crate::continuations::SavedFrame = match s.conts[(((((a.frames) as i64)).wrapping_add(i)).wrapping_add(1i64)) as usize] {
                            crate::continuations::Cont::Frame { f: y__f, } => {
                                struct _Payload { f: crate::continuations::SavedFrame, }
                                let y = _Payload { f: y__f, };
                                y.f
                            },
                            _ => crate::continuations::SavedFrame { function: 4294967295u32, pc: 0u32, local_base: 0u32, operand_base: 0u32, argument_count: 0i64, index: 0i64, callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), input: crate::value::js_undefined(), output: crate::value::js_undefined(), native: crate::source_vm::Native::None, },
                        };
                        if (child.operand_base != f.operand_base) {
                            return { let _a12 = Error::Link; reject(c, _a12) };
                        }
                    }
                },
                crate::source_vm::Native::Resume { .. } => if (f.pc == 5u32) {
                    if ((i).wrapping_add(1i64) == count) {
                        if (((operands).wrapping_sub(((f.operand_base) as i64)) != 1i64) || !(crate::value::is_undefined(s.values[(((((a.values) as i64)).wrapping_add(locals)).wrapping_add(((f.operand_base) as i64))) as usize]))) {
                            return { let _a13 = Error::Link; reject(c, _a13) };
                        }
                    } else {
                        let mut child: crate::continuations::SavedFrame = match s.conts[(((((a.frames) as i64)).wrapping_add(i)).wrapping_add(1i64)) as usize] {
                            crate::continuations::Cont::Frame { f: y__f, } => {
                                struct _Payload { f: crate::continuations::SavedFrame, }
                                let y = _Payload { f: y__f, };
                                y.f
                            },
                            _ => crate::continuations::SavedFrame { function: 4294967295u32, pc: 0u32, local_base: 0u32, operand_base: 0u32, argument_count: 0i64, index: 0i64, callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), input: crate::value::js_undefined(), output: crate::value::js_undefined(), native: crate::source_vm::Native::None, },
                        };
                        if (((child.operand_base != f.operand_base) || !(crate::value::is_undefined(child.receiver))) || !(match child.native {
                            crate::source_vm::Native::Promise { which: p__which, } => {
                                struct _Payload { which: crate::realm::Builtin, }
                                let p = _Payload { which: p__which, };
                                ((p.which == crate::realm::Builtin::PromiseResolve) && (child.pc <= 1u32))
                            },
                            _ => false,
                        })) {
                            return { let _a14 = Error::Link; reject(c, _a14) };
                        }
                    }
                },
                crate::source_vm::Native::Binary { .. } => if ((f.pc == 3u32) || (f.pc == 6u32)) {
                    if (((i).wrapping_add(1i64) != count) || (operands != ((f.operand_base) as i64))) {
                        return { let _a15 = Error::Link; reject(c, _a15) };
                    }
                } else if (((i).wrapping_add(1i64) == count) && ((operands).wrapping_sub(((f.operand_base) as i64)) != 1i64)) {
                    return { let _a16 = Error::Link; reject(c, _a16) };
                },
                crate::source_vm::Native::StringMethod { which: m__which, } => {
                    struct _Payload { which: crate::realm::Builtin, }
                    let m = _Payload { which: m__which, };
                    {
                        if ((((m.which == crate::realm::Builtin::StringPrototypeSplit) || crate::string_methods::string_pad(m.which)) && ((i).wrapping_add(1i64) == count)) && ((operands).wrapping_sub(((f.operand_base) as i64)) != 1i64)) {
                            return { let _a17 = Error::Link; reject(c, _a17) };
                        }
                        if ((crate::string_case::string_locale_case(m.which) && ((i).wrapping_add(1i64) == count)) && ((operands).wrapping_sub(((f.operand_base) as i64)) != if (f.pc == 22u32) {
                            0i64
                        } else { 1i64 })) {
                            return { let _a18 = Error::Link; reject(c, _a18) };
                        }
                        if ((m.which == crate::realm::Builtin::StringPrototypeSplit) && (f.pc == 20u32)) {
                            if ((i).wrapping_add(1i64) != count) {
                                return { let _a19 = Error::Link; reject(c, _a19) };
                            }
                            let mut cursor: crate::value::Value = s.values[(((((a.values) as i64)).wrapping_add(locals)).wrapping_add(((f.operand_base) as i64))) as usize];
                            if ((!(crate::value::is_number(cursor)) || !(((crate::value::num(cursor) >= 0.0f64) && (crate::value::num(cursor) <= ((f.index) as f64))))) || (crate::gs_std_math::trunc__f64(crate::value::num(cursor)) != crate::value::num(cursor))) {
                                return { let _a20 = Error::Link; reject(c, _a20) };
                            }
                        }
                    }
                },
                crate::source_vm::Native::RegExp { which: r__which, } => {
                    struct _Payload { which: crate::realm::Builtin, }
                    let r = _Payload { which: r__which, };
                    if (crate::regexp_symbols::symbols_native(r.which) && !(crate::regexp_symbols::string_symbol(r.which))) {
                        let mut top: i64 = if ((i).wrapping_add(1i64) < count) {
                            match s.conts[(((((a.frames) as i64)).wrapping_add(i)).wrapping_add(1i64)) as usize] {
                                crate::continuations::Cont::Frame { f: y__f, } => {
                                    struct _Payload { f: crate::continuations::SavedFrame, }
                                    let y = _Payload { f: y__f, };
                                    ((y.f.operand_base) as i64)
                                },
                                _ => 0i64,
                            }
                        } else { operands };
                        if (top < (((f.operand_base) as i64)).wrapping_add(crate::regexp_symbols::sym_registers())) {
                            return { let _a21 = Error::Link; reject(c, _a21) };
                        }
                        if (r.which == crate::realm::Builtin::RegExpPrototypeSplit) {
                            let mut p: crate::value::Value = s.values[((((((a.values) as i64)).wrapping_add(locals)).wrapping_add(((f.operand_base) as i64))).wrapping_add(2i64)) as usize];
                            let mut q: crate::value::Value = s.values[((((((a.values) as i64)).wrapping_add(locals)).wrapping_add(((f.operand_base) as i64))).wrapping_add(3i64)) as usize];
                            let mut capturing: bool = ((f.pc == 23u32) || (f.pc == 24u32));
                            if (((((!(crate::value::is_number(p)) || !(crate::value::is_number(q))) || !(((crate::value::num(p) >= 0.0f64) && (crate::value::num(q) >= 0.0f64)))) || (!(capturing) && (crate::value::num(p) > crate::value::num(q)))) || (crate::gs_std_math::trunc__f64(crate::value::num(p)) != crate::value::num(p))) || (crate::gs_std_math::trunc__f64(crate::value::num(q)) != crate::value::num(q))) {
                                return { let _a22 = Error::Link; reject(c, _a22) };
                            }
                            if ((f.pc > 0u32) && ((crate::value::num(p) > (({ let _a23 = f.input; string_units__View(s, _a23) }) as f64)) || (crate::value::num(q) > (({ let _a24 = f.input; string_units__View(s, _a24) }) as f64)))) {
                                return { let _a25 = Error::Link; reject(c, _a25) };
                            }
                        }
                    }
                },
                _ => {
                },
            }
        } else {
            if ((((f.function) as i64) >= ((s.functions).len() as i64)) || native) {
                return { let _a26 = Error::Link; reject(c, _a26) };
            }
            let mut code: crate::source_vm::Function = s.functions[(f.function) as usize];
            if ((((f.pc < code.start) || (f.pc >= (code.start).wrapping_add(code.count))) || (span < ((code.locals) as i64))) || (f.argument_count > (span).wrapping_sub(((code.locals) as i64)))) {
                return { let _a27 = Error::Link; reject(c, _a27) };
            }
        }
        below = f;
    }
    for i in 0u32..(a.handler_count) {
        let mut h: crate::continuations::SavedHandler = match s.conts[((a.handlers).wrapping_add(i)) as usize] {
            crate::continuations::Cont::Saved { h: y__h, } => {
                struct _Payload { h: crate::continuations::SavedHandler, }
                let y = _Payload { h: y__h, };
                y.h
            },
            _ => crate::continuations::SavedHandler { frame: 0u32, pc: 0i64, operands: 0u32, locals: 0u32, kind: crate::source_vm::HandlerKind::Catch, value: crate::value::js_undefined(), },
        };
        if (((h.frame >= a.frame_count) || (h.locals > a.locals)) || (h.operands > a.operands)) {
            return { let _a28 = Error::Link; reject(c, _a28) };
        }
    }
    return true;
}

pub fn cont_run__View(s: &View<'_>, first: u32, capacity: u32, kind: i64) -> bool {
    if (capacity == 0u32) {
        return (first == crate::value::no_row());
    }
    if !(range(((first) as i64), ((capacity) as i64), ((s.conts).len() as i64))) {
        return false;
    }
    for i in 0u32..(capacity) {
        if !({ let _a0 = (first).wrapping_add(i); cont_is__View(s, _a0, kind) }) {
            return false;
        }
    }
    return true;
}

pub fn native_valid__View(s: &View<'_>, mut f: crate::continuations::SavedFrame, control: &mut Control) -> bool {
    return match f.native {
        crate::source_vm::Native::Resume { kind: r__kind, } => {
            struct _Payload { kind: u8, }
            let r = _Payload { kind: r__kind, };
            (({ let _a0 = f.input; object_of__View(s, _a0, 20i64) } && (r.kind <= 2u8)) && if (f.index == 1i64) {
                ((((f.pc <= 5u32) && { let _a1 = s.nodes[(crate::value::id(f.input)) as usize].value; object_of__View(s, _a1, 1i64) }) && { let _a2 = f.callee; object_of__View(s, _a2, 21i64) }) && { let _a3 = f.receiver; object_of__View(s, _a3, 21i64) })
            } else { (((f.index == 0i64) && (f.pc <= 2u32)) && crate::value::is_undefined(s.nodes[(crate::value::id(f.input)) as usize].value)) })
        },
        crate::source_vm::Native::MapSeq => { let _a4 = f.input; object_of__View(s, _a4, 15i64) },
        crate::source_vm::Native::Force { .. } => { let _a5 = f.input; object_of__View(s, _a5, -1i64) },
        crate::source_vm::Native::Swap { .. } => { let _a6 = f.callee; object_of__View(s, _a6, -1i64) },
        crate::source_vm::Native::CopyData => copy_frame_valid__View(s, f),
        crate::source_vm::Native::HasInstance => ((((f.pc >= 1u32) && (f.pc <= 5u32)) && (f.pc != 4u32)) && (((f.pc != 5u32) || crate::value::is_undefined(f.callee)) || { let _a7 = f.callee; object_of__View(s, _a7, -1i64) })),
        crate::source_vm::Native::ArrayMethod { which: m__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let m = _Payload { which: m__which, };
            ({ let _a8 = f.input; object_of__View(s, _a8, -1i64) } && (!(crate::array_mutators::array_mutator(m.which)) || (((f.index >= 0i64) && (f.argument_count >= 0i64)) && ((((f.pc >= 0u32) && (f.pc <= 2u32)) || ((m.which == crate::realm::Builtin::ArrayFrom) && ((f.pc == 3u32) || (f.pc == 4u32)))) || ((crate::array_copy::copier_species(m.which) && (f.pc >= 5u32)) && (f.pc <= 7u32))))))
        },
        crate::source_vm::Native::ArrayCallbacks { which: a__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let a = _Payload { which: a__which, };
            ((((((({ let _a9 = f.input; object_of__View(s, _a9, -1i64) } && (f.pc >= 0u32)) && (f.pc <= 13u32)) && ((f.pc < 9u32) || (a.which == crate::realm::Builtin::ArrayPrototypeFlatMap))) && ((f.pc < 5u32) || crate::array_callbacks::callbacks_species(a.which))) && (f.argument_count >= 0i64)) && (f.index >= -1i64)) && (((!(crate::array_callbacks::callbacks_species(a.which)) || (f.pc == 0u32)) || ((f.pc >= 5u32) && (f.pc <= 7u32))) || { let _a10 = f.output; object_of__View(s, _a10, -1i64) }))
        },
        crate::source_vm::Native::GetIterator => (((((f.pc >= 1u32) && (f.pc <= 4u32)) && (f.index >= 0i64)) && (f.index <= 2i64)) && ((f.pc != 3u32) || { let _a11 = f.input; object_of__View(s, _a11, -1i64) })),
        crate::source_vm::Native::BuiltinIterator { which: m__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let m = _Payload { which: m__which, };
            if (m.which == crate::realm::Builtin::ArrayIteratorPrototypeNext) {
                ((((((f.pc >= 0u32) && (f.pc <= 1u32)) && (f.index >= 0i64)) && { let _a12 = f.input; object_of__View(s, _a12, 23i64) }) && (s.nodes[(crate::value::id(f.input)) as usize].function <= 2u32)) && { let _a13 = f.receiver; object_of__View(s, _a13, -1i64) })
            } else { ((m.which == crate::realm::Builtin::StringPrototypeIterator) && (f.pc == 0u32)) }
        },
        crate::source_vm::Native::ForIn => (((f.pc >= 1u32) && (f.pc <= 3u32)) && { let _a14 = f.input; object_of__View(s, _a14, 16i64) }),
        crate::source_vm::Native::Proxy { method: p__method, } => {
            struct _Payload { method: u8, }
            let p = _Payload { method: p__method, };
            ({ let _a15 = f.input; object_of__View(s, _a15, 24i64) } && if (p.method <= 2u8) {
                { let _a16 = ((p.method) as i64); enumeration_frame_valid__View(s, f, _a16) }
            } else { { let _a17 = ((p.method) as i64); property_frame_valid__View(s, f, _a17) } })
        },
        crate::source_vm::Native::Forward { .. } => ((((((f.pc >= 0u32) && (f.pc <= 3u32)) && { let _a18 = f.callee; object_of__View(s, _a18, -1i64) }) && ((f.pc == 3u32) || { let _a19 = f.input; object_of__View(s, _a19, -1i64) })) && (f.index >= 0i64)) && crate::value::is_number(f.output)),
        crate::source_vm::Native::Bind => (((((f.pc >= 0u32) && (f.pc <= 2u32)) && { let _a20 = f.callee; object_of__View(s, _a20, -1i64) }) && { let _a21 = f.receiver; object_of__View(s, _a21, 25i64) }) && crate::value::is_number(f.output)),
        crate::source_vm::Native::FunctionText => (((f.pc == 0u32) && { let _a22 = f.callee; object_of__View(s, _a22, -1i64) }) && callable_kind(((s.nodes[(crate::value::id(f.callee)) as usize].kind) as i64))),
        crate::source_vm::Native::DynamicFunction => ((((((f.pc == 0u32) || (((f.pc == 1u32) && { let _a23 = f.output; object_of__View(s, _a23, 2i64) }) && crate::value::is_object(f.receiver))) && (f.argument_count >= 0i64)) && (f.index >= 0i64)) && (f.index <= f.argument_count)) && (crate::value::is_undefined(f.receiver) || { let _a24 = f.receiver; object_of__View(s, _a24, -1i64) })),
        crate::source_vm::Native::ErrorConstruct { which: e__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let e = _Payload { which: e__which, };
            ((((crate::realm::error_type(e.which) >= 0i64) && (((f.pc == 0u32) || (f.pc == 2u32)) || (f.pc == 3u32))) && { let _a25 = f.output; object_of__View(s, _a25, 13i64) }) && ((f.pc == 0u32) || { let _a26 = f.receiver; object_of__View(s, _a26, -1i64) }))
        },
        crate::source_vm::Native::ErrorText => ((((f.pc >= 0u32) && (f.pc <= 1u32)) && { let _a27 = f.receiver; object_of__View(s, _a27, -1i64) }) && ((f.pc == 0u32) || crate::value::is_string(f.input))),
        crate::source_vm::Native::Descriptor { which: d__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let d = _Payload { which: d__which, };
            if (f.pc == 6u32) {
                ((crate::descriptors::own_descriptor_reads(d.which) && { let _a28 = f.input; object_of__View(s, _a28, 24i64) }) && (crate::value::is_string(f.output) || crate::value::is_symbol(f.output)))
            } else if ((f.pc == 4u32) || (f.pc == 5u32)) {
                (crate::descriptors::descriptor_native(d.which) && { let _a29 = d.which; definition_frame_valid__View(s, f, _a29) })
            } else { (((((crate::descriptors::descriptor_native(d.which) && (f.pc >= 0u32)) && (f.pc <= 3u32)) && { let _a30 = f.input; object_of__View(s, _a30, -1i64) }) && if (d.which == crate::realm::Builtin::ObjectDefineProperties) {
                    ((((f.pc != 0u32) && { let _a31 = f.output; object_of__View(s, _a31, 16i64) }) && (f.argument_count >= 0i64)) && (f.argument_count < ((crate::source_vm::key_count(&s.nodes[(crate::value::id(f.output)) as usize])) as i64)))
                } else if (f.pc == 0u32) {
                    crate::value::is_undefined(f.output)
                } else { ((f.pc >= 2u32) && (crate::value::is_string(f.output) || crate::value::is_symbol(f.output))) }) && ((f.pc < 2u32) || ((((f.index >= 0i64) && (f.index < 6i64)) && { let _a32 = f.callee; object_of__View(s, _a32, 16i64) }) && { let _a33 = f.receiver; object_of__View(s, _a33, -1i64) }))) }
        },
        crate::source_vm::Native::Statics { which: x__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let x = _Payload { which: x__which, };
            { let _a34 = x.which; statics_frame_valid__View(s, f, _a34) }
        },
        crate::source_vm::Native::Construct => (((f.pc == 0u32) && ({ let _a35 = f.callee; object_of__View(s, _a35, 2i64) } || (({ let _a36 = f.callee; object_of__View(s, _a36, 4i64) } && (((s.nodes[(crate::value::id(f.callee)) as usize].function) as i64) < 470i64)) && crate::function_calls::constructor_builtin(crate::realm::BUILTINS[(s.nodes[(crate::value::id(f.callee)) as usize].function) as usize].which)))) && { let _a37 = f.input; object_of__View(s, _a37, -1i64) }),
        crate::source_vm::Native::Coerce { which: c__which, construct: c__construct, } => {
            struct _Payload { which: crate::realm::Builtin, construct: bool, }
            let c = _Payload { which: c__which, construct: c__construct, };
            (((((((((f.pc == 0u32) && { let _a38 = f.callee; object_of__View(s, _a38, 4i64) }) && (((s.nodes[(crate::value::id(f.callee)) as usize].function) as i64) < 470i64)) && (crate::realm::BUILTINS[(s.nodes[(crate::value::id(f.callee)) as usize].function) as usize].which == c.which)) && (crate::realm::BUILTINS[(s.nodes[(crate::value::id(f.callee)) as usize].function) as usize].plan != 0u8)) && (f.argument_count >= 0i64)) && (f.index >= 0i64)) && (f.index <= (f.argument_count).wrapping_add(1i64))) && (!(c.construct) || { let _a39 = f.input; object_of__View(s, _a39, -1i64) }))
        },
        crate::source_vm::Native::StringMethod { which: m__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let m = _Payload { which: m__which, };
            { let _a40 = m.which; string_frame_valid__View(s, f, _a40) }
        },
        crate::source_vm::Native::SumPrecise => sum_frame_valid__View(s, f),
        crate::source_vm::Native::RegExp { which: r__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let r = _Payload { which: r__which, };
            { let _a41 = r.which; regexp_frame_valid__View(s, f, _a41) }
        },
        crate::source_vm::Native::Collection { which: x__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let x = _Payload { which: x__which, };
            { let _a42 = x.which; collection_frame_valid__View(s, f, _a42) }
        },
        crate::source_vm::Native::Date { which: d__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let d = _Payload { which: d__which, };
            { let _a43 = d.which; date_frame_valid__View(s, f, _a43) }
        },
        crate::source_vm::Native::Binary { which: x__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let x = _Payload { which: x__which, };
            { let _a44 = x.which; binary_frame_valid__View(s, f, _a44) }
        },
        crate::source_vm::Native::Promise { which: p__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let p = _Payload { which: p__which, };
            { let _a45 = p.which; promise_frame_valid__View(s, f, _a45, control) }
        },
        crate::source_vm::Native::Json { which: j__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let j = _Payload { which: j__which, };
            ((((crate::json::json_builtin(j.which) && (f.pc <= 14u32)) && (f.index >= 0i64)) && (f.index <= f.argument_count)) && (f.argument_count <= 9007199254740991i64))
        },
        crate::source_vm::Native::CollectionForEach { which: x__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let x = _Payload { which: x__which, };
            (((((((crate::collections::collection_for_each(x.which) && ((f.pc == 0u32) || (f.pc == 1u32))) && { let _a46 = f.input; object_of__View(s, _a46, 35i64) }) && (s.nodes[(crate::value::id(f.input)) as usize].length == if (x.which == crate::realm::Builtin::MapPrototypeForEach) {
                0u32
            } else { 1u32 })) && { let _a47 = f.callee; object_of__View(s, _a47, -1i64) }) && callable_kind(((s.nodes[(crate::value::id(f.callee)) as usize].kind) as i64))) && (f.index >= 0i64)) && (((f.index) as f64) <= crate::value::num(s.nodes[(crate::value::id(f.input)) as usize].namespace_value)))
        },
        _ => true,
    };
}

pub fn copy_frame_valid__View(s: &View<'_>, mut f: crate::continuations::SavedFrame) -> bool {
    if ((f.pc == 0u32) || (f.pc == 1u32)) {
        return { let _a0 = f.callee; object_of__View(s, _a0, 16i64) };
    }
    if !({ let _a1 = f.input; object_of__View(s, _a1, 24i64) }) {
        return false;
    }
    if (f.pc == 2u32) {
        return (crate::value::is_undefined(f.callee) && { let _a2 = f.output; object_of__View(s, _a2, 0i64) });
    }
    if (f.pc == 3u32) {
        return ((({ let _a3 = f.callee; object_of__View(s, _a3, 16i64) } && (f.index >= 1i64)) && (f.index <= ((crate::source_vm::key_count(&s.nodes[(crate::value::id(f.callee)) as usize])) as i64))) && { let _a4 = f.output; object_of__View(s, _a4, 0i64) });
    }
    if (f.pc == 4u32) {
        return (crate::value::is_undefined(f.callee) && crate::value::is_undefined(f.output));
    }
    return (((f.pc == 5u32) && crate::value::is_undefined(f.callee)) && (crate::value::is_string(f.output) || crate::value::is_symbol(f.output)));
}

pub fn enumeration_frame_valid__View(s: &View<'_>, mut f: crate::continuations::SavedFrame, method: i64) -> bool {
    if ((method == 1i64) && (f.pc >= 12u32)) {
        if !({ let _a0 = f.callee; object_of__View(s, _a0, 16i64) }) {
            return false;
        }
        if (f.pc == 12u32) {
            return crate::value::is_undefined(f.receiver);
        }
        if ((f.argument_count < 0i64) || (f.argument_count > 1i64)) {
            return false;
        }
        if (f.pc == 14u32) {
            return crate::value::is_undefined(f.receiver);
        }
        return ((((f.pc == 15u32) && { let _a1 = f.receiver; object_of__View(s, _a1, 16i64) }) && (f.index >= 0i64)) && (f.index < ((crate::source_vm::key_count(&s.nodes[(crate::value::id(f.receiver)) as usize])) as i64)));
    }
    if ((method == 2i64) && ((f.pc == 6u32) || (f.pc == 12u32))) {
        if crate::value::is_undefined(f.receiver) {
            return ((f.pc == 6u32) || crate::value::is_undefined(f.callee));
        }
        return ({ let _a2 = f.receiver; object_of__View(s, _a2, -1i64) } && ((f.pc == 6u32) || { let _a3 = f.callee; object_of__View(s, _a3, 16i64) }));
    }
    if ((f.pc == 12u32) || (f.pc == 13u32)) {
        return ((method == 0i64) && (crate::value::is_null(f.receiver) || { let _a4 = f.receiver; object_of__View(s, _a4, -1i64) }));
    }
    if (((f.pc > 8u32) || (f.pc == 6u32)) || (f.pc == 7u32)) {
        return false;
    }
    if (f.pc < 3u32) {
        return true;
    }
    let mut fields: bool = ((f.pc == 5u32) || (f.pc == 8u32));
    return ((if fields {
        (((method == 2i64) && (f.index >= 0i64)) && (f.index < 6i64))
    } else { ((method == 1i64) && (f.index >= 0i64)) } && { let _a5 = f.callee; object_of__View(s, _a5, 16i64) }) && { let _a6 = f.receiver; object_of__View(s, _a6, -1i64) });
}

pub fn property_frame_valid__View(s: &View<'_>, mut f: crate::continuations::SavedFrame, method: i64) -> bool {
    if (((method > 12i64) || (f.index < 0i64)) || (f.argument_count < 0i64)) {
        return false;
    }
    if ((method == 8i64) || (method == 9i64)) {
        return (((f.pc <= 2u32) && (f.index == 0i64)) && { let _a0 = f.output; object_of__View(s, _a0, 1i64) });
    }
    if (method >= 10i64) {
        let mut modes: i64 = if (method == 10i64) {
            0i64
        } else if (method == 11i64) {
            2i64
        } else { 3i64 };
        let mut set: bool = (method == 12i64);
        let mut phase: bool = (((f.pc <= 2u32) || ((f.pc == 12u32) && (set || crate::value::is_bool(f.callee)))) || ((f.pc == 13u32) && set));
        return (((((phase && (f.index <= modes)) && (f.index != 1i64)) && ((f.index != 2i64) || { let _a1 = f.receiver; object_of__View(s, _a1, -1i64) })) && ((!(set) || crate::value::is_object(f.callee)) || crate::value::is_null(f.callee))) && crate::value::is_undefined(f.output));
    }
    if !((crate::value::is_string(f.output) || crate::value::is_symbol(f.output))) {
        return false;
    }
    if (method == 7i64) {
        return ((((((f.pc <= 2u32) || (f.pc == 6u32)) || ((f.pc == 12u32) && (crate::value::is_undefined(f.receiver) || { let _a2 = f.receiver; object_of__View(s, _a2, 16i64) }))) || ((f.pc == 9u32) && { let _a3 = s.nodes[(crate::value::id(f.input)) as usize].value; object_of__View(s, _a3, 1i64) })) && (f.index == 0i64)) && { let _a4 = f.callee; object_of__View(s, _a4, 16i64) });
    }
    let mut throws: bool = ((method == 4i64) || (method == 6i64));
    if (f.index > if throws {
        1i64
    } else { 0i64 }) {
        return false;
    }
    return ((((((f.pc <= 2u32) || (f.pc == 6u32)) || ((f.pc == 7u32) && ((method == 3i64) || (method == 4i64)))) || ((f.pc == 9u32) && (method == 4i64))) || ((((f.pc == 10u32) || (f.pc == 11u32)) && (method == 4i64)) && { let _a5 = f.receiver; object_of__View(s, _a5, 24i64) })) || ((f.pc == 12u32) && ((method == 5i64) || (method == 6i64))));
}

pub fn definition_frame_valid__View(s: &View<'_>, mut f: crate::continuations::SavedFrame, mut which: crate::realm::Builtin) -> bool {
    if !({ let _a0 = f.input; let _a1 = if (f.pc == 4u32) {
        24i64
    } else { 1i64 }; object_of__View(s, _a0, _a1) }) {
        return false;
    }
    if (which != crate::realm::Builtin::ObjectDefineProperties) {
        return ((crate::value::is_string(f.output) || ((f.pc == 4u32) && crate::value::is_symbol(f.output))) && { let _a2 = f.callee; object_of__View(s, _a2, 16i64) });
    }
    if (((!({ let _a3 = f.output; object_of__View(s, _a3, 16i64) }) || (f.argument_count != ((crate::source_vm::key_count(&s.nodes[(crate::value::id(f.output)) as usize])) as i64))) || (f.index < 0i64)) || (f.index >= f.argument_count)) {
        return false;
    }
    let mut row: i64 = (((s.nodes[(crate::value::id(f.output)) as usize].keys) as i64)).wrapping_add(f.index);
    return ((f.pc == 4u32) || ((row < ((s.properties).len() as i64)) && { let _a4 = s.properties[(row) as usize].value; object_of__View(s, _a4, 16i64) }));
}

pub fn statics_frame_valid__View(s: &View<'_>, mut f: crate::continuations::SavedFrame, mut b: crate::realm::Builtin) -> bool {
    let mut pc: u32 = f.pc;
    if crate::integrity::integrity_walks(b) {
        if (!({ let _a0 = f.input; object_of__View(s, _a0, 24i64) }) || !(crate::value::is_undefined(f.output))) {
            return false;
        }
        let mut tests: bool = crate::integrity::integrity_tests(b);
        if (((pc == 22u32) || (pc == 23u32)) || (pc == 1u32)) {
            return (((((pc != 22u32) || !(tests)) && ((pc != 23u32) || tests)) && crate::value::is_undefined(f.callee)) && (f.index == 0i64));
        }
        return ((((((pc == 2u32) && (b != crate::realm::Builtin::ObjectSeal)) || ((pc == 24u32) && !(tests))) && { let _a1 = f.callee; object_of__View(s, _a1, 16i64) }) && (f.index >= 1i64)) && (f.index <= ((crate::source_vm::key_count(&s.nodes[(crate::value::id(f.callee)) as usize])) as i64)));
    }
    if (crate::object_statics::statics_walks(b) || crate::object_statics::statics_names(b)) {
        if (!({ let _a2 = f.input; object_of__View(s, _a2, -1i64) }) || !({ let _a3 = f.output; object_of__View(s, _a3, -1i64) })) {
            return false;
        }
        if ((b == crate::realm::Builtin::ObjectAssign) && (!({ let _a4 = f.receiver; object_of__View(s, _a4, 1i64) }) || (f.argument_count < 1i64))) {
            return false;
        }
        if (pc == 1u32) {
            return ((crate::value::is_undefined(f.callee) && { let _a5 = f.input; object_of__View(s, _a5, 24i64) }) && (f.index == 0i64));
        }
        if crate::object_statics::statics_names(b) {
            return false;
        }
        return (((((((pc == 2u32) || (pc == 3u32)) || (pc == 4u32)) && { let _a6 = f.callee; object_of__View(s, _a6, 16i64) }) && (f.index >= 1i64)) && (f.index <= ((crate::source_vm::key_count(&s.nodes[(crate::value::id(f.callee)) as usize])) as i64))) && ((pc != 2u32) || { let _a7 = f.input; object_of__View(s, _a7, 24i64) }));
    }
    if crate::object_statics::statics_iterates(b) {
        if (!({ let _a8 = f.output; object_of__View(s, _a8, 0i64) }) || (((pc < 5u32) || (pc > 15u32)) && (pc != 19u32))) {
            return false;
        }
        if ((((b == crate::realm::Builtin::ObjectGroupBy) && (pc != 9u32)) && (pc != 10u32)) && !({ let _a9 = f.receiver; object_of__View(s, _a9, -1i64) })) {
            return false;
        }
        return (((pc == 5u32) || (pc == 19u32)) || { let _a10 = f.callee; object_of__View(s, _a10, 0i64) });
    }
    if crate::object_statics::statics_keyed(b) {
        return (((((pc == 11u32) && ((b != crate::realm::Builtin::ReflectHas) || { let _a11 = f.input; object_of__View(s, _a11, -1i64) })) || ((pc == 2u32) && { let _a12 = f.input; object_of__View(s, _a12, 24i64) })) || (((pc == 18u32) && (b == crate::realm::Builtin::ReflectHas)) && { let _a13 = f.input; object_of__View(s, _a13, -1i64) })) && crate::value::is_undefined(f.output));
    }
    if crate::object_statics::statics_receiver(b) {
        return (({ let _a14 = f.input; object_of__View(s, _a14, -1i64) } && (((pc == 11u32) || (pc == 18u32)) || ((b == crate::realm::Builtin::ReflectSet) && ((pc == 21u32) || ((pc == 20u32) && { let _a15 = f.receiver; object_of__View(s, _a15, 1i64) }))))) && ((b == crate::realm::Builtin::ReflectSet) || crate::value::is_undefined(f.output)));
    }
    if (b == crate::realm::Builtin::ObjectPrototypeToString) {
        return (pc == 16u32);
    }
    if (b == crate::realm::Builtin::ObjectPrototypeToLocaleString) {
        return ((pc == 17u32) || (pc == 18u32));
    }
    return false;
}

pub fn string_frame_valid__View(s: &View<'_>, mut f: crate::continuations::SavedFrame, mut b: crate::realm::Builtin) -> bool {
    if crate::string_case::string_locale_case(b) {
        if (((!(crate::value::is_string(f.receiver)) || !(crate::value::is_object(f.input))) || (f.pc < 21u32)) || (f.pc > 24u32)) {
            return false;
        }
        if (f.pc == 21u32) {
            return ((f.index == 0i64) && crate::value::is_undefined(f.output));
        }
        let mut n: crate::value::Value = f.callee;
        if (((((!(crate::value::is_number(n)) || !(((crate::value::num(n) >= 0.0f64) && (crate::value::num(n) <= 9007199254740991.0f64)))) || (crate::gs_std_math::trunc__f64(crate::value::num(n)) != crate::value::num(n))) || (f.index < 0i64)) || (((f.index) as f64) > crate::value::num(n))) || ((f.pc != 22u32) && (((f.index) as f64) >= crate::value::num(n)))) {
            return false;
        }
        if crate::value::is_undefined(f.output) {
            return true;
        }
        return (crate::value::is_number(f.output) && (((crate::value::num(f.output) == 0.0f64) || (crate::value::num(f.output) == 1.0f64)) || (crate::value::num(f.output) == 2.0f64)));
    }
    if crate::string_methods::string_pad(b) {
        return ((((((f.pc == 14u32) && crate::value::is_string(f.receiver)) && crate::value::is_number(f.callee)) && (crate::value::num(f.callee) > ((s.strings[(crate::value::sid(f.receiver)) as usize].len) as f64))) && (crate::value::num(f.callee) <= 9007199254740991.0f64)) && (crate::gs_std_math::trunc__f64(crate::value::num(f.callee)) == crate::value::num(f.callee)));
    }
    if (b == crate::realm::Builtin::StringPrototypeSplit) {
        if ((f.pc < 15u32) || (f.pc > 20u32)) {
            return false;
        }
        if (f.pc <= 17u32) {
            return true;
        }
        if !(crate::value::is_string(f.receiver)) {
            return false;
        }
        if (f.pc == 18u32) {
            return true;
        }
        if ((!(crate::value::is_number(f.callee)) || !(((crate::value::num(f.callee) >= 0.0f64) && (crate::value::num(f.callee) <= 4294967295.0f64)))) || (crate::gs_std_math::trunc__f64(crate::value::num(f.callee)) != crate::value::num(f.callee))) {
            return false;
        }
        if (f.pc == 19u32) {
            return true;
        }
        if (((!(crate::value::is_string(f.input)) || !(crate::value::is_object(f.output))) || (s.nodes[(crate::value::id(f.output)) as usize].kind != 1i8)) || (((s.nodes[(crate::value::id(f.output)) as usize].length) as f64) >= crate::value::num(f.callee))) {
            return false;
        }
        let mut len: i64 = ((s.strings[(crate::value::sid(f.receiver)) as usize].len) as i64);
        let mut size: i64 = ((s.strings[(crate::value::sid(f.input)) as usize].len) as i64);
        return ((((f.index >= 0i64) && (f.index <= len)) && (f.argument_count >= 0i64)) && if (size == 0i64) {
            (f.argument_count == 0i64)
        } else { ((f.argument_count < size) && ((f.index).wrapping_add(f.argument_count) <= len)) });
    }
    if crate::string_methods::string_points(b) {
        return ((((((((f.pc == 0u32) || (f.pc == 1u32)) || (f.pc == 13u32)) && (f.argument_count >= 0i64)) && (f.index >= 0i64)) && (f.index <= f.argument_count)) && ((f.pc != 1u32) || (f.index < f.argument_count))) && ((f.pc != 13u32) || (f.index == f.argument_count)));
    }
    if crate::string_methods::string_search(b) {
        if ((!(crate::value::is_string(f.receiver)) || (f.pc < 2u32)) || (f.pc > 5u32)) {
            return false;
        }
        if (f.pc == 2u32) {
            return (crate::string_methods::string_predicate(b) && crate::value::is_object(f.input));
        }
        if (f.pc == 3u32) {
            return true;
        }
        if !(crate::value::is_string(f.input)) {
            return false;
        }
        if (f.pc == 4u32) {
            return true;
        }
        let mut len: i64 = ((s.strings[(crate::value::sid(f.receiver)) as usize].len) as i64);
        let mut size: i64 = ((s.strings[(crate::value::sid(f.input)) as usize].len) as i64);
        return (((((size > 0i64) && (f.index >= -1i64)) && (f.index <= (len).wrapping_add(1i64))) && (f.argument_count >= 0i64)) && (f.argument_count < size));
    }
    if crate::string_methods::string_well_formed(b) {
        return ((((((f.pc == 12u32) || ((f.pc == 13u32) && (b == crate::realm::Builtin::StringPrototypeToWellFormed))) && crate::value::is_string(f.receiver)) && (f.index >= 0i64)) && (f.index <= ((s.strings[(crate::value::sid(f.receiver)) as usize].len) as i64))) && ((f.pc != 13u32) || (f.index == ((s.strings[(crate::value::sid(f.receiver)) as usize].len) as i64))));
    }
    if ((((((b != crate::realm::Builtin::StringRaw) || (f.pc < 6u32)) || ((f.pc > 11u32) && (f.pc != 13u32))) || !(crate::value::is_object(f.receiver))) || (f.argument_count < 1i64)) || (f.index < 0i64)) {
        return false;
    }
    if ((f.pc == 6u32) || (f.pc == 7u32)) {
        return (f.index == 0i64);
    }
    if ((((!(crate::value::is_number(f.callee)) || (crate::value::num(f.callee) < 1.0f64)) || (crate::value::num(f.callee) > 9007199254740991.0f64)) || (crate::gs_std_math::trunc__f64(crate::value::num(f.callee)) != crate::value::num(f.callee))) || (((f.index) as f64) >= crate::value::num(f.callee))) {
        return false;
    }
    if (f.pc == 13u32) {
        return ((((f.index).wrapping_add(1i64)) as f64) == crate::value::num(f.callee));
    }
    if ((f.pc == 10u32) || (f.pc == 11u32)) {
        if ((f.index).wrapping_add(1i64) >= f.argument_count) {
            return false;
        }
    }
    if ((f.pc == 9u32) || (f.pc == 11u32)) {
        return ((((crate::value::is_string(f.input) && crate::value::is_number(f.output)) && (crate::value::num(f.output) >= 0.0f64)) && (crate::value::num(f.output) <= ((s.strings[(crate::value::sid(f.input)) as usize].len) as f64))) && (crate::gs_std_math::trunc__f64(crate::value::num(f.output)) == crate::value::num(f.output)));
    }
    return true;
}

pub fn sum_frame_valid__View(s: &View<'_>, mut f: crate::continuations::SavedFrame) -> bool {
    if (((((((f.pc) as i64) < 0i64) || (((f.pc) as i64) > 7i64)) || (f.index < 0i64)) || (f.index > 9007199254740991i64)) || !({ let _a0 = f.output; object_of__View(s, _a0, 1i64) })) {
        return false;
    }
    let mut sum: crate::source_vm::Node = s.nodes[(crate::value::id(f.output)) as usize];
    if ((((crate::source_vm::initialized(&sum) || (((sum.count) as i64) != 137i64)) || (((sum.length) as i64) != 137i64)) || !(range(((sum.start) as i64), ((sum.count) as i64), ((s.values).len() as i64)))) || !(crate::math_object::sum_words_valid(&(s.values)[(sum.start) as usize..((sum.start).wrapping_add(sum.count)) as usize]))) {
        return false;
    }
    if (((f.pc) as i64) <= 1i64) {
        return crate::value::is_undefined(f.callee);
    }
    if !({ let _a1 = f.callee; object_of__View(s, _a1, 0i64) }) {
        return false;
    }
    return (((((f.pc) as i64) != 3i64) && (((f.pc) as i64) != 4i64)) || { let _a2 = f.input; object_of__View(s, _a2, -1i64) });
}

pub fn regexp_frame_valid__View(s: &View<'_>, mut f: crate::continuations::SavedFrame, mut which: crate::realm::Builtin) -> bool {
    if crate::regexp_symbols::symbols_native(which) {
        return symbols_frame_valid__View(s, f, which);
    }
    if (which == crate::realm::Builtin::RegExp) {
        let mut proto: bool = ((f.index & 8i64) != 0i64);
        return ((((((f.pc >= 0u32) && (f.pc <= 6u32)) && (f.index >= 0i64)) && (f.index <= 15i64)) && (proto == (f.pc >= 5u32))) && if proto {
            { let _a0 = f.callee; object_of__View(s, _a0, -1i64) }
        } else { (crate::value::is_undefined(f.callee) || { let _a1 = f.callee; object_of__View(s, _a1, -1i64) }) });
    }
    if crate::regexp_object::regexp_matching(which) {
        let mut test: bool = (which == crate::realm::Builtin::RegExpPrototypeTest);
        return ({ let _a2 = f.receiver; let _a3 = if (test && (f.pc != 3u32)) {
            -1i64
        } else { 34i64 }; object_of__View(s, _a2, _a3) } && ((f.pc == 0u32) || (crate::value::is_string(f.input) && ((f.pc == 3u32) || (test && ((f.pc == 1u32) || (f.pc == 2u32)))))));
    }
    if ((which == crate::realm::Builtin::StringPrototypeReplace) || (which == crate::realm::Builtin::StringPrototypeReplaceAll)) {
        let mut len: i64 = { let _a4 = f.receiver; string_units__View(s, _a4) };
        return ((((((((f.pc >= 0u32) && (f.pc <= 8u32)) && crate::value::is_number(f.output)) && (f.index >= 0i64)) && (f.argument_count >= 0i64)) && ((f.pc < 5u32) || (len >= 0i64))) && ((f.pc < 6u32) || crate::value::is_string(f.input))) && ((f.pc < 7u32) || (((crate::value::is_string(f.callee) || { let _a5 = f.callee; object_of__View(s, _a5, -1i64) }) && (f.argument_count <= len)) && (f.index <= if (f.pc == 7u32) {
            (len).wrapping_add(1i64)
        } else { len }))));
    }
    if (which == crate::realm::Builtin::RegExpPrototypeReplace) {
        return ((((((((f.pc >= 0u32) && (f.pc <= 17u32)) && { let _a6 = f.receiver; object_of__View(s, _a6, -1i64) }) && crate::value::is_number(f.output)) && (f.argument_count >= 0i64)) && ((f.pc <= 0u32) || crate::value::is_string(f.input))) && (((f.pc <= 1u32) || crate::value::is_string(f.callee)) || { let _a7 = f.callee; object_of__View(s, _a7, -1i64) })) && if (f.pc < 10u32) {
            ((f.index >= 0i64) && (f.index <= 3i64))
        } else { (((f.index >= 0i64) && (f.index <= f.argument_count)) && ((f.pc == 10u32) || (f.index < f.argument_count))) });
    }
    if !({ let _a8 = f.receiver; object_of__View(s, _a8, -1i64) }) {
        return false;
    }
    if (which == crate::realm::Builtin::RegExpPrototypeFlags) {
        return ((((f.pc >= 0u32) && (f.pc < 8u32)) && (f.argument_count >= 0i64)) && (f.argument_count < (1i64).wrapping_shl((f.pc) as u32)));
    }
    return ((which == crate::realm::Builtin::RegExpPrototypeToString) && ((f.pc == 0u32) || ((f.pc == 1u32) && crate::value::is_string(f.input))));
}

pub fn symbols_frame_valid__View(s: &View<'_>, mut f: crate::continuations::SavedFrame, mut which: crate::realm::Builtin) -> bool {
    if crate::regexp_symbols::string_symbol(which) {
        if ((f.pc > 6u32) || ((f.pc <= 1u32) && ((which != crate::realm::Builtin::StringPrototypeMatchAll) || !({ let _a0 = f.input; object_of__View(s, _a0, -1i64) })))) {
            return false;
        }
        if (((f.pc >= 5u32) && ({ let _a1 = f.receiver; string_units__View(s, _a1) } < 0i64)) || ((f.pc < 5u32) && (crate::value::tag(f.receiver) <= 1i64))) {
            return false;
        }
        return ((f.pc != 6u32) || { let _a2 = f.callee; object_of__View(s, _a2, -1i64) });
    }
    if ((((!({ let _a3 = f.receiver; let _a4 = if (f.pc == 10u32) {
        34i64
    } else { -1i64 }; object_of__View(s, _a3, _a4) }) || !(crate::value::is_number(f.output))) || (f.index < 0i64)) || (f.index > 3i64)) || (f.argument_count < 0i64)) {
        return false;
    }
    if ((f.pc > 0u32) && ({ let _a5 = f.input; string_units__View(s, _a5) } < 0i64)) {
        return false;
    }
    let mut exec: bool = ((f.pc >= 8u32) && (f.pc <= 10u32));
    let mut advance: bool = ((f.pc >= 11u32) && (f.pc <= 13u32));
    let mut species: bool = ((f.pc >= 1u32) && (f.pc <= 4u32));
    match which {
        crate::realm::Builtin::RegExpPrototypeMatch => {
            return (((((f.pc == 0u32) || (f.pc == 3u32)) || (f.pc == 7u32)) || exec) || advance);
        },
        crate::realm::Builtin::RegExpPrototypeSearch => {
            return (((f.pc == 0u32) || exec) || ((f.pc >= 14u32) && (f.pc <= 18u32)));
        },
        crate::realm::Builtin::RegExpPrototypeMatchAll => {
            return ((f.pc <= 4u32) || (((f.pc == 5u32) || (f.pc == 6u32)) && { let _a6 = f.callee; object_of__View(s, _a6, -1i64) }));
        },
        crate::realm::Builtin::RegExpPrototypeSplit => {
            if (((f.pc == 0u32) || species) || (f.pc == 19u32)) {
                return true;
            }
            if ((!(exec) && (f.pc < 20u32)) || (f.pc > 24u32)) {
                return false;
            }
            let mut lim: crate::value::Value = f.callee;
            return ((((crate::value::is_number(lim) && (crate::value::num(lim) >= 1.0f64)) && (crate::value::num(lim) <= 4294967295.0f64)) && (crate::gs_std_math::trunc__f64(crate::value::num(lim)) == crate::value::num(lim))) && (((f.argument_count) as f64) < crate::value::num(lim)));
        },
        crate::realm::Builtin::RegExpStringIteratorPrototypeNext => {
            if ((!(exec) && !(advance)) || !({ let _a7 = f.callee; object_of__View(s, _a7, 23i64) })) {
                return false;
            }
            let mut n: crate::source_vm::Node = s.nodes[(crate::value::id(f.callee)) as usize];
            return ((n.function == 9u32) && (f.index == ((n.length) as i64)));
        },
        _ => {
            return false;
        },
    }
}

pub fn collection_frame_valid__View(s: &View<'_>, mut f: crate::continuations::SavedFrame, mut which: crate::realm::Builtin) -> bool {
    let mut flavor: i64 = crate::collections::constructor_flavor(which);
    if (((((flavor < 0i64) || !({ let _a0 = f.receiver; object_of__View(s, _a0, 35i64) })) || (((s.nodes[(crate::value::id(f.receiver)) as usize].length) as i64) != flavor)) || (f.pc < 0u32)) || (f.pc > 11u32)) {
        return false;
    }
    if (f.pc == 0u32) {
        return (crate::value::is_undefined(f.output) && (crate::value::tag(f.callee) > 1i64));
    }
    if !({ let _a1 = f.output; object_of__View(s, _a1, -1i64) }) {
        return false;
    }
    if (f.pc == 11u32) {
        return ({ let _a2 = f.callee; object_of__View(s, _a2, 1i64) } && (f.index >= 0i64));
    }
    if (f.pc == 1u32) {
        return (crate::value::tag(f.callee) > 1i64);
    }
    if !({ let _a3 = f.callee; object_of__View(s, _a3, 0i64) }) {
        return false;
    }
    return ((((f.pc != 3u32) && (f.pc != 4u32)) && (f.pc != 5u32)) || { let _a4 = f.input; object_of__View(s, _a4, -1i64) });
}

pub fn date_frame_valid__View(s: &View<'_>, mut f: crate::continuations::SavedFrame, mut b: crate::realm::Builtin) -> bool {
    let mut construct: bool = (b == crate::realm::Builtin::Date);
    let mut target: bool = (crate::value::is_undefined(f.callee) || { let _a0 = f.callee; object_of__View(s, _a0, -1i64) });
    if (f.pc == 0u32) {
        if ((((f.argument_count < 0i64) || (f.argument_count > 7i64)) || (f.index < 0i64)) || (f.index > f.argument_count)) {
            return false;
        }
        if construct {
            return ((target && crate::value::is_undefined(f.receiver)) && crate::value::is_undefined(f.output));
        }
        if (b == crate::realm::Builtin::DateUTC) {
            return ((crate::value::is_undefined(f.receiver) && crate::value::is_undefined(f.output)) && crate::value::is_undefined(f.callee));
        }
        return ((((crate::date::date_setter(b) && (f.argument_count <= crate::date::setter_count(b))) && { let _a1 = f.receiver; object_of__View(s, _a1, 36i64) }) && crate::value::is_number(f.output)) && crate::date::valid_time_value(crate::value::num(f.output)));
    }
    if (f.pc == 1u32) {
        return (((construct && target) && (f.argument_count == 1i64)) && (f.index == 0i64));
    }
    if (f.pc == 2u32) {
        return ((((construct && { let _a2 = f.callee; object_of__View(s, _a2, -1i64) }) && crate::value::is_number(f.output)) && crate::date::valid_time_value(crate::value::num(f.output))) && (f.argument_count == 0i64));
    }
    if ((f.pc >= 3u32) && (f.pc <= 5u32)) {
        return ((b == crate::realm::Builtin::DatePrototypeToJSON) && { let _a3 = f.receiver; object_of__View(s, _a3, -1i64) });
    }
    if (f.pc == 6u32) {
        return ((b == crate::realm::Builtin::DatePrototypeToPrimitive) && { let _a4 = f.receiver; object_of__View(s, _a4, -1i64) });
    }
    return false;
}

pub fn binary_frame_valid__View(s: &View<'_>, mut f: crate::continuations::SavedFrame, mut b: crate::realm::Builtin) -> bool {
    if (((f.index < 0i64) || (f.argument_count < 0i64)) || (f.argument_count > 9007199254740991i64)) {
        return false;
    }
    if (b != crate::realm::Builtin::TypedSet) {
        return (((crate::buffers::binary_constructor(b) && (crate::buffers::binary_kind(b) > 0i64)) && (f.argument_count == 0i64)) && ((f.pc == 2u32) || (((((f.pc == 3u32) || (f.pc == 4u32)) && { let _a0 = f.input; object_of__View(s, _a0, 1i64) }) && { let _a1 = f.output; object_of__View(s, _a1, 38i64) }) && crate::buffers::typed(&s.nodes[(crate::value::id(f.output)) as usize]))));
    }
    if (!({ let _a2 = f.receiver; object_of__View(s, _a2, 38i64) }) || !(crate::buffers::typed(&s.nodes[(crate::value::id(f.receiver)) as usize]))) {
        return false;
    }
    if (f.pc == 1u32) {
        return crate::value::is_string(f.input);
    }
    if !({ let _a3 = f.input; object_of__View(s, _a3, -1i64) }) {
        return false;
    }
    let src: crate::source_vm::Node = *(&s.nodes[(crate::value::id(f.input)) as usize]);
    let dest: crate::source_vm::Node = *(&s.nodes[(crate::value::id(f.receiver)) as usize]);
    if (f.pc == 5u32) {
        return ((!(crate::buffers::typed(&src)) && (f.index == 0i64)) && crate::value::is_undefined(f.output));
    }
    if (!(crate::value::is_number(f.output)) || (crate::buffers::view_width(((dest.function) as i64)) == 0i64)) {
        return false;
    }
    let mut len: f64 = crate::value::num(f.output);
    if !((((len >= 0.0f64) && (crate::gs_std_math::trunc__f64(len) == len)) && ((len + ((f.argument_count) as f64)) <= ((crate::buffers::view_count(&dest)) as f64)))) {
        return false;
    }
    if (crate::buffers::typed(&src) && ((((f.pc != 6u32) || (crate::buffers::view_width(((src.function) as i64)) == 0i64)) || (len != ((crate::buffers::view_count(&src)) as f64))) || (crate::buffers::big_view(((src.function) as i64)) != crate::buffers::big_view(((dest.function) as i64))))) {
        return false;
    }
    return (((f.pc == 6u32) && (((f.index) as f64) <= len)) || ((f.pc == 7u32) && (((f.index) as f64) < len)));
}

pub fn promise_frame_valid__View(s: &View<'_>, mut f: crate::continuations::SavedFrame, mut b: crate::realm::Builtin, c: &mut Control) -> bool {
    if (f.pc >= 8u32) {
        if (b == crate::realm::Builtin::PromiseCatch) {
            return ((((f.pc == 8u32) || (f.pc == 9u32)) && (crate::value::tag(f.receiver) > 1i64)) && crate::value::is_undefined(f.output));
        }
        let mut then: bool = (b == crate::realm::Builtin::PromiseThen);
        if then {
            if !({ let _a0 = f.receiver; object_of__View(s, _a0, 21i64) }) {
                return false;
            }
        } else if (((b != crate::realm::Builtin::PromiseResolve) && (b != crate::realm::Builtin::PromiseReject)) || !({ let _a1 = f.receiver; object_of__View(s, _a1, -1i64) })) {
            return false;
        }
        return match f.pc {
            10u32 => (crate::value::is_undefined(f.output) && (then || ((b == crate::realm::Builtin::PromiseResolve) && { let _a2 = f.input; object_of__View(s, _a2, 21i64) }))),
            11u32 => (then && crate::value::is_undefined(f.output)),
            12u32 => { let _a3 = f.output; object_of__View(s, _a3, 0i64) },
            13u32 => (!(then) && { let _a4 = f.output; object_of__View(s, _a4, -1i64) }),
            _ => false,
        };
    }
    if (((b == crate::realm::Builtin::PromiseThen) && (f.pc <= 1u32)) && { let _a5 = f.output; capability_valid__View(s, _a5, c) }) {
        return true;
    }
    if !({ let _a6 = f.output; object_of__View(s, _a6, 21i64) }) {
        return false;
    }
    if ((((b == crate::realm::Builtin::PromiseAll) || (b == crate::realm::Builtin::PromiseRace)) || (b == crate::realm::Builtin::PromiseAny)) || (b == crate::realm::Builtin::PromiseAllSettled)) {
        return (((f.pc >= 1u32) && (f.pc <= 7u32)) && { let _a7 = f.receiver; object_of__View(s, _a7, 0i64) });
    }
    return ((f.pc <= 1u32) && (((((b == crate::realm::Builtin::Promise) || (b == crate::realm::Builtin::PromiseTry)) || (b == crate::realm::Builtin::PromiseThen)) || (b == crate::realm::Builtin::PromiseFinally)) || (b == crate::realm::Builtin::PromiseResolve)));
}

pub fn capability_valid__View(s: &View<'_>, mut box_: crate::value::Value, c: &mut Control) -> bool {
    if !(object_of__View(s, box_, 0i64)) {
        return false;
    }
    let mut pair: crate::source_vm::Node = s.nodes[(crate::value::id(box_)) as usize];
    return ({ let _a0 = pair.value; promise_callback__View(s, _a0, c) } && { let _a1 = pair.namespace_value; promise_callback__View(s, _a1, c) });
}

pub fn promise_callback__View(s: &View<'_>, mut v: crate::value::Value, c: &mut Control) -> bool {
    if !(object_of__View(s, v, -1i64)) {
        return false;
    }
    let mut row: u32 = crate::value::id(v);
    loop {
        let mut n: crate::source_vm::Node = s.nodes[(row) as usize];
        if ((n.kind != 24i8) && (n.kind != 25i8)) {
            return ((n.kind == 2i8) || (n.kind == 4i8));
        }
        if !(poll(c, 1i64)) {
            return false;
        }
        row = crate::value::id(n.value);
    }
}

pub fn link_or_none__View(s: &View<'_>, r: u32, kind: i64) -> bool {
    return ((r == crate::value::no_row()) || cont_is__View(s, r, kind));
}



pub fn interned(s: &crate::source_vm::Heap) -> i64 {
    let mut n: i64 = 0i64;
    for &e in (s.keys)[..].iter() {
        if (e.row != crate::value::no_row()) {
            n = (n).wrapping_add(1i64);
        }
    }
    return n;
}

pub fn same_bits(mut a: crate::source_vm::Limits, mut b: crate::source_vm::Limits) -> bool {
    let mut x: bbp_rt::ArenaVec<crate::source_vm::Limits> = bbp_rt::ArenaVec::from_slice(&[a]);
    let mut y: bbp_rt::ArenaVec<crate::source_vm::Limits> = bbp_rt::ArenaVec::from_slice(&[b]);
    return (&(bbp_rt::bytes_of(&(x)[..]))[..] == &(bbp_rt::bytes_of(&(y)[..]))[..]);
}

pub fn state(h: &Header, identity: i64, heap: &mut crate::source_vm::Heap, keep_bindings: bool) {
    crate::source_vm::clear_indexes(heap, keep_bindings);
    heap.buffer_end = h.buffer_end;
    heap.identity = identity;
    heap.limits = h.limits;
    heap.work = h.work;
    heap.global = h.global;
    heap.call_method = h.call_method;
    heap.registry = h.registry;
    heap.random = h.random;
    heap.fault = crate::source_vm::Fault::None;
    heap.boot_count = h.boot;
    heap.initializer_count = h.initializers;
    heap.producer_count = h.producers;
    heap.property_rows = h.property_rows;
}

pub fn storage_fits(n: &crate::source_vm::Node, extras: &[crate::source_vm::NodeExtra], id: i64, lengths: &[i64]) -> bool {
    if ((crate::source_vm::bitmap_array(n) || !(crate::source_vm::valid_storage(n, extras, id))) || !(crate::source_vm::valid_flags(n))) {
        return false;
    }
    let mut parent: crate::value::Value = crate::source_vm::proto(n, extras);
    let mut meta: crate::value::Value = crate::source_vm::metadata(n, extras);
    if (((crate::value::is_object(parent) && (((crate::value::id(parent)) as i64) >= lengths[(6i64) as usize])) || (crate::value::is_object(meta) && (((crate::value::id(meta)) as i64) >= lengths[(6i64) as usize]))) || (crate::value::is_symbol(meta) && ((crate::source_vm::symbol_node(meta) < 0i64) || (crate::source_vm::symbol_node(meta) >= lengths[(6i64) as usize])))) {
        return false;
    }
    let mut capacity: i64 = ((crate::source_vm::key_capacity(n, extras)) as i64);
    if shaped(n) {
        return ((((crate::source_vm::shape_id(n) == 0u32) || (((crate::source_vm::shape_id(n)) as i64) < lengths[(17i64) as usize])) && (((crate::source_vm::key_count(n)) as i64) <= (capacity).wrapping_add(crate::source_vm::inline_slots__cref_Node(n)))) && range(((n.keys) as i64), capacity, lengths[(7i64) as usize]));
    }
    if record_run(n) {
        return ((((crate::source_vm::key_count(n)) as i64) <= capacity) && range(((n.keys) as i64), capacity, lengths[(8i64) as usize]));
    }
    return ((crate::source_vm::key_count(n) == 0u32) && (capacity == 0i64));
}
