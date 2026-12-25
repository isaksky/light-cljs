// Differential oracle for Stage 6I public APIs: form_bridge constants/limits and BuildConfiguration.
// Zero edits to Rust src/ or crates/.
use light_cljs::BuildConfiguration;
use light_cljs::form_bridge::{ConversionLimits, FORM_BRIDGE_VERSION};
use std::time::Instant;

fn hex(bytes: &[u8; 32]) -> String {
    let mut s = String::with_capacity(64);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn cmd_public_api() {
    let lim = ConversionLimits::default();
    println!("version={FORM_BRIDGE_VERSION} nodes={} depth={}", lim.nodes, lim.depth);
    let mut cfg = BuildConfiguration::new();
    println!("empty={} text={} fp={}", cfg.is_empty(), cfg.text(), hex(&cfg.fingerprint()));
    if let Err(e) = cfg.insert("app/flavor", ":dev") {
        println!("err={e}");
    }
    if let Err(e) = cfg.insert_text("app/count=42") {
        println!("err={e}");
    }
    if let Err(e) = cfg.insert("app/name", "\"hi\\n\\t\\\"ok\\\"\"") {
        println!("err={e}");
    }
    if let Err(e) = cfg.insert("app/negzero", "-0.0") {
        println!("err={e}");
    }
    if let Err(e) = cfg.insert("app/flavor", ":prod") {
        println!("dup={e}");
    }
    if let Err(e) = cfg.set("app/flavor", ":release") {
        println!("err={e}");
    }
    if let Err(e) = cfg.insert(":bad/key", "1") {
        println!("badk={e}");
    }
    if let Err(e) = cfg.insert("app/dup", "{0 1 -0.0 2}") {
        println!("dupm={e}");
    }
    println!("get_flavor={}", cfg.get("app/flavor").unwrap_or("<none>"));
    println!("get_miss={}", cfg.get("app/missing").unwrap_or("<none>"));
    println!("text={}", cfg.text());
    println!("fp={}", hex(&cfg.fingerprint()));
}

fn fn_cfg_bench() -> u64 {
    let mut cfg = BuildConfiguration::new();
    if cfg.insert("app/flavor", ":dev").is_err()
        || cfg.insert("app/count", "42").is_err()
        || cfg.insert("app/flags", "#{:a :b :c}").is_err()
        || cfg.set("app/flavor", ":release").is_err()
    {
        return 0;
    }
    let t = cfg.text();
    let d = cfg.fingerprint();
    (t.len() as u64) + (d[0] as u64)
}

fn cmd_bench() {
    let _ = fn_cfg_bench();
    let mut best = u128::MAX;
    let mut chk = 0u64;
    for _ in 0..5 {
        let t0 = Instant::now();
        let mut acc = 0u64;
        for _ in 0..200u64 {
            acc = acc.wrapping_add(fn_cfg_bench());
        }
        let dt = t0.elapsed().as_nanos();
        chk = acc;
        best = best.min(dt);
    }
    println!("bench build-config-ops ms={:.3} checksum={chk}", best as f64 / 1_000_000.0);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("public-api") => cmd_public_api(),
        Some("bench") => cmd_bench(),
        _ => {
            eprintln!("usage: blood_stage6i_oracle <public-api|bench>");
            std::process::exit(2);
        }
    }
}
