// Emitted from crates/big-boy-pants-js/src/math_object.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub const sum_pc__Iterable: i64 = 0i64;
pub const sum_pc__Record: i64 = 1i64;
pub const sum_pc__Step: i64 = 2i64;
pub const sum_pc__Done: i64 = 3i64;
pub const sum_pc__Item: i64 = 4i64;
pub const sum_pc__Close: i64 = 5i64;
pub const sum_pc__Return: i64 = 6i64;
pub const sum_pc__Closed: i64 = 7i64;
pub const sum_layout__Limbs: i64 = 68i64;
pub const sum_layout__Flags: i64 = 136i64;
pub const sum_layout__Size: i64 = 137i64;
pub const sum_flag__NaN: u64 = 1u64;
pub const sum_flag__PositiveInfinity: u64 = 2u64;
pub const sum_flag__NegativeInfinity: u64 = 4u64;
pub const sum_flag__Nonzero: u64 = 8u64;
pub const sum_flag__All: u64 = 15u64;
pub const sum_layout__MaxElements: i64 = 9007199254740991i64;

pub fn sum_words_valid(values: &[crate::value::Value]) -> bool {
    if (((values).len() as i64) != 137i64) {
        return false;
    }
    for (_i0, &v) in (values)[..].iter().enumerate() {
        let i: i64 = _i0 as i64;
        if !(crate::value::is_number(v)) {
            return false;
        }
        let mut n: f64 = crate::value::num(v);
        let mut top: f64 = if (i == 136i64) {
            15.0f64
        } else { 4294967295.0f64 };
        if (!(((n >= 0.0f64) && (n <= top))) || (crate::gs_std_math::trunc__f64(n) != n)) {
            return false;
        }
    }
    return true;
}

pub fn math_builtin(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, args: &[crate::value::Value]) -> crate::value::Value {
    
    match b {
        crate::realm::Builtin::MathRandom => {
            return crate::value::number(next_random(job.heap));
        },
        crate::realm::Builtin::MathMin | crate::realm::Builtin::MathMax | crate::realm::Builtin::MathHypot => {
            return math_variadic(job, b, args);
        },
        _ => {
        },
    }
    let mut x: f64 = { let _a0 = crate::realm::arg(args, 0i64); crate::realm::primitive_number(job, b, _a0) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    match b {
        crate::realm::Builtin::MathAtan2 | crate::realm::Builtin::MathPow | crate::realm::Builtin::MathImul => {
            let mut y: f64 = { let _a1 = crate::realm::arg(args, 1i64); crate::realm::primitive_number(job, b, _a1) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return crate::value::js_undefined();
            }
            if (b == crate::realm::Builtin::MathImul) {
                let mut p: u64 = ((((crate::source_vm::to_uint32(x)) as u64)).wrapping_mul(((crate::source_vm::to_uint32(y)) as u64)) & 4294967295u64);
                let mut r: f64 = ((crate::source_vm::signed32(((p) as i64))) as f64);
                return crate::value::number(r);
            }
            return crate::value::number(if (b == crate::realm::Builtin::MathPow) {
                crate::source_vm::exponentiate(x, y)
            } else { crate::gs_std_math::atan2__f64_f64(x, y) });
        },
        _ => {
            return crate::value::number(math_unary(b, x));
        },
    }
}

pub fn next_random(heap: &mut crate::source_vm::Heap) -> f64 {
    heap.random = (heap.random).wrapping_add(11400714819323198485u64);
    let mut z: u64 = heap.random;
    z = ((z ^ (z).wrapping_shr((30i64) as u32))).wrapping_mul(13787848793156543929u64);
    z = ((z ^ (z).wrapping_shr((27i64) as u32))).wrapping_mul(10723151780598845931u64);
    z = (z ^ (z).wrapping_shr((31i64) as u32));
    let mut top: f64 = (((z).wrapping_shr((11i64) as u32)) as f64);
    return (top * 1.1102230246251565e-16f64);
}

pub fn math_variadic(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, args: &[crate::value::Value]) -> crate::value::Value {
    
    if !({ let _a0 = if (b == crate::realm::Builtin::MathHypot) {
        (2i64).wrapping_mul(((args).len() as i64))
    } else { ((args).len() as i64) }; crate::source_vm::charge(job.heap, _a0) }) {
        return crate::value::js_undefined();
    }
    let mut m: f64 = if (b == crate::realm::Builtin::MathMin) {
        f64::INFINITY
    } else if (b == crate::realm::Builtin::MathMax) {
        f64::NEG_INFINITY
    } else { 0.0f64 };
    for &v in (args)[..].iter() {
        let mut n: f64 = crate::realm::primitive_number(job, b, v);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        if (b == crate::realm::Builtin::MathHypot) {
            let mut a: f64 = magnitude(n);
            if (a > m) {
                m = a;
            }
            continue;
        }
        let mut maximum: bool = (b == crate::realm::Builtin::MathMax);
        if ((m != m) || (n != n)) {
            m = f64::NAN;
        } else if ((n == 0.0f64) && (m == 0.0f64)) {
            let mut nn: bool = ((crate::value::f64_bits(n)).wrapping_shr((63i64) as u32) != 0u64);
            let mut mn: bool = ((crate::value::f64_bits(m)).wrapping_shr((63i64) as u32) != 0u64);
            let mut negative: bool = if maximum {
                (nn && mn)
            } else { (nn || mn) };
            m = if negative {
                -0.0f64
            } else { 0.0f64 };
        } else if ((maximum && (n > m)) || (!(maximum) && (n < m))) {
            m = n;
        }
    }
    if (b != crate::realm::Builtin::MathHypot) {
        return crate::value::number(m);
    }
    if !(((m - m) == 0.0f64)) {
        return crate::value::number(f64::INFINITY);
    }
    let mut sum: f64 = 0.0f64;
    let mut correction: f64 = 0.0f64;
    for &v in (args)[..].iter() {
        let mut n: f64 = { let _a1 = crate::source_vm::form_value(job.heap, v); crate::source_vm::numeric(job.heap, _a1) };
        if (n == 0.0f64) {
            continue;
        }
        let mut scaled: f64 = (n / m);
        let mut term: f64 = ((scaled * scaled) - correction);
        let mut total: f64 = (sum + term);
        correction = ((total - sum) - term);
        sum = total;
    }
    return crate::value::number((m * crate::gs_std_math::sqrt__f64(sum)));
}

#[inline(always)]
pub fn magnitude(x: f64) -> f64 {
    return if (x <= 0.0f64) {
        (0.0f64 - x)
    } else { x };
}

pub fn math_unary(mut b: crate::realm::Builtin, x: f64) -> f64 {
    return match b {
        crate::realm::Builtin::MathAbs => magnitude(x),
        crate::realm::Builtin::MathFloor => crate::gs_std_math::floor__f64(x),
        crate::realm::Builtin::MathCeil => crate::gs_std_math::ceil__f64(x),
        crate::realm::Builtin::MathTrunc => crate::gs_std_math::trunc__f64(x),
        crate::realm::Builtin::MathSqrt => crate::gs_std_math::sqrt__f64(x),
        crate::realm::Builtin::MathRound => math_round(x),
        crate::realm::Builtin::MathSign => if ((x != x) || (x == 0.0f64)) {
            x
        } else if (x > 0.0f64) {
            1.0f64
        } else { -1.0f64 },
        crate::realm::Builtin::MathAcos => crate::gs_std_math::acos__f64(x),
        crate::realm::Builtin::MathAsin => crate::gs_std_math::asin__f64(x),
        crate::realm::Builtin::MathAtan => crate::gs_std_math::atan__f64(x),
        crate::realm::Builtin::MathCos => crate::gs_std_math::cos__f64(x),
        crate::realm::Builtin::MathSin => crate::gs_std_math::sin__f64(x),
        crate::realm::Builtin::MathTan => crate::gs_std_math::tan__f64(x),
        crate::realm::Builtin::MathExp => crate::gs_std_math::exp__f64(x),
        crate::realm::Builtin::MathLog => crate::gs_std_math::log__f64(x),
        crate::realm::Builtin::MathLog2 => math_log2(x),
        crate::realm::Builtin::MathLog10 => crate::gs_std_math::log10__f64(x),
        crate::realm::Builtin::MathSinh => crate::gs_std_math::sinh__f64(x),
        crate::realm::Builtin::MathCosh => crate::gs_std_math::cosh__f64(x),
        crate::realm::Builtin::MathTanh => crate::gs_std_math::tanh__f64(x),
        crate::realm::Builtin::MathAsinh => inverse_sinh(x),
        crate::realm::Builtin::MathAcosh => inverse_cosh(x),
        crate::realm::Builtin::MathAtanh => inverse_tanh(x),
        crate::realm::Builtin::MathExpm1 => crate::gs_std_math::expm1__f64(x),
        crate::realm::Builtin::MathLog1p => crate::gs_std_math::log1p__f64(x),
        crate::realm::Builtin::MathCbrt => crate::gs_std_math::cbrt__f64(x),
        crate::realm::Builtin::MathFround => fround(x),
        crate::realm::Builtin::MathF16round => f16round(x),
        crate::realm::Builtin::MathClz32 => {
            let mut n: u64 = ((crate::source_vm::to_uint32(x)) as u64);
            let mut z: f64 = (((crate::gs_std_std::clz(n)).wrapping_sub(32i64)) as f64);
            z
        },
        _ => f64::NAN,
    };
}

pub fn math_round(x: f64) -> f64 {
    if (!(((x - x) == 0.0f64)) || (x == 0.0f64)) {
        return x;
    }
    let mut f: f64 = crate::gs_std_math::floor__f64(x);
    let mut r: f64 = if ((x - f) < 0.5f64) {
        f
    } else { (f + 1.0f64) };
    return if (r == 0.0f64) {
        if (x < 0.0f64) {
            -0.0f64
        } else { 0.0f64 }
    } else { r };
}

pub fn math_log2(x: f64) -> f64 {
    if ((x > 0.0f64) && ((x - x) == 0.0f64)) {
        let mut bits: u64 = crate::value::f64_bits(x);
        let mut e: i64 = (((bits).wrapping_shr((52i64) as u32)) as i64);
        let mut fraction: u64 = (bits & 4503599627370495u64);
        if ((e != 0i64) && (fraction == 0u64)) {
            let mut r: f64 = (((e).wrapping_sub(1023i64)) as f64);
            return r;
        }
        if ((e == 0i64) && (crate::gs_std_std::popcount(fraction) == 1i64)) {
            let mut r: f64 = (((crate::gs_std_std::ctz(fraction)).wrapping_sub(1074i64)) as f64);
            return r;
        }
    }
    return crate::gs_std_math::log2__f64(x);
}

pub fn fround(x: f64) -> f64 {
    let mut f: f32 = ((x) as f32);
    let mut r: f64 = ((f) as f64);
    return r;
}

pub fn f16round(x: f64) -> f64 {
    let mut bits: u64 = crate::value::f64_bits(x);
    let mut negative: bool = ((bits).wrapping_shr((63i64) as u32) != 0u64);
    let mut e: i64 = ((((bits).wrapping_shr((52i64) as u32) & 2047u64)) as i64);
    if (e == 2047i64) {
        return if ((bits & 4503599627370495u64) != 0u64) {
            f64::NAN
        } else { x };
    }
    let mut exponent: i64 = (e).wrapping_sub(1023i64);
    if (exponent < -25i64) {
        return if negative {
            -0.0f64
        } else { 0.0f64 };
    }
    if (exponent > 15i64) {
        return if negative {
            f64::NEG_INFINITY
        } else { f64::INFINITY };
    }
    let mut significand: u64 = ((bits & 4503599627370495u64) | 4503599627370496u64);
    let mut shift: u64 = if (exponent < -14i64) {
        (((28i64).wrapping_sub(exponent)) as u64)
    } else { 42u64 };
    let mut truncated: u64 = (significand).wrapping_shr((shift) as u32);
    let mut remainder: u64 = (significand & ((1u64).wrapping_shl((shift) as u32)).wrapping_sub(1u64));
    let mut halfway: u64 = (1u64).wrapping_shl(((shift).wrapping_sub(1u64)) as u32);
    let mut rounded: u64 = (truncated).wrapping_add(if ((remainder > halfway) || ((remainder == halfway) && ((truncated & 1u64) != 0u64))) {
        1u64
    } else { 0u64 });
    let mut magnitude: u64 = if (exponent < -14i64) {
        rounded
    } else { (((((exponent).wrapping_add(14i64)) as u64)).wrapping_shl((10i64) as u32)).wrapping_add(rounded) };
    let mut field: u64 = ((magnitude).wrapping_shr((10i64) as u32) & 31u64);
    let mut fraction: u64 = (magnitude & 1023u64);
    let mut r: f64 = 0.0f64;
    if (field == 0u64) {
        let mut f: f64 = ((fraction) as f64);
        r = (f / 16777216.0f64);
    } else if (field == 31u64) {
        r = f64::INFINITY;
    } else {
        r = crate::value::bits_f64((((field).wrapping_add(1008u64)).wrapping_shl((52i64) as u32) | (fraction).wrapping_shl((42i64) as u32)));
    }
    return if negative {
        (-(r))
    } else { r };
}

pub fn start_sum_precise(job: &mut crate::source_vm::Job<'_>, mut items: crate::value::Value, base: i64) {
    
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    let mut start: i64 = { let _a0 = crate::value::number(0.0f64); crate::source_vm::add_values(job.heap, &[], 137i64, _a0) };
    if (start < 0i64) {
        if (job.heap.fault == crate::source_vm::Fault::None) {
            crate::source_vm::memory(job.heap);
        }
        return;
    }
    let mut sum: crate::value::Value = { let _a1 = crate::source_vm::Node { kind: 1i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 137u32, start: ((start) as u32), count: 137u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a1) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    (job.operands).truncate_checked((base) as usize);
    { let _pv2 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), argument_count: 0i64, input: crate::value::js_undefined(), output: sum, index: 0i64, native: crate::source_vm::Native::SumPrecise, }; (job.frames).push(_pv2) };
    crate::array_methods::push_operand(job, items);
}

pub fn sum_precise_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    if (((job.operands).len() as i64) != (frame.operand_base).wrapping_add(1i64)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut v: crate::value::Value = (job.operands).pop_checked();
    match frame.pc {
        0i64 => {
            job.frames[(at) as usize].pc = 1i64;
            crate::source_vm::get_iterator(job, v, -1i64);
        },
        1i64 => {
            if !(crate::value::is_object(v)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return;
            }
            job.frames[(at) as usize].callee = v;
            sum_next(job, at);
        },
        2i64 => {
            sum_result(job, at, v);
        },
        3i64 => {
            { let _a0 = { let _a1 = crate::source_vm::form_value(job.heap, v); crate::source_vm::truthy(&*(job.heap), _a1) }; sum_done(job, at, _a0) };
        },
        4i64 => {
            sum_item(job, at, v);
        },
        5i64 => {
            sum_close(job, at, v);
        },
        6i64 => {
            sum_return(job, at, v);
        },
        7i64 => {
            sum_rethrow(job, at);
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
        },
    }
}

pub fn sum_next(job: &mut crate::source_vm::Job<'_>, at: i64) {
    
    let mut record: crate::value::Value = job.frames[(at) as usize].callee;
    let mut it: crate::value::Value = crate::object_statics::record_field(job, record, b"iterator" as &[u8]);
    let mut next: crate::value::Value = crate::object_statics::record_field(job, record, b"next" as &[u8]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if !(crate::function_calls::is_callable(&*(job.heap), next)) {
        crate::realm::type_error(job, b"iterator next is not a function" as &[u8]);
        return;
    }
    job.frames[(at) as usize].pc = 2i64;
    { let _ix0 = (at) as usize; let _rhs1 = crate::value::js_undefined(); job.frames[_ix0].input = _rhs1; }
    crate::function_calls::call_accessor(job, next, it, &[]);
}

pub fn sum_result(job: &mut crate::source_vm::Job<'_>, at: i64, mut r: crate::value::Value) {
    
    if !(crate::value::is_object(r)) {
        crate::realm::type_error(job, b"iterator result is not an object" as &[u8]);
        return;
    }
    job.frames[(at) as usize].input = r;
    let (mut ready, mut done) = { let _a0 = crate::realm::Builtin::MathSumPrecise; crate::object_statics::read_field(job, at, _a0, r, b"done" as &[u8], 3i64) };
    if ready {
        { let _a1 = { let _a2 = crate::source_vm::form_value(job.heap, done); crate::source_vm::truthy(&*(job.heap), _a2) }; sum_done(job, at, _a1) };
    }
}

pub fn sum_done(job: &mut crate::source_vm::Job<'_>, at: i64, done: bool) {
    
    if done {
        let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
        let mut total: f64 = { let _a0 = frame.output; sum_finish(&*(job.heap), _a0) };
        if (job.heap.fault == crate::source_vm::Fault::None) {
            { let _a1 = crate::value::number(total); crate::source_vm::finish_native(job, frame, _a1) };
        }
        return;
    }
    let (mut ready, mut v) = { let _a2 = crate::realm::Builtin::MathSumPrecise; let _a3 = job.frames[(at) as usize].input; crate::object_statics::read_field(job, at, _a2, _a3, b"value" as &[u8], 4i64) };
    if ready {
        sum_item(job, at, v);
    }
}

pub fn sum_finish(heap: &crate::source_vm::Heap, mut sum: crate::value::Value) -> f64 {
    let mut flags: u64 = sum_word(heap, sum, 136i64);
    if (((flags & 1u64) != 0u64) || (((flags & 2u64) != 0u64) && ((flags & 4u64) != 0u64))) {
        return f64::NAN;
    }
    if ((flags & 2u64) != 0u64) {
        return f64::INFINITY;
    }
    if ((flags & 4u64) != 0u64) {
        return f64::NEG_INFINITY;
    }
    let mut p: [u64; 68] = [0u64; 68i64 as usize];
    let mut q: [u64; 68] = [0u64; 68i64 as usize];
    for i in 0i64..(68i64) {
        { let _ix0 = (i) as usize; let _rhs1 = sum_word(heap, sum, i); p[_ix0] = _rhs1; }
        { let _ix2 = (i) as usize; let _rhs3 = { let _a4 = (68i64).wrapping_add(i); sum_word(heap, sum, _a4) }; q[_ix2] = _rhs3; }
    }
    let mut negative: bool = false;
    let mut k: i64 = 67i64;
    while (k >= 0i64) {
        if (bbp_rt::idx_nobc(&(p)[..], (k) as usize) != bbp_rt::idx_nobc(&(q)[..], (k) as usize)) {
            negative = (bbp_rt::idx_nobc(&(q)[..], (k) as usize) > bbp_rt::idx_nobc(&(p)[..], (k) as usize));
            break;
        }
        k = (k).wrapping_sub(1i64);
    }
    let mut m: [u64; 68] = if negative {
        q
    } else { p };
    let mut small: [u64; 68] = if negative {
        p
    } else { q };
    let mut borrow: u64 = 0u64;
    for i in 0i64..(68i64) {
        let mut b: u64 = (bbp_rt::idx_nobc(&(small)[..], (i) as usize)).wrapping_add(borrow);
        if (bbp_rt::idx_nobc(&(m)[..], (i) as usize) >= b) {
            { let _ix5 = (i) as usize; let _rhs6 = (bbp_rt::idx_nobc(&(m)[..], (i) as usize)).wrapping_sub(b); m[_ix5] = _rhs6; }
            borrow = 0u64;
        } else {
            { let _ix7 = (i) as usize; let _rhs8 = ((bbp_rt::idx_nobc(&(m)[..], (i) as usize)).wrapping_add(4294967296u64)).wrapping_sub(b); m[_ix7] = _rhs8; }
            borrow = 1u64;
        }
    }
    let mut high: i64 = 67i64;
    while ((high >= 0i64) && (bbp_rt::idx_nobc(&(m)[..], (high) as usize) == 0u64)) {
        high = (high).wrapping_sub(1i64);
    }
    if (high < 0i64) {
        return if ((flags & 8u64) == 0u64) {
            -0.0f64
        } else { 0.0f64 };
    }
    let mut sign: u64 = if negative {
        9223372036854775808u64
    } else { 0u64 };
    let mut length: i64 = (((high).wrapping_mul(32i64)).wrapping_add(64i64)).wrapping_sub(crate::gs_std_std::clz(bbp_rt::idx_nobc(&(m)[..], (high) as usize)));
    if (length <= 52i64) {
        return crate::value::bits_f64(((sign | bbp_rt::idx_nobc(&(m)[..], (0i64) as usize)) | (bbp_rt::idx_nobc(&(m)[..], (1i64) as usize)).wrapping_shl((32i64) as u32)));
    }
    let mut shift: i64 = (length).wrapping_sub(53i64);
    let mut significand: u64 = 0u64;
    for j in 0i64..(53i64) {
        if { let _a9 = (shift).wrapping_add(j); sum_bit(&(m)[..], _a9) } {
            significand = (significand | (1u64).wrapping_shl((((j) as u64)) as u32));
        }
    }
    if ((shift > 0i64) && { let _a10 = (shift).wrapping_sub(1i64); sum_bit(&(m)[..], _a10) }) {
        let mut sticky: bool = false;
        let mut j: i64 = 0i64;
        while (!(sticky) && (j < (shift).wrapping_sub(1i64))) {
            if sum_bit(&(m)[..], j) {
                sticky = true;
            }
            j = (j).wrapping_add(1i64);
        }
        if (sticky || ((significand & 1u64) != 0u64)) {
            significand = (significand).wrapping_add(1u64);
        }
    }
    let mut exponent: i64 = (length).wrapping_sub(52i64);
    if (significand == 9007199254740992u64) {
        significand = (significand).wrapping_shr((1i64) as u32);
        exponent = (exponent).wrapping_add(1i64);
    }
    if (exponent >= 2047i64) {
        return crate::value::bits_f64((sign | 9218868437227405312u64));
    }
    return crate::value::bits_f64(((sign | (((exponent) as u64)).wrapping_shl((52i64) as u32)) | (significand & 4503599627370495u64)));
}

pub fn sum_word(heap: &crate::source_vm::Heap, mut sum: crate::value::Value, i: i64) -> u64 {
    let mut v: crate::value::Value = { let _a0 = ((({ let _a1 = ((crate::value::id(sum)) as i64); crate::source_vm::node(heap, _a1) }.start) as i64)).wrapping_add(i); crate::source_vm::slot(heap, _a0) };
    return ((crate::value::num(v)) as u64);
}

#[inline(always)]
pub fn sum_bit(m: &[u64], i: i64) -> bool {
    return (((m[((i / 32i64)) as usize]).wrapping_shr((((bbp_rt::euclid_mod(i, 32i64)) as u64)) as u32) & 1u64) != 0u64);
}

pub fn sum_item(job: &mut crate::source_vm::Job<'_>, at: i64, mut v: crate::value::Value) {
    
    let mut x: crate::value::Value = crate::source_vm::form_value(job.heap, v);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    { let _ix0 = (at) as usize; let _rhs1 = crate::value::js_undefined(); job.frames[_ix0].input = _rhs1; }
    if (job.frames[(at) as usize].index >= 9007199254740991i64) {
        crate::object_statics::close_guard(job, at, 5i64);
        (job.detail).clear();
        for &c in (b"too many elements" as &[u8])[..].iter() {
            (job.detail).push(((c) as u16));
        }
        job.heap.fault = crate::source_vm::Fault::RangeError;
        return;
    }
    if !(crate::value::is_number(x)) {
        crate::object_statics::close_guard(job, at, 5i64);
        crate::realm::type_error(job, b"not a number" as &[u8]);
        return;
    }
    job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
    { let _a2 = job.frames[(at) as usize].output; let _a3 = crate::value::num(x); sum_add(job.heap, _a2, _a3) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    sum_next(job, at);
}

pub fn sum_add(heap: &mut crate::source_vm::Heap, mut sum: crate::value::Value, x: f64) {
    let mut bits: u64 = crate::value::f64_bits(x);
    let mut negative: bool = ((bits).wrapping_shr((63i64) as u32) != 0u64);
    let mut flags: u64 = sum_word(&*(heap), sum, 136i64);
    if (bits != 9223372036854775808u64) {
        flags = (flags | 8u64);
    }
    if !(((x - x) == 0.0f64)) {
        if (x != x) {
            flags = (flags | 1u64);
        } else if negative {
            flags = (flags | 4u64);
        } else {
            flags = (flags | 2u64);
        }
        set_sum_word(heap, sum, 136i64, flags);
        return;
    }
    set_sum_word(heap, sum, 136i64, flags);
    let mut e: i64 = ((((bits).wrapping_shr((52i64) as u32) & 2047u64)) as i64);
    let mut significand: u64 = ((bits & 4503599627370495u64) | if (e == 0i64) {
        0u64
    } else { 4503599627370496u64 });
    if (significand == 0u64) {
        return;
    }
    let mut shift: i64 = if (e == 0i64) {
        0i64
    } else { (e).wrapping_sub(1i64) };
    let mut total: i64 = if negative {
        68i64
    } else { 0i64 };
    let mut s: u64 = ((bbp_rt::euclid_mod(shift, 32i64)) as u64);
    let mut at: i64 = (shift / 32i64);
    let mut lo: u64 = (significand & 4294967295u64);
    let mut hi: u64 = (significand).wrapping_shr((32i64) as u32);
    let mut parts: [u64; 3] = if (s == 0u64) {
        [lo, hi, 0u64]
    } else { [((lo).wrapping_shl((s) as u32) & 4294967295u64), (((hi).wrapping_shl((s) as u32) | (lo).wrapping_shr(((32u64).wrapping_sub(s)) as u32)) & 4294967295u64), (hi).wrapping_shr(((32u64).wrapping_sub(s)) as u32)] };
    let mut carry: u64 = 0u64;
    let mut i: i64 = 0i64;
    while ((i < 3i64) || (carry != 0u64)) {
        if (at >= 68i64) {
            heap.fault = crate::source_vm::Fault::InvalidState;
            return;
        }
        let mut w: u64 = (({ let _a0 = (total).wrapping_add(at); sum_word(&*(heap), sum, _a0) }).wrapping_add(if (i < 3i64) {
            parts[(i) as usize]
        } else { 0u64 })).wrapping_add(carry);
        { let _a1 = (total).wrapping_add(at); let _a2 = (w & 4294967295u64); set_sum_word(heap, sum, _a1, _a2) };
        carry = (w).wrapping_shr((32i64) as u32);
        at = (at).wrapping_add(1i64);
        i = (i).wrapping_add(1i64);
    }
}

pub fn set_sum_word(heap: &mut crate::source_vm::Heap, mut sum: crate::value::Value, i: i64, w: u64) {
    let mut f: f64 = ((w) as f64);
    { let _a0 = ((({ let _a1 = ((crate::value::id(sum)) as i64); crate::source_vm::node(&*(heap), _a1) }.start) as i64)).wrapping_add(i); let _a2 = crate::value::number(f); crate::source_vm::set_slot(heap, _a0, _a2) };
}

pub fn sum_close(job: &mut crate::source_vm::Job<'_>, at: i64, mut e: crate::value::Value) {
    
    job.frames[(at) as usize].input = e;
    let mut it: crate::value::Value = { let _a0 = job.frames[(at) as usize].callee; crate::object_statics::record_field(job, _a0, b"iterator" as &[u8]) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    crate::object_statics::close_guard(job, at, 7i64);
    let (mut ready, mut m) = { let _a1 = crate::realm::Builtin::MathSumPrecise; crate::object_statics::read_field(job, at, _a1, it, b"return" as &[u8], 6i64) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if ready {
        sum_return(job, at, m);
    }
}

pub fn sum_return(job: &mut crate::source_vm::Job<'_>, at: i64, mut method: crate::value::Value) {
    
    let mut m: crate::value::Value = crate::source_vm::form_value(job.heap, method);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if ((crate::value::tag(m) <= 1i64) || !(crate::function_calls::is_callable(&*(job.heap), m))) {
        sum_rethrow(job, at);
        return;
    }
    let mut it: crate::value::Value = { let _a0 = job.frames[(at) as usize].callee; crate::object_statics::record_field(job, _a0, b"iterator" as &[u8]) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    job.frames[(at) as usize].pc = 7i64;
    crate::function_calls::call_accessor(job, m, it, &[]);
}

pub fn sum_rethrow(job: &mut crate::source_vm::Job<'_>, at: i64) {
    crate::object_statics::close_unguard(job, at, 7i64);
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    { let _a0 = frame.input; crate::source_vm::raise(job, _a0, frame) };
}

#[inline(always)]
pub fn inverse_sinh(x: f64) -> f64 { bbp_rt::externs::asinh(x) }

#[inline(always)]
pub fn inverse_cosh(x: f64) -> f64 { bbp_rt::externs::acosh(x) }

#[inline(always)]
pub fn inverse_tanh(x: f64) -> f64 { bbp_rt::externs::atanh(x) }

