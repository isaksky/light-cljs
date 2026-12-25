// Emitted from crates/big-boy-pants-js/src/date.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct DateFields {
    pub year: i64,
    pub month: i64,
    pub date: i64,
    pub hours: i64,
    pub minutes: i64,
    pub seconds: i64,
    pub ms: i64,
    pub weekday: i64,
}
unsafe impl bbp_rt::Pod for DateFields {}
impl Default for DateFields {
    fn default() -> Self {
        Self {
            year: 1970i64,
            month: 0i64,
            date: 1i64,
            hours: 0i64,
            minutes: 0i64,
            seconds: 0i64,
            ms: 0i64,
            weekday: 4i64,
        }
    }
}

pub const clock_mode__None: i64 = 0i64;
pub const clock_mode__System: i64 = 1i64;
pub const clock_mode__Fixed: i64 = 2i64;
pub static date_clock: bbp_rt::GlobalCell<i64> = bbp_rt::GlobalCell::new(0i64);
pub static date_clock_time: bbp_rt::GlobalCell<f64> = bbp_rt::GlobalCell::new(0.0f64);
pub const date_pc__Fields: i64 = 0i64;
pub const date_pc__Primitive: i64 = 1i64;
pub const date_pc__Prototype: i64 = 2i64;
pub const date_pc__JsonPrimitive: i64 = 3i64;
pub const date_pc__JsonMethod: i64 = 4i64;
pub const date_pc__JsonResult: i64 = 5i64;
pub const date_pc__Ordinary: i64 = 6i64;
pub const MS_PER_DAY: f64 = 86400000.0f64;
pub const MONTH_DAYS: [i64; 12] = [
    31i64, 28i64, 31i64, 30i64, 31i64, 30i64, 31i64, 31i64, 30i64, 31i64, 30i64, 31i64
];
pub const BEFORE_MONTH: [i64; 12] = [
    0i64, 31i64, 59i64, 90i64, 120i64, 151i64, 181i64, 212i64, 243i64, 273i64, 304i64, 334i64
];

pub fn date_native(mut b: crate::realm::Builtin) -> bool {
    return ((((b == crate::realm::Builtin::DateUTC) || (b == crate::realm::Builtin::DatePrototypeToJSON)) || (b == crate::realm::Builtin::DatePrototypeToPrimitive)) || date_setter(b));
}

#[inline(always)]
pub fn date_setter(mut b: crate::realm::Builtin) -> bool {
    return (setter_first(b) >= -1i64);
}

pub fn setter_first(mut b: crate::realm::Builtin) -> i64 {
    return match b {
        crate::realm::Builtin::DatePrototypeSetTime => -1i64,
        crate::realm::Builtin::DatePrototypeSetMilliseconds | crate::realm::Builtin::DatePrototypeSetUTCMilliseconds => 6i64,
        crate::realm::Builtin::DatePrototypeSetSeconds | crate::realm::Builtin::DatePrototypeSetUTCSeconds => 5i64,
        crate::realm::Builtin::DatePrototypeSetMinutes | crate::realm::Builtin::DatePrototypeSetUTCMinutes => 4i64,
        crate::realm::Builtin::DatePrototypeSetHours | crate::realm::Builtin::DatePrototypeSetUTCHours => 3i64,
        crate::realm::Builtin::DatePrototypeSetDate | crate::realm::Builtin::DatePrototypeSetUTCDate => 2i64,
        crate::realm::Builtin::DatePrototypeSetMonth | crate::realm::Builtin::DatePrototypeSetUTCMonth => 1i64,
        crate::realm::Builtin::DatePrototypeSetFullYear | crate::realm::Builtin::DatePrototypeSetUTCFullYear | crate::realm::Builtin::DatePrototypeSetYear => 0i64,
        _ => -2i64,
    };
}

pub fn start_date(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) {
    
    if (b == crate::realm::Builtin::DatePrototypeToPrimitive) {
        { let _a0 = crate::realm::arg(args, 0i64); start_date_to_primitive(job, receiver, _a0, base) };
        return;
    }
    if (b == crate::realm::Builtin::DatePrototypeToJSON) {
        let mut o: crate::value::Value = crate::realm::to_object(job, receiver);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if !(crate::source_vm::convertible(&*(job.heap), o)) {
            crate::realm::unsupported_step(job, b, b"ToPrimitive of a light-cljs runtime value" as &[u8]);
            return;
        }
        if !({ let _a1: [crate::value::Value; 1] = [o]; date_operands(job, base, &_a1[..]) }) {
            return;
        }
        if ({ let _a2 = crate::value::js_undefined(); let _a3 = crate::value::js_undefined(); date_frame(job, b, base, 3i64, 1i64, _a2, o, _a3) } < 0i64) {
            return;
        }
        { let _a4 = crate::source_vm::Hint::Number; crate::source_vm::start_convert(job, _a4, false, 1i64, 1i64) };
        return;
    }
    let mut count: i64 = crate::gs_std_std::min__i64(((args).len() as i64), 7i64);
    let mut output: crate::value::Value = crate::value::js_undefined();
    if date_setter(b) {
        let (mut ok, mut t) = this_time_value(job, receiver);
        if !(ok) {
            return;
        }
        count = crate::gs_std_std::min__i64(((args).len() as i64), setter_count(b));
        output = crate::value::number(t);
    } else if (count == 0i64) {
        { let _a5 = crate::value::number(date_nan()); date_answer(job, -1i64, base, _a5) };
        return;
    }
    if !(date_operands(job, base, &(args)[..(count) as usize])) {
        return;
    }
    let mut at: i64 = -1i64;
    if any_convertible(&*(job.heap), &(job.operands)[(base) as usize..]) {
        at = { let _a6 = crate::value::js_undefined(); let _a7 = if (b == crate::realm::Builtin::DateUTC) {
            crate::value::js_undefined()
        } else { receiver }; date_frame(job, b, base, 0i64, count, _a6, _a7, output) };
        if (at < 0i64) {
            return;
        }
    }
    if !(convert_fields(job, b, at, base, count, 0i64)) {
        return;
    }
    date_fields_done(job, b, at, base, count, receiver, output);
}

pub fn start_date_to_primitive(job: &mut crate::source_vm::Job<'_>, mut receiver: crate::value::Value, mut hint: crate::value::Value, base: i64) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::DatePrototypeToPrimitive;
    if !(crate::value::is_object(receiver)) {
        crate::realm::type_error(job, b"not an object" as &[u8]);
        return;
    }
    let mut h: crate::source_vm::Hint = crate::source_vm::Hint::Number;
    if (crate::value::is_string(hint) && (crate::source_vm::key_is(job.heap, hint, b"string" as &[u8]) || crate::source_vm::key_is(job.heap, hint, b"default" as &[u8]))) {
        h = crate::source_vm::Hint::String;
    } else if (!(crate::value::is_string(hint)) || !(crate::source_vm::key_is(job.heap, hint, b"number" as &[u8]))) {
        crate::realm::type_error(job, b"invalid hint" as &[u8]);
        return;
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if !(crate::source_vm::convertible(&*(job.heap), receiver)) {
        crate::realm::unsupported_step(job, b, b"OrdinaryToPrimitive of a light-cljs runtime value" as &[u8]);
        return;
    }
    if !({ let _a0: [crate::value::Value; 1] = [receiver]; date_operands(job, base, &_a0[..]) }) {
        return;
    }
    if ({ let _a1 = crate::value::js_undefined(); let _a2 = crate::value::js_undefined(); date_frame(job, b, base, 6i64, 1i64, _a1, receiver, _a2) } < 0i64) {
        return;
    }
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    { let _pv3 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: ((job.operands).len() as i64), callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), argument_count: 1i64, input: crate::value::js_undefined(), output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::Convert { hint: h, finish: false, count: 1u8, method: 1u8, }, }; (job.frames).push(_pv3) };
}

pub fn date_operands(job: &mut crate::source_vm::Job<'_>, base: i64, values: &[crate::value::Value]) -> bool {
    if (((values).len() as i64) > ((job.heap.limits.stack).wrapping_sub(((job.locals).len() as i64))).wrapping_sub(base)) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return false;
    }
    let mut copied: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    (copied).append_slice(&(values)[..]);
    (job.operands).truncate_checked((base) as usize);
    (job.operands).append_slice(&(&(copied)[..])[..]);
    return true;
}

pub fn date_frame(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, base: i64, pc: i64, count: i64, mut callee: crate::value::Value, mut receiver: crate::value::Value, mut output: crate::value::Value) -> i64 {
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return -1i64;
    }
    { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: pc, local_base: ((job.locals).len() as i64), operand_base: base, callee: callee, receiver: receiver, argument_count: count, input: crate::value::js_undefined(), output: output, index: 0i64, native: crate::source_vm::Native::Date { which: b, }, }; (job.frames).push(_pv0) };
    return (((job.frames).len() as i64)).wrapping_sub(1i64);
}

pub fn this_time_value(job: &mut crate::source_vm::Job<'_>, mut receiver: crate::value::Value) -> (bool, f64) {
    if !(is_date(&*(job.heap), receiver)) {
        crate::realm::type_error(job, b"not a Date object" as &[u8]);
        return (false, 0.0f64);
    }
    return (true, crate::value::num({ let _a0 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.value));
}

pub fn is_date(heap: &crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    return ((crate::value::is_object(v) && (((crate::value::id(v)) as i64) < ((heap.nodes).len() as i64))) && ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(heap, _a0) }.kind == 36i8));
}

pub fn setter_count(mut b: crate::realm::Builtin) -> i64 {
    let mut first: i64 = setter_first(b);
    if ((first < 0i64) || (b == crate::realm::Builtin::DatePrototypeSetYear)) {
        return 1i64;
    }
    return if (first <= 2i64) {
        (3i64).wrapping_sub(first)
    } else { (7i64).wrapping_sub(first) };
}

#[inline(always)]
pub fn date_nan() -> f64 {
    return f64::NAN;
}

pub fn date_answer(job: &mut crate::source_vm::Job<'_>, at: i64, base: i64, mut v: crate::value::Value) {
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if (at >= 0i64) {
        { let _a0 = job.frames[(at) as usize]; crate::source_vm::finish_native(job, _a0, v) };
        return;
    }
    (job.operands).truncate_checked((base) as usize);
    if (((job.frames).len() as i64) == 0i64) {
        crate::source_vm::deliver(job, v);
    } else {
        crate::array_methods::push_operand(job, v);
    }
}

pub fn any_convertible(heap: &crate::source_vm::Heap, values: &[crate::value::Value]) -> bool {
    for &v in (values)[..].iter() {
        if crate::source_vm::convertible(heap, v) {
            return true;
        }
    }
    return false;
}

pub fn convert_fields(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, at: i64, base: i64, count: i64, from: i64) -> bool {
    
    let mut i: i64 = from;
    while (i < count) {
        let mut v: crate::value::Value = { let _a0 = job.operands[((base).wrapping_add(i)) as usize]; crate::source_vm::form_value(job.heap, _a0) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return false;
        }
        if (crate::value::is_object(v) && crate::source_vm::convertible(&*(job.heap), v)) {
            if (at < 0i64) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return false;
            }
            job.frames[(at) as usize].index = i;
            { let _a1 = crate::source_vm::Hint::Number; let _a2 = (((job.operands).len() as i64)).wrapping_sub((base).wrapping_add(i)); crate::source_vm::start_convert(job, _a1, true, 1i64, _a2) };
            return false;
        }
        let mut n: f64 = crate::realm::primitive_number(job, b, v);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return false;
        }
        { let _ix3 = ((base).wrapping_add(i)) as usize; let _rhs4 = crate::value::number(n); job.operands[_ix3] = _rhs4; }
        i = (i).wrapping_add(1i64);
    }
    if (at >= 0i64) {
        job.frames[(at) as usize].index = count;
    }
    return true;
}

pub fn date_fields_done(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, at: i64, base: i64, count: i64, mut receiver: crate::value::Value, mut output: crate::value::Value) {
    
    if (b == crate::realm::Builtin::DateUTC) {
        let mut n: [f64; 7] = constructor_fields(&*(job), base, count);
        let (mut ok, mut t) = clipped_fields(job, b, &(n)[..]);
        if ok {
            { let _a0 = crate::value::number(t); date_answer(job, at, base, _a0) };
        }
        return;
    }
    if (b == crate::realm::Builtin::Date) {
        let mut n: [f64; 7] = constructor_fields(&*(job), base, count);
        let (mut ok, mut t) = clipped_fields(job, b, &(n)[..]);
        if ok {
            { let _a1 = job.frames[(at) as usize].callee; date_prototype_step(job, at, base, _a1, t) };
        }
        return;
    }
    let mut first: i64 = setter_first(b);
    let mut arg0: f64 = if (count > 0i64) {
        crate::value::num(job.operands[(base) as usize])
    } else { date_nan() };
    if (first < 0i64) {
        let mut tv: f64 = time_clip(arg0);
        if set_date_value(job, receiver, tv) {
            { let _a2 = crate::value::number(tv); date_answer(job, at, base, _a2) };
        }
        return;
    }
    let mut t: f64 = crate::value::num(output);
    if ((t != t) && (first == 0i64)) {
        t = 0.0f64;
    }
    if (t != t) {
        { let _a3 = crate::value::number(t); date_answer(job, at, base, _a3) };
        return;
    }
    let (mut valid, mut f) = date_fields(t);
    if !(valid) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut n: [f64; 7] = field_numbers(f);
    n[(first) as usize] = arg0;
    for i in (1i64)..(count) {
        { let _ix4 = ((first).wrapping_add(i)) as usize; let _rhs5 = crate::value::num(job.operands[((base).wrapping_add(i)) as usize]); n[_ix4] = _rhs5; }
    }
    if ((b == crate::realm::Builtin::DatePrototypeSetYear) && crate::gs_std_math::is_finite(arg0)) {
        let mut y: f64 = crate::gs_std_math::trunc__f64(arg0);
        { let _ix6 = (0i64) as usize; let _rhs7 = if ((y >= 0.0f64) && (y <= 99.0f64)) {
            (1900.0f64 + y)
        } else { y }; n[_ix6] = _rhs7; }
    }
    let (mut ok, mut tv) = clipped_fields(job, b, &(n)[..]);
    if !(ok) {
        return;
    }
    if set_date_value(job, receiver, tv) {
        { let _a8 = crate::value::number(tv); date_answer(job, at, base, _a8) };
    }
}

pub fn constructor_fields(job: &crate::source_vm::Job<'_>, base: i64, count: i64) -> [f64; 7] {
    let mut n: [f64; 7] = [date_nan(), 0.0f64, 1.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64];
    for i in 0i64..(count) {
        { let _ix0 = (i) as usize; let _rhs1 = crate::value::num(job.operands[((base).wrapping_add(i)) as usize]); n[_ix0] = _rhs1; }
    }
    if crate::gs_std_math::is_finite(bbp_rt::idx_nobc(&(n)[..], (0i64) as usize)) {
        let mut y: f64 = crate::gs_std_math::trunc__f64(bbp_rt::idx_nobc(&(n)[..], (0i64) as usize));
        if ((y >= 0.0f64) && (y <= 99.0f64)) {
            { let _ix2 = (0i64) as usize; let _rhs3 = (1900.0f64 + y); n[_ix2] = _rhs3; }
        }
    }
    return n;
}

pub fn clipped_fields(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, n: &[f64]) -> (bool, f64) {
    let (mut exact, mut t) = fields_time(n);
    if !(exact) {
        crate::realm::unsupported_step(job, b, b"a year beyond 2.5e16 whose time fields cancel" as &[u8]);
        return (false, 0.0f64);
    }
    return (true, time_clip(t));
}

pub fn fields_time(n: &[f64]) -> (bool, f64) {
    let (mut day, mut exact) = make_day(n[(0i64) as usize], n[(1i64) as usize], n[(2i64) as usize]);
    let mut time: f64 = make_time(n[(3i64) as usize], n[(4i64) as usize], n[(5i64) as usize], n[(6i64) as usize]);
    let mut t: f64 = make_date(day, time);
    if (exact || !(crate::gs_std_math::is_finite(t))) {
        return (true, t);
    }
    let mut scale: f64 = crate::gs_std_std::abs__f64((day * 86400000.0f64));
    if (crate::gs_std_std::abs__f64(t) > (8640000000000000.0f64 + (scale * 9.0949470177292824e-13f64))) {
        return (true, t);
    }
    return (false, t);
}

pub fn make_day(year: f64, month: f64, date: f64) -> (f64, bool) {
    if ((!(crate::gs_std_math::is_finite(year)) || !(crate::gs_std_math::is_finite(month))) || !(crate::gs_std_math::is_finite(date))) {
        return (date_nan(), true);
    }
    let mut m: f64 = crate::gs_std_math::trunc__f64(month);
    let mut whole: f64 = 0.0f64;
    if ((m >= -9.2233720368547758e+18f64) && (m < 9.2233720368547758e+18f64)) {
        let mut q: i64 = floor_div(((m) as i64), 12i64);
        whole = ((q) as f64);
    } else {
        whole = (m / 12.0f64);
    }
    let mut y: f64 = (crate::gs_std_math::trunc__f64(year) + whole);
    if !((crate::gs_std_std::abs__f64(y) < 4.6614019999999999e+35f64)) {
        return (date_nan(), true);
    }
    let mut r: f64 = (m % 12.0f64);
    if (r < 0.0f64) {
        r += 12.0f64;
    }
    let mut mi: i64 = ((r) as i64);
    let mut d: f64 = crate::gs_std_math::trunc__f64(date);
    if (crate::gs_std_std::abs__f64(y) < 25000000000000000.0f64) {
        let mut yi: i64 = ((y) as i64);
        let mut start: i64 = ((day_from_year(yi)).wrapping_add(BEFORE_MONTH[(mi) as usize])).wrapping_add(if (leap_year(yi) && (mi >= 2i64)) {
            1i64
        } else { 0i64 });
        let mut s: f64 = ((start) as f64);
        let mut sd: f64 = (s + d);
        return ((sd - 1.0f64), true);
    }
    let mut approx: f64 = (((y - 1970.0f64) * 365.24250000000001f64) + (30.0f64 * r));
    return (((approx + d) - 1.0f64), false);
}

#[inline(always)]
pub fn floor_div(a: i64, b: i64) -> i64 {
    let mut q: i64 = (a / b);
    return if ((bbp_rt::euclid_mod(a, b) != 0i64) && ((a < 0i64) != (b < 0i64))) {
        (q).wrapping_sub(1i64)
    } else { q };
}

#[inline(always)]
pub fn day_from_year(y: i64) -> i64 {
    return ((((365i64).wrapping_mul((y).wrapping_sub(1970i64))).wrapping_add(floor_div((y).wrapping_sub(1969i64), 4i64))).wrapping_sub(floor_div((y).wrapping_sub(1901i64), 100i64))).wrapping_add(floor_div((y).wrapping_sub(1601i64), 400i64));
}

#[inline(always)]
pub fn leap_year(y: i64) -> bool {
    return ((bbp_rt::euclid_mod(y, 4i64) == 0i64) && ((bbp_rt::euclid_mod(y, 100i64) != 0i64) || (bbp_rt::euclid_mod(y, 400i64) == 0i64)));
}

pub fn make_time(hour: f64, minute: f64, second: f64, ms: f64) -> f64 {
    if (((!(crate::gs_std_math::is_finite(hour)) || !(crate::gs_std_math::is_finite(minute))) || !(crate::gs_std_math::is_finite(second))) || !(crate::gs_std_math::is_finite(ms))) {
        return date_nan();
    }
    let mut h: f64 = (crate::gs_std_math::trunc__f64(hour) * 3600000.0f64);
    let mut m: f64 = (crate::gs_std_math::trunc__f64(minute) * 60000.0f64);
    let mut hm: f64 = (h + m);
    let mut s: f64 = (crate::gs_std_math::trunc__f64(second) * 1000.0f64);
    let mut hms: f64 = (hm + s);
    return (hms + crate::gs_std_math::trunc__f64(ms));
}

pub fn make_date(day: f64, time: f64) -> f64 {
    if (!(crate::gs_std_math::is_finite(day)) || !(crate::gs_std_math::is_finite(time))) {
        return date_nan();
    }
    let mut ms: f64 = (day * 86400000.0f64);
    let mut t: f64 = (ms + time);
    return if crate::gs_std_math::is_finite(t) {
        t
    } else { date_nan() };
}

pub fn time_clip(t: f64) -> f64 {
    if (crate::gs_std_std::abs__f64(t) <= 8640000000000000.0f64) {
        let mut x: f64 = crate::gs_std_math::trunc__f64(t);
        return (x + 0.0f64);
    }
    return date_nan();
}

pub fn date_prototype_step(job: &mut crate::source_vm::Job<'_>, at: i64, base: i64, mut callee: crate::value::Value, t: f64) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::Date;
    if !(crate::value::is_object(callee)) {
        { let _a0 = crate::value::js_undefined(); date_finish_construct(job, at, base, _a0, t) };
        return;
    }
    let (mut proto, mut getter) = crate::source_vm::closure_prototype(job, callee);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if !(crate::value::is_object(getter)) {
        date_finish_construct(job, at, base, proto, t);
        return;
    }
    let mut f: i64 = at;
    if (f < 0i64) {
        (job.operands).truncate_checked((base) as usize);
        f = { let _a1 = crate::value::js_undefined(); let _a2 = crate::value::number(t); date_frame(job, b, base, 2i64, 0i64, callee, _a1, _a2) };
        if (f < 0i64) {
            return;
        }
    } else {
        (job.operands).truncate_checked((base) as usize);
        job.frames[(f) as usize].pc = 2i64;
        { let _ix3 = (f) as usize; let _rhs4 = crate::value::number(t); job.frames[_ix3].output = _rhs4; }
        job.frames[(f) as usize].argument_count = 0i64;
        job.frames[(f) as usize].index = 0i64;
    }
    crate::array_callbacks::run_getter(job, b, getter, callee);
}

pub fn date_finish_construct(job: &mut crate::source_vm::Job<'_>, at: i64, base: i64, mut proto: crate::value::Value, t: f64) {
    let mut d: crate::value::Value = new_date(job, t, proto);
    if (job.heap.fault == crate::source_vm::Fault::None) {
        date_answer(job, at, base, d);
    }
}

pub fn new_date(job: &mut crate::source_vm::Job<'_>, tv: f64, mut proto: crate::value::Value) -> crate::value::Value {
    return { let _a0 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 36i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::number(tv), namespace_value: crate::value::js_null(), }, crate::source_vm::compact_link(if crate::value::is_object(proto) {
        proto
    } else { crate::value::object(crate::realm::date_prototype_row()) })); crate::source_vm::allocate(job.heap, _a0) };
}

pub fn set_date_value(job: &mut crate::source_vm::Job<'_>, mut o: crate::value::Value, tv: f64) -> bool {
    if !({ let _a0 = ((crate::value::id(o)) as i64); crate::source_vm::writable(&*(job), _a0) }) {
        { let _a1 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a1, b"a Date's time value" as &[u8]) };
        return false;
    }
    { let _a2 = ((crate::value::id(o)) as i64); crate::source_vm::node_mut(job.heap, _a2) }.value = crate::value::number(tv);
    return true;
}

pub fn date_fields(t: f64) -> (bool, DateFields) {
    if (!(crate::gs_std_math::is_finite(t)) || (crate::gs_std_std::abs__f64(t) > 8640000086400000.0f64)) {
        return (false, DateFields { year: 1970i64, month: 0i64, date: 1i64, hours: 0i64, minutes: 0i64, seconds: 0i64, ms: 0i64, weekday: 4i64, });
    }
    let mut ms: i64 = ((t) as i64);
    let mut days: i64 = floor_div(ms, 86400000i64);
    let mut within: i64 = (ms).wrapping_sub((days).wrapping_mul(86400000i64));
    let mut year: i64 = -300000i64;
    let mut upper: i64 = 300000i64;
    while ((upper).wrapping_sub(year) > 1i64) {
        let mut middle: i64 = (year).wrapping_add(((upper).wrapping_sub(year) / 2i64));
        if (day_from_year(middle) <= days) {
            year = middle;
        } else {
            upper = middle;
        }
    }
    let mut day: i64 = (days).wrapping_sub(day_from_year(year));
    let mut month: i64 = 0i64;
    while (month < 11i64) {
        let mut length: i64 = (bbp_rt::idx_nobc(&(MONTH_DAYS)[..], (month) as usize)).wrapping_add(if ((month == 1i64) && leap_year(year)) {
            1i64
        } else { 0i64 });
        if (day < length) {
            break;
        }
        day = (day).wrapping_sub(length);
        month = (month).wrapping_add(1i64);
    }
    let mut weekday: i64 = bbp_rt::euclid_mod((days).wrapping_add(4i64), 7i64);
    if (weekday < 0i64) {
        weekday = (weekday).wrapping_add(7i64);
    }
    return (true, DateFields { year: year, month: month, date: (day).wrapping_add(1i64), hours: (within / 3600000i64), minutes: bbp_rt::euclid_mod((within / 60000i64), 60i64), seconds: bbp_rt::euclid_mod((within / 1000i64), 60i64), ms: bbp_rt::euclid_mod(within, 1000i64), weekday: weekday, });
}

pub fn field_numbers(mut f: DateFields) -> [f64; 7] {
    let mut y: f64 = ((f.year) as f64);
    let mut mo: f64 = ((f.month) as f64);
    let mut d: f64 = ((f.date) as f64);
    let mut h: f64 = ((f.hours) as f64);
    let mut mi: f64 = ((f.minutes) as f64);
    let mut s: f64 = ((f.seconds) as f64);
    let mut ms: f64 = ((f.ms) as f64);
    return [y, mo, d, h, mi, s, ms];
}

pub fn date_builtin(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value]) -> crate::value::Value {
    
    if (b == crate::realm::Builtin::Date) {
        let (mut ok, mut t) = clock_time(job);
        if !(ok) {
            return crate::value::js_undefined();
        }
        return { let _a0 = crate::realm::Builtin::DatePrototypeToString; crate::date_strings::date_text(job, _a0, t) };
    }
    if (b == crate::realm::Builtin::DateParse) {
        let mut s: crate::value::Value = { let _a1 = crate::realm::arg(args, 0i64); crate::realm::primitive_string(job, b, _a1) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        return crate::value::number(crate::date_strings::parse_date(job.heap, s));
    }
    if (b == crate::realm::Builtin::DateNow) {
        let (mut ok, mut t) = clock_time(job);
        return if ok {
            crate::value::number(t)
        } else { crate::value::js_undefined() };
    }
    let (mut ok, mut t) = this_time_value(job, receiver);
    if !(ok) {
        return crate::value::js_undefined();
    }
    if ((b == crate::realm::Builtin::DatePrototypeGetTime) || (b == crate::realm::Builtin::DatePrototypeValueOf)) {
        return crate::value::number(t);
    }
    if (b == crate::realm::Builtin::DatePrototypeGetTimezoneOffset) {
        return crate::value::number(if (t != t) {
            t
        } else { 0.0f64 });
    }
    if (b == crate::realm::Builtin::DatePrototypeToISOString) {
        return iso_string(job, t);
    }
    if ((((b == crate::realm::Builtin::DatePrototypeToString) || (b == crate::realm::Builtin::DatePrototypeToUTCString)) || (b == crate::realm::Builtin::DatePrototypeToDateString)) || (b == crate::realm::Builtin::DatePrototypeToTimeString)) {
        return crate::date_strings::date_text(job, b, t);
    }
    let mut field: i64 = getter_field(b);
    if (field < 0i64) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return crate::value::js_undefined();
    }
    let (mut valid, mut f) = date_fields(t);
    if !(valid) {
        return crate::value::number(date_nan());
    }
    let mut n: i64 = match field {
        0i64 => f.year,
        1i64 => f.month,
        2i64 => f.date,
        3i64 => f.hours,
        4i64 => f.minutes,
        5i64 => f.seconds,
        6i64 => f.ms,
        _ => f.weekday,
    };
    let mut v: f64 = if (b == crate::realm::Builtin::DatePrototypeGetYear) {
        (((n).wrapping_sub(1900i64)) as f64)
    } else { ((n) as f64) };
    return crate::value::number(v);
}

pub fn clock_time(_job: &mut crate::source_vm::Job<'_>) -> (bool, f64) {
    let mode = date_clock.get();
    if mode == clock_mode__Fixed {
        return (true, time_clip(date_clock_time.get()));
    }
    let ms = (crate::gs_std_os::time_ns() / 1_000_000i64) as f64;
    return (true, time_clip(ms));
}

pub fn append_padded(out: &mut bbp_rt::ArenaVec<u8>, n: i64, width: i64) {
    let mut digits: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    let mut x: i64 = n;
    while ((x > 0i64) || (((digits).len() as i64) == 0i64)) {
        { let _pv0 = (((48i64).wrapping_add(bbp_rt::euclid_mod(x, 10i64))) as u8); (digits).push(_pv0) };
        x = (x / 10i64);
    }
    let mut missing: i64 = (width).wrapping_sub(((digits).len() as i64));
    while (missing > 0i64) {
        (out).push(48u8);
        missing = (missing).wrapping_sub(1i64);
    }
    let mut i: i64 = (((digits).len() as i64)).wrapping_sub(1i64);
    while (i >= 0i64) {
        { let _pv1 = bbp_rt::idx_nobc(&(digits)[..], (i) as usize); (out).push(_pv1) };
        i = (i).wrapping_sub(1i64);
    }
}

pub fn iso_string(job: &mut crate::source_vm::Job<'_>, t: f64) -> crate::value::Value {
    let (mut valid, mut f) = date_fields(t);
    if !(valid) {
        crate::array_copy::range_error(job, b"Invalid time value" as &[u8]);
        return crate::value::js_undefined();
    }
    let mut out: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    if ((f.year >= 0i64) && (f.year <= 9999i64)) {
        { let _a0 = f.year; append_padded(&mut out, _a0, 4i64) };
    } else {
        { let _pv1 = if (f.year < 0i64) {
            45u8
        } else { 43u8 }; (out).push(_pv1) };
        { let _a2 = if (f.year < 0i64) {
            (f.year).wrapping_neg()
        } else { f.year }; append_padded(&mut out, _a2, 6i64) };
    }
    (out).push(45u8);
    { let _a3 = (f.month).wrapping_add(1i64); append_padded(&mut out, _a3, 2i64) };
    (out).push(45u8);
    { let _a4 = f.date; append_padded(&mut out, _a4, 2i64) };
    (out).push(84u8);
    { let _a5 = f.hours; append_padded(&mut out, _a5, 2i64) };
    (out).push(58u8);
    { let _a6 = f.minutes; append_padded(&mut out, _a6, 2i64) };
    (out).push(58u8);
    { let _a7 = f.seconds; append_padded(&mut out, _a7, 2i64) };
    (out).push(46u8);
    { let _a8 = f.ms; append_padded(&mut out, _a8, 3i64) };
    (out).push(90u8);
    if !({ let _a9 = ((out).len() as i64); crate::source_vm::charge(job.heap, _a9) }) {
        return crate::value::js_undefined();
    }
    return crate::source_vm::text(job.heap, &(out)[..]);
}

pub fn getter_field(mut b: crate::realm::Builtin) -> i64 {
    return match b {
        crate::realm::Builtin::DatePrototypeGetFullYear | crate::realm::Builtin::DatePrototypeGetUTCFullYear | crate::realm::Builtin::DatePrototypeGetYear => 0i64,
        crate::realm::Builtin::DatePrototypeGetMonth | crate::realm::Builtin::DatePrototypeGetUTCMonth => 1i64,
        crate::realm::Builtin::DatePrototypeGetDate | crate::realm::Builtin::DatePrototypeGetUTCDate => 2i64,
        crate::realm::Builtin::DatePrototypeGetHours | crate::realm::Builtin::DatePrototypeGetUTCHours => 3i64,
        crate::realm::Builtin::DatePrototypeGetMinutes | crate::realm::Builtin::DatePrototypeGetUTCMinutes => 4i64,
        crate::realm::Builtin::DatePrototypeGetSeconds | crate::realm::Builtin::DatePrototypeGetUTCSeconds => 5i64,
        crate::realm::Builtin::DatePrototypeGetMilliseconds | crate::realm::Builtin::DatePrototypeGetUTCMilliseconds => 6i64,
        crate::realm::Builtin::DatePrototypeGetDay | crate::realm::Builtin::DatePrototypeGetUTCDay => 7i64,
        _ => -1i64,
    };
}

pub fn intrinsic_date(heap: &crate::source_vm::Heap, n: &crate::source_vm::Node) -> bool {
    return ((((n.kind == 36i8) && (crate::source_vm::key_count(n) == 0u32)) && !(crate::source_vm::initialized(n))) && crate::source_vm::same_bits(crate::source_vm::proto(n, &(heap.extras)[..]), crate::value::object(crate::realm::date_prototype_row())));
}

pub fn valid_time_value(t: f64) -> bool {
    if (t != t) {
        return true;
    }
    if (!((crate::gs_std_std::abs__f64(t) <= 8640000000000000.0f64)) || (crate::gs_std_math::trunc__f64(t) != t)) {
        return false;
    }
    return ((t != 0.0f64) || ((1.0f64 / t) > 0.0f64));
}

pub fn start_date_construct(job: &mut crate::source_vm::Job<'_>, mut f: crate::value::Value, mut nt: crate::value::Value, arguments: &[crate::value::Value], base: i64) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::Date;
    let mut callee: crate::value::Value = if crate::source_vm::same_value(job.heap, nt, f) {
        crate::value::js_undefined()
    } else { nt };
    let mut args: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    (args).append_slice(&(&(arguments)[..(crate::gs_std_std::min__i64(((arguments).len() as i64), 7i64)) as usize])[..]);
    let mut single: bool = (((arguments).len() as i64) == 1i64);
    if (((args).len() as i64) == 0i64) {
        let (mut ok, mut t) = clock_time(job);
        if ok {
            date_prototype_step(job, -1i64, base, callee, t);
        }
        return;
    }
    if single {
        let mut v: crate::value::Value = { let _a0 = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize); crate::source_vm::form_value(job.heap, _a0) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if is_date(&*(job.heap), v) {
            { let _a1 = time_clip(crate::value::num({ let _a2 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.value)); date_prototype_step(job, -1i64, base, callee, _a1) };
            return;
        }
        if (crate::value::is_object(v) && crate::source_vm::convertible(&*(job.heap), v)) {
            if !({ let _a3: [crate::value::Value; 1] = [v]; date_operands(job, base, &_a3[..]) }) {
                return;
            }
            if ({ let _a4 = crate::value::js_undefined(); let _a5 = crate::value::js_undefined(); date_frame(job, b, base, 1i64, 1i64, callee, _a4, _a5) } < 0i64) {
                return;
            }
            { let _a6 = crate::source_vm::Hint::Default; crate::source_vm::start_convert(job, _a6, false, 1i64, 1i64) };
            return;
        }
        let (mut ok, mut t) = date_primitive_time(job, v);
        if ok {
            date_prototype_step(job, -1i64, base, callee, t);
        }
        return;
    }
    let mut count: i64 = crate::gs_std_std::min__i64(((args).len() as i64), 7i64);
    if !(date_operands(job, base, &(args)[..(count) as usize])) {
        return;
    }
    let mut at: i64 = -1i64;
    if any_convertible(&*(job.heap), &(job.operands)[(base) as usize..]) {
        at = { let _a7 = crate::value::js_undefined(); let _a8 = crate::value::js_undefined(); date_frame(job, b, base, 0i64, count, callee, _a7, _a8) };
        if (at < 0i64) {
            return;
        }
    }
    if !(convert_fields(job, b, at, base, count, 0i64)) {
        return;
    }
    if (at >= 0i64) {
        { let _a9 = crate::value::js_undefined(); let _a10 = crate::value::js_undefined(); date_fields_done(job, b, at, base, count, _a9, _a10) };
        return;
    }
    let mut n: [f64; 7] = constructor_fields(&*(job), base, count);
    let (mut ok, mut t) = clipped_fields(job, b, &(n)[..]);
    if ok {
        date_prototype_step(job, -1i64, base, callee, t);
    }
}

pub fn date_primitive_time(job: &mut crate::source_vm::Job<'_>, mut p: crate::value::Value) -> (bool, f64) {
    if crate::value::is_string(p) {
        let mut t: f64 = crate::date_strings::parse_date(job.heap, p);
        return ((job.heap.fault == crate::source_vm::Fault::None), t);
    }
    let mut n: f64 = { let _a0 = crate::realm::Builtin::Date; crate::realm::primitive_number(job, _a0, p) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return (false, 0.0f64);
    }
    return (true, time_clip(n));
}

pub fn date_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    let mut base: i64 = frame.operand_base;
    match frame.pc {
        0i64 => {
            if (((((job.operands).len() as i64) != (base).wrapping_add(frame.argument_count)) || (frame.index < 0i64)) || (frame.index > frame.argument_count)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return;
            }
            if !({ let _a0 = frame.argument_count; let _a1 = frame.index; convert_fields(job, b, at, base, _a0, _a1) }) {
                return;
            }
            { let _a2 = frame.argument_count; let _a3 = frame.receiver; let _a4 = frame.output; date_fields_done(job, b, at, base, _a2, _a3, _a4) };
        },
        1i64 => {
            if (((job.operands).len() as i64) != (base).wrapping_add(1i64)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return;
            }
            let mut p: crate::value::Value = { let _a5 = job.operands[(base) as usize]; crate::source_vm::form_value(job.heap, _a5) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            if crate::value::is_object(p) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return;
            }
            let (mut ok, mut t) = date_primitive_time(job, p);
            if ok {
                { let _a6 = frame.callee; date_prototype_step(job, at, base, _a6, t) };
            }
        },
        2i64 => {
            if ((((job.operands).len() as i64) != (base).wrapping_add(1i64)) || !(crate::value::is_number(frame.output))) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return;
            }
            let mut p: crate::value::Value = (job.operands).pop_checked();
            { let _a7 = if crate::value::is_object(p) {
                p
            } else { crate::value::js_undefined() }; let _a8 = crate::value::num(frame.output); date_finish_construct(job, at, base, _a7, _a8) };
        },
        3i64 => {
            if (((job.operands).len() as i64) != (base).wrapping_add(1i64)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return;
            }
            let mut tv: crate::value::Value = { let _a9 = (job.operands).pop_checked(); crate::source_vm::form_value(job.heap, _a9) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            if (crate::value::is_number(tv) && !(crate::gs_std_math::is_finite(crate::value::num(tv)))) {
                { let _a10 = crate::value::js_null(); crate::source_vm::finish_native(job, frame, _a10) };
                return;
            }
            job.frames[(at) as usize].pc = 4i64;
            { let _a11 = frame.receiver; crate::array_methods::get_named(job, b, _a11, b"toISOString" as &[u8]) };
        },
        4i64 => {
            if (((job.operands).len() as i64) != (base).wrapping_add(1i64)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return;
            }
            let mut m: crate::value::Value = (job.operands).pop_checked();
            if !(crate::function_calls::is_callable(&*(job.heap), m)) {
                crate::realm::type_error(job, b"object needs toISOString method" as &[u8]);
                return;
            }
            job.frames[(at) as usize].pc = 5i64;
            { let _a12 = frame.receiver; crate::function_calls::call_accessor(job, m, _a12, &[]) };
        },
        5i64 | 6i64 => {
            if (((job.operands).len() as i64) != (base).wrapping_add(1i64)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return;
            }
            { let _a13 = (job.operands).pop_checked(); crate::source_vm::finish_native(job, frame, _a13) };
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
        },
    }
}

