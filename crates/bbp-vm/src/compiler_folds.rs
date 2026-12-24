// Emitted from crates/big-boy-pants-js/src/compiler_folds.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum FoldStep {
    Unknown,
    Keep,
    Inc,
    Dec,
    Odd,
    Even,
    Positive,
    Negative,
    Zero,
}
unsafe impl bbp_rt::Pod for FoldStep {}
impl bbp_rt::GooseDisplay for FoldStep {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            FoldStep::Unknown => b"FoldStep.Unknown",
            FoldStep::Keep => b"FoldStep.Keep",
            FoldStep::Inc => b"FoldStep.Inc",
            FoldStep::Dec => b"FoldStep.Dec",
            FoldStep::Odd => b"FoldStep.Odd",
            FoldStep::Even => b"FoldStep.Even",
            FoldStep::Positive => b"FoldStep.Positive",
            FoldStep::Negative => b"FoldStep.Negative",
            FoldStep::Zero => b"FoldStep.Zero",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct FoldKeys {
    pub mapper: crate::value::Value,
    pub filter: crate::value::Value,
    pub inc: crate::value::Value,
    pub dec: crate::value::Value,
    pub identity: crate::value::Value,
    pub odd: crate::value::Value,
    pub even: crate::value::Value,
    pub zero: crate::value::Value,
    pub positive: crate::value::Value,
    pub negative: crate::value::Value,
    pub integer: crate::value::Value,
    pub numeric: crate::value::Value,
    pub fn_name: crate::value::Value,
    pub nan: crate::value::Value,
    pub parse_int: crate::value::Value,
    pub parse_float: crate::value::Value,
}
unsafe impl bbp_rt::Pod for FoldKeys {}
impl Default for FoldKeys {
    fn default() -> Self {
        Self {
            mapper: crate::value::js_hole(),
            filter: crate::value::js_hole(),
            inc: crate::value::js_hole(),
            dec: crate::value::js_hole(),
            identity: crate::value::js_hole(),
            odd: crate::value::js_hole(),
            even: crate::value::js_hole(),
            zero: crate::value::js_hole(),
            positive: crate::value::js_hole(),
            negative: crate::value::js_hole(),
            integer: crate::value::js_hole(),
            numeric: crate::value::js_hole(),
            fn_name: crate::value::js_hole(),
            nan: crate::value::js_hole(),
            parse_int: crate::value::js_hole(),
            parse_float: crate::value::js_hole(),
        }
    }
}

pub fn fold_range(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value]) -> crate::value::Value {
    if ((((((args).len() as i64) != 7i64) || !(crate::value::is_object(bbp_rt::idx_nobc(&(args)[..], (1i64) as usize)))) || !(crate::value::is_number(bbp_rt::idx_nobc(&(args)[..], (5i64) as usize)))) || !(crate::value::is_number(bbp_rt::idx_nobc(&(args)[..], (6i64) as usize)))) {
        return crate::value::js_hole();
    }
    
    
    
    
    let mut stages: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (1i64) as usize);
    let a: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(stages)) as i64); crate::source_vm::node(&*(job.heap), _a0) });
    let mut depth: i64 = ((a.length) as i64);
    let mut count: i64 = crate::source_vm::number_index(bbp_rt::idx_nobc(&(args)[..], (4i64) as usize));
    if (((((((a.kind != 1i8) || crate::source_vm::initialized(&a)) || (depth < 1i64)) || (depth > 32i64)) || (count < 1i64)) || ((count).wrapping_mul(depth) > 4194304i64)) || !({ let _a1 = { let _a2 = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize); let _a3 = job.heap.intrinsic_keys.call_key; crate::compiler_intrinsics::data_slot(job.heap, _a2, _a3) }; let _a4 = crate::realm::Builtin::FunctionPrototypeCall; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a1, _a4) })) {
        return crate::value::js_hole();
    }
    let mut rf: crate::value::Value = { let _a5 = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize); let _a6 = job.heap.intrinsic_keys.vectors.arity_two; crate::compiler_intrinsics::data_slot(job.heap, _a5, _a6) };
    if ((((!(crate::value::is_object(rf)) || ((((rf != job.heap.intrinsic_keys.chunks.sum) && (rf != job.heap.intrinsic_keys.chunks.difference)) && (rf != job.heap.intrinsic_keys.chunks.product)) && (rf != job.heap.intrinsic_keys.chunks.quotient))) || { let _a7 = job.heap.intrinsic_keys.folds.nan; crate::source_vm::lexical_entry(job, _a7) }.found) || { let _a8 = job.heap.intrinsic_keys.folds.parse_int; crate::source_vm::lexical_entry(job, _a8) }.found) || { let _a9 = job.heap.intrinsic_keys.folds.parse_float; crate::source_vm::lexical_entry(job, _a9) }.found) {
        return crate::value::js_hole();
    }
    let mut steps: [FoldStep; 32] = [FoldStep::Unknown; 32i64 as usize];
    for i in 0i64..(depth) {
        let mut op: FoldStep = { let _a10 = { let _a11 = ((depth).wrapping_sub(1i64)).wrapping_sub(i); crate::compiler_intrinsics::dense_slot(&*(job.heap), stages, _a11) }; fold_step(job.heap, _a10) };
        if (op == FoldStep::Unknown) {
            return crate::value::js_hole();
        }
        steps[(i) as usize] = op;
    }
    let mut have: bool = (bbp_rt::idx_nobc(&(args)[..], (3i64) as usize) == crate::value::boolean(true));
    if (have && !(crate::value::is_number(bbp_rt::idx_nobc(&(args)[..], (2i64) as usize)))) {
        return crate::value::js_hole();
    }
    let mut result: f64 = if have {
        crate::value::num(bbp_rt::idx_nobc(&(args)[..], (2i64) as usize))
    } else { 0.0f64 };
    let mut start: f64 = crate::value::num(bbp_rt::idx_nobc(&(args)[..], (5i64) as usize));
    let mut stride: f64 = crate::value::num(bbp_rt::idx_nobc(&(args)[..], (6i64) as usize));
    while (count > 0i64) {
        let mut size: i64 = crate::gs_std_std::min__i64(count, 32i64);
        for i in 0i64..(size) {
            let mut x: f64 = (start + (((i) as f64) * stride));
            let mut keep: bool = true;
            for &step in (&mut (steps)[(0i64) as usize..(depth) as usize])[..].iter() {
                if !(crate::numeric_loop::safe_integer(x)) {
                    return crate::value::js_hole();
                }
                match step {
                    FoldStep::Keep => {
                    },
                    FoldStep::Inc => {
                        x += 1.0f64;
                    },
                    FoldStep::Dec => {
                        x -= 1.0f64;
                    },
                    FoldStep::Odd => {
                        keep = ((((x) as i64) & 1i64) != 0i64);
                    },
                    FoldStep::Even => {
                        keep = ((((x) as i64) & 1i64) == 0i64);
                    },
                    FoldStep::Positive => {
                        keep = (x > 0.0f64);
                    },
                    FoldStep::Negative => {
                        keep = (x < 0.0f64);
                    },
                    FoldStep::Zero => {
                        keep = (x == 0.0f64);
                    },
                    FoldStep::Unknown => {
                        return crate::value::js_hole();
                    },
                }
                if !(keep) {
                    break;
                }
            }
            if !(keep) {
                continue;
            }
            if !(have) {
                have = true;
                result = x;
            } else if (rf == job.heap.intrinsic_keys.chunks.sum) {
                result += x;
            } else if (rf == job.heap.intrinsic_keys.chunks.difference) {
                result -= x;
            } else if (rf == job.heap.intrinsic_keys.chunks.product) {
                result *= x;
            } else {
                result /= x;
            }
        }
        start += (((size) as f64) * stride);
        count = (count).wrapping_sub(size);
    }
    return if have {
        crate::value::number(result)
    } else { crate::value::js_hole() };
}

pub fn fold_step(h: &mut crate::source_vm::Heap, mut stage: crate::value::Value) -> FoldStep {
    
    let mut op: crate::value::Value = { let _a0 = crate::compiler_intrinsics::dense_slot(&*(h), stage, 0i64); let _a1 = h.intrinsic_keys.folds.fn_name; crate::compiler_intrinsics::data_slot(h, _a0, _a1) };
    let mut fn_value: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(h), stage, 1i64);
    if ((!(crate::value::is_object(op)) || !(crate::value::is_object(fn_value))) || !(crate::compiler_fields::ordinary_call(h, fn_value))) {
        return FoldStep::Unknown;
    }
    if (op == h.intrinsic_keys.folds.mapper) {
        if (fn_value == h.intrinsic_keys.folds.inc) {
            return FoldStep::Inc;
        }
        if (fn_value == h.intrinsic_keys.folds.dec) {
            return FoldStep::Dec;
        }
        if (fn_value == h.intrinsic_keys.folds.identity) {
            return FoldStep::Keep;
        }
    } else if (op == h.intrinsic_keys.folds.filter) {
        if (fn_value == h.intrinsic_keys.folds.odd) {
            return FoldStep::Odd;
        }
        if (fn_value == h.intrinsic_keys.folds.even) {
            return FoldStep::Even;
        }
        if (fn_value == h.intrinsic_keys.folds.zero) {
            return FoldStep::Zero;
        }
        if (fn_value == h.intrinsic_keys.folds.positive) {
            return FoldStep::Positive;
        }
        if (fn_value == h.intrinsic_keys.folds.negative) {
            return FoldStep::Negative;
        }
        if ((fn_value == h.intrinsic_keys.folds.numeric) || (fn_value == h.intrinsic_keys.folds.integer)) {
            return FoldStep::Keep;
        }
    }
    return FoldStep::Unknown;
}



pub fn fold_keys(h: &mut crate::source_vm::Heap, mut t: crate::value::Value) -> FoldKeys {
    return FoldKeys { mapper: crate::compiler_intrinsics::binding(h, t, b"mapSeq" as &[u8]), filter: crate::compiler_intrinsics::binding(h, t, b"filter" as &[u8]), inc: crate::compiler_intrinsics::binding(h, t, b"inc" as &[u8]), dec: crate::compiler_intrinsics::binding(h, t, b"dec" as &[u8]), identity: crate::compiler_intrinsics::binding(h, t, b"identity" as &[u8]), odd: crate::compiler_intrinsics::binding(h, t, b"isOdd" as &[u8]), even: crate::compiler_intrinsics::binding(h, t, b"isEven" as &[u8]), zero: crate::compiler_intrinsics::binding(h, t, b"isZero" as &[u8]), positive: crate::compiler_intrinsics::binding(h, t, b"isPositive" as &[u8]), negative: crate::compiler_intrinsics::binding(h, t, b"isNegative" as &[u8]), integer: crate::compiler_intrinsics::binding(h, t, b"isInteger" as &[u8]), numeric: crate::compiler_intrinsics::binding(h, t, b"isNumber" as &[u8]), fn_name: crate::source_vm::key_named(h, b"f" as &[u8]), nan: crate::source_vm::key_named(h, b"isNaN" as &[u8]), parse_int: crate::source_vm::key_named(h, b"parseInt" as &[u8]), parse_float: crate::source_vm::key_named(h, b"parseFloat" as &[u8]), };
}
