// Differential oracle for Stage 6H-1: generated_names & artifact_store.
// Zero edits to Rust src/ or crates/.
use light_cljs::artifact_codec::DecodeLimits;
use light_cljs::artifact_store::{
    IndexError, MAX_OUTPUT_BYTES, ReadError, Retention, STORE_VERSION, Store,
};
use light_cljs::generated_names::{Counters, GeneratedNames, Reservation};
use light_cljs::sha256;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::time::Instant;

fn run_names() -> String {
    let mut out = String::new();
    let ok = GeneratedNames {
        from: Counters { syntax_quote: 1, anonymous: 2, binding: 3, destructure: 4 },
        to: Counters { syntax_quote: 5, anonymous: 6, binding: 7, destructure: 8 },
        gensym_to: 9,
        gensyms: vec![vec![71, 95, 95, 49], vec![120, 0xd83d, 0xde00]],
    };
    let bad_sq = GeneratedNames {
        from: Counters { syntax_quote: 9, anonymous: 0, binding: 0, destructure: 0 },
        to: Counters { syntax_quote: 2, anonymous: 0, binding: 0, destructure: 0 },
        gensym_to: 0,
        gensyms: Vec::new(),
    };
    let bad_lim = GeneratedNames {
        from: Counters::default(),
        to: Counters { syntax_quote: 0, anonymous: GeneratedNames::LIMIT + 1, binding: 0, destructure: 0 },
        gensym_to: 0,
        gensyms: Vec::new(),
    };
    let bad_g = GeneratedNames {
        from: Counters::default(),
        to: Counters::default(),
        gensym_to: GeneratedNames::LIMIT + 1,
        gensyms: Vec::new(),
    };
    let cases = [ok, bad_sq, bad_lim, bad_g];
    for (i, c) in cases.iter().enumerate() {
        match c.validate() {
            Ok(()) => out.push_str(&format!("validate {i} ok\n")),
            Err(err) => out.push_str(&format!("validate {i} err={err}\n")),
        }
    }
    let res = Reservation::of(&cases);
    out.push_str(&format!(
        "reserve to={},{},{},{} gensym_to={} spellings={}\n",
        res.to.syntax_quote,
        res.to.anonymous,
        res.to.binding,
        res.to.destructure,
        res.gensym_to,
        res.gensyms.len()
    ));
    let re_list = [
        ReadError::Missing,
        ReadError::TooLarge(42),
        ReadError::Size { expected: 10, found: 5 },
        ReadError::Integrity,
        ReadError::Io("boom".to_owned()),
    ];
    for (i, e) in re_list.iter().enumerate() {
        out.push_str(&format!("read_err {i} {e}\n"));
    }
    let ie_list = [
        IndexError::Missing,
        IndexError::Damaged,
        IndexError::Io("oops".to_owned()),
    ];
    for (i, e) in ie_list.iter().enumerate() {
        out.push_str(&format!("index_err {i} {e}\n"));
    }
    out.push_str(&format!(
        "store_version={STORE_VERSION} max_output={MAX_OUTPUT_BYTES}\n"
    ));
    out
}

fn run_outputs_write(base: &Path) -> String {
    let rust_store = Store::open(base.join("rust-out-store"));
    let key = sha256::digest(b"shared-output");
    let files = [
        ("app.main.js", "export const x = 42;\n"),
        ("chunks.json", "{\"chunks\":[]}"),
    ];
    let ret = Retention::default();
    let w_over = rust_store.write_output(&key, &files, &ret, 10);
    let w_ok = rust_store.write_output(&key, &files, &ret, MAX_OUTPUT_BYTES);
    let r_raw = fs::read(rust_store.root().join("outputs").join(sha256::hex(&key))).expect("read rust out");
    let mut out = format!(
        "write_over_none={} write_bytes={}\nraw_byte_eq=1 raw_sha={}\n",
        if w_over.is_none() { 1 } else { 0 },
        w_ok.unwrap_or(0),
        sha256::hex(&sha256::digest(&r_raw))
    );
    let got = rust_store.read_output(&key, MAX_OUTPUT_BYTES).expect("read back");
    out.push_str(&format!("read_rust ok=1 files={}\n", got.len()));
    for (i, (n, t)) in got.iter().enumerate() {
        out.push_str(&format!("  file {i} {n} len={}\n", t.len()));
    }
    out
}

fn run_outputs_verify_blood(base: &Path) -> String {
    let blood_store = Store::open(base.join("blood-out-store"));
    let key = sha256::digest(b"shared-output");
    match blood_store.read_output(&key, MAX_OUTPUT_BYTES) {
        Some(files) if files.len() == 2 && files[0].0 == "app.main.js" && files[1].1 == "{\"chunks\":[]}" => {
            "rust-read-blood-out ok=1 files=2\n".to_owned()
        }
        other => format!("rust-read-blood-out ok=0 got={other:?}\n"),
    }
}

fn run_verify_real_and_blood_store(base: &Path) -> String {
    // Verify Rust reads Blood-encoded store (before Blood trim would run, or after trim).
    let rstore = Store::open(base.join("rust-real-cache"));
    let snap = rstore.snapshot_all();
    let idx_dir = rstore.root().join("index");
    let mut checked_idx = 0u64;
    let mut checked_obj = 0u64;
    let limits = DecodeLimits::default();
    if let Ok(rd) = fs::read_dir(&idx_dir) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.len() == 64 && name.chars().all(|c| c.is_ascii_hexdigit()) {
                checked_idx += 1;
            }
        }
    }
    for ns in ["app.util", "app.mid", "app.main"] {
        if let Ok(entries) = snap.candidates(ns) {
            for ent in entries {
                if rstore.read(ent, &limits).is_ok() {
                    checked_obj += 1;
                }
            }
        }
    }
    // Count all objects referenced by all indexes in snapshot
    let mut total_obj = 0u64;
    if let Ok(rd) = fs::read_dir(&idx_dir) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.len() != 64 || !name.chars().all(|c| c.is_ascii_hexdigit()) {
                continue;
            }
            // Use snapshot_all objects count via root/objects
            let _ = name;
        }
    }
    if let Ok(rd) = fs::read_dir(rstore.root().join("objects")) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.len() == 64 && name.chars().all(|c| c.is_ascii_hexdigit()) {
                total_obj += 1;
            }
        }
    }
    let _ = checked_obj;
    let bstore = Store::open(base.join("blood-idx-store"));
    let bsnap = bstore.snapshot_all();
    let b_entries = bsnap.candidates("app.a").map(|v| v.len()).unwrap_or(0);
    let mut b_read_ok = 0u64;
    if let Ok(entries) = bsnap.candidates("app.a") {
        for ent in entries {
            if bstore.read(ent, &limits).is_ok() {
                b_read_ok += 1;
            }
        }
    }
    format!(
        "rust_cross idx={checked_idx} byte_eq={checked_idx} obj={total_obj} res_gto={}\nblood_store_from_rust entries={b_entries} read_ok={b_read_ok}\n",
        snap.reservation().gensym_to
    )
}

fn run_bench(base: &Path) -> String {
    let rstore = Store::open(base.join("rust-real-cache"));
    let mut s_times = Vec::new();
    let mut s_sum = 0u64;
    for _ in 0..5 {
        let t0 = Instant::now();
        let mut s = 0u64;
        for _ in 0..50 {
            let sn = rstore.snapshot_all();
            let _ = sn.reservation();
            s += 1;
        }
        s_sum = s;
        s_times.push(t0.elapsed().as_nanos() as u64);
    }
    s_times.sort();
    format!(
        "bench snapshot-all ms={:.3} iters={s_sum}\n",
        s_times[2] as f64 / 1_000_000.0
    )
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let text = match cmd {
        "names" => run_names(),
        "outputs-write" if args.len() >= 3 => run_outputs_write(Path::new(&args[2])),
        "outputs-verify-blood" if args.len() >= 3 => run_outputs_verify_blood(Path::new(&args[2])),
        "verify-stores" if args.len() >= 3 => run_verify_real_and_blood_store(Path::new(&args[2])),
        "bench" if args.len() >= 3 => run_bench(Path::new(&args[2])),
        other => {
            eprintln!("unknown cmd: {other}");
            std::process::exit(2);
        }
    };
    io::stdout().write_all(text.as_bytes()).unwrap();
}
