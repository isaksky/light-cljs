// Emitted from /Users/admin/src/goose/stdlib/math.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub const PI: f64 = 3.1415926535897931f64;
pub const TAU: f64 = 6.2831853071795862f64;
pub const E: f64 = 2.7182818284590451f64;
pub const INF: f64 = f64::INFINITY;
pub const NAN: f64 = f64::NAN;

pub fn is_finite(x: f64) -> bool {
    ((x - x) == 0.0f64)
}

#[inline(always)]
pub fn trunc__f64(x: f64) -> f64 { bbp_rt::externs::trunc(x) }

#[inline(always)]
pub fn floor__f64(x: f64) -> f64 { bbp_rt::externs::floor(x) }

#[inline(always)]
pub fn pow__f64_f64(x: f64, y: f64) -> f64 { bbp_rt::externs::gs_pow(x, y) }

#[inline(always)]
pub fn sqrt__f64(x: f64) -> f64 { bbp_rt::externs::gs_sqrt(x) }

#[inline(always)]
pub fn atan2__f64_f64(y: f64, x: f64) -> f64 { bbp_rt::externs::gs_atan2(y, x) }

#[inline(always)]
pub fn ceil__f64(x: f64) -> f64 { bbp_rt::externs::ceil(x) }

#[inline(always)]
pub fn acos__f64(x: f64) -> f64 { bbp_rt::externs::gs_acos(x) }

#[inline(always)]
pub fn asin__f64(x: f64) -> f64 { bbp_rt::externs::gs_asin(x) }

#[inline(always)]
pub fn atan__f64(x: f64) -> f64 { bbp_rt::externs::gs_atan(x) }

#[inline(always)]
pub fn cos__f64(x: f64) -> f64 { bbp_rt::externs::gs_cos(x) }

#[inline(always)]
pub fn sin__f64(x: f64) -> f64 { bbp_rt::externs::gs_sin(x) }

#[inline(always)]
pub fn tan__f64(x: f64) -> f64 { bbp_rt::externs::gs_tan(x) }

#[inline(always)]
pub fn exp__f64(x: f64) -> f64 { bbp_rt::externs::gs_exp(x) }

#[inline(always)]
pub fn log__f64(x: f64) -> f64 { bbp_rt::externs::gs_log(x) }

#[inline(always)]
pub fn log2__f64(x: f64) -> f64 { bbp_rt::externs::gs_log2(x) }

#[inline(always)]
pub fn log10__f64(x: f64) -> f64 { bbp_rt::externs::gs_log10(x) }

#[inline(always)]
pub fn sinh__f64(x: f64) -> f64 { bbp_rt::externs::gs_sinh(x) }

#[inline(always)]
pub fn cosh__f64(x: f64) -> f64 { bbp_rt::externs::gs_cosh(x) }

#[inline(always)]
pub fn tanh__f64(x: f64) -> f64 { bbp_rt::externs::gs_tanh(x) }

#[inline(always)]
pub fn expm1__f64(x: f64) -> f64 { bbp_rt::externs::gs_expm1(x) }

#[inline(always)]
pub fn log1p__f64(x: f64) -> f64 { bbp_rt::externs::gs_log1p(x) }

#[inline(always)]
pub fn cbrt__f64(x: f64) -> f64 { bbp_rt::externs::gs_cbrt(x) }

#[inline(always)]
pub fn sqrt__f32(x: f32) -> f32 { bbp_rt::externs::gs_sqrtf(x) }

#[inline(always)]
pub fn sin__f32(x: f32) -> f32 { bbp_rt::externs::gs_sinf(x) }

#[inline(always)]
pub fn cos__f32(x: f32) -> f32 { bbp_rt::externs::gs_cosf(x) }

#[inline(always)]
pub fn tan__f32(x: f32) -> f32 { bbp_rt::externs::gs_tanf(x) }

#[inline(always)]
pub fn asin__f32(x: f32) -> f32 { bbp_rt::externs::gs_asinf(x) }

#[inline(always)]
pub fn acos__f32(x: f32) -> f32 { bbp_rt::externs::gs_acosf(x) }

#[inline(always)]
pub fn atan__f32(x: f32) -> f32 { bbp_rt::externs::gs_atanf(x) }

#[inline(always)]
pub fn atan2__f32_f32(y: f32, x: f32) -> f32 { bbp_rt::externs::gs_atan2f(y, x) }

#[inline(always)]
pub fn exp__f32(x: f32) -> f32 { bbp_rt::externs::gs_expf(x) }

#[inline(always)]
pub fn log__f32(x: f32) -> f32 { bbp_rt::externs::gs_logf(x) }

#[inline(always)]
pub fn log2__f32(x: f32) -> f32 { bbp_rt::externs::gs_log2f(x) }

#[inline(always)]
pub fn log10__f32(x: f32) -> f32 { bbp_rt::externs::gs_log10f(x) }

#[inline(always)]
pub fn pow__f32_f32(x: f32, y: f32) -> f32 { bbp_rt::externs::gs_powf(x, y) }

#[inline(always)]
pub fn hypot__f64_f64(x: f64, y: f64) -> f64 { bbp_rt::externs::gs_hypot(x, y) }

#[inline(always)]
pub fn hypot__f32_f32(x: f32, y: f32) -> f32 { bbp_rt::externs::gs_hypotf(x, y) }

#[inline(always)]
pub fn cbrt__f32(x: f32) -> f32 { bbp_rt::externs::gs_cbrtf(x) }

#[inline(always)]
pub fn exp2__f64(x: f64) -> f64 { bbp_rt::externs::gs_exp2(x) }

#[inline(always)]
pub fn exp2__f32(x: f32) -> f32 { bbp_rt::externs::gs_exp2f(x) }

#[inline(always)]
pub fn expm1__f32(x: f32) -> f32 { bbp_rt::externs::gs_expm1f(x) }

#[inline(always)]
pub fn log1p__f32(x: f32) -> f32 { bbp_rt::externs::gs_log1pf(x) }

#[inline(always)]
pub fn sinh__f32(x: f32) -> f32 { bbp_rt::externs::gs_sinhf(x) }

#[inline(always)]
pub fn cosh__f32(x: f32) -> f32 { bbp_rt::externs::gs_coshf(x) }

#[inline(always)]
pub fn tanh__f32(x: f32) -> f32 { bbp_rt::externs::gs_tanhf(x) }

#[inline(always)]
pub fn mul_add__f64_f64(x: f64, y: f64, z: f64) -> f64 { bbp_rt::externs::gs_mul_add(x, y, z) }

#[inline(always)]
pub fn mul_add__f32_f32(x: f32, y: f32, z: f32) -> f32 { bbp_rt::externs::gs_mul_addf(x, y, z) }

#[inline(always)]
pub fn floor__f32(x: f32) -> f32 { bbp_rt::externs::floorf(x) }

#[inline(always)]
pub fn ceil__f32(x: f32) -> f32 { bbp_rt::externs::ceilf(x) }

#[inline(always)]
pub fn round__f64(x: f64) -> f64 { bbp_rt::externs::round(x) }

#[inline(always)]
pub fn round__f32(x: f32) -> f32 { bbp_rt::externs::roundf(x) }

#[inline(always)]
pub fn trunc__f32(x: f32) -> f32 { bbp_rt::externs::truncf(x) }

#[inline(always)]
pub fn copysign__f64_f64(x: f64, y: f64) -> f64 { bbp_rt::externs::copysign(x, y) }

#[inline(always)]
pub fn copysign__f32_f32(x: f32, y: f32) -> f32 { bbp_rt::externs::copysignf(x, y) }

