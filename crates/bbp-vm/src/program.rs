// Emitted from crates/big-boy-pants-js/src/program.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum Error {
    None,
    Header,
    Version,
    Limits,
    Truncated,
    Source,
    Range,
    Reference,
    Operation,
    Branch,
    Trailing,
}
unsafe impl bbp_rt::Pod for Error {}
impl bbp_rt::GooseDisplay for Error {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            Error::None => b"Error.None",
            Error::Header => b"Error.Header",
            Error::Version => b"Error.Version",
            Error::Limits => b"Error.Limits",
            Error::Truncated => b"Error.Truncated",
            Error::Source => b"Error.Source",
            Error::Range => b"Error.Range",
            Error::Reference => b"Error.Reference",
            Error::Operation => b"Error.Operation",
            Error::Branch => b"Error.Branch",
            Error::Trailing => b"Error.Trailing",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Pattern {
    pub op: u32,
    pub literal: bool,
    pub flags: u8,
    pub failure: u8,
    pub captures: u32,
    pub repeats: u32,
    pub start: u32,
    pub instructions: u32,
    pub members: u32,
    pub names: u32,
    pub units: u32,
    pub unit_count: u32,
}
unsafe impl bbp_rt::Pod for Pattern {}
impl Default for Pattern {
    fn default() -> Self {
        Self {
            op: 0u32,
            literal: false,
            flags: 0u8,
            failure: 0u8,
            captures: 0u32,
            repeats: 0u32,
            start: 0u32,
            instructions: 0u32,
            members: 0u32,
            names: 0u32,
            units: 0u32,
            unit_count: 0u32,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct PatternOp {
    pub kind: u8,
    pub flags: u8,
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
}
unsafe impl bbp_rt::Pod for PatternOp {}
impl Default for PatternOp {
    fn default() -> Self {
        Self {
            kind: 0u8,
            flags: 0u8,
            a: 0u32,
            b: 0u32,
            c: 0u32,
            d: 0u32,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Image {
    pub bytes: bbp_rt::ArenaVec<u8>,
    pub valid: bool,
}
impl Default for Image {
    fn default() -> Self {
        Self {
            bytes: bbp_rt::ArenaVec::new(),
            valid: false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Layout {
    pub source: i64,
    pub functions: i64,
    pub constants: i64,
    pub children: i64,
    pub instructions: i64,
    pub units: i64,
    pub tail: i64,
    pub sites: i64,
    pub sources: i64,
    pub records: i64,
    pub patterns: i64,
    pub end: i64,
}
unsafe impl bbp_rt::Pod for Layout {}
impl Default for Layout {
    fn default() -> Self {
        Self {
            source: 0i64,
            functions: 0i64,
            constants: 0i64,
            children: 0i64,
            instructions: 0i64,
            units: 0i64,
            tail: 0i64,
            sites: 0i64,
            sources: 0i64,
            records: 0i64,
            patterns: 0i64,
            end: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct PatternLayout {
    pub counts: i64,
    pub rows: i64,
    pub ops: i64,
    pub units: i64,
    pub end: i64,
}
unsafe impl bbp_rt::Pod for PatternLayout {}
impl Default for PatternLayout {
    fn default() -> Self {
        Self {
            counts: 0i64,
            rows: 0i64,
            ops: 0i64,
            units: 0i64,
            end: 0i64,
        }
    }
}

pub fn install(image: &mut Image, bytes: &[u8]) -> Error {
    let mut result: Error = validate(bytes);
    if (result != Error::None) {
        return result;
    }
    (image.bytes).clear();
    (image.bytes).append_slice(&(bytes)[..]);
    image.valid = true;
    return Error::None;
}

pub fn validate(bytes: &[u8]) -> Error {
    if (((bytes).len() as i64) < 32i64) {
        return Error::Truncated;
    }
    if (&(&(bytes)[..(4i64) as usize])[..] != &(b"GSP\0" as &[u8])[..]) {
        return Error::Header;
    }
    if (word(bytes, 4i64) != 7i64) {
        return Error::Version;
    }
    if (((word(bytes, 8i64) > 67108864i64) || (word(bytes, 12i64) == 0i64)) || (word(bytes, 12i64) > 1048576i64)) {
        return Error::Limits;
    }
    for &offset in ([16i64, 20i64, 24i64, 28i64])[..].iter() {
        if (word(bytes, offset) > 16777216i64) {
            return Error::Limits;
        }
    }
    let mut l: Layout = layout(bytes);
    if (l.sites > ((bytes).len() as i64)) {
        return Error::Truncated;
    }
    if ((({ let _a0 = l.tail; word(bytes, _a0) } > 16777216i64) || ({ let _a1 = (l.tail).wrapping_add(4i64); word(bytes, _a1) } > 16777216i64)) || ({ let _a2 = (l.tail).wrapping_add(8i64); word(bytes, _a2) } > 67108864i64)) {
        return Error::Limits;
    }
    if (l.end > ((bytes).len() as i64)) {
        return Error::Truncated;
    }
    if (l.end < ((bytes).len() as i64)) {
        return Error::Trailing;
    }
    let source: &[u8] = &(bytes)[(l.source) as usize..(l.functions) as usize];
    if !(source_text(source)) {
        return Error::Source;
    }
    let mut nf: i64 = word(bytes, 12i64);
    let mut nc: i64 = word(bytes, 16i64);
    let mut nch: i64 = word(bytes, 20i64);
    let mut ni: i64 = word(bytes, 24i64);
    let mut nu: i64 = word(bytes, 28i64);
    for i in 0i64..(nc) {
        let mut at: i64 = (l.constants).wrapping_add((i).wrapping_mul(12i64));
        let mut tag: i64 = word(bytes, at);
        let mut a: i64 = { let _a3 = (at).wrapping_add(4i64); word(bytes, _a3) };
        let mut b: i64 = { let _a4 = (at).wrapping_add(8i64); word(bytes, _a4) };
        if (((tag > 4i64) && (tag < 6i64)) || (tag > 7i64)) {
            return Error::Operation;
        }
        if (((tag == 0i64) || (tag == 1i64)) && ((a != 0i64) || (b != 0i64))) {
            return Error::Operation;
        }
        if ((tag == 2i64) && ((a > 1i64) || (b != 0i64))) {
            return Error::Operation;
        }
        if ((tag == 4i64) && !(range(a, b, nu))) {
            return Error::Reference;
        }
        if ((tag == 6i64) && ((((crate::export_schema::export_well_known_symbol(a)).len() as i64) == 0i64) || (b != 0i64))) {
            return Error::Operation;
        }
        if (tag == 7i64) {
            if ((b == 0i64) || !(range(a, b, nu))) {
                return Error::Reference;
            }
            let mut sign: i64 = { let _a5 = l.units; unit(bytes, _a5, a) };
            let mut high: i64 = { let _a6 = l.units; let _a7 = ((a).wrapping_add(b)).wrapping_sub(1i64); unit(bytes, _a6, _a7) };
            if (((sign > 1i64) || ((b > 1i64) && (high == 0i64))) || ((b == 1i64) && (sign != 0i64))) {
                return Error::Operation;
            }
        }
    }
    for i in 0i64..(nch) {
        if ({ let _a8 = (l.children).wrapping_add((i).wrapping_mul(4i64)); word(bytes, _a8) } >= nf) {
            return Error::Reference;
        }
    }
    let mut ns: i64 = { let _a9 = l.tail; word(bytes, _a9) };
    let mut sources: i64 = 0i64;
    let mut records: i64 = 0i64;
    let mut previous: i64 = -1i64;
    for s in 0i64..(ns) {
        let mut at: i64 = (l.sites).wrapping_add((s).wrapping_mul(20i64));
        let mut op: i64 = word(bytes, at);
        if ((op <= previous) || (op >= ni)) {
            return Error::Reference;
        }
        if ((({ let _a10 = (at).wrapping_add(4i64); word(bytes, _a10) } != sources) || ({ let _a11 = (at).wrapping_add(12i64); word(bytes, _a11) } != records)) || ({ let _a12 = (at).wrapping_add(16i64); word(bytes, _a12) } == 0i64)) {
            return Error::Range;
        }
        let mut count: i64 = { let _a13 = (at).wrapping_add(8i64); word(bytes, _a13) };
        if (((count > 65535i64) || !(range(sources, count, { let _a14 = (l.tail).wrapping_add(4i64); word(bytes, _a14) }))) || !(range(records, { let _a15 = (at).wrapping_add(16i64); word(bytes, _a15) }, { let _a16 = (l.tail).wrapping_add(8i64); word(bytes, _a16) }))) {
            return Error::Range;
        }
        if !(site_sources_valid(bytes, l, sources, count)) {
            return Error::Operation;
        }
        previous = op;
        sources = (sources).wrapping_add(count);
        records = (records).wrapping_add({ let _a17 = (at).wrapping_add(16i64); word(bytes, _a17) });
    }
    if ((sources != { let _a18 = (l.tail).wrapping_add(4i64); word(bytes, _a18) }) || (records != { let _a19 = (l.tail).wrapping_add(8i64); word(bytes, _a19) })) {
        return Error::Range;
    }
    let mut pl: PatternLayout = { let _a20 = l.patterns; pattern_layout(bytes, _a20) };
    let mut patterns: Error = validate_patterns(bytes, pl, ni, true);
    if (patterns != Error::None) {
        return patterns;
    }
    let mut literals: i64 = 0i64;
    let mut used: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
    (used).resize_with_val((ni) as usize, false);
    let mut child_used: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
    (child_used).resize_with_val((nf) as usize, false);
    child_used[(0i64) as usize] = true;
    let mut depths: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    (depths).resize_with_val((nf) as usize, 0i64);
    for id in 0i64..(nf) {
        let mut f: i64 = (l.functions).wrapping_add((id).wrapping_mul(60i64));
        let mut start: i64 = word(bytes, f);
        let mut count: i64 = { let _a21 = (f).wrapping_add(4i64); word(bytes, _a21) };
        let mut constants: i64 = { let _a22 = (f).wrapping_add(8i64); word(bytes, _a22) };
        let mut constant_count: i64 = { let _a23 = (f).wrapping_add(12i64); word(bytes, _a23) };
        let mut children: i64 = { let _a24 = (f).wrapping_add(16i64); word(bytes, _a24) };
        let mut child_count: i64 = { let _a25 = (f).wrapping_add(20i64); word(bytes, _a25) };
        let mut params: i64 = { let _a26 = (f).wrapping_add(24i64); word(bytes, _a26) };
        let mut locals: i64 = { let _a27 = (f).wrapping_add(28i64); word(bytes, _a27) };
        let mut captures: i64 = { let _a28 = (f).wrapping_add(32i64); word(bytes, _a28) };
        if (((((count == 0i64) || !(range(start, count, ni))) || !(range(constants, constant_count, nc))) || !(range(children, child_count, nch))) || !(range({ let _a29 = (f).wrapping_add(36i64); word(bytes, _a29) }, { let _a30 = (f).wrapping_add(40i64); word(bytes, _a30) }, nu))) {
            return Error::Range;
        }
        if ((((((params > locals) || (locals > 65535i64)) || (captures > 65535i64)) || (constant_count > 65536i64)) || (child_count > 65536i64)) || ({ let _a31 = (f).wrapping_add(44i64); word(bytes, _a31) } > 65535i64)) {
            return Error::Limits;
        }
        let mut flags: i64 = { let _a32 = (f).wrapping_add(48i64); word(bytes, _a32) };
        if ((((flags & 255i64) > 1i64) || (((flags).wrapping_shr((8i64) as u32) & 255i64) > 4i64)) || ((flags).wrapping_shr((16i64) as u32) > 15i64)) {
            return Error::Operation;
        }
        let mut text_start: i64 = { let _a33 = (f).wrapping_add(52i64); word(bytes, _a33) };
        let mut text_end: i64 = { let _a34 = (f).wrapping_add(56i64); word(bytes, _a34) };
        if ((flags & 262144i64) == 0i64) {
            if ((text_start != 0i64) || (text_end != 0i64)) {
                return Error::Source;
            }
        } else if (((text_start >= text_end) || !(boundary(source, text_start))) || !(boundary(source, text_end))) {
            return Error::Source;
        }
        for child in 0i64..(child_count) {
            let mut target: i64 = { let _a35 = (l.children).wrapping_add(((children).wrapping_add(child)).wrapping_mul(4i64)); word(bytes, _a35) };
            if (((target <= id) || (target >= nf)) || bbp_rt::idx_nobc(&(child_used)[..], (target) as usize)) {
                return Error::Reference;
            }
            child_used[(target) as usize] = true;
            { let _ix36 = (target) as usize; let _rhs37 = (bbp_rt::idx_nobc(&(depths)[..], (id) as usize)).wrapping_add(1i64); depths[_ix36] = _rhs37; }
            if (bbp_rt::idx_nobc(&(depths)[..], (target) as usize) > 256i64) {
                return Error::Limits;
            }
        }
        let mut base: i64 = (l.instructions).wrapping_add((start).wrapping_mul(20i64));
        let mut expected_offset: i64 = 0i64;
        for i in 0i64..(count) {
            if used[((start).wrapping_add(i)) as usize] {
                return Error::Range;
            }
            { let _ix38 = ((start).wrapping_add(i)) as usize; let _rhs39 = true; used[_ix38] = _rhs39; }
            let mut at: i64 = (base).wrapping_add((i).wrapping_mul(20i64));
            let mut site: i64 = (word(bytes, at)).wrapping_shr((24i64) as u32);
            let mut descriptor: i64 = (word(bytes, at) & 16777215i64);
            let mut op: i64 = (descriptor & 255i64);
            if (((crate::export_schema::export_descriptor(op) != descriptor) || (site > 1i64)) || ((site == 1i64) && !(crate::export_schema::export_direct_eval_call(op)))) {
                return Error::Operation;
            }
            let mut row: i64 = if (ns > 0i64) {
                { let _a40 = (start).wrapping_add(i); site_row(bytes, l, _a40) }
            } else { -1i64 };
            if ((row >= 0i64) != (site == 1i64)) {
                return Error::Reference;
            }
            if (row >= 0i64) {
                let mut first: i64 = { let _a41 = ((l.sites).wrapping_add((row).wrapping_mul(20i64))).wrapping_add(4i64); word(bytes, _a41) };
                for j in 0i64..({ let _a42 = ((l.sites).wrapping_add((row).wrapping_mul(20i64))).wrapping_add(8i64); word(bytes, _a42) }) {
                    let mut src: i64 = (l.sources).wrapping_add(((first).wrapping_add(j)).wrapping_mul(12i64));
                    let mut kind: i64 = word(bytes, src);
                    let mut index: i64 = { let _a43 = (src).wrapping_add(4i64); word(bytes, _a43) };
                    if (((kind == 0i64) && (index >= locals)) || ((kind == 1i64) && (index >= captures))) {
                        return Error::Reference;
                    }
                }
            }
            if ((op == 194i64) && (crate::export_schema::export_form_arity({ let _a44 = (at).wrapping_add(4i64); word(bytes, _a44) }) < 0i64)) {
                return Error::Operation;
            }
            let mut arg: i64 = { let _a45 = (at).wrapping_add(4i64); word(bytes, _a45) };
            let mut kind: i64 = ((descriptor).wrapping_shr((8i64) as u32) & 255i64);
            let mut size: i64 = (descriptor).wrapping_shr((16i64) as u32);
            if ((kind == 6i64) && !(selector(op, arg))) {
                return Error::Operation;
            }
            if ({ let _a46 = (at).wrapping_add(16i64); word(bytes, _a46) } != expected_offset) {
                return Error::Range;
            }
            expected_offset = (expected_offset).wrapping_add((size).wrapping_add(1i64));
            if (expected_offset > 4294967295i64) {
                return Error::Limits;
            }
            let mut span_start: i64 = { let _a47 = (at).wrapping_add(8i64); word(bytes, _a47) };
            let mut span_end: i64 = { let _a48 = (at).wrapping_add(12i64); word(bytes, _a48) };
            if (((span_start > span_end) || !(boundary(source, span_start))) || !(boundary(source, span_end))) {
                return Error::Source;
            }
            if (((size == 0i64) && (arg != 0i64)) || ((size == 2i64) && (arg > 65535i64))) {
                return Error::Limits;
            }
            if (((((kind == 1i64) && (arg >= constant_count)) || ((kind == 2i64) && (arg >= locals))) || ((kind == 4i64) && (arg >= child_count))) || ((kind == 5i64) && (arg >= captures))) {
                return Error::Reference;
            }
            if (((kind == 1i64) && crate::export_schema::export_name_operand(op)) && ({ let _a49 = (l.constants).wrapping_add(((constants).wrapping_add(arg)).wrapping_mul(12i64)); word(bytes, _a49) } != 4i64)) {
                return Error::Reference;
            }
            if ((kind == 3i64) && !(branch(bytes, base, count, arg))) {
                return Error::Branch;
            }
            if (op == 115i64) {
                if ({ let _a50 = (start).wrapping_add(i); literal_pattern(bytes, pl, _a50) } < 0i64) {
                    return Error::Reference;
                }
                literals = (literals).wrapping_add(1i64);
            }
        }
    }
    if (literals != { let _a51 = pl.counts; word(bytes, _a51) }) {
        return Error::Reference;
    }
    for &flag in (used)[..].iter() {
        if !(flag) {
            return Error::Range;
        }
    }
    for &flag in (child_used)[..].iter() {
        if !(flag) {
            return Error::Reference;
        }
    }
    return Error::None;
}

pub fn word(bytes: &[u8], offset: i64) -> i64 {
    let mut n: i64 = 0i64;
    for i in 0i64..(4i64) {
        n |= (((bytes[((offset).wrapping_add(i)) as usize]) as i64)).wrapping_shl(((8i64).wrapping_mul(i)) as u32);
    }
    return n;
}

pub fn layout(bytes: &[u8]) -> Layout {
    let mut functions: i64 = (32i64).wrapping_add(word(bytes, 8i64));
    let mut constants: i64 = (functions).wrapping_add((word(bytes, 12i64)).wrapping_mul(60i64));
    let mut children: i64 = (constants).wrapping_add((word(bytes, 16i64)).wrapping_mul(12i64));
    let mut instructions: i64 = (children).wrapping_add((word(bytes, 20i64)).wrapping_mul(4i64));
    let mut units: i64 = (instructions).wrapping_add((word(bytes, 24i64)).wrapping_mul(20i64));
    let mut tail: i64 = (units).wrapping_add((word(bytes, 28i64)).wrapping_mul(2i64));
    if ((tail < 0i64) || (tail > (((bytes).len() as i64)).wrapping_sub(12i64))) {
        return Layout { source: 32i64, functions: functions, constants: constants, children: children, instructions: instructions, units: units, tail: tail, sites: (tail).wrapping_add(12i64), sources: (tail).wrapping_add(12i64), records: (tail).wrapping_add(12i64), patterns: (tail).wrapping_add(12i64), end: (tail).wrapping_add(12i64), };
    }
    let mut sites: i64 = (tail).wrapping_add(12i64);
    let mut sources: i64 = (sites).wrapping_add((word(bytes, tail)).wrapping_mul(20i64));
    let mut records: i64 = (sources).wrapping_add(({ let _a0 = (tail).wrapping_add(4i64); word(bytes, _a0) }).wrapping_mul(12i64));
    let mut patterns: i64 = (records).wrapping_add({ let _a1 = (tail).wrapping_add(8i64); word(bytes, _a1) });
    return Layout { source: 32i64, functions: functions, constants: constants, children: children, instructions: instructions, units: units, tail: tail, sites: sites, sources: sources, records: records, patterns: patterns, end: pattern_layout(bytes, patterns).end, };
}

pub fn pattern_layout(bytes: &[u8], at: i64) -> PatternLayout {
    if ((at < 0i64) || (at > (((bytes).len() as i64)).wrapping_sub(12i64))) {
        return PatternLayout { counts: at, rows: (at).wrapping_add(12i64), ops: (at).wrapping_add(12i64), units: (at).wrapping_add(12i64), end: (at).wrapping_add(12i64), };
    }
    let mut rows: i64 = (at).wrapping_add(12i64);
    let mut ops: i64 = (rows).wrapping_add(((word(bytes, at)).wrapping_mul(11i64)).wrapping_mul(4i64));
    let mut units: i64 = (ops).wrapping_add(({ let _a0 = (at).wrapping_add(4i64); word(bytes, _a0) }).wrapping_mul(20i64));
    return PatternLayout { counts: at, rows: rows, ops: ops, units: units, end: (units).wrapping_add(({ let _a1 = (at).wrapping_add(8i64); word(bytes, _a1) }).wrapping_mul(2i64)), };
}

pub fn source_text(bytes: &[u8]) -> bool {
    let mut remaining: i64 = 0i64;
    let mut cp: i64 = 0i64;
    let mut minimum: i64 = 0i64;
    let mut high: bool = false;
    for &byte in (bytes)[..].iter() {
        if (remaining == 0i64) {
            if (byte < 128u8) {
                high = false;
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
            if (remaining == 0i64) {
                if (((cp < minimum) || (cp > 1114111i64)) || ((high && (cp >= 56320i64)) && (cp <= 57343i64))) {
                    return false;
                }
                high = ((cp >= 55296i64) && (cp <= 56319i64));
            }
        }
    }
    return (remaining == 0i64);
}

pub const fn range(start: i64, length: i64, count: i64) -> bool {
    return ((start <= count) && (length <= (count).wrapping_sub(start)));
}

pub fn unit(bytes: &[u8], units: i64, index: i64) -> i64 {
    return (((bytes[((units).wrapping_add((index).wrapping_mul(2i64))) as usize]) as i64) | (((bytes[(((units).wrapping_add((index).wrapping_mul(2i64))).wrapping_add(1i64)) as usize]) as i64)).wrapping_shl((8i64) as u32));
}

pub fn site_sources_valid(bytes: &[u8], mut l: Layout, start: i64, count: i64) -> bool {
    let mut last: i64 = -1i64;
    let mut receivers: i64 = 0i64;
    for j in 0i64..(count) {
        let mut at: i64 = (l.sources).wrapping_add(((start).wrapping_add(j)).wrapping_mul(12i64));
        let mut kind: i64 = word(bytes, at);
        let mut index: i64 = { let _a0 = (at).wrapping_add(4i64); word(bytes, _a0) };
        let mut role_word: i64 = { let _a1 = (at).wrapping_add(8i64); word(bytes, _a1) };
        let mut role: i64 = (role_word & 255i64);
        let mut cell: bool = ((role_word & 256i64) != 0i64);
        if ((((kind > 5i64) || ((role_word & -512i64) != 0i64)) || (role > 5i64)) || (role < last)) {
            return false;
        }
        if (((role == last) && (role != 0i64)) && (role != 3i64)) {
            return false;
        }
        if ((cell && (role != 0i64)) && (role != 5i64)) {
            return false;
        }
        if ((((kind != 0i64) && (kind != 1i64)) && (index != 0i64)) || (index > 65535i64)) {
            return false;
        }
        if (role == 1i64) {
            receivers = (receivers).wrapping_add(1i64);
        }
        last = role;
    }
    return (receivers == 1i64);
}

pub fn validate_patterns(bytes: &[u8], mut p: PatternLayout, ni: i64, image: bool) -> Error {
    if ((p.counts < 0i64) || (p.rows > ((bytes).len() as i64))) {
        return Error::Truncated;
    }
    let mut np: i64 = { let _a0 = p.counts; word(bytes, _a0) };
    let mut nops: i64 = { let _a1 = (p.counts).wrapping_add(4i64); word(bytes, _a1) };
    let mut nu: i64 = { let _a2 = (p.counts).wrapping_add(8i64); word(bytes, _a2) };
    if (((np > 16777216i64) || (nops > 16777216i64)) || (nu > 16777216i64)) {
        return Error::Limits;
    }
    if (p.end > ((bytes).len() as i64)) {
        return Error::Truncated;
    }
    if (p.end < ((bytes).len() as i64)) {
        return Error::Trailing;
    }
    if (!(image) && (np != 1i64)) {
        return Error::Range;
    }
    let mut ops: i64 = 0i64;
    let mut units: i64 = 0i64;
    let mut previous: i64 = -1i64;
    let mut run: bbp_rt::ArenaVec<PatternOp> = bbp_rt::ArenaVec::new();
    let mut text: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    for i in 0i64..(nops) {
        if ({ let _a3 = (p.ops).wrapping_add((i).wrapping_mul(20i64)); word(bytes, _a3) } > 65535i64) {
            return Error::Operation;
        }
    }
    for r in 0i64..(np) {
        let mut at: i64 = (p.rows).wrapping_add(((r).wrapping_mul(11i64)).wrapping_mul(4i64));
        if (({ let _a4 = (at).wrapping_add(4i64); word(bytes, _a4) } > 255i64) || ({ let _a5 = (at).wrapping_add(8i64); word(bytes, _a5) } > 3i64)) {
            return Error::Operation;
        }
        let mut x: Pattern = pattern_at(bytes, p, r);
        if ((image && ((!(x.literal) || (((x.op) as i64) <= previous)) || (((x.op) as i64) >= ni))) || (!(image) && x.literal)) {
            return Error::Reference;
        }
        previous = ((x.op) as i64);
        let mut total: i64 = ((((x.instructions).wrapping_add(x.members)).wrapping_add(x.names)) as i64);
        if ((((((x.start) as i64) != ops) || (((x.units) as i64) != units)) || !(range(ops, total, nops))) || !(range(units, ((x.unit_count) as i64), nu))) {
            return Error::Range;
        }
        (run).clear();
        for i in 0i64..(total) {
            { let _pv6 = { let _a7 = (ops).wrapping_add(i); pattern_op(bytes, p, _a7) }; (run).push(_pv6) };
        }
        (text).clear();
        for i in 0u32..(x.unit_count) {
            { let _pv8 = (({ let _a9 = p.units; let _a10 = (units).wrapping_add(((i) as i64)); unit(bytes, _a9, _a10) }) as u16); (text).push(_pv8) };
        }
        if !(pattern_valid(x, &(run)[..], &(text)[..])) {
            return Error::Operation;
        }
        ops = (ops).wrapping_add(total);
        units = (units).wrapping_add(((x.unit_count) as i64));
    }
    if ((ops != nops) || (units != nu)) {
        return Error::Range;
    }
    return Error::None;
}

pub fn pattern_at(bytes: &[u8], mut p: PatternLayout, r: i64) -> Pattern {
    let mut at: i64 = (p.rows).wrapping_add(((r).wrapping_mul(11i64)).wrapping_mul(4i64));
    return Pattern { op: ((word(bytes, at)) as u32), literal: (word(bytes, at) != 4294967295i64), flags: (({ let _a0 = (at).wrapping_add(4i64); word(bytes, _a0) }) as u8), failure: (({ let _a1 = (at).wrapping_add(8i64); word(bytes, _a1) }) as u8), captures: (({ let _a2 = (at).wrapping_add(12i64); word(bytes, _a2) }) as u32), repeats: (({ let _a3 = (at).wrapping_add(16i64); word(bytes, _a3) }) as u32), start: (({ let _a4 = (at).wrapping_add(20i64); word(bytes, _a4) }) as u32), instructions: (({ let _a5 = (at).wrapping_add(24i64); word(bytes, _a5) }) as u32), members: (({ let _a6 = (at).wrapping_add(28i64); word(bytes, _a6) }) as u32), names: (({ let _a7 = (at).wrapping_add(32i64); word(bytes, _a7) }) as u32), units: (({ let _a8 = (at).wrapping_add(36i64); word(bytes, _a8) }) as u32), unit_count: (({ let _a9 = (at).wrapping_add(40i64); word(bytes, _a9) }) as u32), };
}

pub fn pattern_op(bytes: &[u8], mut p: PatternLayout, i: i64) -> PatternOp {
    let mut at: i64 = (p.ops).wrapping_add((i).wrapping_mul(20i64));
    let mut head: i64 = word(bytes, at);
    return PatternOp { kind: (((head & 255i64)) as u8), flags: ((((head).wrapping_shr((8i64) as u32) & 255i64)) as u8), a: (({ let _a0 = (at).wrapping_add(4i64); word(bytes, _a0) }) as u32), b: (({ let _a1 = (at).wrapping_add(8i64); word(bytes, _a1) }) as u32), c: (({ let _a2 = (at).wrapping_add(12i64); word(bytes, _a2) }) as u32), d: (({ let _a3 = (at).wrapping_add(16i64); word(bytes, _a3) }) as u32), };
}

pub fn pattern_valid(mut p: Pattern, ops: &[PatternOp], units: &[u16]) -> bool {
    if (((p.flags & 32u8) != 0u8) && ((p.flags & 64u8) != 0u8)) {
        return false;
    }
    if (p.failure != 0u8) {
        return ((((((((p.failure <= 3u8) && (p.captures == 0u32)) && (p.repeats == 0u32)) && (p.instructions == 0u32)) && (p.members == 0u32)) && (p.names == 0u32)) && (((ops).len() as i64) == 0i64)) && (((units).len() as i64) == ((p.unit_count) as i64)));
    }
    let mut n: i64 = ((p.instructions) as i64);
    let mut members: i64 = ((p.members) as i64);
    let mut captures: i64 = ((p.captures) as i64);
    let mut repeats: i64 = ((p.repeats) as i64);
    if (((((((n == 0i64) || (captures == 0i64)) || (((p.names) as i64) != (captures).wrapping_sub(1i64))) || (((ops).len() as i64) != (((n).wrapping_add(members)).wrapping_add(captures)).wrapping_sub(1i64))) || (((units).len() as i64) != ((p.unit_count) as i64))) || (captures > 1048576i64)) || (repeats > 1048576i64)) {
        return false;
    }
    if (((ops[((n).wrapping_sub(1i64)) as usize].kind) as i64) != 16i64) {
        return false;
    }
    let mut set_rows: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
    for (_i0, &x) in (ops)[..].iter().enumerate() {
        let i: i64 = _i0 as i64;
        let mut raw: i64 = ((x.kind) as i64);
        let mut a: i64 = ((x.a) as i64);
        let mut b: i64 = ((x.b) as i64);
        let mut c: i64 = ((x.c) as i64);
        let mut d: i64 = ((x.d) as i64);
        if (i < n) {
            let mut kind: i64 = match raw {
                21i64 => 0i64,
                22i64 => 1i64,
                23i64 => 2i64,
                27i64 => 26i64,
                24i64 => 4i64,
                25i64 => 6i64,
                _ => raw,
            };
            if (((kind > 16i64) && (kind != 26i64)) || ((((x.flags) as i64) & !(op_flags(kind))) != 0i64)) {
                return false;
            }
            let mut ok: bool = match kind {
                0i64 => ((((a <= 1114111i64) && (b == 0i64)) && (c == 0i64)) && (d == 0i64)),
                26i64 => {
                    if (((((((p.flags & 64u8) == 0u8) || (a < n)) || (b == 0i64)) || (b > ((n).wrapping_add(members)).wrapping_sub(a))) || (c != 0i64)) || (d != 0i64)) {
                        return false;
                    }
                    if (((set_rows).len() as i64) == 0i64) {
                        (set_rows).resize_with_val((members) as usize, false);
                    }
                    valid_set(&(ops)[(a) as usize..((a).wrapping_add(b)) as usize], &mut (set_rows)[((a).wrapping_sub(n)) as usize..(((a).wrapping_add(b)).wrapping_sub(n)) as usize])
                },
                2i64 | 4i64 => {
                    let mut fits: bool = (((((a >= n) && (b <= ((n).wrapping_add(members)).wrapping_sub(a))) && (c == 0i64)) && (d == 0i64)) && ((kind == 2i64) || (b > 0i64)));
                    if fits {
                        for &m in (&(ops)[(a) as usize..((a).wrapping_add(b)) as usize])[..].iter() {
                            let mut mk: i64 = ((m.kind) as i64);
                            if if (kind == 2i64) {
                                ((mk != 17i64) && (mk != 18i64))
                            } else { (mk != 19i64) } {
                                fits = false;
                            }
                        }
                    }
                    fits
                },
                3i64 => ((((a <= 3i64) && (b == 0i64)) && (c == 0i64)) && (d == 0i64)),
                5i64 | 6i64 => (((((a >= 1i64) && (a < captures)) && (b == 0i64)) && (c == 0i64)) && (d == 0i64)),
                7i64 => (((((a >= 1i64) && (a <= b)) && (b < captures)) && (c == 0i64)) && (d == 0i64)),
                8i64 | 9i64 | 14i64 => ((((a < n) && (b == 0i64)) && (c == 0i64)) && (d == 0i64)),
                10i64 | 12i64 => ((((a < repeats) && (b == 0i64)) && (c == 0i64)) && (d == 0i64)),
                11i64 => ((((a < repeats) && (b <= c)) && (d < n)) && ((i).wrapping_add(1i64) < n)),
                13i64 => (((a < repeats) && (c < n)) && (d == 0i64)),
                _ => ((((a == 0i64) && (b == 0i64)) && (c == 0i64)) && (d == 0i64)),
            };
            if !(ok) {
                return false;
            }
        } else if (i < (n).wrapping_add(members)) {
            if ((((set_rows).len() as i64) != 0i64) && set_rows[((i).wrapping_sub(n)) as usize]) {
                continue;
            }
            if (((x.flags != 0u8) || (c != 0i64)) || (d != 0i64)) {
                return false;
            }
            let mut ok: bool = match raw {
                17i64 => ((a <= b) && (b <= 1114111i64)),
                18i64 => ((a <= 5i64) && (b == 0i64)),
                19i64 => (((a >= 1i64) && (a < captures)) && (b == 0i64)),
                _ => false,
            };
            if !(ok) {
                return false;
            }
        } else if ((((((raw != 20i64) || (x.flags != 0u8)) || (d != 0i64)) || (c > 1i64)) || ((c == 0i64) && ((a != 0i64) || (b != 0i64)))) || !(range(a, b, ((units).len() as i64)))) {
            return false;
        }
    }
    return true;
}

pub fn op_flags(kind: i64) -> i64 {
    return match kind {
        0i64 | 4i64 | 26i64 => 1i64,
        1i64 => 4i64,
        2i64 => 9i64,
        3i64 => 3i64,
        11i64 => 16i64,
        14i64 => 32i64,
        _ => 0i64,
    };
}

pub fn valid_set(rows: &[PatternOp], owned: &mut [bool]) -> bool {
    for flag in (owned)[..].iter_mut() {
        if (*flag) {
            return false;
        }
        *flag = true;
    }
    let mut strings: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
    let mut i: i64 = 0i64;
    while (i < ((rows).len() as i64)) {
        let mut x: PatternOp = rows[(i) as usize];
        i = (i).wrapping_add(1i64);
        let mut k: i64 = ((x.kind) as i64);
        let mut a: i64 = ((x.a) as i64);
        if ((((x.flags != 0u8) || (x.c != 0u32)) || (x.d != 0u32)) || ((k != 17i64) && (x.b != 0u32))) {
            return false;
        }
        match k {
            17i64 => {
                if ((a > ((x.b) as i64)) || (x.b > 1114111u32)) {
                    return false;
                }
                (strings).push(false);
            },
            18i64 => {
                if (a > 5i64) {
                    return false;
                }
                (strings).push(false);
            },
            31i64 => {
                if (a >= 7i64) {
                    return false;
                }
                (strings).push(true);
            },
            29i64 | 28i64 => {
                if (a > (((rows).len() as i64)).wrapping_sub(i)) {
                    return false;
                }
                let mut last: i64 = -1i64;
                for &row in (&(rows)[(i) as usize..((i).wrapping_add(a)) as usize])[..].iter() {
                    if (((row.flags != 0u8) || (row.c != 0u32)) || (row.d != 0u32)) {
                        return false;
                    }
                    if (k == 29i64) {
                        if (((row.kind != 30u8) || (row.a > 1114111u32)) || (row.b != 0u32)) {
                            return false;
                        }
                    } else {
                        if ((((row.kind != 17u8) || (((row.a) as i64) <= last)) || (row.a > row.b)) || (row.b > 1114111u32)) {
                            return false;
                        }
                        last = ((row.b) as i64);
                    }
                }
                { let _pv0 = ((k == 29i64) && (a != 1i64)); (strings).push(_pv0) };
                i = (i).wrapping_add(a);
            },
            35i64 => if (((a != 0i64) || (((strings).len() as i64) == 0i64)) || bbp_rt::idx_nobc(&(strings)[..], ((((strings).len() as i64)).wrapping_sub(1i64)) as usize)) {
                return false;
            },
            32i64 | 34i64 | 33i64 => {
                if ((a != 0i64) || (((strings).len() as i64) < 2i64)) {
                    return false;
                }
                let mut right: bool = (strings).pop_nobc();
                let mut left: bool = (strings).pop_nobc();
                { let _pv1 = if (k == 32i64) {
                    (left || right)
                } else if (k == 33i64) {
                    (left && right)
                } else { left }; (strings).push(_pv1) };
            },
            _ => {
                return false;
            },
        }
    }
    return (((strings).len() as i64) == 1i64);
}

pub fn boundary(source: &[u8], offset: i64) -> bool {
    return ((offset <= ((source).len() as i64)) && ((offset == ((source).len() as i64)) || ((source[(offset) as usize] & 192u8) != 128u8)));
}

pub fn site_row(bytes: &[u8], mut l: Layout, op: i64) -> i64 {
    let mut lo: i64 = 0i64;
    let mut hi: i64 = { let _a0 = l.tail; word(bytes, _a0) };
    while (lo < hi) {
        let mut mid: i64 = (lo).wrapping_add(((hi).wrapping_sub(lo) / 2i64));
        if ({ let _a1 = (l.sites).wrapping_add((mid).wrapping_mul(20i64)); word(bytes, _a1) } < op) {
            lo = (mid).wrapping_add(1i64);
        } else {
            hi = mid;
        }
    }
    return if ((lo < { let _a2 = l.tail; word(bytes, _a2) }) && ({ let _a3 = (l.sites).wrapping_add((lo).wrapping_mul(20i64)); word(bytes, _a3) } == op)) {
        lo
    } else { -1i64 };
}

pub fn selector(op: i64, arg: i64) -> bool {
    let mut count: i64 = crate::export_schema::export_selector_count(op);
    return ((count < 0i64) || (arg < count));
}

pub fn branch(bytes: &[u8], base: i64, count: i64, target: i64) -> bool {
    let mut lo: i64 = 0i64;
    let mut hi: i64 = count;
    while (lo < hi) {
        let mut mid: i64 = (lo).wrapping_add(((hi).wrapping_sub(lo) / 2i64));
        let mut offset: i64 = { let _a0 = ((base).wrapping_add((mid).wrapping_mul(20i64))).wrapping_add(16i64); word(bytes, _a0) };
        if (offset < target) {
            lo = (mid).wrapping_add(1i64);
        } else {
            hi = mid;
        }
    }
    return ((lo < count) && ({ let _a1 = ((base).wrapping_add((lo).wrapping_mul(20i64))).wrapping_add(16i64); word(bytes, _a1) } == target));
}

pub fn literal_pattern(bytes: &[u8], mut p: PatternLayout, op: i64) -> i64 {
    let mut lo: i64 = 0i64;
    let mut hi: i64 = { let _a0 = p.counts; word(bytes, _a0) };
    while (lo < hi) {
        let mut mid: i64 = (lo).wrapping_add(((hi).wrapping_sub(lo) / 2i64));
        if ({ let _a1 = (p.rows).wrapping_add(((mid).wrapping_mul(11i64)).wrapping_mul(4i64)); word(bytes, _a1) } < op) {
            lo = (mid).wrapping_add(1i64);
        } else {
            hi = mid;
        }
    }
    return if ((lo < { let _a2 = p.counts; word(bytes, _a2) }) && ({ let _a3 = (p.rows).wrapping_add(((lo).wrapping_mul(11i64)).wrapping_mul(4i64)); word(bytes, _a3) } == op)) {
        lo
    } else { -1i64 };
}

