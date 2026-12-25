// Differential oracle for Stage 7E (`crates/bbp-vm` remaining non-SCC leaves).
// Emits deterministic lines matching `stage7e-*` commands in `experiments/blood-cljs`.

use bbp_host::IsolateArena;
use bbp_host::bbp_rt;
use bbp_host::bbp_vm::cell_owner;
use bbp_host::bbp_vm::gs_std_binary;
use bbp_host::bbp_vm::gs_std_math;
use bbp_host::bbp_vm::gs_std_slice_pool;
use bbp_host::bbp_vm::gs_std_slice_pool_internal;
use std::time::Instant;

fn fmt_f64_bits(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}

fn fmt_f32_bits(x: f32) -> String {
    format!("{:08x}", x.to_bits())
}

fn cmd_binary() {
    let mut out = bbp_rt::ArenaVec::<u8>::new();
    gs_std_binary::write_u16le(&mut out, 0xbeef);
    gs_std_binary::write_u32le(&mut out, 0x1234_5678);
    gs_std_binary::write_u64le(&mut out, 0x0102_0304_0506_0708);
    gs_std_binary::write_i32le(&mut out, -42);
    gs_std_binary::write_i64le(&mut out, -1_234_567_890_123);
    gs_std_binary::write_f64le(&mut out, -3.25);

    let data = &out[..];
    print!("bytes len={}", data.len());
    print!(" hex=");
    for b in data {
        print!("{:02x}", b);
    }
    println!();

    let (u16v, u16ok) = gs_std_binary::read_u16le(data, 0);
    let (u32v, u32ok) = gs_std_binary::read_u32le(data, 2);
    let (u64v, u64ok) = gs_std_binary::read_u64le(data, 6);
    let (i32v, i32ok) = gs_std_binary::read_i32le(data, 14);
    let (f32v, f32ok) = gs_std_binary::read_f32le(data, 2);
    let (f64v, f64ok) = gs_std_binary::read_f64le(data, 26);
    let (oob16, oob16ok) = gs_std_binary::read_u16le(data, (data.len() as i64) - 1);
    let (oob32, oob32ok) = gs_std_binary::read_u32le(data, -1);
    let (oob64, oob64ok) = gs_std_binary::read_u64le(data, (data.len() as i64) - 7);
    let (oob_i32, oob_i32ok) = gs_std_binary::read_i32le(data, i64::MAX);
    println!("u16 ok={} val={:04x}", u16ok as u8, u16v);
    println!("u32 ok={} val={:08x}", u32ok as u8, u32v);
    println!("u64 ok={} val={:016x}", u64ok as u8, u64v);
    println!("i32 ok={} val={}", i32ok as u8, i32v);
    println!("f32 ok={} bits={}", f32ok as u8, fmt_f32_bits(f32v));
    println!("f64 ok={} bits={}", f64ok as u8, fmt_f64_bits(f64v));
    println!("oob16 ok={} val={}", oob16ok as u8, oob16);
    println!("oob32 ok={} val={}", oob32ok as u8, oob32);
    println!("oob64 ok={} val={}", oob64ok as u8, oob64);
    println!("oob_i32 ok={} val={}", oob_i32ok as u8, oob_i32);
    println!(
        "range ok0={} ok1={} ok2={} ok3={}",
        gs_std_binary::range_ok(data, 0, data.len() as i64) as u8,
        gs_std_binary::range_ok(data, 0, (data.len() as i64) + 1) as u8,
        gs_std_binary::range_ok(data, -1, 1) as u8,
        gs_std_binary::range_ok(data, data.len() as i64, 0) as u8,
    );
    println!(
        "bits f64={} f32={}",
        fmt_f64_bits(gs_std_binary::f64_of_bits(gs_std_binary::bits_of_f64(-0.0))),
        fmt_f32_bits(gs_std_binary::f32_of_bits(gs_std_binary::bits_of_f32(-0.0))),
    );
}

fn cmd_math() {
    println!(
        "const PI={} TAU={} E={} INF={} NAN={}",
        fmt_f64_bits(gs_std_math::PI),
        fmt_f64_bits(gs_std_math::TAU),
        fmt_f64_bits(gs_std_math::E),
        fmt_f64_bits(gs_std_math::INF),
        gs_std_math::NAN.is_nan() as u8,
    );

    let xs: [f64; 18] = [
        0.0,
        -0.0,
        1.0,
        -1.0,
        0.5,
        -0.5,
        1.5,
        -1.5,
        2.5,
        -2.5,
        0.123456789012345,
        -0.123456789012345,
        3.25,
        10.75,
        1.0e-12,
        1.0e12,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ];
    let f64_u1: [(&str, fn(f64) -> f64); 19] = [
        ("trunc", gs_std_math::trunc__f64),
        ("floor", gs_std_math::floor__f64),
        ("ceil", gs_std_math::ceil__f64),
        ("round", gs_std_math::round__f64),
        ("sqrt", gs_std_math::sqrt__f64),
        ("acos", gs_std_math::acos__f64),
        ("asin", gs_std_math::asin__f64),
        ("atan", gs_std_math::atan__f64),
        ("cos", gs_std_math::cos__f64),
        ("sin", gs_std_math::sin__f64),
        ("tan", gs_std_math::tan__f64),
        ("exp", gs_std_math::exp__f64),
        ("exp2", gs_std_math::exp2__f64),
        ("log", gs_std_math::log__f64),
        ("log2", gs_std_math::log2__f64),
        ("log10", gs_std_math::log10__f64),
        ("sinh", gs_std_math::sinh__f64),
        ("cosh", gs_std_math::cosh__f64),
        ("tanh", gs_std_math::tanh__f64),
    ];
    let f64_u1b: [(&str, fn(f64) -> f64); 3] = [
        ("expm1", gs_std_math::expm1__f64),
        ("log1p", gs_std_math::log1p__f64),
        ("cbrt", gs_std_math::cbrt__f64),
    ];
    for &(name, f) in f64_u1.iter().chain(f64_u1b.iter()) {
        for (i, &x) in xs.iter().enumerate() {
            let r = f(x);
            let s = if r.is_nan() {
                "NaN".to_string()
            } else {
                fmt_f64_bits(r)
            };
            println!("f64 {name} {i} {s}");
        }
    }
    let ys: [f64; 6] = [0.0, -0.0, 2.0, -3.0, 0.5, f64::INFINITY];
    let f64_u2: [(&str, fn(f64, f64) -> f64); 4] = [
        ("copysign", gs_std_math::copysign__f64_f64),
        ("pow", gs_std_math::pow__f64_f64),
        ("atan2", gs_std_math::atan2__f64_f64),
        ("hypot", gs_std_math::hypot__f64_f64),
    ];
    for &(name, f) in &f64_u2 {
        for (i, &x) in xs.iter().step_by(3).enumerate() {
            for (j, &y) in ys.iter().enumerate() {
                let r = f(x, y);
                let s = if r.is_nan() {
                    "NaN".to_string()
                } else {
                    fmt_f64_bits(r)
                };
                println!("f64_2 {name} {i}_{j} {s}");
            }
        }
    }
    for (i, &x) in xs.iter().step_by(3).enumerate() {
        let r = gs_std_math::mul_add__f64_f64(x, 1.5, -0.25);
        let s = if r.is_nan() { "NaN".to_string() } else { fmt_f64_bits(r) };
        println!("f64_fma {i} {s}");
        println!("finite {i} {}", gs_std_math::is_finite(x) as u8);
    }
    println!("finite nan {}", gs_std_math::is_finite(f64::NAN) as u8);

    let xsf: [f32; 12] = [
        0.0, -0.0, 1.0, -1.0, 0.5, -0.5, 1.5, -1.5, 2.5, 0.25, 10.75, f32::INFINITY,
    ];
    let f32_u1: [(&str, fn(f32) -> f32); 22] = [
        ("trunc", gs_std_math::trunc__f32),
        ("floor", gs_std_math::floor__f32),
        ("ceil", gs_std_math::ceil__f32),
        ("round", gs_std_math::round__f32),
        ("sqrt", gs_std_math::sqrt__f32),
        ("acos", gs_std_math::acos__f32),
        ("asin", gs_std_math::asin__f32),
        ("atan", gs_std_math::atan__f32),
        ("cos", gs_std_math::cos__f32),
        ("sin", gs_std_math::sin__f32),
        ("tan", gs_std_math::tan__f32),
        ("exp", gs_std_math::exp__f32),
        ("exp2", gs_std_math::exp2__f32),
        ("log", gs_std_math::log__f32),
        ("log2", gs_std_math::log2__f32),
        ("log10", gs_std_math::log10__f32),
        ("sinh", gs_std_math::sinh__f32),
        ("cosh", gs_std_math::cosh__f32),
        ("tanh", gs_std_math::tanh__f32),
        ("expm1", gs_std_math::expm1__f32),
        ("log1p", gs_std_math::log1p__f32),
        ("cbrt", gs_std_math::cbrt__f32),
    ];
    for &(name, f) in &f32_u1 {
        for (i, &x) in xsf.iter().enumerate() {
            let r = f(x);
            let s = if r.is_nan() {
                "NaN".to_string()
            } else {
                fmt_f32_bits(r)
            };
            println!("f32 {name} {i} {s}");
        }
    }
    let ysf: [f32; 4] = [0.0, -0.0, 2.0, -3.0];
    let f32_u2: [(&str, fn(f32, f32) -> f32); 4] = [
        ("copysign", gs_std_math::copysign__f32_f32),
        ("pow", gs_std_math::pow__f32_f32),
        ("atan2", gs_std_math::atan2__f32_f32),
        ("hypot", gs_std_math::hypot__f32_f32),
    ];
    for &(name, f) in &f32_u2 {
        for (i, &x) in xsf.iter().step_by(3).enumerate() {
            for (j, &y) in ysf.iter().enumerate() {
                let r = f(x, y);
                let s = if r.is_nan() {
                    "NaN".to_string()
                } else {
                    fmt_f32_bits(r)
                };
                println!("f32_2 {name} {i}_{j} {s}");
            }
        }
    }
    for (i, &x) in xsf.iter().step_by(3).enumerate() {
        let r = gs_std_math::mul_add__f32_f32(x, 1.5, -0.25);
        let s = if r.is_nan() { "NaN".to_string() } else { fmt_f32_bits(r) };
        println!("f32_fma {i} {s}");
    }
}

fn cmd_cell_owner() {
    let f = cell_owner::Flat::default();
    let req = cell_owner::Request::default();
    let ans_def = cell_owner::Answer::default();
    let ans_ex = cell_owner::exchange(req);
    let st = cell_owner::Store::default();
    let e = cell_owner::Entry::default();
    println!(
        "consts flat=({},{},{},{},{}) flavor=({},{},{}) op=({},{},{},{},{},{},{},{},{}) err=({},{},{},{},{},{},{},{}) delay=({},{},{},{},{})",
        cell_owner::flat_kind__Undefined,
        cell_owner::flat_kind__Null,
        cell_owner::flat_kind__Bool,
        cell_owner::flat_kind__Number,
        cell_owner::flat_kind__Keyword,
        cell_owner::cell_flavor__Atom,
        cell_owner::cell_flavor__Volatile,
        cell_owner::cell_flavor__Delay,
        cell_owner::cell_op__None,
        cell_owner::cell_op__New,
        cell_owner::cell_op__Load,
        cell_owner::cell_op__Store,
        cell_owner::cell_op__CompareAndSet,
        cell_owner::cell_op__Force,
        cell_owner::cell_op__Settle,
        cell_owner::cell_op__Release,
        cell_owner::cell_op__Stop,
        cell_owner::cell_error__None,
        cell_owner::cell_error__Budget,
        cell_owner::cell_error__NoCell,
        cell_owner::cell_error__Halting,
        cell_owner::cell_error__NoOwner,
        cell_owner::cell_error__Encode,
        cell_owner::cell_error__Cycle,
        cell_owner::cell_error__NotClaim,
        cell_owner::delay_state__Pending,
        cell_owner::delay_state__Claimed,
        cell_owner::delay_state__Realized,
        cell_owner::delay_state__Failed,
        cell_owner::delay_state__Waiting,
    );
    println!(
        "flat kind={} num={} id={} data={} root={} nodes={}",
        f.kind,
        fmt_f64_bits(f.number),
        f.identity,
        f.data.len(),
        f.root,
        f.nodes.len()
    );
    println!(
        "ans_def ok={} err={} cell={} state={} epoch={}",
        ans_def.ok as u8, ans_def.error, ans_def.cell, ans_def.state, ans_def.epoch
    );
    println!(
        "ans_ex ok={} err={} cell={} state={} epoch={} val_kind={}",
        ans_ex.ok as u8, ans_ex.error, ans_ex.cell, ans_ex.state, ans_ex.epoch, ans_ex.value.kind
    );
    println!(
        "store entries={} edges={} held={} next={} limit={} entry_flavor={} entry_kind={} entry_state={}",
        st.entries.len(),
        st.edges.len(),
        st.held,
        st.next,
        st.limit,
        e.flavor,
        e.kind,
        e.state
    );
}

fn cmd_slice_pool() {
    let mut p8 = gs_std_slice_pool::slice_pool__u8::default();
    let p64 = gs_std_slice_pool::slice_pool__i64::default();
    let n = gs_std_slice_pool_internal::node::default();
    let trimmed = gs_std_slice_pool_internal::trim_pages(
        &mut p8.nodes,
        &mut p8.tree,
        &mut p8.items[..],
        1,
    );
    println!(
        "pool u8=({},{},{},{},{}) i64=({},{},{},{},{}) node=({},{},{}) trim={}",
        p8.items.len(),
        p8.nodes.len(),
        p8.tree.root,
        p8.tree.height,
        p8.tree.chain,
        p64.items.len(),
        p64.nodes.len(),
        p64.tree.root,
        p64.tree.height,
        p64.tree.chain,
        n.n,
        n.link,
        n.data.len(),
        trimmed as u8,
    );
}

fn cmd_bench() {
    let run_math = || -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for round in 0..5_000u64 {
            let x = ((round % 997) as f64) * 0.013 + 0.1;
            let v = gs_std_math::sin__f64(x)
                + gs_std_math::cos__f64(x)
                + gs_std_math::exp__f64(x * 0.1)
                + gs_std_math::log1p__f64(x)
                + gs_std_math::sqrt__f64(x + 1.0)
                + gs_std_math::atan2__f64_f64(x, 1.5);
            h = h.wrapping_add(v.to_bits());
        }
        h
    };
    let _ = run_math();
    let mut best_math = u128::MAX;
    let mut chk_math = 0u64;
    for _ in 0..5 {
        let t0 = Instant::now();
        chk_math = run_math();
        best_math = best_math.min(t0.elapsed().as_nanos());
    }
    println!(
        "bench math-loop ms={:.3} checksum={chk_math}",
        best_math as f64 / 1_000_000.0
    );

    let run_bin = || -> u64 {
        let mut buf = bbp_rt::ArenaVec::<u8>::new();
        let mut sum: u64 = 0;
        for i in 0..20_000u64 {
            buf.clear();
            gs_std_binary::write_u64le(&mut buf, i.wrapping_mul(0x9e37_79b9_7f4a_7c15));
            gs_std_binary::write_u32le(&mut buf, (i as u32).wrapping_mul(31));
            gs_std_binary::write_u16le(&mut buf, (i as u16).wrapping_add(7));
            let s = &buf[..];
            let (a, _) = gs_std_binary::read_u64le(s, 0);
            let (b, _) = gs_std_binary::read_u32le(s, 8);
            let (c, _) = gs_std_binary::read_u16le(s, 12);
            sum = sum.wrapping_add(a ^ (b as u64) ^ (c as u64));
        }
        sum
    };
    let _ = run_bin();
    let mut best_bin = u128::MAX;
    let mut chk_bin = 0u64;
    for _ in 0..5 {
        let t0 = Instant::now();
        chk_bin = run_bin();
        best_bin = best_bin.min(t0.elapsed().as_nanos());
    }
    println!(
        "bench binary-codec ms={:.3} checksum={chk_bin}",
        best_bin as f64 / 1_000_000.0
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let mut arena = IsolateArena::new(64 * 1024 * 1024).expect("arena");
    arena.with(|| match mode {
        "binary" => cmd_binary(),
        "math" => cmd_math(),
        "cell-owner" => cmd_cell_owner(),
        "slice-pool" => cmd_slice_pool(),
        "bench" => cmd_bench(),
        _ => {
            eprintln!("usage: blood_stage7e_oracle <binary|math|cell-owner|slice-pool|bench>");
            std::process::exit(2);
        }
    });
}
