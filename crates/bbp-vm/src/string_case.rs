// Emitted from crates/big-boy-pants-js/src/string_case.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub const string_pc__LocaleLength: i64 = 21i64;
pub const string_pc__LocaleElement: i64 = 22i64;
pub const string_pc__LocalePresent: i64 = 23i64;
pub const string_pc__LocaleValue: i64 = 24i64;
pub const case_rules__Root: i64 = 0i64;
pub const case_rules__Turkic: i64 = 1i64;
pub const case_rules__Lithuanian: i64 = 2i64;
pub const normal_form__Nfc: i64 = 0i64;
pub const normal_form__Nfd: i64 = 1i64;
pub const normal_form__Nfkc: i64 = 2i64;
pub const normal_form__Nfkd: i64 = 3i64;

#[inline(always)]
pub fn string_locale_case(mut b: crate::realm::Builtin) -> bool {
    return ((b == crate::realm::Builtin::StringPrototypeToLocaleUpperCase) || (b == crate::realm::Builtin::StringPrototypeToLocaleLowerCase));
}

pub fn start_locale_case(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) {
    
    let mut s: crate::value::Value = crate::string_methods::string_receiver(job, b, receiver);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut locales: crate::value::Value = { let _a0 = crate::realm::arg(args, 0i64); crate::source_vm::form_value(job.heap, _a0) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    (job.operands).truncate_checked((base) as usize);
    if !(crate::value::is_object(locales)) {
        if crate::value::is_null(locales) {
            crate::realm::type_error(job, b"locales cannot be null" as &[u8]);
            return;
        }
        let mut rules: i64 = if crate::value::is_string(locales) {
            case_locale_rules(job, locales)
        } else { 0i64 };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        let mut r: crate::value::Value = { let _a1 = string_lowers(b); string_case(job, s, _a1, rules) };
        if (job.heap.fault == crate::source_vm::Fault::None) {
            crate::source_vm::deliver(job, r);
        }
        return;
    }
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    { let _pv2 = crate::source_vm::Frame { function: -1i64, pc: 21i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::js_undefined(), receiver: s, argument_count: 0i64, input: locales, output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::StringMethod { which: b, }, }; (job.frames).push(_pv2) };
    crate::array_methods::get_named(job, b, locales, b"length" as &[u8]);
}

pub fn case_locale_rules(job: &mut crate::source_vm::Job<'_>, mut tag: crate::value::Value) -> i64 {
    
    let mut len: i64 = crate::source_vm::str_len(&*(job.heap), tag);
    let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    if (len < 512i64) {
        if !(crate::source_vm::charge(job.heap, len)) {
            return -1i64;
        }
        crate::source_vm::append_utf16(&*(job.heap), tag, &mut units);
    }
    let mut n: i64 = crate::language_tag::language_subtag(&(units)[..]);
    if (n < 0i64) {
        crate::array_copy::range_error(job, b"invalid language tag" as &[u8]);
        return -1i64;
    }
    if (n != 2i64) {
        return 0i64;
    }
    let mut a: u16 = (units[(0i64) as usize] | 32u16);
    let mut z: u16 = (units[(1i64) as usize] | 32u16);
    if (((a == 116u16) && (z == 114u16)) || ((a == 97u16) && (z == 122u16))) {
        return 1i64;
    }
    if ((a == 108u16) && (z == 116u16)) {
        return 2i64;
    }
    return 0i64;
}

#[inline(always)]
pub fn string_lowers(mut b: crate::realm::Builtin) -> bool {
    return ((b == crate::realm::Builtin::StringPrototypeToLowerCase) || (b == crate::realm::Builtin::StringPrototypeToLocaleLowerCase));
}

pub fn string_case(job: &mut crate::source_vm::Job<'_>, mut s: crate::value::Value, lower: bool, rules: i64) -> crate::value::Value {
    
    let mut len: i64 = crate::source_vm::str_len(&*(job.heap), s);
    if !(crate::source_vm::charge(job.heap, len)) {
        return crate::value::js_undefined();
    }
    let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    crate::source_vm::append_utf16(&*(job.heap), s, &mut units);
    let mut points: bbp_rt::ArenaVec<u32> = bbp_rt::ArenaVec::new();
    code_points(&(units)[..], &mut points);
    let mut n: i64 = ((points).len() as i64);
    let mut out: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    let mut skip: i64 = -1i64;
    let mut through: i64 = 0i64;
    for at in 0i64..(n) {
        let mut c: i64 = ((bbp_rt::idx_nobc(&(points)[..], (at) as usize)) as i64);
        if (at == skip) {
            skip = -1i64;
            continue;
        }
        if (at < through) {
            put_point(&mut out, c);
            continue;
        }
        if (lower && (c == 931i64)) {
            let mut last: bool = final_sigma(job.heap, &(points)[..], at);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return crate::value::js_undefined();
            }
            { let _a0 = if last {
                962i64
            } else { 963i64 }; put_point(&mut out, _a0) };
        } else if ((lower && (((rules == 1i64) && (c == 73i64)) || ((rules == 2i64) && (((c == 73i64) || (c == 74i64)) || (c == 302i64))))) || ((!(lower) && (rules == 2i64)) && unicode_soft_dotted(c))) {
            let mut look: i64 = (at).wrapping_add(1i64);
            let mut blocked: bool = false;
            let mut dot: bool = false;
            while ((look < n) && unicode_case_ignorable(((bbp_rt::idx_nobc(&(points)[..], (look) as usize)) as i64))) {
                if !(crate::source_vm::charge(job.heap, 1i64)) {
                    return crate::value::js_undefined();
                }
                let mut d: i64 = ((bbp_rt::idx_nobc(&(points)[..], (look) as usize)) as i64);
                if ((d == 775i64) && ((rules == 1i64) || !(lower))) {
                    if !(blocked) {
                        skip = look;
                    }
                    break;
                }
                if (unicode_class(d) == 230i64) {
                    if (lower && (rules != 1i64)) {
                        dot = true;
                        break;
                    }
                    if (rules == 1i64) {
                        blocked = true;
                    }
                }
                look = (look).wrapping_add(1i64);
            }
            if ((skip >= 0i64) || !(lower)) {
                through = look;
            }
            if (rules == 1i64) {
                { let _a1 = if (skip >= 0i64) {
                    105i64
                } else { 305i64 }; put_point(&mut out, _a1) };
            } else {
                case_default(&mut out, lower, c);
                if dot {
                    put_point(&mut out, 775i64);
                }
            }
        } else if (((rules == 1i64) && lower) && (c == 304i64)) {
            put_point(&mut out, 105i64);
        } else if (((rules == 1i64) && !(lower)) && (c == 105i64)) {
            put_point(&mut out, 304i64);
        } else if (((rules == 2i64) && lower) && (((c == 204i64) || (c == 205i64)) || (c == 296i64))) {
            put_point(&mut out, 105i64);
            put_point(&mut out, 775i64);
            { let _a2 = if (c == 204i64) {
                768i64
            } else if (c == 205i64) {
                769i64
            } else { 771i64 }; put_point(&mut out, _a2) };
        } else {
            case_default(&mut out, lower, c);
        }
    }
    if !({ let _a3 = ((((out).len() as i64)) as f64); crate::string_methods::string_result_room(job, _a3) }) {
        return crate::value::js_undefined();
    }
    return crate::source_vm::import_text(job.heap, &(out)[..]);
}

pub fn code_points(units: &[u16], out: &mut bbp_rt::ArenaVec<u32>) {
    let mut i: i64 = 0i64;
    while (i < ((units).len() as i64)) {
        let mut c: i64 = ((bbp_rt::idx_nobc(&(units)[..], (i) as usize)) as i64);
        i = (i).wrapping_add(1i64);
        if ((crate::string_methods::string_lead(c) && (i < ((units).len() as i64))) && crate::string_methods::string_trail(((bbp_rt::idx_nobc(&(units)[..], (i) as usize)) as i64))) {
            c = (((65536i64).wrapping_add(((c).wrapping_sub(55296i64)).wrapping_shl((10i64) as u32))).wrapping_add(((bbp_rt::idx_nobc(&(units)[..], (i) as usize)) as i64))).wrapping_sub(56320i64);
            i = (i).wrapping_add(1i64);
        }
        { let _pv0 = ((c) as u32); (out).push(_pv0) };
    }
}

pub fn put_point(out: &mut bbp_rt::ArenaVec<u16>, c: i64) {
    if (c > 65535i64) {
        { let _pv0 = (((55296i64).wrapping_add(((c).wrapping_sub(65536i64)).wrapping_shr((10i64) as u32))) as u16); (out).push(_pv0) };
        { let _pv1 = (((56320i64).wrapping_add(((c).wrapping_sub(65536i64) & 1023i64))) as u16); (out).push(_pv1) };
    } else {
        { let _pv2 = ((c) as u16); (out).push(_pv2) };
    }
}

pub fn final_sigma(heap: &mut crate::source_vm::Heap, points: &[u32], at: i64) -> bool {
    let mut before: bool = false;
    let mut k: i64 = (at).wrapping_sub(1i64);
    while (k >= 0i64) {
        if !(crate::source_vm::charge(heap, 1i64)) {
            return false;
        }
        if !(unicode_case_ignorable(((points[(k) as usize]) as i64))) {
            before = unicode_cased(((bbp_rt::idx_nobc(&(points)[..], (k) as usize)) as i64));
            break;
        }
        k = (k).wrapping_sub(1i64);
    }
    if !(before) {
        return false;
    }
    k = (at).wrapping_add(1i64);
    while (k < ((points).len() as i64)) {
        if !(crate::source_vm::charge(heap, 1i64)) {
            return false;
        }
        if !(unicode_case_ignorable(((points[(k) as usize]) as i64))) {
            return !(unicode_cased(((bbp_rt::idx_nobc(&(points)[..], (k) as usize)) as i64)));
        }
        k = (k).wrapping_add(1i64);
    }
    return true;
}

pub fn unicode_case_ignorable(c: i64) -> bool {
    return unicode_in(&(crate::unicode_data::unicode__CASE_IGNORABLE_FIRST)[..], &(crate::unicode_data::unicode__CASE_IGNORABLE_LAST)[..], c);
}

pub fn unicode_in(first: &[u32], last: &[u32], c: i64) -> bool {
    let mut lo: i64 = 0i64;
    let mut hi: i64 = ((last).len() as i64);
    while (lo < hi) {
        let mut mid: i64 = (lo).wrapping_add(((hi).wrapping_sub(lo) / 2i64));
        if (((last[(mid) as usize]) as i64) < c) {
            lo = (mid).wrapping_add(1i64);
        } else {
            hi = mid;
        }
    }
    return ((lo < ((last).len() as i64)) && (((first[(lo) as usize]) as i64) <= c));
}

pub fn unicode_cased(c: i64) -> bool {
    return unicode_in(&(crate::unicode_data::unicode__CASED_FIRST)[..], &(crate::unicode_data::unicode__CASED_LAST)[..], c);
}

pub fn unicode_soft_dotted(c: i64) -> bool {
    return unicode_in(&(crate::unicode_data::unicode__SOFT_DOTTED_FIRST)[..], &(crate::unicode_data::unicode__SOFT_DOTTED_LAST)[..], c);
}

pub fn unicode_class(c: i64) -> i64 {
    let mut i: i64 = unicode_row(&(crate::unicode_data::unicode__CLASS_CODES)[..], c);
    return if (i < 0i64) {
        0i64
    } else { ((crate::unicode_data::unicode__CLASSES[(i) as usize]) as i64) };
}

pub fn unicode_row(codes: &[u32], c: i64) -> i64 {
    let mut lo: i64 = 0i64;
    let mut hi: i64 = ((codes).len() as i64);
    while (lo < hi) {
        let mut mid: i64 = (lo).wrapping_add(((hi).wrapping_sub(lo) / 2i64));
        if (((codes[(mid) as usize]) as i64) < c) {
            lo = (mid).wrapping_add(1i64);
        } else {
            hi = mid;
        }
    }
    return if ((lo < ((codes).len() as i64)) && (((bbp_rt::idx_nobc(&(codes)[..], (lo) as usize)) as i64) == c)) {
        lo
    } else { -1i64 };
}

pub fn case_default(out: &mut bbp_rt::ArenaVec<u16>, lower: bool, c: i64) {
    if (c < 128i64) {
        { let _pv0 = ((if ((lower && (c >= 65i64)) && (c <= 90i64)) {
            (c).wrapping_add(32i64)
        } else if ((!(lower) && (c >= 97i64)) && (c <= 122i64)) {
            (c).wrapping_sub(32i64)
        } else { c }) as u16); (out).push(_pv0) };
        return;
    }
    let mut mapped: bool = if lower {
        mapped_units(&(crate::unicode_data::unicode__LOWER_CODES)[..], &(crate::unicode_data::unicode__LOWER_STARTS)[..], &(crate::unicode_data::unicode__LOWER_RUN)[..], c, out)
    } else { mapped_units(&(crate::unicode_data::unicode__UPPER_CODES)[..], &(crate::unicode_data::unicode__UPPER_STARTS)[..], &(crate::unicode_data::unicode__UPPER_RUN)[..], c, out) };
    if !(mapped) {
        put_point(out, c);
    }
}

pub fn mapped_units(codes: &[u32], starts: &[u16], run: &[u32], c: i64, out: &mut bbp_rt::ArenaVec<u16>) -> bool {
    let mut i: i64 = unicode_row(codes, c);
    if (i < 0i64) {
        return false;
    }
    for k in (((starts[(i) as usize]) as i64))..(((starts[((i).wrapping_add(1i64)) as usize]) as i64)) {
        { let _a0 = ((run[(k) as usize]) as i64); put_point(out, _a0) };
    }
    return true;
}

pub fn string_case_builtin(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value]) -> crate::value::Value {
    
    let mut s: crate::value::Value = crate::string_methods::string_receiver(job, b, receiver);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (b != crate::realm::Builtin::StringPrototypeNormalize) {
        return { let _a0 = string_lowers(b); string_case(job, s, _a0, 0i64) };
    }
    let mut f: crate::value::Value = { let _a1 = crate::realm::arg(args, 0i64); crate::source_vm::form_value(job.heap, _a1) };
    if crate::value::is_undefined(f) {
        return string_normalize(job, s, 0i64);
    }
    let mut text: crate::value::Value = crate::realm::primitive_string(job, b, f);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut form: i64 = normal_form_named(&*(job.heap), text);
    if (form < 0i64) {
        crate::array_copy::range_error(job, b"invalid normalization form" as &[u8]);
        return crate::value::js_undefined();
    }
    return string_normalize(job, s, form);
}

pub fn string_normalize(job: &mut crate::source_vm::Job<'_>, mut s: crate::value::Value, form: i64) -> crate::value::Value {
    
    let mut len: i64 = crate::source_vm::str_len(&*(job.heap), s);
    if !(crate::source_vm::charge(job.heap, len)) {
        return crate::value::js_undefined();
    }
    let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    crate::source_vm::append_utf16(&*(job.heap), s, &mut units);
    let mut quick: i64 = if (form == 0i64) {
        768i64
    } else if (form == 1i64) {
        192i64
    } else { 160i64 };
    let mut unchanged: bool = true;
    for &u in (units)[..].iter() {
        if (((u) as i64) >= quick) {
            unchanged = false;
            break;
        }
    }
    if unchanged {
        return s;
    }
    let mut compat: bool = ((form == 2i64) || (form == 3i64));
    let mut points: bbp_rt::ArenaVec<u32> = bbp_rt::ArenaVec::new();
    let mut size: i64 = 0i64;
    let mut i: i64 = 0i64;
    while (i < ((units).len() as i64)) {
        let mut c: i64 = ((bbp_rt::idx_nobc(&(units)[..], (i) as usize)) as i64);
        i = (i).wrapping_add(1i64);
        if ((crate::string_methods::string_lead(c) && (i < ((units).len() as i64))) && crate::string_methods::string_trail(((bbp_rt::idx_nobc(&(units)[..], (i) as usize)) as i64))) {
            c = (((65536i64).wrapping_add(((c).wrapping_sub(55296i64)).wrapping_shl((10i64) as u32))).wrapping_add(((bbp_rt::idx_nobc(&(units)[..], (i) as usize)) as i64))).wrapping_sub(56320i64);
            i = (i).wrapping_add(1i64);
        }
        let mut before: i64 = ((points).len() as i64);
        let mut mapped: bool = if compat {
            mapped_points(&(crate::unicode_data::unicode__NFKD_CODES)[..], &(crate::unicode_data::unicode__NFKD_STARTS)[..], &(crate::unicode_data::unicode__NFKD_RUN)[..], c, &mut points)
        } else { mapped_points(&(crate::unicode_data::unicode__NFD_CODES)[..], &(crate::unicode_data::unicode__NFD_STARTS)[..], &(crate::unicode_data::unicode__NFD_RUN)[..], c, &mut points) };
        if ((!(mapped) && (c >= 44032i64)) && (c <= 55203i64)) {
            let mut x: i64 = (c).wrapping_sub(44032i64);
            { let _a0 = (4352i64).wrapping_add((x / 588i64)); push_classed(&mut points, _a0) };
            { let _a1 = (4449i64).wrapping_add((bbp_rt::euclid_mod(x, 588i64) / 28i64)); push_classed(&mut points, _a1) };
            if (bbp_rt::euclid_mod(x, 28i64) != 0i64) {
                { let _a2 = (4519i64).wrapping_add(bbp_rt::euclid_mod(x, 28i64)); push_classed(&mut points, _a2) };
            }
        } else if !(mapped) {
            push_classed(&mut points, c);
        }
        for k in (before)..(((points).len() as i64)) {
            size = (size).wrapping_add(if (point_of(bbp_rt::idx_nobc(&(points)[..], (k) as usize)) > 65535i64) {
                2i64
            } else { 1i64 });
        }
        if (!({ let _a3 = (((points).len() as i64)).wrapping_sub(before); crate::source_vm::charge(job.heap, _a3) }) || !(string_case_room(job, size))) {
            return crate::value::js_undefined();
        }
    }
    let mut at: i64 = 0i64;
    while (at < ((points).len() as i64)) {
        if (class_of(points[(at) as usize]) == 0i64) {
            at = (at).wrapping_add(1i64);
            continue;
        }
        let mut end: i64 = (at).wrapping_add(1i64);
        while ((end < ((points).len() as i64)) && (class_of(bbp_rt::idx_nobc(&(points)[..], (end) as usize)) != 0i64)) {
            end = (end).wrapping_add(1i64);
        }
        if ((end).wrapping_sub(at) > 1i64) {
            if !({ let _a4 = (end).wrapping_sub(at); crate::source_vm::charge(job.heap, _a4) }) {
                return crate::value::js_undefined();
            }
            crate::gs_std_std::stable_sort__u32(&mut (points)[(at) as usize..(end) as usize]);
        }
        at = end;
    }
    if ((form == 0i64) || (form == 2i64)) {
        let mut starter: i64 = -1i64;
        let mut last: i64 = 0i64;
        let mut kept: i64 = 0i64;
        for k in 0i64..(((points).len() as i64)) {
            let mut p: u32 = bbp_rt::idx_nobc(&(points)[..], (k) as usize);
            let mut cc: i64 = class_of(p);
            let mut composed: i64 = if ((starter >= 0i64) && ((last == 0i64) || (last < cc))) {
                unicode_compose(point_of(points[(starter) as usize]), point_of(p))
            } else { -1i64 };
            if (composed >= 0i64) {
                { let _ix5 = (starter) as usize; let _rhs6 = ((composed) as u32); points[_ix5] = _rhs6; }
                continue;
            }
            if (cc == 0i64) {
                starter = kept;
            }
            points[(kept) as usize] = p;
            kept = (kept).wrapping_add(1i64);
            last = cc;
        }
        if !({ let _a7 = ((points).len() as i64); crate::source_vm::charge(job.heap, _a7) }) {
            return crate::value::js_undefined();
        }
        (points).truncate_checked((kept) as usize);
    }
    let mut out: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    for &p in (points)[..].iter() {
        { let _a8 = point_of(p); put_point(&mut out, _a8) };
    }
    if !({ let _a9 = ((((out).len() as i64)) as f64); crate::string_methods::string_result_room(job, _a9) }) {
        return crate::value::js_undefined();
    }
    return crate::source_vm::import_text(job.heap, &(out)[..]);
}

pub fn mapped_points(codes: &[u32], starts: &[u16], run: &[u32], c: i64, points: &mut bbp_rt::ArenaVec<u32>) -> bool {
    let mut i: i64 = unicode_row(codes, c);
    if (i < 0i64) {
        return false;
    }
    for k in (((starts[(i) as usize]) as i64))..(((starts[((i).wrapping_add(1i64)) as usize]) as i64)) {
        { let _a0 = ((run[(k) as usize]) as i64); push_classed(points, _a0) };
    }
    return true;
}

pub fn push_classed(points: &mut bbp_rt::ArenaVec<u32>, c: i64) {
    { let _pv0 = ((((unicode_class(c)).wrapping_shl((class_bits()) as u32) | c)) as u32); (points).push(_pv0) };
}

#[inline(always)]
pub const fn class_bits() -> i64 {
    return 21i64;
}

#[inline(always)]
pub const fn point_of(p: u32) -> i64 {
    return (((p & 2097151u32)) as i64);
}

pub fn string_case_room(job: &mut crate::source_vm::Job<'_>, units: i64) -> bool {
    if (units > crate::string_methods::max_string_length()) {
        crate::array_copy::range_error(job, b"string too long" as &[u8]);
        return false;
    }
    if !(crate::source_vm::units_fit(&*(job.heap), units)) {
        return crate::source_vm::memory(job.heap);
    }
    return true;
}

#[inline(always)]
pub const fn class_of(p: u32) -> i64 {
    return (((p) as i64)).wrapping_shr((class_bits()) as u32);
}

pub fn unicode_compose(a: i64, b: i64) -> i64 {
    if ((((a >= 4352i64) && (a < 4371i64)) && (b >= 4449i64)) && (b < 4470i64)) {
        return ((44032i64).wrapping_add(((a).wrapping_sub(4352i64)).wrapping_mul(588i64))).wrapping_add(((b).wrapping_sub(4449i64)).wrapping_mul(28i64));
    }
    if (((((a >= 44032i64) && (a <= 55203i64)) && (bbp_rt::euclid_mod((a).wrapping_sub(44032i64), 28i64) == 0i64)) && (b >= 4520i64)) && (b < 4547i64)) {
        return ((a).wrapping_add(b)).wrapping_sub(4519i64);
    }
    let mut key: u64 = ((((a) as u64)).wrapping_mul(2097152u64)).wrapping_add(((b) as u64));
    let mut lo: i64 = 0i64;
    let mut hi: i64 = 961i64;
    while (lo < hi) {
        let mut mid: i64 = (lo).wrapping_add(((hi).wrapping_sub(lo) / 2i64));
        if (crate::unicode_data::unicode__COMPOSE_PAIRS[(mid) as usize] < key) {
            lo = (mid).wrapping_add(1i64);
        } else {
            hi = mid;
        }
    }
    return if ((lo < 961i64) && (bbp_rt::idx_nobc(&(crate::unicode_data::unicode__COMPOSE_PAIRS)[..], (lo) as usize) == key)) {
        ((bbp_rt::idx_nobc(&(crate::unicode_data::unicode__COMPOSED)[..], (lo) as usize)) as i64)
    } else { -1i64 };
}

pub fn normal_form_named(heap: &crate::source_vm::Heap, mut f: crate::value::Value) -> i64 {
    let mut len: i64 = crate::source_vm::str_len(heap, f);
    if ((((len < 3i64) || (len > 4i64)) || (crate::source_vm::unit(heap, f, 0i64) != 78u16)) || (crate::source_vm::unit(heap, f, 1i64) != 70u16)) {
        return -1i64;
    }
    let mut k: bool = (len == 4i64);
    if (k && (crate::source_vm::unit(heap, f, 2i64) != 75u16)) {
        return -1i64;
    }
    let mut last: u16 = { let _a0 = (len).wrapping_sub(1i64); crate::source_vm::unit(heap, f, _a0) };
    if (last == 67u16) {
        return if k {
            2i64
        } else { 0i64 };
    }
    if (last == 68u16) {
        return if k {
            3i64
        } else { 1i64 };
    }
    return -1i64;
}

pub fn locale_case_step(job: &mut crate::source_vm::Job<'_>, mut f: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    match f.pc {
        21i64 => {
            let (mut ready, mut n) = crate::string_methods::string_number(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return;
            }
            { let _ix0 = (at) as usize; let _rhs1 = crate::value::number(crate::coerce::to_length(n)); job.frames[_ix0].callee = _rhs1; }
            job.frames[(at) as usize].index = 0i64;
            job.frames[(at) as usize].pc = 22i64;
        },
        22i64 => {
            if (((f.index) as f64) >= crate::value::num(f.callee)) {
                let mut r: crate::value::Value = { let _a2 = f.receiver; let _a3 = string_lowers(b); let _a4 = if crate::value::is_number(f.output) {
                    ((crate::value::num(f.output)) as i64)
                } else { 0i64 }; string_case(job, _a2, _a3, _a4) };
                if (job.heap.fault == crate::source_vm::Fault::None) {
                    crate::source_vm::finish_native(job, f, r);
                }
                return;
            }
            let mut key: crate::value::Value = { let _a5 = f.index; crate::source_vm::index_key(job.heap, _a5) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            let mut has: bool = { let _a6 = f.input; crate::source_vm::has_property(job.heap, _a6, key) };
            if crate::proxy::proxy_pending(&*(job.heap), 5i64) {
                job.frames[(at) as usize].pc = 23i64;
                { let _a7 = crate::value::js_undefined(); let _a8 = crate::value::js_undefined(); crate::proxy::proxy_take(job, 5i64, _a7, _a8, false) };
                return;
            }
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            locale_element(job, at, b, has);
        },
        23i64 => {
            { let _a9 = { let _a10 = (job.operands).pop_checked(); crate::source_vm::truthy(&*(job.heap), _a10) }; locale_element(job, at, b, _a9) };
        },
        24i64 => {
            let mut v: crate::value::Value = { let _a11 = job.operands[((((job.operands).len() as i64)).wrapping_sub(1i64)) as usize]; crate::source_vm::form_value(job.heap, _a11) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            if (!(crate::value::is_string(v)) && !(crate::value::is_object(v))) {
                crate::realm::type_error(job, b"locale list element must be a string or object" as &[u8]);
                return;
            }
            let (mut ready, mut tag) = crate::regexp_object::regexp_text(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return;
            }
            let mut rules: i64 = case_locale_rules(job, tag);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            if crate::value::is_undefined(f.output) {
                { let _ix12 = (at) as usize; let _rhs13 = crate::value::number(((rules) as f64)); job.frames[_ix12].output = _rhs13; }
            }
            job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
            job.frames[(at) as usize].pc = 22i64;
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
        },
    }
}

pub fn locale_element(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, present: bool) {
    
    if !(present) {
        job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
        job.frames[(at) as usize].pc = 22i64;
        return;
    }
    job.frames[(at) as usize].pc = 24i64;
    let mut key: crate::value::Value = { let _a0 = job.frames[(at) as usize].index; crate::source_vm::index_key(job.heap, _a0) };
    if (job.heap.fault == crate::source_vm::Fault::None) {
        { let _a1 = job.frames[(at) as usize].input; crate::regexp_object::get_key(job, b, _a1, key) };
    }
}

