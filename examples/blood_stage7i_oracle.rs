// Differential oracle for Stage 7I: pure Heap-independent ECMAScript runtime
// algorithms from bbp-vm (`date`, `math_object`, `uri`, `string_case`).
use bbp_host::IsolateArena;
use bbp_host::bbp_rt::ArenaVec;
use bbp_host::bbp_vm::{date, math_object, string_case, uri};
use std::io::{self, Write};
use std::time::Instant;

const FNV_PRIME: u64 = 0x100000001b3;

fn fnv_mix(h: u64, x: u64) -> u64 {
    (h ^ x).wrapping_mul(FNV_PRIME)
}

fn date_times() -> &'static [f64] {
    &[
        0.0,
        -0.0,
        1.0,
        -1.0,
        86400000.0,
        -86400000.0,
        1700000000000.0,
        -2208988800000.0,
        946684800000.0,
        951782400000.0, // 2000-02-29 leap day
        4102444800000.0, // 2100-01-01 non-leap century
        8640000000000000.0,
        -8640000000000000.0,
        8640000000000001.0,
        -8640000000000001.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        1234567890.9,
        -1234567890.9,
    ]
}

fn math_inputs() -> Vec<f64> {
    vec![
        0.0,
        -0.0,
        0.5,
        -0.5,
        1.5,
        -1.5,
        2.5,
        -2.5,
        0.49999999999999994,
        -0.5000000000000001,
        1.0,
        2.0,
        8.0,
        1024.0,
        3.0,
        f64::from_bits(1), // smallest subnormal
        f64::from_bits(1 << 20), // power-of-2 subnormal
        f64::from_bits(1 << 51),
        65504.0, // max f16
        65519.0,
        65520.0, // overflows f16 to inf
        -65520.0,
        6.103515625e-5, // smallest normal f16
        5.960464477539063e-8, // smallest subnormal f16
        2.9802322387695312e-8, // half smallest subnormal f16
        2.9802322387695316e-8,
        1.0 + 1.0 / 2048.0,
        1.0 + 3.0 / 2048.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        1e20,
        -1e20,
        3.141592653589793,
    ]
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let mut arena = IsolateArena::new(32 * 1024 * 1024).expect("arena");
    let mut out = Vec::new();
    arena.with(|| match mode {
        "date" => {
            for &t in date_times() {
                let tc = date::time_clip(t);
                let (ok, f) = date::date_fields(t);
                let _ = writeln!(
                    out,
                    "df {:016x} tc={:016x} ok={} y={} mo={} d={} h={} mi={} s={} ms={} wd={}",
                    t.to_bits(),
                    tc.to_bits(),
                    if ok { 1 } else { 0 },
                    f.year,
                    f.month,
                    f.date,
                    f.hours,
                    f.minutes,
                    f.seconds,
                    f.ms,
                    f.weekday
                );
            }
            let triples: &[(f64, f64, f64)] = &[
                (1970.0, 0.0, 1.0),
                (2000.0, 1.0, 29.0),
                (2024.0, 12.0, 31.0),
                (2024.0, -1.0, 0.0),
                (1900.0, 2.0, 1.0),
                (2e16, 5.0, 10.0),
                (3e16, 5.0, 10.0),
                (f64::NAN, 0.0, 1.0),
                (2020.0, f64::INFINITY, 1.0),
            ];
            for &(y, m, d) in triples {
                let (day, exact) = date::make_day(y, m, d);
                let tm = date::make_time(23.0, 59.0, 59.0, 999.0);
                let md = date::make_date(day, tm);
                let (ft_ok, ft) = date::fields_time(&[y, m, d, 12.0, 30.0, 45.0, 500.0]);
                let _ = writeln!(
                    out,
                    "md {:016x},{:016x},{:016x} day={:016x} ex={} md={:016x} ftok={} ft={:016x}",
                    y.to_bits(),
                    m.to_bits(),
                    d.to_bits(),
                    day.to_bits(),
                    if exact { 1 } else { 0 },
                    md.to_bits(),
                    if ft_ok { 1 } else { 0 },
                    ft.to_bits()
                );
            }
            for y in [-400i64, -100, -4, 0, 1600, 1700, 1900, 1969, 1970, 2000, 2024, 2100] {
                let _ = writeln!(
                    out,
                    "yr {y} dfy={} ly={} fd={}",
                    date::day_from_year(y),
                    if date::leap_year(y) { 1 } else { 0 },
                    date::floor_div(y - 1970, 4)
                );
            }
        }
        "math" => {
            for x in math_inputs() {
                let mg = math_object::magnitude(x);
                let mr = math_object::math_round(x);
                let ml = math_object::math_log2(x);
                let fr = math_object::fround(x);
                let f16 = math_object::f16round(x);
                let _ = writeln!(
                    out,
                    "m {:016x} mag={:016x} rnd={:016x} log2={:016x} fr={:016x} f16={:016x}",
                    x.to_bits(),
                    mg.to_bits(),
                    mr.to_bits(),
                    ml.to_bits(),
                    fr.to_bits(),
                    f16.to_bits()
                );
            }
        }
        "uri" => {
            for c in 0i64..128 {
                let _ = writeln!(
                    out,
                    "u {c} p00={} p01={} p10={} p11={} an={} r={} hx={}",
                    if uri::uri_plain(c, false, false) { 1 } else { 0 },
                    if uri::uri_plain(c, false, true) { 1 } else { 0 },
                    if uri::uri_plain(c, true, false) { 1 } else { 0 },
                    if uri::uri_plain(c, true, true) { 1 } else { 0 },
                    if uri::uri_alpha_num(c) { 1 } else { 0 },
                    if uri::uri_reserved(c) { 1 } else { 0 },
                    uri::uri_hex(c)
                );
            }
            for &(cp, n) in &[(0x20i64, 2i64), (0x7fi64, 2), (0xc3i64, 2), (0x1234i64, 4), (0xabcdi64, 4)] {
                let mut buf = ArenaVec::new();
                uri::uri_pct(&mut buf, cp, n);
                let s: String = buf[..].iter().map(|&u| char::from_u32(u as u32).unwrap_or('?')).collect();
                let _ = writeln!(out, "pct {cp:x}/{n} {s}");
            }
        }
        "unicode" => {
            let pairs: &[(i64, i64)] = &[
                (0x1100, 0x1161), // Hangul L+V -> 0xAC00
                (0x1112, 0x1175), // Hangul L+V
                (0xAC00, 0x11A8), // Hangul LV+T -> 0xAC01
                (0xAC01, 0x11A8), // LVT + T -> -1
                (0x0041, 0x0300), // A + grave -> À
                (0x0041, 0x0301), // A + acute -> Á
                (0x0065, 0x0301), // e + acute -> é
                (0x006E, 0x0303), // n + tilde -> ñ
                (0x00C0, 0x0301), // À + acute -> -1
                (0x0041, 0x0042), // A + B -> -1
                (0x006F, 0x0308), // o + diaeresis -> ö
                (0x03B1, 0x0301), // alpha + acute -> ά
                (0x304B, 0x3099), // か + voiced -> が
                (0x1F600, 0x0301), // emoji -> -1
                (0, 0),
            ];
            for &(a, b) in pairs {
                let _ = writeln!(out, "cmp {a:x} {b:x} {}", string_case::unicode_compose(a, b));
            }
        }
        "bench" => {
            let times = date_times();
            let mut best_d = u64::MAX;
            let mut chk_d = 0u64;
            for _ in 0..5 {
                let t0 = Instant::now();
                let mut h = 0u64;
                for _ in 0..5000 {
                    for &t in times {
                        let (ok, f) = date::date_fields(t);
                        h = fnv_mix(h, (if ok { 1 } else { 0 }) ^ (f.year as u64) ^ (f.date as u64) ^ (f.ms as u64));
                    }
                }
                let dt = t0.elapsed().as_nanos() as u64;
                chk_d = h;
                if dt < best_d { best_d = dt; }
            }

            let inputs = math_inputs();
            let mut best_m = u64::MAX;
            let mut chk_m = 0u64;
            for _ in 0..5 {
                let t0 = Instant::now();
                let mut h = 0u64;
                for _ in 0..10000 {
                    for &x in &inputs {
                        h = fnv_mix(h, math_object::f16round(x).to_bits() ^ math_object::math_round(x).to_bits());
                    }
                }
                let dt = t0.elapsed().as_nanos() as u64;
                chk_m = h;
                if dt < best_m { best_m = dt; }
            }

            let _ = writeln!(out, "bench date-fields ms={:.3} checksum={chk_d}", best_d as f64 / 1_000_000.0);
            let _ = writeln!(out, "bench math-f16-round ms={:.3} checksum={chk_m}", best_m as f64 / 1_000_000.0);
        }
        other => {
            eprintln!("unknown mode: {other}");
            std::process::exit(2);
        }
    });
    io::stdout().write_all(&out).expect("write stdout");
}
