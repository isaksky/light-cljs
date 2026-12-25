// Differential oracle for Stage 7G: bbp-vm gs_std_std.
// Zero edits to Rust src/ or crates/.
use bbp_host::arena::IsolateArena;
use bbp_host::bbp_vm::gs_std_std::{self, ByteSet};
use std::time::Instant;

fn cmd_parse_digit() {
    for base in [2i64, 8, 10, 16, 36] {
        print!("base={base}:");
        for c in 0..256u32 {
            let d = gs_std_std::parse_digit(c as u8, base);
            if d >= 0 {
                print!(" {c}={d}");
            }
        }
        println!();
    }
}

fn cmd_parse_int() {
    let inputs = [
        "", "+", "-", "0", "-0", "+42", "-42",
        "9223372036854775807", "9223372036854775808",
        "-9223372036854775808", "-9223372036854775809",
        "7fffffffffffffff", "-8000000000000000", "8000000000000000",
        "101010", "zzzz", "ZZZZ", "12g", " 1", "1 ", "1_0",
    ];
    for base in [1i64, 2, 8, 10, 16, 36, 37] {
        for inp in inputs {
            let (v, ok) = gs_std_std::parse_int(inp.as_bytes(), base);
            println!("b={base} s='{inp}' ok={ok} v={v}");
        }
    }
}

fn cmd_byteset() {
    let mut s1 = ByteSet::default();
    s1.members[0] = true;
    s1.members[1] = true;
    let mut s2 = ByteSet::default();
    s2.members[2] = true;
    s2.members[8] = true;
    let hay1: [u8; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 0, 16];
    let hay2: [u8; 5] = [1, 2, 3, 4, 5];
    let hay3: [u8; 0] = [];
    println!("fa1={}", gs_std_std::find_any(&hay1, &s1));
    println!("fa2={}", gs_std_std::find_any(&hay2, &s1));
    println!("fa3={}", gs_std_std::find_any(&hay3, &s1));
    println!("fa4={}", gs_std_std::find_any(&hay1, &s2));
    for d in [-1i64, 0, 1, 2, 3, 10] {
        println!(
            "fp d={d} r1={} r2={}",
            gs_std_std::byte_set_pair(&hay1, &s1, d, &s2),
            gs_std_std::byte_set_pair(&hay2, &s1, d, &s2)
        );
    }
}

fn cmd_primitives() {
    println!(
        "i64 min={} max={} abs={} min_abs={}",
        gs_std_std::min__i64(-5, 3),
        gs_std_std::max__i64(-5, 3),
        gs_std_std::abs__i64(-42),
        gs_std_std::abs__i64(i64::MIN)
    );
    println!(
        "u32 min={} max={}",
        gs_std_std::min__u32(7, 3),
        gs_std_std::max__u32(7, 3)
    );
    let nan = f64::from_bits(0x7ff8_0000_0000_0001);
    let pz = 0.0f64;
    let nz = -0.0f64;
    println!(
        "f64 min_nn={} min_1n={} min_pn={} max_np={}",
        gs_std_std::min__f64(nan, 1.0).to_bits(),
        gs_std_std::min__f64(1.0, nan).to_bits(),
        gs_std_std::min__f64(pz, nz).to_bits(),
        gs_std_std::max__f64(nz, pz).to_bits()
    );
    println!(
        "abs f64={} nz={} f32={}",
        gs_std_std::abs__f64(-3.25).to_bits(),
        gs_std_std::abs__f64(nz).to_bits(),
        gs_std_std::abs__f32(-1.5).to_bits()
    );
    let mut fbuf = *b"3.141592653589793";
    let (fv, fok) = gs_std_std::parse_flt(&mut fbuf);
    println!("pflt ok={fok} bits={}", fv.to_bits());
    let mut lo = 0u64;
    let hi = gs_std_std::mul_wide(u64::MAX, u64::MAX, &mut lo);
    let mut ck = 0u64;
    let sc = gs_std_std::add_carry(u64::MAX, 1, 1, &mut ck);
    let mut bk = 0u64;
    let sd = gs_std_std::sub_borrow(0, 1, 1, &mut bk);
    println!(
        "bits clz={} ctz={} pop={} mhi={} mw={hi},{lo} ac={sc},{ck} sb={sd},{bk}",
        gs_std_std::clz(256),
        gs_std_std::ctz(256),
        gs_std_std::popcount(0xdead_beef),
        gs_std_std::mul_hi(u64::MAX, 2)
    );
    println!(
        "rot r32={},{} r64={},{}",
        gs_std_std::rotl32(0x1234_5678, 8),
        gs_std_std::rotr32(0x1234_5678, 8),
        gs_std_std::rotl64(0x1234_5678_9abc_def0, 12),
        gs_std_std::rotr64(0x1234_5678_9abc_def0, 12)
    );
    println!(
        "bswap {},{},{}",
        gs_std_std::byte_swap16(0x1234),
        gs_std_std::byte_swap32(0x1234_5678),
        gs_std_std::byte_swap64(0x0102_0304_0506_0708)
    );
    let r = gs_std_std::rng::default();
    let mut xs = vec![3i64, 1, 2];
    xs.sort();
    let (s0, s1, s2) = (xs[0], xs[1], xs[2]);
    xs.reverse();
    println!("misc rng={} sort={s0},{s1},{s2} rev={},{},{}", r.s, xs[0], xs[1], xs[2]);
}

fn cmd_bench() {
    let mut hay = Vec::with_capacity(2048);
    for i in 0..2047u64 {
        hay.push(((i % 200) + 1) as u8);
    }
    hay.push(0);
    let mut bs = ByteSet::default();
    bs.members[0] = true;
    let _ = gs_std_std::find_any(&hay, &bs);
    let mut best_b = u128::MAX;
    let mut chk_b = 0u64;
    for _ in 0..5 {
        let t0 = Instant::now();
        let mut acc = 0i64;
        for _ in 0..2000u64 {
            acc = acc.wrapping_add(gs_std_std::find_any(&hay, &bs));
        }
        let dt = t0.elapsed().as_nanos();
        chk_b = acc as u64;
        best_b = best_b.min(dt);
    }

    let mut num = *b"-922337203685477580";
    let _ = gs_std_std::parse_int(&num, 10);
    let mut best_p = u128::MAX;
    let mut chk_p = 0u64;
    for _ in 0..5 {
        let t0 = Instant::now();
        let mut acc = 0u64;
        for i in 0..20000u64 {
            num[18] = b'0' + (i % 10) as u8;
            let (v, ok) = gs_std_std::parse_int(&num, 10);
            acc = acc.wrapping_add((v as u64) ^ (ok as u64));
        }
        let dt = t0.elapsed().as_nanos();
        chk_p = acc;
        best_p = best_p.min(dt);
    }
    println!("bench byteset-find ms={:.3} checksum={chk_b}", best_b as f64 / 1_000_000.0);
    println!("bench parse-int ms={:.3} checksum={chk_p}", best_p as f64 / 1_000_000.0);
}

fn main() {
    let mut arena = IsolateArena::new(64 * 1024 * 1024).expect("arena");
    arena.with(|| {
        let args: Vec<String> = std::env::args().collect();
        match args.get(1).map(|s| s.as_str()) {
            Some("parse-digit") => cmd_parse_digit(),
            Some("parse-int") => cmd_parse_int(),
            Some("byteset") => cmd_byteset(),
            Some("primitives") => cmd_primitives(),
            Some("bench") => cmd_bench(),
            _ => {
                eprintln!("usage: blood_stage7g_oracle <parse-digit|parse-int|byteset|primitives|bench>");
                std::process::exit(2);
            }
        }
    });
}
