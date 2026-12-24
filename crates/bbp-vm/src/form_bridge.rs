// Emitted from crates/big-boy-pants-js/src/form_bridge.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum Error {
    None,
    Malformed,
    Nodes,
    Depth,
    Bytes,
    Work,
    Cancelled,
    Unsupported,
    Heap,
}
unsafe impl bbp_rt::Pod for Error {}
impl bbp_rt::GooseDisplay for Error {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            Error::None => b"Error.None",
            Error::Malformed => b"Error.Malformed",
            Error::Nodes => b"Error.Nodes",
            Error::Depth => b"Error.Depth",
            Error::Bytes => b"Error.Bytes",
            Error::Work => b"Error.Work",
            Error::Cancelled => b"Error.Cancelled",
            Error::Unsupported => b"Error.Unsupported",
            Error::Heap => b"Error.Heap",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Form {
    pub tag: i64,
    pub number: f64,
    pub start: i64,
    pub count: i64,
    pub ns_start: i64,
    pub ns_count: i64,
    pub metadata: i64,
    pub origin: i64,
    pub source: i64,
    pub span_start: i64,
    pub span_end: i64,
}
unsafe impl bbp_rt::Pod for Form {}
impl Default for Form {
    fn default() -> Self {
        Self {
            tag: ((form_tag__Nil) as i64),
            number: 0.0f64,
            start: 0i64,
            count: 0i64,
            ns_start: 0i64,
            ns_count: (((-(1i64))) as i64),
            metadata: (((-(1i64))) as i64),
            origin: (((-(1i64))) as i64),
            source: (((-(1i64))) as i64),
            span_start: 0i64,
            span_end: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Omitted {
    pub nodes: i64,
    pub children: i64,
    pub units: i64,
    pub strings: i64,
    pub names: i64,
    pub depth: i64,
}
unsafe impl bbp_rt::Pod for Omitted {}
impl Default for Omitted {
    fn default() -> Self {
        Self {
            nodes: 0i64,
            children: 0i64,
            units: 0i64,
            strings: 0i64,
            names: 0i64,
            depth: 0i64,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Graph {
    pub nodes: bbp_rt::ArenaVec<Form>,
    pub children: bbp_rt::ArenaVec<i64>,
    pub units: bbp_rt::ArenaVec<u16>,
    pub sources: bbp_rt::ArenaVec<crate::source_vm::SourceRange>,
    pub bytes: bbp_rt::ArenaVec<u8>,
    pub roots: bbp_rt::ArenaVec<i64>,
    pub omitted: Omitted,
}
impl Default for Graph {
    fn default() -> Self {
        Self {
            nodes: bbp_rt::ArenaVec::new(),
            children: bbp_rt::ArenaVec::new(),
            units: bbp_rt::ArenaVec::new(),
            sources: bbp_rt::ArenaVec::new(),
            bytes: bbp_rt::ArenaVec::new(),
            roots: bbp_rt::ArenaVec::new(),
            omitted: Omitted { nodes: 0i64, children: 0i64, units: 0i64, strings: 0i64, names: 0i64, depth: 0i64, },
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Control {
    pub nodes: i64,
    pub depth: i64,
    pub bytes: i64,
    pub work: i64,
    pub cancel_after: i64,
    pub visits: i64,
    pub error: Error,
    pub cancelled: bool,
    pub cells: bool,
    pub spans: bool,
    pub reserved: i64,
}
unsafe impl bbp_rt::Pod for Control {}
impl Default for Control {
    fn default() -> Self {
        Self {
            nodes: 100000i64,
            depth: 128i64,
            bytes: 16777216i64,
            work: 10000000i64,
            cancel_after: (((-(1i64))) as i64),
            visits: 0i64,
            error: Error::None,
            cancelled: false,
            cells: false,
            spans: true,
            reserved: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Edge {
    pub value: crate::value::Value,
    pub parent: i64,
    pub field: i64,
}
unsafe impl bbp_rt::Pod for Edge {}
impl Default for Edge {
    fn default() -> Self {
        Self {
            value: crate::value::Value::default(),
            parent: 0i64,
            field: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Retain {
    pub value: crate::value::Value,
    pub depth: i64,
    pub argument: bool,
}
unsafe impl bbp_rt::Pod for Retain {}
impl Default for Retain {
    fn default() -> Self {
        Self {
            value: crate::value::Value::default(),
            depth: 0i64,
            argument: false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Walk {
    pub id: i64,
    pub edge: i64,
}
unsafe impl bbp_rt::Pod for Walk {}
impl Default for Walk {
    fn default() -> Self {
        Self {
            id: 0i64,
            edge: (((-(1i64))) as i64),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Merging {
    pub kids: bbp_rt::ArenaVec<i64>,
    pub start: bbp_rt::ArenaVec<i64>,
    pub count: bbp_rt::ArenaVec<i64>,
    pub class: bbp_rt::ArenaVec<u64>,
    pub known: bbp_rt::ArenaVec<bool>,
}
impl Default for Merging {
    fn default() -> Self {
        Self {
            kids: bbp_rt::ArenaVec::new(),
            start: bbp_rt::ArenaVec::new(),
            count: bbp_rt::ArenaVec::new(),
            class: bbp_rt::ArenaVec::new(),
            known: bbp_rt::ArenaVec::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Keyed {
    pub class: u64,
    pub index: i64,
}
unsafe impl bbp_rt::Pod for Keyed {}
impl Default for Keyed {
    fn default() -> Self {
        Self {
            class: 0u64,
            index: 0i64,
        }
    }
}

pub const form_tag__Nil: i64 = 0i64;
pub const form_tag__Boolean: i64 = 1i64;
pub const form_tag__Number: i64 = 2i64;
pub const form_tag__String: i64 = 3i64;
pub const form_tag__Symbol: i64 = 4i64;
pub const form_tag__Keyword: i64 = 5i64;
pub const form_tag__List: i64 = 6i64;
pub const form_tag__Vector: i64 = 7i64;
pub const form_tag__Map: i64 = 8i64;
pub const form_tag__Set: i64 = 9i64;
pub const form_tag__Cell: i64 = 10i64;
pub const form_tag__Literal: i64 = 11i64;
pub const literal_tag__Regex: i64 = 0i64;
pub const literal_tag__Instant: i64 = 1i64;

pub fn decode(owner: &mut Graph, bytes: &[u8], c: &mut Control) -> bool {
    let out: &mut Graph = graph_ref(owner);
    let mut extended: bool = (((((bytes).len() as i64) >= 56i64) && (&(&(bytes)[..(4i64) as usize])[..] == &(b"GFB2" as &[u8])[..])) && (word(bytes, 4i64) == 3i64));
    let mut o: Omitted = Omitted { nodes: 0i64, children: 0i64, units: 0i64, strings: 0i64, names: 0i64, depth: 0i64, };
    let mut header: i64 = if extended {
        56i64
    } else { 32i64 };
    if extended {
        o = Omitted { nodes: word(bytes, 32i64), children: word(bytes, 36i64), units: word(bytes, 40i64), strings: word(bytes, 44i64), names: word(bytes, 48i64), depth: word(bytes, 52i64), };
    }
    let mut whole: i64 = (((((((bytes).len() as i64)).wrapping_sub(header)).wrapping_add(32i64)).wrapping_add((o.nodes).wrapping_mul(48i64))).wrapping_add((o.children).wrapping_mul(4i64))).wrapping_add((o.units).wrapping_mul(2i64));
    if (whole > c.bytes) {
        return { let _a0 = Error::Bytes; reject(c, _a0) };
    }
    if !(poll(c, whole)) {
        return false;
    }
    if (((((bytes).len() as i64) < 32i64) || (&(&(bytes)[..(4i64) as usize])[..] != &(b"GFB2" as &[u8])[..])) || ((word(bytes, 4i64) != 2i64) && !(extended))) {
        return { let _a1 = Error::Malformed; reject(c, _a1) };
    }
    let mut nodes: i64 = word(bytes, 8i64);
    let mut children: i64 = word(bytes, 12i64);
    let mut units: i64 = word(bytes, 16i64);
    let mut sources: i64 = word(bytes, 20i64);
    let mut text: i64 = word(bytes, 24i64);
    let mut roots: i64 = word(bytes, 28i64);
    if (extended && !(omission_ok(o, nodes, &*(c)))) {
        return { let _a2 = Error::Malformed; reject(c, _a2) };
    }
    if ((nodes).wrapping_add(o.nodes) > c.nodes) {
        return { let _a3 = Error::Nodes; reject(c, _a3) };
    }
    if (((((((header).wrapping_add((nodes).wrapping_mul(48i64))).wrapping_add((children).wrapping_mul(4i64))).wrapping_add((units).wrapping_mul(2i64))).wrapping_add((sources).wrapping_mul(12i64))).wrapping_add(text)).wrapping_add((roots).wrapping_mul(4i64)) != ((bytes).len() as i64)) {
        return { let _a4 = Error::Malformed; reject(c, _a4) };
    }
    let mut g: Graph = Graph { nodes: bbp_rt::ArenaVec::new(), children: bbp_rt::ArenaVec::new(), units: bbp_rt::ArenaVec::new(), sources: bbp_rt::ArenaVec::new(), bytes: bbp_rt::ArenaVec::new(), roots: bbp_rt::ArenaVec::new(), omitted: o, };
    let mut at: i64 = header;
    for i in 0i64..(nodes) {
        if !(poll(c, 1i64)) {
            return false;
        }
        let (mut number, mut ok) = { let _a5 = (at).wrapping_add(4i64); crate::gs_std_binary::read_f64le(bytes, _a5) };
        bbp_rt::goose_assert(ok, 263);
        { let _pv6 = Form { tag: word(bytes, at), number: number, start: { let _a7 = (at).wrapping_add(12i64); signed(bytes, _a7) }, count: { let _a8 = (at).wrapping_add(16i64); signed(bytes, _a8) }, ns_start: { let _a9 = (at).wrapping_add(20i64); signed(bytes, _a9) }, ns_count: { let _a10 = (at).wrapping_add(24i64); signed(bytes, _a10) }, metadata: { let _a11 = (at).wrapping_add(28i64); signed(bytes, _a11) }, origin: { let _a12 = (at).wrapping_add(32i64); signed(bytes, _a12) }, source: { let _a13 = (at).wrapping_add(36i64); signed(bytes, _a13) }, span_start: { let _a14 = (at).wrapping_add(40i64); signed(bytes, _a14) }, span_end: { let _a15 = (at).wrapping_add(44i64); signed(bytes, _a15) }, }; (g.nodes).push(_pv6) };
        at = (at).wrapping_add(48i64);
    }
    for i in 0i64..(children) {
        if !(poll(c, 1i64)) {
            return false;
        }
        { let _pv16 = word(bytes, at); (g.children).push(_pv16) };
        at = (at).wrapping_add(4i64);
    }
    for i in 0i64..(units) {
        if !(poll(c, 1i64)) {
            return false;
        }
        let (mut u, mut ok) = crate::gs_std_binary::read_u16le(bytes, at);
        bbp_rt::goose_assert(ok, 267);
        (g.units).push(u);
        at = (at).wrapping_add(2i64);
    }
    for i in 0i64..(sources) {
        if !(poll(c, 1i64)) {
            return false;
        }
        { let _pv17 = crate::source_vm::SourceRange { start: (({ let _a18 = (at).wrapping_add(4i64); word(bytes, _a18) }) as u32), count: (({ let _a19 = (at).wrapping_add(8i64); word(bytes, _a19) }) as u32), identity: signed(bytes, at), }; (g.sources).push(_pv17) };
        at = (at).wrapping_add(12i64);
    }
    for i in 0i64..(text) {
        if !(poll(c, 1i64)) {
            return false;
        }
        { let _pv20 = bytes[(at) as usize]; (g.bytes).push(_pv20) };
        at = (at).wrapping_add(1i64);
    }
    for i in 0i64..(roots) {
        if !(poll(c, 1i64)) {
            return false;
        }
        { let _pv21 = word(bytes, at); (g.roots).push(_pv21) };
        at = (at).wrapping_add(4i64);
    }
    if !({ let _a22 = ((o.nodes).wrapping_add(o.children)).wrapping_add(o.units); poll(c, _a22) }) {
        return false;
    }
    if !(validate(&g, c)) {
        return false;
    }
    append_graph(out, &g);
    return true;
}

#[inline(always)]
pub fn graph_ref(g: &mut Graph) -> &mut Graph {
    return g;
}

pub fn word(bytes: &[u8], at: i64) -> i64 {
    let (mut n, mut ok) = crate::gs_std_binary::read_u32le(bytes, at);
    bbp_rt::goose_assert(ok, 238);
    return ((n) as i64);
}

pub fn reject(c: &mut Control, mut error: Error) -> bool {
    if (c.error == Error::None) {
        c.error = error;
    }
    return false;
}

pub fn poll(c: &mut Control, count: i64) -> bool {
    if (c.error != Error::None) {
        return false;
    }
    if c.cancelled {
        c.error = Error::Cancelled;
        return false;
    }
    if ((count < 0i64) || (count > (c.work).wrapping_sub(c.visits))) {
        c.error = Error::Work;
        return false;
    }
    if ((c.cancel_after >= 0i64) && (count > (c.cancel_after).wrapping_sub(c.visits))) {
        c.error = Error::Cancelled;
        return false;
    }
    c.visits = (c.visits).wrapping_add(count);
    return true;
}

pub fn omission_ok(mut o: Omitted, nodes: i64, c: &Control) -> bool {
    return (((((((((((!(c.cells) && (o.nodes > 0i64)) && (o.children >= 0i64)) && (o.children <= o.nodes)) && (o.units >= 0i64)) && (o.strings >= 0i64)) && (o.strings <= (2i64).wrapping_mul(o.nodes))) && (o.names >= 0i64)) && (o.names <= o.units)) && ((o.units == 0i64) || (o.strings > 0i64))) && (o.depth >= 2i64)) && (o.depth <= (nodes).wrapping_add(o.nodes)));
}

pub fn signed(bytes: &[u8], at: i64) -> i64 {
    let mut n: i64 = word(bytes, at);
    return if (n >= 2147483648i64) {
        (n).wrapping_sub(4294967296i64)
    } else { n };
}

pub fn validate(g: &Graph, c: &mut Control) -> bool {
    let mut sets: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    return validate_graph(g, c, &mut sets, false);
}

pub fn validate_graph(owner: &Graph, c: &mut Control, sets: &mut bbp_rt::ArenaVec<i64>, record: bool) -> bool {
    let g: &Graph = graph_view(owner);
    let mut o: Omitted = g.omitted;
    if ((o.nodes != 0i64) && !({ let _a0 = ((g.nodes).len() as i64); omission_ok(o, _a0, &*(c)) })) {
        return { let _a1 = Error::Malformed; reject(c, _a1) };
    }
    if ((((g.nodes).len() as i64)).wrapping_add(o.nodes) > c.nodes) {
        return { let _a2 = Error::Nodes; reject(c, _a2) };
    }
    if (footprint(g) > c.bytes) {
        return { let _a3 = Error::Bytes; reject(c, _a3) };
    }
    let mut states: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let mut heights: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    if !({ let _a4 = ((((((((((g.nodes).len() as i64)).wrapping_add(o.nodes)).wrapping_add(((g.children).len() as i64))).wrapping_add(o.children)).wrapping_add(((g.units).len() as i64))).wrapping_add(o.units)).wrapping_add(((g.sources).len() as i64))).wrapping_add(((g.bytes).len() as i64))).wrapping_add(((g.roots).len() as i64)); poll(c, _a4) }) {
        return false;
    }
    { let _rn5 = (((g.nodes).len() as i64)) as usize; let _rv6 = 0i64; (states).resize_with_val(_rn5, _rv6) };
    { let _rn7 = (((g.nodes).len() as i64)) as usize; let _rv8 = 0i64; (heights).resize_with_val(_rn7, _rv8) };
    for &s in (g.sources)[..].iter() {
        if !(crate::source_vm::source_row_ok(s, ((g.bytes).len() as i64))) {
            return { let _a9 = Error::Malformed; reject(c, _a9) };
        }
        if crate::source_vm::has_text(s) {
            if !({ let _a10 = ((s.count) as i64); poll(c, _a10) }) {
                return false;
            }
            if !(crate::snapshot::utf8(&(g.bytes)[(s.start) as usize..((s.start).wrapping_add(s.count)) as usize])) {
                return { let _a11 = Error::Malformed; reject(c, _a11) };
            }
        }
    }
    for &id in (g.roots)[..].iter() {
        if ((id < 0i64) || (id >= ((g.nodes).len() as i64))) {
            return { let _a12 = Error::Malformed; reject(c, _a12) };
        }
    }
    for &n in (g.nodes)[..].iter() {
        if !(poll(c, 1i64)) {
            return false;
        }
        if ((n.tag == 10i64) && ((((((!(c.cells) || (n.number < 0.0f64)) || (n.number > 2147483647.0f64)) || (n.number != ((((n.number) as i64)) as f64))) || (n.count < 0i64)) || (n.count > 2i64)) || (n.metadata >= 0i64))) {
            return { let _a13 = Error::Unsupported; reject(c, _a13) };
        }
        if ((n.tag == 11i64) && ((c.cells || (payload_tag(n.number) < 0i64)) || (n.metadata >= 0i64))) {
            return { let _a14 = Error::Unsupported; reject(c, _a14) };
        }
        if ((n.tag == 11i64) && ((n.count != 1i64) || !(range(n.start, n.count, ((g.children).len() as i64))))) {
            return { let _a15 = Error::Malformed; reject(c, _a15) };
        }
        if ((((((((n.tag < 0i64) || (n.tag > 11i64)) || (n.metadata < -1i64)) || (n.metadata >= ((g.nodes).len() as i64))) || (n.source < -1i64)) || (n.source >= ((g.sources).len() as i64))) || (n.origin < -1i64)) || (n.origin > 2147483647i64)) {
            return { let _a16 = Error::Malformed; reject(c, _a16) };
        }
        if ((n.source >= 0i64) && !(range(n.span_start, (n.span_end).wrapping_sub(n.span_start), ((g.sources[(n.source) as usize].count) as i64)))) {
            return { let _a17 = Error::Malformed; reject(c, _a17) };
        }
        if ((n.source >= 0i64) && crate::source_vm::has_text(g.sources[(n.source) as usize])) {
            let mut s: crate::source_vm::SourceRange = g.sources[(n.source) as usize];
            let text: &[u8] = &(g.bytes)[(s.start) as usize..((s.start).wrapping_add(s.count)) as usize];
            if (!({ let _a18 = n.span_start; crate::program::boundary(text, _a18) }) || !({ let _a19 = n.span_end; crate::program::boundary(text, _a19) })) {
                return { let _a20 = Error::Malformed; reject(c, _a20) };
            }
        }
        if (((n.tag == 1i64) && (n.number != 0.0f64)) && (n.number != 1.0f64)) {
            return { let _a21 = Error::Malformed; reject(c, _a21) };
        }
        if (textual(n.tag) && !(range(n.start, n.count, ((g.units).len() as i64)))) {
            return { let _a22 = Error::Malformed; reject(c, _a22) };
        }
        if (named(n.tag) && ((n.ns_count < -1i64) || ((n.ns_count != -1i64) && !(range(n.ns_start, n.ns_count, ((g.units).len() as i64)))))) {
            return { let _a23 = Error::Malformed; reject(c, _a23) };
        }
        if named(n.tag) {
            if (n.ns_count >= 0i64) {
                if ((n.ns_count == 0i64) && (n.count == 0i64)) {
                    return { let _a24 = Error::Unsupported; reject(c, _a24) };
                }
                for i in 0i64..(n.ns_count) {
                    if !(poll(c, 1i64)) {
                        return false;
                    }
                    if (g.units[((n.ns_start).wrapping_add(i)) as usize] == 47u16) {
                        return { let _a25 = Error::Unsupported; reject(c, _a25) };
                    }
                }
            } else { { for i in 0i64..(n.count) {
                    if !(poll(c, 1i64)) {
                        return false;
                    }
                    if ((g.units[((n.start).wrapping_add(i)) as usize] == 47u16) && (n.count != 1i64)) {
                        return { let _a26 = Error::Unsupported; reject(c, _a26) };
                    }
                } } }
        }
        if ((n.metadata >= 0i64) && (g.nodes[(n.metadata) as usize].tag != 8i64)) {
            return { let _a27 = Error::Unsupported; reject(c, _a27) };
        }
        if (collection(n.tag) && (!(range(n.start, n.count, ((g.children).len() as i64))) || ((n.tag == 8i64) && (bbp_rt::euclid_mod(n.count, 2i64) != 0i64)))) {
            return { let _a28 = Error::Malformed; reject(c, _a28) };
        }
        if (((collection(n.tag) && (n.number != 0.0f64)) && !((((n.number == 1.0f64) && c.cells) && ((n.tag != 7i64) || (n.count == 2i64))))) && !((realm_empty(n) && c.cells))) {
            return { let _a29 = Error::Malformed; reject(c, _a29) };
        }
    }
    if !({ let _a30 = (o.nodes).wrapping_add(o.names); poll(c, _a30) }) {
        return false;
    }
    for &id in (g.children)[..].iter() {
        if ((id < 0i64) || (id >= ((g.nodes).len() as i64))) {
            return { let _a31 = Error::Malformed; reject(c, _a31) };
        }
    }
    for root in 0i64..(((g.nodes).len() as i64)) {
        if (bbp_rt::idx_nobc(&(states)[..], (root) as usize) == 2i64) {
            continue;
        }
        let mut stack: bbp_rt::ArenaVec<Walk> = bbp_rt::ArenaVec::from_slice(&[Walk { id: root, edge: -1i64, }]);
        while (((stack).len() as i64) > 0i64) {
            if !(poll(c, 1i64)) {
                return false;
            }
            let mut w: Walk = bbp_rt::idx_nobc(&(stack)[..], ((((stack).len() as i64)).wrapping_sub(1i64)) as usize);
            let mut n: Form = g.nodes[(w.id) as usize];
            { let _ix32 = (w.id) as usize; let _rhs33 = 1i64; states[_ix32] = _rhs33; }
            let mut edge_count: i64 = (if linked(n.tag) {
                n.count
            } else { 0i64 }).wrapping_add(if (n.metadata >= 0i64) {
                1i64
            } else { 0i64 });
            let mut next: i64 = (w.edge).wrapping_add(1i64);
            if (next < edge_count) {
                { let _ix34 = ((((stack).len() as i64)).wrapping_sub(1i64)) as usize; let _rhs35 = next; stack[_ix34].edge = _rhs35; }
                let mut child: i64 = if ((next == 0i64) && (n.metadata >= 0i64)) {
                    n.metadata
                } else { g.children[(((n.start).wrapping_add(next)).wrapping_sub(if (n.metadata >= 0i64) {
                        1i64
                    } else { 0i64 })) as usize] };
                if (states[(child) as usize] == 1i64) {
                    return { let _a36 = Error::Malformed; reject(c, _a36) };
                }
                if (bbp_rt::idx_nobc(&(states)[..], (child) as usize) == 0i64) {
                    if (((stack).len() as i64) >= c.depth) {
                        return { let _a37 = Error::Depth; reject(c, _a37) };
                    }
                    { let _pv38 = Walk { id: child, edge: -1i64, }; (stack).push(_pv38) };
                }
            } else {
                let mut height: i64 = 1i64;
                if (n.metadata >= 0i64) {
                    height = crate::gs_std_std::max__i64(height, (1i64).wrapping_add(heights[(n.metadata) as usize]));
                }
                if linked(n.tag) {
                    for i in 0i64..(n.count) {
                        if !(poll(c, 1i64)) {
                            return false;
                        }
                        height = crate::gs_std_std::max__i64(height, (1i64).wrapping_add(heights[(g.children[((n.start).wrapping_add(i)) as usize]) as usize]));
                    }
                }
                if (height > c.depth) {
                    return { let _a39 = Error::Depth; reject(c, _a39) };
                }
                if ((n.tag == 11i64) && (g.nodes[(g.children[(n.start) as usize]) as usize].tag != payload_tag(n.number))) {
                    return { let _a40 = Error::Malformed; reject(c, _a40) };
                }
                { let _ix41 = (w.id) as usize; let _rhs42 = height; heights[_ix41] = _rhs42; }
                { let _ix43 = (w.id) as usize; let _rhs44 = 2i64; states[_ix43] = _rhs44; }
                (stack).pop_nobc();
                if (record && ((n.tag == 8i64) || (n.tag == 9i64))) {
                    { let _pv45 = w.id; (sets).push(_pv45) };
                }
            }
        }
    }
    if !({ let _a46 = ((2i64).wrapping_mul(o.nodes)).wrapping_add(o.children); poll(c, _a46) }) {
        return false;
    }
    if (o.depth > c.depth) {
        return { let _a47 = Error::Depth; reject(c, _a47) };
    }
    return true;
}

#[inline(always)]
pub fn graph_view(g: &Graph) -> &Graph {
    return g;
}

pub fn footprint(owner: &Graph) -> i64 {
    let g: &Graph = graph_view(owner);
    let mut o: Omitted = g.omitted;
    return ((((((32i64).wrapping_add(((((g.nodes).len() as i64)).wrapping_add(o.nodes)).wrapping_mul(48i64))).wrapping_add(((((g.children).len() as i64)).wrapping_add(o.children)).wrapping_mul(4i64))).wrapping_add(((((g.units).len() as i64)).wrapping_add(o.units)).wrapping_mul(2i64))).wrapping_add((((g.sources).len() as i64)).wrapping_mul(12i64))).wrapping_add(((g.bytes).len() as i64))).wrapping_add((((g.roots).len() as i64)).wrapping_mul(4i64));
}

#[inline(always)]
pub fn payload_tag(descriptor: f64) -> i64 {
    return if (descriptor == 0.0f64) {
        3i64
    } else if (descriptor == 1.0f64) {
        2i64
    } else { -1i64 };
}

pub const fn range(start: i64, count: i64, len: i64) -> bool {
    return ((((start >= 0i64) && (count >= 0i64)) && (start <= len)) && (count <= (len).wrapping_sub(start)));
}

#[inline(always)]
pub const fn textual(tag: i64) -> bool {
    return ((tag >= 3i64) && (tag <= 5i64));
}

#[inline(always)]
pub const fn named(tag: i64) -> bool {
    return ((tag == 4i64) || (tag == 5i64));
}

#[inline(always)]
pub const fn collection(tag: i64) -> bool {
    return ((tag >= 6i64) && (tag <= 9i64));
}

pub fn realm_empty(mut n: Form) -> bool {
    return (((collection(n.tag) && (n.number == 2.0f64)) && (n.count == 0i64)) && (n.metadata < 0i64));
}

#[inline(always)]
pub const fn linked(tag: i64) -> bool {
    return (collection(tag) || (tag == 11i64));
}

pub fn append_graph(out: &mut Graph, g: &Graph) {
    bbp_rt::goose_assert((((((((((out.nodes).len() as i64) == 0i64) && (((out.children).len() as i64) == 0i64)) && (((out.units).len() as i64) == 0i64)) && (((out.sources).len() as i64) == 0i64)) && (((out.bytes).len() as i64) == 0i64)) && (((out.roots).len() as i64) == 0i64)) && (out.omitted.nodes == 0i64)), 241);
    (out.nodes).append_slice(&(&(g.nodes)[..])[..]);
    (out.children).append_slice(&(&(g.children)[..])[..]);
    (out.units).append_slice(&(&(g.units)[..])[..]);
    (out.sources).append_slice(&(&(g.sources)[..])[..]);
    (out.bytes).append_slice(&(&(g.bytes)[..])[..]);
    (out.roots).append_slice(&(&(g.roots)[..])[..]);
    out.omitted = g.omitted;
}

pub fn import_graph__ref_Heap_cref_Graph(heap: &mut crate::source_vm::Heap, g: &Graph, roots: &mut bbp_rt::ArenaVec<crate::value::Value>, c: &mut Control) -> bool {
    let mut none: [i64; 0] = [];
    return import_graph__ref_Heap_cref_Graph_2(heap, g, roots, c, &(none)[..]);
}

pub fn import_graph__ref_Heap_cref_Graph_2(heap: &mut crate::source_vm::Heap, g: &Graph, roots: &mut bbp_rt::ArenaVec<crate::value::Value>, c: &mut Control, programs: &[i64]) -> bool {
    let mut sets: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    if !({ let _a0 = !(c.cells); validate_graph(g, c, &mut sets, _a0) }) {
        return false;
    }
    let mut o: Omitted = g.omitted;
    let mut text: i64 = o.units;
    for (_i1, &n) in (g.nodes)[..].iter().enumerate() {
        let i: i64 = _i1 as i64;
        if textual(n.tag) {
            text = (text).wrapping_add(n.count);
        }
        if (named(n.tag) && (n.ns_count >= 0i64)) {
            text = (text).wrapping_add(n.ns_count);
        }
        if ((n.tag == 11i64) && !(crate::value::is_object(heap.global))) {
            return { let _a2 = Error::Unsupported; reject(c, _a2) };
        }
        if ((n.tag == 11i64) && (n.number == 0.0f64)) {
            if (((i >= ((programs).len() as i64)) || (bbp_rt::idx_nobc(&(programs)[..], (i) as usize) < 0i64)) || (bbp_rt::idx_nobc(&(programs)[..], (i) as usize) >= ((heap.code.patterns).len() as i64))) {
                return { let _a3 = Error::Unsupported; reject(c, _a3) };
            }
            text = (text).wrapping_add(g.nodes[(g.children[(n.start) as usize]) as usize].count);
        }
    }
    let mut nodes: i64 = (((g.nodes).len() as i64)).wrapping_add(o.nodes);
    let mut children: i64 = (((g.children).len() as i64)).wrapping_add(o.children);
    let mut work: i64 = (((((nodes).wrapping_add(children)).wrapping_add(crate::gs_std_std::max__i64((((g.units).len() as i64)).wrapping_add(o.units), text))).wrapping_add(((g.bytes).len() as i64))).wrapping_add(((g.sources).len() as i64))).wrapping_add(((g.roots).len() as i64));
    if !(poll(c, work)) {
        return false;
    }
    let mut m: Merging = Merging { kids: bbp_rt::ArenaVec::new(), start: bbp_rt::ArenaVec::new(), count: bbp_rt::ArenaVec::new(), class: bbp_rt::ArenaVec::new(), known: bbp_rt::ArenaVec::new(), };
    for &id in (sets)[..].iter() {
        if !(merge_keys(g, &mut m, id, c)) {
            return false;
        }
    }
    if ((((!(crate::source_vm::nodes_fit(&*(heap), nodes)) || !({ let _a4 = (children).wrapping_add(((m.kids).len() as i64)); crate::source_vm::values_fit(&*(heap), _a4) })) || !(crate::source_vm::units_fit(&*(heap), text))) || ((2i64).wrapping_mul(nodes) > (heap.limits.units).wrapping_sub((((heap.strings).len() as i64)).wrapping_sub(heap.image.strings)))) || (((g.bytes).len() as i64) > (c.bytes).wrapping_sub(((heap.source_bytes).len() as i64)))) {
        return { let _a5 = Error::Heap; reject(c, _a5) };
    }
    if !({ let _a6 = (work).wrapping_add(((m.kids).len() as i64)); crate::source_vm::charge(heap, _a6) }) {
        heap.fault = crate::source_vm::Fault::None;
        return { let _a7 = Error::Heap; reject(c, _a7) };
    }
    { let _a8 = o.nodes; let _a9 = o.children; let _a10 = o.units; let _a11 = o.strings; crate::source_vm::reserve_rows(heap, _a8, _a9, _a10, _a11) };
    c.reserved = (c.reserved).wrapping_add(o.nodes);
    let mut sources: i64 = ((heap.source_ranges).len() as i64);
    if ((((g.nodes).len() as i64) > (((crate::value::no_row()) as i64)).wrapping_sub(((heap.locations).len() as i64))) || (((g.sources).len() as i64) > (((crate::value::no_row()) as i64)).wrapping_sub(sources))) {
        return { let _a12 = Error::Malformed; reject(c, _a12) };
    }
    let mut bytes: i64 = crate::source_vm::add_source_bytes(heap, &(g.bytes)[..]);
    {
        let mut _fi13: usize = 0;
        while _fi13 < (g.sources).len() {
            let _cur14 = _fi13; _fi13 += 1;
            let s: crate::source_vm::SourceRange = (g.sources)[_cur14];
            { let _a15 = crate::source_vm::shifted_source(s, bytes); crate::source_vm::add_source_range(heap, _a15) };
        }
    }
    let mut base: i64 = { let _a16 = ((g.nodes).len() as i64); let _a17 = crate::source_vm::Node { kind: 11i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::add_nodes(heap, &[], _a16, _a17) };
    let mut links: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    for &id in (g.children)[..].iter() {
        { let _pv18 = imported_link(&*(heap), g, base, id, &*(c)); (links).push(_pv18) };
    }
    for &id in (m.kids)[..].iter() {
        { let _pv19 = imported_link(&*(heap), g, base, id, &*(c)); (links).push(_pv19) };
    }
    let mut children: i64 = { let _a20 = crate::value::js_undefined(); crate::source_vm::add_values(heap, &(links)[..], 0i64, _a20) };
    {
        let mut _fi21: usize = 0;
        while _fi21 < (g.nodes).len() {
            let _cur22 = _fi21; _fi21 += 1;
            let n: Form = (g.nodes)[_cur22];
            let i: i64 = _cur22 as i64;
            let mut node: crate::source_vm::Node = crate::source_vm::Node { kind: 11i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), };
            let mut location: u32 = crate::value::no_row();
            if (n.source >= 0i64) {
                location = { let _a23 = crate::source_vm::Location { source: (((sources).wrapping_add(n.source)) as u32), start: ((n.span_start) as u32), end: ((n.span_end) as u32), }; crate::source_vm::add_location(heap, _a23) };
            }
            let mut meta: crate::value::Value = if (n.metadata >= 0i64) {
                { let _a24 = n.metadata; imported_link(&*(heap), g, base, _a24, &*(c)) }
            } else { crate::value::js_undefined() };
            if collection(n.tag) {
                node.kind = ((heap_kind(n.tag)) as i8);
                node.start = (((children).wrapping_add(n.start)) as u32);
                node.count = ((n.count) as u32);
                if ((((m.start).len() as i64) > 0i64) && (m.start[(i) as usize] >= 0i64)) {
                    node.start = ((((children).wrapping_add(((g.children).len() as i64))).wrapping_add(m.start[(i) as usize])) as u32);
                    node.count = ((m.count[(i) as usize]) as u32);
                }
                if ((c.cells && (n.number == 1.0f64)) && (n.tag == 6i64)) {
                    node.kind = 12i8;
                    node.length = 1u32;
                } else if ((c.cells && (n.number == 1.0f64)) && (n.tag == 7i64)) {
                    node.length = 1u32;
                } else if ((c.cells && (n.number == 1.0f64)) || (!(c.cells) && (decoded_hash_ordered(n) || ((n.tag == 9i64) && (node.count > 8u32))))) {
                    node.length = 1u32;
                }
            } else if (n.tag == 10i64) {
                node = crate::source_vm::Node { kind: 18i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: ((n.number) as u32), length: ((n.count) as u32), start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), };
            } else if ((n.tag == 11i64) && (n.number == 1.0f64)) {
                node.kind = 36i8;
                node.value = crate::value::number(instant_time(g, n));
                node.namespace_value = node.value;
                node = crate::source_vm::with_parent(node, crate::source_vm::object_link(crate::realm::date_prototype_row()));
            } else if (n.tag == 11i64) {
                let mut p: Form = g.nodes[(g.children[(n.start) as usize]) as usize];
                let payload: &[u16] = &(g.units)[(p.start) as usize..((p.start).wrapping_add(p.count)) as usize];
                let mut shared: bool = !(crate::regexp_object::stateful_pattern(&heap.code.patterns[(programs[(i) as usize]) as usize]));
                node.kind = 34i8;
                node.function = ((bbp_rt::idx_nobc(&(programs)[..], (i) as usize)) as u32);
                node.small = 1u8;
                node.value = crate::source_vm::import_text(heap, &(payload)[(payload_split(payload)) as usize..]);
                node.shape_or_count = crate::source_vm::shape_id({ let _a25 = crate::realm::regexp_template_row(); crate::source_vm::node(&*(heap), _a25) });
                node = crate::source_vm::with_parent(node, crate::source_vm::object_link(crate::realm::regexp_prototype_row()));
                node.namespace_value = crate::value::number(0.0f64);
                crate::source_vm::set_flag(&mut node, 2u8, shared);
                crate::source_vm::set_flag(&mut node, 4u8, shared);
            } else if named(n.tag) {
                node.kind = ((heap_kind(n.tag)) as i8);
                node.value = crate::source_vm::import_text(heap, &(g.units)[(n.start) as usize..((n.start).wrapping_add(n.count)) as usize]);
                if (n.ns_count >= 0i64) {
                    node.namespace_value = crate::source_vm::import_text(heap, &(g.units)[(n.ns_start) as usize..((n.ns_start).wrapping_add(n.ns_count)) as usize]);
                }
            } else {
                node.value = if (n.tag == 0i64) {
                    crate::source_vm::nil()
                } else if (n.tag == 1i64) {
                    crate::value::boolean((n.number != 0.0f64))
                } else if (n.tag == 2i64) {
                    crate::value::number(n.number)
                } else { crate::source_vm::import_text(heap, &(g.units)[(n.start) as usize..((n.start).wrapping_add(n.count)) as usize]) };
            }
            if (node.kind != 18i8) {
                node = crate::source_vm::sourced(node, n.origin, location);
            }
            { let _a26 = (base).wrapping_add(i); crate::source_vm::set_node(heap, _a26, node) };
            if ((n.metadata >= 0i64) && (node.kind != 18i8)) {
                { let _a27 = (base).wrapping_add(i); let _a28 = crate::source_vm::compact_link(meta); crate::source_vm::set_metadata(heap, _a27, _a28) };
            }
        }
    }
    for &id in (g.roots)[..].iter() {
        { let _pv29 = imported_link(&*(heap), g, base, id, &*(c)); (roots).push(_pv29) };
    }
    return true;
}

pub fn merge_keys(g: &Graph, m: &mut Merging, id: i64, c: &mut Control) -> bool {
    let mut stride: i64 = if (g.nodes[(id) as usize].tag == 8i64) {
        2i64
    } else { 1i64 };
    let mut entries: i64 = (g.nodes[(id) as usize].count / stride);
    if (entries < 2i64) {
        return true;
    }
    let mut keys: bbp_rt::ArenaVec<Keyed> = bbp_rt::ArenaVec::new();
    for i in 0i64..(entries) {
        { let _pv0 = Keyed { class: { let _a1 = { let _a2 = (i).wrapping_mul(stride); run_child(g, &*(m), id, _a2) }; key_class(g, m, _a1) }, index: i, }; (keys).push(_pv0) };
    }
    crate::gs_std_std::sort__Keyed(&mut (keys)[..]);
    let mut first: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let mut merged: i64 = 0i64;
    let mut at: i64 = 0i64;
    while (at < entries) {
        let mut end: i64 = (at).wrapping_add(1i64);
        while ((end < entries) && (keys[(end) as usize].class == keys[(at) as usize].class)) {
            end = (end).wrapping_add(1i64);
        }
        if ((end).wrapping_sub(at) > 1i64) {
            if (((first).len() as i64) == 0i64) {
                for i in 0i64..(entries) {
                    (first).push(i);
                }
            }
            for j in ((at).wrapping_add(1i64))..(end) {
                for k in (at)..(j) {
                    let mut a: i64 = keys[(k) as usize].index;
                    let mut b: i64 = keys[(j) as usize].index;
                    if (first[(a) as usize] != a) {
                        continue;
                    }
                    let mut same: bool = { let _a3 = { let _a4 = (a).wrapping_mul(stride); run_child(g, &*(m), id, _a4) }; let _a5 = { let _a6 = (b).wrapping_mul(stride); run_child(g, &*(m), id, _a6) }; graph_equal(g, m, _a3, _a5, c) };
                    if (c.error != Error::None) {
                        return false;
                    }
                    if same {
                        first[(b) as usize] = a;
                        merged = (merged).wrapping_add(1i64);
                        break;
                    }
                }
            }
        }
        at = end;
    }
    if (merged == 0i64) {
        return true;
    }
    let mut last: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    (last).resize_with_val((entries) as usize, -1i64);
    for i in 0i64..(entries) {
        { let _ix7 = (first[(i) as usize]) as usize; let _rhs8 = i; last[_ix7] = _rhs8; }
    }
    if (((m.start).len() as i64) == 0i64) {
        { let _rn9 = (((g.nodes).len() as i64)) as usize; let _rv10 = -1i64; (m.start).resize_with_val(_rn9, _rv10) };
        { let _rn11 = (((g.nodes).len() as i64)) as usize; let _rv12 = 0i64; (m.count).resize_with_val(_rn11, _rv12) };
    }
    let mut start: i64 = ((m.kids).len() as i64);
    for i in 0i64..(entries) {
        if (first[(i) as usize] != i) {
            continue;
        }
        { let _pv13 = { let _a14 = (i).wrapping_mul(stride); run_child(g, &*(m), id, _a14) }; (m.kids).push(_pv13) };
        if (stride == 2i64) {
            { let _pv15 = { let _a16 = ((bbp_rt::idx_nobc(&(last)[..], (i) as usize)).wrapping_mul(2i64)).wrapping_add(1i64); run_child(g, &*(m), id, _a16) }; (m.kids).push(_pv15) };
        }
    }
    m.start[(id) as usize] = start;
    { let _ix17 = (id) as usize; let _rhs18 = (((m.kids).len() as i64)).wrapping_sub(start); m.count[_ix17] = _rhs18; }
    return true;
}

pub fn run_child(g: &Graph, m: &Merging, id: i64, i: i64) -> i64 {
    return if ((((m.start).len() as i64) > 0i64) && (m.start[(id) as usize] >= 0i64)) {
        m.kids[((m.start[(id) as usize]).wrapping_add(i)) as usize]
    } else { g.children[((g.nodes[(id) as usize].start).wrapping_add(i)) as usize] };
}

pub fn key_class(g: &Graph, m: &mut Merging, id: i64) -> u64 {
    let mut n: Form = g.nodes[(id) as usize];
    if (n.tag == 0i64) {
        return 1u64;
    }
    if (n.tag == 1i64) {
        return if (n.number != 0.0f64) {
            2u64
        } else { 3u64 };
    }
    if (n.tag == 2i64) {
        let mut h: u64 = ((crate::source_vm::number_hash(n.number)) as u64);
        return (17179869184u64 | h);
    }
    if ((n.tag == 11i64) && (n.number == 1.0f64)) {
        let mut h: u64 = ((crate::source_vm::number_hash(instant_time(g, n))) as u64);
        return (51539607552u64 | h);
    }
    if (n.tag == 3i64) {
        return (21474836480u64 | units_hash(&(g.units)[(n.start) as usize..((n.start).wrapping_add(n.count)) as usize]));
    }
    if named(n.tag) {
        let mut space: u64 = if (n.ns_count < 0i64) {
            4294967295u64
        } else { units_hash(&(g.units)[(n.ns_start) as usize..((n.ns_start).wrapping_add(n.ns_count)) as usize]) };
        let mut kind: u64 = if (n.tag == 4i64) {
            6u64
        } else { 7u64 };
        return ((kind).wrapping_shl((32i64) as u32) | (((units_hash(&(g.units)[(n.start) as usize..((n.start).wrapping_add(n.count)) as usize])).wrapping_mul(31u64)).wrapping_add(space) & 4294967295u64));
    }
    if !(collection(n.tag)) {
        return 34359738368u64;
    }
    if (((m.known).len() as i64) == 0i64) {
        { let _rn0 = (((g.nodes).len() as i64)) as usize; let _rv1 = false; (m.known).resize_with_val(_rn0, _rv1) };
        { let _rn2 = (((g.nodes).len() as i64)) as usize; let _rv3 = 0u64; (m.class).resize_with_val(_rn2, _rv3) };
    }
    if m.known[(id) as usize] {
        return m.class[(id) as usize];
    }
    let mut count: i64 = run_count(g, &*(m), id);
    let mut h: u64 = 0u64;
    if ((n.tag == 6i64) || (n.tag == 7i64)) {
        h = 38654705664u64;
        for i in 0i64..(count) {
            h = ((h).wrapping_mul(1000003u64)).wrapping_add({ let _a4 = run_child(g, &*(m), id, i); key_class(g, m, _a4) });
        }
    } else if (n.tag == 8i64) {
        h = 42949672960u64;
        let mut i: i64 = 0i64;
        while ((i).wrapping_add(1i64) < count) {
            h = (h).wrapping_add((({ let _a5 = run_child(g, &*(m), id, i); key_class(g, m, _a5) }).wrapping_mul(31u64)).wrapping_add({ let _a6 = { let _a7 = (i).wrapping_add(1i64); run_child(g, &*(m), id, _a7) }; key_class(g, m, _a6) }));
            i = (i).wrapping_add(2i64);
        }
    } else {
        h = 47244640256u64;
        for i in 0i64..(count) {
            h = (h).wrapping_add({ let _a8 = run_child(g, &*(m), id, i); key_class(g, m, _a8) });
        }
    }
    m.known[(id) as usize] = true;
    m.class[(id) as usize] = h;
    return h;
}

pub fn instant_time(g: &Graph, mut n: Form) -> f64 {
    return crate::date::time_clip(g.nodes[(g.children[(n.start) as usize]) as usize].number);
}

pub fn units_hash(units: &[u16]) -> u64 {
    let mut h: u64 = 0u64;
    for &u in (units)[..].iter() {
        h = (((h).wrapping_mul(31u64)).wrapping_add(((u) as u64)) & 4294967295u64);
    }
    return h;
}

pub fn run_count(g: &Graph, m: &Merging, id: i64) -> i64 {
    return if ((((m.start).len() as i64) > 0i64) && (m.start[(id) as usize] >= 0i64)) {
        m.count[(id) as usize]
    } else { g.nodes[(id) as usize].count };
}

pub fn graph_equal(g: &Graph, m: &mut Merging, a: i64, b: i64, c: &mut Control) -> bool {
    if !(poll(c, 1i64)) {
        return false;
    }
    if (a == b) {
        return true;
    }
    let mut x: Form = g.nodes[(a) as usize];
    let mut y: Form = g.nodes[(b) as usize];
    let mut sequential: bool = (((x.tag == 6i64) || (x.tag == 7i64)) && ((y.tag == 6i64) || (y.tag == 7i64)));
    if ((x.tag != y.tag) && !(sequential)) {
        return false;
    }
    if (x.tag == 0i64) {
        return true;
    }
    if ((x.tag == 1i64) || (x.tag == 2i64)) {
        return (x.number == y.number);
    }
    if (x.tag == 3i64) {
        return { let _a0 = x.start; let _a1 = x.count; let _a2 = y.start; let _a3 = y.count; same_units(g, _a0, _a1, _a2, _a3) };
    }
    if named(x.tag) {
        return ({ let _a4 = x.start; let _a5 = x.count; let _a6 = y.start; let _a7 = y.count; same_units(g, _a4, _a5, _a6, _a7) } && (((x.ns_count < 0i64) && (y.ns_count < 0i64)) || (((x.ns_count >= 0i64) && (y.ns_count >= 0i64)) && { let _a8 = x.ns_start; let _a9 = x.ns_count; let _a10 = y.ns_start; let _a11 = y.ns_count; same_units(g, _a8, _a9, _a10, _a11) })));
    }
    if (x.tag == 11i64) {
        return (((x.number == 1.0f64) && (y.number == 1.0f64)) && (instant_time(g, x) == instant_time(g, y)));
    }
    if !(collection(x.tag)) {
        return false;
    }
    let mut count: i64 = run_count(g, &*(m), a);
    if (count != run_count(g, &*(m), b)) {
        return false;
    }
    if ((x.tag == 8i64) || (x.tag == 9i64)) {
        let mut stride: i64 = if (x.tag == 8i64) {
            2i64
        } else { 1i64 };
        for i in 0i64..((count / stride)) {
            let mut found: bool = false;
            for j in 0i64..((count / stride)) {
                let mut same: bool = { let _a12 = { let _a13 = (i).wrapping_mul(stride); run_child(g, &*(m), a, _a13) }; let _a14 = { let _a15 = (j).wrapping_mul(stride); run_child(g, &*(m), b, _a15) }; graph_equal(g, m, _a12, _a14, c) };
                if (c.error != Error::None) {
                    return false;
                }
                if same {
                    found = ((stride == 1i64) || { let _a16 = { let _a17 = ((i).wrapping_mul(stride)).wrapping_add(1i64); run_child(g, &*(m), a, _a17) }; let _a18 = { let _a19 = ((j).wrapping_mul(stride)).wrapping_add(1i64); run_child(g, &*(m), b, _a19) }; graph_equal(g, m, _a16, _a18, c) });
                    break;
                }
            }
            if ((c.error != Error::None) || !(found)) {
                return false;
            }
        }
        return true;
    }
    for i in 0i64..(count) {
        if !({ let _a20 = run_child(g, &*(m), a, i); let _a21 = run_child(g, &*(m), b, i); graph_equal(g, m, _a20, _a21, c) }) {
            return false;
        }
    }
    return true;
}

pub fn same_units(g: &Graph, a_start: i64, a_count: i64, b_start: i64, b_count: i64) -> bool {
    return ((a_count == b_count) && (&(&(g.units)[(a_start) as usize..((a_start).wrapping_add(a_count)) as usize])[..] == &(&(g.units)[(b_start) as usize..((b_start).wrapping_add(b_count)) as usize])[..]));
}

pub fn imported_link(heap: &crate::source_vm::Heap, g: &Graph, base: i64, id: i64, c: &Control) -> crate::value::Value {
    let mut n: Form = g.nodes[(id) as usize];
    if ((c.cells && realm_empty(n)) && crate::value::is_object(heap.global)) {
        return crate::value::object(crate::realm::empty_form_row(heap_kind(n.tag)));
    }
    return crate::value::object((base).wrapping_add(id));
}

#[inline(always)]
pub fn heap_kind(tag: i64) -> i64 {
    return match tag {
        6i64 => 5i64,
        7i64 => 6i64,
        8i64 => 7i64,
        9i64 => 8i64,
        4i64 => 9i64,
        _ => 10i64,
    };
}

pub fn decoded_hash_ordered(mut n: Form) -> bool {
    return ((n.tag == 8i64) && (n.count > 16i64));
}

pub fn payload_split(text: &[u16]) -> i64 {
    if (((((text).len() as i64) < 3i64) || (bbp_rt::idx_nobc(&(text)[..], (0i64) as usize) != 40u16)) || (bbp_rt::idx_nobc(&(text)[..], (1i64) as usize) != 63u16)) {
        return 0i64;
    }
    let mut at: i64 = 2i64;
    while ((at < ((text).len() as i64)) && prefix_flag(bbp_rt::idx_nobc(&(text)[..], (at) as usize))) {
        at = (at).wrapping_add(1i64);
    }
    return if ((at < ((text).len() as i64)) && (bbp_rt::idx_nobc(&(text)[..], (at) as usize) == 41u16)) {
        (at).wrapping_add(1i64)
    } else { 0i64 };
}

#[inline(always)]
pub const fn prefix_flag(u: u16) -> bool {
    return ((((((((u == 100u16) || (u == 103u16)) || (u == 105u16)) || (u == 109u16)) || (u == 115u16)) || (u == 117u16)) || (u == 120u16)) || (u == 121u16));
}

pub fn export_rows(heap: &mut crate::source_vm::Heap, roots: &[crate::value::Value], out: &mut Graph, c: &mut Control, mut call: crate::value::Value, rows: &mut bbp_rt::ArenaVec<i64>) -> bool {
    let mut g: Graph = Graph { nodes: bbp_rt::ArenaVec::new(), children: bbp_rt::ArenaVec::new(), units: bbp_rt::ArenaVec::new(), sources: bbp_rt::ArenaVec::new(), bytes: bbp_rt::ArenaVec::new(), roots: bbp_rt::ArenaVec::new(), omitted: Omitted { nodes: 0i64, children: 0i64, units: 0i64, strings: 0i64, names: 0i64, depth: 0i64, }, };
    let mut ids: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let mut source_ids: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    (rows).clear();
    if c.spans {
        if !({ let _a0 = ((((heap.nodes).len() as i64)).wrapping_add(c.reserved)).wrapping_add(((heap.source_ranges).len() as i64)); poll(c, _a0) }) {
            return false;
        }
        { let _rn1 = (((heap.source_ranges).len() as i64)) as usize; let _rv2 = -1i64; (source_ids).resize_with_val(_rn1, _rv2) };
    }
    { let _rn3 = (((heap.nodes).len() as i64)) as usize; let _rv4 = -1i64; (ids).resize_with_val(_rn3, _rv4) };
    let mut origins: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    let mut pending: bbp_rt::ArenaVec<Retain> = bbp_rt::ArenaVec::new();
    let mut retained_nodes: i64 = 0i64;
    let mut retained_bytes: i64 = 0i64;
    if !(crate::value::is_undefined(call)) {
        { let _pv5 = Retain { value: call, depth: 1i64, argument: false, }; (pending).push(_pv5) };
    }
    while (((pending).len() as i64) > 0i64) {
        if !(poll(c, 1i64)) {
            return false;
        }
        let mut retained: Retain = (pending).pop_nobc();
        let mut v: crate::value::Value = retained.value;
        retained_nodes = (retained_nodes).wrapping_add(1i64);
        retained_bytes = (retained_bytes).wrapping_add(48i64);
        if (retained_nodes > c.nodes) {
            return { let _a6 = Error::Nodes; reject(c, _a6) };
        }
        if (retained_bytes > c.bytes) {
            return { let _a7 = Error::Bytes; reject(c, _a7) };
        }
        if (retained.depth > c.depth) {
            return { let _a8 = Error::Depth; reject(c, _a8) };
        }
        if !(crate::source_vm::valid(heap, v)) {
            heap.fault = crate::source_vm::Fault::None;
            return { let _a9 = Error::Heap; reject(c, _a9) };
        }
        if !(crate::value::is_object(v)) {
            continue;
        }
        let mut n: crate::source_vm::Node = { let _a10 = ((crate::value::id(v)) as i64); *(crate::source_vm::node(&*(heap), _a10)) };
        if ((n.kind == 11i8) && crate::value::is_string(n.value)) {
            retained_bytes = (retained_bytes).wrapping_add(({ let _a11 = n.value; crate::source_vm::str_len(&*(heap), _a11) }).wrapping_mul(2i64));
        }
        if ((n.kind == 9i8) || (n.kind == 10i8)) {
            retained_bytes = (retained_bytes).wrapping_add((({ let _a12 = n.value; crate::source_vm::str_len(&*(heap), _a12) }).wrapping_mul(2i64)).wrapping_add(({ let _a13 = n.namespace_value; crate::source_vm::str_len(&*(heap), _a13) }).wrapping_mul(2i64)));
        }
        if (((n.kind >= 5i8) && (n.kind <= 8i8)) || (n.kind == 12i8)) {
            retained_bytes = (retained_bytes).wrapping_add((((n.count).wrapping_mul(4u32)) as i64));
        }
        if (retained_bytes > c.bytes) {
            return { let _a14 = Error::Bytes; reject(c, _a14) };
        }
        if (((n.kind == 11i8) && (crate::source_vm::form_origin(&n) >= 0i64)) && retained.argument) {
            (origins).push(v);
        }
        if !(crate::value::is_undefined({ let _a15: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a15, &(heap.extras)[..]) })) {
            { let _pv16 = Retain { value: { let _a17: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a17, &(heap.extras)[..]) }, depth: (retained.depth).wrapping_add(1i64), argument: retained.argument, }; (pending).push(_pv16) };
        }
        if (((n.kind >= 5i8) && (n.kind <= 8i8)) || (n.kind == 12i8)) {
            if (!(range(((n.start) as i64), ((n.count) as i64), ((heap.values).len() as i64))) || !({ let _a18 = ((n.count) as i64); poll(c, _a18) })) {
                return { let _a19 = Error::Malformed; reject(c, _a19) };
            }
            for i in 0u32..(n.count) {
                let mut at: u32 = ((n.count).wrapping_sub(i)).wrapping_sub(1u32);
                { let _pv20 = Retain { value: { let _a21 = (((n.start).wrapping_add(at)) as i64); crate::source_vm::slot(&*(heap), _a21) }, depth: (retained.depth).wrapping_add(1i64), argument: (retained.argument || ((retained.depth == 1i64) && (at >= 1u32))), }; (pending).push(_pv20) };
            }
        }
    }
    for &v in (roots)[..].iter() {
        (g.roots).push(-1i64);
    }
    let mut queue: bbp_rt::ArenaVec<Edge> = bbp_rt::ArenaVec::new();
    let mut payload: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    let mut new_instants: bool = false;
    for (_i22, &v) in (roots)[..].iter().enumerate() {
        let i: i64 = _i22 as i64;
        { let _pv23 = Edge { value: v, parent: -1i64, field: i, }; (queue).push(_pv23) };
    }
    let mut cursor: i64 = 0i64;
    while (cursor < ((queue).len() as i64)) {
        if !(poll(c, 1i64)) {
            return false;
        }
        let mut edge: Edge = bbp_rt::idx_nobc(&(queue)[..], (cursor) as usize);
        cursor = (cursor).wrapping_add(1i64);
        let mut v: crate::value::Value = edge.value;
        if !(crate::source_vm::valid(heap, v)) {
            heap.fault = crate::source_vm::Fault::None;
            return { let _a24 = Error::Heap; reject(c, _a24) };
        }
        let mut id: i64 = if crate::value::is_object(v) {
            ids[(crate::value::id(v)) as usize]
        } else { -1i64 };
        if (id < 0i64) {
            if (((g.nodes).len() as i64) >= c.nodes) {
                return { let _a25 = Error::Nodes; reject(c, _a25) };
            }
            id = ((g.nodes).len() as i64);
            if crate::value::is_object(v) {
                { let _ix26 = (crate::value::id(v)) as usize; let _rhs27 = id; ids[_ix26] = _rhs27; }
            }
            { let _pv28 = if crate::value::is_object(v) {
                ((crate::value::id(v)) as i64)
            } else { -1i64 }; (rows).push(_pv28) };
            let mut n: Form = Form { tag: 0i64, number: 0.0f64, start: 0i64, count: 0i64, ns_start: 0i64, ns_count: -1i64, metadata: -1i64, origin: -1i64, source: -1i64, span_start: 0i64, span_end: 0i64, };
            let mut node: crate::source_vm::Node = crate::source_vm::Node { kind: 11i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: v, namespace_value: crate::value::js_null(), };
            if crate::value::is_object(v) {
                node = { let _a29 = ((crate::value::id(v)) as i64); *(crate::source_vm::node(&*(heap), _a29)) };
            } else { { for &original in (origins)[..].iter() {
                    if !(poll(c, 1i64)) {
                        return false;
                    }
                    let mut candidate: crate::source_vm::Node = { let _a30 = ((crate::value::id(original)) as i64); *(crate::source_vm::node(&*(heap), _a30)) };
                    let mut x: crate::value::Value = candidate.value;
                    let mut same: bool = scalar_equal(heap, x, v, c);
                    if (c.error != Error::None) {
                        return false;
                    }
                    if same {
                        node = candidate;
                    }
                } } }
            let mut x: crate::value::Value = if (node.kind == 11i8) {
                node.value
            } else { v };
            if (((node.kind >= 5i8) && (node.kind <= 8i8)) || (node.kind == 12i8)) {
                n.tag = tag_of(((node.kind) as i64));
                n.start = ((g.children).len() as i64);
                n.count = ((node.count) as i64);
                if (c.cells && ((crate::source_vm::hash_ordered(node) || crate::source_vm::integer_range(node)) || ((node.kind == 6i8) && (node.length == 1u32)))) {
                    n.number = 1.0f64;
                }
                if (((c.cells && crate::value::is_object(v)) && crate::value::is_object(heap.global)) && crate::realm::empty_form(((crate::value::id(v)) as i64))) {
                    n.number = 2.0f64;
                }
                if !({ let _a31 = ((node.count) as i64); poll(c, _a31) }) {
                    return false;
                }
                if !(range(((node.start) as i64), ((node.count) as i64), ((heap.values).len() as i64))) {
                    return { let _a32 = Error::Malformed; reject(c, _a32) };
                }
                if ((!(c.cells) && crate::source_vm::hash_ordered(node)) && (crate::source_vm::form_origin(&node) < 0i64)) {
                    let mut order: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
                    if !(crate::source_vm::traversal_order(heap, node, &mut order)) {
                        let mut failed: bool = (heap.fault != crate::source_vm::Fault::None);
                        heap.fault = crate::source_vm::Fault::None;
                        return { let _a33 = if failed {
                            Error::Heap
                        } else { Error::Unsupported }; reject(c, _a33) };
                    }
                    let mut stride: i64 = if (node.kind == 7i8) {
                        2i64
                    } else { 1i64 };
                    for &e in (order)[..].iter() {
                        for j in 0i64..(stride) {
                            let mut field: i64 = ((g.children).len() as i64);
                            (g.children).push(-1i64);
                            { let _pv34 = Edge { value: { let _a35 = ((((node.start) as i64)).wrapping_add((e).wrapping_mul(stride))).wrapping_add(j); crate::source_vm::slot(&*(heap), _a35) }, parent: id, field: field, }; (queue).push(_pv34) };
                        }
                    }
                } else { { for i in 0u32..(node.count) {
                        let mut field: i64 = ((g.children).len() as i64);
                        (g.children).push(-1i64);
                        { let _pv36 = Edge { value: { let _a37 = (((node.start).wrapping_add(i)) as i64); crate::source_vm::slot(&*(heap), _a37) }, parent: id, field: field, }; (queue).push(_pv36) };
                    } } }
            } else if (node.kind == 18i8) {
                if !(c.cells) {
                    return { let _a38 = Error::Unsupported; reject(c, _a38) };
                }
                n.tag = 10i64;
                n.number = ((node.function) as f64);
                n.count = ((node.length) as i64);
            } else if (node.kind == 34i8) {
                if (c.cells || crate::regexp_object::stateful_pattern({ let _a39 = ((crate::value::id(v)) as i64); crate::regexp_object::regexp_program(&*(heap), _a39) })) {
                    return { let _a40 = Error::Unsupported; reject(c, _a40) };
                }
                n.tag = 11i64;
                n.number = 0.0f64;
                n.start = ((g.children).len() as i64);
                n.count = 1i64;
                (g.children).push(-1i64);
                (payload).clear();
                if !({ let _a41 = ((crate::value::id(v)) as i64); crate::regexp_object::regexp_payload(heap, _a41, &mut payload) }) {
                    heap.fault = crate::source_vm::Fault::None;
                    return { let _a42 = Error::Heap; reject(c, _a42) };
                }
                if !({ let _a43 = ((payload).len() as i64); poll(c, _a43) }) {
                    return false;
                }
            } else if (node.kind == 36i8) {
                if ((c.cells || !(crate::value::is_number(node.value))) || !(crate::gs_std_math::is_finite(crate::value::num(node.value)))) {
                    return { let _a44 = Error::Unsupported; reject(c, _a44) };
                }
                n.tag = 11i64;
                n.number = 1.0f64;
                n.start = ((g.children).len() as i64);
                n.count = 1i64;
                (g.children).push(-1i64);
                if ((crate::source_vm::form_origin(&node) >= 0i64) && !(crate::source_vm::same_bits(node.value, node.namespace_value))) {
                    crate::source_vm::set_form_origin(&mut node, -1i64);
                }
                if (crate::source_vm::form_origin(&node) < 0i64) {
                    new_instants = true;
                }
            } else {
                if ((node.kind == 9i8) || (node.kind == 10i8)) {
                    n.tag = tag_of(((node.kind) as i64));
                    x = node.value;
                } else if crate::value::is_null(x) {
                    n.tag = 0i64;
                } else if crate::value::is_bool(x) {
                    n.tag = 1i64;
                } else if crate::value::is_number(x) {
                    n.tag = 2i64;
                } else if crate::value::is_string(x) {
                    n.tag = 3i64;
                } else {
                    heap.fault = crate::source_vm::Fault::None;
                    return { let _a45 = Error::Unsupported; reject(c, _a45) };
                }
                if !(crate::source_vm::valid(heap, x)) {
                    heap.fault = crate::source_vm::Fault::None;
                    return { let _a46 = Error::Unsupported; reject(c, _a46) };
                }
                n.number = if crate::value::is_bool(x) {
                    if crate::value::flag(x) {
                        1.0f64
                    } else { 0.0f64 }
                } else { crate::value::num(x) };
                if crate::value::is_string(x) {
                    let mut count: i64 = crate::source_vm::str_len(&*(heap), x);
                    if !(poll(c, count)) {
                        return false;
                    }
                    n.start = ((g.units).len() as i64);
                    n.count = count;
                    crate::source_vm::append_utf16(&*(heap), x, &mut g.units);
                }
                if named(n.tag) {
                    let mut ns: crate::value::Value = node.namespace_value;
                    if crate::value::is_string(ns) {
                        if (!(crate::source_vm::valid(heap, ns)) || !({ let _a47 = crate::source_vm::str_len(&*(heap), ns); poll(c, _a47) })) {
                            return { let _a48 = Error::Malformed; reject(c, _a48) };
                        }
                        n.ns_start = ((g.units).len() as i64);
                        n.ns_count = crate::source_vm::str_len(&*(heap), ns);
                        crate::source_vm::append_utf16(&*(heap), ns, &mut g.units);
                    }
                }
            }
            n.origin = crate::source_vm::form_origin(&node);
            if c.spans {
                let mut row: u32 = if (((n.origin == -1i64) && crate::value::is_object(call)) && crate::source_vm::valid(heap, call)) {
                    crate::source_vm::site_row({ let _a49 = ((crate::value::id(call)) as i64); crate::source_vm::node(&*(heap), _a49) })
                } else { crate::source_vm::site_row(&node) };
                if ((row != crate::value::no_row()) && (((row) as i64) >= ((heap.locations).len() as i64))) {
                    return { let _a50 = Error::Malformed; reject(c, _a50) };
                }
                let mut span: crate::source_vm::Location = crate::source_vm::location(&(heap.locations)[..], row);
                n.source = { let _a51 = span.source; graph_source(&*(heap), _a51, &mut g, &mut source_ids, c) };
                n.span_start = ((span.start) as i64);
                n.span_end = ((span.end) as i64);
                if (c.error != Error::None) {
                    return false;
                }
            }
            (g.nodes).push(n);
            if (n.tag == 11i64) {
                if (((g.nodes).len() as i64) >= c.nodes) {
                    return { let _a52 = Error::Nodes; reject(c, _a52) };
                }
                { let _ix53 = (n.start) as usize; let _rhs54 = ((g.nodes).len() as i64); g.children[_ix53] = _rhs54; }
                (rows).push(-1i64);
                if (n.number == 1.0f64) {
                    { let _pv55 = Form { tag: 2i64, number: crate::value::num(node.value), start: 0i64, count: 0i64, ns_start: 0i64, ns_count: -1i64, metadata: -1i64, origin: -1i64, source: n.source, span_start: n.span_start, span_end: n.span_end, }; (g.nodes).push(_pv55) };
                } else {
                    { let _pv56 = Form { tag: 3i64, number: 0.0f64, start: ((g.units).len() as i64), count: ((payload).len() as i64), ns_start: 0i64, ns_count: -1i64, metadata: -1i64, origin: -1i64, source: n.source, span_start: n.span_start, span_end: n.span_end, }; (g.nodes).push(_pv56) };
                    (g.units).append_slice(&(&(payload)[..])[..]);
                }
            }
            if !(crate::value::is_undefined({ let _a57: crate::source_vm::Node = *(&node); crate::source_vm::metadata(&_a57, &(heap.extras)[..]) })) {
                { let _pv58 = Edge { value: { let _a59: crate::source_vm::Node = *(&node); crate::source_vm::metadata(&_a59, &(heap.extras)[..]) }, parent: id, field: -1i64, }; (queue).push(_pv58) };
            }
            if (footprint(&g) > c.bytes) {
                return { let _a60 = Error::Bytes; reject(c, _a60) };
            }
        }
        if (edge.parent < 0i64) {
            { let _ix61 = (edge.field) as usize; let _rhs62 = id; g.roots[_ix61] = _rhs62; }
        } else if (edge.field < 0i64) {
            { let _ix63 = (edge.parent) as usize; let _rhs64 = id; g.nodes[_ix63].metadata = _rhs64; }
        } else {
            { let _ix65 = (edge.field) as usize; let _rhs66 = id; g.children[_ix65] = _rhs66; }
        }
    }
    if (new_instants && !(changed_occurrences(heap, &mut g, call, &((*rows))[..], &mut source_ids, c))) {
        return false;
    }
    if !(validate(&g, c)) {
        return false;
    }
    append_graph(out, &g);
    return true;
}

pub fn scalar_equal(heap: &mut crate::source_vm::Heap, mut a: crate::value::Value, mut b: crate::value::Value, c: &mut Control) -> bool {
    if (!(crate::source_vm::valid(heap, a)) || !(crate::source_vm::valid(heap, b))) {
        heap.fault = crate::source_vm::Fault::None;
        { let _a0 = Error::Heap; reject(c, _a0) };
        return false;
    }
    if (crate::value::tag(a) != crate::value::tag(b)) {
        return false;
    }
    match crate::value::parts(a) {
        crate::value::ValueParts::Undefined | crate::value::ValueParts::Null => {
            return true;
        },
        crate::value::ValueParts::Bool { .. } => {
            return (crate::value::flag(a) == crate::value::flag(b));
        },
        crate::value::ValueParts::Number { .. } => {
            return (((crate::value::num(a) == crate::value::num(b)) && ((crate::value::num(a) != 0.0f64) || ((1.0f64 / crate::value::num(a)) == (1.0f64 / crate::value::num(b))))) || ((crate::value::num(a) != crate::value::num(a)) && (crate::value::num(b) != crate::value::num(b))));
        },
        crate::value::ValueParts::String { .. } => {
            if !({ let _a1 = (crate::source_vm::str_len(&*(heap), a)).wrapping_add(crate::source_vm::str_len(&*(heap), b)); poll(c, _a1) }) {
                return false;
            }
            return crate::source_vm::same_text(&*(heap), a, b);
        },
        _ => {
            return false;
        },
    }
}

#[inline(always)]
pub fn tag_of(kind: i64) -> i64 {
    return match kind {
        6i64 => 7i64,
        7i64 => 8i64,
        8i64 => 9i64,
        9i64 => 4i64,
        10i64 => 5i64,
        _ => 6i64,
    };
}

pub fn graph_source(heap: &crate::source_vm::Heap, row: u32, owner: &mut Graph, ids: &mut bbp_rt::ArenaVec<i64>, c: &mut Control) -> i64 {
    let g: &mut Graph = graph_ref(owner);
    if (row == crate::value::no_row()) {
        return -1i64;
    }
    if (((row) as i64) >= ((ids).len() as i64)) {
        { let _a0 = Error::Malformed; reject(c, _a0) };
        return -1i64;
    }
    if (bbp_rt::idx_nobc(&(ids)[..], (row) as usize) < 0i64) {
        let mut r: crate::source_vm::SourceRange = heap.source_ranges[(row) as usize];
        if !(crate::source_vm::source_row_ok(r, ((heap.source_bytes).len() as i64))) {
            { let _a1 = Error::Malformed; reject(c, _a1) };
            return -1i64;
        }
        if (crate::source_vm::has_text(r) && (((g.bytes).len() as i64) < ((heap.source_bytes).len() as i64))) {
            if !({ let _a2 = ((heap.source_bytes).len() as i64); poll(c, _a2) }) {
                return -1i64;
            }
            if (((heap.source_bytes).len() as i64) > c.bytes) {
                { let _a3 = Error::Bytes; reject(c, _a3) };
                return -1i64;
            }
            (g.bytes).append_slice(&(&(heap.source_bytes)[..])[..]);
        }
        (g.sources).push(r);
        { let _ix4 = (row) as usize; let _rhs5 = (((g.sources).len() as i64)).wrapping_sub(1i64); ids[_ix4] = _rhs5; }
    }
    return bbp_rt::idx_nobc(&(ids)[..], (row) as usize);
}

pub fn changed_occurrences(heap: &mut crate::source_vm::Heap, g: &mut Graph, mut call: crate::value::Value, rows: &[i64], source_ids: &mut bbp_rt::ArenaVec<i64>, c: &mut Control) -> bool {
    let mut reaches: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
    { let _rn0 = (((g.nodes).len() as i64)) as usize; let _rv1 = false; (reaches).resize_with_val(_rn0, _rv1) };
    for (_i2, &n) in (g.nodes)[..].iter().enumerate() {
        let i: i64 = _i2 as i64;
        if (((n.tag == 11i64) && (n.number == 1.0f64)) && (n.origin < 0i64)) {
            reaches[(i) as usize] = true;
        }
    }
    let mut again: bool = true;
    while again {
        again = false;
        let mut i: i64 = ((g.nodes).len() as i64);
        while (i > 0i64) {
            i = (i).wrapping_sub(1i64);
            let mut n: Form = bbp_rt::idx_nobc(&(g.nodes)[..], (i) as usize);
            if bbp_rt::idx_nobc(&(reaches)[..], (i) as usize) {
                continue;
            }
            let mut edges: i64 = if linked(n.tag) {
                n.count
            } else { 0i64 };
            if !({ let _a3 = (1i64).wrapping_add(edges); poll(c, _a3) }) {
                return false;
            }
            let mut found: bool = ((n.metadata >= 0i64) && reaches[(n.metadata) as usize]);
            if linked(n.tag) {
                for k in 0i64..(n.count) {
                    if reaches[(g.children[((n.start).wrapping_add(k)) as usize]) as usize] {
                        found = true;
                        break;
                    }
                }
            }
            if found {
                reaches[(i) as usize] = true;
                again = true;
            }
        }
    }
    let mut spanned: bool = ((c.spans && crate::value::is_object(call)) && crate::source_vm::valid(heap, call));
    let mut at: i64 = -1i64;
    let mut span_start: i64 = 0i64;
    let mut span_end: i64 = 0i64;
    if spanned {
        let mut row: u32 = crate::source_vm::site_row({ let _a4 = ((crate::value::id(call)) as i64); crate::source_vm::node(&*(heap), _a4) });
        if ((row != crate::value::no_row()) && (((row) as i64) >= ((heap.locations).len() as i64))) {
            return { let _a5 = Error::Malformed; reject(c, _a5) };
        }
        let mut s: crate::source_vm::Location = crate::source_vm::location(&(heap.locations)[..], row);
        span_start = ((s.start) as i64);
        span_end = ((s.end) as i64);
        at = { let _a6 = s.source; graph_source(&*(heap), _a6, g, source_ids, c) };
        if (c.error != Error::None) {
            return false;
        }
    }
    for i in 0i64..(((g.nodes).len() as i64)) {
        if (!(reaches[(i) as usize]) || (g.nodes[(i) as usize].origin < 0i64)) {
            continue;
        }
        let m: &mut Form = &mut g.nodes[(i) as usize];
        m.origin = -1i64;
        if spanned {
            m.source = at;
            m.span_start = span_start;
            m.span_end = span_end;
        }
        if ((rows[(i) as usize] < 0i64) || !(crate::source_vm::hash_ordered({ let _a7 = bbp_rt::idx_nobc(&(rows)[..], (i) as usize); *(crate::source_vm::node(&*(heap), _a7)) }))) {
            continue;
        }
        let mut order: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        if !({ let _a8 = { let _a9 = bbp_rt::idx_nobc(&(rows)[..], (i) as usize); *(crate::source_vm::node(&*(heap), _a9)) }; crate::source_vm::traversal_order(heap, _a8, &mut order) }) {
            let mut failed: bool = (heap.fault != crate::source_vm::Fault::None);
            heap.fault = crate::source_vm::Fault::None;
            return { let _a10 = if failed {
                Error::Heap
            } else { Error::Unsupported }; reject(c, _a10) };
        }
        let mut n: Form = bbp_rt::idx_nobc(&(g.nodes)[..], (i) as usize);
        let mut stride: i64 = if (n.tag == 8i64) {
            2i64
        } else { 1i64 };
        if (!({ let _a11 = n.count; poll(c, _a11) }) || ((((order).len() as i64)).wrapping_mul(stride) != n.count)) {
            return { let _a12 = Error::Malformed; reject(c, _a12) };
        }
        let mut run: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        (run).append_slice(&(&(g.children)[(n.start) as usize..((n.start).wrapping_add(n.count)) as usize])[..]);
        let mut to: i64 = n.start;
        for &e in (order)[..].iter() {
            for j in 0i64..(stride) {
                { let _ix13 = (to) as usize; let _rhs14 = run[(((e).wrapping_mul(stride)).wrapping_add(j)) as usize]; g.children[_ix13] = _rhs14; }
                to = (to).wrapping_add(1i64);
            }
        }
    }
    return true;
}

pub fn encode(owner: &Graph, out: &mut bbp_rt::ArenaVec<u8>, c: &mut Control) -> bool {
    let g: &Graph = graph_view(owner);
    if !(validate(g, c)) {
        return false;
    }
    if !({ let _a0 = footprint(g); poll(c, _a0) }) {
        return false;
    }
    let mut o: Omitted = g.omitted;
    let mut bytes: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    (bytes).append_slice(&(b"GFB2" as &[u8])[..]);
    { let _a1 = if (o.nodes > 0i64) {
        3i64
    } else { 2i64 }; put_word(&mut bytes, _a1) };
    for &n in ([((g.nodes).len() as i64), ((g.children).len() as i64), ((g.units).len() as i64), ((g.sources).len() as i64), ((g.bytes).len() as i64), ((g.roots).len() as i64)])[..].iter() {
        put_word(&mut bytes, n);
    }
    if (o.nodes > 0i64) {
        for &n in ([o.nodes, o.children, o.units, o.strings, o.names, o.depth])[..].iter() {
            put_word(&mut bytes, n);
        }
    }
    for &n in (g.nodes)[..].iter() {
        { let _a2 = n.tag; put_word(&mut bytes, _a2) };
        for &byte in (bbp_rt::bytes_of(&([n.number])[..]))[..].iter() {
            (bytes).push(byte);
        }
        for &x in ([
            n.start, n.count, n.ns_start, n.ns_count, n.metadata, n.origin, n.source, n.span_start, n.span_end
        ])[..].iter() {
            put_word(&mut bytes, x);
        }
    }
    for &id in (g.children)[..].iter() {
        put_word(&mut bytes, id);
    }
    for &u in (g.units)[..].iter() {
        { let _pv3 = (((u & 255u16)) as u8); (bytes).push(_pv3) };
        { let _pv4 = (((u).wrapping_shr((8i64) as u32)) as u8); (bytes).push(_pv4) };
    }
    for &s in (g.sources)[..].iter() {
        { let _a5 = s.identity; put_word(&mut bytes, _a5) };
        { let _a6 = ((s.start) as i64); put_word(&mut bytes, _a6) };
        { let _a7 = ((s.count) as i64); put_word(&mut bytes, _a7) };
    }
    (bytes).append_slice(&(&(g.bytes)[..])[..]);
    for &id in (g.roots)[..].iter() {
        put_word(&mut bytes, id);
    }
    (out).append_slice(&(&(bytes)[..])[..]);
    return true;
}

pub fn put_word(out: &mut bbp_rt::ArenaVec<u8>, n: i64) {
    for i in 0i64..(4i64) {
        { let _pv0 = ((((n).wrapping_shr(((i).wrapping_mul(8i64)) as u32) & 255i64)) as u8); (out).push(_pv0) };
    }
}

